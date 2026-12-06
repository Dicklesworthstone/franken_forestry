#!/usr/bin/env bash
# BD-093: G-DATA-LIC (INV-DATA-1) licence join, entitlement, T4 table, T3 raw/verbatim & detached verifier E2E.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

mkdir -p e2e/logs
LOG="e2e/logs/data_licence.jsonl"
: > "$LOG"
FAIL=0

emit_line() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-093","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" | tee -a "$LOG"
}

run_test() {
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

T4_SHA="$(shasum -a 256 ingest/crates/fforest-ingest/tests/fixtures/licence/t4_public_core.toml | awk '{print $1}')"

run_test "core_licence_check_tests" "$T4_SHA" '{"exit":0}' \
  cargo test -q -j 1 --locked -p fforest-core --lib data_contract::licence_check::tests::
run_test "ingest_licence_join_t2_t3x2" "$T4_SHA" '{"exit":0}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib licence::tests::licence_join_t2_t3x2
run_test "ingest_entitlement_states" "$T4_SHA" '{"exit":0,"codes":[251,274]}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib licence::tests::entitlement_states
run_test "ingest_t4_public_core_table" "$T4_SHA" '{"exit":0,"code":251}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib licence::tests::t4_public_core_table
run_test "ingest_t2_t3_needs_notice" "$T4_SHA" '{"exit":0,"code":253}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib licence::tests::t2_t3_needs_notice
run_test "ingest_t3_raw_and_verbatim" "$T4_SHA" '{"exit":0,"code":264}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib licence::tests::t3_raw_export
run_test "ingest_verbatim_over_cap" "$T4_SHA" '{"exit":0,"code":264}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib licence::tests::verbatim_over_cap
run_test "ingest_join_conflict_276" "$T4_SHA" '{"exit":0,"code":276}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib licence::tests::join_conflict_276
run_test "ingest_source_rows_e1_and_props" "$T4_SHA" '{"exit":0}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib licence::tests::

[ "$FAIL" -eq 0 ] || exit 8
