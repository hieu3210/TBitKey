#!/bin/sh
# Builds TBitKey.app without Xcode or SwiftPM: Rust core + swiftc.
#   ./build.sh            release build for this Mac's architecture
#   ./build.sh universal  arm64 + x86_64 (needs: rustup target add x86_64-apple-darwin aarch64-apple-darwin)
set -eu
cd "$(dirname "$0")"
ROOT=$(cd .. && pwd)
OUT="$ROOT/target/macos"
APP="$OUT/TBitKey.app"
CARGO=${CARGO:-$(command -v cargo || echo "$HOME/.cargo/bin/cargo")}
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)
MIN_OS=13.0

if [ "${1:-}" = "universal" ]; then ARCHS="arm64 x86_64"; else ARCHS=$(uname -m); fi

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/i18n" "$OUT/obj"

BINS=""
for ARCH in $ARCHS; do
    case $ARCH in arm64) RT=aarch64-apple-darwin ;; x86_64) RT=x86_64-apple-darwin ;; esac
    echo "==> Rust core ($RT)"
    MACOSX_DEPLOYMENT_TARGET=$MIN_OS "$CARGO" build --release -p tbitkey-core --target "$RT" \
        --manifest-path "$ROOT/Cargo.toml" -q
    echo "==> Swift app ($ARCH)"
    swiftc -O -swift-version 5 -parse-as-library \
        -target "$ARCH-apple-macos$MIN_OS" \
        -module-name TBitKey \
        -I Sources/CTBitKey/include \
        "$ROOT/target/$RT/release/libtbitkey_core.a" -Xlinker -dead_strip \
        $(find Sources/TBitKey -name '*.swift') \
        -o "$OUT/obj/TBitKey-$ARCH"
    # Link the core statically: with -ltbitkey_core the linker prefers the cdylib next to
    # the .a and the app would load it from this machine's target/ folder (crash elsewhere).
    if otool -L "$OUT/obj/TBitKey-$ARCH" | grep -q tbitkey_core; then
        echo "error: TBitKey-$ARCH links libtbitkey_core dynamically" >&2
        exit 1
    fi
    BINS="$BINS $OUT/obj/TBitKey-$ARCH"
done

# shellcheck disable=SC2086
lipo -create $BINS -output "$APP/Contents/MacOS/TBitKey"
strip -x "$APP/Contents/MacOS/TBitKey"
# Release builds set TBITKEY_UPDATE_FEED (a GitHub "latest release" API URL); empty = no update check.
# Bundle versions must be numeric (1.0.0); the full one (1.0.0-rc.1) goes in TBKVersion.
sed -e "s/__VERSION__/${VERSION%%-*}/" -e "s/__FULL_VERSION__/$VERSION/" -e "s/__BUILD__/$(date +%Y%m%d%H%M)/" \
    -e "s|__UPDATE_FEED__|${TBITKEY_UPDATE_FEED:-}|" Resources/Info.plist > "$APP/Contents/Info.plist"
cp "$ROOT"/shared/i18n/*.json "$APP/Contents/Resources/i18n/"
cp Resources/AppIcon.icns Resources/Status*.png "$APP/Contents/Resources/"

# Ad-hoc signature for local use; package.sh re-signs with a Developer ID for release.
codesign --force --sign - "$APP"
echo "==> $APP ($(du -sh "$APP" | cut -f1))"
