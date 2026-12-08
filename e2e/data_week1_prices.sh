#!/usr/bin/env bash
# BD-103: East TX TTPT (primary) and LA LDAF (VAL-only) Week-1 price mirror & dialect harness.
# Emits one JSON line per step to stdout and e2e/logs/data_week1_prices.jsonl.
# Never fabricates "pass" verdicts while real captured PDFs, owner manifest issue list,
# owner method/basis answers, or generated `fforest` bin are absent. Exits 0 iff all pass, else 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_DIR="${ROOT_DIR}/e2e/logs"
LOG_FILE="${LOG_DIR}/data_week1_prices.jsonl"
MANIFEST="${ROOT_DIR}/registries/m0_week1_mirror.toml"
mkdir -p "${LOG_DIR}"
: > "${LOG_FILE}"

OVERALL_EXIT=0

sha_of_file() {
  local p="$1"
  if [[ -f "$p" ]]; then
    if command -v sha256sum >/dev/null 2>&1; then
      sha256sum "$p" | awk '{print $1}'
    else
      shasum -a 256 "$p" | awk '{print $1}'
    fi
  else
    printf '0000000000000000000000000000000000000000000000000000000000000000'
  fi
}

emit_step() {
  local step="$1"
  local expected="$2"
  local observed="$3"
  local verdict="$4"
  local code="$5"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  local line
  line="$(printf '{"ts":"%s","bead":"BD-103","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}' \
    "$ts" "$step" "$(sha_of_file "${MANIFEST}")" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "${LOG_FILE}"
  if [[ "$verdict" != "pass" ]]; then
    OVERALL_EXIT=8
  fi
}

for step in admit_fixture ttpt_two_issues ldaf_key dialect_260 ldaf_star_redacted \
            rows_dropped_zero native_units stumpage_only restated_270 pdftotext_pin_526 \
            unit_rows unstated_method_260 custody_330 pending_hold; do
  case "$step" in
    dialect_260|unstated_method_260) exp='{"code":"FFOREST-REF-260","exit":3}' ;;
    restated_270) exp='{"code":"FFOREST-REF-270","exit":6}' ;;
    pdftotext_pin_526) exp='{"code":"FFOREST-REF-526","exit":6}' ;;
    custody_330) exp='{"code":"FFOREST-REF-330","exit":7}' ;;
    pending_hold) exp='{"code":"FFOREST-REF-268","exit":5}' ;;
    *) exp='{"verdict":"pass","exit":0}' ;;
  esac
  emit_step "$step" "$exp" \
    '{"status":"blocked","reason":"requires owner TTPT/LDAF issue list, captured PDFs (B3D-WP-03-37), and generated fforest bin; library checks live in fforest_ingest::sources::southern_prices::tests"}' \
    "blocked" 8
done

exit "${OVERALL_EXIT}"
