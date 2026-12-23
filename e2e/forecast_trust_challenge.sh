#!/usr/bin/env bash
# Independent process challenge for forecast time, principal, procedure, and info-set trust
# (ff-wp-08-w8c.5 / ff-wp-08-w8c.6).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
E2E_LOG="${E2E_LOG:-$ROOT/target/e2e/forecast_trust_challenge.ndjson}"
WORK_DIR="${E2E_WORK_DIR:-$ROOT/target/e2e/work_forecast_trust_$$}"
mkdir -p "$(dirname "$E2E_LOG")" "$WORK_DIR"
: > "$E2E_LOG"

cleanup() {
  rm -rf "$WORK_DIR"
}
trap cleanup EXIT

FFOREST_BIN="${FFOREST_BIN:-$ROOT/target/debug/fforest}"
PROBE_BIN="${PROBE_BIN:-$ROOT/target/debug/examples/forecast_trust_probe}"

if [[ ! -x "$FFOREST_BIN" ]]; then
  cargo build -j 2 --locked -p fforest-cli --bin fforest
fi
if [[ ! -x "$PROBE_BIN" ]]; then
  cargo build -j 2 --locked -p fforest-ledger --example forecast_trust_probe
fi

GIT_REV="$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo unknown)"
python3 -I "$ROOT/e2e/forecast_trust_challenge.py" \
  "$FFOREST_BIN" "$PROBE_BIN" "$WORK_DIR" "$E2E_LOG" "$GIT_REV"
