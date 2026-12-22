#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' "$ROOT/Cargo.toml" | head -1)"
ARCH="$(uname -m)"
OUT="$ROOT/dist"
STAGE="$OUT/saral-$VERSION-linux-$ARCH"
rm -rf "$OUT"
mkdir -p "$STAGE/usr/bin" "$STAGE/usr/share/applications" "$STAGE/usr/share/mime/packages" "$STAGE/usr/share/doc/saral"
cp "$ROOT/target/release/saral" "$STAGE/usr/bin/"
cp "$ROOT/target/release/saral-studio" "$STAGE/usr/bin/"
cp "$ROOT/packaging/saral.desktop" "$STAGE/usr/share/applications/"
cp "$ROOT/packaging/saral.xml" "$STAGE/usr/share/mime/packages/saral.xml"
cp "$ROOT/README.md" "$STAGE/usr/share/doc/saral/README.md"
tar -C "$OUT" -czf "$OUT/saral-$VERSION-linux-$ARCH.tar.gz" "$(basename "$STAGE")"

mkdir -p "$STAGE/DEBIAN"
cat > "$STAGE/DEBIAN/control" <<EOF
Package: saral
Version: $VERSION
Section: education
Priority: optional
Architecture: $(dpkg --print-architecture)
Maintainer: SARAL Project
Description: SARAL educational programming language and Studio
EOF
dpkg-deb --root-owner-group --build "$STAGE" "$OUT/saral-$VERSION-$(dpkg --print-architecture).deb"
echo "Packages created in $OUT"
