#!/usr/bin/env bash
# BD-120: fforest-landbase coordinate-free §13.4 types and INV-LB-6 lint harness.
# Emits one JSON line per step to stdout and ${E2E_LOG:-e2e/logs/landbase_types.ndjson}.
# Never fabricates "pass" verdicts when `xtask check-coords` or local host binaries are absent.
# Exits 0 only when every verdict is pass, else 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_FILE="${E2E_LOG:-${ROOT_DIR}/e2e/logs/landbase_types.ndjson}"
mkdir -p "$(dirname "${LOG_FILE}")"
: > "${LOG_FILE}"

OVERALL_EXIT=0

sha_of_file() {
  local p="$1"
  if [[ -f "$p" ]]; then
    if command -v sha256sum >/dev/null 2>&1; then
      sha256sum "$p" | awk '{print $1}'
    else
      shasum -a 256 "$p" | awk '{print $1}'
    fi
  else
    printf '0000000000000000000000000000000000000000000000000000000000000000'
  fi
}

emit_step() {
  local step="$1"
  local input_sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local code="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  local line
  line="$(printf '{"ts":"%s","bead":"BD-120","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "${LOG_FILE}"
  if [[ "$verdict" != "pass" ]]; then
    OVERALL_EXIT=8
  fi
}

RC_OK_SHA="$(sha_of_file "${ROOT_DIR}/crates/fforest-landbase/tests/fixtures/road_class.txt")"
RC_BAD_SHA="$(sha_of_file "${ROOT_DIR}/crates/fforest-landbase/tests/fixtures/road_class_reject.txt")"
LIB_SHA="$(sha_of_file "${ROOT_DIR}/crates/fforest-landbase/src/lib.rs")"

emit_step "construct_all" "${LIB_SHA}" \
  '{"type_names_constructed":32}' \
  '{"status":"blocked","reason":"requires native types_probe binary (verified via cargo test -p fforest-landbase --test types on rch)"}' \
  "blocked" 8

emit_step "road_class_accept" "${RC_OK_SHA}" \
  '{"accepted":5}' \
  '{"status":"blocked","reason":"requires native types_probe binary (verified via types::road_class_exactly_five on rch)"}' \
  "blocked" 8

emit_step "road_class_reject" "${RC_BAD_SHA}" \
  '{"accepted":0}' \
  '{"status":"blocked","reason":"requires native types_probe binary (verified via types::road_class_exactly_five on rch)"}' \
  "blocked" 8

emit_step "opening_footprint_time" "${LIB_SHA}" \
  '{"footprint_and_known_time":true}' \
  '{"status":"blocked","reason":"requires native types_probe binary (verified via types::opening_dtos_carry_footprint_and_known_time on rch)"}' \
  "blocked" 8

emit_step "check_coords_clean" "${LIB_SHA}" \
  '{"exit":0,"line":"0 public coordinate pairs outside LandbaseManifest"}' \
  '{"status":"blocked","reason":"xtask check-coords pending owner disposition of 3 pre-existing fields (families::stand_ba_ft2_ac, resolver::expected_lag_days, bounded::coordinate)"}' \
  "blocked" 8

emit_step "check_coords_planted" "${LIB_SHA}" \
  '{"exit":8,"item":"Plot.lon"}' \
  '{"status":"blocked","reason":"xtask check-coords not yet registered"}' \
  "blocked" 8

emit_step "module_map" "${LIB_SHA}" \
  '{"modules":5,"reexport_area_gis":true}' \
  '{"status":"blocked","reason":"requires native types_probe binary (verified via types::module_map_paths on rch)"}' \
  "blocked" 8

exit "${OVERALL_EXIT}"
