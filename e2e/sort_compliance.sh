#!/usr/bin/env bash
# E2E harness for ff-wp-06-fyq.1: executed vs prescribed sort across logger pay schemes
# and SortCompliance world conditions, plus planted known-answer mismatch refusal.
#
# Env:
#   FFOREST_SORT_COMPLIANCE_RUNNER_BIN  optional prebuilt path to sort_compliance_runner
#   E2E_LOG_DIR                         optional output log dir (default target/e2e)
#
# Exit 0 when all 25 cells pass and the planted mismatch exits non-zero; 8 otherwise.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 5

LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
NDJSON="$LOG_DIR/sort_compliance.ndjson"
TS="${E2E_FIXED_TS:-2026-12-23T00:00:00Z}"

RUNNER="${FFOREST_SORT_COMPLIANCE_RUNNER_BIN:-}"
if [[ -z "$RUNNER" ]]; then
  echo "building sort_compliance_runner..." >&2
  cargo build -j 2 --locked -p fforest-cli --example sort_compliance_runner
  TARGET_DIR="${CARGO_TARGET_DIR:-target}"
  RUNNER="$TARGET_DIR/debug/examples/sort_compliance_runner"
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/ff-sort-compliance.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

"$RUNNER" "$NDJSON" "$TS"

LINES="$(wc -l < "$NDJSON" | tr -d ' ')"
if [[ "$LINES" -ne 25 ]]; then
  echo "FAIL: expected 25 NDJSON rows (3 schemes x 4 compliances x 2 audits + 1 keyed draw), got $LINES" >&2
  exit 8
fi

# Planted known-answer mismatch must exit non-zero (8)
rc=0
"$RUNNER" "$WORK/planted.ndjson" "$TS" --plant-mismatch >/dev/null 2>&1 || rc=$?
if [[ "$rc" -ne 8 ]]; then
  echo "FAIL: planted known-answer mismatch exited $rc (expected 8)" >&2
  exit 8
fi

echo "PASS: sort_compliance (25/25 cells exact, planted mismatch refused exit 8)"
