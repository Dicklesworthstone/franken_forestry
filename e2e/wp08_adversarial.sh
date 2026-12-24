#!/usr/bin/env bash
set -euo pipefail

# BD-735 (§35.5) E2E verification for independent adversarial search & FMT-ADVCASE-1.
# Emits one 8-key NDJSON line per step to ${E2E_LOG:-target/e2e/wp08_adversarial.ndjson}:
#   ts, bead ("BD-735"), step, input_sha256, expected, observed, verdict, exit_code.

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

E2E_LOG="${E2E_LOG:-target/e2e/wp08_adversarial.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

PROBE_BIN="${ADVERSARIAL_PROBE_BIN:-}"
STALE_BIN="${ADVERSARIAL_STALE_BIN:-}"

run_probe() {
  if [[ -n "$PROBE_BIN" ]]; then
    "$PROBE_BIN" "$@"
  else
    cargo run -q -p fforest-verify --features t-layer --example adversarial_probe -- "$@"
  fi
}

run_stale_test() {
  if [[ -n "$STALE_BIN" ]]; then
    E2E_LOG="$E2E_LOG" "$STALE_BIN" --exact ka_adv_stale_fenced_238 --nocapture
  else
    E2E_LOG="$E2E_LOG" cargo test -q -p fforest-verify --features t-layer --test adversarial_stale -- --exact ka_adv_stale_fenced_238 --nocapture
  fi
}

file_sha256() {
  python3 - "$1" <<'PY'
import hashlib, pathlib, sys
print(hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())
PY
}

emit_ndjson() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  python3 - "$step" "$in_sha" "$expected" "$observed" "$verdict" "$code" >> "$E2E_LOG" <<'PY'
import datetime, json, sys
step, in_sha, expected, observed, verdict, code = sys.argv[1:7]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-735",
    "step": step,
    "input_sha256": in_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(code),
}
print(json.dumps(row, sort_keys=True, separators=(",", ":")))
PY
}

ALL_PASS=1

# Step 1: Matrix completeness (exit 0).
MAT_SHA="$(file_sha256 crates/fforest-verify/tests/fixtures/adv/matrix.json)"
set +e
OUT1="$(run_probe matrix 2>&1)"
RC1=$?
set -e
if [[ "$RC1" -eq 0 && "$OUT1" == *"matrix ok total_cells=45"* ]]; then
  emit_ndjson "matrix" "$MAT_SHA" "exit=0,total_cells=45" "$OUT1" "pass" "$RC1"
else
  emit_ndjson "matrix" "$MAT_SHA" "exit=0,total_cells=45" "$OUT1" "fail" "$RC1"
  ALL_PASS=0
fi

# Step 2: Verify all five cases (exit 0).
TIED_SHA="$(file_sha256 crates/fforest-verify/tests/fixtures/adv/KA-ADV-TIED/case.json)"
set +e
OUT2="$(run_probe verify 2>&1)"
RC2=$?
set -e
if [[ "$RC2" -eq 0 && "$OUT2" == *"KA-ADV-TIED"* && "$OUT2" == *"KA-PROMO-RARE"* && "$OUT2" == *"KA-ADV-MOISTURE"* && "$OUT2" == *"KA-ADV-INTERIOR"* && "$OUT2" == *"KA-ADV-STALE"* ]]; then
  emit_ndjson "verify" "$TIED_SHA" "exit=0,all_five_verified" "verified_5_cases" "pass" "$RC2"
else
  emit_ndjson "verify" "$TIED_SHA" "exit=0,all_five_verified" "$OUT2" "fail" "$RC2"
  ALL_PASS=0
fi

# Step 3: Replay TIED, MOISTURE, and S1 STALE (each discriminator holds).
set +e
OUT3="$(run_probe replay 2>&1)"
RC3=$?
set -e
if [[ "$RC3" -eq 0 && "$OUT3" == *"replay ok"* ]]; then
  emit_ndjson "replay" "$TIED_SHA" "exit=0,tied_and_moisture_replay_ok" "$OUT3" "pass" "$RC3"
else
  emit_ndjson "replay" "$TIED_SHA" "exit=0,tied_and_moisture_replay_ok" "$OUT3" "fail" "$RC3"
  ALL_PASS=0
fi

set +e
OUT3S="$(run_stale_test 2>&1)"
RC3S=$?
set -e
if [[ "$RC3S" -ne 0 ]]; then
  STALE_SHA="$(file_sha256 crates/fforest-verify/tests/fixtures/adv/KA-ADV-STALE/minimized.bin)"
  emit_ndjson "replay-stale" "$STALE_SHA" "exit=0,fenced_238" "$OUT3S" "fail" "$RC3S"
  ALL_PASS=0
fi

# Step 4: Gap report (lists Untested gaps and pending producer cross-check; zero seed-count assurance).
set +e
OUT4="$(run_probe gaps 2>&1)"
RC4=$?
set -e
if [[ "$RC4" -eq 0 && "$OUT4" == *"GAP [Untested]"* && "$OUT4" == *"producer cross-check pending"* && "$OUT4" == *"passing samples prove nothing universal"* ]]; then
  emit_ndjson "gaps" "$MAT_SHA" "exit=0,lists_untested_and_pending" "gaps_and_pending_reported" "pass" "$RC4"
else
  emit_ndjson "gaps" "$MAT_SHA" "exit=0,lists_untested_and_pending" "$OUT4" "fail" "$RC4"
  ALL_PASS=0
fi

# Step 5: Planted new-assurance record without a witness refuses 240 (exit 8).
set +e
OUT5="$(run_probe witness-missing 2>&1)"
RC5=$?
set -e
if [[ "$RC5" -eq 8 && "$OUT5" == *"FFOREST-REF-240"* ]]; then
  emit_ndjson "witness-check" "$TIED_SHA" "exit=8,FFOREST-REF-240" "$OUT5" "pass" "$RC5"
else
  emit_ndjson "witness-check" "$TIED_SHA" "exit=8,FFOREST-REF-240" "$OUT5" "fail" "$RC5"
  ALL_PASS=0
fi

# Verify every line in E2E_LOG has all 8 required keys and verdict == "pass".
python3 - "$E2E_LOG" <<'PY'
import json, pathlib, sys
required = {"ts", "bead", "step", "input_sha256", "expected", "observed", "verdict", "exit_code"}
lines = [l for l in pathlib.Path(sys.argv[1]).read_text(encoding="utf-8").splitlines() if l.strip()]
assert len(lines) >= 6, f"expected >= 6 NDJSON lines, got {len(lines)}"
for i, raw in enumerate(lines, 1):
    obj = json.loads(raw)
    assert set(obj.keys()) == required, f"line {i} keys {set(obj.keys())} != {required}"
    assert obj["bead"] == "BD-735", f"line {i} bead {obj['bead']}"
    assert obj["verdict"] == "pass", f"line {i} verdict {obj['verdict']}: {obj['observed']}"
print(f"wp08_adversarial.sh: {len(lines)}/{len(lines)} NDJSON steps passed -> {sys.argv[1]}")
PY

if [[ "$ALL_PASS" -ne 1 ]]; then
  exit 8
fi
exit 0
