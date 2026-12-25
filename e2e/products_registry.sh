#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-e2e/logs/products_registry.jsonl}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

sha256_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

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
  printf '{"ts":"%s","bead":"BD-703","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$code" | tee -a "$LOG"
}

PROBE="${PRODUCTS_PROBE_BIN:-}"
if [[ -z "$PROBE" ]]; then
  cargo build -q -j 1 --locked -p fforest-cli --example products_registry_probe
  PROBE="target/debug/examples/products_registry_probe"
fi

XTASK="${XTASK_BIN:-}"
if [[ -z "$XTASK" ]]; then
  cargo build -q -j 1 --locked -p xtask
  XTASK="target/debug/xtask"
fi

FAIL=0
PROD_SHA="$(sha256_file registries/products.toml)"

# 1. check_registries
rc=0
"$XTASK" check-registries >/dev/null || rc=$?
dig_rc=0
dig_out="$("$PROBE" dump-digests registries/products.toml)" || dig_rc=$?
if [[ "$rc" -eq 0 && "$dig_rc" -eq 0 ]]; then
  log_step "check_registries" "$PROD_SHA" '{"exit":0}' "$dig_out" "pass" "$rc"
else
  log_step "check_registries" "$PROD_SHA" '{"exit":0}' "{\"xtask_rc\":$rc,\"probe_rc\":$dig_rc}" "fail" "$rc"
  FAIL=1
fi

# 2. multi_qualify
rc=0
out="$("$PROBE" multi-qualify)" || rc=$?
if [[ "$rc" -eq 0 && "$out" == *'"qualified_count":2'* ]]; then
  log_step "multi_qualify" "$(sha256_str "pole-saw-multi")" '{"exit":0,"qualified_count":2}' "$out" "pass" "$rc"
else
  log_step "multi_qualify" "$(sha256_str "pole-saw-multi")" '{"exit":0,"qualified_count":2}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 3. double_sell -> 165 / exit 8
rc=0
out="$("$PROBE" double-sell)" || rc=$?
if [[ "$rc" -eq 8 && "$out" == *'"FFOREST-REF-165"'* ]]; then
  log_step "double_sell" "$(sha256_str "double-sell-vol")" '{"exit":8,"code":"FFOREST-REF-165"}' "$out" "pass" "$rc"
else
  log_step "double_sell" "$(sha256_str "double-sell-vol")" '{"exit":8,"code":"FFOREST-REF-165"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 4. mismatch -> 161 / exit 3
rc=0
out="$("$PROBE" mismatch)" || rc=$?
if [[ "$rc" -eq 3 && "$out" == *'"FFOREST-REF-161"'* ]]; then
  log_step "mismatch" "$(sha256_str "uc3b-vs-uc4b")" '{"exit":3,"code":"FFOREST-REF-161"}' "$out" "pass" "$rc"
else
  log_step "mismatch" "$(sha256_str "uc3b-vs-uc4b")" '{"exit":3,"code":"FFOREST-REF-161"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 5. supersede -> 214 / exit 6
rc=0
out="$("$PROBE" supersede)" || rc=$?
if [[ "$rc" -eq 6 && "$out" == *'"FFOREST-REF-214"'* ]]; then
  log_step "supersede" "$(sha256_str "awpa-u1-2022")" '{"exit":6,"code":"FFOREST-REF-214"}' "$out" "pass" "$rc"
else
  log_step "supersede" "$(sha256_str "awpa-u1-2022")" '{"exit":6,"code":"FFOREST-REF-214"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 6. subset -> 527 / exit 8
rc=0
out="$("$PROBE" subset)" || rc=$?
if [[ "$rc" -eq 8 && "$out" == *'"FFOREST-REF-527"'* ]]; then
  log_step "subset" "$(sha256_str "inline-table")" '{"exit":8,"code":"FFOREST-REF-527"}' "$out" "pass" "$rc"
else
  log_step "subset" "$(sha256_str "inline-table")" '{"exit":8,"code":"FFOREST-REF-527"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

exit "$FAIL"
