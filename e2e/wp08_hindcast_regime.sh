#!/usr/bin/env bash
# §10.8 G-FCST-4 hindcast (228, NL-12) and G-FCST-5 mixed-regime (230, ADR-FCST-04) E2E harness (BD-284).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

E2E_LOG="${E2E_LOG:-target/e2e/wp08_hindcast_regime.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

CARGO_ARGS=(run -q --locked -p fforest-ledger --example regime_probe --)
if [[ -n "${FFOREST_E2E_TARGET:-}" ]]; then
  CARGO_ARGS=(run -q --locked --target "$FFOREST_E2E_TARGET" -p fforest-ledger --example regime_probe --)
fi

PASS=1
emit_row() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 -I - "$E2E_LOG" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
log, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-284",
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
  if [[ -n "${REGIME_PROBE_BIN:-}" && -x "${REGIME_PROBE_BIN:-}" ]]; then
    out="$("$REGIME_PROBE_BIN" "$step" 2>&1)" || rc=$?
  else
    out="$(cargo "${CARGO_ARGS[@]}" "$step" 2>&1)" || rc=$?
  fi
  local in_sha
  in_sha="$(sha_of_str "regime_probe:$step")"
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

run_step "replay_settle" "replay_is_hindcast=true,split_len=64" '
import json, sys; d = json.loads(sys.argv[1])
assert d["replay_is_hindcast"] is True and len(d["split_hex"]) == 64
'
run_step "offer_as_prospective_228" "code=228,exit=3,late_code=228,nl12=true" '
import json, sys; d = json.loads(sys.argv[1])
assert d["code"] == 228 and d["exit"] == 3 and d["late_code"] == 228 and d["nl12"] is True
'
run_step "claim_hindcast_only" "hindcast_only=true,within_tolerance=false,validated=false" '
import json, sys; d = json.loads(sys.argv[1])
assert d["hindcast_only"] is True and d["within_tolerance"] is False and d["validated"] is False
'
run_step "mixed_regime_230" "fixed_on_anytime=230,anytime_on_fixed=230,exit=3" '
import json, sys; d = json.loads(sys.argv[1])
assert d["fixed_on_anytime"] == 230 and d["anytime_on_fixed"] == 230 and d["exit"] == 3
'
run_step "separate_gym_ok" "separate_study_ok=true" '
import json, sys; d = json.loads(sys.argv[1])
assert d["separate_study_ok"] is True
'

python3 -I - "$E2E_LOG" <<'PY'
import json, sys
rows = [json.loads(ln) for ln in open(sys.argv[1], encoding="utf-8")]
assert len(rows) == 5, f"expected 5 NDJSON rows, got {len(rows)}"
req = {"ts", "bead", "step", "input_sha256", "expected", "observed", "verdict", "exit_code"}
for r in rows:
    assert set(r.keys()) == req
    assert r["bead"] == "BD-284"
    assert r["verdict"] == "pass", f"failed step: {r}"
print(f"wp08_hindcast_regime.sh: {len(rows)}/5 NDJSON steps passed -> {sys.argv[1]}")
PY

[[ "$PASS" -eq 1 ]]
