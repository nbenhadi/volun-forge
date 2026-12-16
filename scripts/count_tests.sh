#!/usr/bin/env bash
set -euo pipefail

sed -nE 's/^test result: [A-Za-z]+\. ([0-9]+) passed.*/\1/p' |
  awk '{ total += $1 } END { print total + 0 }'
