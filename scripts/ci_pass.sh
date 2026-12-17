#!/usr/bin/env bash
set -euo pipefail

: "${RESULTS:?RESULTS is not set}"
: "${GATE:?GATE is not set}"

accepted=success
if [ "${DOCS:-false}" = true ]; then
  test "$GATE" = success
  accepted="success|skipped"
fi

for result in $RESULTS; do
  if ! [[ "$result" =~ ^($accepted)$ ]]; then
    printf 'a job ended with %s\n' "$result" >&2
    exit 1
  fi
done
