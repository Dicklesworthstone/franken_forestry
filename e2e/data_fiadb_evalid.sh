#!/usr/bin/env bash
# §33.5 EVALID-aware FIADB reader & MODIFIED_DATE snapshot guard E2E harness (BD-100).
# CLI steps (data corpus audit --check-evalid, data resolver list) live in BD-108 (B3D-LEAD-15c-6).
# Never emits "pass" for skipped or blocked steps; exits 0 iff every step passes, else 8.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="$ROOT/e2e/logs"
LOG_FILE="$LOG_DIR/data_fiadb_evalid.jsonl"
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
  line="$(printf '{"ts":"%s","bead":"BD-100","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "$(ts)" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "$LOG_FILE"
  if [[ "$verdict" != "pass" ]]; then
    FAILED=1
  fi
}

run_ingest_step() {
  local step="$1" filter="$2" expected="$3"
  local in_sha
  in_sha="$(sha256_str "fiadb:$step:$filter")"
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

run_ingest_step "build_fixture" "sources::fiadb::tests::committed_dialects_toml_loads_all_nine_fiadb_rows" "exit:0;9_fiadb_dialect_rows"
run_ingest_step "query_one_evalid" "sources::fiadb::tests::one_evalid_ok" "exit:0;evalid_a_plots_only"
run_ingest_step "query_mixed_evalid" "sources::fiadb::tests::mixed_evalid_257" "FFOREST-REF-257:exit=3"
run_ingest_step "query_unpinned" "sources::fiadb::tests::missing_pin_258" "FFOREST-REF-258:exit=6"
run_ingest_step "add_revised_release" "sources::fiadb::tests::revision_recorded_270" "FFOREST-REF-270:exit=6;first_release_unchanged"
run_ingest_step "mixed_editions" "sources::fiadb::tests::mixed_nsvb_editions_113" "FFOREST-REF-113:exit=3"
run_ingest_step "remove_pinned_member" "sources::fiadb::tests::no_latest_substitution_267" "FFOREST-REF-267:exit=8;newer_opens=0"
run_ingest_step "audit_check_evalid" "sources::fiadb::tests::audit_evalid_lists_pins" "exit:0;sorted_pins_and_revisions"

if [[ "$FAILED" -ne 0 ]]; then
  exit 8
fi
exit 0
