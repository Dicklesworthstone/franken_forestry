#!/usr/bin/env bash
# §10.6 Cohort scorer & FMT-SETTLE-2 / FMT-SETTLE-1 E2E harness (BD-285).
# Drives settlement_probe over a real scratch ledger covering all 11 required steps,
# writing structured NDJSON to ${E2E_LOG:-target/e2e/wp08_settlement.ndjson}.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

E2E_LOG="${E2E_LOG:-target/e2e/wp08_settlement.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

CARGO_ARGS=(run -q --locked -p fforest-ledger --example settlement_probe --)
if [[ -n "${FFOREST_E2E_TARGET:-}" ]]; then
  CARGO_ARGS=(run -q --locked --target "$FFOREST_E2E_TARGET" -p fforest-ledger --example settlement_probe --)
fi

PASS=1
emit_row() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 -I - "$E2E_LOG" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
log, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-285",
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
  if [[ -n "${SETTLEMENT_PROBE_BIN:-}" && -x "${SETTLEMENT_PROBE_BIN:-}" ]]; then
    out="$("$SETTLEMENT_PROBE_BIN" "$step" 2>&1)" || rc=$?
  else
    out="$(cargo "${CARGO_ARGS[@]}" "$step" 2>&1)" || rc=$?
  fi
  local in_sha
  in_sha="$(sha_of_str "settlement_probe:$step")"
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

run_step "quarter_merge" "units=3,confirmed=true" '
import json, sys; d = json.loads(sys.argv[1])
assert d["units"] == 3 and d["confirmed"] is True
'
run_step "sub_quarter_slice" "units=4,tail=1,diagnostic_226=226" '
import json, sys; d = json.loads(sys.argv[1])
assert d["units"] == 4 and d["tail_len"] == 1 and d["diagnostic_gate_code"] == 226
'
run_step "fixed_episode_sim" "units=4,sim=true" '
import json, sys; d = json.loads(sys.argv[1])
assert d["units"] == 4 and d["sim"] is True
'
run_step "race_missing_kat" "d_mean=-0.2,x=0.4,lambda=0,log_e=0" '
import json, sys; d = json.loads(sys.argv[1])
assert abs(d["d_mean"] - (-0.2)) < 1e-12 and abs(d["x"] - 0.4) < 1e-12 and d["lambda"] == 0.0 and d["log_e"] == 0.0
'
run_step "replay_idempotent" "same_digest=true,seq_delta=0" '
import json, sys; d = json.loads(sys.argv[1])
assert d["same_digest"] is True and d["seq_delta"] == 0
'
run_step "changed_evidence_219" "code=219,exit=8" '
import json, sys; d = json.loads(sys.argv[1])
assert d["code"] == 219 and d["exit"] == 8
'
run_step "refold_mismatch_219" "code=219,exit=8" '
import json, sys; d = json.loads(sys.argv[1])
assert d["code"] == 219 and d["exit"] == 8
'
run_step "span_breach_231" "code=231,exit=3" '
import json, sys; d = json.loads(sys.argv[1])
assert d["code"] == 231 and d["exit"] == 3
'
run_step "empty_unit_218" "code=218,exit=8" '
import json, sys; d = json.loads(sys.argv[1])
assert d["code"] == 218 and d["exit"] == 8
'
run_step "manifest_mismatch_229" "code=229,exit=3" '
import json, sys; d = json.loads(sys.argv[1])
assert d["code"] == 229 and d["exit"] == 3
'
run_step "decode_v1" "version=1,pool_code=229,roundtrip=true" '
import json, sys; d = json.loads(sys.argv[1])
assert d["version"] == 1 and d["pool_code"] == 229 and d["roundtrip"] is True
'

python3 -I - "$E2E_LOG" <<'PY'
import json, sys
rows = [json.loads(ln) for ln in open(sys.argv[1], encoding="utf-8")]
assert len(rows) == 11, f"expected 11 NDJSON rows, got {len(rows)}"
req = {"ts", "bead", "step", "input_sha256", "expected", "observed", "verdict", "exit_code"}
for r in rows:
    assert set(r.keys()) == req
    assert r["bead"] == "BD-285"
    assert r["verdict"] == "pass", f"failed step: {r}"
print(f"wp08_settlement.sh: {len(rows)}/11 NDJSON steps passed -> {sys.argv[1]}")
PY

[[ "$PASS" -eq 1 ]]
