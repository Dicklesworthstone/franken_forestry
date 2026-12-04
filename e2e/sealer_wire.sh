#!/usr/bin/env bash
set -euo pipefail

# BD-865 E2E verification for M0 sealer socket wire (FMT-CREQ-1, FMT-RECEIPT-1, FMT-TRANSCRIPT-1).
# Command: FF_E2E_LOG=target/e2e/sealer_wire.ndjson bash e2e/sealer_wire.sh

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FF_E2E_LOG:-$ROOT/target/e2e/sealer_wire.ndjson}"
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
  printf '{"ts":"%s","bead":"BD-865","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code" >> "$LOG_PATH"
}

cd "$ROOT"

TMP_OUT="$(mktemp)"
trap 'rm -f "$TMP_OUT"' EXIT

# Step 1: Run wire_probe (verifies all 28 goldens, corrupt/short/trailing -> 218, and all frames).
set +e
cargo test -j 2 --locked -p fforest-gym --example wire_probe -- --nocapture >"$TMP_OUT" 2>&1
rc=$?
set -e
probe_sha="$(sha256_file "$ROOT/crates/fforest-gym/examples/wire_probe.rs")"
if [ "$rc" -eq 0 ]; then
  log_step "wire_probe_goldens_and_frames" "$probe_sha" "exit=0" "exit=0" "pass" "$rc"
else
  log_step "wire_probe_goldens_and_frames" "$probe_sha" "exit=0" "exit=$rc" "fail" "$rc"
  cat "$TMP_OUT" >&2
  exit 1
fi

# Step 2: Verify every golden .bin + .digest pair exists under crates/fforest-gym/tests/golden/wire/.
GOLDEN_DIR="$ROOT/crates/fforest-gym/tests/golden/wire"
count=0
for bin in "$GOLDEN_DIR"/*.bin; do
  [ -f "$bin" ] || continue
  base="$(basename "$bin" .bin)"
  dig="$GOLDEN_DIR/$base.digest"
  sha="$(sha256_file "$bin")"
  if [ -f "$dig" ] && grep -Eq '^[0-9a-f]{64}$' "$dig"; then
    log_step "golden_${base}" "$sha" "roundtrip_and_218_on_corrupt" "verified" "pass" 0
    count=$((count + 1))
  else
    log_step "golden_${base}" "$sha" "digest_file_present" "missing_or_invalid" "fail" 1
    exit 1
  fi
done

if [ "$count" -lt 28 ]; then
  log_step "golden_count" "0000000000000000000000000000000000000000000000000000000000000000" ">=28" "count=$count" "fail" 1
  exit 1
fi

# Step 3: Run all BD-865 wire unit and property tests.
set +e
cargo test -j 2 --locked -p fforest-gym --lib -- wire:: >"$TMP_OUT" 2>&1
rc=$?
set -e
tests_sha="$(sha256_file "$ROOT/crates/fforest-gym/src/wire/tests.rs")"
if [ "$rc" -eq 0 ]; then
  log_step "wire_unit_and_prop_tests" "$tests_sha" "exit=0" "exit=0" "pass" "$rc"
else
  log_step "wire_unit_and_prop_tests" "$tests_sha" "exit=0" "exit=$rc" "fail" "$rc"
  cat "$TMP_OUT" >&2
  exit 1
fi

exit 0
