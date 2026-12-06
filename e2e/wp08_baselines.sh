#!/usr/bin/env bash
# e2e/wp08_baselines.sh: BD-279 ADR-FCST-01 / INV-FCST-4 same-transaction baselines E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${E2E_LOG:-${ROOT}/target/e2e/wp08_baselines.ndjson}"
SCRATCH="${ROOT}/target/e2e/scratch_bd279_$$"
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
  in_sha="$(sha_str "BD-279:${step}")"
  set +e
  out="$(cargo run -q --locked -p fforest-ledger --example baselines_probe -- "${step}" "${SCRATCH}" 2>&1)"
  rc=$?
  set -e
  if [[ "${rc}" -eq "${expected_rc}" ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  local obs
  obs="$(printf '%s' "${out}" | tr '\n\r"' '   ' | head -c 160)"
  printf '{"ts":"%s","bead":"BD-279","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${in_sha}" "${expected_desc}" "${obs}" "${verdict}" "${rc}" >> "${LOG}"
}

run_step "missing" 3 "224 exit 3"
run_step "persistence_dirac" 0 "exit 0"
run_step "reference_upset" 0 "exit 0"
run_step "seasonal_naive" 0 "exit 0"
run_step "non_pairable" 3 "224 exit 3"
run_step "crash_points" 0 "all-or-none at every point"
run_step "paired_d" 0 "finite paired differences"

if [[ "${FAIL}" -ne 0 ]]; then
  exit 8
fi
