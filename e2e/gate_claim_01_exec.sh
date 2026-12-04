#!/usr/bin/env bash
# GATE-CLAIM-01 (BD-055, M0) executable runner for `xtask gate record`.
# Runs ALL three required verification legs in sequence:
#   1. Arm (B): `cargo test -j 1 --locked -p fforest-claim --doc` (all 42 compile_fail + doc tests)
#   2. Public-boundary integration harness: `cargo test -j 1 --locked --release -p fforest-claim --test gate_claim_01 -- --include-ignored`
#   3. Full 15 x 100,000 Philox DAGs + Arms (C)-(F) + canonical P-8 MeasureDoc:
#      `cargo test -j 1 --locked --release -p fforest-claim --lib gate_claim_01::gate_claim_01_record -- --ignored --nocapture`
set -euo pipefail

TMP_OUT="$(mktemp "${TMPDIR:-/tmp}/fforest-gate-claim-01.XXXXXX")"
trap 'rm -f "$TMP_OUT"' EXIT

cargo test -j 1 --locked -p fforest-claim --doc
cargo test -j 1 --locked --release -p fforest-claim --test gate_claim_01 -- --include-ignored

set +e
cargo test -j 1 --locked --release -p fforest-claim --lib gate_claim_01::gate_claim_01_record -- --ignored --nocapture >"$TMP_OUT"
RC=$?
set -e

cat "$TMP_OUT"

if [ -n "${FFOREST_GATE_MEASURE:-}" ]; then
  MATCH_COUNT="$(grep -c '^GATE_MEASURE_JSON:' "$TMP_OUT" || true)"
  if [ "$MATCH_COUNT" -eq 1 ]; then
    grep '^GATE_MEASURE_JSON:' "$TMP_OUT" | sed 's/^GATE_MEASURE_JSON://' | tr -d '\r\n' >"$FFOREST_GATE_MEASURE"
  elif [ "$RC" -eq 0 ]; then
    echo "gate_claim_01_exec.sh: expected 1 GATE_MEASURE_JSON line, got $MATCH_COUNT" >&2
    exit 8
  fi
fi

exit "$RC"
