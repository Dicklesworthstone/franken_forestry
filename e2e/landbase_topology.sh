#!/usr/bin/env bash
# BD-127: §13.4-13.5 harvest units, topology editions, bearings, FaceIncidence & INV-LB-10 E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/landbase_topology.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FX="crates/fforest-landbase/tests/fixtures/topology"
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
  local obs="$4"
  local rc="$5"
  local v="fail"
  if [ "$exp" = "$obs" ]; then
    v="pass"
  else
    FAIL=1
  fi
  local exp_j obs_j
  exp_j="$(json_str "$exp")"
  obs_j="$(json_str "$obs")"
  printf '{"ts":"%s","bead":"BD-127","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$step" "$fsha" "$exp_j" "$obs_j" "$v" "$rc" | tee -a "$LOG"
}

run_step() {
  local pstep="$1"
  local fixture="$2"
  local field="$3"
  local exp_val="$4"
  local exp_rc="${5:-0}"
  set +e
  local out
  if [ -n "${TOPOLOGY_PROBE:-}" ]; then
    out="$({ printf '%s %s\n' "$pstep" "$field"; cat "$FX/$fixture"; } | "$TOPOLOGY_PROBE")"
  else
    out="$({ printf '%s %s\n' "$pstep" "$field"; cat "$FX/$fixture"; } | cargo run -q --locked -p fforest-landbase --example landbase_topology_probe)"
  fi
  local rc=$?
  set -e
  local got
  got="$(python3 -I - "$field" "$out" <<'PY'
import json, sys
try:
    obj = json.loads(sys.argv[2])
    print(json.dumps(obj[sys.argv[1]]))
except Exception:
    print("")
PY
)"
  emit "$pstep:$fixture:$field" "$(sha "$FX/$fixture")" "$exp_val exit $exp_rc" "$got exit $rc" "$rc"
}

run_step units owner_layer.json units 3 0
run_step units kernel_union.json error '"KernelFormedUnion"' 0
run_step adjacency band_e1.json adjacent '"1,1,1,0,0"' 0
run_step bearing convergence.json wrap_ddeg 15 0
run_step fragmented shapes.json flags '"0,0,1,0,1"' 0
run_step counts harvest_only.json lcms '"Indeterminate"' 0
run_step counts harvest_only.json block '"FFOREST-REF-136"' 3
run_step components retention_strip.json components 2 0
run_step components narrow_connector.json union_cm2 9150000 0
run_step foil retention_strip.json foil_matches_oracle false 0
run_step foil narrow_connector.json foil_matches_oracle false 0
run_step refine refine_ok.json valid true 0
run_step external external.json leaked_identity 0
run_step counts wedge.json lcms '"Indeterminate"' 0
run_step bearing enclosed.json bearing null 0

[ "$FAIL" -eq 0 ] && exit 0 || exit 8
