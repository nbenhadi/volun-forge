#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)

passes() {
  RESULTS="$1" GATE="$2" DOCS="$3" "$here/ci_pass.sh" >/dev/null 2>&1 || {
    printf 'should pass: %s (gate %s, docs %s)\n' "$1" "$2" "$3" >&2
    exit 1
  }
}

fails() {
  if RESULTS="$1" GATE="$2" DOCS="$3" "$here/ci_pass.sh" >/dev/null 2>&1; then
    printf 'should fail: %s (gate %s, docs %s)\n' "$1" "$2" "$3" >&2
    exit 1
  fi
}

passes "success success success" success false
fails "success failure success" success false
fails "success skipped success" success false
fails "success cancelled success" success false

passes "success skipped skipped skipped" success true
fails "success skipped failure skipped" success true
fails "success skipped cancelled skipped" success true
fails "failure skipped skipped skipped" failure true
fails "skipped skipped skipped skipped" skipped true
printf 'ok\n'
