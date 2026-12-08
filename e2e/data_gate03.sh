#!/usr/bin/env bash
# BD-111: GATE-DATA-03 M1 MVC-0 corpus gate harness (oracle-lane Landbase, MVC-0 manifest,
# quarantine conservation, EVALID/vintage isolation, mill KAT, FMT-COVMASK-1, FVS parity ref).
# Emits one JSON line per step to stdout and e2e/logs/data_gate03.jsonl.
# Never fabricates "pass" verdicts when M1 artifacts (BD-149 oracle Landbase, later promoted
# FMT-CORPUS-1 MVC-0 manifest, BD-189 GATE-GROW-ORACLE-01 record, or BD-130 manifest module)
# are absent. Exits 0 only when every step passes, else 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_DIR="${ROOT_DIR}/e2e/logs"
LOG_FILE="${LOG_DIR}/data_gate03.jsonl"
GATES_TOML="${ROOT_DIR}/registries/gates.toml"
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
  line="$(printf '{"ts":"%s","bead":"BD-111","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "${LOG_FILE}"
  if [[ "$verdict" != "pass" ]]; then
    OVERALL_EXIT=8
  fi
}

GATES_SHA="$(sha_of_file "${GATES_TOML}")"
ZERO_SHA="0000000000000000000000000000000000000000000000000000000000000000"

emit_step "register_run_slot" "${GATES_SHA}" \
  '{"exit":0,"outcome":"RunsAppended","dup_code":"FFOREST-REF-240","argv_code":"FFOREST-REF-240"}' \
  '{"status":"blocked","reason":"requires owner M1 run-slot registration via xtask gate record GATE-DATA-03 --register"}' \
  "blocked" 8

emit_step "landbase_root" "${ZERO_SHA}" \
  '{"verified":true,"refusal_on_error":"FFOREST-REF-130"}' \
  '{"status":"blocked","reason":"pinned M1 oracle-lane LandbaseId (BD-149 / BD-131) not yet promoted"}' \
  "blocked" 8

emit_step "landbase_producer" "${ZERO_SHA}" \
  '{"producer":"ExternalOracle","matches_pinned_recipe":true}' \
  '{"status":"blocked","reason":"oracle-lane Landbase manifest (BD-149) absent"}' \
  "blocked" 8

emit_step "landbase_transferred" "${ZERO_SHA}" \
  '{"evidence_class":"Transferred","all_areas_transferred":true}' \
  '{"status":"blocked","reason":"oracle-lane Landbase manifest (BD-149) absent"}' \
  "blocked" 8

emit_step "landbase_timely" "${ZERO_SHA}" \
  '{"decision_log_date_lte_month3":true}' \
  '{"status":"blocked","reason":"BD-149 decision-log entry absent"}' \
  "blocked" 8

emit_step "landbase_not_certifiable" "${ZERO_SHA}" \
  '{"code":"FFOREST-REF-259","exit":8}' \
  '{"status":"blocked","reason":"BD-130 fforest_landbase::manifest::require_certifiable and BD-149 manifest pending"}' \
  "blocked" 8

emit_step "landbase_bound" "${ZERO_SHA}" \
  '{"compiled_landbase_digests_contains_pinned":true}' \
  '{"status":"blocked","reason":"later promoted FMT-CORPUS-1 MVC-0 manifest binding LandbaseId absent"}' \
  "blocked" 8

emit_step "corpus_sources" "${ZERO_SHA}" \
  '{"missing_required_sources":0,"t4":0,"chm_lidar":0}' \
  '{"status":"blocked","reason":"promoted MVC-0 corpus manifest absent"}' \
  "blocked" 8

emit_step "corpus_synthetic_false" "${ZERO_SHA}" \
  '{"synthetic":false,"refusal_if_true":"FFOREST-REF-259"}' \
  '{"status":"blocked","reason":"promoted MVC-0 corpus manifest absent"}' \
  "blocked" 8

emit_step "quarantine_zero_drop" "${ZERO_SHA}" \
  '{"rows_dropped":0,"conservation":true}' \
  '{"status":"blocked","reason":"live MVC-0 QuarantineReport digests absent"}' \
  "blocked" 8

emit_step "evalid_isolation" "${ZERO_SHA}" \
  '{"single_evalid_per_query":true,"refusal_on_mix":"FFOREST-REF-257"}' \
  '{"status":"blocked","reason":"promoted MVC-0 FIADB snapshots absent"}' \
  "blocked" 8

emit_step "vintage_pins" "${ZERO_SHA}" \
  '{"missing_vintage_258":0,"edition_mix_113":0}' \
  '{"status":"blocked","reason":"promoted MVC-0 FIADB snapshots absent"}' \
  "blocked" 8

emit_step "mill_kat" "${ZERO_SHA}" \
  '{"allocation_kt":[500,500,600],"breach_code":"FFOREST-REF-271","real_name_code":"FFOREST-REF-266"}' \
  '{"status":"blocked","reason":"promoted FMT-MILLU-1 root (BD-105) absent"}' \
  "blocked" 8

emit_step "mask_coverage" "${ZERO_SHA}" \
  '{"mandatory_covmask_decoded":true,"zero_coercion_254":0}' \
  '{"status":"blocked","reason":"promoted FMT-COVMASK-1 SSURGO forprod mask root absent"}' \
  "blocked" 8

emit_step "verify_hashes" "${ZERO_SHA}" \
  '{"mismatch_218":0,"missing_267":0}' \
  '{"status":"blocked","reason":"promoted MVC-0 corpus members absent"}' \
  "blocked" 8

emit_step "fvs_parity_ref" "${ZERO_SHA}" \
  '{"gate":"GATE-GROW-ORACLE-01","referenced_by_gate_record_id":true}' \
  '{"status":"blocked","reason":"GATE-GROW-ORACLE-01 GateRecordId (BD-156 / BD-189) absent"}' \
  "blocked" 8

emit_step "summary" "${GATES_SHA}" \
  '{"all_steps":"pass","unarmed_kill_assessment":"KILL-DATA-03"}' \
  '{"status":"blocked","blocked_steps":16,"reason":"M1 canonical GATE-DATA-03 run awaits BD-130, BD-149, promoted MVC-0 corpus, and BD-189"}' \
  "blocked" 8

exit "${OVERALL_EXIT}"
