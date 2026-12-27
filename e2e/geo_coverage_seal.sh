#!/usr/bin/env bash
# E2E verification harness for BD-137 (`Producer::FforestGeo` stages 1-5 + stage-10 seal).
# Emits one NDJSON line per step to ${E2E_LOG:-target/e2e/geo_coverage_seal.ndjson} with
# exact keys: ts, bead, step, input_sha256, expected, observed, verdict, exit_code.
set -euo pipefail

LOG_PATH="${E2E_LOG:-target/e2e/geo_coverage_seal.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

CARGO_EXTRA="${CARGO_EXTRA_ARGS:-}"

sha256_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

json_escape() {
  printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g' | tr '\n' ' '
}

FAIL=0

run_step() {
  local step="$1"
  local want_rc="$2"
  local want_substr="$3"
  local ts input_sha out rc verdict
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  input_sha="$(sha256_str "BD-137:$step")"
  rc=0
  # shellcheck disable=SC2086
  out="$(cargo run -q $CARGO_EXTRA --manifest-path ingest/Cargo.toml -p fforest-ingest --example geo_coverage_seal_probe -- "$step" 2>&1)" || rc=$?
  if [[ "$rc" -eq "$want_rc" && "$out" == *"$want_substr"* ]]; then
    verdict="pass"
  else
    verdict="fail"
    FAIL=1
  fi
  printf '{"ts":"%s","bead":"BD-137","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$(json_escape "$want_substr")" "$(json_escape "$out")" "$verdict" "$rc" | tee -a "$LOG_PATH"
}

run_step "overlay_analytic" 0 "s1_cm2=33750000"
run_step "cell_sums" 0 "all_9000000=true"
run_step "overlap_kat" 0 "a=10 b=10 union=15"
run_step "seal" 0 "landbase_id="
run_step "load_inv_lb1" 0 "tiles=1"
run_step "planted_leak" 8 "FFOREST-REF-130"
run_step "planted_overflow" 8 "FFOREST-REF-130"
run_step "receipts" 0 "seal_outputs=33"
run_step "leaf_result" 0 "staged_root="
run_step "areas" 0 "class_derived=true"

exit "$FAIL"
