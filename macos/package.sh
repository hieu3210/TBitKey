#!/bin/sh
# Packages target/macos/TBitKey.app (from build.sh) into target/macos/TBitKey-<version>-macOS.dmg.
#
# Optional signing and notarization (all from the environment):
#   DEVELOPER_ID      "Developer ID Application: Name (TEAMID)" in the keychain; unset = no notarization
#   SIGN_IDENTITY     without DEVELOPER_ID: a certificate in the keychain (made by
#                     make-signing-cert.sh) so updates keep the Accessibility permission;
#                     unset = ad-hoc (the permission must be granted again after each update)
#   NOTARY_PROFILE    keychain profile made by `xcrun notarytool store-credentials`, or
#   NOTARY_KEY, NOTARY_KEY_ID, NOTARY_ISSUER   App Store Connect API key (.p8 path, key id, issuer id)
set -eu
cd "$(dirname "$0")"
ROOT=$(cd .. && pwd)
OUT="$ROOT/target/macos"
APP="$OUT/TBitKey.app"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)
DMG="$OUT/TBitKey-$VERSION-macOS.dmg"
[ -d "$APP" ] || { echo "Run ./build.sh first" >&2; exit 1; }

if [ -n "${DEVELOPER_ID:-}" ]; then
    echo "==> Signing with $DEVELOPER_ID (hardened runtime)"
    codesign --force --timestamp --options runtime --sign "$DEVELOPER_ID" "$APP"
    codesign --verify --strict --verbose=2 "$APP"
elif [ -n "${SIGN_IDENTITY:-}" ]; then
    echo "==> Signing with $SIGN_IDENTITY"
    codesign --force --sign "$SIGN_IDENTITY" "$APP"
    codesign --verify --strict "$APP"
    codesign -dr - "$APP" 2>&1 | grep -q 'certificate leaf' || { echo "Not certificate-signed" >&2; exit 1; }
fi

echo "==> Building $DMG"
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
ditto "$APP" "$STAGE/TBitKey.app"
ln -s /Applications "$STAGE/Applications"
# Volume icon: the TBit chip shows on the mounted disk in Finder.
cp Resources/AppIcon.icns "$STAGE/.VolumeIcon.icns"
rm -f "$DMG"
RW="$STAGE.rw.dmg"
# hdiutil fails now and then with "Resource busy" (exit 16) while the system
# still looks at a new disk, mostly on CI runners: try again a few times.
retry() {
    for n in 1 2 3 4 5; do
        "$@" && return 0
        echo "    $1 failed (try $n), retrying…" >&2
        sleep $((n * 2))
    done
    "$@"
}
detach() {
    retry hdiutil detach -quiet "$1" || hdiutil detach -quiet -force "$1"
}
retry hdiutil create -quiet -volname "TBitKey $VERSION" -srcfolder "$STAGE" -fs HFS+ -format UDRW -ov "$RW"
MNT=$(mktemp -d)
retry hdiutil attach -quiet -nobrowse -noautoopen -mountpoint "$MNT" "$RW"
SetFile -a C "$MNT" 2>/dev/null || xcrun SetFile -a C "$MNT"
detach "$MNT"
retry hdiutil convert -quiet "$RW" -format ULFO -ov -o "$DMG"
rm -f "$RW"

if [ -n "${DEVELOPER_ID:-}" ]; then
    codesign --force --timestamp --sign "$DEVELOPER_ID" "$DMG"
    if [ -n "${NOTARY_PROFILE:-}" ]; then
        set -- --keychain-profile "$NOTARY_PROFILE"
    elif [ -n "${NOTARY_KEY:-}" ]; then
        set -- --key "$NOTARY_KEY" --key-id "$NOTARY_KEY_ID" --issuer "$NOTARY_ISSUER"
    else
        set --
    fi
    if [ $# -gt 0 ]; then
        echo "==> Notarizing (this takes a few minutes)"
        xcrun notarytool submit "$DMG" "$@" --wait
        xcrun stapler staple "$DMG"
        spctl --assess --type open --context context:primary-signature --verbose "$DMG" || true
    else
        echo "==> No notarization credentials: the DMG is signed but not notarized"
    fi
fi
shasum -a 256 "$DMG"
echo "==> $DMG ($(du -h "$DMG" | cut -f1))"
