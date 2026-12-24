#!/usr/bin/env bash
# §10.5 Lane power, computed gate_eligible, and FMT-CALCERT-1 E2E harness (BD-283).
# Drives power_probe over a scratch ledger, writing structured NDJSON to
# ${E2E_LOG:-target/e2e/wp08_power_calcert.ndjson}.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

E2E_LOG="${E2E_LOG:-target/e2e/wp08_power_calcert.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

CARGO_ARGS=(run -q --locked -p fforest-ledger --example power_probe --)
if [[ -n "${FFOREST_E2E_TARGET:-}" ]]; then
  CARGO_ARGS=(run -q --locked --target "$FFOREST_E2E_TARGET" -p fforest-ledger --example power_probe --)
fi

PASS=1
emit_row() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 -I - "$E2E_LOG" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
log, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-283",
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

run_step() {
  local step="$1" expected="$2" check_py="$3"
  local out="" rc=0
  if [[ -n "${POWER_PROBE_BIN:-}" && -x "${POWER_PROBE_BIN:-}" ]]; then
    out="$("$POWER_PROBE_BIN" "$step" 2>&1)" || rc=$?
  else
    out="$(cargo "${CARGO_ARGS[@]}" "$step" 2>&1)" || rc=$?
  fi
  local in_sha
  in_sha="$(sha_of_str "power_probe:$step")"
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

run_step "power_kats" "fixed_n_02=155,mde_100=0.25,q8_wealth=17.1,breach=0.727" '
import json, sys; d = json.loads(sys.argv[1])
assert d["fixed_n_02"] == 155 and abs(d["mde_100"] - 0.25) < 0.005
assert abs(d["q8_wealth"] - 17.1) < 0.05 and abs(d["breach_400"] - 0.727) < 0.001
'
run_step "short_lane_226" "code=226,exit=3,what_raw_n,fix_hint_projected" '
import json, sys; d = json.loads(sys.argv[1])
assert d["code"] == 226 and d["exit"] == 3 and "raw n=300 < n_req=546" in d["what"] and d["fix_hint"].startswith("projected ")
'
run_step "hand_set_232" "flag_232=232,elig_232=232,tampered_232=232" '
import json, sys; d = json.loads(sys.argv[1])
assert d["flag_code"] == 232 and d["elig_code"] == 232 and d["tampered_code"] == 232
'
run_step "anytime_fixed_n_230" "code=230,exit=3,allocated_ok=true" '
import json, sys; d = json.loads(sys.argv[1])
assert d["code"] == 230 and d["exit"] == 3 and d["allocated_ok"] is True
'
run_step "validation_only_181" "exit=3,ref181=true" '
import json, sys; d = json.loads(sys.argv[1])
assert d["exit"] == 3 and d["ref181"] is True
'
run_step "five_cert_fixtures" "positive=Issued,under=NotWithinTolerance,quiet=NotWithinTolerance,over=NotWithinTolerance,subgroup=NotWithinTolerance" '
import json, sys; d = json.loads(sys.argv[1])
assert d["positive"] == "Issued" and d["under"] == "NotWithinTolerance" and d["quiet"] == "NotWithinTolerance"
assert d["over"] == "NotWithinTolerance" and d["subgroup"] == "NotWithinTolerance"
'
run_step "suspension" "active=1,diagnostic_keeps=1,alarm_suspends=0,open_case_suspends=0,expired=0" '
import json, sys; d = json.loads(sys.argv[1])
assert d["active"] == 1 and d["diagnostic_keeps"] == 1 and d["alarm_suspends"] == 0 and d["open_case_suspends"] == 0 and d["expired"] == 0
'

python3 -I - "$E2E_LOG" <<'PY'
import json, sys
rows = [json.loads(ln) for ln in open(sys.argv[1], encoding="utf-8")]
assert len(rows) == 7, f"expected 7 NDJSON rows, got {len(rows)}"
req = {"ts", "bead", "step", "input_sha256", "expected", "observed", "verdict", "exit_code"}
for r in rows:
    assert set(r.keys()) == req
    assert r["bead"] == "BD-283"
    assert r["verdict"] == "pass", f"failed step: {r}"
print(f"wp08_power_calcert.sh: {len(rows)}/7 NDJSON steps passed -> {sys.argv[1]}")
PY

[[ "$PASS" -eq 1 ]]
