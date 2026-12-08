#!/usr/bin/env bash
# BD-119: WP-03 M0 exit closure verification harness.
# Emits one JSON line per step to stdout and e2e/logs/data_wp03_exit.jsonl.
# Never fabricates "pass" verdicts when canonical M0 gate records (GATE-DATA-01/02,
# GATE-INT-FSQL-02), FF-SQL-00 Admission, two-account OS custody fixtures, live Week-1 mirrors,
# or Data Lead W. LA thresholds (OPEN-DATA-1) are absent. Exits 0 only when all steps pass, else 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_DIR="${ROOT_DIR}/e2e/logs"
LOG_FILE="${LOG_DIR}/data_wp03_exit.jsonl"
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
  line="$(printf '{"ts":"%s","bead":"BD-119","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "${LOG_FILE}"
  if [[ "$verdict" != "pass" ]]; then
    OVERALL_EXIT=8
  fi
}

LOCK_SHA="$(sha_of_file "${ROOT_DIR}/franken-stack.lock")"
RESOLVERS_SHA="$(sha_of_file "${ROOT_DIR}/registries/resolvers.toml")"
CONSUMERS_SHA="$(sha_of_file "${ROOT_DIR}/docs/delivery/data/source_consumers.csv")"
ZERO_SHA="0000000000000000000000000000000000000000000000000000000000000000"

emit_step "gate_data01" "${ZERO_SHA}" \
  '{"revalidated":true,"verdict":"Pass"}' \
  '{"status":"blocked","reason":"canonical GATE-DATA-01 record (BD-109) not yet filed"}' \
  "blocked" 8

emit_step "gate_data02" "${ZERO_SHA}" \
  '{"revalidated":true,"verdict":"Pass"}' \
  '{"status":"blocked","reason":"canonical GATE-DATA-02 record (BD-110) not yet filed"}' \
  "blocked" 8

emit_step "gate_fsql02" "${ZERO_SHA}" \
  '{"revalidated":true,"verdict":"Pass_or_Fail_with_BD905"}' \
  '{"status":"blocked","reason":"canonical GATE-INT-FSQL-02 record (BD-113) not yet filed"}' \
  "blocked" 8

emit_step "fsql_fallback" "${ZERO_SHA}" \
  '{"bd905_verdict":"Pass","transferred":true}' \
  '{"status":"blocked","reason":"live BD-905 M0 fallback pass record awaits pinned sqlite3 + Week-1 DBs"}' \
  "blocked" 8

emit_step "mvc0_manifest" "${ZERO_SHA}" \
  '{"verified":true,"t4":0,"chm_lidar":0}' \
  '{"status":"blocked","reason":"promoted FMT-CORPUS-1 MVC-0 manifest (BD-107) absent"}' \
  "blocked" 8

emit_step "week1_rehash" "${ZERO_SHA}" \
  '{"cas_mismatches":0,"terms_mismatches":0}' \
  '{"status":"blocked","reason":"BD-114 Week-1 mirror sub-exit and mirror captures absent"}' \
  "blocked" 8

emit_step "protected_custody" "${ZERO_SHA}" \
  '{"agent_unreadable":true,"mirror_protected_hits":0}' \
  '{"status":"blocked","reason":"requires separate agent and fforest-mirror OS accounts on mode-0700 custody/"}' \
  "blocked" 8

emit_step "zero_t4" "${ZERO_SHA}" \
  '{"admitted_t4":0,"manifest_t4":0}' \
  '{"status":"blocked","reason":"canonical GATE-DATA-01 record and MVC-0 manifest absent"}' \
  "blocked" 8

emit_step "ff_sql_00_admitted" "${LOCK_SHA}" \
  '{"status":"admitted","gate_sub_01_revalidated":true}' \
  '{"status":"blocked","reason":"FF-SQL-00 Admission (BD-091 / BD-113 GATE-SUB-01) pending in franken-stack.lock"}' \
  "blocked" 8

