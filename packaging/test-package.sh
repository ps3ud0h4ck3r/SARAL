#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
tarball="$(find "$ROOT/dist" -maxdepth 1 -name 'saral-1.0.0-linux-*.tar.gz' -print -quit)"
deb="$(find "$ROOT/dist" -maxdepth 1 -name 'saral-1.0.0-*.deb' -print -quit)"
test -n "$tarball"
test -n "$deb"
tar -tzf "$tarball" | grep -q '/usr/bin/saral$'
tar -tzf "$tarball" | grep -q '/usr/bin/saral-studio$'
dpkg-deb -c "$deb" | grep -q '/usr/bin/saral$'
dpkg-deb -c "$deb" | grep -q '/usr/bin/saral-studio$'
echo "SARAL packages verified"
