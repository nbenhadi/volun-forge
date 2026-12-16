#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=test_lib.sh
source "$here/test_lib.sh"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin"

cat >"$work/bin/gh" <<'FAKE'
#!/usr/bin/env bash
echo "$*" >>"$CALLS"
case "$1 $2" in
  "issue list") printf '%s' "$FAKE_NUMBER" ;;
  "issue view") printf '%s' "$FAKE_BODY" ;;
esac
FAKE
chmod +x "$work/bin/gh"
export PATH="$work/bin:$PATH"
export CALLS="$work/calls"

printf '## Dependency report\n\n2 findings.\n\n' >"$work/report.md"
printf '<!-- deps-fingerprint: aaaaaaaaaaaaaaaa -->\n' >>"$work/report.md"

run() {
  : >"$CALLS"
  FAKE_NUMBER=$1 FAKE_BODY=$2 \
    "$here/deps_issue.sh" "$work/report.md" "https://example.test/run/1" >/dev/null
  cat "$CALLS"
}

first=$(run "" "")
expect_match "$first" '^label create dependency-report'
expect_match "$first" '^issue create --title Dependency report --label dependency-report'
if grep -q 'issue comment' <<<"$first"; then
  printf 'the first report must not comment\n' >&2
  exit 1
fi

same=$(run 7 "<!-- deps-fingerprint: aaaaaaaaaaaaaaaa -->")
expect_match "$same" '^issue edit 7 --body-file'
if grep -q 'issue comment' <<<"$same"; then
  printf 'an unchanged report must not comment\n' >&2
  exit 1
fi

changed=$(run 7 "<!-- deps-fingerprint: bbbbbbbbbbbbbbbb -->")
expect_match "$changed" '^issue edit 7 --body-file'
expect_match "$changed" '^issue comment 7 --body The dependency report changed: 2 findings\. See'
printf 'ok\n'
