#!/bin/sh
set -eu
cd "$(dirname "$0")"
root=$(pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/wsg-v2-verify-XXXXXX")
export CARGO_TARGET_DIR="$work/target" PYTHONDONTWRITEBYTECODE=1 CARGO_BUILD_JOBS=2
for p in $(find theory -name '*.lean' -type f | sort) prior-acws/AmortizedCostWaveSharing.lean prediction-cost/PredictionCostWaveSharing.lean prior-retention-planner/BellmanPrefix.lean; do
 n=$(basename "$p" .lean)
 lean "$p" >"$work/$n.log" 2>&1
 if grep -E 'sorryAx|warning:|error:' "$work/$n.log";then exit 1;fi
 echo "PASS Lean $n"
done
mkdir -p "$work/fraction"
cp bridge/tests/fraction-fixture/make_fixture.py bridge/tests/fraction-fixture/check_fraction.py "$work/fraction/"
python3 "$work/fraction/make_fixture.py"
cmp "$work/fraction/fixtures.txt" bridge/tests/fraction-fixture/fixtures.txt
cmp "$work/fraction/truth.json" bridge/tests/fraction-fixture/truth.json
export WSG_RATIONAL_FIXTURE="$work/fraction/fixtures.txt"
cargo test --workspace --offline --locked -- --nocapture >"$work/rust-debug.log" 2>&1
echo PASS Rust workspace debug
cargo test --workspace --release --offline --locked -- --nocapture >"$work/rust-release.log" 2>&1
echo PASS Rust workspace release
cp "$work/rust-release.log" "$work/fraction/rust-observations.log"
python3 "$work/fraction/check_fraction.py" >"$work/fraction-oracle.log"
cmp "$work/fraction-oracle.log" bridge/tests/fraction-fixture/fraction-oracle.log
echo PASS independent arbitrary-precision Fraction interval oracle
python3 prediction-cost/exhaustive.py >"$work/cost-enum.log";cmp "$work/cost-enum.log" prediction-cost/exhaustive.log
echo PASS predictive cost exhaustive
python3 prior-acws/exhaustive.py >"$work/acws-enum.log";cmp "$work/acws-enum.log" prior-acws/exhaustive.log
echo PASS prior cost exhaustive
(cd planner && python3 examples.py) >"$work/minimax.json";cmp "$work/minimax.json" planner/results.json
echo PASS finite minimax
(cd prior-retention-planner && python3 examples.py) >"$work/retention.json";cmp "$work/retention.json" prior-retention-planner/results.json
echo PASS prior retention planner
python3 peer-v07/peer_oracle.py >"$work/peer-oracle.log";cmp "$work/peer-oracle.log" peer-v07/peer-oracle.log
echo PASS independent robust envelope oracle
for p in comparison-v07 comparison-v08;do
 mkdir -p "$work/$p/results";cp "$p/summarize.py" "$work/$p/"
 cp "$p/results/run1.csv" "$p/results/run2.csv" "$work/$p/results/"
 (cd "$work/$p" && python3 summarize.py)
 cmp "$work/$p/results/summary.csv" "$p/results/summary.csv"
 echo "PASS recorded $p aggregate"
done
cp comparison-v08/acceptance.py "$work/comparison-v08/"
(cd "$work/comparison-v08" && python3 acceptance.py)
cmp "$work/comparison-v08/results/latency.csv" comparison-v08/results/latency.csv
echo PASS recorded latency quantiles
mkdir -p "$work/demo/results"
cargo run -p wsg_room_hearing_demo --release --offline --locked -- "$work/demo/results" >"$work/demo.log" 2>&1
cmp "$work/demo/results/hearing.csv" demo/results/hearing.csv
cmp "$work/demo/results/verification.txt" demo/results/verification.txt
cp demo/render.py "$work/demo/"
(cd "$work/demo" && python3 render.py)
cmp "$work/demo/results/hearing-timeline.svg" demo/results/hearing-timeline.svg
echo PASS actual hearing demo and SVG regeneration
python3 - "$root" "$work" <<'PY'
import pathlib,re,sys
p=pathlib.Path(sys.argv[1]);w=pathlib.Path(sys.argv[2])
leans=sorted(p.joinpath('theory').rglob('*.lean'))+[p/'prior-acws/AmortizedCostWaveSharing.lean',p/'prediction-cost/PredictionCostWaveSharing.lean',p/'prior-retention-planner/BellmanPrefix.lean']
counts=[(str(x.relative_to(p)),len(re.findall(r'(?m)^\s*(?:private\s+)?theorem\s+',x.read_text())),len(re.findall(r'(?m)^\s*example\s*[:(]',x.read_text()))) for x in leans]
for x,n,e in counts: print(f'{x}: theorem declarations {n}, example declarations {e}')
print('TOTAL Lean theorem declarations:',sum(x[1] for x in counts))
for kind in ['debug','release']:
 s=(w/f'rust-{kind}.log').read_text()
 matches=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed;',s)
 assert matches and all(b=='0' for a,b in matches)
 print(f'TOTAL Rust {kind} tests passed:',sum(int(a) for a,b in matches))
PY
shasum -a 256 -c peer-v09/FINAL-AUDITED-SHA256.txt
echo PASS final audit identity
echo "Logs: $work"
