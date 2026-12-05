#!/usr/bin/env bash
# e2e/wp14_card_twins.sh: BD-451 downstream twin corpus and FFOREST-REF-537 E2E script.
# Run inside `xtask ci` on dsr.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${ROOT}/target/e2e"
OUT="${OUT_DIR}/BD-451.jsonl"
mkdir -p "${OUT_DIR}"
: > "${OUT}"

sha_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$@" | awk '{print $1}' | paste -sd, -
  else
    sha256sum "$@" | awk '{print $1}' | paste -sd, -
  fi
}

IN_SHA="$(sha_file "${ROOT}"/corpus/twins/*/manifest.tsv "${ROOT}"/corpus/twins/*/properties.tsv)"

run_step() {
  local step="$1" filter="$2" expected="$3"
  local ts rc
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  set +e
  cargo test -j 2 --locked -p fforest-growth --lib "cards::twins::tests::${filter}" -- --exact >/dev/null 2>&1
  rc=$?
  set -e
  local verdict="fail"
  if [[ $rc -eq 0 ]]; then verdict="pass"; fi
  printf '{"ts":"%s","bead":"BD-451","step":"%s","input_sha256":"%s","expected":"%s","observed":"exit=%d","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${IN_SHA}" "${expected}" "${rc}" "${verdict}" "${rc}" >> "${OUT}"
  if [[ "${verdict}" != "pass" ]]; then
    echo "BD-451 step ${step} FAILED (exit=${rc})" >&2
    exit 1
  fi
}

run_step "read_twins" "twins_parse_zero_errors_and_layout" "3 twins parse"
run_step "fixtures_independent_read" "twin_values_match_published_capture_and_planted_digit_fails" "bit-equal+planted-fail"
run_step "upstream_unlanded" "upstream_unlanded_refuses_537_and_never_substitutes_twin" "exit=6,537"
run_step "p3a_eq5_3" "p3a_eq5_3_matches_tool_capture_1e12_and_downstream_provenance" "rel<=1e-12"
run_step "loblolly_twin_of" "loblolly_twin_of_rows_per_ask" "UA-FSIM-1,2,3"
