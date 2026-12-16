#!/usr/bin/env bash
set -euo pipefail

audit=${1:?usage: deps_report.sh <audit.json> <deny.jsonl>}
deny=${2:?usage: deps_report.sh <audit.json> <deny.jsonl>}
tick=$'\x60'

audit_readable() {
  [ -s "$audit" ] && jq -e . "$audit" >/dev/null 2>&1
}

audit_findings() {
  jq -r --arg t "$tick" '
    def pkg: "(\($t)\(.package.name)\($t) \(.package.version))";
    ((.vulnerabilities.list // [])[] | "\(.advisory.id): \(.advisory.title) \(pkg)"),
    ((.warnings // {}) | to_entries[] | .value[]
      | "\(.advisory.id // .kind): \(.advisory.title // .kind) \(pkg)")' "$audit"
}

deny_findings() {
  jq -rs --arg t "$tick" '
    .[] | select(.type == "diagnostic" and (.fields.severity | IN("error", "warning")))
    | .fields as $f
    | ($f.graphs // [])[0].Krate as $k
    | "\($f.code): \($f.message)"
      + (if $k then " (\($t)\($k.name)\($t) \($k.version))" else "" end)' "$deny"
}

audit_counts() {
  if audit_readable; then
    jq -r '[.vulnerabilities.count // 0, ([(.warnings // {})[] | length] | add // 0)]
      | @tsv' "$audit"
  else
    printf -- '-\t-\n'
  fi
}

deny_counts() {
  jq -rs --arg check "$1" '
    (map(select(.type == "summary"))[0].fields // {})[$check]
    | [.errors // 0, .warnings // 0] | @tsv' "$deny"
}

row() {
  local label=$1 errors warnings
  IFS=$'\t' read -r errors warnings
  printf '| %s | %s | %s |\n' "$label" "$errors" "$warnings"
}

findings=()
if audit_readable; then
  mapfile -t from_audit < <(audit_findings)
else
  from_audit=("${tick}cargo audit${tick} gave no result")
fi
mapfile -t from_deny < <(deny_findings)
findings=("${from_audit[@]}" "${from_deny[@]}")

printf '## Dependency report\n\nDate: %s\n\n' "$(date -u +%F)"
printf '| Check | Errors | Warnings |\n| --- | --- | --- |\n'
audit_counts | row "${tick}cargo audit${tick}"
for check in advisories bans licenses sources; do
  deny_counts "$check" | row "${tick}cargo deny${tick} $check"
done
printf '\n'

case ${#findings[@]} in
  0) printf 'No findings.\n' ;;
  1) printf '1 finding.\n\n' ;;
  *) printf '%s findings.\n\n' "${#findings[@]}" ;;
esac
for finding in "${findings[@]}"; do
  [ -n "$finding" ] && printf -- '- %s\n' "$finding"
done

fingerprint=$(printf '%s\n' "${findings[@]}" | LC_ALL=C sort | sha256sum | cut -c1-16)
printf '\n<!-- deps-fingerprint: %s -->\n' "$fingerprint"
