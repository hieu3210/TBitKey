#!/bin/sh
# Creates the self-signed certificate that signs TBitKey releases for macOS.
#
# Why: an ad-hoc signed app gets a new identity with every build, so macOS
# treats each update as a different app and its Accessibility permission stops
# working. Signed with the same certificate every time, the permission granted
# once stays valid across updates. (This does not replace a Developer ID: the
# first install still shows the Gatekeeper warning.)
#
# Usage: ./macos/make-signing-cert.sh [output-dir]      (default ~/.tbitkey-signing)
# Then add two repository secrets (Settings → Secrets and variables → Actions):
#   MACOS_SIGNING_P12        contents of signing.p12.base64
#   MACOS_SIGNING_PASSWORD   contents of password.txt
# Keep the folder private and backed up: a new certificate means users must
# grant the permission again once.
set -eu
DIR=${1:-"$HOME/.tbitkey-signing"}
NAME="TBitKey Signing"
if [ -e "$DIR/signing.p12" ]; then
    echo "$DIR/signing.p12 already exists; keep using it (a new one would reset users' permission)." >&2
    exit 1
fi
mkdir -p "$DIR"
chmod 700 "$DIR"
umask 077
cd "$DIR"

cat > cert.cnf <<EOF
[req]
distinguished_name = dn
x509_extensions = ext
prompt = no
[dn]
CN = $NAME
[ext]
basicConstraints = critical,CA:false
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,codeSigning
subjectKeyIdentifier = hash
EOF

PASS=$(openssl rand -hex 16)
openssl req -x509 -newkey rsa:3072 -nodes -keyout key.pem -out cert.pem -days 7300 -config cert.cnf 2>/dev/null
# macOS's `security import` cannot read OpenSSL 3's default PKCS#12 encryption.
LEGACY=""
openssl version | grep -q '^OpenSSL 3' && LEGACY="-legacy"
openssl pkcs12 -export $LEGACY -inkey key.pem -in cert.pem -name "$NAME" -out signing.p12 -passout "pass:$PASS"
rm -f key.pem cert.cnf
printf '%s' "$PASS" > password.txt
base64 -i signing.p12 | tr -d '\n' > signing.p12.base64

echo "Created $DIR:"
echo "  signing.p12          certificate + private key"
echo "  signing.p12.base64   → secret MACOS_SIGNING_P12"
echo "  password.txt         → secret MACOS_SIGNING_PASSWORD"
echo "Copy them with:  pbcopy < \"$DIR/signing.p12.base64\"   and   pbcopy < \"$DIR/password.txt\""
