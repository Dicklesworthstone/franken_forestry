#!/usr/bin/env bash
set -euo pipefail

# BD-320 E2E verification script: GATE-PARITY-01 M1 arm (CLI, help, robot-docs, MCP clusters).
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_FILE="${E2E_LOG:-${ROOT}/e2e/logs/gate_parity_m1.jsonl}"
mkdir -p "$(dirname "${LOG_FILE}")"
: > "${LOG_FILE}"

run_xtask() {
  local bin="${FFOREST_XTASK_BIN:-${ROOT}/target/debug/xtask}"
  if [[ -x "${bin}" ]]; then
    "${bin}" "$@"
  else
    cargo run -q -p xtask -- "$@"
  fi
}

sha256_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    sha256sum "$1" | awk '{print $1}'
  fi
}

emit_step() {
  local step="$1" input_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  local line
  line="$(printf '{"ts":"%s","bead":"BD-320","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "${ts}" "${step}" "${input_sha}" "${expected}" "${observed}" "${verdict}" "${code}")"
  printf '%s\n' "${line}" | tee -a "${LOG_FILE}"
}

FAIL=0
VERBS_SHA="$(sha256_file "${ROOT}/registries/verbs.toml")"

check_cmd() {
  local step="$1"
  shift
  local out=""
  set +e
  out="$(run_xtask "$@" 2>&1)"
  local ec=$?
  set -e
  if [[ ${ec} -eq 0 ]]; then
    emit_step "${step}" "${VERBS_SHA}" "exit 0" "exit 0" "pass" "0"
  else
    printf '%s\n' "${out}" >&2
    emit_step "${step}" "${VERBS_SHA}" "exit 0" "exit ${ec}" "fail" "${ec}"
    FAIL=8
  fi
}

check_cmd "check_parity_m0" check-parity --root "${ROOT}" --allowlist M0
check_cmd "check_parity_m1" check-parity --root "${ROOT}" --allowlist M1
check_cmd "check_mcp_clusters" check-mcp-clusters --root "${ROOT}"
check_cmd "check_generated" check-generated --root "${ROOT}"
check_cmd "check_verbs" check-verbs --static --root "${ROOT}"
check_cmd "check_allowlist" check-allowlist --root "${ROOT}"

exit "${FAIL}"
