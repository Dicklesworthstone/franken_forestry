#!/usr/bin/env bash
# Repeatable E2E harness for ff-wp-11-a07.1 (BD-908):
# Named stress-scenario library and cross-participant margin-incidence report.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="${E2E_LOG_DIR:-$ROOT/e2e/logs}"
mkdir -p "$LOG_DIR"
CLEAN_LOG="$LOG_DIR/stress_library.ndjson"
PLANTED_LOG="$LOG_DIR/stress_library_planted.ndjson"
rm -f "$CLEAN_LOG" "$PLANTED_LOG"

RUNNER="${FFOREST_STRESS_LIBRARY_RUNNER_BIN:-}"
if [[ -z "$RUNNER" ]]; then
  echo "FFOREST_STRESS_LIBRARY_RUNNER_BIN not set; build fforest-cli --example stress_library_runner via rch first" >&2
  exit 2
fi

TS="2026-12-23T00:00:00Z"

# 1. Clean run over all 7 named M2 stress scenarios on FS-1 fixture basket.
"$RUNNER" "$CLEAN_LOG" "$TS"

ROWS=$(wc -l < "$CLEAN_LOG" | tr -d ' ')
if [[ "$ROWS" -ne 7 ]]; then
  echo "FAIL: expected 7 NDJSON scenario rows, got $ROWS" >&2
  exit 8
fi

# Verify determinism on a second independent run.
CLEAN_LOG_2="$LOG_DIR/stress_library_repeat.ndjson"
rm -f "$CLEAN_LOG_2"
"$RUNNER" "$CLEAN_LOG_2" "$TS"
H1=$(sha256sum "$CLEAN_LOG" 2>/dev/null || shasum -a 256 "$CLEAN_LOG")
H2=$(sha256sum "$CLEAN_LOG_2" 2>/dev/null || shasum -a 256 "$CLEAN_LOG_2")
if [[ "${H1%% *}" != "${H2%% *}" ]]; then
  echo "FAIL: non-deterministic stress_library replay: ${H1%% *} != ${H2%% *}" >&2
  exit 8
fi
rm -f "$CLEAN_LOG_2"

# 2. Planted negative control: corrupted sign check must exit 8.
set +e
"$RUNNER" "$PLANTED_LOG" "$TS" --planted-sign-fail >/dev/null 2>&1
PLANTED_RC=$?
set -e
if [[ "$PLANTED_RC" -ne 8 ]]; then
  echo "FAIL: planted sign-check failure returned rc=$PLANTED_RC (expected 8)" >&2
  exit 8
fi

echo "PASS: stress_library (7/7 scenarios exact, sha256=${H1%% *}, planted sign-check refused exit 8)"
