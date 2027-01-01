#!/usr/bin/env bash
set -euo pipefail

# BD-321 E2E verification script: GATE-ENV-01 (envelopes, stdout, fix_cmd, 10^5 fuzz, 50 probes).
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_FILE="${E2E_LOG:-${ROOT}/e2e/logs/gate_env_m1.jsonl}"
mkdir -p "$(dirname "${LOG_FILE}")"
: > "${LOG_FILE}"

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
  line="$(printf '{"ts":"%s","bead":"BD-321","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "${ts}" "${step}" "${input_sha}" "${expected}" "${observed}" "${verdict}" "${code}")"
  printf '%s\n' "${line}" | tee -a "${LOG_FILE}"
}

FAIL=0
PROBES_SHA="$(sha256_file "${ROOT}/crates/fforest-cli/tests/fixtures/gate_env/probes.toml")"
MEASURE_TMP="$(mktemp)"
trap 'rm -f "${MEASURE_TMP}"' EXIT

set +e
OUT1="$(FFOREST_GATE_MEASURE="${MEASURE_TMP}" NO_COLOR=1 CI=true TERM=dumb LC_ALL=C SOURCE_DATE_EPOCH=1767225600 \
  cargo test -j 1 --locked -p fforest-cli --test fuzz_cli 2>&1)"
EC1=$?
set -e
if [[ ${EC1} -eq 0 ]] && [[ -s "${MEASURE_TMP}" ]]; then
  MEASURE_SHA="$(sha256_file "${MEASURE_TMP}")"
  emit_step "gate_env_fuzz_and_predicates" "${PROBES_SHA}" "exit 0 + measure doc" "exit 0 (${MEASURE_SHA})" "pass" "0"
else
  printf '%s\n' "${OUT1}" >&2
  emit_step "gate_env_fuzz_and_predicates" "${PROBES_SHA}" "exit 0 + measure doc" "exit ${EC1}" "fail" "8"
  FAIL=8
fi

exit "${FAIL}"
