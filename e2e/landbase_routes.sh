#!/usr/bin/env bash
# BD-128: §13.4 network and routes (NetworkEdge, MarketAttach, RouteClaim, compile stage 9) E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/landbase_routes.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FX="crates/fforest-landbase/tests/fixtures/routes"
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
  printf '{"ts":"%s","bead":"BD-128","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$step" "$fsha" "$exp_j" "$got_j" "$v" "$rc" | tee -a "$LOG"
}

run_step() {
  local pstep="$1"
  local fixture="$2"
  local field="$3"
  local expected="$4"
  local exp_rc="${5:-0}"
  set +e
  local out
  if [ -n "${ROUTES_PROBE:-}" ]; then
    out="$({ printf '%s\n' "$pstep"; cat "$FX/$fixture"; } | "$ROUTES_PROBE")"
  else
    out="$({ printf '%s\n' "$pstep"; cat "$FX/$fixture"; } | cargo run -q --locked -p fforest-landbase --example landbase_routes_probe)"
  fi
  local rc=$?
  set -e
  local got
  got="$(json_field "$out" "$field")"
  emit "$pstep:$fixture:$field" "$(sha "$FX/$fixture")" "$expected exit $exp_rc" "$got exit $rc" "$rc"
}

run_step route   n1.json            path            '"e-02,e-08,e-05"'
run_step route   n1.json            distance_mm     6000
run_step closure n1_closed.json     path            '"e-09,e-01,e-05"'
run_step season  n1_season.json     seasons         '"003F:e-09,e-01,e-05;0FC0:e-99"'
run_step tie1    n1.json            foil_differs    true
run_step tie2    n2.json            path            '"e-03,e-04,e-11,e-05"'
run_step tie2    n2.json            foil_differs    true
run_step attach  n1_wrong_cell.json gap             '"Unattached"'
run_step offprop n1.json            evidence        '"Transferred"'
run_step offprop n1.json            off_property_mm 5000
run_step basis   n1_mixed.json      gap             '"MixedBasis"'
run_step bogus   n1.json            exit            3 3

[ "$FAIL" -eq 0 ] && exit 0 || exit 8
