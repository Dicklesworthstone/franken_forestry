#!/usr/bin/env bash
set -euo pipefail

# BD-292 E2E harness: FMT-CALPLAN-1 encode, mutate_r, CAS freeze, verify_tampered (218/8), budget quote.
E2E_LOG="${E2E_LOG:-target/e2e/wp08_cal_plan.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/wp08_cal_plan.XXXXXX")"
trap 'rm -rf "$WORKDIR"' EXIT

PROBE_BIN="${CAL_PLAN_PROBE_BIN:-}"
run_probe() {
  if [[ -n "$PROBE_BIN" ]]; then
    "$PROBE_BIN" "$@"
  else
    cargo run -q -p fforest-verify --features t-layer --example cal_plan_probe -- "$@"
  fi
}

log_step() {
  local step="$1"
  local input_sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local exit_code="$6"
  python3 - "$E2E_LOG" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$exit_code" <<'PY'
import json, sys, time
log_path, step, input_sha, expected, observed, verdict, exit_code = sys.argv[1:]
row = {
    "ts": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    "bead": "BD-292",
    "step": step,
    "input_sha256": input_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(exit_code),
}
with open(log_path, "a", encoding="utf-8") as f:
    f.write(json.dumps(row, sort_keys=True, separators=(",", ":")) + "\n")
PY
}

hash_str() {
  python3 -c 'import hashlib, sys; print(hashlib.sha256(sys.argv[1].encode()).hexdigest())' "$1"
}

CAS_DIR="$WORKDIR/cas"
mkdir -p "$CAS_DIR"
GOLDEN_DIG="$(tr -d '\r\n' < crates/fforest-verify/tests/golden/cal_plan/cal_plan_v1.digest)"

# 1. encode
OUT_ENC="$(run_probe encode "$CAS_DIR")"
OBS_DIG="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["digest"])' "$OUT_ENC")"
if [[ "$OBS_DIG" == "$GOLDEN_DIG" ]]; then
  log_step "encode" "$(hash_str "encode:$CAS_DIR")" "digest=$GOLDEN_DIG" "digest=$OBS_DIG" "pass" 0
else
  log_step "encode" "$(hash_str "encode:$CAS_DIR")" "digest=$GOLDEN_DIG" "digest=$OBS_DIG" "fail" 1
  exit 1
fi

# 2. mutate_r (R=499 -> different digest)
OUT_MUT="$(run_probe mutate_r "$CAS_DIR")"
MUT_DIG="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["mutated_digest"])' "$OUT_MUT")"
if [[ "$MUT_DIG" != "$GOLDEN_DIG" && -n "$MUT_DIG" ]]; then
  log_step "mutate_r" "$(hash_str "mutate_r:499")" "digest!=$GOLDEN_DIG" "digest=$MUT_DIG" "pass" 0
else
  log_step "mutate_r" "$(hash_str "mutate_r:499")" "digest!=$GOLDEN_DIG" "digest=$MUT_DIG" "fail" 1
  exit 1
fi

# 3. freeze
OUT_FRZ="$(run_probe freeze "$CAS_DIR")"
CAS_ROOT="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["cas_root"])' "$OUT_FRZ")"
if [[ -n "$CAS_ROOT" && "${#CAS_ROOT}" -eq 64 ]]; then
  log_step "freeze" "$(hash_str "freeze:$CAS_DIR")" "cas_root=64hex,exit=0" "cas_root=$CAS_ROOT" "pass" 0
else
  log_step "freeze" "$(hash_str "freeze:$CAS_DIR")" "cas_root=64hex,exit=0" "cas_root=$CAS_ROOT" "fail" 1
  exit 1
fi

# 4. verify_tampered (must exit 8 with 218)
set +e
OUT_TAMP="$(run_probe verify_tampered "$CAS_DIR" 2>&1)"
RC_TAMP=$?
set -e
if [[ "$RC_TAMP" -eq 8 && "$OUT_TAMP" == *'"code":218'* ]]; then
  log_step "verify_tampered" "$(hash_str "verify_tampered")" "refusal=218,exit=8" "rc=$RC_TAMP,$OUT_TAMP" "pass" "$RC_TAMP"
else
  log_step "verify_tampered" "$(hash_str "verify_tampered")" "refusal=218,exit=8" "rc=$RC_TAMP,$OUT_TAMP" "fail" "$RC_TAMP"
  exit 1
fi

# 5. budget
OUT_BUD="$(run_probe budget "$CAS_DIR")"
python3 - "$OUT_BUD" "$GOLDEN_DIG" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert d["plan"] == sys.argv[2], d
assert d["challenge_worlds"] == 1500, d
assert d["worlds"] == 3500, d
assert d["arm_equivalents"] == 10, d
assert d["core_s_per"] == "43/10", d
assert d["quote_core_h"] == "1505/36", d
PY
log_step "budget" "$(hash_str "budget")" "1500/3500/43/10/1505/36" "$OUT_BUD" "pass" 0

echo "wp08_cal_plan.sh: 5/5 NDJSON steps passed -> $E2E_LOG"
