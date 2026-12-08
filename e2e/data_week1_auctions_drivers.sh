#!/usr/bin/env bash
# BD-104: WA DNR, BCTS, BC 2026 IAM/CAM, declared MVC-0 drivers & FMT-PRESALE-1 E2E harness.
# Emits one JSON line per step to stdout and e2e/logs/data_week1_auctions_drivers.jsonl.
# Never fabricates "pass" verdicts while owner-reviewed m0_week1_selection.md rows, real captures,
# owner method/basis answers, or generated `fforest` bin are absent. Exits 0 iff all pass, else 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_DIR="${ROOT_DIR}/e2e/logs"
LOG_FILE="${LOG_DIR}/data_week1_auctions_drivers.jsonl"
MANIFEST="${ROOT_DIR}/registries/m0_week1_mirror.toml"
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
  local expected="$2"
  local observed="$3"
  local verdict="$4"
  local code="$5"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  local line
  line="$(printf '{"ts":"%s","bead":"BD-104","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}' \
    "$ts" "$step" "$(sha_of_file "${MANIFEST}")" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "${LOG_FILE}"
  if [[ "$verdict" != "pass" ]]; then
    OVERALL_EXIT=8
  fi
}

for step in admit_fixture census_vs_fred bps_publisher iam_cam_separate bcts_bulk_pending \
            wa_no_bid native_units volumes_distinct ogl_bc_notice_253 prism_t3 \
            wpu0811_discontinued declared_drivers unit_rows unstated_method_260 custody_330 \
            presale_snapshot presale_classified presale_manifest_golden presale_wa_dnr_from_bd115 \
            idempotent; do
  case "$step" in
    bcts_bulk_pending|wpu0811_discontinued) exp='{"code":"FFOREST-REF-268","exit":5}' ;;
    ogl_bc_notice_253) exp='{"code":"FFOREST-REF-253","exit":7}' ;;
    unstated_method_260) exp='{"code":"FFOREST-REF-260","exit":3}' ;;
    custody_330) exp='{"code":"FFOREST-REF-330","exit":7}' ;;
    *) exp='{"verdict":"pass","exit":0}' ;;
  esac
  emit_step "$step" "$exp" \
    '{"status":"blocked","reason":"requires owner-reviewed m0_week1_selection.md rows, real captures, and generated fforest bin; library checks live in fforest_ingest::sources::auctions_drivers::tests"}' \
    "blocked" 8
done

exit "${OVERALL_EXIT}"
