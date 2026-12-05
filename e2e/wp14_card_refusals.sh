#!/usr/bin/env bash
# e2e/wp14_card_refusals.sh: BD-460 negative material-tsv-v1 (539) and spatial-key (538) suite.
# Run inside `xtask ci` on dsr.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${ROOT}/target/e2e"
OUT="${OUT_DIR}/BD-460.jsonl"
mkdir -p "${OUT_DIR}"
: > "${OUT}"

sha_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$@" | awk '{print $1}' | paste -sd, -
  else
    sha256sum "$@" | awk '{print $1}' | paste -sd, -
  fi
}

IN_SHA="$(sha_file "${ROOT}/crates/fforest-growth/tests/cards_refusals.rs")"

run_step() {
  local step="$1" filter="$2" expected="$3"
  local ts rc
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  set +e
  cargo test -j 2 --locked -p fforest-growth --test cards_refusals "${filter}" -- --exact >/dev/null 2>&1
  rc=$?
  set -e
  local verdict="fail"
  if [[ $rc -eq 0 ]]; then verdict="pass"; fi
  printf '{"ts":"%s","bead":"BD-460","step":"%s","input_sha256":"%s","expected":"%s","observed":"exit=%d","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${IN_SHA}" "${expected}" "${rc}" "${verdict}" "${rc}" >> "${OUT}"
  if [[ "${verdict}" != "pass" ]]; then
    echo "BD-460 step ${step} FAILED (exit=${rc})" >&2
    exit 1
  fi
}

run_step "committed_fixtures" "detail_names_pack_path_line_field_for_every_committed_fixture" "539+538 exact detail"
run_step "encoding_headers" "refuses_encoding_and_header_fixtures_1_to_7_539" "539 exit=8"
run_step "manifest_sources" "refuses_manifest_singletons_and_sources_8_to_17_539" "539 exit=8"
run_step "ids_numbers_units_refs" "refuses_ids_numbers_units_refs_18_to_34_539" "539 exit=8"
run_step "uncertainty_bounds_curves" "refuses_uncertainty_bounds_curves_and_row_forms_35_to_41_49_50_539" "539 exit=8"
run_step "caps" "refuses_caps_42_to_48_539" "539 exit=8"
run_step "spatial_22_and_norm" "refuses_all_22_spatial_keys_and_all_key_fields_and_normalisation_538" "538 exit=3 + 539 grammar first"
run_step "near_misses" "near_miss_keys_parse_cleanly" "exit=0"
run_step "app_i_rows" "app_i_538_539_fields_complete" "complete"
