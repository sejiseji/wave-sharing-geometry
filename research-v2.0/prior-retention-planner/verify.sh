#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
PYTHONDONTWRITEBYTECODE=1 python3 examples.py > "$tmp/results.json"
cmp results.json "$tmp/results.json"
"${LEAN:-lean}" BellmanPrefix.lean > "$tmp/lean.log"
if grep -E 'sorryAx|error:' "$tmp/lean.log"; then exit 1; fi
cat "$tmp/lean.log"
echo 'PASS: exact finite DAG, exhaustive enumeration, exact constructive factor/trajectory oracle, Lean prefix lemmas'
