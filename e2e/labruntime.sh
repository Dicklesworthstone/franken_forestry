#!/usr/bin/env bash
# BD-074 e2e: INV-CX-5 LabRuntime protocol suite (seeds 0..=999) with BD-061 CAS +
# BD-062 CellJournal checkpoints, crash-point interruption, recovery, restart identity,
# and all 9 planted-defect harness self-tests.
# Run from repo root: bash e2e/labruntime.sh
# Writes NDJSON lines to ${E2E_LOG:-target/e2e/labruntime.ndjson} and stdout.
# Exit 0 iff all steps pass, 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG="${E2E_LOG:-target/e2e/labruntime.ndjson}"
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
    "bead": "BD-074",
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

run_cargo() {
  CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test --locked -j 1 "$@"
}

# 1. Runtime-side LabRuntime structured-concurrency suite (seeds 0..=999 + self-tests).
RT_SHA="$(sha_file "$ROOT/crates/fforest-runtime/tests/labruntime_protocol.rs")"
set +e
OUT1="$(run_cargo -p fforest-runtime --test labruntime_protocol 2>&1)"
RC1=$?
set -e
if [ "$RC1" -eq 0 ] && printf '%s' "$OUT1" | grep -qF 'test result: ok.'; then V1="pass"; else V1="fail"; fi
emit "runtime_labruntime_seeds_0_999" "$RT_SHA" "exit 0, all 1000 LabRuntime seeds and runtime self-tests pass" "$OUT1" "$V1" "$RC1"

# 2. Full BD-074 INV-CX-5 ledger checkpoint + crash-interrupt + recovery suite (seeds 0..=999).
set +e
OUT2="$(run_cargo -p fforest-ledger --test labruntime_protocol -- labruntime::protocol_seeds_0_999 --exact 2>&1)"
RC2=$?
set -e
SUM_SHA="$(sha_file "$ROOT/target/labruntime/summary.json")"
if [ "$RC2" -eq 0 ] && [ -f "$ROOT/target/labruntime/summary.json" ] && grep -qF '"seeds_run":1000' "$ROOT/target/labruntime/summary.json"; then
  V2="pass"
else
  V2="fail"
fi
emit "protocol_seeds_0_999" "$SUM_SHA" "exit 0, summary.json shows seeds_run=1000 and 0 failures across all classes" "$OUT2" "$V2" "$RC2"

# 3. Every harness self-test proving planted defects fail cleanly and independently.
SELF_TESTS=(
  detects_leaked_scope
  detects_partial_publish
  detects_lost_checkpoint
  detects_persisted_output
  checkpoint_record_body
  interrupt_each_crash_point
  detects_replay_mismatch
  classes_independent
  summary_p8
)
LEDGER_SHA="$(sha_file "$ROOT/crates/fforest-ledger/tests/labruntime_protocol.rs")"
for t in "${SELF_TESTS[@]}"; do
  set +e
  OUTT="$(run_cargo -p fforest-ledger --test labruntime_protocol -- "labruntime::$t" --exact 2>&1)"
  RCT=$?
  set -e
  if [ "$RCT" -eq 0 ] && printf '%s' "$OUTT" | grep -qF "labruntime::$t ... ok"; then
    VT="pass"
  else
    VT="fail"
  fi
  emit "selftest_$t" "$LEDGER_SHA" "exit 0, harness self-test $t detects planted defect cleanly" "$OUTT" "$VT" "$RCT"
done

if [ "$FAIL" -ne 0 ]; then
  exit 8
fi
exit 0
