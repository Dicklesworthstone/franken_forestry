#!/usr/bin/env bash
# BD-126: §13.4 ADR-LB-04 StandSite, UnitTerrain, HarvestUnit union & OPEN-LB-6 crosswalk E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/landbase_site.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FX="crates/fforest-landbase/tests/fixtures/site"
FAIL=0

sha() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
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
  if [ "$rc" -eq 0 ] && [ "$exp" = "$got" ]; then
    v="pass"
  else
    FAIL=1
  fi
  local exp_j got_j
  exp_j="$(json_str "$exp")"
  got_j="$(json_str "$got")"
  printf '{"ts":"%s","bead":"BD-126","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$step" "$fsha" "$exp_j" "$got_j" "$v" "$rc" | tee -a "$LOG"
}

run_step() {
  local pstep="$1"
  local fixture="$2"
  local field="$3"
  local expected="$4"
  set +e
  local out
  if [ -n "${SITE_PROBE:-}" ]; then
    out="$({ printf '%s\n' "$pstep"; cat "$FX/$fixture"; } | "$SITE_PROBE")"
  else
    out="$({ printf '%s\n' "$pstep"; cat "$FX/$fixture"; } | cargo run -q --locked -p fforest-landbase --example landbase_site_probe)"
  fi
  local rc=$?
  set -e
  local got
  got="$(printf '%s' "$out" | sed -n "s/.*\"$field\":\([^,}]*\).*/\1/p")"
  emit "$pstep:$fixture:$field" "$(sha "$FX/$fixture")" "$expected" "$got" "$rc"
}

run_step stand-site uniform.json slope_permille 200
run_step stand-site uniform.json aspect_ddeg 900
run_step stand-site vector_a.json slope_cos_aspect_permille 150
run_step stand-site vector_a.json slope_sin_aspect_permille 50
run_step stand-site north_wrap.json aspect_ddeg 0
run_step stand-site flat.json aspect_ddeg null
run_step stand-site opposed.json aspect_ddeg null
run_step eco-unit eco_cases.json no_row '"Unknown(NoCrosswalkRow)"'
run_step eco-unit eco_cases.json largest_subsection '"231Ea"'
run_step eco-unit eco_cases.json sim_default_class '"Assumed"'
run_step unit-terrain harvest_union.json class '"Ground"'
run_step unit-terrain p50_p90_equal.json slope_p90_permille 500
run_step unit-terrain p50_p90_equal.json class '"GroundSteep"'
run_step unit-terrain p50_p90_weighted.json class '"CableCandidate"'

[ "$FAIL" -eq 0 ] && exit 0 || exit 8
