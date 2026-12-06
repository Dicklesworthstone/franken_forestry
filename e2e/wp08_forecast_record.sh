#!/usr/bin/env bash
# e2e/wp08_forecast_record.sh: BD-277 FMT-FCST-1/2, FMT-STUDY-1, and forecast_registry E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${E2E_LOG:-${ROOT}/target/e2e/wp08_forecast_record.ndjson}"
SCRATCH="${ROOT}/target/e2e/scratch_bd277_$$"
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
  in_sha="$(sha_str "BD-277:${step}")"
  set +e
  out="$(cargo run -q --locked -p fforest-ledger --example forecast_registry_probe -- "${step}" "${SCRATCH}" 2>&1)"
  rc=$?
  set -e
  if [[ "${rc}" -eq "${expected_rc}" ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  local obs
  obs="$(printf '%s' "${out}" | tr '\n\r"' '   ' | head -c 160)"
  printf '{"ts":"%s","bead":"BD-277","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${in_sha}" "${expected_desc}" "${obs}" "${verdict}" "${rc}" >> "${LOG}"
}

run_step "encode_golden" 0 "digest equal"
run_step "bootchain_goldens" 0 "sans-world round-trip byte-identical"
run_step "study_commit" 0 "Human study commit exit 0"
run_step "study_agent" 7 "Agent study commit refuses 330 exit 7"
run_step "register_batch" 0 "three ForecastIds exit 0"
run_step "register_again" 0 "idempotent same IDs head unchanged"
run_step "register_unrostered" 3 "unrostered fill refuses 221 exit 3"
run_step "amend" 6 "amend refuses 223 exit 6"
run_step "projected" 3 "bare projection refuses 239 exit 3"
run_step "zero_scale" 3 "zero-scale Normal refuses 239 exit 3"
run_step "dirac" 0 "Dirac with CAS basis exit 0"

if [[ "${FAIL}" -ne 0 ]]; then
  exit 8
fi
