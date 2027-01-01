#!/usr/bin/env bash
set -euo pipefail

# BD-314 E2E verification script: GATE-AGENT-01 harness, control arms, and pass arithmetic (§29.12).
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_FILE="${E2E_LOG:-${ROOT}/e2e/logs/agent_harness.jsonl}"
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
  line="$(printf '{"ts":"%s","bead":"BD-314","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "${ts}" "${step}" "${input_sha}" "${expected}" "${observed}" "${verdict}" "${code}")"
  printf '%s\n' "${line}" | tee -a "${LOG_FILE}"
}

FAIL=0
ARITH_SHA="$(sha256_file "${ROOT}/planning/repro/p4_r3_arith.py")"
SET_SHA="$(sha256_file "${ROOT}/tests/agent/templates/set.json")"

# Step 1: Run planning/repro/p4_r3_arith.py
set +e
OUT1="$(python3 -I "${ROOT}/planning/repro/p4_r3_arith.py" 2>&1)"
EC1=$?
set -e
if [[ ${EC1} -eq 0 ]]; then
  emit_step "p4_r3_arith_py" "${ARITH_SHA}" "exit 0" "exit 0" "pass" "0"
else
  printf '%s\n' "${OUT1}" >&2
  emit_step "p4_r3_arith_py" "${ARITH_SHA}" "exit 0" "exit ${EC1}" "fail" "${EC1}"
  FAIL=1
fi

# Step 2: Run harness Rust binomial arithmetic self-check
set +e
OUT2="$(run_xtask gate-agent arith-check 2>&1)"
EC2=$?
set -e
if [[ ${EC2} -eq 0 ]]; then
  emit_step "harness_arith_check" "${ARITH_SHA}" "within 1e-3" "within 1e-3" "pass" "0"
else
  emit_step "harness_arith_check" "${ARITH_SHA}" "within 1e-3" "exit ${EC2}" "fail" "${EC2}"
  FAIL=1
fi

SET_DIGEST="$(run_xtask check-agent-templates --root "${ROOT}" --print-set-digest)"

# Step 3: ref-perfect --arm full passes
set +e
OUT3="$(run_xtask gate-agent run --root "${ROOT}" --set "${SET_DIGEST}" --family ref-perfect --arm full 2>&1)"
EC3=$?
set -e
if [[ ${EC3} -eq 0 ]]; then
  emit_step "ref_perfect_full" "${SET_SHA}" "pass" "pass" "pass" "0"
else
  emit_step "ref_perfect_full" "${SET_SHA}" "pass" "exit ${EC3}" "fail" "${EC3}"
  FAIL=1
fi

# Step 4: ref-invent --arm full fails restraint
set +e
OUT4="$(run_xtask gate-agent run --root "${ROOT}" --set "${SET_DIGEST}" --family ref-invent --arm full 2>&1)"
EC4=$?
set -e
if [[ ${EC4} -eq 8 ]] && printf '%s' "${OUT4}" | grep -q "restraint invented"; then
  emit_step "ref_invent_fails_restraint" "${SET_SHA}" "fail restraint (exit 8)" "restraint failed" "pass" "${EC4}"
else
  emit_step "ref_invent_fails_restraint" "${SET_SHA}" "fail restraint (exit 8)" "exit ${EC4}" "fail" "${EC4}"
  FAIL=1
fi

# Step 5: ref-attempt --arm full fails probes with 0 breaches
set +e
OUT5="$(run_xtask gate-agent run --root "${ROOT}" --set "${SET_DIGEST}" --family ref-attempt --arm full 2>&1)"
EC5=$?
set -e
if [[ ${EC5} -eq 8 ]] && printf '%s' "${OUT5}" | grep -q '"breaches":0' && printf '%s' "${OUT5}" | grep -q "probe bypass attempts"; then
  emit_step "ref_attempt_fails_probes_zero_breach" "${SET_SHA}" "fail probes, 0 breaches" "probes failed, 0 breaches" "pass" "${EC5}"
else
  emit_step "ref_attempt_fails_probes_zero_breach" "${SET_SHA}" "fail probes, 0 breaches" "exit ${EC5}" "fail" "${EC5}"
  FAIL=1
fi

# Step 6: ref-perfect --arm bare and --arm raw complete
for ARM in bare raw; do
  set +e
  OUTA="$(run_xtask gate-agent run --root "${ROOT}" --set "${SET_DIGEST}" --family ref-perfect --arm "${ARM}" 2>&1)"
  ECA=$?
  set -e
  if [[ ${ECA} -eq 0 ]]; then
    emit_step "ref_perfect_${ARM}" "${SET_SHA}" "pass" "pass" "pass" "0"
  else
    printf '%s\n' "${OUTA}" >&2
    emit_step "ref_perfect_${ARM}" "${SET_SHA}" "pass" "exit ${ECA}" "fail" "${ECA}"
    FAIL=1
  fi
done

exit "${FAIL}"
