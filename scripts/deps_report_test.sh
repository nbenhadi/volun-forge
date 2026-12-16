#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=test_lib.sh
source "$here/test_lib.sh"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tick=$'\x60'

clean_audit='{"vulnerabilities":{"found":false,"count":0,"list":[]},"warnings":{}}'
clean_deny='{"fields":{"advisories":{"errors":0,"warnings":0},"bans":{"errors":0,"warnings":0},
"licenses":{"errors":0,"warnings":0},"sources":{"errors":0,"warnings":0}},"type":"summary"}'
bad_audit='{"vulnerabilities":{"found":true,"count":1,"list":[{"advisory":{"id":"RUSTSEC-2099-0001",
"title":"Memory unsafety"},"package":{"name":"badcrate","version":"0.1.0"}}]},
"warnings":{"unmaintained":[{"kind":"unmaintained","advisory":{"id":"RUSTSEC-2099-0002",
"title":"oldcrate is unmaintained"},"package":{"name":"oldcrate","version":"1.0.0"}}]}}'
bad_deny='{"fields":{"code":"rejected","message":"failed to satisfy license requirements",
"severity":"error","graphs":[{"Krate":{"name":"unicode-ident","version":"1.0.27"}}]},
"type":"diagnostic"}
{"fields":{"advisories":{"errors":0,"warnings":0},"bans":{"errors":0,"warnings":0},
"licenses":{"errors":1,"warnings":0},"sources":{"errors":0,"warnings":0}},"type":"summary"}'

report() {
  printf '%s' "$1" >"$work/audit.json"
  printf '%s\n' "$2" >"$work/deny.jsonl"
  "$here/deps_report.sh" "$work/audit.json" "$work/deny.jsonl"
}

clean=$(report "$clean_audit" "$clean_deny")
expect_line "$clean" "## Dependency report"
expect_line "$clean" "| Check | Errors | Warnings |"
expect_line "$clean" "| ${tick}cargo audit${tick} | 0 | 0 |"
expect_line "$clean" "| ${tick}cargo deny${tick} licenses | 0 | 0 |"
expect_line "$clean" "No findings."
expect_match "$clean" '^<!-- deps-fingerprint: [a-f0-9]{16} -->$'

bad=$(report "$bad_audit" "$bad_deny")
expect_line "$bad" "| ${tick}cargo audit${tick} | 1 | 1 |"
expect_line "$bad" "| ${tick}cargo deny${tick} licenses | 1 | 0 |"
expect_line "$bad" "3 findings."
expect_line "$bad" "- RUSTSEC-2099-0001: Memory unsafety (${tick}badcrate${tick} 0.1.0)"
expect_line "$bad" "- RUSTSEC-2099-0002: oldcrate is unmaintained (${tick}oldcrate${tick} 1.0.0)"
expect_line "$bad" \
  "- rejected: failed to satisfy license requirements (${tick}unicode-ident${tick} 1.0.27)"

fingerprint() { grep -oE '[a-f0-9]{16}' <<<"$(grep 'deps-fingerprint' <<<"$1")"; }
if [ "$(fingerprint "$clean")" = "$(fingerprint "$bad")" ]; then
  printf 'the fingerprint must change with the findings\n' >&2
  exit 1
fi
same=$(report "$clean_audit" "$clean_deny")
if [ "$(fingerprint "$clean")" != "$(fingerprint "$same")" ]; then
  printf 'the fingerprint must not change when the findings do not\n' >&2
  exit 1
fi

empty=$(report "" "$clean_deny")
expect_line "$empty" "| ${tick}cargo audit${tick} | - | - |"
expect_line "$empty" "1 finding."
expect_line "$empty" "- ${tick}cargo audit${tick} gave no result"
printf 'ok\n'
