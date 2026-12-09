#!/usr/bin/env bash
# BD-140: §13.3 ADR-LB-05 compiled amendments, diff, FMT-LBAMEND-1 & FFOREST-REF-135 E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/landbase_amend.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

DOC="crates/fforest-landbase/tests/fixtures/amend_base.md"
FAIL=0

sha() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

json_field() {
  python3 -I - "$1" "$2" <<'PY'
import json, sys
raw, key = sys.argv[1], sys.argv[2]
try:
    obj = json.loads(raw)
except Exception:
    print("")
    raise SystemExit(0)
if key not in obj:
    print("")
else:
    print(json.dumps(obj[key], separators=(",", ":")))
PY
}

json_str() {
  python3 -I - "$1" <<'PY'
import json, sys
print(json.dumps(sys.argv[1]))
PY
}

emit() {
  local step="$1"
  local fsha="$2"
  local exp="$3"
  local got="$4"
  local rc="$5"
  local v="fail"
  if [ "$exp" = "$got" ]; then
    v="pass"
  else
    FAIL=1
  fi
  local exp_j got_j
  exp_j="$(json_str "$exp")"
  got_j="$(json_str "$got")"
  printf '{"ts":"%s","bead":"BD-140","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$step" "$fsha" "$exp_j" "$got_j" "$v" "$rc" | tee -a "$LOG"
}

DOC_SHA="$(sha "$DOC")"

run_step() {
  local pstep="$1"
  local field="$2"
  local expected="$3"
  local exp_rc="${4:-0}"
  set +e
  local out
  if [ -n "${AMEND_PROBE:-}" ]; then
    out="$(printf '%s\n' "$pstep" | "$AMEND_PROBE")"
  else
    out="$(printf '%s\n' "$pstep" | cargo run -q --locked -p fforest-landbase --example amend_probe)"
  fi
  local rc=$?
  set -e
  local got
  got="$(json_field "$out" "$field")"
  emit "$pstep" "$DOC_SHA" "$expected exit $exp_rc" "$got exit $rc" "$rc"
}

run_step golden_apply           verdict  '"matches_golden"' 0
run_step order_matters          differs  true               0
run_step new_id                 new_id   true               0
run_step base_unchanged         identical true              0
run_step claims_superseded      ok       true               0
run_step stale_base             code     '"FFOREST-REF-135"' 6
run_step diff                   ok       true               0
run_step trailer_tamper         code     '"FFOREST-REF-130"' 8
run_step split_at_1pct          choice   '"Envelope"'       0
run_step split_over_1pct        choice   '"RefineFace"'     0
run_step faceids_stable         ok       true               0
run_step reclassify_no_evidence code     '"FFOREST-REF-256"' 3
run_step reclassify_to_inferred code     '"FFOREST-REF-218"' 8
run_step merge_formation_row    ok       true               0
run_step real_quarantine        state    '"Quarantined"'    0

[ "$FAIL" -eq 0 ] && exit 0 || exit 8
