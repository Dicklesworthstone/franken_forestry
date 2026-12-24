#!/usr/bin/env bash
# §10.6 SequentialPit E2E harness (BD-275, B3D-WP-08-31).
# Runs seqpit_probe over 4 deterministic fixtures plus verbatim DERIVATION check against
# planning/repro/cal_gates.py, writing structured NDJSON to ${E2E_LOG:-target/e2e/wp08_seqpit.ndjson}.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

E2E_LOG="${E2E_LOG:-target/e2e/wp08_seqpit.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

CARGO_ARGS=(run -q --locked -p fforest-verify --features t-layer --example seqpit_probe --)
if [[ -n "${FFOREST_E2E_TARGET:-}" ]]; then
  CARGO_ARGS=(run -q --locked --target "$FFOREST_E2E_TARGET" -p fforest-verify --features t-layer --example seqpit_probe --)
fi

PASS=1
emit_row() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 -I - "$E2E_LOG" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
log, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-275",
    "step": step,
    "input_sha256": in_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}
with open(log, "a", encoding="utf-8") as fh:
    fh.write(json.dumps(row, sort_keys=True, separators=(",", ":")) + "\n")
PY
}

sha_of_str() {
  printf '%s' "$1" | python3 -I -c 'import hashlib,sys; print(hashlib.sha256(sys.stdin.buffer.read()).hexdigest())'
}

sha_of_file() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

run_fixture() {
  local step="$1" expected="$2" check_py="$3"
  local out="" rc=0
  if [[ -n "${SEQPIT_PROBE_BIN:-}" && -x "${SEQPIT_PROBE_BIN:-}" ]]; then
    out="$("$SEQPIT_PROBE_BIN" "$step" 2>&1)" || rc=$?
  else
    out="$(cargo "${CARGO_ARGS[@]}" "$step" 2>&1)" || rc=$?
  fi
  local in_sha
  in_sha="$(sha_of_str "seqpit_probe:$step")"
  local verdict="fail"
  if [[ "$rc" -eq 0 ]]; then
    if python3 -I -c "$check_py" "$out" >/dev/null 2>&1; then
      verdict="pass"
    else
      PASS=0
    fi
  else
    PASS=0
  fi
  emit_row "$step" "$in_sha" "$expected" "$out" "$verdict" "$rc"
}

run_fixture "atoms" "u0=0.25,u_half=0.5,u1=0.75,coverage=100,seqpit=200,cusum_h=6.25,HYPOTHESIS" '
import json, sys
d = json.loads(sys.argv[1])
assert abs(d["u0"] - 0.25) < 1e-6 and abs(d["u_half"] - 0.5) < 1e-6 and abs(d["u1"] - 0.75) < 1e-6
assert d["coverage_thr"] == 100 and d["seqpit_thr"] == 200 and d["cusum_k"] == 0.5 and d["cusum_h"] == 6.25
assert "HYPOTHESIS" in d["latency"]
'

run_fixture "null24" "24_units_certifying_no_alarm" '
import json, sys
d = json.loads(sys.argv[1])
assert d["units"] == 24 and d["alarmed"] is False and d["status"] == "Certifying"
'

run_fixture "shift1sd" "planted_1sd_shift_alarms_at_200" '
import json, sys
d = json.loads(sys.argv[1])
assert d["alarmed"] is True and 1 <= d["first_alarm_block"] <= 80
'

run_fixture "repeated_diagnostic" "repeated_pit_stays_Diagnostic_flat_10bin_hist" '
import json, sys
d = json.loads(sys.argv[1])
assert d["status"] == "Diagnostic" and d["validity"] == "Diagnostic" and d["hist_10"] == [2]*10
'

# Step 5: B3D-WP-08-31 verbatim DERIVATION check against planning/repro/cal_gates.py
cal_out=""
cal_rc=0
cal_out="$(python3 -I planning/repro/cal_gates.py 2>&1)" || cal_rc=$?
cal_sha="$(sha_of_file planning/repro/cal_gates.py)"
cal_verdict="fail"
if [[ "$cal_rc" -eq 0 ]]; then
  if python3 -I - "$cal_out" <<'PY'
import sys
out = sys.argv[1]
required = [
    "CUSUM k=0.5, T=24: h for P(alarm) <= 0.01 is 6.25 (20000 null runs)",
    "PIT pair null false alarms over 24 blocks: 0 of 4000",
    "PIT planted location 0.5 sd: median alarm block 49, 90th pct 54",
    "PIT planted location 1 sd: median alarm block 28, 90th pct 29",
    "PIT planted forecast sd 0.7x true: median alarm block 65, 90th pct 73",
]
for line in required:
    assert line in out, f"missing expected cal_gates.py line: {line}"
PY
  then
    cal_verdict="pass"
  else
    PASS=0
  fi
else
  PASS=0
fi
emit_row "cal_gates_derivation" "$cal_sha" "5_verbatim_cal_gates_monitors_lines" "$(printf '%s' "$cal_out" | tail -n 6 | tr '\n' ';')" "$cal_verdict" "$cal_rc"

python3 -I - "$E2E_LOG" <<'PY'
import json, sys
rows = [json.loads(ln) for ln in open(sys.argv[1], encoding="utf-8")]
assert len(rows) == 5, f"expected 5 NDJSON rows, got {len(rows)}"
req = {"ts", "bead", "step", "input_sha256", "expected", "observed", "verdict", "exit_code"}
for r in rows:
    assert set(r.keys()) == req, f"bad keys: {r.keys()}"
    assert r["bead"] == "BD-275"
    assert r["verdict"] == "pass", f"failed step: {r}"
print(f"wp08_seqpit.sh: {len(rows)}/5 NDJSON steps passed -> {sys.argv[1]}")
PY

[[ "$PASS" -eq 1 ]]
