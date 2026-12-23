#!/usr/bin/env bash
# E2E harness for ff-wp-06-fyq.2: §19.3 deliverable-supply filters waterfall
# (FIA paper inventory -> 508,725 t pre-capacity -> 450,000 t capacity-bound deliverable)
# plus planted known-answer mismatch refusal.
#
# Env:
#   FFOREST_SUPPLY_FILTERS_RUNNER_BIN  optional prebuilt path to supply_filters_runner
#   E2E_LOG_DIR                        optional output log dir (default target/e2e)
#
# Exit 0 when all 5 waterfall steps match and planted mismatch exits 8; 8 otherwise.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 5

LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
NDJSON="$LOG_DIR/supply_filters.ndjson"
TS="${E2E_FIXED_TS:-2026-12-23T00:00:00Z}"

RUNNER="${FFOREST_SUPPLY_FILTERS_RUNNER_BIN:-}"
if [[ -z "$RUNNER" ]]; then
  echo "building supply_filters_runner..." >&2
  cargo build -j 2 --locked -p fforest-cli --example supply_filters_runner
  TARGET_DIR="${CARGO_TARGET_DIR:-target}"
  RUNNER="$TARGET_DIR/debug/examples/supply_filters_runner"
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/ff-supply-filters.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

"$RUNNER" "$NDJSON" "$TS"

LINES="$(wc -l < "$NDJSON" | tr -d ' ')"
if [[ "$LINES" -ne 5 ]]; then
  echo "FAIL: expected 5 NDJSON rows (5 canonical supply filter steps), got $LINES" >&2
  exit 8
fi

rc=0
"$RUNNER" "$WORK/planted.ndjson" "$TS" --plant-mismatch >/dev/null 2>&1 || rc=$?
if [[ "$rc" -ne 8 ]]; then
  echo "FAIL: planted mismatch exited $rc (expected 8)" >&2
  exit 8
fi

echo "PASS: supply_filters (5/5 waterfall stages exact, capacity binding at 450,000t, planted mismatch refused exit 8)"
