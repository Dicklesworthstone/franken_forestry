#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-e2e/logs/refusals.jsonl}"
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
  printf '{"ts":"%s","bead":"BD-304","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$code" | tee -a "$LOG"
}

PROBE="${REFUSAL_RENDER_PROBE_BIN:-}"
if [[ -z "$PROBE" ]]; then
  cargo build -q -j 1 --locked -p fforest-cli --example refusal_render_probe
  PROBE="target/debug/examples/refusal_render_probe"
fi

FAIL=0

# 1. typo: triage --jsno -> 110/2 with fix_cmd triage --json
rc=0
out="$("$PROBE" typo)" || rc=$?
if [[ "$rc" -eq 2 && "$out" == *'"FFOREST-REF-110"'* && "$out" == *'"--json"'* ]]; then
  log_step "typo_recovery_110" "$(sha256_str "triage --jsno --json")" '{"exit":2,"code":"FFOREST-REF-110","fix_flag":"--json"}' "$out" "pass" "$rc"
else
  log_step "typo_recovery_110" "$(sha256_str "triage --jsno --json")" '{"exit":2,"code":"FFOREST-REF-110","fix_flag":"--json"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 2. snapshots: all 11 named snapshots render cleanly
rc=0
out="$("$PROBE" snapshots)" || rc=$?
if [[ "$rc" -eq 0 && "$out" == *'"snapshots_rendered":11'* ]]; then
  log_step "eleven_snapshots" "$(sha256_str "snapshots-11")" '{"exit":0,"snapshots_rendered":11}' "$out" "pass" "$rc"
else
  log_step "eleven_snapshots" "$(sha256_str "snapshots-11")" '{"exit":0,"snapshots_rendered":11}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 3. alias: stdout envelope + stderr canonical hint
rc=0
err_file="$(mktemp)"
out="$("$PROBE" alias 2>"$err_file")" || rc=$?
err="$(cat "$err_file")"
rm -f "$err_file"
if [[ "$rc" -eq 0 && "$out" == *'"canonical":"triage"'* && "$err" == *'"hint":"alias"'* && "$err" == *'"canonical":"triage"'* ]]; then
  log_step "alias_stderr_hint" "$(sha256_str "overview --json")" '{"exit":0,"stderr_hint":"alias"}' "$out" "pass" "$rc"
else
  log_step "alias_stderr_hint" "$(sha256_str "overview --json")" '{"exit":0,"stderr_hint":"alias"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 4. unknown FFOREST_* env var warns on stderr naming nearest var; verb still runs
rc=0
err_file="$(mktemp)"
out="$(FFOREST_WROLD=x "$PROBE" env-var FFOREST_WROLD 2>"$err_file")" || rc=$?
err="$(cat "$err_file")"
rm -f "$err_file"
if [[ "$rc" -eq 0 && "$out" == *'"status":"ok"'* && "$err" == *'"hint":"variable"'* && "$err" == *'"nearest":"FFOREST_WORLD"'* ]]; then
  log_step "unknown_env_var_hint" "$(sha256_str "FFOREST_WROLD=x")" '{"exit":0,"nearest":"FFOREST_WORLD"}' "$out" "pass" "$rc"
else
  log_step "unknown_env_var_hint" "$(sha256_str "FFOREST_WROLD=x")" '{"exit":0,"nearest":"FFOREST_WORLD"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

if [[ "$FAIL" -ne 0 ]]; then
  exit 8
fi
exit 0
