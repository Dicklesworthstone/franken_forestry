#!/usr/bin/env bash
# E2E verification script for BD-271 (fforest-verify::testpit, FMT-ORACLE-1).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# Exercise the verification-only targets whenever the testpit is checked.
# Their t-layer feature stays out of the normal product dependency graph.
verification_tests() {
  local cargo_args=(test -j 2 --locked --no-fail-fast --manifest-path "$ROOT/Cargo.toml"
                    -p fforest-verify --features t-layer)
  cargo "${cargo_args[@]}" --lib -- gates:: testpit:: "$@"
  cargo "${cargo_args[@]}" --test gate_addendum_humanact --test testpit_seeded_replay -- "$@"
}
if [[ "${1:-}" == --tests-only ]]; then
  shift
  verification_tests "$@"
  exit 0
fi
verification_tests
FIX="$ROOT/crates/fforest-verify/tests/fixtures/testpit"
LOG="${E2E_LOG:-$ROOT/target/e2e/testpit.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

BIN=""
for cand in \
  "${CARGO_TARGET_DIR:-$ROOT/target}/debug/examples/testpit_probe" \
  "$ROOT/.rch-target/debug/examples/testpit_probe" \
  "$ROOT/target/debug/examples/testpit_probe"; do
  if [ -x "$cand" ]; then
    BIN="$cand"
    break
  fi
done

run_probe() {
  if [ -n "$BIN" ]; then
    "$BIN" "$@"
  else
    cargo run -q -p fforest-verify --features t-layer --example testpit_probe -- "$@"
  fi
}

FAILURES=0
TMP="$(mktemp -d "${TMPDIR:-/tmp}/testpit_e2e.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

sha_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    sha256sum "$1" | awk '{print $1}'
  fi
}

log_step() {
  local step="$1" input_sha="$2" expected="$3" observed="$4" verdict="$5" exit_code="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  python3 - "$LOG" "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$exit_code" <<'PY'
import json, sys
path, ts, step, sha, exp, obs, verdict, rc = sys.argv[1:]
row = {
    "ts": ts,
    "bead": "BD-271",
    "step": step,
    "input_sha256": sha,
    "expected": exp,
    "observed": obs,
    "verdict": verdict,
    "exit_code": int(rc),
}
with open(path, "a", encoding="utf-8") as f:
    f.write(json.dumps(row, separators=(",", ":"), sort_keys=True) + "\n")
PY
  if [ "$verdict" != "pass" ]; then
    FAILURES=$((FAILURES + 1))
  fi
}

# 1. list
set +e
OUT1="$(run_probe list --root "$FIX" 2>&1)"
RC1=$?
set -e
V1="fail"
if [ "$RC1" -eq 0 ] && printf '%s' "$OUT1" | grep -q '"count":2'; then
  V1="pass"
fi
log_step "list" "$(sha_file "$FIX/MANIFEST.json")" "exit 0 count=2" "rc=$RC1" "$V1" "$RC1"

# 2. verify
set +e
OUT2="$(run_probe verify --root "$FIX" 2>&1)"
RC2=$?
set -e
V2="fail"
if [ "$RC2" -eq 0 ] && printf '%s' "$OUT2" | grep -q '"verified":2'; then
  V2="pass"
fi
log_step "verify" "$(sha_file "$FIX/cal_sqlite3_1900_1901/capture.json")" "exit 0 verified=2" "rc=$RC2" "$V2" "$RC2"

# 3. replay calendar sqlite3 fixture
set +e
OUT3="$(run_probe replay --root "$FIX" --fixture cal_sqlite3_1900_1901 2>&1)"
RC3=$?
set -e
V3="fail"
if [ "$RC3" -eq 0 ] && printf '%s' "$OUT3" | grep -q '"status":"replayed"'; then
  V3="pass"
fi
log_step "replay_calendar" "$(sha_file "$FIX/cal_sqlite3_1900_1901/capture.json")" "exit 0 replayed" "rc=$RC3" "$V3" "$RC3"

# 4. Missing-capture copy (exit 8, Missing, code null)
cp -R "$FIX" "$TMP/missing"
rm -f "$TMP/missing/cal_sqlite3_1900_1901/capture.json"
set +e
OUT4="$(run_probe verify --root "$TMP/missing" --fixture cal_sqlite3_1900_1901 2>&1)"
RC4=$?
set -e
V4="fail"
if [ "$RC4" -eq 8 ] && printf '%s' "$OUT4" | grep -q '"capture_error":"Missing"' && printf '%s' "$OUT4" | grep -q '"code":null'; then
  V4="pass"
