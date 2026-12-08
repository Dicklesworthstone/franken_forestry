#!/usr/bin/env bash
# BD-331: GATE-WEDGE-01 M0 wedge data-sufficiency harness (§5.2, ADR-WEDGE-01, BET-5).
# Supports: bash e2e/wedge_data_sufficiency.sh [--log <path>.ndjson]
# Emits one JSON line per step to stdout and the log file.
# Never fabricates "pass" verdicts when live BD-114 FIADB/TTPT snapshots, BD-179 fact receipts,
# Data Lead OPEN-DATA-1 W. LA thresholds, or compiled xtask are absent. Exits 0 only if all pass, else 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_FILE="${ROOT_DIR}/e2e/logs/wedge_data_sufficiency.ndjson"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --log)
      shift
      if [[ $# -eq 0 ]]; then
        printf 'missing argument after --log\n' >&2
        exit 2
      fi
      LOG_FILE="$1"
      shift
      ;;
    *)
      printf 'unknown argument: %s\n' "$1" >&2
      exit 2
      ;;
  esac
done

mkdir -p "$(dirname "${LOG_FILE}")"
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
  line="$(printf '{"ts":"%s","bead":"BD-331","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "${LOG_FILE}"
  if [[ "$verdict" != "pass" ]]; then
    OVERALL_EXIT=8
  fi
}

GATES_SHA="$(sha_of_file "${ROOT_DIR}/registries/gates.toml")"
ZERO_SHA="0000000000000000000000000000000000000000000000000000000000000000"

emit_step "verify_bd114_digests" "${ZERO_SHA}" \
  '{"fiadb_snapshot_verified":true,"ttpt_snapshots_verified":true}' \
  '{"status":"blocked","reason":"BD-114 live FIADB and TTPT snapshots not yet captured"}' \
  "blocked" 8

emit_step "run_pinned_sqlite3_query" "${ZERO_SHA}" \
  '{"pinned_tx_expgrow_evalid":true,"recomputed_s14_counts":true,"no_plt_cn_leaked":true}' \
  '{"status":"blocked","reason":"requires BD-114 FIADB snapshot, BD-179 EXPGROW fact receipts, and BD-099 provisional query log"}' \
  "blocked" 8

emit_step "quarantine_ttpt_issues" "${ZERO_SHA}" \
  '{"last_two_expected_issues":true,"suppressed_as_redacted":true,"zero_coercion_254":0}' \
  '{"status":"blocked","reason":"requires Data Lead expected TTPT issues and captured PDF SHA-256 dialect tokens"}' \
  "blocked" 8

emit_step "compute_verdict" "${ZERO_SHA}" \
  '{"tx_counties_gte":20,"tx_pairs_gte":200,"ttpt_at_least_one_lte_half":true}' \
  '{"status":"blocked","reason":"cannot compute canonical verdict without live FIA and TTPT inputs; OWNER ACTION: W. LA thresholds unset"}' \
  "blocked" 8

emit_step "register_and_record_gate" "${GATES_SHA}" \
  '{"claim":"Reconciliation","owner":"2","arms":["KILL-DATA-01"],"scope":"wedge","milestone":"M0"}' \
  '{"status":"blocked","reason":"requires clean commit of GATE-WEDGE-01 row via xtask gate record GATE-WEDGE-01 --register before recording"}' \
  "blocked" 8

emit_step "write_bet5_adr" "${ZERO_SHA}" \
  '{"path":"docs/adr/BET-5.md","cites_gate_record_id":true}' \
  '{"status":"blocked","reason":"canonical GATE-WEDGE-01 GateRecordId not yet filed"}' \
  "blocked" 8

emit_step "dry_rerun_determinism" "${ZERO_SHA}" \
  '{"byte_identical_record":true}' \
  '{"status":"blocked","reason":"awaits canonical record run"}' \
  "blocked" 8

exit "${OVERALL_EXIT}"
