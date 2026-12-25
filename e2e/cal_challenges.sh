#!/usr/bin/env bash
# E2E harness for BD-882 (§10.9 GATE-CAL challenge conditions and scored targets in sealed worlds).
# Emits one NDJSON line per step to ${E2E_LOG:-target/e2e/cal_challenges.ndjson}.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT/target/e2e/cal_challenges.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

PROBE_BIN="${CAL_CHALLENGES_PROBE_BIN:-}"
if [[ -z "$PROBE_BIN" ]]; then
  cargo build -j 1 --locked -q -p fforest-cli --example cal_challenges_probe || exit 8
  TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
  PROBE_BIN="$TARGET_DIR/debug/examples/cal_challenges_probe"
fi

KAT_SHA="81ea35d9a409fbe125d30a49fdd8b287f8d755b246c713dca0c886b718f9481a"

append_ndjson() {
  python3 -I - "$LOG_PATH" "$1" "$2" "$3" "$4" "$5" "$6" <<'PY'
import datetime, json, sys
log_path, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-882",
    "step": step,
    "input_sha256": in_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}
line = json.dumps(row, separators=(",", ":"))
with open(log_path, "a", encoding="utf-8") as fh:
    fh.write(line + "\n")
print(line)
PY
}

FAIL=0
run_step() {
  local step="$1"
  local want="$2"
  local out rc=0
  out="$("$PROBE_BIN" "$step" 2>&1)" || rc=$?
  if [[ "$rc" -eq 0 && "$out" == *'"ok":true'* ]]; then
    append_ndjson "$step" "$KAT_SHA" "$want" "$out" "pass" "$rc"
  else
    append_ndjson "$step" "$KAT_SHA" "$want" "$out" "fail" "$rc"
    FAIL=8
  fi
}

run_step "mortality" "cum_hazard_ratio=2.0"
run_step "haul_shock" "pre=3520,post=3320"
run_step "mill_closure" "closed=mill-alpha,post=3280"
run_step "sealed_read" "sealer=3280,agent_refusal=601"

exit "$FAIL"
