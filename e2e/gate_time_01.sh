#!/usr/bin/env bash
# BD-053 e2e: GATE-TIME-01 (M0) — verifies clean tree, oracle capture digests,
# runs GATE-TIME-01 via `xtask gate record`, and re-verifies the exported FMT-GATEREC-1 record.
# Usage: bash e2e/gate_time_01.sh > target/e2e/gate_time_01.ndjson
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

XTASK_BIN="${FFOREST_XTASK_BIN:-xtask}"
HOST_ID="${FFOREST_HOST:-mac-arm64-01}"

emit() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 - "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
step, sha, expected, observed, verdict, rc = sys.argv[1:7]
print(json.dumps({
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-053",
    "step": step,
    "input_sha256": sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}, separators=(",", ":")))
PY
}

FAIL=0

# 1. Verify a clean tree.
DIRTY="$(git status --porcelain --untracked-files=all | grep -v '^?? docs/delivery/gates/' || true)"
HEAD_SHA="$(git rev-parse HEAD)"
if [ -z "$DIRTY" ]; then
  emit "clean_tree" "$HEAD_SHA" "clean checkout" "clean checkout" "pass" 0
else
  emit "clean_tree" "$HEAD_SHA" "clean checkout" "dirty checkout" "fail" 8
  FAIL=1
fi

# 2. Verify day-table and zone-capture digests against their FMT-ORACLE-1 capture records.
set +e
CAP_OUT="$(cargo test -q -j 1 --locked -p fforest-core --test gate_time_01 2>&1)"
CAP_RC=$?
set -e
CAP_SHA="$(shasum -a 256 crates/fforest-core/tests/fixtures/gate_time_01/calendar_oracle_1900_2200.oracle.json | awk '{print $1}')"
if [ "$CAP_RC" -eq 0 ]; then
  emit "oracle_captures" "$CAP_SHA" "day-table and zdump digests match FMT-ORACLE-1 (218 on mismatch)" "all capture checks passed" "pass" 0
else
  emit "oracle_captures" "$CAP_SHA" "day-table and zdump digests match FMT-ORACLE-1" "$CAP_OUT" "fail" "$CAP_RC"
  FAIL=1
fi

# 3. Record GATE-TIME-01 via xtask gate record.
set +e
REC_OUT="$(FFOREST_HOST="$HOST_ID" "$XTASK_BIN" gate record GATE-TIME-01 --milestone M0 --scope time --bead BD-053 -- e2e/gate_harness_exec.sh cargo test -p fforest-core --release --test gate_time_01 -- --ignored --nocapture 2>&1)"
REC_RC=$?
set -e
if [ "$REC_RC" -eq 0 ]; then
  emit "gate_record" "$HEAD_SHA" "exit 0, FMT-GATEREC-1 exported" "$(printf '%s' "$REC_OUT" | tail -n 1)" "pass" 0
else
  emit "gate_record" "$HEAD_SHA" "exit 0, FMT-GATEREC-1 exported" "$(printf '%s' "$REC_OUT" | tail -n 3 | tr '\n' ' ')" "fail" "$REC_RC"
  FAIL=1
fi

# 4 & 5. Re-read latest exported JSON, verify GateRecordId with xtask gate verify, check verdict=Pass, milestone=M0, bead=BD-053.
LATEST="$(ls -t docs/delivery/gates/GATE-TIME-01/*.json 2>/dev/null | head -n 1 || true)"
if [ -n "$LATEST" ]; then
  REC_SHA="$(shasum -a 256 "$LATEST" | awk '{print $1}')"
  set +e
  VER_OUT="$("$XTASK_BIN" gate verify "$LATEST" 2>&1)"
  VER_RC=$?
  set -e
  if [ "$VER_RC" -eq 0 ]; then
    emit "gate_verify_id" "$REC_SHA" "GateRecordId recomputed and verified" "$VER_OUT" "pass" 0
  else
    emit "gate_verify_id" "$REC_SHA" "GateRecordId recomputed and verified" "$VER_OUT" "fail" "$VER_RC"
    FAIL=1
  fi

  CHECK_MSG="$(python3 - "$LATEST" <<'PY'
import json, sys
rec = json.load(open(sys.argv[1], "rb"))
ok = rec.get("verdict") == "Pass" and rec.get("milestone") == "M0" and rec.get("bead") == "BD-053" and rec.get("exit_code") == 0
print(("OK:" if ok else "BAD:") + f"verdict={rec.get('verdict')} milestone={rec.get('milestone')} bead={rec.get('bead')} n={rec.get('n')}")
PY
)"
  if [[ "$CHECK_MSG" == OK:* ]]; then
    emit "gate_verdict_fields" "$REC_SHA" "verdict=Pass milestone=M0 bead=BD-053" "$CHECK_MSG" "pass" 0
  else
    emit "gate_verdict_fields" "$REC_SHA" "verdict=Pass milestone=M0 bead=BD-053" "$CHECK_MSG" "fail" 8
    FAIL=1
  fi
else
  emit "gate_verify_id" "$HEAD_SHA" "export exists under docs/delivery/gates/GATE-TIME-01/" "missing export" "fail" 8
  emit "gate_verdict_fields" "$HEAD_SHA" "verdict=Pass milestone=M0 bead=BD-053" "missing export" "fail" 8
  FAIL=1
fi

exit "$FAIL"
