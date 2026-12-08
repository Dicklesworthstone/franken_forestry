#!/usr/bin/env bash
# BD-102 E2E harness (M0 Week-1 at-risk federal series: GHGRP AA, TPO, pre-2025 IDS + extent,
# Treesearch, >=2 USFS RDA loblolly trials).
# Emits honest "blocked" exit-8 JSONL verdicts until full binary CLI wiring, reviewed selection
# rows, verified GHGRP/IDS URLs, pinned GDAL FF-ORA digest, and live captures exist.
set -euo pipefail

MODE="fixture"
if [[ "${1:-}" == "--live" ]]; then
  MODE="live"
fi

LOG_DIR="e2e/logs"
LOG_FILE="${LOG_DIR}/data_week1_federal.jsonl"
mkdir -p "${LOG_DIR}"
: > "${LOG_FILE}"

TS="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
ZERO_SHA="0000000000000000000000000000000000000000000000000000000000000000"

emit() {
  local step="$1" expected="$2" observed="$3" verdict="$4" code="$5"
  local line
  printf -v line '{"ts":"%s","bead":"BD-102","mode":"%s","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "${TS}" "${MODE}" "${step}" "${ZERO_SHA}" "${expected}" "${observed}" "${verdict}" "${code}"
  printf '%s\n' "${line}" | tee -a "${LOG_FILE}"
}

if [[ "${MODE}" == "live" ]]; then
  REASON="blocked: live Week-1 reviewed selection list, verified GHGRP/IDS publisher URLs, GDAL FF-ORA pin, and BD-115 captures pending (B3D-WP-03-13, -36, -86)"
else
  REASON="blocked: fixture CLI invocation requires built fforest-ingest & pinned GDAL binary; run offline unit tests via rch: cargo test --manifest-path ingest/Cargo.toml -p fforest-ingest --lib sources::federal_at_risk::tests"
fi

for step in admit_fixture rda_two_trials ids_extent_required ids_2025_refused ids_dmsm_split tpo_inversion_252 fpl_t3 url_unverified_268 ids_covmask custody_only pending_hold tamper_218 idempotent ids_mask_via_pinned_gdal ids_mask_gdal_unpinned_526; do
  emit "${step}" "pass" "${REASON}" "blocked" 8
done

exit 8
