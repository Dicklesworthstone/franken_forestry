#!/usr/bin/env bash
# E2E harness for ff-wp-12-z8m.1 & ff-wp-12-z8m.2: isolated Sim/Shadow authority recovery
# against an external receiver journal outside the restored tree (two fresh stores, one
# restarted store, plus four planted negative controls).
#
# Env:
#   FFOREST_AUTHORITY_RESTORE_RUNNER_BIN  optional prebuilt path to authority_restore_runner
#   E2E_LOG_DIR                           optional output log dir (default target/e2e)
#
# Exit 0 when all fresh, restart, and planted controls pass; 8 otherwise.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 5

LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
NDJSON="$LOG_DIR/authority_restore.ndjson"
TS="${E2E_FIXED_TS:-2026-12-23T00:00:00Z}"

RUNNER="${FFOREST_AUTHORITY_RESTORE_RUNNER_BIN:-}"
if [[ -z "$RUNNER" ]]; then
  echo "building authority_restore_runner..." >&2
  cargo build -j 2 --locked -p fforest-ledger --example authority_restore_runner
  TARGET_DIR="${CARGO_TARGET_DIR:-target}"
  RUNNER="$TARGET_DIR/debug/examples/authority_restore_runner"
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/ff-authority-restore.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

: > "$NDJSON"

hash_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

run_ok() {
  local tag="$1"
  local mode="$2"
  local log="$WORK/${tag}.ndjson"
  local norm="$WORK/${tag}.norm.json"
  "$RUNNER" "$WORK/$tag" "$log" "$norm" "$TS" --mode "$mode"
  cat "$log" >> "$NDJSON"
}

run_must_fail_8() {
  local tag="$1"
  local mode="$2"
  local log="$WORK/${tag}.ndjson"
  local norm="$WORK/${tag}.norm.json"
  local rc=0
  "$RUNNER" "$WORK/$tag" "$log" "$norm" "$TS" --mode "$mode" || rc=$?
  if [[ "$rc" -ne 8 ]]; then
    echo "FAIL: planted negative control $mode exited $rc (expected 8)" >&2
    exit 8
  fi
}

# 1. Two independent fresh stores + one restarted run
run_ok fresh1 fresh
run_ok fresh2 fresh
run_ok restart restart

# 2. Byte-identical normalized aggregate parity across fresh runs
H1="$(hash_file "$WORK/fresh1.norm.json")"
H2="$(hash_file "$WORK/fresh2.norm.json")"
if [[ "$H1" != "$H2" ]]; then
  echo "FAIL: fresh1 ($H1) != fresh2 ($H2) normalized aggregate" >&2
  exit 8
fi

# 3. Four planted negative controls must fail loudly with exit 8
run_must_fail_8 neg_cap planted-cap-expand
run_must_fail_8 neg_shadow planted-shadow-send
run_must_fail_8 neg_double planted-double-effect
run_must_fail_8 neg_wrong planted-wrong-expectation

LINES="$(wc -l < "$NDJSON" | tr -d ' ')"
if [[ "$LINES" -ne 15 ]]; then
  echo "FAIL: expected 15 NDJSON rows (3 runs x 5 controls), got $LINES" >&2
  exit 8
fi

echo "PASS: authority_restore (fresh1=fresh2=$H1, restart=ok, 4/4 planted controls refused exit 8, rows=$LINES)"
