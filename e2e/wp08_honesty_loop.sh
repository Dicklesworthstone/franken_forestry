#!/usr/bin/env bash
# §10.7 Honesty-loop steps 3–5 E2E harness (BD-286).
# Drives honesty_probe over a real scratch ledger connecting BD-285 settlement, BD-283 cert,
# BD-276 alarm scan, BD-045 Validated colour, 248 skip refusal, 226 raw-vs-normalized wording,
# and 181 ValidationOnly refusal.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

E2E_LOG="${E2E_LOG:-target/e2e/wp08_honesty_loop.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

CARGO_ARGS=(run -q --locked -p fforest-ledger --example honesty_probe --)
if [[ -n "${FFOREST_E2E_TARGET:-}" ]]; then
  CARGO_ARGS=(run -q --locked --target "$FFOREST_E2E_TARGET" -p fforest-ledger --example honesty_probe --)
fi

PASS=1
emit_row() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 -I - "$E2E_LOG" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
log, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-286",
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
  if [[ -n "${HONESTY_PROBE_BIN:-}" && -x "${HONESTY_PROBE_BIN:-}" ]]; then
    out="$("$HONESTY_PROBE_BIN" "$step" 2>&1)" || rc=$?
  else
    out="$(cargo "${CARGO_ARGS[@]}" "$step" 2>&1)" || rc=$?
  fi
  local in_sha
  in_sha="$(sha_of_str "honesty_probe:$step")"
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

run_step "weights_and_hindcast" "w0=0.1192,hindcast_lowers=true,never_zero=true" '
import json, sys; d = json.loads(sys.argv[1])
assert abs(d["w0"] - 0.1192) < 0.0005 and d["hindcast_lowers"] is True and d["never_zero"] is True
'
run_step "sign_skip_248" "code=248,exit=3,expectation=34/25,confounded=Ambiguity" '
import json, sys; d = json.loads(sys.argv[1])
assert d["code"] == 248 and d["exit"] == 3 and d["expectation"] == "34/25" and d["confounded"] == "Ambiguity"
'
run_step "skill_wording_226" "raw_refused_226=226,other_refused_226=226,normalized_ok=true" '
import json, sys; d = json.loads(sys.argv[1])
assert d["raw_refused"] == 226 and d["other_refused"] == 226 and d["normalized_ok"] is True
'
run_step "validated_color_scope" "matched_validated=true,mismatched_validated=false,suspended_validated=false" '
import json, sys; d = json.loads(sys.argv[1])
assert d["matched_validated"] is True and d["mismatched_validated"] is False and d["suspended_validated"] is False
'
run_step "validation_only_181" "exit=3,ref181=true" '
import json, sys; d = json.loads(sys.argv[1])
assert d["exit"] == 3 and d["ref181"] is True
'
run_step "authority_evidence_loop" "settled_units=1,active_certs=1,alarms_scanned=1" '
import json, sys; d = json.loads(sys.argv[1])
assert d["settled_units"] == 1 and d["active_certs"] == 1 and d["alarms_scanned"] == 1
'

python3 -I - "$E2E_LOG" <<'PY'
import json, sys
rows = [json.loads(ln) for ln in open(sys.argv[1], encoding="utf-8")]
assert len(rows) == 6, f"expected 6 NDJSON rows, got {len(rows)}"
req = {"ts", "bead", "step", "input_sha256", "expected", "observed", "verdict", "exit_code"}
for r in rows:
    assert set(r.keys()) == req
    assert r["bead"] == "BD-286"
    assert r["verdict"] == "pass", f"failed step: {r}"
print(f"wp08_honesty_loop.sh: {len(rows)}/6 NDJSON steps passed -> {sys.argv[1]}")
PY

[[ "$PASS" -eq 1 ]]