fi
log_step "missing_capture_exit8" "$(sha_file "$TMP/missing/MANIFEST.json")" "exit 8 Missing" "rc=$RC4" "$V4" "$RC4"

# 5. Self-oracle copy (exit 8, SelfOracle, code null)
cp -R "$FIX" "$TMP/self_oracle"
python3 - "$TMP/self_oracle" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
cap_p = root / "cal_sqlite3_1900_1901/capture.json"
cap = json.loads(cap_p.read_text())
cap["oracle"] = {"Tool": {"row": "FF-SIM-00"}}
cap_b = json.dumps(cap, separators=(",", ":"), sort_keys=True).encode()
cap_p.write_bytes(cap_b)
man_p = root / "MANIFEST.json"
man = json.loads(man_p.read_text())
man[0]["capture"] = "a44f4389bae0dff129bbb56eaec32605d2e284c2ffed996276caf9ab6a3dfad2"
man_p.write_bytes(json.dumps(man, separators=(",", ":"), sort_keys=True).encode())
PY
set +e
OUT5="$(run_probe verify --root "$TMP/self_oracle" --fixture cal_sqlite3_1900_1901 2>&1)"
RC5=$?
set -e
V5="fail"
if [ "$RC5" -eq 8 ] && printf '%s' "$OUT5" | grep -q '"capture_error":"SelfOracle"' && printf '%s' "$OUT5" | grep -q '"code":null'; then
  V5="pass"
fi
log_step "self_oracle_exit8" "$(sha_file "$TMP/self_oracle/cal_sqlite3_1900_1901/capture.json")" "exit 8 SelfOracle" "rc=$RC5" "$V5" "$RC5"

# 6. Tampered-output copy (exit 8, 218)
cp -R "$FIX" "$TMP/tamper_out"
printf ' ' >> "$TMP/tamper_out/cal_sqlite3_1900_1901/calendar_oracle.json"
set +e
OUT6="$(run_probe verify --root "$TMP/tamper_out" --fixture cal_sqlite3_1900_1901 2>&1)"
RC6=$?
set -e
V6="fail"
if [ "$RC6" -eq 8 ] && printf '%s' "$OUT6" | grep -q '"code":218'; then
  V6="pass"
fi
log_step "tampered_output_218" "$(sha_file "$TMP/tamper_out/cal_sqlite3_1900_1901/capture.json")" "exit 8 code 218" "rc=$RC6" "$V6" "$RC6"

# 7. Wrong-tool-SHA copy (exit 6, 526)
cp -R "$FIX" "$TMP/wrong_sha"
python3 - "$TMP/wrong_sha" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
cap_p = root / "cal_sqlite3_1900_1901/capture.json"
cap = json.loads(cap_p.read_text())
cap["tool_sha256"] = "0" * 64
cap_b = json.dumps(cap, separators=(",", ":"), sort_keys=True).encode()
cap_p.write_bytes(cap_b)
man_p = root / "MANIFEST.json"
man = json.loads(man_p.read_text())
man[0]["capture"] = "45fd4ab3e4a8acba2204b4877b0fb3aeb2e5d387c513c7b83e7c71561f548af8"
man_p.write_bytes(json.dumps(man, separators=(",", ":"), sort_keys=True).encode())
PY
set +e
OUT7="$(run_probe verify --root "$TMP/wrong_sha" --fixture cal_sqlite3_1900_1901 2>&1)"
RC7=$?
set -e
V7="fail"
if [ "$RC7" -eq 6 ] && printf '%s' "$OUT7" | grep -q '"code":526'; then
  V7="pass"
fi
log_step "wrong_tool_sha_526" "$(sha_file "$TMP/wrong_sha/cal_sqlite3_1900_1901/capture.json")" "exit 6 code 526" "rc=$RC7" "$V7" "$RC7"

if [ "$FAILURES" -ne 0 ]; then
  echo "testpit.sh: $FAILURES step(s) failed (see $LOG)" >&2
  exit 1
fi
echo "testpit.sh: all 7 steps passed (log: $LOG)"
