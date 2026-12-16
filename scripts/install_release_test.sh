#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=test_lib.sh
source "$here/test_lib.sh"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/src/tool-1.0"
printf '#!/bin/sh\necho tool\n' >"$work/src/tool-1.0/tool"
chmod +x "$work/src/tool-1.0/tool"
tar -czf "$work/tool.tar.gz" -C "$work/src" tool-1.0
sum=$(sha256sum "$work/tool.tar.gz" | cut -d' ' -f1)

export RUNNER_TEMP="$work/temp"
export GITHUB_PATH="$work/path"
mkdir -p "$RUNNER_TEMP"
: >"$GITHUB_PATH"

"$here/install_release.sh" "file://$work/tool.tar.gz" "$sum" tool 1
expect_line "$(cat "$GITHUB_PATH")" "$RUNNER_TEMP/tool"
expect_line "$("$RUNNER_TEMP/tool/tool")" "tool"

if "$here/install_release.sh" "file://$work/tool.tar.gz" "0000" other 1 2>/dev/null; then
  printf 'a wrong checksum must fail\n' >&2
  exit 1
fi
printf 'ok\n'
