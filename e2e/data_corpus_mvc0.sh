#!/usr/bin/env bash
# §33.8 MVC-0 ValidationCorpusManifest public-only compiler E2E harness (BD-107).
# Steps 6 (data license-check) and 8 (agent promote) live in BD-108 / BD-117 (B3D-FINAL-22).
# Never emits "pass" for skipped or blocked steps; exits 0 iff all steps pass, else 8.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="$ROOT/e2e/logs"
LOG_FILE="$LOG_DIR/data_corpus_mvc0.jsonl"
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
  line="$(printf '{"ts":"%s","bead":"BD-107","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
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

run_ingest_step "corpus_build" "compile::corpus::tests::mvc0_binds_promoted_roots" "staged_fmt_corpus_1_root"
run_ingest_step "corpus_audit" "compile::corpus::tests::audit_lists_roots_and_identity" "roots_and_manifest_id"
run_ingest_step "rebuild_identity" "compile::corpus::tests::manifest_identity_stable" "same_cas_root"
run_ingest_step "t4_planted" "compile::corpus::tests::zero_t4" "FFOREST-REF-251"
run_ingest_step "lidar_planted" "compile::corpus::tests::planted_lidar_manifest_218" "exit=8,FFOREST-REF-218"
run_ingest_step "synthetic_real_gate" "compile::corpus::tests::synthetic_at_real_gate_259" "exit=8,FFOREST-REF-259"
run_ingest_step "heldout_scan" "compile::corpus::tests::heldout_not_in_staging" "zero_hits"
run_ingest_step "result_line" "leaves::tests::ingest_bin_registers_nine_and_emits_one_line" "canonical_ingest_leaf_result"
run_ingest_step "corpus_id_label" "compile::corpus::tests::corpus_id_label_rule" "mvc0_date_label_root_required"

if [[ $FAILED -ne 0 ]]; then
  exit 8
fi
exit 0
