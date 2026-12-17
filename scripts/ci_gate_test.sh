#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=test_lib.sh
source "$here/test_lib.sh"

gate() {
  WANTED="$1" CODE="$2" "$here/ci_gate.sh"
}

with_code=$(gate true 3)
expect_line "$with_code" "run=true"
expect_line "$with_code" "docs=false"

with_unknown_code=$(gate true "")
expect_line "$with_unknown_code" "run=true"
expect_line "$with_unknown_code" "docs=false"

docs_only=$(gate true 0)
expect_line "$docs_only" "run=false"
expect_line "$docs_only" "docs=true"
expect_line "$docs_only" "reason=only documentation changed"

not_wanted=$(gate false 0)
expect_line "$not_wanted" "run=false"
expect_line "$not_wanted" "docs=false"
expect_match "$not_wanted" "^reason=the pull request has no label queue: active"

printf 'ok\n'
