#!/usr/bin/env bash
# E2E harness for BD-293 (§10.9 GATE-CAL-01 run & record, GATE-GYM-RESTORE-01 alias).
# Emits NDJSON to ${E2E_LOG:-target/e2e/wp08_gate_cal01.ndjson} with exact keys:
#   ts, bead, step, input_sha256, expected, observed, verdict, exit_code
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT/target/e2e/wp08_gate_cal01.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

PROBE_BIN="${CAL01_PROBE_BIN:-}"
if [[ -z "$PROBE_BIN" ]]; then
  cargo build -j 1 --locked -q -p fforest-verify --features t-layer --example cal01_probe || exit 8
  TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
  PROBE_BIN="$TARGET_DIR/debug/examples/cal01_probe"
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
    "bead": "BD-293",
    "step": step,
    "input_sha256": in_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}
with open(log_path, "a", encoding="utf-8") as fh:
    fh.write(json.dumps(row, separators=(",", ":")) + "\n")
PY
}

ALL_PASS=1

run_step() {
  local step="$1"
  local want_rc="$2"
  local want_sub="$3"
  local expected="$4"
  local in_sha
  in_sha="$(sha256_str "BD-293:$step")"
  local out=""
  local rc=0
  out="$("$PROBE_BIN" "$step" 2>&1)" || rc=$?
  local verdict="fail"
  if [[ "$rc" -eq "$want_rc" && "$out" == *"$want_sub"* ]]; then
    verdict="pass"
  else
    ALL_PASS=0
  fi
  append_ndjson "$step" "$in_sha" "$expected" "$out" "$verdict" "$rc"
}

run_step "pass"      0 '"verdict":"Pass"'    "S 400/410/395, S' 320/330/300 -> Pass"
run_step "band_low"  0 '"verdict":"Fail"'    "S 374 -> Fail"
run_step "foil_high" 0 '"verdict":"Fail"'    "S' 350 -> Fail"
run_step "missing"   0 '"verdict":"Pending"' "missing foil forecast -> Pending"
run_step "tampered"  8 'FFOREST-REF-218'     "tampered stated total -> 218, exit 8"
run_step "alias"     8 'FFOREST-REF-240'     "GATE-GYM-RESTORE-01 alias refused 240, exit 8"

if [[ "$ALL_PASS" -ne 1 ]]; then
  cat "$LOG_PATH" >&2
  exit 8
fi
exit 0
