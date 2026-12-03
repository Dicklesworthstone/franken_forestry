#!/usr/bin/env bash
# BD-040 e2e: §11.4 / §29.7 refusal catalogue (`xtask check-refusals` + `fforest-core` `refusal_probe`).
# Writes NDJSON to `${E2E_LOG:-target/e2e/wp01_refusals.ndjson}` with ts, bead, step, input_sha256,
# expected, observed, verdict, exit_code. Exits 0 iff every verdict is pass.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-$ROOT/target/e2e/wp01_refusals.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

XTASK_BIN="${XTASK_BIN:-}"
if [ -z "$XTASK_BIN" ]; then
  CARGO_PROFILE_DEV_DEBUG=line-tables-only cargo build -q -j 1 -p xtask --locked
  XTASK_BIN="$ROOT/target/debug/xtask"
fi

PROBE_BIN="${REFUSAL_PROBE_BIN:-}"
if [ -z "$PROBE_BIN" ]; then
  CARGO_PROFILE_DEV_DEBUG=line-tables-only cargo build -q -j 1 -p fforest-core --example refusal_probe --locked
  PROBE_BIN="$ROOT/target/debug/examples/refusal_probe"
fi

REG_SHA="$(shasum -a 256 "$ROOT/registries/refusals.toml" | awk '{print $1}')"
FAIL=0

emit() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts line
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  line="$(python3 -c 'import json,sys; print(json.dumps({"ts":sys.argv[1],"bead":"BD-040","step":sys.argv[2],"input_sha256":sys.argv[3],"expected":sys.argv[4],"observed":sys.argv[5],"verdict":sys.argv[6],"exit_code":int(sys.argv[7])}, separators=(",",":")))' "$ts" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc")"
  printf '%s\n' "$line" | tee -a "$LOG"
  if [ "$verdict" != "pass" ]; then
    FAIL=1
  fi
}

# 1. Real tree `xtask check-refusals`.
set +e
OUT="$("$XTASK_BIN" check-refusals --root "$ROOT" 2>&1)"
RC=$?
set -e
if [ "$RC" -eq 0 ]; then VERDICT="pass"; else VERDICT="fail"; fi
emit "check_refusals_tree" "$REG_SHA" "exit 0" "$OUT" "$VERDICT" "$RC"

# 2. All 14 BD-040 refusal_probe cases.
run_probe() {
  local step="$1" code="$2" want_rc="$3" needle="$4" expected="$5"
  local out rc verdict
  set +e
  out="$(printf '%s' "$code" | "$PROBE_BIN" 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -eq "$want_rc" ] && printf '%s' "$out" | grep -qF "$needle"; then
    verdict="pass"
  else
    verdict="fail"
  fi
  emit "$step" "$REG_SHA" "$expected" "$out" "$verdict" "$rc"
}

run_probe "probe_110_exit_2" "110" 2 '"code":"FFOREST-REF-110"' "exit 2, FFOREST-REF-110"
run_probe "probe_214_retryable" "214" 6 '"retryable":true' "exit 6, retryable true, stale_refs nonempty"
run_probe "probe_238_exit_6" "238" 6 '"retryable":false' "exit 6, FFOREST-REF-238 retryable false"
run_probe "probe_218_exit_8" "218" 8 '"code":"FFOREST-REF-218"' "exit 8, FFOREST-REF-218"
run_probe "probe_245_exit_5" "245" 5 '"code":"FFOREST-REF-245"' "exit 5, FFOREST-REF-245"
run_probe "probe_246_exit_8" "246" 8 '"code":"FFOREST-REF-246"' "exit 8, FFOREST-REF-246"
run_probe "probe_244_exit_3" "244" 3 '"code":"FFOREST-REF-244"' "exit 3, FFOREST-REF-244"
run_probe "probe_247_exit_7" "247" 7 '"code":"FFOREST-REF-247"' "exit 7, FFOREST-REF-247"
run_probe "probe_248_exit_3" "248" 3 '"code":"FFOREST-REF-248"' "exit 3, FFOREST-REF-248"
run_probe "probe_304_exit_7_null_fix" "304" 7 '"fix_cmd":null' "exit 7, FFOREST-REF-304 null fix_cmd at M0"
run_probe "probe_308_exit_7_null_fix" "308" 7 '"fix_cmd":null' "exit 7, FFOREST-REF-308 null fix_cmd at M0"
run_probe "probe_329_exit_7_null_fix" "329" 7 '"fix_cmd":null' "exit 7, FFOREST-REF-329 null fix_cmd at M0"
run_probe "probe_330_requires_role" "330" 7 '"Role":{' "exit 7, FFOREST-REF-330 requires_input Role"
run_probe "probe_224_requires_input" "224" 3 '"--baseline"' "exit 3, FFOREST-REF-224 four InputNeed::Arg entries"

exit "$FAIL"
