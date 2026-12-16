#!/usr/bin/env bash
set -euo pipefail

branch=${1:?the name of the branch is missing}

if [[ $branch =~ ^(main|dev)$ ]]; then
  echo "Branch '$branch' is a protected integration branch, skipping check."
elif [[ $branch =~ ^dependabot/ ]]; then
  echo "Branch '$branch' is a dependabot branch, skipping check."
elif [[ ! $branch =~ ^(feat|fix|hotfix|chore|docs|release)/.+ ]]; then
  echo "Branch '$branch' must follow: feat/ fix/ hotfix/ chore/ docs/ release/"
  exit 1
fi
