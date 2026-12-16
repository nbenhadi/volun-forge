#!/usr/bin/env bash

expect_line() {
  if ! grep -qxF -- "$2" <<<"$1"; then
    printf 'missing line: %s\n' "$2" >&2
    return 1
  fi
}

expect_match() {
  if ! grep -qE -- "$2" <<<"$1"; then
    printf 'no line matches: %s\n' "$2" >&2
    return 1
  fi
}
