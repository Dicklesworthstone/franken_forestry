#!/usr/bin/env bash
set -euo pipefail

# BD-114 (Week-1 mirror sub-exit) E2E harness.
# Emits honest "blocked" verdicts (exit 8) in live/offline shell mode while
# live BD-115 raw captures, BD-099/101/102/103/104 admissions, and BD-109's
# GATE-DATA-01 pass GateRecordId are pending.
# Unit and property verification lives in:
#   cargo test --manifest-path ingest/Cargo.toml -p fforest-ingest --lib mirror::subexit

mkdir -p e2e/logs
LOG="e2e/logs/data_week1_subexit.jsonl"
: > "$LOG"
TS="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
EMPTY_SHA="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"

emit_blocked() {
  local step="$1"
  local expected="$2"
  local reason="$3"
  local line
  line=$(printf '{"ts":"%s","bead":"BD-114","step":"%s","input_sha256":"%s","expected":"%s","observed":"blocked:%s","verdict":"blocked","exit_code":8}' \
    "$TS" "$step" "$EMPTY_SHA" "$expected" "$reason")
  printf '%s\n' "$line" | tee -a "$LOG"
}

MODE="${1:-fixture}"
REASON="pending_live_week1_admissions_and_gate_data_01"
if [ "$MODE" != "--live" ]; then
  REASON="run_ingest_unit_tests_via_rch_and_pending_live_week1_captures"
fi

emit_blocked "identity" "captured + pending == manifest_len" "$REASON"
emit_blocked "gate_data_01_bound" "GATE-DATA-01 GateRecordId bound with Pass" "$REASON"
emit_blocked "gate_data_01_missing" "missing/failing GATE-DATA-01 exits 8 with no closed record" "$REASON"
emit_blocked "rehash_clean" "0 cas/content/terms mismatches" "$REASON"
emit_blocked "flip_218" "flipped byte refuses 218 with cas_mismatches=1" "$REASON"
emit_blocked "terms_218" "altered terms refuses 218 with terms_mismatches=1" "$REASON"
emit_blocked "missing_267" "deleted CAS object refuses 267 naming row" "$REASON"
emit_blocked "edition_standin" "release mismatch fails as stand-in" "$REASON"
emit_blocked "ldaf_key_vintage" "ldaf.quarterly with non-empty vintage" "$REASON"
emit_blocked "sections_separate" "pinned_queries separate and gate_data_02=not_run_here" "$REASON"
emit_blocked "witness_null" "every staged FMT-SNAP-1 Snapshot has witness null" "$REASON"
emit_blocked "deterministic" "byte-identical P-8 subexit record across runs" "$REASON"
emit_blocked "info_set_coverage" "six M0 stream sources snapshotted; coverage check in BD-119" "$REASON"
emit_blocked "no_protected_payload" "zero protected bytes in mirror/, snapshots, or subexit record" "$REASON"

exit 8
