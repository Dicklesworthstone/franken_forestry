#!/usr/bin/env bash
# BD-171 FS-1 response-cards and FMT-ELICIT-1 end-to-end probe.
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
  local step="$1" input_file="$2" expected_rc="$3" expected_substr="$4"
  shift 4
  local sha="none"
  if [[ "$input_file" != "none" ]]; then
    sha="$(sha_file "$input_file")"
  fi
  local out rc=0
  out="$("$@" 2>&1)" || rc=$?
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

run_step "elicit-registry" "${FIX_DIR}/elicitation_protocols.toml" 0 "${GOLDEN_ELICIT_DIGEST}" \
  cargo run -q -p fforest-growth --example cards_probe -- elicit-registry --file "${FIX_DIR}/elicitation_protocols.toml"

run_step "apply-in-box" "none" 0 "DdsMultiplier(1.125)" \
  cargo run -q -p fforest-growth --example cards_probe -- apply --treatment FertilizeNP --stand in_box

run_step "apply-no-card-143" "none" 3 "FFOREST-REF-143" \
  cargo run -q -p fforest-growth --example cards_probe -- apply --treatment Genetics --stand no_card

run_step "elicit-agent-143" "${FIX_DIR}/agent_record.json" 3 "FFOREST-REF-143" \
  cargo run -q -p fforest-growth --example cards_probe -- elicit --record "${FIX_DIR}/agent_record.json"

run_step "bet-reg-1-pass" "${FIX_DIR}/fixture_sources.json" 0 "pass" \
  cargo run -q -p fforest-growth --example cards_probe -- bet-reg-1 --sources "${FIX_DIR}/fixture_sources.json"

run_step "bet-reg-1-fail" "${FIX_DIR}/fixture_sources_fail.json" 0 "fail" \
  cargo run -q -p fforest-growth --example cards_probe -- bet-reg-1 --sources "${FIX_DIR}/fixture_sources_fail.json"

exit "$FAIL"
