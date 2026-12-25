#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-e2e/logs/envelope.jsonl}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

sha256_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

log_step() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-303","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$code" | tee -a "$LOG"
}

PROBE="${ENVELOPE_PROBE_BIN:-}"
if [[ -z "$PROBE" ]]; then
  cargo build -q -j 1 --locked -p fforest-cli --example envelope_probe
  PROBE="target/debug/examples/envelope_probe"
fi

FAIL=0

# 1. valid FMT-ENV-1 envelope (21 keys, 6 false flags)
rc=0
out="$("$PROBE" valid)" || rc=$?
if [[ "$rc" -eq 0 && "$out" == *'"v":1'* && "$out" == *'"x-fforest-untrusted":{}'* ]]; then
  log_step "valid_fmt_env_1" "$(sha256_str "valid")" '{"exit":0,"v":1}' '{"valid":true}' "pass" "$rc"
else
  log_step "valid_fmt_env_1" "$(sha256_str "valid")" '{"exit":0,"v":1}' '{"valid":false}' "fail" "$rc"
  FAIL=1
fi

# 2. G-ENV-1 true flag -> 233 / exit 8 quarantined
rc=0
out="$("$PROBE" tamper-flag)" || rc=$?
if [[ "$rc" -eq 8 && "$out" == *'"FFOREST-REF-233"'* && "$out" == *'"quarantined":true'* ]]; then
  log_step "tamper_flag_233" "$(sha256_str "true-flag")" '{"exit":8,"code":"FFOREST-REF-233"}' "$out" "pass" "$rc"
else
  log_step "tamper_flag_233" "$(sha256_str "true-flag")" '{"exit":8,"code":"FFOREST-REF-233"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 3. INV-ENV-2 bare number in data -> rejected exit 8
rc=0
out="$("$PROBE" bare-number)" || rc=$?
if [[ "$rc" -eq 8 ]]; then
  log_step "bare_number_rejected" "$(sha256_str "bare-number")" '{"exit":8}' "$out" "pass" "$rc"
else
  log_step "bare_number_rejected" "$(sha256_str "bare-number")" '{"exit":8}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 4. refusal envelope validates cleanly
rc=0
out="$("$PROBE" refusal)" || rc=$?
if [[ "$rc" -eq 0 && "$out" == *'"event":"refusal.v1"'* && "$out" == *'"FFOREST-REF-214"'* ]]; then
  log_step "refusal_envelope_valid" "$(sha256_str "refusal-214")" '{"exit":0,"event":"refusal.v1"}' '{"valid":true}' "pass" "$rc"
else
  log_step "refusal_envelope_valid" "$(sha256_str "refusal-214")" '{"exit":0,"event":"refusal.v1"}' '{"valid":false}' "fail" "$rc"
  FAIL=1
fi

# 5. TTY disclaimer last line verbatim
rc=0
out="$("$PROBE" tty)" || rc=$?
if [[ "$rc" -eq 0 && "$out" == *'"disclaimer_ok":true'* ]]; then
  log_step "tty_disclaimer" "$(sha256_str "tty")" '{"exit":0,"disclaimer_ok":true}' "$out" "pass" "$rc"
else
  log_step "tty_disclaimer" "$(sha256_str "tty")" '{"exit":0,"disclaimer_ok":true}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

exit "$FAIL"
