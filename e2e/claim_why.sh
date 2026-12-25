#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-e2e/logs/claim_why.jsonl}"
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
  printf '{"ts":"%s","bead":"BD-311","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$code" | tee -a "$LOG"
}

PROBE="${CLAIM_WHY_PROBE_BIN:-}"
if [[ -z "$PROBE" ]]; then
  cargo build -q -j 1 --locked -p fforest-cli --example claim_why_probe
  PROBE="target/debug/examples/claim_why_probe"
fi

FAIL=0

# 1. Three-level claim why
rc=0
out_why="$("$PROBE" why)" || rc=$?
WHY_SHA="$(sha256_str "$out_why")"
if [[ "$rc" -eq 0 && "$out_why" == *'"why":'* && "$out_why" == *'"Assumed"'* && "$out_why" == *'NL-2'* ]]; then
  log_step "three_level_why" "$WHY_SHA" '{"exit":0,"weakest":"Assumed"}' '{"ok":true}' "pass" "$rc"
else
  log_step "three_level_why" "$WHY_SHA" '{"exit":0,"weakest":"Assumed"}' '{"ok":false}' "fail" "$rc"
  FAIL=1
fi

# 2. Three-level claim trace
rc=0
out_trace="$("$PROBE" trace)" || rc=$?
TRACE_SHA="$(sha256_str "$out_trace")"
if [[ "$rc" -eq 0 && "$out_trace" == *'"trace":'* && "$out_trace" == *'"total":6'* ]]; then
  log_step "three_level_trace" "$TRACE_SHA" '{"exit":0,"nodes":6}' '{"ok":true}' "pass" "$rc"
else
  log_step "three_level_trace" "$TRACE_SHA" '{"exit":0,"nodes":6}' '{"ok":false}' "fail" "$rc"
  FAIL=1
fi

# 3. Wrong kind id & absent id -> 110 / exit 2 (absent has fix_verb brief stand)
rc_w=0
out_w="$("$PROBE" wrong-kind)" || rc_w=$?
rc_a=0
out_a="$("$PROBE" absent)" || rc_a=$?
if [[ "$rc_w" -eq 2 && "$out_w" == *'"FFOREST-REF-110"'* && "$rc_a" -eq 2 && "$out_a" == *'"FFOREST-REF-110"'* && "$out_a" == *'"brief stand"'* ]]; then
  log_step "wrong_kind_and_absent_110" "$(sha256_str "wrong+absent")" '{"exit":2,"code":"FFOREST-REF-110","fix_verb":"brief stand"}' "{\"wrong\":$out_w,\"absent\":$out_a}" "pass" 2
else
  log_step "wrong_kind_and_absent_110" "$(sha256_str "wrong+absent")" '{"exit":2,"code":"FFOREST-REF-110","fix_verb":"brief stand"}' "{\"rc_w\":$rc_w,\"rc_a\":$rc_a}" "fail" 8
  FAIL=1
fi

# 4. Wide 65-input CAS-spilled DAG
rc=0
out_wide="$("$PROBE" wide)" || rc=$?
if [[ "$rc" -eq 0 && "$out_wide" == *'"wide_total":66'* ]]; then
  log_step "wide_cas_edges_66" "$(sha256_str "wide-65")" '{"exit":0,"wide_total":66}' "$out_wide" "pass" "$rc"
else
  log_step "wide_cas_edges_66" "$(sha256_str "wide-65")" '{"exit":0,"wide_total":66}' "${out_wide:-null}" "fail" "$rc"
  FAIL=1
fi

# 5. Byte identity across 20 runs
ident=1
for _ in $(seq 1 20); do
  cur="$("$PROBE" why)"
  if [[ "$cur" != "$out_why" ]]; then
    ident=0
    break
  fi
done
if [[ "$ident" -eq 1 ]]; then
  log_step "repeat_20_byte_identical" "$WHY_SHA" '{"identical_runs":20}' '{"identical_runs":20}' "pass" 0
else
  log_step "repeat_20_byte_identical" "$WHY_SHA" '{"identical_runs":20}' '{"identical_runs":0}' "fail" 8
  FAIL=1
fi

if [[ "$FAIL" -ne 0 ]]; then
  exit 8
fi
exit 0
