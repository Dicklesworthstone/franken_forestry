#!/usr/bin/env bash
# BD-075 e2e: INV-CX-3 fixed-order determinism across 1/2/4/8 workers over 100 replicates,
# 4-worker spawn/join latency benchmark on asupersync =0.7.0 against E113 (UA-ASUP-3),
# and planning/repro/r4_p5_checks.py INV-CX-3 arithmetic cross-check.
# Run from repo root: bash e2e/fixed_order.sh
# Writes NDJSON lines to ${E2E_LOG:-target/e2e/fixed_order.ndjson} and stdout.
# Exit 0 iff all steps pass, 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG="${E2E_LOG:-target/e2e/fixed_order.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FAIL=0

emit() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts line
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  line="$(python3 -I - "$ts" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import json, sys
print(json.dumps({
    "ts": sys.argv[1],
    "bead": "BD-075",
    "step": sys.argv[2],
    "input_sha256": sys.argv[3],
    "expected": sys.argv[4],
    "observed": sys.argv[5],
    "verdict": sys.argv[6],
    "exit_code": int(sys.argv[7]),
}, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
PY
)"
  printf '%s\n' "$line" | tee -a "$LOG"
  if [ "$verdict" != "pass" ]; then
    FAIL=1
  fi
}

sha_file() {
  if [ -f "$1" ]; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    printf '0000000000000000000000000000000000000000000000000000000000000000'
  fi
}

# 1. Determinism & schema tests across 1, 2, 4, 8 workers (100 replicates x 5 repeats).
TEST_SHA="$(sha_file "$ROOT/crates/fforest-runtime/tests/fixed_order.rs")"
set +e
OUT1="$(CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 cargo test --locked -j 1 -p fforest-runtime --test fixed_order 2>&1)"
RC1=$?
set -e
if [ "$RC1" -eq 0 ] && printf '%s' "$OUT1" | grep -qF 'test result: ok.'; then V1="pass"; else V1="fail"; fi
emit "fixed_order_tests" "$TEST_SHA" "exit 0, identical digest at 1/2/4/8 workers, non-associative order preserved, 0 HashMap in runtime" "$OUT1" "$V1" "$RC1"

# 2. Spawn-cost benchmark on asupersync =0.7.0 at 4 workers.
set +e
OUT2="$(CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 cargo bench --locked -j 1 -p fforest-runtime --bench spawn_cost 2>&1)"
RC2=$?
set -e
BENCH_FILE="$ROOT/target/bench/spawn_cost.json"
BENCH_SHA="$(sha_file "$BENCH_FILE")"
if [ "$RC2" -eq 0 ] && [ -f "$BENCH_FILE" ] && grep -qF '"p50_spawn_ns"' "$BENCH_FILE" && grep -qF '"p50_join_ns"' "$BENCH_FILE"; then
  OBS2="$(cat "$BENCH_FILE")"
  V2="pass"
else
  OBS2="$OUT2"
  V2="fail"
fi
emit "spawn_cost_bench" "$BENCH_SHA" "exit 0, target/bench/spawn_cost.json written with p50_spawn_ns and p50_join_ns" "$OBS2" "$V2" "$RC2"

# 3. Repro cross-check for INV-CX-3 arithmetic derivation.
REPRO_SHA="$(sha_file "$ROOT/planning/repro/r4_p5_checks.py")"
set +e
OUT3="$(python3 -I "$ROOT/planning/repro/r4_p5_checks.py" 2>&1)"
RC3=$?
set -e
INV_LINE="$(printf '%s\n' "$OUT3" | grep -F 'INV-CX-3' || true)"
if printf '%s' "$INV_LINE" | grep -qF 'PASS INV-CX-3'; then
  V3="pass"
  RC3_EFF=0
else
  V3="fail"
  RC3_EFF="$RC3"
fi
emit "r4_p5_inv_cx_3_check" "$REPRO_SHA" "PASS INV-CX-3 7.5M tasks derivation" "${INV_LINE:-$OUT3}" "$V3" "$RC3_EFF"

if [ "$FAIL" -ne 0 ]; then
  exit 8
fi
exit 0
