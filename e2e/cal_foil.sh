#!/usr/bin/env bash
# E2E harness for BD-881 (§10.9 GATE-CAL-01 single-global-posterior foil arm).
# Emits NDJSON lines to stdout (and ${E2E_LOG:-target/e2e/cal_foil.ndjson}) with exact keys:
#   ts, bead, step, input_sha256, expected, observed, verdict, exit_code
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT/target/e2e/cal_foil.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

PROBE_BIN="${CAL_FOIL_PROBE_BIN:-}"
if [[ -z "$PROBE_BIN" ]]; then
  cargo build -j 1 --locked -q -p fforest-ledger --example cal_foil_probe || exit 8
  TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
  PROBE_BIN="$TARGET_DIR/debug/examples/cal_foil_probe"
fi

KAT_SHA="$(python3 -I - "$ROOT/crates/fforest-verify/tests/fixtures/cal_foil/cal_foil_kat.json" <<'PY'
import hashlib, sys
print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())
PY
)"

append_ndjson() {
  python3 -I - "$LOG_PATH" "$1" "$2" "$3" "$4" "$5" "$6" <<'PY'
import datetime, json, sys
log_path, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-881",
    "step": step,
    "input_sha256": in_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}
line = json.dumps(row, separators=(",", ":"))
print(line)
with open(log_path, "a", encoding="utf-8") as fh:
    fh.write(line + "\n")
PY
}

ALL_PASS=1

run_step() {
  local step="$1"
  local want_rc="$2"
  local want_sub="$3"
  local expected="$4"
  local out=""
  local rc=0
  out="$("$PROBE_BIN" "$step" 2>&1)" || rc=$?
  local verdict="fail"
  if [[ "$rc" -eq "$want_rc" && "$out" == *"$want_sub"* ]]; then
    verdict="pass"
  else
    ALL_PASS=0
  fi
  append_ndjson "$step" "$KAT_SHA" "$expected" "$out" "$verdict" "$rc"
}

run_step "kat_weights"  0 '"w0":0.437823499114202'  "conjugate weights match closed form <= 1e-12 rel"
run_step "kat_interval" 0 '"q10":-0.676128922916'   "predictive [q10,q90] match closed form <= 1e-9 abs"
run_step "plan_digest"  0 '"step":"plan_digest"'    "procedure digest matches CalRunPlan.foil()"
run_step "register"     0 '{"Interval":{"level":"4/5"}}' "ForecastRecord.scoring is Interval 4/5"
run_step "tampered_kat" 8 'FFOREST-REF-218'         "tampered cal-foil-kat refuses 218, exit 8"

if [[ "$ALL_PASS" -ne 1 ]]; then
  exit 8
fi
exit 0
