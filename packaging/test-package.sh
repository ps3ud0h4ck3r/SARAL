#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
test -f "$ROOT/dist/saral-1.0.0-linux-"*".tar.gz"
test -f "$ROOT/dist/saral-1.0.0-"*".deb"
tar -tzf "$ROOT"/dist/saral-1.0.0-linux-*.tar.gz | grep -q '/usr/bin/saral$'
tar -tzf "$ROOT"/dist/saral-1.0.0-linux-*.tar.gz | grep -q '/usr/bin/saral-studio$'
dpkg-deb -c "$ROOT"/dist/saral-1.0.0-*.deb | grep -q '/usr/bin/saral$'
dpkg-deb -c "$ROOT"/dist/saral-1.0.0-*.deb | grep -q '/usr/bin/saral-studio$'
echo "SARAL packages verified"
