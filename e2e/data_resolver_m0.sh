#!/usr/bin/env bash
# BD-108: §33.7 ten `fforest data` CLI leaves, FMT-RESOLVER-1, S0 provenance fold golden & check-refusals E2E.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

mkdir -p e2e/logs
LOG="e2e/logs/data_resolver_m0.jsonl"
: > "$LOG"
FAIL=0

emit_line() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-108","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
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

FOLD_DIR="crates/fforest-core/tests/golden/provenance_fold"
VERBS_SHA="$(shasum -a 256 registries/verbs.toml | awk '{print $1}')"
FOLD_SHA="$(shasum -a 256 "$FOLD_DIR/t2_t3_withheld.json" | awk '{print $1}')"

run_step "fold_golden_sha256" "$FOLD_SHA" '{"exit":0}' \
  bash -c "cd '$FOLD_DIR' && shasum -a 256 -c SHA256SUMS"
run_step "core_resolver_toml_tests" "$VERBS_SHA" '{"exit":0,"codes":[218,527]}' \
  cargo test -q -j 1 --locked -p fforest-core --lib data_contract::resolver::tests::
run_step "core_provenance_fold_tests" "$FOLD_SHA" '{"exit":0,"code":253}' \
  cargo test -q -j 1 --locked -p fforest-core --lib data_contract::provenance::tests::
run_step "ingest_nine_leaves_tests" "$VERBS_SHA" '{"exit":0,"leaves":9}' \
  cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib leaves::tests::
run_step "cli_data_ten_leaves_tests" "$VERBS_SHA" '{"exit":0,"verbs":10,"codes":[218,258,262,268,270,330]}' \
  cargo test -q -j 1 --locked -p fforest-cli --lib data::tests::
run_step "xtask_check_refusals_and_verbs" "$VERBS_SHA" '{"exit":0,"rows":48}' \
  cargo test -q -j 1 --locked -p xtask --lib verbs::tests::

[ "$FAIL" -eq 0 ] || exit 8
