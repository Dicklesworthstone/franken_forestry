#!/usr/bin/env bash
# e2e/wp08_witness_eligibility.sh: BD-282 INV-FCST-6 witness gate eligibility E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${E2E_LOG:-${ROOT}/target/e2e/wp08_witness_eligibility.ndjson}"
SCRATCH="${ROOT}/target/e2e/scratch_bd282_$$"
mkdir -p "$(dirname "${LOG}")" "${SCRATCH}"
: > "${LOG}"
trap 'rm -rf "${SCRATCH}"' EXIT

sha_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

FAIL=0
run_step() {
  local step="$1" expected_rc="$2" expected_desc="$3"
  local ts rc out in_sha verdict="fail"
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  in_sha="$(sha_str "BD-282:${step}")"
  set +e
  out="$(cargo run -q --locked -p fforest-ledger --example witness_eligibility_probe -- "${step}" "${SCRATCH}" 2>&1)"
  rc=$?
  set -e
  if [[ "${rc}" -eq "${expected_rc}" ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  local obs
  obs="$(printf '%s' "${out}" | tr '\n\r"' '   ' | head -c 160)"
  printf '{"ts":"%s","bead":"BD-282","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${in_sha}" "${expected_desc}" "${obs}" "${verdict}" "${rc}" >> "${LOG}"
}

run_step "eligible" 0 "exit 0"
run_step "late_receipt" 3 "225 exit 3"
run_step "manifest_mismatch" 3 "225 exit 3"
run_step "outage" 3 "225 exit 3"
run_step "overlap" 3 "225 exit 3"
run_step "input_after_cut" 3 "225 exit 3"
run_step "eval_outcome_info_set" 3 "225 exit 3"
run_step "replay_batch" 3 "225 exit 3"
run_step "sim_exempt" 0 "exit 0"

if [[ "${FAIL}" -ne 0 ]]; then
  exit 8
fi
