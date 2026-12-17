#!/usr/bin/env bash
set -euo pipefail

: "${WANTED:?WANTED is not set}"

if [ "$WANTED" != true ]; then
  run=false
  docs=false
  reason="the pull request has no label queue: active, or the label that was added is another"
elif [ "${CODE:-1}" = 0 ]; then
  run=false
  docs=true
  reason="only documentation changed"
else
  run=true
  docs=false
  reason=""
fi

printf 'run=%s\ndocs=%s\nreason=%s\n' "$run" "$docs" "$reason"
