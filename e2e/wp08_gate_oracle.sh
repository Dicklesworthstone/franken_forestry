#!/usr/bin/env bash
set -euo pipefail

# BD-272 (GATE-ORACLE-01) E2E verification harness.
# Emits one canonical NDJSON line per step to ${E2E_LOG:-target/e2e/wp08_gate_oracle.ndjson}.

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${E2E_LOG:-$ROOT/target/e2e/wp08_gate_oracle.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
BIN="${ORACLE_GATE_PROBE_BIN:-$TARGET_DIR/debug/examples/oracle_gate_probe}"
TESTPIT_BIN="${TESTPIT_PROBE_BIN:-$TARGET_DIR/debug/examples/testpit_probe}"
if [[ ! -x "$BIN" || ! -x "$TESTPIT_BIN" ]]; then
  cargo build -j 1 --locked -p fforest-verify --features t-layer --example oracle_gate_probe --example testpit_probe >/dev/null
fi

sha_of_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

json_escape() {
  python3 -c 'import json,sys; print(json.dumps(sys.stdin.read()), end="")'
}

FAIL=0
log_step() {
  local step="$1"
  local input_sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  local exp_j obs_j
  exp_j="$(printf '%s' "$expected" | json_escape)"
  obs_j="$(printf '%s' "$observed" | json_escape)"
  printf '{"ts":"%s","bead":"BD-272","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$exp_j" "$obs_j" "$verdict" "$rc" >> "$LOG"
  if [[ "$verdict" != "pass" ]]; then
    FAIL=1
  fi
}

# Step 1: Scan real main + ingest graphs (expect 0/0/0)
set +e
OUT1="$("$BIN" scan_real 2>&1)"
RC1=$?
set -e
if [[ "$RC1" -eq 0 && "$OUT1" == *'"verdict":"Pass"'* ]]; then
  log_step "scan_real_graphs" "$(sha_of_str "Cargo.toml+ingest/Cargo.toml")" "0/0/0 Pass" "$OUT1" "pass" "$RC1"
else
  log_step "scan_real_graphs" "$(sha_of_str "Cargo.toml+ingest/Cargo.toml")" "0/0/0 Pass" "$OUT1" "fail" "$RC1"
fi

# Step 2: Planted generator + planted renamed gdal-sys controls caught
set +e
OUT2="$("$BIN" planted_controls 2>&1)"
RC2=$?
set -e
if [[ "$RC2" -eq 0 && "$OUT2" == *'"caught":true'* ]]; then
  log_step "planted_controls" "$(sha_of_str "planted_generator+planted_oracle")" "caught=true" "$OUT2" "pass" "$RC2"
else
  log_step "planted_controls" "$(sha_of_str "planted_generator+planted_oracle")" "caught=true" "$OUT2" "fail" "$RC2"
fi

# Step 3: testpit_probe verify on planted negatives (expect exit 8)
NEG_ROOT="$ROOT/crates/fforest-verify/tests/fixtures/gate_oracle_01/negatives"
set +e
OUT3="$("$TESTPIT_BIN" verify --root "$NEG_ROOT" 2>&1)"
RC3=$?
set -e
if [[ "$RC3" -eq 8 ]]; then
  log_step "testpit_probe_negatives" "$(sha_of_str "$NEG_ROOT")" "exit=8" "exit=$RC3" "pass" "$RC3"
else
  log_step "testpit_probe_negatives" "$(sha_of_str "$NEG_ROOT")" "exit=8" "$OUT3" "fail" "$RC3"
fi

# Step 4: Exact per-class CaptureError + 218 + 526 rejection counts (0 accepted)
set +e
OUT4="$("$BIN" negatives 2>&1)"
RC4=$?
set -e
if [[ "$RC4" -eq 0 && "$OUT4" == *'"all_matched":true'* && "$OUT4" == *'"accepted":0'* ]]; then
  log_step "negatives_exact_counts" "$(sha_of_str "$NEG_ROOT/MANIFEST.json")" "all_matched=true,accepted=0" "$OUT4" "pass" "$RC4"
else
  log_step "negatives_exact_counts" "$(sha_of_str "$NEG_ROOT/MANIFEST.json")" "all_matched=true,accepted=0" "$OUT4" "fail" "$RC4"
fi

# Step 5: roots.json oracle coverage (testpit oracle root verified 2/2)
set +e
OUT5="$("$BIN" roots_coverage 2>&1)"
RC5=$?
set -e
if [[ "$RC5" -eq 0 && "$OUT5" == *'"testpit_clean":true'* ]]; then
  log_step "roots_oracle_coverage" "$(sha_of_str "roots.json")" "testpit_clean=true" "$OUT5" "pass" "$RC5"
else
  log_step "roots_oracle_coverage" "$(sha_of_str "roots.json")" "testpit_clean=true" "$OUT5" "fail" "$RC5"
fi

# Step 6: Canonical P-8 FMT-GATEREC-1 measurement document round-trip
set +e
OUT6="$("$BIN" measurement_doc 2>&1)"
RC6=$?
set -e
if [[ "$RC6" -eq 0 && "$OUT6" == *'"controls":10'* ]]; then
  log_step "measurement_doc_canonical" "$(sha_of_str "FMT-GATEREC-1")" "controls=10" "$OUT6" "pass" "$RC6"
else
  log_step "measurement_doc_canonical" "$(sha_of_str "FMT-GATEREC-1")" "controls=10" "$OUT6" "fail" "$RC6"
fi

cat "$LOG"
exit "$FAIL"
