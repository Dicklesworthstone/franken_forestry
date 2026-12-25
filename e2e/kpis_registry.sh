#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-e2e/logs/kpis_registry.jsonl}"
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
  printf '{"ts":"%s","bead":"BD-583","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$code" | tee -a "$LOG"
}

PROBE="${KPIS_PROBE_BIN:-}"
if [[ -z "$PROBE" ]]; then
  cargo build -q -j 1 --locked -p fforest-cli --example kpis_registry_probe
  PROBE="target/debug/examples/kpis_registry_probe"
fi

XTASK="${XTASK_BIN:-}"
if [[ -z "$XTASK" ]]; then
  cargo build -q -j 1 --locked -p xtask
  XTASK="target/debug/xtask"
fi

FAIL=0
KPI_SHA="$(sha256_file registries/kpis.toml)"

# 1. check_registries
rc=0
"$XTASK" check-registries >/dev/null || rc=$?
dig_rc=0
dig_out="$("$PROBE" dump-digests registries/kpis.toml)" || dig_rc=$?
if [[ "$rc" -eq 0 && "$dig_rc" -eq 0 ]]; then
  log_step "check_registries" "$KPI_SHA" '{"exit":0}' "$dig_out" "pass" "$rc"
else
  log_step "check_registries" "$KPI_SHA" '{"exit":0}' "{\"xtask_rc\":$rc,\"probe_rc\":$dig_rc}" "fail" "$rc"
  FAIL=1
fi

# 2. planted_out_of_range
rc=0
out="$("$PROBE" out-of-range registries/kpis.toml)" || rc=$?
if [[ "$rc" -eq 3 && "$out" == *'"FFOREST-REF-512"'* ]]; then
  log_step "planted_out_of_range" "$KPI_SHA" '{"exit":3,"code":"FFOREST-REF-512"}' "$out" "pass" "$rc"
else
  log_step "planted_out_of_range" "$KPI_SHA" '{"exit":3,"code":"FFOREST-REF-512"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 3. planted_subset_violation
rc=0
out="$("$PROBE" subset)" || rc=$?
if [[ "$rc" -eq 8 && "$out" == *'"FFOREST-REF-527"'* ]]; then
  log_step "planted_subset_violation" "$(sha256_str "inline-table")" '{"exit":8,"code":"FFOREST-REF-527"}' "$out" "pass" "$rc"
else
  log_step "planted_subset_violation" "$(sha256_str "inline-table")" '{"exit":8,"code":"FFOREST-REF-527"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 4. planted_excludes
rc=0
out="$("$PROBE" excludes)" || rc=$?
if [[ "$rc" -eq 8 && "$out" == *'"FFOREST-REF-218"'* ]]; then
  log_step "planted_excludes" "$(sha256_str "excludes=[3,1]")" '{"exit":8,"code":"FFOREST-REF-218"}' "$out" "pass" "$rc"
else
  log_step "planted_excludes" "$(sha256_str "excludes=[3,1]")" '{"exit":8,"code":"FFOREST-REF-218"}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

# 5. rule_free_row
rc=0
out="$("$PROBE" rule-free registries/kpis.toml)" || rc=$?
if [[ "$rc" -eq 0 && "$out" == *'"edition":null'* ]]; then
  log_step "rule_free_row" "$KPI_SHA" '{"exit":0}' "$out" "pass" "$rc"
else
  log_step "rule_free_row" "$KPI_SHA" '{"exit":0}' "${out:-null}" "fail" "$rc"
  FAIL=1
fi

exit "$FAIL"
