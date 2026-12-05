#!/usr/bin/env bash
set -euo pipefail

# BD-635 E2E verification for registries/programs.toml, xtask check-programs, and GATE-REG-01 §5.3 parity.
# Command: FFOREST_E2E_LOG=e2e/logs/check_programs.ndjson bash e2e/check_programs.sh

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FFOREST_E2E_LOG:-$ROOT/e2e/logs/check_programs.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

log_step() {
  local step="$1" input_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  printf '{"ts":"%s","bead":"BD-635","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code" >> "$LOG_PATH"
}

cd "$ROOT"
PROG_SHA="$(sha256_file "$ROOT/registries/programs.toml")"

set +e
cargo run -j 2 --locked -q -p xtask -- check-programs
rc=$?
set -e
if [ "$rc" -eq 0 ]; then
  log_step "check_programs_live" "$PROG_SHA" "exit=0" "exit=0" "pass" 0
else
  log_step "check_programs_live" "$PROG_SHA" "exit=0" "exit=$rc" "fail" "$rc"
  exit 1
fi

set +e
cargo run -j 2 --locked -q -p xtask -- check-registries
rc=$?
set -e
if [ "$rc" -eq 0 ]; then
  log_step "gate_reg_01_programs_parity" "$PROG_SHA" "exit=0" "exit=0" "pass" 0
else
  log_step "gate_reg_01_programs_parity" "$PROG_SHA" "exit=0" "exit=$rc" "fail" "$rc"
  exit 1
fi

set +e
cargo test -j 2 --locked -p xtask --lib programs::tests
rc=$?
set -e
if [ "$rc" -eq 0 ]; then
  log_step "programs_unit_and_negative_controls" "$PROG_SHA" "exit=0" "exit=0" "pass" 0
else
  log_step "programs_unit_and_negative_controls" "$PROG_SHA" "exit=0" "exit=$rc" "fail" "$rc"
  exit 1
fi

exit 0
