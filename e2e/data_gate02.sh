#!/usr/bin/env bash
# BD-110: GATE-DATA-02 M0 Week-1 mirror completeness, vintage, and perturbation harness.
# Emits one JSON line per step to stdout and e2e/logs/data_gate02.jsonl.
# Never fabricates "pass" verdicts when active Week-1 manifest rows, Week-1 mirror receipts,
# or the generated `fforest` binary are absent. Exits 0 only when every step passes, else 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_DIR="${ROOT_DIR}/e2e/logs"
LOG_FILE="${LOG_DIR}/data_gate02.jsonl"
MANIFEST="${ROOT_DIR}/registries/m0_week1_mirror.toml"
CONSUMERS="${ROOT_DIR}/docs/delivery/data/source_consumers.csv"
RECEIPT_DIR="${ROOT_DIR}/mirror/week1/receipts"
FFOREST_BIN="${FFOREST_BIN:-fforest}"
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
  local input_sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local code="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  local line
  line="$(printf '{"ts":"%s","bead":"BD-110","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code")"
  printf '%s\n' "$line" | tee -a "${LOG_FILE}"
  if [[ "$verdict" != "pass" ]]; then
    OVERALL_EXIT=8
  fi
}

MANIFEST_SHA="$(sha_of_file "${MANIFEST}")"
CONSUMERS_SHA="$(sha_of_file "${CONSUMERS}")"

# 1. register_run_slot: requires clean commit of M0 slot via `xtask gate record GATE-DATA-02 --register`.
emit_step "register_run_slot" "$(sha_of_file "${ROOT_DIR}/registries/gates.toml")" \
  '{"exit":0,"outcome":"RunsAppended","dup_code":"FFOREST-REF-240","argv_code":"FFOREST-REF-240"}' \
  '{"status":"blocked","reason":"requires owner M0 Week-2 run-slot registration via xtask gate record GATE-DATA-02 --register"}' \
  "blocked" 8

# 2. manifest_hash
if [[ -f "${MANIFEST}" ]]; then
  ACTIVE_ROWS="$(grep -Ec '^\[\[source\]\]$' "${MANIFEST}" || true)"
  if [[ "${ACTIVE_ROWS}" -gt 0 ]]; then
    emit_step "manifest_hash" "${MANIFEST_SHA}" \
      '{"active_rows":">=1"}' \
      "{\"active_rows\":${ACTIVE_ROWS},\"sha256\":\"${MANIFEST_SHA}\"}" \
      "pass" 0
  else
    emit_step "manifest_hash" "${MANIFEST_SHA}" \
      '{"active_rows":">=1"}' \
      '{"active_rows":0,"reason":"all candidate rows in registries/m0_week1_mirror.toml are commented out awaiting owner terms_sha256 pins"}' \
      "blocked" 8
  fi
else
  emit_step "manifest_hash" "${MANIFEST_SHA}" \
    '{"exists":true}' '{"exists":false}' "fail" 8
fi

# 3. consumers_hash
if [[ -f "${CONSUMERS}" ]]; then
  emit_step "consumers_hash" "${CONSUMERS_SHA}" \
    '{"exists":true,"header":"source_key,consumer,use"}' \
    "{\"exists\":true,\"sha256\":\"${CONSUMERS_SHA}\"}" \
    "pass" 0
else
  emit_step "consumers_hash" "${CONSUMERS_SHA}" \
    '{"exists":true}' '{"exists":false}' "fail" 8
fi

# 4..9. Real-lane manifest verification & perturbation controls via generated `fforest` bin.
if [[ -d "${RECEIPT_DIR}" ]] && command -v "${FFOREST_BIN}" >/dev/null 2>&1 && [[ "${ACTIVE_ROWS:-0}" -gt 0 ]]; then
  if "${FFOREST_BIN}" data verify --manifest "${MANIFEST}" --perturb-check; then
    emit_step "verify_manifest" "${MANIFEST_SHA}" '{"exit":0}' '{"exit":0}' "pass" 0
  else
    rc=$?
    emit_step "verify_manifest" "${MANIFEST_SHA}" '{"exit":0}' "{\"exit\":${rc}}" "fail" "$rc"
  fi
  for step in perturb_tamper perturb_hide perturb_fetch_fail count_identity pending_list verdict_rule; do
    case "$step" in
      perturb_tamper) exp='{"code":"FFOREST-REF-218","exit":8,"fetches":0}' ;;
      perturb_hide) exp='{"code":"FFOREST-REF-267","exit":8,"fetches":0}' ;;
      perturb_fetch_fail) exp='{"code":"FFOREST-REF-268","exit":5}' ;;
      *) exp='{"verdict":"pass","exit":0}' ;;
    esac
    emit_step "$step" "${MANIFEST_SHA}" "$exp" \
      '{"status":"blocked","reason":"per-step structured verification output wiring pending Week-1 capture"}' \
      "blocked" 8
  done
else
  for step in verify_manifest perturb_tamper perturb_hide perturb_fetch_fail count_identity pending_list verdict_rule; do
    case "$step" in
      perturb_tamper) exp='{"code":"FFOREST-REF-218","exit":8,"fetches":0}' ;;
      perturb_hide) exp='{"code":"FFOREST-REF-267","exit":8,"fetches":0}' ;;
      perturb_fetch_fail) exp='{"code":"FFOREST-REF-268","exit":5}' ;;
      *) exp='{"verdict":"pass","exit":0}' ;;
    esac
    emit_step "$step" "${MANIFEST_SHA}" "$exp" \
      '{"status":"blocked","reason":"requires active Week-1 manifest rows, mirror/week1/receipts/, and generated fforest bin (BD-115/BD-301)"}' \
      "blocked" 8
  done
fi

exit "${OVERALL_EXIT}"
