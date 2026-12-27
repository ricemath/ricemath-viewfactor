#!/usr/bin/env bash
set -euo pipefail

for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [[ ! -f "$licence" ]]; then
    printf 'missing licence file at repository root: %s\n' "$licence" >&2
    exit 1
  fi
done
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
