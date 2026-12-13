#!/usr/bin/env bash
# Package the Windows build and the host helpers with their executable bits intact.
set -euo pipefail
cd "$(dirname "$0")/.."
exe="${1:-dist/FM27 Trainer.exe}"
test -f "$exe" || { echo "Missing Windows build: $exe" >&2; exit 1; }
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
pkg="$stage/FM27-Trainer"
mkdir -p "$pkg" dist
cp "$exe" "$pkg/FM27 Trainer.exe"
cp docs/LINUX.md LICENSE THIRD_PARTY.md "$pkg/"
for name in fm27-launch fm27-ocr-bridge fm27-trainer; do
  install -m 755 "tools/linux/$name" "$pkg/$name"
done
opts=()
if [[ "$(uname)" == Darwin ]]; then opts=(--no-xattrs); fi
COPYFILE_DISABLE=1 tar ${opts[@]+"${opts[@]}"} -czf dist/FM27-Trainer-Linux-Proton.tar.gz -C "$stage" FM27-Trainer
