#!/usr/bin/env bash
set -euo pipefail

# E2E harness for BD-288 (GATE-LIVE-01 per-lane power report & claims-beyond-power audit).
# Drives crates/fforest-verify/tests/gate_live_01.rs directly, writes 6 8-key NDJSON lines to
# ${E2E_LOG:-target/e2e/wp08_live_report.ndjson}, and runs a planted negative control.

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG_FILE="${E2E_LOG:-target/e2e/wp08_live_report.ndjson}"
mkdir -p "$(dirname "$LOG_FILE")"
: > "$LOG_FILE"

CARGO_CMD="${FFOREST_CARGO:-cargo}"
if [[ -n "${FFOREST_E2E_LIVE_REPORT_TEST_BIN:-}" ]]; then
  E2E_LOG="$LOG_FILE" "$FFOREST_E2E_LIVE_REPORT_TEST_BIN" --exact gate_live_01
else
  E2E_LOG="$LOG_FILE" "$CARGO_CMD" test -j 1 --locked -p fforest-verify --features t-layer --test gate_live_01 -- --exact gate_live_01
fi

COUNT="$(wc -l < "$LOG_FILE" | tr -d ' ')"
if [[ "$COUNT" -ne 6 ]]; then
  echo "expected 6 NDJSON lines in $LOG_FILE, got $COUNT" >&2
  exit 8
fi
if grep -q '"verdict":"fail"' "$LOG_FILE"; then
  echo "one or more BD-288 E2E steps failed in $LOG_FILE" >&2
  cat "$LOG_FILE" >&2
  exit 8
fi

# Planted negative control: allowing a beyond-power claim MUST fail non-zero.
CTRL_LOG="${LOG_FILE}.ctrl"
: > "$CTRL_LOG"
set +e
if [[ -n "${FFOREST_E2E_LIVE_REPORT_TEST_BIN:-}" ]]; then
  E2E_LOG="$CTRL_LOG" FFOREST_PLANTED_ALLOW_BEYOND_POWER=1 "$FFOREST_E2E_LIVE_REPORT_TEST_BIN" --exact gate_live_01 >/dev/null 2>&1
else
  E2E_LOG="$CTRL_LOG" FFOREST_PLANTED_ALLOW_BEYOND_POWER=1 "$CARGO_CMD" test -j 1 --locked -p fforest-verify --features t-layer --test gate_live_01 -- --exact gate_live_01 >/dev/null 2>&1
fi
CTRL_RC=$?
set -e
rm -f "$CTRL_LOG"
if [[ "$CTRL_RC" -eq 0 ]]; then
  echo "planted control unexpectedly succeeded (exit 0)" >&2
  exit 8
fi

echo "e2e/wp08_live_report.sh: PASS (6/6 steps + 1/1 planted control)"
