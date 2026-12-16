#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
forms="$root/.github/ISSUE_TEMPLATE"

has() {
  if ! grep -qE -- "$2" "$1"; then
    printf '%s: missing %s\n' "${1#"$root"/}" "$2" >&2
    exit 1
  fi
}

order() {
  local first second
  first=$(grep -nE -- "$2" "$1" | head -n 1 | cut -d: -f1)
  second=$(grep -nE -- "$3" "$1" | head -n 1 | cut -d: -f1)
  if [ -z "$first" ] || [ -z "$second" ] || [ "$first" -ge "$second" ]; then
    printf '%s: %s must come before %s\n' "${1#"$root"/}" "$2" "$3" >&2
    exit 1
  fi
}

for field in Version Grid Generator Seed 'Steps to reproduce' Expected Actual; do
  has "$forms/bug_report.yml" "label: $field"
done
has "$forms/bug_report.yml" 'labels: \["type: bug"\]'

has "$forms/feature_request.yml" 'labels: \["type: feature"\]'
order "$forms/feature_request.yml" 'label: Motivation' 'label: Guide-level explanation'
order "$forms/feature_request.yml" 'label: Guide-level explanation' 'label: Alternatives'

for section in Why What 'Acceptance criteria' 'Out of scope'; do
  has "$forms/task.yml" "label: $section"
done
has "$forms/task.yml" 'labels: \["type: chore"\]'

has "$forms/config.yml" 'blank_issues_enabled: false'
has "$forms/config.yml" 'security/advisories/new'

pr="$root/.github/pull_request_template.md"
has "$pr" '^## What'
has "$pr" '^## Notes'
has "$pr" 'Closes #'
has "$pr" 'make check'
has "$pr" 'Conventional Commit'

for template in 'Bug report' 'Feature request' 'Task' 'Pull request'; do
  has "$root/docs/conventions.md" "\\| $template"
done
printf 'ok\n'
