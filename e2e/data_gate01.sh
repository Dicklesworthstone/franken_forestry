#!/usr/bin/env bash
# §33.10 GATE-DATA-01 public-data firewall compliance battery E2E harness (BD-109).
# Dry check unless invoked via `xtask gate record GATE-DATA-01 -- bash e2e/data_gate01.sh`.
# Real-lane counters remain blocked until owner custody/dictionary.toml and non-synthetic
# Week-1 mirrors exist (B3D-WP-03-06). Never emits "pass" for skipped or blocked steps;
# exits 0 iff every step passes, else 8.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="$ROOT/e2e/logs"
LOG_FILE="$LOG_DIR/data_gate01.jsonl"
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
  line="$(printf '{"ts":"%s","bead":"BD-109","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "$(ts)" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "$LOG_FILE"
  if [[ "$verdict" != "pass" ]]; then
    FAILED=1
  fi
}

run_verify_step() {
  local step="$1" filter="$2" expected="$3"
  local in_sha
  in_sha="$(sha256_str "data01:$step:$filter")"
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

run_verify_step "register_run_slot" "gates::data01::tests::register_run_slot" "exit:0:RunsAppended;dup_and_argv:240/8"
run_verify_step "definition" "gates::data01::tests::control_table_is_frozen" "FMT-GATE-1_and_controls_digest_match"
run_verify_step "control_251_sk_sfvi" "gates::data01::tests::control_sk_sfvi_251" "FFOREST-REF-251:exit=7"
run_verify_step "control_252_tpo_below_cell" "gates::data01::tests::control_tpo_below_cell_252" "FFOREST-REF-252:exit=7"
run_verify_step "control_252_tpo_differencing" "gates::data01::tests::control_tpo_differencing_pair_252" "FFOREST-REF-252:exit=7"
run_verify_step "control_252_tpo_redacted_backfill" "gates::data01::tests::control_tpo_redacted_backfill_252" "FFOREST-REF-252:exit=7;allocated_share=pass"
run_verify_step "control_253_notice" "gates::data01::tests::notice_digest_is_bundle_json" "FFOREST-REF-253:exit=7"
run_verify_step "control_264_verbatim_scan" "gates::data01::tests::control_over_cap_via_verbatim_scan" "FFOREST-REF-264:exit=7"
run_verify_step "control_264_over_cap" "gates::data01::tests::control_over_cap_verbatim_264" "FFOREST-REF-264:exit=7;at_cap=pass"
run_verify_step "control_265_266_dict" "gates::data01::tests::control_dictionary_hits_265_266" "FFOREST-REF-265/266:exit=7"
run_verify_step "control_410_ocap" "gates::data01::tests::control_410_from_m0_row" "FFOREST-REF-410:exit=7"
run_verify_step "entitlement_boundaries" "gates::data01::tests::control_entitlement_boundaries_274" "from/until=pass;until+1=274/7"
run_verify_step "uncertain_hold" "gates::data01::tests::control_uncertain_holds_staging" "held:staged_bytes=0"
run_verify_step "clean_notice" "gates::data01::tests::notice_digest_is_bundle_json" "notice_bundle_json_sha256_verified"
run_verify_step "clean_metadata" "gates::data01::tests::refusal_envelope_protected_token_fails" "envelope_leaks=0"
run_verify_step "control_table_coverage" "gates::data01::tests::every_control_has_fixture" "all_15_codes_present"

# Real guarded-lane counters require owner custody/dictionary.toml and non-synthetic Week-1 mirrors.
for counter_step in real_admitted_t4 real_missing_notices real_forbidden_joins real_protected_text; do
  in_sha="$(sha256_str "data01:$counter_step")"
  if [[ -f "${FFOREST_DATA_ROOT:-$ROOT}/custody/dictionary.toml" && -n "${FFOREST_REAL_MVC0_MANIFEST:-}" ]]; then
    emit_step "$counter_step" "$in_sha" "0" "blocked:canonical_real_lane_driver_pending_week1_mirrors" "blocked" 8
  else
    emit_step "$counter_step" "$in_sha" "0" "blocked:missing_owner_custody_dictionary_or_real_mvc0_manifest" "blocked" 8
  fi
done

if [[ "$FAILED" -ne 0 ]]; then
  emit_step "summary" "$(sha256_str "data01:summary")" "Pass" "blocked_or_failed" "blocked" 8
  exit 8
fi
emit_step "summary" "$(sha256_str "data01:summary")" "Pass" "Pass" "pass" 0
exit 0
