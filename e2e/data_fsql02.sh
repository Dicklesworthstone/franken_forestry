#!/usr/bin/env bash
set -euo pipefail

# BD-113 (GATE-INT-FSQL-02) E2E harness.
# Emits honest "blocked" verdicts (exit 8) while FF-ORA-SQLITE3 pin in
# franken-stack.lock, fsqlite =0.5.1 admission (BD-091), TX/LA FIADB SQLite
# captures (BD-099), and the wedge GeoPackage capture (BD-101) are pending.
# Unit and property verification lives in:
#   cargo test --manifest-path ingest/Cargo.toml -p fforest-ingest --lib sources::fsql02
#   cargo test --manifest-path ingest/Cargo.toml -p fforest-ingest --lib parity

mkdir -p e2e/logs
LOG="e2e/logs/data_fsql02.jsonl"
: > "$LOG"
TS="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
EMPTY_SHA="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"

emit_blocked() {
  local step="$1"
  local expected="$2"
  local reason="$3"
  local line
  line=$(printf '{"ts":"%s","bead":"BD-113","step":"%s","input_sha256":"%s","expected":"%s","observed":"blocked:%s","verdict":"blocked","exit_code":8}' \
    "$TS" "$step" "$EMPTY_SHA" "$expected" "$reason")
  printf '%s\n' "$line" | tee -a "$LOG"
}

emit_blocked "register_run_slot" "M0 slot registered before first record" "pending_live_gate_run"
emit_blocked "pin_row" "FF-ORA-SQLITE3 version and SHA-256 match franken-stack.lock" "missing_ff_ora_sqlite3_pin_526"
emit_blocked "pin_ieee754" "3FB999999999999A" "missing_ff_ora_sqlite3_pin_526"
emit_blocked "fixture_scope" "in-scope [t]" "pending_oracle_sqlite3_fixture_capture"
emit_blocked "fixture_real_bits" "F3FB999999999999A" "pending_oracle_sqlite3_fixture_capture"
emit_blocked "fsql02_golden" "876cd990adf44429c26f882669aa67a7617eadb3ec9f8160a9d39d1e436dfd95" "run_ingest_unit_test_via_rch"
emit_blocked "tx_tables" "exact FMT-FSQL02-1 parity on TX FIADB" "missing_bd099_tx_capture_and_fsqlite_admission"
emit_blocked "la_tables" "exact FMT-FSQL02-1 parity on LA FIADB" "missing_bd099_la_capture_and_fsqlite_admission"
emit_blocked "gpkg_tables" "exact FMT-FSQL02-1 parity on wedge GeoPackage" "missing_bd101_gpkg_capture_and_fsqlite_admission"
emit_blocked "tx_budget" "<=30m wall and <=8GiB peak RSS" "missing_live_tx_run"
emit_blocked "la_budget" "<=30m wall and <=8GiB peak RSS" "missing_live_la_run"
emit_blocked "gpkg_budget" "<=30m wall and <=8GiB peak RSS" "missing_live_gpkg_run"
emit_blocked "sub01_record" "GATE-SUB-01 GateRecordId" "pending_bd091_fsqlite_admission"
emit_blocked "admit_probe" "ingest-production and ingest-test ClosureProbe rows" "pending_bd091_fsqlite_admission"
emit_blocked "ff_sql_00_admitted" "FF-SQL-00 Admission in franken-stack.lock" "pending_bd091_fsqlite_admission"
emit_blocked "summary" "all GATE-INT-FSQL-02 checks pass" "blocked_pending_pin_admission_and_week1_captures"

exit 8
