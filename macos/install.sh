#!/bin/sh
# Installs (or updates) TBitKey for macOS from the newest GitHub release.
#
#   curl -fsSL https://raw.githubusercontent.com/hieu3210/TBitKey/master/macos/install.sh | sh
#
# Downloads the DMG with curl, checks it against the release's SHA256SUMS.txt,
# copies TBitKey.app to /Applications (or ~/Applications) and opens it.
# Files fetched by curl carry no quarantine flag, so Gatekeeper does not block
# the app on first launch even though it is not notarized by Apple.
#
# Options (environment): TBITKEY_DEST=<folder> to install elsewhere,
# TBITKEY_NO_OPEN=1 to skip opening the app afterwards.
set -eu

REPO="hieu3210/TBitKey"
BUNDLE_ID="app.tbitkey.mac"

say() { printf '==> %s\n' "$*"; }
die() { printf 'TBitKey: %s\n' "$*" >&2; exit 1; }

[ "$(uname -s)" = "Darwin" ] || die "this installer is for macOS only."

TMP=$(mktemp -d)
MNT="$TMP/mnt"
cleanup() {
    [ -d "$MNT" ] && hdiutil detach -quiet -force "$MNT" 2>/dev/null || true
    rm -rf "$TMP"
}
trap cleanup EXIT INT TERM

say "Looking for the newest release"
curl -fsSL -H "Accept: application/vnd.github+json" \
    "https://api.github.com/repos/$REPO/releases?per_page=10" -o "$TMP/releases.json" \
    || die "could not reach GitHub."
DMG_URL=$(grep -o '"browser_download_url": *"https://[^"]*-macOS\.dmg"' "$TMP/releases.json" \
    | head -1 | sed 's/.*"\(https:[^"]*\)"$/\1/')
[ -n "$DMG_URL" ] || die "no macOS download found in the releases."
DMG_NAME=${DMG_URL##*/}
SUMS_URL="${DMG_URL%/*}/SHA256SUMS.txt"

say "Downloading $DMG_NAME"
curl -fL --progress-bar "$DMG_URL" -o "$TMP/$DMG_NAME" || die "download failed."
curl -fsSL "$SUMS_URL" -o "$TMP/SHA256SUMS.txt" || die "could not download SHA256SUMS.txt."

say "Verifying SHA-256"
EXPECTED=$(awk -v f="$DMG_NAME" '$2 == f || $2 == "*" f { print tolower($1) }' "$TMP/SHA256SUMS.txt")
ACTUAL=$(shasum -a 256 "$TMP/$DMG_NAME" | awk '{ print $1 }')
[ -n "$EXPECTED" ] && [ "$EXPECTED" = "$ACTUAL" ] || die "checksum mismatch, not installing."

mkdir -p "$MNT"
hdiutil attach -quiet -nobrowse -readonly -noautoopen -mountpoint "$MNT" "$TMP/$DMG_NAME" \
    || die "could not open the disk image."
SRC="$MNT/TBitKey.app"
[ -d "$SRC" ] || die "TBitKey.app is missing from the disk image."
ID=$(defaults read "$SRC/Contents/Info" CFBundleIdentifier 2>/dev/null || true)
[ "$ID" = "$BUNDLE_ID" ] || die "unexpected app in the disk image."

if [ -n "${TBITKEY_DEST:-}" ]; then
    DEST_DIR=$TBITKEY_DEST
elif [ -w /Applications ]; then
    DEST_DIR=/Applications
else
    DEST_DIR="$HOME/Applications"
fi
mkdir -p "$DEST_DIR"
DEST="$DEST_DIR/TBitKey.app"

if pgrep -x TBitKey >/dev/null 2>&1; then
    say "Quitting the running TBitKey"
    osascript -e "quit app id \"$BUNDLE_ID\"" >/dev/null 2>&1 || pkill -x TBitKey || true
    i=0
    while pgrep -x TBitKey >/dev/null 2>&1 && [ $i -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
fi

say "Installing to $DEST"
rm -rf "$DEST"
ditto "$SRC" "$DEST" || die "could not copy the app to $DEST_DIR."
xattr -dr com.apple.quarantine "$DEST" 2>/dev/null || true

VERSION=$(defaults read "$DEST/Contents/Info" TBKVersion 2>/dev/null \
    || defaults read "$DEST/Contents/Info" CFBundleShortVersionString)
say "TBitKey $VERSION installed."
echo "    Turn TBitKey on in System Settings > Privacy & Security > Accessibility."
echo "    After an update, remove TBitKey there (-) and add it again if typing does not work."
if [ -z "${TBITKEY_NO_OPEN:-}" ]; then
    open "$DEST"
fi
