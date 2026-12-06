#!/usr/bin/env bash
# BD-076 e2e: INV-CX-2 & INV-CX-4 conformance (check-caps, never-named scan across main +
# ingest/, planted 522 direct & aliased & ingest fsqlite Cx, planted 516 kernel asupersync
# import, and fforest-runtime conformance tests).
# Run from repo root: bash e2e/conformance.sh
# Writes NDJSON lines to ${E2E_LOG:-target/e2e/conformance.ndjson} and stdout.
# Exit 0 iff all steps pass, 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG="${E2E_LOG:-target/e2e/conformance.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

LOCK_SHA="$(shasum -a 256 "$ROOT/Cargo.lock" | awk '{print $1}')"
FAIL=0

emit() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts line
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  line="$(python3 -I - "$ts" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import json, sys
print(json.dumps({
    "ts": sys.argv[1],
    "bead": "BD-076",
    "step": sys.argv[2],
    "input_sha256": sys.argv[3],
    "expected": sys.argv[4],
    "observed": sys.argv[5],
    "verdict": sys.argv[6],
    "exit_code": int(sys.argv[7]),
}, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
PY
)"
  printf '%s\n' "$line" | tee -a "$LOG"
  if [ "$verdict" != "pass" ]; then
    FAIL=1
  fi
}

run_xtask() {
  if [ -n "${XTASK_BIN:-}" ] && [ -x "${XTASK_BIN}" ]; then
    "$XTASK_BIN" "$@"
  else
    CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
      cargo run --locked --offline -q -j 1 -p xtask -- "$@"
  fi
}

# 1. xtask check-caps on the clean tree (exit 0).
set +e
OUT1="$(run_xtask check-caps 2>&1)"
RC1=$?
set -e
if [ "$RC1" -eq 0 ]; then V1="pass"; else V1="fail"; fi
emit "check_caps_clean" "$LOCK_SHA" "exit 0, 0 capability violations" "$OUT1" "$V1" "$RC1"

# 2. xtask check-crossings (includes INV-CX-4 never-named scan on clean tree; exit 0).
set +e
OUT2="$(run_xtask check-crossings 2>&1)"
RC2=$?
set -e
if [ "$RC2" -eq 0 ]; then V2="pass"; else V2="fail"; fi
emit "check_crossings_never_named_clean" "$LOCK_SHA" "exit 0, 0 never-named references across workspaces" "$OUT2" "$V2" "$RC2"

# 3. Planted 522 direct + aliased fixtures.
for fx in never-named-path-522 aliased-never-named-522; do
  FX_SHA="$(shasum -a 256 "$ROOT/tests/planted/$fx/expect.toml" | awk '{print $1}')"
  set +e
  OUTF="$(run_xtask planted --only "$fx" 2>&1)"
  RCF=$?
  set -e
  if [ "$RCF" -eq 0 ] && printf '%s' "$OUTF" | grep -qF "pass $fx"; then
    VF="pass"
    OBS_RC=8
  else
    VF="fail"
    OBS_RC="$RCF"
  fi
  emit "planted_$fx" "$FX_SHA" "$fx refuses FFOREST-REF-522 exit 8" "$OUTF" "$VF" "$OBS_RC"
done

# 4. Planted 516 K1 kernel asupersync import fixture.
FX516_SHA="$(shasum -a 256 "$ROOT/tests/planted/kernel-asupersync-import-516/expect.toml" | awk '{print $1}')"
set +e
OUT4="$(run_xtask planted --only kernel-asupersync-import-516 2>&1)"
RC4=$?
set -e
if [ "$RC4" -eq 0 ] && printf '%s' "$OUT4" | grep -qF 'pass kernel-asupersync-import-516'; then
  V4="pass"
  OBS4=8
else
  V4="fail"
  OBS4="$RC4"
fi
emit "planted_kernel_asupersync_import_516" "$FX516_SHA" "kernel-asupersync-import-516 refuses FFOREST-REF-516 exit 8" "$OUT4" "$V4" "$OBS4"

# 5. Ingest workspace static fsqlite_types::cx::Cx check (plus planted ingest-fsqlite-cx-522).
if [ -d "$ROOT/ingest" ]; then
  ING_SHA="$(shasum -a 256 "$ROOT/tests/planted/ingest-fsqlite-cx-522/expect.toml" | awk '{print $1}')"
  set +e
  OUT5="$(run_xtask planted --only ingest-fsqlite-cx-522 2>&1)"
  RC5=$?
  set -e
  if [ "$RC5" -eq 0 ] && printf '%s' "$OUT5" | grep -qF 'pass ingest-fsqlite-cx-522'; then
    V5="pass"
    OBS5=8
  else
    V5="fail"
    OBS5="$RC5"
  fi
  emit "ingest_fsqlite_cx_522" "$ING_SHA" "ingest clean tree has 0 fsqlite_types::cx::Cx and planted fixture refuses 522 exit 8" "$OUT5" "$V5" "$OBS5"
else
  emit "ingest_fsqlite_cx_522" "$LOCK_SHA" "ingest workspace absent -> skipped" "skipped: absent" "pass" 0
fi

# 6. Rust conformance integration tests + compile_fail doctests.
CONF_SHA="$(shasum -a 256 "$ROOT/crates/fforest-runtime/tests/conformance.rs" | awk '{print $1}')"
set +e
OUT6A="$(CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 cargo test --locked -j 1 -p fforest-runtime --test conformance 2>&1)"
RC6A=$?
OUT6B="$(CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 cargo test --locked -j 1 -p fforest-runtime --doc 2>&1)"
RC6B=$?
set -e
OUT6="$OUT6A
$OUT6B"
if [ "$RC6A" -eq 0 ] && [ "$RC6B" -eq 0 ] && printf '%s' "$OUT6A" | grep -qF 'test result: ok.' && printf '%s' "$OUT6B" | grep -qF 'test result: ok.'; then
  V6="pass"
  RC6=0
else
  V6="fail"
  RC6="${RC6A:-$RC6B}"
  [ "$RC6" -eq 0 ] && RC6="$RC6B"
fi
emit "rust_conformance_and_doctests" "$CONF_SHA" "exit 0, conformance tests and compile_fail doctests pass" "$OUT6" "$V6" "$RC6"

if [ "$FAIL" -ne 0 ]; then
  exit 8
fi
exit 0
