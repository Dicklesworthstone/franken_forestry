#!/usr/bin/env bash
# Shared repeatable E2E driver for WP-16 company review & coverage cases:
#   ff-wp-16-tcb.14 (window_coverage), ff-wp-16-tcb.16 (collection_choice),
#   ff-wp-16-tcb.9 (impact_queue), ff-wp-16-tcb.10 (funding_brief),
#   ff-wp-16-tcb.11 (request_value), ff-wp-16-tcb.12 (sparse_replay),
#   ff-wp-16-tcb.13 (paired_review).
set -euo pipefail

CASE="all"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --case)
      CASE="${2:-all}"
      shift 2
      ;;
    *)
      echo "unknown arg: $1" >&2
      exit 2
      ;;
  esac
done

LOG_DIR="${E2E_LOG_DIR:-e2e/logs}"
mkdir -p "$LOG_DIR"
LOG_NAME="$CASE"
if [[ "$CASE" == "all" ]]; then
  LOG_NAME="company_review"
fi
LOG="$LOG_DIR/${LOG_NAME}.ndjson"
: > "$LOG"
TS="2026-12-23T00:00:00Z"

RUNNER="${FFOREST_COMPANY_REVIEW_RUNNER_BIN:-}"
if [[ -z "$RUNNER" ]]; then
  cargo build -j 2 --locked -p fforest-cli --example company_review_runner >/dev/null
  RUNNER="target/debug/examples/company_review_runner"
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/company_review_XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

OUT1="$("$RUNNER" "$WORK/run1" "$LOG" "$TS" --case "$CASE")"
D1="$(printf '%s\n' "$OUT1" | awk -F= '/^CANONICAL_DIGEST=/{print $2}')"
OUT2="$("$RUNNER" "$WORK/run2" "$LOG" "$TS" --case "$CASE")"
D2="$(printf '%s\n' "$OUT2" | awk -F= '/^CANONICAL_DIGEST=/{print $2}')"

if [[ -z "$D1" || "$D1" != "$D2" ]]; then
  echo "FAIL: company_review determinism drift ($D1 vs $D2)" >&2
  exit 8
fi

if [[ "$CASE" == "all" ]]; then
  for pair in \
    "window_coverage:ignore-joined-omission" \
    "collection_choice:count-disputed-as-cash" \
    "request_value:post-cut-108" \
    "sparse_replay:stale-cache-218" \
    "paired_review:omit-hard-case"; do
    c="${pair%%:*}"
    d="${pair#*:}"
    rc=0
    "$RUNNER" "$WORK/neg_$c" "$LOG" "$TS" --case "$c" --planted-defect "$d" >/dev/null 2>&1 || rc=$?
    if [[ "$rc" -ne 8 ]]; then
      echo "FAIL: planted negative control $c/$d returned exit $rc (expected 8)" >&2
      exit 8
    fi
  done
fi

ROWS="$(wc -l < "$LOG" | tr -d ' ')"
if [[ "$ROWS" -lt 2 ]]; then
  echo "FAIL: expected >= 2 NDJSON rows in $LOG, got $ROWS" >&2
  exit 8
fi

# Verify zero restricted canary strings leaked into NDJSON logs.
if grep -qE "SECRET-T3-CANARY|SECRET-PRIOR-DIFF|restricted://hidden" "$LOG"; then
  echo "FAIL: restricted canary leaked into $LOG" >&2
  exit 8
fi

echo "PASS: company_review (case=${CASE} fresh1=fresh2=${D1}, rows=${ROWS})"
