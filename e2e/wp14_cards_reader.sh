#!/usr/bin/env bash
# e2e/wp14_cards_reader.sh: BD-449 material-tsv-v1 reader and basis mapping E2E script.
# Run inside `xtask ci` on dsr.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${ROOT}/target/e2e"
OUT="${OUT_DIR}/BD-449.jsonl"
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
  cargo test -j 2 --locked -p fforest-growth --lib "cards::reader::tests::${filter}" -- --exact >/dev/null 2>&1
  rc=$?
  set -e
  local verdict="fail"
  if [[ $rc -eq 0 ]]; then verdict="pass"; fi
  printf '{"ts":"%s","bead":"BD-449","step":"%s","input_sha256":"%s","expected":"%s","observed":"exit=%d","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${IN_SHA}" "${expected}" "${rc}" "${verdict}" "${rc}" >> "${OUT}"
  if [[ "${verdict}" != "pass" ]]; then
    echo "BD-449 step ${step} FAILED (exit=${rc})" >&2
    exit 1
  fi
}

run_step "pin_verify" "reader_verifies_pin_before_parse_and_cardpin_golden" "exit=0"
run_step "parse_all" "parses_all_36_bundles_zero_errors" "36 packs"
run_step "counts" "property_set_is_exactly_57" "36/57/8"
run_step "gtr190_basic" "gtr190_basic_preserves_055" "0.55 Gravity.Basic"
run_step "sitka_roundtrip" "sitka_convention_round_trips_and_noncanonical_refuses_218" "roundtrip+218"
run_step "missing_basis" "missing_basis_refuses_531_and_moisture_dry_mass_explicit" "exit=3,531"
run_step "corpus_digest" "reader_corpus_digest_golden" "deterministic"
