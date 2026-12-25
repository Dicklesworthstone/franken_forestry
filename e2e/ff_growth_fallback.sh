#!/usr/bin/env bash
# E2E harness for BD-847 (§14.8 KILL-FF-GROWTH empirical FIA yield-table fallback family).
# Emits one NDJSON line per step to ${E2E_LOG:-target/e2e/ff_growth_fallback.ndjson} with exact keys:
#   ts, bead, step, input_sha256, expected, observed, verdict, exit_code
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_PATH="${E2E_LOG:-$ROOT/target/e2e/ff_growth_fallback.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

PROBE_BIN="${FF_FALLBACK_PROBE_BIN:-}"
if [[ -z "$PROBE_BIN" ]]; then
  cargo build -j 1 --locked -q -p fforest-cli --example ff_growth_fallback_probe || exit 8
  TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
  PROBE_BIN="$TARGET_DIR/debug/examples/ff_growth_fallback_probe"
fi

append_ndjson() {
  python3 -I - "$LOG_PATH" "$1" "$2" "$3" "$4" "$5" "$6" <<'PY'
import datetime, json, sys
log_path, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-847",
    "step": step,
    "input_sha256": in_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}
line = json.dumps(row, separators=(",", ":"))
with open(log_path, "a", encoding="utf-8") as fh:
    fh.write(line + "\n")
print(line)
PY
}

extract_sha() {
  python3 -I - "$1" <<'PY'
import json, sys
try:
    print(json.loads(sys.argv[1]).get("corpus_sha256", "0"*64))
except Exception:
    print("0"*64)
PY
}

FAIL=0

# Step 1: Fit the fallback family on the planted Gulf South training-cut fixture (exit 0)
OUT1="$("$PROBE_BIN" fit 2>&1)"; RC1=$?
SHA1="$(extract_sha "$OUT1")"
if [[ "$RC1" -eq 0 && "$OUT1" == *'"ok":true'* && "$OUT1" == *'"members":4'* ]]; then
  append_ndjson "fit_training_cut" "$SHA1" "exit=0,members=4" "$OUT1" "pass" "$RC1"
else
  append_ndjson "fit_training_cut" "$SHA1" "exit=0,members=4" "$OUT1" "fail" "$RC1"
  FAIL=8
fi

# Step 2: Round-trip FMT-BELIEF-1 golden and print GrowthFamilyId (exit 0)
OUT2="$("$PROBE_BIN" golden_round_trip 2>&1)"; RC2=$?
SHA2="$(extract_sha "$OUT2")"
if [[ "$RC2" -eq 0 && "$OUT2" == *'"ok":true'* ]]; then
  append_ndjson "golden_round_trip" "$SHA2" "exit=0,byte_identical=true" "$OUT2" "pass" "$RC2"
else
  append_ndjson "golden_round_trip" "$SHA2" "exit=0,byte_identical=true" "$OUT2" "fail" "$RC2"
  FAIL=8
fi

# Step 3: Selection rule with kill unfired (current) vs fired (fallback) (exit 0)
OUT3="$("$PROBE_BIN" select 2>&1)"; RC3=$?
SHA3="$(extract_sha "$OUT3")"
if [[ "$RC3" -eq 0 && "$OUT3" == *'"ok":true'* ]]; then
  append_ndjson "selection_rule" "$SHA3" "unfired=current,fired=fallback" "$OUT3" "pass" "$RC3"
else
  append_ndjson "selection_rule" "$SHA3" "unfired=current,fired=fallback" "$OUT3" "fail" "$RC3"
  FAIL=8
fi

# Step 4: Planted holdout pair in training cut refuses FFOREST-REF-717 (exit 3)
OUT4="$("$PROBE_BIN" holdout_717 2>&1)"; RC4=$?
SHA4="$(extract_sha "$OUT4")"
if [[ "$RC4" -eq 3 && "$OUT4" == *'"refusal":717'* ]]; then
  append_ndjson "holdout_lineage_717" "$SHA4" "exit=3,refusal=717" "$OUT4" "pass" "$RC4"
else
  append_ndjson "holdout_lineage_717" "$SHA4" "exit=3,refusal=717" "$OUT4" "fail" "$RC4"
  FAIL=8
fi

exit "$FAIL"
