#!/usr/bin/env bash
# Repeatable E2E harness for FS-3 company tier & capital feedback
# (ff-wp-16-tcb.1..8, .15). Supports `--case <name>` or default `all`.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="${E2E_LOG_DIR:-$ROOT/e2e/logs}"
mkdir -p "$LOG_DIR"

CASE="all"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --case) CASE="$2"; shift 2 ;;
    *) shift ;;
  esac
done

if [[ "$CASE" == "window_coverage" || "$CASE" == "collection_choice" ]]; then
  exec bash "$ROOT/e2e/company_review.sh" --case "$CASE"
fi

RUNNER="${FFOREST_FS3_COMPANY_RUNNER_BIN:-}"
if [[ -z "$RUNNER" ]]; then
  echo "FFOREST_FS3_COMPANY_RUNNER_BIN not set; build fforest-cli --example fs3_company_runner via rch first" >&2
  exit 2
fi

NDJSON="$LOG_DIR/fs3_company_${CASE}.ndjson"
rm -f "$NDJSON"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
TS="2026-12-23T00:00:00Z"

# 1. Two independent clean runs must produce identical canonical digests.
OUT1="$("$RUNNER" "$WORK/run1" "$NDJSON" "$TS" --case "$CASE")"
OUT2="$("$RUNNER" "$WORK/run2" "$NDJSON" "$TS" --case "$CASE")"
D1="$(printf '%s\n' "$OUT1" | awk -F= '/^CANONICAL_DIGEST=/{print $2}')"
D2="$(printf '%s\n' "$OUT2" | awk -F= '/^CANONICAL_DIGEST=/{print $2}')"
if [[ -z "$D1" || "$D1" != "$D2" ]]; then
  echo "FAIL: fs3_company digest mismatch: run1=$D1 run2=$D2" >&2
  exit 8
fi

# 2. When running full suite (`all`), verify 4 planted negative controls refuse with exit 8.
if [[ "$CASE" == "all" ]]; then
  for pair in \
    "opening_cash:wrong-purpose-cert" \
    "debt_service:missing-tranche-191" \
    "choice_identity:swap-stability-label" \
    "shared_buyer_limit:cross-company-offset"; do
    c="${pair%%:*}"
    d="${pair##*:}"
    set +e
    "$RUNNER" "$WORK/neg_$d" "$NDJSON" "$TS" --case "$c" --planted-defect "$d" >/dev/null 2>&1
    RC=$?
    set -e
    if [[ "$RC" -ne 8 ]]; then
      echo "FAIL: planted defect $d on case $c returned rc=$RC (expected 8)" >&2
      exit 8
    fi
  done
  ROWS=$(wc -l < "$NDJSON" | tr -d ' ')
  # 9 cases * 2 clean runs + 4 planted = 22 NDJSON rows
  if [[ "$ROWS" -ne 22 ]]; then
    echo "FAIL: expected 22 NDJSON rows for all+planted, got $ROWS" >&2
    exit 8
  fi
  echo "PASS: fs3_company (all 9 cases fresh1=fresh2=$D1, 4/4 planted controls refused exit 8, rows=$ROWS)"
else
  echo "PASS: fs3_company (case=$CASE fresh1=fresh2=$D1)"
fi
