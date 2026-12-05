#!/usr/bin/env bash
set -euo pipefail

# ff-d9ea E2E verification for the 28 wired M0 CLI verbs (ledger, claim, units, substrate).
# Command: FF_E2E_LOG=target/e2e/cli_m0_verbs.ndjson bash e2e/cli_m0_verbs.sh

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FF_E2E_LOG:-$ROOT/target/e2e/cli_m0_verbs.ndjson}"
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
  printf '{"ts":"%s","bead":"ff-d9ea","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code" >> "$LOG_PATH"
}

cd "$ROOT"

verbs_sha="$(sha256_file "$ROOT/registries/verbs.toml")"
place_sha="$(sha256_file "$ROOT/crates/fforest-cli/src/verbs/placement.toml")"

# Step 1: Verify xtask check-generated and check-verbs --static
set +e
cargo run -j 2 --locked -q -p xtask -- check-generated
rc=$?
set -e
if [ "$rc" -eq 0 ]; then
  log_step "xtask_check_generated" "$place_sha" "exit=0" "exit=0" "pass" "$rc"
else
  log_step "xtask_check_generated" "$place_sha" "exit=0" "exit=$rc" "fail" "$rc"
  exit 1
fi

set +e
cargo run -j 2 --locked -q -p xtask -- check-verbs --static
rc=$?
set -e
if [ "$rc" -eq 0 ]; then
  log_step "xtask_check_verbs_static" "$verbs_sha" "exit=0" "exit=0" "pass" "$rc"
else
  log_step "xtask_check_verbs_static" "$verbs_sha" "exit=0" "exit=$rc" "fail" "$rc"
  exit 1
fi

# Step 2: Run full fforest-cli test suite (read_surface + m0_verbs + parser unit tests)
set +e
cargo test -j 2 --locked -p fforest-cli
rc=$?
set -e
tests_sha="$(sha256_file "$ROOT/crates/fforest-cli/tests/m0_verbs.rs")"
if [ "$rc" -eq 0 ]; then
  log_step "fforest_cli_tests" "$tests_sha" "exit=0" "exit=0" "pass" "$rc"
else
  log_step "fforest_cli_tests" "$tests_sha" "exit=0" "exit=$rc" "fail" "$rc"
  exit 1
fi

# Step 3: Run xtask gen::tests (determinism + unimplemented protocol guards)
set +e
cargo test -j 2 --locked -p xtask --lib gen::tests
rc=$?
set -e
gen_sha="$(sha256_file "$ROOT/crates/xtask/src/gen.rs")"
if [ "$rc" -eq 0 ]; then
  log_step "xtask_gen_tests" "$gen_sha" "exit=0" "exit=0" "pass" "$rc"
else
  log_step "xtask_gen_tests" "$gen_sha" "exit=0" "exit=$rc" "fail" "$rc"
  exit 1
fi

# Step 4: Exercise real fforest binary directly for representative live queries & refusal
set +e
out="$(cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- substrate scope status --world shadow:syn-e2e --json)"
rc=$?
set -e
if [ "$rc" -eq 0 ] && printf '%s' "$out" | grep -q '"active":"M0"'; then
  log_step "bin_substrate_scope_status" "$verbs_sha" "exit=0_active_M0" "exit=0" "pass" "$rc"
else
  log_step "bin_substrate_scope_status" "$verbs_sha" "exit=0_active_M0" "exit=$rc" "fail" "$rc"
  exit 1
fi

set +e
out="$(cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- claim refclass list --world shadow:syn-e2e --json)"
rc=$?
set -e
if [ "$rc" -eq 0 ] && [ "$out" = "[]" ]; then
  log_step "bin_claim_refclass_list" "$verbs_sha" "exit=0_empty_refclasses" "exit=0" "pass" "$rc"
else
  log_step "bin_claim_refclass_list" "$verbs_sha" "exit=0_empty_refclasses" "exit=$rc" "fail" "$rc"
  exit 1
fi

set +e
cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- substrate status --world shadow:syn-e2e --closure Bogus >/dev/null
rc=$?
set -e
if [ "$rc" -eq 2 ]; then
  log_step "bin_substrate_invalid_closure_110" "$verbs_sha" "exit=2" "exit=2" "pass" 0
else
  log_step "bin_substrate_invalid_closure_110" "$verbs_sha" "exit=2" "exit=$rc" "fail" "$rc"
  exit 1
fi

exit 0
