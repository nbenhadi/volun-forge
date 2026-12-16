#!/usr/bin/env bash
set -euo pipefail

report=${1:?usage: deps_issue.sh <report.md> <run url>}
run_url=${2:?usage: deps_issue.sh <report.md> <run url>}
label=dependency-report

fingerprint() {
  sed -n 's/.*deps-fingerprint: \([a-f0-9]*\).*/\1/p' | head -n 1
}

number=$(gh issue list --label "$label" --state open --json number --jq '.[0].number // empty')
if [ -z "$number" ]; then
  gh label create "$label" --color 0e8a16 --description "Dependency audit, updated every week" \
    2>/dev/null || true
  gh issue create --title "Dependency report" --label "$label" --body-file "$report"
  exit 0
fi

previous=$(gh issue view "$number" --json body --jq .body | fingerprint)
current=$(fingerprint <"$report")
gh issue edit "$number" --body-file "$report"
if [ "$previous" != "$current" ]; then
  verdict=$(grep -E '^(No findings|[0-9]+ findings?)\.$' "$report" | head -n 1)
  message="The dependency report changed: $verdict See [the run]($run_url)."
  gh issue comment "$number" --body "$message"
fi
