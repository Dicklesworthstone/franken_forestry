#!/usr/bin/env bash
# E2E harness for BD-811 (§29.8 bare fforest explain <typed-id>).
# Emits one NDJSON line per step to ${E2E_LOG:-target/e2e/explain.ndjson}.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT/target/e2e/explain.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

PROBE_BIN="${EXPLAIN_PROBE_BIN:-}"
if [[ -z "$PROBE_BIN" ]]; then
  cargo build -j 1 --locked -q -p fforest-cli --example explain_probe || exit 8
  TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
  PROBE_BIN="$TARGET_DIR/debug/examples/explain_probe"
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
    "bead": "BD-811",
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
check_step() {
  local step="$1"
  local input="$2"
  local world="$3"
  local mode="$4"
  local want_rc="$5"
  local want_sub="$6"
  local forbid_sub="$7"
  local out rc=0
  out="$("$PROBE_BIN" "$input" "$world" "$mode" 2>&1)" || rc=$?
  local in_sha
  in_sha="$(sha256_str "BD-811:$step:$input")"
  if [[ "$rc" -eq "$want_rc" && "$out" == *"$want_sub"* && ( -z "$forbid_sub" || "$out" != *"$forbid_sub"* ) ]]; then
    append_ndjson "$step" "$in_sha" "rc=$want_rc,$want_sub" "$out" "pass" "$rc"
  else
    append_ndjson "$step" "$in_sha" "rc=$want_rc,$want_sub" "$out" "fail" "$rc"
    FAIL=8
  fi
}

D10="1010101010101010101010101010101010101010101010101010101010101010"
D55="5555555555555555555555555555555555555555555555555555555555555555"
D66="6666666666666666666666666666666666666666666666666666666666666666"
D44="4444444444444444444444444444444444444444444444444444444444444444"

check_step "refusal_492" "FFOREST-REF-492" "" "" 0 '"name":"ClaimAboveCeiling"' ""
check_step "refusal_bare_492" "492" "" "" 0 '"name":"ClaimAboveCeiling"' ""
check_step "dispatch_claim" "C-$D10" "sim:w1" "" 0 '"verb":"claim why"' ""
check_step "dispatch_col" "COL-col-1" "sim:w1" "" 0 '"verb":"forest regime explain"' ""
check_step "dispatch_eff" "EFF-$D10" "sim:w1" "" 0 '"verb":"effect show"' ""
check_step "dispatch_occ" "OCC-$D10" "sim:w1" "" 0 '"verb":"effect show"' ""
check_step "dispatch_job" "JOB-job-1" "" "" 0 '"verb":"job status"' ""
check_step "dispatch_rec" "REC-$D10" "sim:w1" "" 0 '"verb":"gym receipt show"' ""
check_step "dispatch_camp" "CAMP-$D10" "sim:w1" "" 0 '"verb":"gym campaign status"' ""
check_step "decode_no_explain_fc" "FC-$D10" "" "" 0 '"type_name":"ForecastId"' ""
check_step "kind_mismatch_110" "C-$D55" "sim:w1" "kind_mismatch" 2 '"FFOREST-REF-110"' ""
check_step "cert_non_plan_110" "CERT-$D66" "sim:w1" "cert_non_plan" 2 '"FFOREST-REF-110"' ""
check_step "cert_plan_322_no_leak" "CERT-$D44" "sim:w1" "cert_plan" 2 '"FFOREST-REF-322"' "schedule explain"
check_step "locked_plan_322_no_leak" "PLAN-$D10" "sim:w1" "" 2 '"FFOREST-REF-322"' "plan show"
check_step "dropped_slot_110" "SLOT-1234567890ab" "" "" 2 '"FFOREST-REF-110"' ""

exit "$FAIL"
