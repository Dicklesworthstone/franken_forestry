#!/usr/bin/env bash
# BD-101 E2E harness (M0 Week-1 TreeMap 2023, LF 2025 CONUS Final, LCMS v2025-11, SSURGO,
# 3DEP DEM, ECOMAP 2007, TIGER/Line roads, EDW roads).
# Emits honest "blocked" exit-8 JSONL verdicts until full binary CLI wiring, pinned GDAL
# FF-ORA digest, reviewed selection rows, and live captures exist (B3D-WP-03-13, -32, -86).
set -euo pipefail

MODE="fixture"
if [[ "${1:-}" == "--live" ]]; then
  MODE="live"
fi

LOG_DIR="e2e/logs"
LOG_FILE="${LOG_DIR}/data_week1_rasters_soils.jsonl"
mkdir -p "${LOG_DIR}"
: > "${LOG_FILE}"

TS="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
ZERO_SHA="0000000000000000000000000000000000000000000000000000000000000000"

emit() {
  local step="$1" expected="$2" observed="$3" verdict="$4" code="$5"
  local line
  printf -v line '{"ts":"%s","bead":"BD-101","mode":"%s","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "${TS}" "${MODE}" "${step}" "${ZERO_SHA}" "${expected}" "${observed}" "${verdict}" "${code}"
  printf '%s\n' "${line}" | tee -a "${LOG_FILE}"
}

if [[ "${MODE}" == "live" ]]; then
  REASON="blocked: live Week-1 reviewed selection list, GDAL FF-ORA pin, and BD-115 captures pending (B3D-WP-03-13, -32, -86)"
else
  REASON="blocked: fixture CLI invocation requires built fforest-ingest & pinned GDAL binary; run offline unit tests via rch: cargo test --manifest-path ingest/Cargo.toml -p fforest-ingest --lib sources::rasters_soils::tests"
fi

for step in admit_fixture pending_268_hold ssurgo_mask_required landfire_prior_256 treemap_pixel_255 release_label_exact tamper_218 gpkg_named gpkg_dialect covmask_store custody_only idempotent mask_via_pinned_gdal mask_gdal_unpinned_526; do
  emit "${step}" "pass" "${REASON}" "blocked" 8
done

exit 8
