#!/usr/bin/env bash
# GATE-GEO-01 (BD-142) E2E harness: exact coverage conservation & 10/10/15 overlap KAT.
# Emits 8-key NDJSON lines (ts, bead, step, input_sha256, expected, observed, verdict, exit_code)
# and exits 5 (Pending) whenever external BD-139 FS-1 LandbaseIds are unset.
set -uo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT_DIR/target/e2e/gate_geo_01.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

GEO_BIN="${FFOREST_GATE_GEO_01_BIN:-}"
LOAD_BIN="${FFOREST_GATE_GEO_01_LOAD_BIN:-}"

run_geo() {
  if [[ -n "$GEO_BIN" ]]; then
    "$GEO_BIN" "$@"
  else
    cargo run -q --manifest-path "$ROOT_DIR/ingest/Cargo.toml" -p fforest-geo --example gate_geo_01 -- "$@"
  fi
}

run_load() {
  local payload="$1"
  if [[ -n "$LOAD_BIN" ]]; then
    printf '%s\n' "$payload" | "$LOAD_BIN"
  else
    printf '%s\n' "$payload" | cargo run -q --manifest-path "$ROOT_DIR/Cargo.toml" -p fforest-landbase --example gate_geo_01_load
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
emit_step() {
  local step="$1" input_key="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts h
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  h="$(hash_str "$input_key")"
  printf '{"ts":"%s","bead":"BD-142","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$h" "$(json_escape "$expected")" "$(json_escape "$observed")" "$verdict" "$rc" >> "$LOG_PATH"
}

run_geo_step() {
  local step="$1" arg="$2" expected="$3"
  local out rc=0
  out="$(run_geo "$arg" 2>&1)" || rc=$?
  if [[ "$rc" -eq 0 ]]; then
    emit_step "$step" "gate_geo_01:$arg" "$expected" "$out" "pass" "$rc"
  else
    emit_step "$step" "gate_geo_01:$arg" "$expected" "$out" "fail" "$rc"
    [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
  fi
}

run_geo_step "generate" "generate" "deterministic fixture-set digest"
run_geo_step "stands" "stands" "200/200"
run_geo_step "strips" "strips" "50/50"
run_geo_step "cells" "cells" "every cell = 9000000"
run_geo_step "kat-geo" "overlap-kat" "10,10,15"

out="$(run_load "overlap-kat" 2>&1)"; rc=$?
if [[ "$rc" -eq 0 && "$out" == "10,10,15" ]]; then
  emit_step "kat-oracle" "gate_geo_01_load:overlap-kat" "10,10,15" "$out" "pass" "$rc"
else
  emit_step "kat-oracle" "gate_geo_01_load:overlap-kat" "10,10,15" "$out" "fail" "$rc"
  [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
fi

PENDING=0
if [[ -z "${FFOREST_FS1_GEO:-}" ]]; then
  emit_step "tiles-geo" "FFOREST_FS1_GEO:unset" "every tile conserved, exit 0" "pending: input unset" "fail" 5
  PENDING=1
else
  out="$(run_load "$(printf 'tiles\n%s\n%s' "$FFOREST_FS1_GEO" "${FFOREST_FS1_GEO_HEX:-}")" 2>&1)"; rc=$?
  if [[ "$rc" -eq 0 ]]; then
    emit_step "tiles-geo" "$FFOREST_FS1_GEO" "every tile conserved, exit 0" "$out" "pass" "$rc"
  else
    emit_step "tiles-geo" "$FFOREST_FS1_GEO" "every tile conserved, exit 0" "$out" "fail" "$rc"
    [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
  fi
fi

if [[ -z "${FFOREST_FS1_ORACLE:-}" ]]; then
  emit_step "tiles-oracle" "FFOREST_FS1_ORACLE:unset" "every tile conserved, exit 0" "pending: input unset" "fail" 5
  PENDING=1
else
  out="$(run_load "$(printf 'tiles\n%s\n%s' "$FFOREST_FS1_ORACLE" "${FFOREST_FS1_ORACLE_HEX:-}")" 2>&1)"; rc=$?
  if [[ "$rc" -eq 0 ]]; then
    emit_step "tiles-oracle" "$FFOREST_FS1_ORACLE" "every tile conserved, exit 0" "$out" "pass" "$rc"
  else
    emit_step "tiles-oracle" "$FFOREST_FS1_ORACLE" "every tile conserved, exit 0" "$out" "fail" "$rc"
    [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
  fi
fi

out="$(run_load "planted-130" 2>&1)"; rc=$?
if [[ "$rc" -eq 8 && "$out" == *"FFOREST-REF-130"* ]]; then
  emit_step "planted-130" "gate_geo_01_load:planted-130" "exit 8 FFOREST-REF-130" "$out" "pass" "$rc"
else
  emit_step "planted-130" "gate_geo_01_load:planted-130" "exit 8 FFOREST-REF-130" "$out" "fail" "$rc"
  [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
fi

run_geo_step "regressions" "regressions" "replayed=0"

if [[ "$PENDING" -ne 0 && "$OVERALL_RC" -eq 0 ]]; then
  exit 5
fi
exit "$OVERALL_RC"
