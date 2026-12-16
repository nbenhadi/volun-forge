#!/usr/bin/env bash
set -euo pipefail

url=${1:?usage: install_release.sh <url> <sha256> <name> [folders to strip]}
sha256=${2:?the checksum is missing}
name=${3:?the name is missing}
strip=${4:-0}

dir="$RUNNER_TEMP/$name"
archive="$RUNNER_TEMP/$name.archive"

mkdir -p "$dir"
curl -fsSL -o "$archive" "$url"
echo "$sha256  $archive" | sha256sum --check -
tar -xf "$archive" -C "$dir" --strip-components="$strip"
echo "$dir" >> "$GITHUB_PATH"
