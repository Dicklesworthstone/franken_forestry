#!/usr/bin/env bash
# BD-123: §13.5 INV-LB-7 unknown is not zero; FFOREST-REF-136 and FFOREST-REF-138 E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/landbase_unknown.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

SPEC="crates/fforest-landbase/tests/fixtures/lb_unknown_min.md"

sha256_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    sha256sum "$1" | awk '{print $1}'
  fi
}

json_str() {
  python3 -I - "$1" <<'PY'
import json, sys
print(json.dumps(sys.argv[1]))
PY
}

FAIL=0
SPEC_SHA="$(sha256_file "$SPEC")"

emit() {
  local step="$1"
  local sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-123","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" | tee -a "$LOG"
}

run_step() {
  local step="$1"
  local exp_rc="$2"
  local exp_json="$3"
  local expect_sub="$4"
  set +e
  local out
  if [ -n "${UNKNOWN_PROBE:-}" ]; then
    out="$(printf '%s\n' "$step" | "$UNKNOWN_PROBE")"
  else
    out="$(printf '%s\n' "$step" | cargo run -q --locked -p fforest-landbase --example unknown_probe)"
  fi
  local rc=$?
  set -e
  local obs_json
  obs_json="$(json_str "$out")"
  if [ "$rc" -eq "$exp_rc" ] && [[ "$out" == *"$expect_sub"* ]]; then
    emit "$step" "$SPEC_SHA" "$exp_json" "$obs_json" "pass" "$rc"
  else
    emit "$step" "$SPEC_SHA" "$exp_json" "$obs_json" "fail" "$rc"
    FAIL=1
  fi
}

run_step "adjacency_known_empty" 0 '[]' '[]'
run_step "adjacency_unknown" 3 '{"code":136,"exit":3}' '"code":136'
run_step "terrain_subgrid_missing" 3 '{"code":138,"exit":3}' '"code":138'
run_step "openings_before_1984" 3 '{"code":136,"exit":3}' '"code":136'
run_step "opened_at_unknown" 3 '{"code":136,"exit":3}' '"code":136'
run_step "terrain_class_sim" 0 '"Ground,Ground,GroundSteep,GroundSteep,CableCandidate,CableCandidate,Unknown"' \
  'Ground,Ground,GroundSteep,GroundSteep,CableCandidate,CableCandidate,Unknown'
run_step "terrain_class_real_unapproved" 3 '{"read":"Unknown","code":136,"exit":3}' '"code":136'
run_step "terrain_indeterminate" 3 '{"read":"Indeterminate","code":136,"exit":3}' '"read":"Indeterminate"'
run_step "inferred_under_wedge" 3 '{"code":136,"exit":3}' '"code":136'
run_step "unknown_counts" 0 '{"terrain":1,"openings":1,"topology":1,"opened_at_unknown":1}' \
  '{"terrain":1,"openings":1,"topology":1,"opened_at_unknown":1}'

[ "$FAIL" -eq 0 ] && exit 0 || exit 8
