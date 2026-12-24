#!/usr/bin/env bash
# Repeatable E2E challenge harness for ff-wp-11-a07.4 & ff-wp-11-a07.5:
# Pinned HURDAT2 + NOAA Storm Events quarantine intake & separated USDM drought covariate.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="${E2E_LOG_DIR:-$ROOT/e2e/logs}"
mkdir -p "$LOG_DIR"
NDJSON="$LOG_DIR/hazard_source_intake.ndjson"
rm -f "$NDJSON"

RUNNER="${FFOREST_HAZARD_INTAKE_RUNNER_BIN:-}"
if [[ -z "$RUNNER" ]]; then
  echo "FFOREST_HAZARD_INTAKE_RUNNER_BIN not set; build fforest-ingest --example hazard_source_intake_runner via rch first" >&2
  exit 2
fi

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
TS="2026-12-23T00:00:00Z"

# 1. Fresh isolated root + independent repeat run from retained inputs -> canonical digests must match.
OUT1="$("$RUNNER" "$WORK/fresh1" "$NDJSON" "$TS" --mode fresh)"
OUT2="$("$RUNNER" "$WORK/fresh2" "$NDJSON" "$TS" --mode repeat)"
D1="$(printf '%s\n' "$OUT1" | awk -F= '/^CANONICAL_DIGEST=/{print $2}')"
D2="$(printf '%s\n' "$OUT2" | awk -F= '/^CANONICAL_DIGEST=/{print $2}')"
if [[ -z "$D1" || "$D1" != "$D2" ]]; then
  echo "FAIL: hazard_source_intake canonical digest mismatch: fresh1=$D1 repeat=$D2" >&2
  exit 8
fi

# 2. Four planted negative controls must each exit 8.
for ctrl in planted-holdout-leak planted-usdm-as-hurricane planted-future-release planted-synthetic-real-promote; do
  set +e
  "$RUNNER" "$WORK/$ctrl" "$NDJSON" "$TS" --mode "$ctrl" >/dev/null 2>&1
  RC=$?
  set -e
  if [[ "$RC" -ne 8 ]]; then
    echo "FAIL: planted control $ctrl returned rc=$RC (expected 8)" >&2
    exit 8
  fi
done

# Verify expected row count (3 fresh + 3 repeat + 4 planted = 10 NDJSON rows) and zero canary leak in logs.
ROWS=$(wc -l < "$NDJSON" | tr -d ' ')
if [[ "$ROWS" -ne 10 ]]; then
  echo "FAIL: expected 10 NDJSON rows, got $ROWS" >&2
  exit 8
fi
if grep -q "T3-RESTRICTED-CANARY-999" "$NDJSON"; then
  echo "FAIL: restricted T3 canary leaked into NDJSON log" >&2
  exit 8
fi

echo "PASS: hazard_source_intake (fresh1=repeat=$D1, 4/4 planted controls refused exit 8, rows=$ROWS)"
