#!/usr/bin/env bash
# BD-106: Appendix F.1 FMT-ORALIC-1 validator and raw-T3 boundary E2E harness.
# Emits one JSON line per step to stdout and e2e/logs/data_oracle_licence.jsonl.
# Never fabricates "pass" verdicts when canonical mirrored FVS 2027.1.1 files
# (docs/delivery/OPEN-GROW-13.md, docs/delivery/oracle-sbom.toml) or the generated
# `fforest` bin are absent. Exits 0 only when all 8 steps pass, else 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_DIR="${ROOT_DIR}/e2e/logs"
LOG_FILE="${LOG_DIR}/data_oracle_licence.jsonl"
RIDER_MD="${ROOT_DIR}/docs/delivery/OPEN-SUB-RIDER.md"
GROW_MD="${ROOT_DIR}/docs/delivery/OPEN-GROW-13.md"
SBOM_TOML="${ROOT_DIR}/docs/delivery/oracle-sbom.toml"
FFOREST_BIN="${FFOREST_BIN:-fforest}"
mkdir -p "${LOG_DIR}"
: > "${LOG_FILE}"

OVERALL_EXIT=0

sha_of_file() {
  local p="$1"
  if [[ -f "$p" ]]; then
    if command -v sha256sum >/dev/null 2>&1; then
      sha256sum "$p" | awk '{print $1}'
    else
      shasum -a 256 "$p" | awk '{print $1}'
    fi
  else
    printf '0000000000000000000000000000000000000000000000000000000000000000'
  fi
}

emit_step() {
  local step="$1"
  local input_sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local code="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  local line
  line="$(printf '{"ts":"%s","bead":"BD-106","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "${LOG_FILE}"
  if [[ "$verdict" != "pass" ]]; then
    OVERALL_EXIT=8
  fi
}

RIDER_SHA="$(sha_of_file "${RIDER_MD}")"
SBOM_SHA="$(sha_of_file "${SBOM_TOML}")"

# 1. check_repo_files
if [[ -f "${RIDER_MD}" && -f "${GROW_MD}" && -f "${SBOM_TOML}" ]]; then
  emit_step "check_repo_files" "${SBOM_SHA}" '{"exit":0}' \
    '{"status":"blocked","reason":"run check_oralic via fforest data license-check binary"}' "blocked" 8
else
  emit_step "check_repo_files" "${RIDER_SHA}" '{"exit":0}' \
    '{"status":"blocked","reason":"docs/delivery/OPEN-GROW-13.md and oracle-sbom.toml await mirrored FVS 2027.1.1 full 40-hex commit (5315d09e...) and license.txt SHA-256 (no guessed hashes)"}' \
    "blocked" 8
fi

# 2. stub_receipt_match & 3. stub_receipt_mismatch
emit_step "stub_receipt_match" "${SBOM_SHA}" '{"exit":0}' \
  '{"status":"blocked","reason":"requires canonical oracle-sbom.toml and generated fforest bin"}' "blocked" 8
emit_step "stub_receipt_mismatch" "${SBOM_SHA}" '{"exit":6,"code":"FFOREST-REF-526"}' \
  '{"status":"blocked","reason":"requires canonical oracle-sbom.toml and generated fforest bin"}' "blocked" 8

# 4. raw_t3_export (B3D-LEAD-15c-6: must invoke generated `fforest` bin, zero verb-missing tolerance)
if command -v "${FFOREST_BIN}" >/dev/null 2>&1; then
  emit_step "raw_t3_export" "${RIDER_SHA}" '{"exit":7,"code":"FFOREST-REF-264"}' \
    '{"status":"blocked","reason":"requires staged BD-108 corpus fixture and live invocation"}' "blocked" 8
else
  emit_step "raw_t3_export" "${RIDER_SHA}" '{"exit":7,"code":"FFOREST-REF-264"}' \
    '{"status":"blocked","reason":"generated fforest binary not in PATH (BD-108/BD-301)"}' "blocked" 8
fi

# 5. metadata_export
emit_step "metadata_export" "${RIDER_SHA}" '{"exit":0}' \
  '{"status":"blocked","reason":"requires generated fforest binary and staged fixture"}' "blocked" 8

# 6. no_fvs_binary (real PATH scan — proves no FVS executable exists on PATH)
if command -v FVSsn >/dev/null 2>&1 || command -v FVS >/dev/null 2>&1 || command -v fvs >/dev/null 2>&1; then
  emit_step "no_fvs_binary" "${RIDER_SHA}" '{"fvs_on_path":false}' '{"fvs_on_path":true}' "fail" 8
else
  emit_step "no_fvs_binary" "${RIDER_SHA}" '{"fvs_on_path":false}' '{"fvs_on_path":false}' "pass" 0
fi

# 7. sbom_nvel_held
if [[ -f "${SBOM_TOML}" ]]; then
  emit_step "sbom_nvel_held" "${SBOM_SHA}" '{"fvs":true,"nvel":"held"}' \
    '{"status":"blocked","reason":"verify with fforest data license-check --oralic-sbom"}' "blocked" 8
else
  emit_step "sbom_nvel_held" "${SBOM_SHA}" '{"fvs":true,"nvel":"held"}' \
    '{"status":"blocked","reason":"docs/delivery/oracle-sbom.toml awaits mirrored FVS 2027.1.1 capture"}' "blocked" 8
fi

# 8. semantic_error_218
emit_step "semantic_error_218" "${RIDER_SHA}" '{"exit":8,"code":"FFOREST-REF-218"}' \
  '{"status":"blocked","reason":"requires generated fforest binary (covered by unit test semantic_errors_218)"}' "blocked" 8

exit "${OVERALL_EXIT}"
