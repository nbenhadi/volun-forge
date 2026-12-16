#!/usr/bin/env bash
set -euo pipefail

report() {
  jq -r '
    def clock: if . >= 60 then "\(. / 60 | floor)m \(. % 60)s" else "\(.)s" end;
    def took: (.completed_at | fromdateiso8601) - (.started_at | fromdateiso8601);
    def failed: .conclusion | IN("success", "skipped", "neutral") | not;
    def row: "| `\(.name)` | \(.conclusion) | \(took | clock) |";
    map(select(.completed_at != null)) as $jobs
    | ($jobs | map(select(failed))) as $bad
    | "## CI\n",
      (if ($bad | length) == 0 then "All \($jobs | length) jobs passed."
       else "\($bad | length) of \($jobs | length) jobs failed: "
         + "\($bad | map("`\(.name)`") | join(", "))."
       end),
      "\n| Job | Result | Time |",
      "| --- | --- | --- |",
      ($jobs | sort_by([(failed | not), .name])[] | row)'
  printf '\n- Rust: %s\n- Minimum Rust: %s\n- Tests: %s\n' \
    "${RUST:?RUST is not set}" "${MSRV:?MSRV is not set}" "${TESTS:?TESTS is not set}"
  if [ -n "${RUN_URL:-}" ]; then
    printf -- '- Run: %s\n' "$RUN_URL"
  fi
}

skipped() {
  printf '## CI\n\nSkipped: %s.\n' "$1"
}

case "${1:-}" in
  report) report ;;
  skipped) skipped "${2:?the reason is missing}" ;;
  *)
    printf 'usage: %s report | skipped <reason>\n' "$0" >&2
    exit 2
    ;;
esac
