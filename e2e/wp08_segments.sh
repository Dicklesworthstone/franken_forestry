#!/usr/bin/env bash
# E2E harness for BD-280 (§10.8 author segments, pooling rule, execution manifest, G-FCST-2 221/229).
# Emits one NDJSON line per step to ${E2E_LOG:-target/e2e/wp08_segments.ndjson} with exact keys:
#   ts, bead, step, input_sha256, expected, observed, verdict, exit_code
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT/target/e2e/wp08_segments.ndjson}"
SCRATCH_ROOT="$ROOT/target/e2e/wp08_segments_scratch"
mkdir -p "$(dirname "$LOG_PATH")" "$SCRATCH_ROOT"
: > "$LOG_PATH"

PROBE_BIN="${SEGMENTS_PROBE_BIN:-}"
if [[ -z "$PROBE_BIN" ]]; then
  cargo build -j 1 --locked -q -p fforest-ledger --example segments_probe || exit 8
  TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
  PROBE_BIN="$TARGET_DIR/debug/examples/segments_probe"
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
    "bead": "BD-280",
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
  local step_dir="$SCRATCH_ROOT/$step"
  rm -rf "$step_dir"
  mkdir -p "$step_dir"
  local in_sha
  in_sha="$(sha256_str "BD-280:$step")"
  local out=""
  local rc=0
  out="$("$PROBE_BIN" "$step" --dir "$step_dir" 2>&1)" || rc=$?
  local verdict="fail"
  if [[ "$rc" -eq "$want_rc" && "$out" == *"$want_sub"* ]]; then
    verdict="pass"
  else
    ALL_PASS=0
  fi
  append_ndjson "$step" "$in_sha" "$expected" "$out" "$verdict" "$rc"
}

run_step "ten_sessions"        0 '"principals":10'          "exit 0, 1 segment, 10 distinct principals"
run_step "query_one_session"   0 '"session":"s3"'           "exit 0, exact principal s3 records"
run_step "change_prompt"       0 '"certificate_applies":false' "exit 0, new segment, no inherited certificate"
run_step "pool_two_procedures" 3 'FFOREST-REF-229'          "FFOREST-REF-229, exit 3"
run_step "pool_raw_corrected"  3 'FFOREST-REF-229'          "FFOREST-REF-229, exit 3"
run_step "pool_v1_record"      3 'FFOREST-REF-229'          "FFOREST-REF-229, exit 3"
run_step "manifest_mismatch"   3 'FFOREST-REF-229'          "FFOREST-REF-229, exit 3"
run_step "unregistered_score"  3 'FFOREST-REF-221'          "FFOREST-REF-221, exit 3"

rm -rf "$SCRATCH_ROOT"

if [[ "$ALL_PASS" -ne 1 ]]; then
  cat "$LOG_PATH" >&2
  exit 8
fi
exit 0
