#!/usr/bin/env bash
# e2e/wp14_card_laws.sh: BD-450 Eq. 4-5, Eq. 4-9, Eq. 5-3 and LawCompleteness E2E script.
# Run inside `xtask ci` on dsr.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${ROOT}/target/e2e"
OUT="${OUT_DIR}/BD-450.jsonl"
mkdir -p "${OUT_DIR}"
: > "${OUT}"

PIN="${PIN:-f2cc89fb856c8a187c5ff93f786ab399ffb9fa87}"
CARDPIN="${ROOT}/corpus/fsim-seed-v1/${PIN}/cardpin.json"

sha_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$@" | awk '{print $1}' | paste -sd, -
  else
    sha256sum "$@" | awk '{print $1}' | paste -sd, -
  fi
}

IN_SHA="$(sha_file "${CARDPIN}" "${ROOT}/registries/card_conventions.toml")"

run_step() {
  local step="$1" filter="$2" expected="$3"
  local ts rc
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  set +e
  cargo test -j 2 --locked -p fforest-growth --lib "cards::law::tests::${filter}" -- --exact >/dev/null 2>&1
  rc=$?
  set -e
  local verdict="fail"
  if [[ $rc -eq 0 ]]; then verdict="pass"; fi
  printf '{"ts":"%s","bead":"BD-450","step":"%s","input_sha256":"%s","expected":"%s","observed":"exit=%d","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${IN_SHA}" "${expected}" "${rc}" "${verdict}" "${rc}" >> "${OUT}"
  if [[ "${verdict}" != "pass" ]]; then
    echo "BD-450 step ${step} FAILED (exit=${rc})" >&2
    exit 1
  fi
}

run_step "sitka_eq5_3" "sitka_eq5_3_12_18_24_full_precision_and_display" "rel<=1e-12"
run_step "emc_known_answer" "emc_eq4_5_known_answer_and_guards" "11.9585%"
run_step "loblolly_eq4_9_and_532" "loblolly_eq4_9_known_answer_and_eq5_3_532" "0.0615+532"
run_step "white_ash_and_no_conv_531" "white_ash_and_explicit_identity_and_convention_removed_531" "<50kPa+531"
run_step "parameter_guards" "parameter_guards_refuse_532" "532 exit=3"
run_step "properties_and_threads" "properties_monotone_linear_partition_and_bitwise_threads" "bitwise"
