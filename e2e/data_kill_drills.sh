#!/usr/bin/env bash
# §33.10 Kill-switch drills E2E harness for KILL-DATA-01, KILL-DATA-02, and KILL-DATA-03 (BD-112).
# Covers every named boundary step in BD-112.
# Never emits "pass" for skipped or blocked steps; exits 0 iff every step passes, else 8.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="$ROOT/e2e/logs"
LOG_FILE="$LOG_DIR/data_kill_drills.jsonl"
mkdir -p "$LOG_DIR"
: > "$LOG_FILE"

ts() { date -u +"%Y-%m-%dT%H:%M:%SZ"; }

sha256_str() {
  if command -v shasum >/dev/null 2>&1; then
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  else
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  fi
}

FAILED=0
emit_step() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local line
  line="$(printf '{"ts":"%s","bead":"BD-112","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "$(ts)" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "$LOG_FILE"
  if [[ "$verdict" != "pass" ]]; then
    FAILED=1
  fi
}

run_verify_step() {
  local step="$1" filter="$2" expected="$3"
  local in_sha
  in_sha="$(sha256_str "verify:$step:$filter")"
  if [[ "${FFOREST_E2E_RUN_CARGO:-0}" != "1" ]]; then
    emit_step "$step" "$in_sha" "$expected" "blocked:set FFOREST_E2E_RUN_CARGO=1 or run cargo test via rch" "blocked" 8
    return
  fi
  set +e
  cargo test --quiet -j 1 --locked -p fforest-verify --features t-layer --lib -- "$filter" >/dev/null 2>&1
  local rc=$?
  set -e
  if [[ "$rc" -eq 0 ]]; then
    emit_step "$step" "$in_sha" "$expected" "ok" "pass" 0
  else
    emit_step "$step" "$in_sha" "$expected" "cargo_exit_${rc}" "fail" 8
  fi
}

run_ingest_step() {
  local step="$1" filter="$2" expected="$3"
  local in_sha
  in_sha="$(sha256_str "ingest:$step:$filter")"
  if [[ "${FFOREST_E2E_RUN_CARGO:-0}" != "1" ]]; then
    emit_step "$step" "$in_sha" "$expected" "blocked:set FFOREST_E2E_RUN_CARGO=1 or run cargo test via rch" "blocked" 8
    return
  fi
  set +e
  cargo test --quiet -j 1 --locked --manifest-path "$ROOT/ingest/Cargo.toml" -p fforest-ingest --lib -- "$filter" >/dev/null 2>&1
  local rc=$?
  set -e
  if [[ "$rc" -eq 0 ]]; then
    emit_step "$step" "$in_sha" "$expected" "ok" "pass" 0
  else
    emit_step "$step" "$in_sha" "$expected" "cargo_exit_${rc}" "fail" 8
  fi
}

# KILL-DATA-01 boundary steps
run_verify_step "kd01_tx_c20_p200" "gates::kill_data::tests::kd01_tx_boundaries" "not_fired"
run_verify_step "kd01_tx_c19" "gates::kill_data::tests::kd01_tx_boundaries" "fired:gulf_south:BlockedByData"
run_verify_step "kd01_tx_p199" "gates::kill_data::tests::kd01_tx_boundaries" "fired:gulf_south:BlockedByData"
run_verify_step "kd01_ttpt_half_half" "gates::kill_data::tests::kd01_ttpt_two_consecutive_strict" "not_fired"
run_verify_step "kd01_ttpt_51_51" "gates::kill_data::tests::kd01_ttpt_two_consecutive_strict" "fired:ttpt_frozen_replay:no_ldaf_swap"
run_verify_step "kd01_ttpt_51_49" "gates::kill_data::tests::kd01_ttpt_two_consecutive_strict" "not_fired"
run_verify_step "kd01_ttpt_suspended" "gates::kill_data::tests::kd01_ttpt_two_consecutive_strict" "fired:ttpt_suspended"
run_verify_step "kd01_archived_m0" "gates::kill_data::tests::kd01_archived_issue_accepted_at_m0" "archived_accepted_at_m0"
run_verify_step "kd01_la_only" "gates::kill_data::tests::kd01_la_only_owner_thresholds" "fired:east_tx_only_fixture_thresholds"
run_verify_step "kd01_pending_268" "gates::kill_data::tests::kd01_pending_268_counts_neither" "not_fired:pending_counts_neither"

# KILL-DATA-02 boundary steps (operational trigger off before M2)
run_verify_step "kd02_24mo_3" "gates::kill_data::tests::kd02_three_states_over_24" "not_fired"
run_verify_step "kd02_25mo_2" "gates::kill_data::tests::kd02_three_states_over_24" "not_fired"
run_verify_step "kd02_25mo_3" "gates::kill_data::tests::kd02_three_states_over_24" "fired:BlockedByData"
run_verify_step "kd02_day_of_month" "gates::kill_data::tests::kd02_day_of_month_ignored" "2024-01-31->2026-01-30=24;2026-02-01=25"
run_verify_step "kd02_halt" "gates::kill_data::tests::kd02_halt_needs_notice_snapshot" "fired_only_with_fmt_snap_1"
run_verify_step "kd02_off_before_m2" "gates::kill_data::tests::kd02_operational_off_before_m2" "operational_fired=false_at_m0_m1"

# KILL-DATA-03 continuous guard and withdrawal steps
run_ingest_step "kd03_plant_linkage" "revoke::tests::protected_linkage_entry_form" "entry_form:ProtectedLinkage:no_source_line"
run_ingest_step "kd03_plant_terms" "revoke::tests::excluded_terms_evidence_sha256" "source_form:ExcludedTerms:sha256_bound"
run_ingest_step "kd03_closure" "revoke::tests::reverse_closure_exact" "closure={D1,D2,E};U_untouched"
run_ingest_step "kd03_tombstones" "revoke::tests::tombstone_per_member_append_only" "4_lines_append_only"
run_ingest_step "kd03_withdraw" "revoke::tests::guard_source_form_excluded_terms" "withdrawn_in_(format_id,digest)_order"
run_ingest_step "kd03_receipts_retained" "revoke::tests::restricted_receipts_retained" "custody_and_mirror_receipts_intact"
run_ingest_step "kd03_rebuild_clean" "revoke::tests::rebuild_has_no_protected_payload" "scan_hits=0"
run_ingest_step "kd03_journal_chain" "revoke::tests::datatomb_line_format" "seq_from_1_prev_chain_valid"
run_ingest_step "kd03_read_275" "revoke::tests::withdrawn_digest_open_275" "FFOREST-REF-275:exit=7"
run_ingest_step "kd03_outcome" "revoke::tests::kd03_outcome_confirmed_harmful" "ConfirmedHarmful"

if [[ "$FAILED" -ne 0 ]]; then
  exit 8
fi
exit 0
