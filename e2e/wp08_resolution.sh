#!/usr/bin/env bash
# e2e/wp08_resolution.sh: BD-281 ADR-FCST-03 Resolution (FMT-RESOLVE-1) E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${E2E_LOG:-${ROOT}/target/e2e/wp08_resolution.ndjson}"
SCRATCH="${ROOT}/target/e2e/scratch_bd281_$$"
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
  in_sha="$(sha_str "BD-281:${step}")"
  set +e
  out="$(cargo run -q --locked -p fforest-ledger --example resolution_probe -- "${step}" "${SCRATCH}" 2>&1)"
  rc=$?
  set -e
  if [[ "${rc}" -eq "${expected_rc}" ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  local obs
  obs="$(printf '%s' "${out}" | tr '\n\r"' '   ' | head -c 160)"
  printf '{"ts":"%s","bead":"BD-281","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${in_sha}" "${expected_desc}" "${obs}" "${verdict}" "${rc}" >> "${LOG}"
}

run_step "import_snapshots" 0 "S0-S2 imported exit 0"
run_step "resolve_first" 0 "First resolved exit 0"
run_step "restated_1_2" 6 "Restated(1..2) returns 270 exit 6"
run_step "agent_outcome_256" 3 "Agent/model outcome refuses 256 exit 3"
run_step "final_revision_at_horizon" 0 "FinalRevisionAtHorizon preserves First available"
run_step "unpinned_258" 6 "Unpinned refuses 258 exit 6"
run_step "void_outcomes" 0 "Withdrawn and NotObservable settle Void"

if [[ "${FAIL}" -ne 0 ]]; then
  exit 8
fi
