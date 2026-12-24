#!/usr/bin/env bash
# E2E harness for BD-296 (§10.9 GATE-FCST-02 strict FIA due-roster audit & FMT-GATEADD-1).
# Emits NDJSON to ${E2E_LOG:-target/e2e/wp08_gate_fcst02.ndjson} with exact keys:
#   ts, bead, step, input_sha256, expected, observed, verdict, exit_code
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT/target/e2e/wp08_gate_fcst02.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

PROBE_BIN="${FCST02_PROBE_BIN:-}"
if [[ -z "$PROBE_BIN" ]]; then
  cargo build -j 1 --locked -q -p fforest-verify --features t-layer --example fcst02_probe || exit 8
  TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
  PROBE_BIN="$TARGET_DIR/debug/examples/fcst02_probe"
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
    "bead": "BD-296",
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
  in_sha="$(sha256_str "BD-296:$step")"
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

run_step "build_roster"     0 '"rows":5'                 "5 sorted FiaSlot rows for 13:2026"
run_step "audit_pass"       0 '"coverage":"1/1"'         "100% strict coverage -> Pass"
run_step "planted_p1_p7"    0 '"controls":7'             "P1-P7 controls pass (Pending/Fail/222/224/225/dup)"
run_step "addendum_kat"     0 '"m_lo":"-21/80"'          "KAT bounds -21/80..39/80, rate 1/2"
run_step "addendum_restate" 0 '"step":"addendum_restate"' "Restated(1) preserves first addendum"
run_step "addendum_240"     8 'FFOREST-REF-240'          "detached/respend/unapproved addendum -> 240, exit 8"
run_step "resolver_rows"    0 '"emitted":"al.fia.plot_grm"' "B3D-WP-13-02 owner-sourced resolver rows"
run_step "seeded_row"       0 '"gate":"GATE-FCST-02"'    "seeded GATE-FCST-02 row verified"

if [[ "$ALL_PASS" -ne 1 ]]; then
  cat "$LOG_PATH" >&2
  exit 8
fi
exit 0
