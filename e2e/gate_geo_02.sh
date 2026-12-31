#!/usr/bin/env bash
# GATE-GEO-02 (BD-143) E2E harness: CRS parity, 10^4-point round-trip, EPSG:1188, vertical 157 vs horizontal 132.
# Exits 5 (Pending) when external FF-ORA-PROJ lab captures are absent (never self-oracle).
set -uo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT_DIR/target/e2e/gate_geo_02.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

BIN="${FFOREST_GATE_GEO_02_BIN:-}"
run_probe() {
  if [[ -n "$BIN" ]]; then
    "$BIN" "$@"
  else
    cargo run -q --manifest-path "$ROOT_DIR/ingest/Cargo.toml" -p fforest-geo --example gate_geo_02 -- "$@"
  fi
}

hash_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

json_escape() {
  printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g' | tr '\n' ' '
}

OVERALL_RC=0
PENDING=0
emit_step() {
  local step="$1" expected="$2" observed="$3" verdict="$4" rc="$5"
  local ts h
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  h="$(hash_str "gate_geo_02:$step")"
  printf '{"ts":"%s","bead":"BD-143","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$h" "$(json_escape "$expected")" "$(json_escape "$observed")" "$verdict" "$rc" >> "$LOG_PATH"
}

run_expect_rc() {
  local step="$1" expected_rc="$2" expected_desc="$3"
  local out rc=0
  out="$(run_probe "$step" 2>&1)" || rc=$?
  if [[ "$rc" -eq "$expected_rc" ]]; then
    emit_step "$step" "$expected_desc" "$out" "pass" "$rc"
  elif [[ "$rc" -eq 5 ]]; then
    emit_step "$step" "$expected_desc" "$out" "fail" "$rc"
    PENDING=1
  else
    emit_step "$step" "$expected_desc" "$out" "fail" "$rc"
    [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
  fi
}

run_expect_rc "captures" 0 "all FF-ORA-PROJ captures verified"
for crs in 5070 3005 utm15n utm16n utm10n; do
  run_expect_rc "forward-$crs" 0 "max_err_mm <= 1"
  run_expect_rc "inverse-$crs" 0 "max_err_mm <= 1"
  run_expect_rc "roundtrip-$crs" 0 "max_err_um <= 1"
done
run_expect_rc "epsg1188" 0 "<= 1 mm; translation 0,0,0; shift < 0.11 mm"
run_expect_rc "epsg1188-metadata" 0 "accuracy_m=4 metadata"
run_expect_rc "vertical-navd88" 0 "exit 0"
run_expect_rc "vertical-cgvd2013" 0 "exit 0"
run_expect_rc "vertical-refusals" 3 "exit 3 FFOREST-REF-157"
run_expect_rc "horizontal-refusals" 3 "exit 3 FFOREST-REF-132"
run_expect_rc "distinct-codes" 0 "157 != 132"
run_expect_rc "regressions" 0 "replayed=0"

if [[ "$PENDING" -ne 0 && "$OVERALL_RC" -eq 0 ]]; then
  exit 5
fi
exit "$OVERALL_RC"
