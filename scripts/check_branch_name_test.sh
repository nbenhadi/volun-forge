#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)

accepts() {
  "$here/check_branch_name.sh" "$1" >/dev/null 2>&1 || {
    printf 'should accept: %s\n' "$1" >&2
    exit 1
  }
}

rejects() {
  if "$here/check_branch_name.sh" "$1" >/dev/null 2>&1; then
    printf 'should reject: %s\n' "$1" >&2
    exit 1
  fi
}

for branch in main dev dependabot/cargo/serde-1 feat/add-a-grid fix/a-bug hotfix/urgent \
  chore/ci docs/readme release/1.0; do
  accepts "$branch"
done
for branch in feature/add-a-grid refactor/the-core feat/ my-branch; do
  rejects "$branch"
done
printf 'ok\n'
