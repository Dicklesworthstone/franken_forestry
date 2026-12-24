#!/usr/bin/env bash
# §10.6 InvestigationCase (FMT-INVCASE-1) E2E harness (BD-276).
# Drives investigate_probe over a real scratch ledger covering all 15 steps:
# arm, alarm, open, idempotent open, probes, agent 330/7, bad-sig 247/7,
# HypothesisAdded 3/20->1/10 & 3/20->1/8 & 6/100->490 & missing->490,
# Recalibrated (229 pool), DataDefect, FalseAlarmLogged, Rearm (epoch 1), double-close 110/2.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

E2E_LOG="${E2E_LOG:-target/e2e/investigate.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

CARGO_ARGS=(run -q --locked -p fforest-ledger --example investigate_probe --)
if [[ -n "${FFOREST_E2E_TARGET:-}" ]]; then
  CARGO_ARGS=(run -q --locked --target "$FFOREST_E2E_TARGET" -p fforest-ledger --example investigate_probe --)
fi

PASS=1
emit_row() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 -I - "$E2E_LOG" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
log, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-276",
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
  if [[ -n "${INVESTIGATE_PROBE_BIN:-}" && -x "${INVESTIGATE_PROBE_BIN:-}" ]]; then
    out="$("$INVESTIGATE_PROBE_BIN" "$step" 2>&1)" || rc=$?
  else
    out="$(cargo "${CARGO_ARGS[@]}" "$step" 2>&1)" || rc=$?
  fi
  local in_sha
  in_sha="$(sha_of_str "investigate_probe:$step")"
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

run_step "lifecycle_core" "open_idempotent,probes=2,agent_330_exit_7,bad_sig_247_exit_7" '
import json, sys
d = json.loads(sys.argv[1])
assert d["open_idempotent"] is True and d["probes"] == 2
assert d["agent_close_code"] == 330 and d["agent_close_exit"] == 7
assert d["bad_sig_code"] == 247 and d["bad_sig_exit"] == 7
'

run_step "hypothesis_kats" "floor_1_20=1/10,floor_1_10=1/8,refuse_6_100=490,refuse_missing=490" '
import json, sys
d = json.loads(sys.argv[1])
assert d["floor_1_20_h0_prime"] == "1/10"
assert d["floor_1_10_h0_prime"] == "1/8"
assert d["refuse_6_100"] == 490 and d["refuse_missing_catch_all"] == 490
'

run_step "dispositions_and_rearm" "pool_229,double_close_110_exit_2,rearm_epoch=1,data_defect_superseded=1" '
import json, sys
d = json.loads(sys.argv[1])
assert d["pool_refusal"] == 229
assert d["double_close_code"] == 110 and d["double_close_exit"] == 2
assert d["rearm_epoch"] == 1 and d["data_defect_superseded"] == 1
'

python3 -I - "$E2E_LOG" <<'PY'
import json, sys
rows = [json.loads(ln) for ln in open(sys.argv[1], encoding="utf-8")]
assert len(rows) == 3, f"expected 3 NDJSON rows, got {len(rows)}"
req = {"ts", "bead", "step", "input_sha256", "expected", "observed", "verdict", "exit_code"}
for r in rows:
    assert set(r.keys()) == req, f"bad keys: {r.keys()}"
    assert r["bead"] == "BD-276"
    assert r["verdict"] == "pass", f"failed step: {r}"
print(f"investigate.sh: {len(rows)}/3 NDJSON steps passed -> {sys.argv[1]}")
PY

[[ "$PASS" -eq 1 ]]
