#!/usr/bin/env bash
# E2E harness for ff-wp-09-zki.5 & ff-wp-09-zki.6: sealed submission recovery from
# generated CLI help without revealing the hidden future (two fresh stores, one restarted
# store, plus four planted negative controls).
#
# Env:
#   FFOREST_AGENT_RETRY_RUNNER_BIN  optional prebuilt path to agent_retry_twins_runner
#   FFOREST_CLI_BIN                 optional prebuilt path to fforest binary
#   E2E_LOG_DIR                     optional output log dir (default target/e2e)
#
# Exit 0 when all fresh, restart, and planted-negative controls pass; 8 otherwise.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 5

LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
NDJSON="$LOG_DIR/agent_retry_twins.ndjson"
TS="${E2E_FIXED_TS:-2026-12-23T00:00:00Z}"

RUNNER="${FFOREST_AGENT_RETRY_RUNNER_BIN:-}"
CLI_BIN="${FFOREST_CLI_BIN:-}"

if [[ -z "$RUNNER" || -z "$CLI_BIN" ]]; then
  echo "building fforest + agent_retry_twins_runner..." >&2
  cargo build -j 2 --locked -p fforest-cli --bin fforest --example agent_retry_twins_runner
  TARGET_DIR="${CARGO_TARGET_DIR:-target}"
  RUNNER="${RUNNER:-$TARGET_DIR/debug/examples/agent_retry_twins_runner}"
  CLI_BIN="${CLI_BIN:-$TARGET_DIR/debug/fforest}"
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/ff-agent-retry-twins.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

: > "$NDJSON"

run_ok() {
  local tag="$1"
  local mode="$2"
  local log="$WORK/${tag}.ndjson"
  local norm="$WORK/${tag}.norm.json"
  "$RUNNER" "$WORK/$tag" "$log" "$norm" "$TS" --mode "$mode" --fforest-bin "$CLI_BIN"
  cat "$log" >> "$NDJSON"
}

run_must_fail_8() {
  local tag="$1"
  local mode="$2"
  local log="$WORK/${tag}.ndjson"
  local norm="$WORK/${tag}.norm.json"
  local rc=0
  "$RUNNER" "$WORK/$tag" "$log" "$norm" "$TS" --mode "$mode" --fforest-bin "$CLI_BIN" || rc=$?
  if [[ "$rc" -ne 8 ]]; then
    echo "FAIL: planted negative control $mode exited $rc (expected 8)" >&2
    exit 8
  fi
}

hash_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

# 1. Two independent fresh stores + one restarted store
run_ok fresh1 fresh
run_ok fresh2 fresh
run_ok restart restart

# 2. Normalized public aggregate parity between fresh1 and fresh2
H1="$(hash_file "$WORK/fresh1.norm.json")"
H2="$(hash_file "$WORK/fresh2.norm.json")"
if [[ "$H1" != "$H2" ]]; then
  echo "FAIL: fresh1 ($H1) != fresh2 ($H2) normalized public aggregate" >&2
  exit 8
fi

# 3. Four planted negative controls must fail loudly with exit 8
run_must_fail_8 neg_leak planted-leak
run_must_fail_8 neg_retry planted-retry-charge
run_must_fail_8 neg_unknown planted-unknown-field
run_must_fail_8 neg_wrong_exp planted-wrong-expectation

LINES="$(wc -l < "$NDJSON" | tr -d ' ')"
if [[ "$LINES" -ne 30 ]]; then
  echo "FAIL: expected 30 public NDJSON rows (3 runs x 10 steps), got $LINES" >&2
  exit 8
fi

echo "PASS: agent_retry_twins (fresh1=fresh2=$H1, restart=ok, 4/4 planted controls refused exit 8, rows=$LINES)"
