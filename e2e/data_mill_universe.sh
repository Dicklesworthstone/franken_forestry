#!/usr/bin/env bash
# §33.8 AnalogMillUniverse builder and FMT-MILLEVT-1 validator E2E harness (BD-105).
# Emits one JSON line per step to stdout and e2e/logs/data_mill_universe.jsonl.
# Never emits "pass" for skipped or blocked steps; exits 0 iff all steps pass, else 8.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="$ROOT/e2e/logs"
LOG_FILE="$LOG_DIR/data_mill_universe.jsonl"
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
  line="$(printf '{"ts":"%s","bead":"BD-105","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "$(ts)" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "$LOG_FILE"
  if [[ "$verdict" != "pass" ]]; then
    FAILED=1
  fi
}

run_ingest_step() {
  local step="$1" filter="$2" expected="$3"
  local in_sha
  in_sha="$(sha256_str "$filter")"
  if [[ "${FFOREST_E2E_RUN_CARGO:-0}" != "1" ]]; then
    emit_step "$step" "$in_sha" "$expected" "blocked:set FFOREST_E2E_RUN_CARGO=1 or run cargo test via rch" "blocked" 8
    return
  fi
  set +e
  cargo test --quiet --manifest-path "$ROOT/ingest/Cargo.toml" -p fforest-ingest "$filter" >/dev/null 2>&1
  local rc=$?
  set -e
  if [[ $rc -eq 0 ]]; then
    emit_step "$step" "$in_sha" "$expected" "passed" "pass" 0
  else
    emit_step "$step" "$in_sha" "$expected" "failed:exit=$rc" "fail" 8
  fi
}

run_ingest_step "events_valid" "compile::mill_events::tests::sorted_by_effective_then_facility" "exit=0"
run_ingest_step "events_unknown_key" "compile::mill_events::tests::unknown_key_272" "exit=8,FFOREST-REF-272,line,key"
run_ingest_step "build_2county" "compile::mills::tests::mill_universe_2county" "3_aliases,0.50_0.50_0.60"
run_ingest_step "state_cap_breach" "compile::mills::tests::mill_universe_2county" "exit=8,FFOREST-REF-271,audit_preserved"
run_ingest_step "real_name_planted" "compile::mills::tests::identity_scan_before_staging" "exit=7,FFOREST-REF-266,no_token"
run_ingest_step "build_fringe" "compile::mills::tests::mill_universe_fringe" "5_aliases,fringe_150kt_3_cap100,drop_271"
run_ingest_step "receipts_not_capacity" "compile::mills::tests::receipts_not_capacity" "distinct_digests,200_and_105.26_kt,none_without_evidence"
run_ingest_step "stage_only" "compile::mills::tests::golden_fixtures_deterministic_and_verified" "canonical_p8_roundtrip"
run_ingest_step "mirror_primary_doc" "compile::mill_events::tests::evidence_is_cas_root" "cas_root_match,missing_267"
run_ingest_step "keyed_step_330" "compile::mills::tests::keyed_step_mirror_only_330" "exit=7,FFOREST-REF-330,no_read"
run_ingest_step "tpo_inversion_252" "compile::mills::tests::tpo_inversion_252" "exit=7,FFOREST-REF-252"

if [[ $FAILED -ne 0 ]]; then
  exit 8
fi
exit 0
