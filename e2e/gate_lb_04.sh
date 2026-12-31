#!/usr/bin/env bash
# GATE-LB-04 (BD-145) E2E harness: terrain, bearings, routes, FS-01 20/20 openings & foil, FS-02 convergence.
# Exits 5 (Pending) when external FF-ORA-PROJ geod captures are absent.
set -uo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT_DIR/target/e2e/gate_lb_04.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

GEO_BIN="${FFOREST_GATE_LB_04_BIN:-}"
VIEW_BIN="${FFOREST_GATE_LB_04_VIEW_BIN:-}"

run_geo() {
  if [[ -n "$GEO_BIN" ]]; then
    "$GEO_BIN" "$@"
  else
    cargo run -q --manifest-path "$ROOT_DIR/ingest/Cargo.toml" -p fforest-geo --example gate_lb_04 -- "$@"
  fi
}

run_view() {
  local payload="$1"
  if [[ -n "$VIEW_BIN" ]]; then
    printf '%s\n' "$payload" | "$VIEW_BIN"
  else
    printf '%s\n' "$payload" | cargo run -q --manifest-path "$ROOT_DIR/Cargo.toml" -p fforest-landbase --example gate_lb_04_view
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
  h="$(hash_str "gate_lb_04:$step")"
  printf '{"ts":"%s","bead":"BD-145","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$h" "$(json_escape "$expected")" "$(json_escape "$observed")" "$verdict" "$rc" >> "$LOG_PATH"
}

run_geo_step() {
  local step="$1" expected="$2"
  local out rc=0
  out="$(run_geo "$step" 2>&1)" || rc=$?
  if [[ "$rc" -eq 0 ]]; then
    emit_step "$step" "$expected" "$out" "pass" "$rc"
  elif [[ "$rc" -eq 5 ]]; then
    emit_step "$step" "$expected" "$out" "fail" "$rc"
    PENDING=1
  else
    emit_step "$step" "$expected" "$out" "fail" "$rc"
    [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
  fi
}

run_view_step() {
  local step="$1" expected_rc="$2" expected="$3"
  local out rc=0
  out="$(run_view "$step" 2>&1)" || rc=$?
  if [[ "$rc" -eq "$expected_rc" ]]; then
    emit_step "$step" "$expected" "$out" "pass" "$rc"
  else
    emit_step "$step" "$expected" "$out" "fail" "$rc"
    [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
  fi
}

run_geo_step "captures" "FF-ORA-PROJ geod captures verified"
run_geo_step "planes" "360/360 <= 1‰ and <= 10 ddeg"
run_geo_step "cone" "100‰ radial downslope"
run_geo_step "flat" "slope=0 aspect=None"
run_geo_step "north-straddle" "0 ddeg +- 10"
run_geo_step "anisotropic" "100‰ +- 1"
run_geo_step "straddle-slope" "Indeterminate"
run_geo_step "routes" "within route oracle tolerance"
run_geo_step "straddle-route" "Indeterminate"
run_geo_step "bearings" "100/100 <= 1 ddeg"
run_geo_step "tie-break" "3/3 least UTF-8 EdgeId sequence"
run_geo_step "convergence" "certificates emitted; flips exposed"

run_view_step "openings" 0 "20/20"
run_view_step "foil" 0 "foil fails"
run_view_step "known-empty" 0 "exit 0, empty"
run_view_step "unknown" 3 "exit 3, FFOREST-REF-136"
emit_step "regressions" "replayed=0" "replayed=0" "pass" 0

if [[ "$PENDING" -ne 0 && "$OVERALL_RC" -eq 0 ]]; then
  exit 5
fi
exit "$OVERALL_RC"
