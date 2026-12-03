#!/usr/bin/env bash
# BD-500 e2e: GATE-FA-02 (INV-ACCT-1, no FA package in any forestry closure) through `xtask gate record`.
# Collects FA02-E2E JSON lines into `${E2E_LOG_DIR:-e2e/logs}/gate_fa_02.ndjson`.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG_DIR="${E2E_LOG_DIR:-e2e/logs}"
mkdir -p "$LOG_DIR"
OUT="$LOG_DIR/gate_fa_02.ndjson"
RAW="$LOG_DIR/gate_fa_02.raw.log"

set +e
CARGO_PROFILE_DEV_DEBUG=line-tables-only cargo test -q -j 1 -p xtask --locked --test gate_fa_02_e2e -- --nocapture > "$RAW" 2>&1
RC=$?
set -e

grep '^FA02-E2E ' "$RAW" | sed 's/^FA02-E2E //' > "$OUT" || true
cat "$OUT"

if [ "$RC" -ne 0 ]; then
  tail -n 60 "$RAW" >&2
  exit "$RC"
fi

COUNT="$(wc -l < "$OUT" | tr -d ' ')"
if [ "$COUNT" -lt 7 ]; then
  echo "gate_fa_02.sh: expected at least 7 NDJSON lines in $OUT, got $COUNT" >&2
  exit 8
fi
if grep -q '"verdict":"fail"' "$OUT"; then
  echo "gate_fa_02.sh: one or more steps failed in $OUT" >&2
  exit 8
fi
echo "gate_fa_02.sh: $COUNT steps passed ($OUT)"
