#!/usr/bin/env bash
set -euo pipefail

# BD-905 (KILL-SUB-FSQL fallback) E2E harness.
# Emits honest "blocked" verdicts (exit 8) while FF-ORA-SQLITE3 pin in
# franken-stack.lock, BD-113 gate measurements, and live TX/LA FIADB +
# GeoPackage captures are pending.
# Unit and property verification lives in:
#   cargo test --manifest-path ingest/Cargo.toml -p fforest-ingest --lib dialects::tests
#   cargo test --manifest-path ingest/Cargo.toml -p fforest-ingest --lib fallback::tests

mkdir -p e2e/logs
LOG="e2e/logs/data_fsql_fallback.jsonl"
: > "$LOG"
TS="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
EMPTY_SHA="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"

emit_blocked() {
  local step="$1"
  local expected="$2"
  local reason="$3"
  local line
  line=$(printf '{"ts":"%s","bead":"BD-905","step":"%s","input_sha256":"%s","expected":"%s","observed":"blocked:%s","verdict":"blocked","exit_code":8}' \
    "$TS" "$step" "$EMPTY_SHA" "$expected" "$reason")
  printf '%s\n' "$line" | tee -a "$LOG"
}

emit_blocked "pin_check" "FF-ORA-SQLITE3 version and SHA-256 match franken-stack.lock" "missing_ff_ora_sqlite3_pin_526"
emit_blocked "fixture_export" "exactly one CSV t.csv exported" "pending_oracle_sqlite3_fixture_capture"
emit_blocked "fixture_real_bits" "0.1=F3FB999999999999A and subnormal=F0000000000000001" "pending_oracle_sqlite3_fixture_capture"
emit_blocked "fixture_quote_blob_null" "RFC 4180 quote, X'0A1B', NULL via absence" "pending_oracle_sqlite3_fixture_capture"
emit_blocked "fixture_hash_eq_gate" "re-framed FMT-FSQL02-1 hash equals BD-113 sqlite3 side" "pending_oracle_sqlite3_fixture_capture"
emit_blocked "tx_export_all" "all TX FIADB in-scope tables exported to CSV" "missing_bd099_tx_capture"
emit_blocked "tx_quarantine_all" "rows_dropped=0, transferred=true, hash==gate" "missing_bd099_tx_capture"
emit_blocked "la_export_all" "all LA FIADB in-scope tables exported to CSV" "missing_bd099_la_capture"
emit_blocked "la_quarantine_all" "rows_dropped=0, transferred=true, hash==gate" "missing_bd099_la_capture"
emit_blocked "gpkg_export_all" "all wedge GPKG in-scope tables exported to CSV" "missing_bd101_gpkg_capture"
emit_blocked "gpkg_quarantine_all" "rows_dropped=0, transferred=true, hash==gate" "missing_bd101_gpkg_capture"
emit_blocked "missing_dialect_260" "missing dialect row refuses FFOREST-REF-260 exit 3" "run_ingest_unit_tests_via_rch"
emit_blocked "cells_real_bytes_null" "Real bits, Bytes, Qty(None), transferred=true" "run_ingest_unit_tests_via_rch"
emit_blocked "budget_per_file" "<=30m wall and <=8GiB peak RSS per file on record host" "missing_live_export_run"
emit_blocked "summary" "all BD-905 KILL-SUB-FSQL fallback checks pass" "blocked_pending_pin_and_week1_captures"

exit 8
