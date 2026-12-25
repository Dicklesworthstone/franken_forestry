#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
mkdir -p target/e2e
LOG="${E2E_LOG:-target/e2e/growth_fia_pair.ndjson}"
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
  printf '{"ts":"%s","bead":"BD-846","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$code" | tee -a "$LOG"
}

PROBE="${GROWTH_FIA_PAIR_PROBE_BIN:-}"
if [[ -z "$PROBE" ]]; then
  cargo build -q -j 1 --locked -p fforest-cli --example growth_fia_pair_probe
  PROBE="target/debug/examples/growth_fia_pair_probe"
fi

FAIL=0

# 1. KAT weights & analytic mixture interval
rc=0
out1="$("$PROBE" kat-weights-interval)" || rc=$?
if [[ "$rc" -eq 0 && "$out1" == *'"w0":0.880797'* && "$out1" == *'"q10":-1.2084'* && "$out1" == *'"q90":1.8060'* ]]; then
  log_step "kat_weights_interval" "$(sha256_str "r9-kat")" '{"w0":0.880797,"q10":-1.2084,"q90":1.8060}' "$out1" "pass" "$rc"
else
  log_step "kat_weights_interval" "$(sha256_str "r9-kat")" '{"w0":0.880797,"q10":-1.2084,"q90":1.8060}' "${out1:-null}" "fail" "$rc"
  FAIL=1
fi

# 2. Synthetic FiaPairCorpus assimilation + common support + removal exclusion + DropCounts
rc=0
out2="$("$PROBE" assimilate-corpus)" || rc=$?
if [[ "$rc" -eq 0 && "$out2" == *'"common_support_pairs":1'* && "$out2" == *'"removed_exclusions":1'* && "$out2" == *'"fvs_sn_drops":1'* ]]; then
  log_step "assimilate_fia_pair_corpus" "$(sha256_str "synthetic-fia-pair")" '{"common_support_pairs":1,"removed_exclusions":1,"fvs_sn_drops":1}' "$out2" "pass" "$rc"
else
  log_step "assimilate_fia_pair_corpus" "$(sha256_str "synthetic-fia-pair")" '{"common_support_pairs":1,"removed_exclusions":1,"fvs_sn_drops":1}' "${out2:-null}" "fail" "$rc"
  FAIL=1
fi

# 3. Holdout lineage in training corpus -> FFOREST-REF-717 / exit 3
rc=0
out3="$("$PROBE" holdout-717)" || rc=$?
if [[ "$rc" -eq 3 && "$out3" == *'"FFOREST-REF-717"'* ]]; then
  log_step "holdout_lineage_717" "$(sha256_str "holdout-717")" '{"exit":3,"code":"FFOREST-REF-717"}' "$out3" "pass" "$rc"
else
  log_step "holdout_lineage_717" "$(sha256_str "holdout-717")" '{"exit":3,"code":"FFOREST-REF-717"}' "${out3:-null}" "fail" "$rc"
  FAIL=1
fi

if [[ "$FAIL" -ne 0 ]]; then
  exit 8
fi
exit 0
