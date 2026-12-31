#!/usr/bin/env bash
# BD-144: §13.8 GATE-GEO-03 per-stand area producer parity <= 1e-6 E2E harness.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/gate_geo_03.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

CARGO_ARGS=(${CARGO_EXTRA_ARGS:--j 2 --locked})
ZERO_SHA="$(printf '%064d' 0)"

json_str() {
  python3 -I - "$1" <<'PY'
import json, sys
print(json.dumps(sys.argv[1]))
PY
}

hex_file() {
  python3 -I - "$1" <<'PY'
import sys
with open(sys.argv[1], "rb") as f:
    sys.stdout.write(f.read().hex())
PY
}

emit() {
  local step="$1"
  local sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-144","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$(json_str "$expected")" "$(json_str "$observed")" "$verdict" "$rc" | tee -a "$LOG"
}

run_probe_stdin() {
  if [ -n "${GATE_GEO_03_PROBE:-}" ]; then
    "$GATE_GEO_03_PROBE"
  else
    cargo run -q "${CARGO_ARGS[@]}" -p fforest-landbase --example gate_geo_03
  fi
}

FAIL=0
PENDING=0

GEO_ID="${FFOREST_FS1_GEO:-}"
ORA_ID="${FFOREST_FS1_ORACLE:-}"
EXCH="${FFOREST_EXCHANGE_DIR:-exchange}"

# Always run synthetic planted-drift control (step 7) and regressions (step 8).
set +e
out_sf="$(printf 'synthetic-fail\n' | run_probe_stdin 2>&1)"
rc_sf=$?
set -e
if [ "$rc_sf" -eq 8 ]; then
  emit "synthetic-fail" "$ZERO_SHA" "exit 8 (planted 11 cm2 drift fails)" "$out_sf" "pass" "$rc_sf"
else
  emit "synthetic-fail" "$ZERO_SHA" "exit 8 (planted 11 cm2 drift fails)" "$out_sf" "fail" "$rc_sf"
  FAIL=1
fi

set +e
out_reg="$(printf 'regressions\n' | run_probe_stdin 2>&1)"
rc_reg=$?
set -e
if [ "$rc_reg" -eq 0 ]; then
  emit "regressions" "$ZERO_SHA" "regressions pass" "$out_reg" "pass" "$rc_reg"
else
  emit "regressions" "$ZERO_SHA" "regressions pass" "$out_reg" "fail" "$rc_reg"
  FAIL=1
fi

if [ -z "$GEO_ID" ] || [ -z "$ORA_ID" ]; then
  for step in load-geo load-oracle producers editions stand-sets parity; do
    emit "$step" "$ZERO_SHA" "promoted FS-1 LandbaseId set" "pending: input unset" "fail" 5
  done
  if [ -n "${FFOREST_GATE_MEASURE:-}" ]; then
    printf 'measure\n' | run_probe_stdin > "$FFOREST_GATE_MEASURE" || true
  fi
  exit 5
fi

GEO_PATH="$EXCH/FMT-LB-1/$GEO_ID/artifact.lb1"
ORA_PATH="$EXCH/FMT-LB-1/$ORA_ID/artifact.lb1"
if [ ! -f "$GEO_PATH" ] || [ ! -f "$ORA_PATH" ]; then
  for step in load-geo load-oracle producers editions stand-sets parity; do
    emit "$step" "$ZERO_SHA" "promoted FS-1 artifacts present" "pending: artifact missing" "fail" 5
  done
  if [ -n "${FFOREST_GATE_MEASURE:-}" ]; then
    printf 'measure\n' | run_probe_stdin > "$FFOREST_GATE_MEASURE" || true
  fi
  exit 5
fi

GEO_HEX="$(hex_file "$GEO_PATH")"
ORA_HEX="$(hex_file "$ORA_PATH")"

for pair in \
  "load-geo:$GEO_ID:$GEO_HEX:INV-LB-1 every tile" \
  "load-oracle:$ORA_ID:$ORA_HEX:INV-LB-1 every tile"; do
  step="${pair%%:*}"
  rest="${pair#*:}"
  id="${rest%%:*}"
  rest2="${rest#*:}"
  hex="${rest2%%:*}"
  exp="${rest2#*:}"
  set +e
  out="$(printf '%s\n%s\n%s\n' "$step" "$id" "$hex" | run_probe_stdin 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -eq 0 ]; then
    emit "$step" "$ZERO_SHA" "$exp" "$out" "pass" "$rc"
  else
    emit "$step" "$ZERO_SHA" "$exp" "$out" "fail" "$rc"
    FAIL=1
  fi
done

for pair in \
  "producers:FforestGeo vs ExternalOracle" \
  "editions:inputs equal; FMT-LBSRC-1 digest equal" \
  "stand-sets:equal" \
  "parity:max_r <= 1e-6"; do
  step="${pair%%:*}"
  exp="${pair#*:}"
  set +e
  out="$(printf '%s\n%s\n%s\n%s\n%s\n' "$step" "$GEO_ID" "$GEO_HEX" "$ORA_ID" "$ORA_HEX" | run_probe_stdin 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -eq 0 ]; then
    emit "$step" "$ZERO_SHA" "$exp" "$out" "pass" "$rc"
  elif [ "$rc" -eq 5 ]; then
    emit "$step" "$ZERO_SHA" "$exp" "$out" "fail" "$rc"
    PENDING=1
  else
    emit "$step" "$ZERO_SHA" "$exp" "$out" "fail" "$rc"
    FAIL=1
  fi
done

if [ -n "${FFOREST_GATE_MEASURE:-}" ]; then
  printf 'measure\n%s\n%s\n%s\n%s\n' "$GEO_ID" "$GEO_HEX" "$ORA_ID" "$ORA_HEX" | run_probe_stdin > "$FFOREST_GATE_MEASURE" || true
fi

if [ "$FAIL" -ne 0 ]; then
  exit 8
fi
if [ "$PENDING" -ne 0 ]; then
  exit 5
fi
exit 0
