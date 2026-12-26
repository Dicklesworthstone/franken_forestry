#!/usr/bin/env bash
# BD-170 e2e: §14.4 clean-room 3-PG-lite climate & water modifier and Climate/stationary probe.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/wp05_climate.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FIX_DIR="crates/fforest-growth/tests/fixtures/three_pg_lite"
GOLDEN_DIGEST="$(tr -d ' \t\r\n' < crates/fforest-growth/tests/golden/three_pg_lite/grid.digest)"
FAIL=0

sha_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    sha256sum "$1" | awk '{print $1}'
  fi
}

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
  python3 - "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" >> "$LOG" <<'PY'
import json, sys
ts, step, sha, expected, observed, verdict, rc = sys.argv[1:8]
print(json.dumps({
    "ts": ts,
    "bead": "BD-170",
    "step": step,
    "input_sha256": sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}, separators=(",", ":")))
PY
}

run_step() {
  local step="$1" cmd_header="$2" input_file="$3" want_rc="$4" want_substr="$5"
  local sha out clean_out rc=0 verdict="fail"
  # shellcheck disable=SC2206
  local cargo_args=(${CARGO_EXTRA_ARGS:-})
  if [[ "$input_file" != "none" ]]; then
    sha="$(sha_file "$input_file")"
    out="$({ printf '%s\n' "$cmd_header"; cat "$input_file"; } | cargo run -q --locked --offline "${cargo_args[@]}" -p fforest-growth --example climate_probe 2>&1)" || rc=$?
  else
    sha="$(sha_str "$cmd_header")"
    out="$(printf '%s\n' "$cmd_header" | cargo run -q --locked --offline "${cargo_args[@]}" -p fforest-growth --example climate_probe 2>&1)" || rc=$?
  fi
  clean_out="$(printf '%s' "$out" | tr '\r\n' '  ' | sed 's/ *$//')"
  if [[ "$rc" -eq "$want_rc" ]] && [[ "$clean_out" == *"$want_substr"* ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  log_row "$step" "$sha" "rc=${want_rc}:${want_substr}" "$clean_out" "$verdict" "$rc"
}

run_step "stationary-identity" "multiplier --stationary --t 18 --r 0.4" "none" 0 "1"
run_step "assumed-at-fit"      "multiplier --card-stdin --at-fit" "${FIX_DIR}/assumed.json" 0 "1"
run_step "neutralize-climate"  "multiplier --card-stdin --neutralize Climate --t 30 --r 0.1" "${FIX_DIR}/assumed.json" 0 "1"
run_step "sweep-r-monotone"    "sweep-r --card-stdin --t 18" "${FIX_DIR}/assumed.json" 0 "monotone=true"
run_step "bad-fit-refused-700" "multiplier --card-stdin" "${FIX_DIR}/bad_fit.json" 3 "FFOREST-REF-700"
run_step "grid-digest-golden"  "grid-digest --card-stdin" "${FIX_DIR}/assumed.json" 0 "${GOLDEN_DIGEST}"

if [[ "$FAIL" -ne 0 ]]; then
  echo "e2e/wp05_climate.sh FAILED (see $LOG)" >&2
  cat "$LOG" >&2
  exit 1
fi
echo "e2e/wp05_climate.sh PASS (log: $LOG)"
