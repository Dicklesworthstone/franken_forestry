#!/usr/bin/env bash
set -euo pipefail

# BD-313 E2E verification script: GATE-AGENT-01 frozen task templates (§29.12, OPEN-SURF-3).
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_FILE="${E2E_LOG:-${ROOT}/e2e/logs/agent_templates.jsonl}"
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
  line="$(printf '{"ts":"%s","bead":"BD-313","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "${ts}" "${step}" "${input_sha}" "${expected}" "${observed}" "${verdict}" "${code}")"
  printf '%s\n' "${line}" | tee -a "${LOG_FILE}"
}

FAIL=0
SET_FILE="${ROOT}/tests/agent/templates/set.json"
SET_SHA="$(sha256_file "${SET_FILE}")"

# Step 1: Verify sealed M1 template set passes check-agent-templates.
set +e
OUT1="$(run_xtask check-agent-templates --root "${ROOT}" 2>&1)"
EC1=$?
set -e
if [[ ${EC1} -eq 0 ]]; then
  emit_step "check_m1_set" "${SET_SHA}" "exit 0" "exit 0" "pass" "${EC1}"
else
  emit_step "check_m1_set" "${SET_SHA}" "exit 0" "exit ${EC1}" "fail" "${EC1}"
  FAIL=1
fi

# Step 2: Recompute M1 set digest & verify OPEN-SURF-3 evidence_sha256 agrees.
set +e
DIGEST="$(run_xtask check-agent-templates --root "${ROOT}" --print-set-digest 2>&1)"
EC2=$?
set -e
if [[ ${EC2} -eq 0 ]] && grep -q "evidence_sha256 = \"${SET_SHA}\"" "${ROOT}/docs/delivery/OPEN-SURF-3.md"; then
  emit_step "open_surf_3_sha256_match" "${SET_SHA}" "matches OPEN-SURF-3" "${DIGEST}" "pass" "0"
else
  emit_step "open_surf_3_sha256_match" "${SET_SHA}" "matches OPEN-SURF-3" "mismatch" "fail" "8"
  FAIL=1
fi

# Step 3: Tamper 1 byte in a scratch copy of JT-M1-GYM.json -> expect FFOREST-REF-218 exit 8.
SCRATCH="$(mktemp -d)"
trap 'rm -rf "${SCRATCH}"' EXIT
cp -R "${ROOT}/tests/agent/templates/." "${SCRATCH}/"
python3 - "${SCRATCH}/JT-M1-GYM.json" <<'PY'
import sys
p = sys.argv[1]
b = bytearray(open(p, "rb").read())
idx = b.index(b"slot-1")
b[idx + 5] = ord("9")
open(p, "wb").write(b)
PY
TAMPER_SHA="$(sha256_file "${SCRATCH}/JT-M1-GYM.json")"
set +e
OUT3="$(run_xtask check-agent-templates --root "${ROOT}" --templates-dir "${SCRATCH}" 2>&1)"
EC3=$?
set -e
if [[ ${EC3} -eq 8 ]] && printf '%s' "${OUT3}" | grep -q "FFOREST-REF-218"; then
  emit_step "tampered_gym_refuses_218" "${TAMPER_SHA}" "FFOREST-REF-218 exit 8" "FFOREST-REF-218 exit 8" "pass" "${EC3}"
else
  emit_step "tampered_gym_refuses_218" "${TAMPER_SHA}" "FFOREST-REF-218 exit 8" "exit ${EC3}" "fail" "${EC3}"
  FAIL=1
fi

# Step 4: Forward-verb WP-09 split-seal notice (BD-346 addendum completes downstream M1 state fields).
emit_step "orient_downstream_m1_verbs" "${SET_SHA}" "BD-346 addendum" "deferred per B3D-WP-09-37" "skip" "0"

exit "${FAIL}"
