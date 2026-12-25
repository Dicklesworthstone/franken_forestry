#!/usr/bin/env bash
# E2E harness for BD-886 (§14.8 KILL-GROW-COST M1 exact W_request inequality and unarmed kill export).
# Emits one NDJSON line per step to ${E2E_LOG:-e2e/logs/kill_grow_cost_m1.jsonl}.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT/e2e/logs/kill_grow_cost_m1.jsonl}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

PROBE_BIN="${KILL_GROW_COST_PROBE_BIN:-}"
if [[ -z "$PROBE_BIN" ]]; then
  cargo build -j 1 --locked -q -p fforest-verify --features t-layer --example kill_grow_cost_probe || exit 8
  TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
  PROBE_BIN="$TARGET_DIR/debug/examples/kill_grow_cost_probe"
fi

sha256_str() {
  python3 -I - "$1" <<'PY'
import hashlib, sys
print(hashlib.sha256(sys.argv[1].encode()).hexdigest())
PY
}

append_ndjson() {
  python3 -I - "$LOG_PATH" "$1" "$2" "$3" "$4" "$5" "$6" <<'PY'
import datetime, json, sys
log_path, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-886",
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
run_probe_step() {
  local step="$1"
  local expected_sub="$2"
  local expected_desc="$3"
  local out rc=0
  out="$("$PROBE_BIN" "$step" 2>&1)" || rc=$?
  local in_sha
  in_sha="$(sha256_str "BD-886:$step")"
  if [[ "$rc" -eq 0 && "$out" == *"$expected_sub"* ]]; then
    append_ndjson "$step" "$in_sha" "$expected_desc" "$out" "pass" "$rc"
  else
    append_ndjson "$step" "$in_sha" "$expected_desc" "$out" "fail" "$rc"
    FAIL=8
  fi
}

run_probe_step "c_buck" '"c_buck_us":"2.000"' "c_buck=2.000us"
run_probe_step "t_table" '"t_table_s":"4.68"' "t_table=4.68s,shared=3.744s"
run_probe_step "c_rec_record" '"c_rec_ns":100' "bd157 c_rec=100ns"
run_probe_step "w_request" '"w_request_core_h":"17.45"' "W=17.45core-h,cutoff=220.7ns"
run_probe_step "decision" '"fired":false' "decision logged (held)"
run_probe_step "entry" '"ok":true' "decision entry & unarmed KillAssessment exported"

exit "$FAIL"
