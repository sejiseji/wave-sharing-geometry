#!/bin/sh
set -eu
cd "$(dirname "$0")"
t=$(mktemp)
trap 'rm -f "$t"' EXIT
PYTHONDONTWRITEBYTECODE=1 python3 examples.py > "$t"
cmp "$t" results.json
echo "PASS: deterministic examples and exhaustive policies"
