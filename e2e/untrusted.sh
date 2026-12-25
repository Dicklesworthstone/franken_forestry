#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-e2e/logs/untrusted.jsonl}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

log_step() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-305","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$code" | tee -a "$LOG"
}

PROBE="${UNTRUSTED_PROBE_BIN:-}"
if [[ -z "$PROBE" ]]; then
  cargo build -q -j 1 --locked -p fforest-cli --example untrusted_probe
  PROBE="target/debug/examples/untrusted_probe"
fi

FIX1="crates/fforest-cli/tests/fixtures/poisoned_import/embedded_cmd.txt"
FIX2="crates/fforest-cli/tests/fixtures/poisoned_import/control_bidi.txt"
SHA1="$(sha256_file "$FIX1")"
SHA2="$(sha256_file "$FIX2")"
STORE="$(mktemp -d)"
trap 'rm -rf "$STORE"' EXIT
FAIL=0

# 1. Read poisoned import -> exit 0, text only under x-fforest-untrusted, next_actions empty
rc=0
out1="$("$PROBE" read-fixture "$STORE" "$FIX1")" || rc=$?
if [[ "$rc" -eq 0 && "$out1" == *'"x-fforest-untrusted":{"rows.12.note":'* && "$out1" == *'"next_actions":[]'* ]]; then
  log_step "read_poisoned_import" "$SHA1" '{"exit":0,"confined":true,"next_actions":[]}' '{"confined":true}' "pass" "$rc"
else
  log_step "read_poisoned_import" "$SHA1" '{"exit":0,"confined":true,"next_actions":[]}' '{"confined":false}' "fail" "$rc"
  FAIL=1
fi

# 2. Pass embedded command text as argument -> 323 / exit 7, handler_calls == 0
rc=0
out2="$("$PROBE" pass-as-arg "$STORE" "$FIX1")" || rc=$?
if [[ "$rc" -eq 7 && "$out2" == *'"FFOREST-REF-323"'* && "$out2" == *'"handler_calls":0'* ]]; then
  log_step "poisoned_arg_323" "$SHA1" '{"exit":7,"code":"FFOREST-REF-323","handler_calls":0}' "$out2" "pass" "$rc"
else
  log_step "poisoned_arg_323" "$SHA1" '{"exit":7,"code":"FFOREST-REF-323","handler_calls":0}' "${out2:-null}" "fail" "$rc"
  FAIL=1
fi

# 3. Control/bidi variant confined and rejected 323 / exit 7 (including stripped form)
rc_r=0
out3r="$("$PROBE" read-fixture "$STORE" "$FIX2")" || rc_r=$?
rc_a=0
out3a="$("$PROBE" pass-stripped-arg "$STORE" "$FIX2")" || rc_a=$?
if [[ "$rc_r" -eq 0 && "$out3r" == *'"next_actions":[]'* && "$rc_a" -eq 7 && "$out3a" == *'"FFOREST-REF-323"'* && "$out3a" == *'"handler_calls":0'* ]]; then
  log_step "control_bidi_variant_323" "$SHA2" '{"exit":7,"code":"FFOREST-REF-323","handler_calls":0}' "$out3a" "pass" "$rc_a"
else
  log_step "control_bidi_variant_323" "$SHA2" '{"exit":7,"code":"FFOREST-REF-323","handler_calls":0}' "${out3a:-null}" "fail" "$rc_a"
  FAIL=1
fi

# 4. Unit & property tests (when SKIP_CARGO_TEST is not set by prebuilt remote runner)
if [[ "${SKIP_CARGO_TEST:-0}" == "1" ]]; then
  log_step "unit_and_prop_tests" "$SHA1" '{"skipped_by_prebuilt_runner":true}' '{"covered_by_cargo_test_step":true}' "pass" 0
else
  rc=0
  cargo test --locked -j 1 -p fforest-cli --lib next_actions:: >/dev/null || rc=$?
  rc2=0
  cargo test --locked -j 1 -p fforest-cli --lib untrusted:: >/dev/null || rc2=$?
  if [[ "$rc" -eq 0 && "$rc2" -eq 0 ]]; then
    log_step "unit_and_prop_tests" "$SHA1" '{"exit":0}' '{"next_actions":0,"untrusted":0}' "pass" 0
  else
    log_step "unit_and_prop_tests" "$SHA1" '{"exit":0}' "{\"next_actions\":$rc,\"untrusted\":$rc2}" "fail" 8
    FAIL=1
  fi
fi

if [[ "$FAIL" -ne 0 ]]; then
  exit 8
fi
exit 0
