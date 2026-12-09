#!/usr/bin/env bash
# BD-132: §13.4 frozen LandbaseView & reference-consumer conformance E2E probe (view_min fixture).
# Note: promoted MVC-0 artifact run requires FFOREST_DATA_ROOT + --ignored (BD-131/BD-149).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/landbase_view.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

SPEC="crates/fforest-landbase/tests/fixtures/view_min.md"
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

SPEC_SHA="$(sha "$SPEC")"

emit() {
  local step="$1"
  local exp="$2"
  local obs="$3"
  local verdict="$4"
  local rc="$5"
  local exp_j obs_j
  exp_j="$(json_str "$exp")"
  obs_j="$(json_str "$obs")"
  printf '{"ts":"%s","bead":"BD-132","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$step" "$SPEC_SHA" "$exp_j" "$obs_j" "$verdict" "$rc" | tee -a "$LOG"
}

run_step() {
  local step="$1"
  local exp_rc="$2"
  local expect_sub="$3"
  set +e
  local out
  if [ -n "${VIEW_PROBE:-}" ]; then
    out="$(printf '%s\n' "$step" | "$VIEW_PROBE")"
  else
    out="$(printf '%s\n' "$step" | cargo run -q --locked -p fforest-landbase --example view_probe)"
  fi
  local rc=$?
  set -e
  if [ "$rc" -eq "$exp_rc" ] && [[ "$out" == *"$expect_sub"* ]]; then
    emit "$step" "$expect_sub (exit $exp_rc)" "$out" "pass" "$rc"
  else
    emit "$step" "$expect_sub (exit $exp_rc)" "$out" "fail" "$rc"
    FAIL=1
  fi
}

run_step stand_areas 0 '"match":true'
run_step treemap_coverage 0 '"match":true'
run_step area_claim_world 0 '"distinct_worlds":true'
run_step adjacency_known_empty 0 '"rows":[]'
run_step adjacency_unknown 3 '"code":136'
run_step openings_projection 0 '"preserved":true'
run_step stand_site 0 '"slope_permille":200'
run_step terrain 0 '"unit_p90":200'
run_step terrain_straddle 0 '"read":"Indeterminate"'
run_step routes 0 '"terminal_matches":true'
run_step growth_path 0 '"status":"pass"'
run_step regime_path 0 '"status":"pass"'
run_step scheduler_path 0 '"status":"pass"'
run_step woodflow_path 0 '"status":"pass"'
run_step hazard_path 0 '"status":"pass"'
run_step no_coordinates 0 '0 public coordinate pairs outside LandbaseManifest'
run_step support_atoms 0 '"equal":true'
run_step amendment_proof 0 '"diff_unknown":true'
run_step fuzzed_point_120 3 '"code":120'
run_step route_gap 0 '"no_network_unknown":true'
run_step summary_typed 0 '"typed_only":true'

[ "$FAIL" -eq 0 ] && exit 0 || exit 8
