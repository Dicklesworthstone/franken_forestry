#!/usr/bin/env bash
# BD-097: FMT-DIALECT-1 and ImportQuarantineRegion (G-DATA-QUAR, INV-DATA-8) E2E.
# Note: `fforest data quarantine` CLI verb step belongs to BD-108 (B3D-LEAD-15c-6).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

mkdir -p e2e/logs
LOG="e2e/logs/data_quarantine.jsonl"
: > "$LOG"
FAIL=0

emit_line() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-097","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" | tee -a "$LOG"
}

run_step() {
  local step="$1" sha="$2" expected="$3"
  shift 3
  set +e
  "$@" >/dev/null 2>&1
  local rc=$?
  set -e
  if [ "$rc" -eq 0 ]; then
    emit_line "$step" "$sha" "$expected" '{"exit":0}' "pass" 0
  else
    emit_line "$step" "$sha" "$expected" "{\"exit\":$rc}" "fail" "$rc"
    FAIL=1
  fi
}

DIALECT_SHA="$(shasum -a 256 ingest/crates/fforest-ingest/tests/fixtures/quarantine/dialects.toml | awk '{print $1}')"

run_step "load_fixture_dialects" "$DIALECT_SHA" '{"exit":0,"codes":[218,260,527]}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib dialects::tests::
run_step "quarantine_one_each_and_cas" "$DIALECT_SHA" '{"exit":0,"counts":[3,1,1,1,0],"transferred":false}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib quarantine::tests::quarantine_one_each
run_step "quarantine_negatives_and_hooks" "$DIALECT_SHA" '{"exit":0,"codes":[105,106,260,261]}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib quarantine::tests::
run_step "dry_run_writes_nothing" "$DIALECT_SHA" '{"exit":0,"cas_objects":0}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib quarantine::tests::dry_run_writes_nothing

[ "$FAIL" -eq 0 ] || exit 8
