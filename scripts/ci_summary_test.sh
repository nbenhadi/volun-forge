#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=test_lib.sh
source "$here/test_lib.sh"

jobs='[
  {"name":"linux","conclusion":"success",
   "started_at":"2026-12-16T10:00:00Z","completed_at":"2026-12-16T10:03:12Z"},
  {"name":"wasm","conclusion":"failure",
   "started_at":"2026-12-16T10:00:00Z","completed_at":"2026-12-16T10:00:45Z"},
  {"name":"ci","conclusion":null,
   "started_at":"2026-12-16T10:04:00Z","completed_at":null}
]'

summary() {
  RUST="rustc 1.100.1" MSRV="1.88" TESTS="142" RUN_URL="https://example.test/run/1" \
    "$here/ci_summary.sh" report
}

report=$(summary <<<"$jobs")
tick=$'\x60'
expect_line "$report" "## CI"
expect_line "$report" "1 of 2 jobs failed: ${tick}wasm${tick}."
expect_line "$report" "- Run: https://example.test/run/1"
failed_row=$(grep -n "${tick}wasm${tick}" <<<"$report" | cut -d: -f1)
passed_row=$(grep -n "${tick}linux${tick}" <<<"$report" | cut -d: -f1)
if [ "$failed_row" -ge "$passed_row" ]; then
  printf 'a failed job must come first\n' >&2
  exit 1
fi
expect_line "$report" "| Job | Result | Time |"
expect_line "$report" "| ${tick}linux${tick} | success | 3m 12s |"
expect_line "$report" "| ${tick}wasm${tick} | failure | 45s |"
expect_line "$report" "- Rust: rustc 1.100.1"
expect_line "$report" "- Minimum Rust: 1.88"
expect_line "$report" "- Tests: 142"
if grep -q "${tick}ci${tick}" <<<"$report"; then
  printf 'the running job must not be in the table\n' >&2
  exit 1
fi

passing=$(summary <<<"${jobs//failure/success}")
expect_line "$passing" "All 2 jobs passed."

skipped=$("$here/ci_summary.sh" skipped "the pull request has no label queue: active")
expect_line "$skipped" "## CI"
expect_line "$skipped" "Skipped: the pull request has no label queue: active."
printf 'ok\n'
