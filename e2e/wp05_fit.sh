#!/usr/bin/env bash
# BD-167 fforest-growth::fit core estimation, FMT-FITREC-1, and RECOVER-01 end-to-end probe.
set -euo pipefail

LOG="${E2E_LOG:-target/e2e/wp05_fit.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FAIL=0

sha_str() {
  if command -v shasum >/dev/null 2>&1; then
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  else
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  fi
}

log_row() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  printf '{"ts":"%s","bead":"BD-167","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" >> "$LOG"
}

run_step() {
  local step="$1" extra_flags="$2" expected_rc="$3" expected_substr="$4"
  local sha
  sha="$(sha_str "$step")"
  local out rc=0
  if [[ -n "$extra_flags" ]]; then
    # shellcheck disable=SC2086
    out="$(printf '%s\n' "$step" | cargo run -q -p fforest-growth $extra_flags --example fit_probe 2>&1)" || rc=$?
  else
    out="$(printf '%s\n' "$step" | cargo run -q -p fforest-growth --example fit_probe 2>&1)" || rc=$?
  fi
  local clean_out
  clean_out="$(printf '%s' "$out" | tr '\n"' ' ')"
  local verdict="fail"
  if [[ "$rc" -eq "$expected_rc" ]] && [[ "$clean_out" == *"$expected_substr"* ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  log_row "$step" "$sha" "rc=${expected_rc}:${expected_substr}" "$clean_out" "$verdict" "$rc"
}

run_step "main-dgp" "" 0 "main-dgp"
run_step "hurdle-zero" "" 0 "recovered :true"
run_step "foil-refused-prod" "" 8 "FFOREST-REF-218"
run_step "foil-bias-testpit" "--features t-layer" 0 "mean_positive_ddbh_in"
run_step "low-probe" "" 0 "low-probe"
run_step "height-probe" "" 0 "height-probe"
run_step "roster-kat" "" 0 "3125.0"
run_step "survival-kat" "" 0 "0.473284"
run_step "cr1-kat" "" 0 "1.333333"
run_step "lineage-717" "" 3 "FFOREST-REF-717"
run_step "truncated-contract-218" "" 8 "FFOREST-REF-218"

exit "$FAIL"
