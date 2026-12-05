#!/usr/bin/env bash
set -euo pipefail

# BD-084 E2E verification for fforest-gym::seal compile_fail doctests, positive twins,
# same-seed intrusion, and wire non-leak invariants.
# Command: FF_E2E_LOG=target/e2e/seal_doc.ndjson bash e2e/seal_doc.sh

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FF_E2E_LOG:-$ROOT/target/e2e/seal_doc.ndjson}"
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
  printf '{"ts":"%s","bead":"BD-084","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code" >> "$LOG_PATH"
}

cd "$ROOT"
SEAL_RS="$ROOT/crates/fforest-gym/src/arena/seal.rs"
seal_sha="$(sha256_file "$SEAL_RS")"

TMP_DOC="$(mktemp)"
trap 'rm -f "$TMP_DOC"' EXIT

# Step 1: Run cargo test --doc -p fforest-gym and verify all 5 compile_fail + 5 positive twins pass.
set +e
cargo test -j 2 --locked --doc -p fforest-gym >"$TMP_DOC" 2>&1
rc=$?
set -e
cat "$TMP_DOC"

compile_fail_ok="$(grep -c 'compile fail \.\.\. ok$' "$TMP_DOC" || true)"
total_ok="$(grep -c ' ... ok$' "$TMP_DOC" || true)"
positive_ok=$((total_ok - compile_fail_ok))

if [ "$rc" -eq 0 ] && [ "$compile_fail_ok" -ge 5 ] && [ "$positive_ok" -ge 5 ]; then
  log_step "doctests_compile_fail_and_twins" "$seal_sha" "exit=0,compile_fail>=5,positive>=5" "exit=0,compile_fail=${compile_fail_ok},positive=${positive_ok}" "pass" 0
else
  log_step "doctests_compile_fail_and_twins" "$seal_sha" "exit=0,compile_fail>=5,positive>=5" "exit=${rc},compile_fail=${compile_fail_ok},positive=${positive_ok}" "fail" "${rc:-1}"
  exit 1
fi

# Step 2: Run same-seed intrusion, wire non-leak, property, and API scan tests.
set +e
cargo test -j 2 --locked -p fforest-gym --lib -- seal::
rc=$?
set -e
if [ "$rc" -eq 0 ]; then
  log_step "seal_intrusion_and_wire_tests" "$seal_sha" "exit=0" "exit=0" "pass" 0
else
  log_step "seal_intrusion_and_wire_tests" "$seal_sha" "exit=0" "exit=$rc" "fail" "$rc"
  exit 1
fi

exit 0
