#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
tarball="$(find "$ROOT/dist" -maxdepth 1 -name 'saral-1.0.0-linux-*.tar.gz' -print -quit)"
deb="$(find "$ROOT/dist" -maxdepth 1 -name 'saral-1.0.0-*.deb' -print -quit)"
test -n "$tarball"
test -n "$deb"
tar -tzf "$tarball" > "$ROOT/dist/tar-list.txt"
grep -q '/usr/bin/saral$' "$ROOT/dist/tar-list.txt"
grep -q '/usr/bin/saral-studio$' "$ROOT/dist/tar-list.txt"
dpkg-deb -c "$deb" > "$ROOT/dist/deb-list.txt"
grep -q '/usr/bin/saral$' "$ROOT/dist/deb-list.txt"
grep -q '/usr/bin/saral-studio$' "$ROOT/dist/deb-list.txt"
echo "SARAL packages verified"
