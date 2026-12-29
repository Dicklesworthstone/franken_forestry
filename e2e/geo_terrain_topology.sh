#!/usr/bin/env bash
# E2E verification harness for BD-138 (`Producer::FforestGeo` stages 6-9: terrain, topology,
# openings, StandSite, network, routes, certificates, and stage-10 seal).
# Emits one NDJSON line per step to ${E2E_LOG:-target/e2e/geo_terrain_topology.ndjson} with
# exact keys: ts, bead, step, input_sha256, expected, observed, verdict, exit_code.
set -euo pipefail

LOG_PATH="${E2E_LOG:-target/e2e/geo_terrain_topology.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

CARGO_EXTRA="${CARGO_EXTRA_ARGS:-}"

sha256_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

json_escape() {
  printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g' | tr '\n' ' '
}

FAIL=0

run_step() {
  local step="$1"
  local want_rc="$2"
  local want_substr="$3"
  local ts input_sha out rc verdict
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  input_sha="$(sha256_str "BD-138:$step")"
  rc=0
  # shellcheck disable=SC2086
  out="$(cargo run -q $CARGO_EXTRA --manifest-path ingest/Cargo.toml -p fforest-ingest --example geo_terrain_topology_probe -- "$step" 2>&1)" || rc=$?
  if [[ "$rc" -eq "$want_rc" && "$out" == *"$want_substr"* ]]; then
    verdict="pass"
  else
    verdict="fail"
    FAIL=1
  fi
  printf '{"ts":"%s","bead":"BD-138","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$(json_escape "$want_substr")" "$(json_escape "$out")" "$verdict" "$rc" | tee -a "$LOG_PATH"
}

run_step "horn_planes" 0 "slope=350 aspect=Some(900)"
run_step "anisotropic_100" 0 "slope=100"
run_step "flat_no_aspect" 0 "slope=0 aspect=None"
run_step "vertical_157" 3 "FFOREST-REF-157"
run_step "certificates" 0 "process=terrain.slope"
run_step "face_incidence" 0 "face_incidence_rows=1"
run_step "known_empty_vs_unknown" 3 "FFOREST-REF-136"
run_step "external_opening" 0 "area_cm2=1000000"
run_step "network_snap" 0 "nodes=3 edges=2"
run_step "route_tie" 0 "dist_mm=100000"
run_step "route_gap" 0 "gap_reason=Unattached"
run_step "crossings_unknown" 0 "outside_mirror=true"
run_step "seal_load" 0 "receipts=10"

exit "$FAIL"
