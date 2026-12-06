#!/usr/bin/env bash
# BD-092: §33.6 data-lane refusal block verification (251..=276, 553, P3C 410).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

mkdir -p e2e/logs
LOG="e2e/logs/data_refusals.jsonl"
: > "$LOG"

REG_SHA="$(shasum -a 256 registries/refusals.toml | awk '{print $1}')"
FAIL=0

emit_line() {
  local step="$1"
  local sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local exit_code="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-092","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$exit_code" | tee -a "$LOG"
}

# Step 1: clean tree check-refusals
set +e
cargo run -q -p xtask -- check-refusals >/dev/null 2>&1
RC=$?
set -e
if [ "$RC" -eq 0 ]; then
  emit_line "check_refusals_clean" "$REG_SHA" '{"exit":0}' "{\"exit\":$RC}" "pass" "$RC"
else
  emit_line "check_refusals_clean" "$REG_SHA" '{"exit":0}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

# Step 2: xtask refusals unit + 14 planted negatives
set +e
cargo test -q -p xtask --lib refusals::tests:: >/dev/null 2>&1
RC=$?
set -e
if [ "$RC" -eq 0 ]; then
  emit_line "xtask_refusals_suite" "$REG_SHA" '{"exit":0}' "{\"exit\":$RC}" "pass" "$RC"
else
  emit_line "xtask_refusals_suite" "$REG_SHA" '{"exit":0}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

# Step 3: fforest-core refusal unit + compile-fail doctests
set +e
cargo test -q -p fforest-core --lib refusal:: >/dev/null 2>&1
RC1=$?
cargo test -q -p fforest-core --doc refusal::code >/dev/null 2>&1
RC2=$?
set -e
if [ "$RC1" -eq 0 ] && [ "$RC2" -eq 0 ]; then
  emit_line "core_refusal_and_doctests" "$REG_SHA" '{"exit":0}' '{"exit":0}' "pass" 0
else
  RC=$(( RC1 != 0 ? RC1 : RC2 ))
  emit_line "core_refusal_and_doctests" "$REG_SHA" '{"exit":0}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

if [ "$FAIL" -ne 0 ]; then
  exit 8
fi
exit 0