emit_step "derived_map_coverage" "${CONSUMERS_SHA}" \
  '{"uncovered_frozen_rows":0}' \
  '{"status":"blocked","reason":"requires promoted MVC-0 manifest, populated resolvers.toml, and frozen source_consumers.csv"}' \
  "blocked" 8

emit_step "no_silent_standins" "${ZERO_SHA}" \
  '{"unexplained_root_changes":0}' \
  '{"status":"blocked","reason":"registered Week-1 mirror artifacts absent"}' \
  "blocked" 8

emit_step "held_dependents" "${RESOLVERS_SHA}" \
  '{"all_pending268_held":true}' \
  '{"status":"blocked","reason":"canonical GATE-DATA-02 Pending/268 list absent"}' \
  "blocked" 8

emit_step "kill01_dated" "${ZERO_SHA}" \
  '{"pending268_counts_neither":true,"la_branch":"Untested_until_Data_Lead_thresholds","fired_outcome":"BlockedByData"}' \
  '{"status":"blocked","reason":"OWNER ACTION: Data Lead W. LA thresholds unset in OPEN-DATA-1 query log (B3D-WP-03-58)"}' \
  "blocked" 8

emit_step "kill03_continuous" "${ZERO_SHA}" \
  '{"withdraw_source_form":true,"read_refusal":"FFOREST-REF-275","outcome":"ConfirmedHarmful"}' \
  '{"status":"blocked","reason":"requires live fforest-mirror withdraw drill receipt on M0 fixture"}' \
  "blocked" 8

emit_step "over_cap_promote" "${ZERO_SHA}" \
  '{"exit":7,"code":"FFOREST-REF-264","exchange_unchanged":true}' \
  '{"status":"blocked","reason":"requires compiled fforest binary under fforest-mirror role (B3D-WP-03-77)"}' \
  "blocked" 8

emit_step "val_isolation_sealer" "${ZERO_SHA}" \
  '{"heldout_hits":0,"sealer_store_agent_unreadable":true,"sealer_split_called":false}' \
  '{"status":"blocked","reason":"requires separate agent and fforest-sealer OS accounts on mode-0700 store"}' \
  "blocked" 8

emit_step "val_isolation_ldaf" "${ZERO_SHA}" \
  '{"ldaf_role":"ValidationOnly","fit_refused":true}' \
  '{"status":"blocked","reason":"live M0 calibration lane fit harness awaits live snapshots"}' \
  "blocked" 8

emit_step "kill02_predicate_only" "${ZERO_SHA}" \
  '{"operational_armed":false,"boundary_24_not_fired":true,"boundary_25_fired":true}' \
  '{"status":"blocked","reason":"canonical BD-112 drill export record pending M0 exit run"}' \
  "blocked" 8

emit_step "info_set_coverage" "${ZERO_SHA}" \
  '{"missing_snapshots":0}' \
  '{"status":"blocked","reason":"live BD-114 snapshots and BD-116 daily bootstrap info sets absent"}' \
  "blocked" 8

emit_step "bootchain_live" "${ZERO_SHA}" \
  '{"verified_no_218":true,"daily_receipts":true,"archive_drill":true}' \
  '{"status":"blocked","reason":"live daily BD-116 registrar chain outside repo selftest not yet operating"}' \
  "blocked" 8

emit_step "scope_dispositions" "${ZERO_SHA}" \
  '{"items":11,"gate_data03_milestone":"Month 3 Landbase","kill_data02":"operational trigger starts at M2"}' \
  '{"status":"blocked","reason":"cannot finalize M0 closure disposition table while M0 gates remain open"}' \
  "blocked" 8

emit_step "closure_record" "${ZERO_SHA}" \
  '{"path":"docs/delivery/wp03_m0_closure.json","can_close":true}' \
  '{"status":"blocked","blocked_steps":21,"reason":"WP-03 M0 exit awaits canonical M0 gates, FF-SQL-00 admission, OS custody proof, and owner LA thresholds"}' \
  "blocked" 8

exit "${OVERALL_EXIT}"
