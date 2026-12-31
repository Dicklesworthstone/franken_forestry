#!/usr/bin/env bash
# KILL-GEO-1 & BET-LB-1 (BD-146) E2E harness.
# Emits 8-key NDJSON lines (ts, bead, step, input_sha256, expected, observed, verdict, exit_code)
# and exits 5 (Pending) when live M2 gate records or FS-1 30-year corpus are absent.
set -uo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT_DIR/target/e2e/kill_geo_1_bet_lb_1.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

KILL_BIN="${FFOREST_KILL_GEO_1_BIN:-}"
BET_BIN="${FFOREST_BET_LB_1_BIN:-}"

run_kill() {
  local payload="$1"
  if [[ -n "$KILL_BIN" ]]; then
    printf '%s\n' "$payload" | "$KILL_BIN"
  else
    printf '%s\n' "$payload" | cargo run -q --manifest-path "$ROOT_DIR/Cargo.toml" -p fforest-landbase --example kill_geo_1
  fi
}

run_bet() {
  if [[ -n "$BET_BIN" ]]; then
    "$BET_BIN" "$@"
  else
    cargo run -q --manifest-path "$ROOT_DIR/ingest/Cargo.toml" -p fforest-geo --example bet_lb_1 -- "$@"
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
  h="$(hash_str "kill_geo_1_bet_lb_1:$step")"
  printf '{"ts":"%s","bead":"BD-146","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$h" "$(json_escape "$expected")" "$(json_escape "$observed")" "$verdict" "$rc" >> "$LOG_PATH"
}

for gate in GATE-GEO-01 GATE-GEO-02 GATE-GEO-03 GATE-LB-04; do
  rec="$(ls "$ROOT_DIR/docs/delivery/gates/$gate"/*.json 2>/dev/null | head -n 1 || true)"
  if [[ -z "$rec" ]]; then
    emit_step "verify-$gate" "xtask gate verify exit 0" "pending: no exported M2 record for $gate" "fail" 5
    PENDING=1
  else
    out="$(cargo run -q --manifest-path "$ROOT_DIR/Cargo.toml" -p xtask -- gate verify "$rec" 2>&1)"; rc=$?
    if [[ "$rc" -eq 0 ]]; then
      emit_step "verify-$gate" "xtask gate verify exit 0" "$out" "pass" "$rc"
    else
      emit_step "verify-$gate" "xtask gate verify exit 0" "$out" "fail" "$rc"
      [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
    fi
  fi
done

out="$(run_kill "synthetic" 2>&1)"; rc=$?
if [[ "$rc" -eq 0 ]]; then
  emit_step "kill-synthetic" "fired=[false,true,true,true]" "$out" "pass" "$rc"
else
  emit_step "kill-synthetic" "fired=[false,true,true,true]" "$out" "fail" "$rc"
  [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
fi

out="$(run_kill "fallback" 2>&1)"; rc=$?
if [[ "$rc" -eq 0 ]]; then
  emit_step "fallback-verify" "ExternalOracle; Transferred; 259 on certify" "$out" "pass" "$rc"
else
  emit_step "fallback-verify" "ExternalOracle; Transferred; 259 on certify" "$out" "fail" "$rc"
  [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
fi

out="$(run_bet lcms-patches 2>&1)"; rc=$?
if [[ "$rc" -eq 0 ]]; then
  emit_step "lcms-patches" "kept=1 dropped=1 kept_px=6 dropped_px=2" "$out" "pass" "$rc"
else
  emit_step "lcms-patches" "kept=1 dropped=1 kept_px=6 dropped_px=2" "$out" "fail" "$rc"
  [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
fi

out="$(run_bet replay --synthetic 2>&1)"; rc=$?
if [[ "$rc" -eq 0 ]]; then
  emit_step "replay-synthetic" "outcome=not_falsified rate=1/2 appends=10 recompiling=15" "$out" "pass" "$rc"
else
  emit_step "replay-synthetic" "outcome=not_falsified rate=1/2 appends=10 recompiling=15" "$out" "fail" "$rc"
  [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
fi

out="$(run_bet replay --base "${FFOREST_FS1_GEO:-}" --corpus "${FFOREST_FS1_EVENTS:-}" 2>&1)"; rc=$?
if [[ "$rc" -eq 0 ]]; then
  emit_step "replay-fs1" "completed 30-year replay" "$out" "pass" "$rc"
elif [[ "$rc" -eq 5 ]]; then
  emit_step "replay-fs1" "completed 30-year replay" "$out" "fail" "$rc"
  PENDING=1
else
  emit_step "replay-fs1" "completed 30-year replay" "$out" "fail" "$rc"
  [[ "$OVERALL_RC" -eq 0 ]] && OVERALL_RC=1
fi

if [[ "$PENDING" -ne 0 && "$OVERALL_RC" -eq 0 ]]; then
  exit 5
fi
exit "$OVERALL_RC"
