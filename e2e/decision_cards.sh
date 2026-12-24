#!/usr/bin/env bash
# Repeatable E2E harness for BD-220 / ff-bd-220-j407 (DecisionCard FMT-DECCARD-1).
set -euo pipefail

LOG_DIR="${E2E_LOG_DIR:-e2e/logs}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/decision_cards.jsonl"
: > "$LOG"
TS="2026-12-23T00:00:00Z"

RUNNER="${FFOREST_DECISION_CARDS_RUNNER_BIN:-}"
if [[ -z "$RUNNER" ]]; then
  cargo build -j 2 --locked -p fforest-cli --example decision_cards_runner >/dev/null
  RUNNER="target/debug/examples/decision_cards_runner"
fi

OUT1="$("$RUNNER" "$LOG" "$TS")"
D1="$(printf '%s\n' "$OUT1" | awk -F= '/^CANONICAL_DIGEST=/{print $2}')"
LOG2="$(mktemp)"
trap 'rm -f "$LOG2"' EXIT
OUT2="$("$RUNNER" "$LOG2" "$TS")"
D2="$(printf '%s\n' "$OUT2" | awk -F= '/^CANONICAL_DIGEST=/{print $2}')"

if [[ -z "$D1" || "$D1" != "$D2" ]]; then
  echo "FAIL: decision_cards determinism mismatch ($D1 vs $D2)" >&2
  exit 8
fi

rc=0
"$RUNNER" "$LOG2" "$TS" --planted-strip-evidence >/dev/null 2>&1 || rc=$?
if [[ "$rc" -ne 8 ]]; then
  echo "FAIL: planted_strip_evidence returned rc=$rc (expected 8)" >&2
  exit 8
fi

ROWS="$(wc -l < "$LOG" | tr -d ' ')"
if [[ "$ROWS" -ne 6 ]]; then
  echo "FAIL: expected 6 JSONL rows in $LOG, got $ROWS" >&2
  exit 8
fi

echo "PASS: decision_cards (6/6 steps fresh1=fresh2=${D1}, planted_strip_evidence refused exit 8)"
