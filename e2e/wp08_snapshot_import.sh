#!/usr/bin/env bash
# e2e/wp08_snapshot_import.sh: BD-880 main-side FMT-SNAP-1 import & witness join E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${E2E_LOG:-${ROOT}/target/e2e/wp08_snapshot_import.ndjson}"
SCRATCH="${ROOT}/target/e2e/scratch_bd880_$$"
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
  in_sha="$(sha_str "BD-880:${step}")"
  set +e
  out="$(cargo run -q --locked -p fforest-ledger --example snapshot_import_probe -- "${step}" "${SCRATCH}" 2>&1)"
  rc=$?
  set -e
  if [[ "${rc}" -eq "${expected_rc}" ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  local obs
  obs="$(printf '%s' "${out}" | tr '\n\r"' '   ' | head -c 160)"
  printf '{"ts":"%s","bead":"BD-880","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${in_sha}" "${expected_desc}" "${obs}" "${verdict}" "${rc}" >> "${LOG}"
}

run_step "import_ttpt" 0 "exit 0 witness set"
run_step "reimport" 0 "deduped head unchanged"
run_step "tamper" 8 "218 exit 8"
run_step "agent_mirror" 7 "330 exit 7"
run_step "other_role" 7 "330 exit 7"
run_step "unpinned" 6 "258 exit 6"
run_step "unregistered_source" 6 "258 exit 6"
run_step "witness_set_in_staged" 8 "218 exit 8"
run_step "outage_then_witness" 0 "null then set"
run_step "restated_ldaf" 0 "second record first unchanged"
run_step "fia_gate_snapshots" 0 "three records exit 0"

if [[ "${FAIL}" -ne 0 ]]; then
  exit 8
fi
