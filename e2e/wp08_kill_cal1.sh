#!/usr/bin/env bash
# E2E harness for BD-295 (§10.9 KILL-CAL-1 control-replay drill).
# Emits NDJSON to ${E2E_LOG:-target/e2e/wp08_kill_cal1.ndjson} with exact keys:
#   ts, bead, step, input_sha256, expected, observed, verdict, exit_code
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT/target/e2e/wp08_kill_cal1.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

PROBE_BIN="${KILL_CAL1_PROBE_BIN:-}"
if [[ -z "$PROBE_BIN" ]]; then
  cargo build -j 1 --locked -q -p fforest-verify --features t-layer --example kill_cal1_drill || exit 8
  TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
  PROBE_BIN="$TARGET_DIR/debug/examples/kill_cal1_drill"
fi

sha256_str() {
  python3 -I - "$1" <<'PY'
import hashlib, sys
print(hashlib.sha256(sys.argv[1].encode()).hexdigest())
PY
}

append_ndjson() {
  python3 -I - "$LOG_PATH" "$1" "$2" "$3" "$4" "$5" "$6" <<'PY'
import datetime, json, sys
log_path, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-295",
    "step": step,
    "input_sha256": in_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}
with open(log_path, "a", encoding="utf-8") as fh:
    fh.write(json.dumps(row, separators=(",", ":")) + "\n")
PY
}

ALL_PASS=1

run_step() {
  local step="$1"
  local want_rc="$2"
  local want_sub="$3"
  local expected="$4"
  local in_sha
  in_sha="$(sha256_str "BD-295:$step")"
  local out=""
  local rc=0
  out="$("$PROBE_BIN" "$step" 2>&1)" || rc=$?
  local verdict="fail"
  if [[ "$rc" -eq "$want_rc" && "$out" == *"$want_sub"* ]]; then
    verdict="pass"
  else
    ALL_PASS=0
  fi
  append_ndjson "$step" "$in_sha" "$expected" "$out" "$verdict" "$rc"
}

run_step "quiet"           0 '"outcome":"ConfirmedUseful"'   "A=83 quiet lane -> ConfirmedUseful"
run_step "noisy"           0 '"outcome":"ConfirmedHarmful"'  "A=84 fired lane -> ConfirmedHarmful + Cusum fallback"
run_step "tampered"        8 'FFOREST-REF-218'               "tampered null set -> 218, exit 8"
run_step "unreplayable"    0 '"outcome":"BlockedByData"'     "unreplayable lane -> BlockedByData"
run_step "digest_mismatch" 0 '"outcome":"InvalidMechanism"'  "regenerated-pair digest mismatch -> InvalidMechanism"

if [[ "$ALL_PASS" -ne 1 ]]; then
  cat "$LOG_PATH" >&2
  exit 8
fi
exit 0
