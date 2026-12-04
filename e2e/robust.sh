#!/usr/bin/env bash
set -euo pipefail

# BD-654 E2E runner (§7.4 ADR-CLAIM-10, FMT-ROBUST-1).
# Usage: bash e2e/robust.sh > target/e2e/robust.ndjson

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FIX_DIR="${ROOT}/tests/fixtures/robust"

fail=0

run_case() {
  local step="$1"
  local file="$2"
  local expected_desc="$3"
  local pat1="$4"
  local pat2="$5"

  local path="${FIX_DIR}/${file}"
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
  out="$(cargo run -q -p fforest-claim --example robust_probe < "${path}")"
  rc=$?
  set -e

  local verdict="fail"
  if [[ "${rc}" -eq 0 ]] && [[ "${out}" == *"${pat1}"* ]] && [[ "${out}" == *"${pat2}"* ]]; then
    verdict="pass"
  else
    fail=1
  fi

  local esc_out
  esc_out="$(printf '%s' "${out}" | sed 's/\\/\\\\/g; s/"/\\"/g')"
  printf '{"ts":"%s","bead":"BD-654","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${sha}" "${expected_desc}" "${esc_out}" "${verdict}" "${rc}"
}

run_case "cancel_12u_10u" "cancel_12u_10u.json" \
  "Certified exact 2/1 with FMT-ROBUST-1 digest 2dc75857..." \
  '"verdict":"Certified"' \
  '"cert_digest":"2dc758577f3b2be57a72175627f0ea3db6d906299c0b7dd2cbc9a6993f31a262"'

run_case "independent_uv" "independent_uv.json" \
  "Indeterminate [-2/1, 6/1]" \
  '"verdict":"Indeterminate"' \
  '"lower":"-2/1"'

run_case "joint_3_2u_2v" "joint_3_2u_2v.json" \
  "Indeterminate [-1/1, 3/1] with proof digest 3007cfa5..." \
  '"verdict":"Indeterminate"' \
  '"proof_digest":"3007cfa5be1a5f4c49f35b9afa952d83716f7a3d732bbbd7b77b9a7658d8a973"'

run_case "finite_domain" "finite_domain.json" \
  "Certified [2/1, 4/1]" \
  '"verdict":"Certified"' \
  '"upper":"4/1"'

run_case "infeasible" "infeasible.json" \
  "Indeterminate with null cert_digest" \
  '"verdict":"Indeterminate"' \
  '"cert_digest":null'

exit "${fail}"
