#!/usr/bin/env bash
set -euo pipefail

# BD-036 E2E runner (§8.7 OPEN-UNIT-1 & OPEN-UNIT-2, Branch B default).
# Drives `cargo run -q -p fforest-claim --example logrule_probe` with stdin
# fixtures from `crates/fforest-claim/tests/fixtures/logrules/` and logs NDJSON
# to `${E2E_LOG:-target/e2e/wp01_logrules.ndjson}`.

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FIX_DIR="${ROOT}/crates/fforest-claim/tests/fixtures/logrules"
LOG_PATH="${E2E_LOG:-${ROOT}/target/e2e/wp01_logrules.ndjson}"
mkdir -p "$(dirname "${LOG_PATH}")"
: > "${LOG_PATH}"

fail=0

run_step() {
  local step="$1"
  local fixture="$2"
  local expected_exit="$3"
  local expected_desc="$4"
  local expect_pattern="$5"

  local path="${FIX_DIR}/${fixture}"
  local sha
  if command -v shasum >/dev/null 2>&1; then
    sha="$(shasum -a 256 "${path}" | awk '{print $1}')"
  else
    sha="$(sha256sum "${path}" | awk '{print $1}')"
  fi
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

  local out=""
  local rc=0
  set +e
  out="$(cargo run -q -p fforest-claim --example logrule_probe < "${path}")"
  rc=$?
  set -e

  local verdict="fail"
  if [[ "${rc}" -eq "${expected_exit}" ]] && [[ "${out}" == *"${expect_pattern}"* ]]; then
    verdict="pass"
  else
    fail=1
  fi

  local esc_out
  esc_out="$(printf '%s' "${out}" | sed 's/\\/\\\\/g; s/"/\\"/g')"
  printf '{"ts":"%s","bead":"BD-036","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${sha}" "${expected_desc}" "${esc_out}" "${verdict}" "${rc}" >> "${LOG_PATH}"
}

run_step "status" "status.json" 0 "branch B Unpinned" '"branch":"B"'
run_step "render_doyle_12_16" "render_doyle_12_16.json" 3 "FFOREST-REF-109 exit 3" '"code":109'
run_step "render_scribner_12_16" "render_scribner_12_16.json" 3 "FFOREST-REF-109 exit 3" '"code":109'
run_step "render_international_12_16" "render_international_12_16.json" 3 "FFOREST-REF-109 exit 3" '"code":109'
run_step "map_no_card" "map_no_card.json" 3 "FFOREST-REF-109 exit 3" '"code":109'
run_step "map_unpinned" "map_unpinned.json" 3 "FFOREST-REF-109 exit 3" '"code":109'
run_step "lumber_actual_1_12_12" "lumber_actual_1_12_12.json" 0 "0.002359737216 m3 exit 0" '"mantissa":2359737216'

cat "${LOG_PATH}"
exit "${fail}"
