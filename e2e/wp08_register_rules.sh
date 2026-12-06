#!/usr/bin/env bash
# e2e/wp08_register_rules.sh: BD-278 ADR-FCST-02 strict/availability rules & wording E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${E2E_LOG:-${ROOT}/target/e2e/wp08_register_rules.ndjson}"
SCRATCH="${ROOT}/target/e2e/scratch_bd278_$$"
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
  in_sha="$(sha_str "BD-278:${step}")"
  set +e
  out="$(cargo run -q --locked -p fforest-ledger --example register_rules_probe -- "${step}" "${SCRATCH}" 2>&1)"
  rc=$?
  set -e
  if [[ "${rc}" -eq "${expected_rc}" ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  local obs
  obs="$(printf '%s' "${out}" | tr '\n\r"' '   ' | head -c 160)"
  printf '{"ts":"%s","bead":"BD-278","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${in_sha}" "${expected_desc}" "${obs}" "${verdict}" "${rc}" >> "${LOG}"
}

run_step "strict_ok" 0 "exit 0"
run_step "availability_ok" 0 "exit 0"
run_step "after_publication" 3 "222 exit 3"
run_step "strict_after_valid" 3 "222 exit 3"
run_step "overlap" 3 "222 exit 3"
run_step "wording" 0 "golden text equal"

if [[ "${FAIL}" -ne 0 ]]; then
  exit 8
fi
