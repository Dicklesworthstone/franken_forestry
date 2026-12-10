#!/usr/bin/env bash
# BD-171 FS-1 response-cards and FMT-ELICIT-1 end-to-end probe (pure stdin/stdout probe).
set -euo pipefail

LOG="${E2E_LOG:-target/e2e/wp05_cards.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FIX_DIR="crates/fforest-growth/tests/fixtures/cards"
GOLDEN_ELICIT_DIGEST="5c0dd9e99665a519e2d3d616a74ace31d1216427deb0aa03bd9f103758c7ac90"
FAIL=0

sha_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    sha256sum "$1" | awk '{print $1}'
  fi
}

log_row() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  printf '{"ts":"%s","bead":"BD-171","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" >> "$LOG"
}

run_step() {
  local step="$1" cmd_header="$2" input_file="$3" expected_rc="$4" expected_substr="$5"
  local sha="none"
  local out rc=0
  if [[ "$input_file" != "none" ]]; then
    sha="$(sha_file "$input_file")"
    out="$({ printf '%s\n' "$cmd_header"; cat "$input_file"; } | cargo run -q -p fforest-growth --example cards_probe 2>&1)" || rc=$?
  else
    out="$(printf '%s\n' "$cmd_header" | cargo run -q -p fforest-growth --example cards_probe 2>&1)" || rc=$?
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

run_step "elicit-registry" "elicit-registry" "${FIX_DIR}/elicitation_protocols.toml" 0 "${GOLDEN_ELICIT_DIGEST}"
run_step "apply-in-box" "apply FertilizeNP in_box" "none" 0 "DdsMultiplier(1.125)"
run_step "apply-no-card-143" "apply Genetics no_card" "none" 3 "FFOREST-REF-143"
run_step "elicit-agent-143" "elicit" "${FIX_DIR}/agent_record.json" 3 "FFOREST-REF-143"
run_step "bet-reg-1-pass" "bet-reg-1" "${FIX_DIR}/fixture_sources.json" 0 "pass"
run_step "bet-reg-1-fail" "bet-reg-1" "${FIX_DIR}/fixture_sources_fail.json" 0 "fail"

exit "$FAIL"
