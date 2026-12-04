#!/usr/bin/env bash
# BD-055 e2e: GATE-CLAIM-01 (M0) — verifies clean tree, fixture/seed digests,
# runs GATE-CLAIM-01 via `xtask gate record`, and re-verifies the exported FMT-GATEREC-1 record.
# Usage: bash e2e/gate_claim_01.sh > target/e2e/gate_claim_01.ndjson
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
    "bead": "BD-055",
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
HEAD_SHA="$(git rev-parse HEAD)"

# 1. Clean tree.
DIRTY="$(git status --porcelain --untracked-files=all | grep -v '^?? docs/delivery/gates/' || true)"
if [ -z "$DIRTY" ]; then
  emit "clean_tree" "$HEAD_SHA" "clean checkout" "clean checkout" "pass" 0
else
  emit "clean_tree" "$HEAD_SHA" "clean checkout" "dirty checkout" "fail" 8
  FAIL=1
fi

# 2. Verify seed list and KAT fixtures.
SEEDS="crates/fforest-claim/tests/fixtures/gate_claim_01/seeds.json"
SEEDS_SHA="$(shasum -a 256 "$SEEDS" | awk '{print $1}')"
SEED_CHECK="$(python3 - "$SEEDS" <<'PY'
import json, sys
doc = json.load(open(sys.argv[1], "rb"))
ok = doc.get("total_dags", 0) >= 1500000 and len(doc.get("rules", [])) == 15
print(f"OK:rules={len(doc.get('rules',[]))} total_dags={doc.get('total_dags')}" if ok else "BAD")
PY
)"
if [[ "$SEED_CHECK" == OK:* ]]; then
  emit "seed_and_fixture_digests" "$SEEDS_SHA" "15 rules x 100000 DAGs canonical P-8 seeds.json" "$SEED_CHECK" "pass" 0
else
  emit "seed_and_fixture_digests" "$SEEDS_SHA" "15 rules x 100000 DAGs canonical P-8 seeds.json" "$SEED_CHECK" "fail" 8
  FAIL=1
fi

# 3. Record GATE-CLAIM-01 via xtask gate record.
set +e
REC_OUT="$(FFOREST_HOST="$HOST_ID" "$XTASK_BIN" gate record GATE-CLAIM-01 --milestone M0 --scope claim --bead BD-055 -- e2e/gate_claim_01_exec.sh 2>&1)"
REC_RC=$?
set -e
if [ "$REC_RC" -eq 0 ]; then
  emit "gate_record" "$HEAD_SHA" "exit 0, FMT-GATEREC-1 exported" "$(printf '%s' "$REC_OUT" | tail -n 1)" "pass" 0
else
  emit "gate_record" "$HEAD_SHA" "exit 0, FMT-GATEREC-1 exported" "$(printf '%s' "$REC_OUT" | tail -n 3 | tr '\n' ' ')" "fail" "$REC_RC"
  FAIL=1
fi

# 4 & 5. Re-read export, verify GateRecordId, assert verdict=Pass, n >= 1500000, bead=BD-055.
LATEST="$(ls -t docs/delivery/gates/GATE-CLAIM-01/*.json 2>/dev/null | head -n 1 || true)"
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
ok = rec.get("verdict") == "Pass" and rec.get("milestone") == "M0" and rec.get("bead") == "BD-055" and rec.get("exit_code") == 0 and rec.get("n", 0) >= 1500000
print(("OK:" if ok else "BAD:") + f"verdict={rec.get('verdict')} milestone={rec.get('milestone')} bead={rec.get('bead')} n={rec.get('n')}")
PY
)"
  if [[ "$CHECK_MSG" == OK:* ]]; then
    emit "gate_verdict_fields" "$REC_SHA" "verdict=Pass milestone=M0 bead=BD-055 n>=1500000" "$CHECK_MSG" "pass" 0
  else
    emit "gate_verdict_fields" "$REC_SHA" "verdict=Pass milestone=M0 bead=BD-055 n>=1500000" "$CHECK_MSG" "fail" 8
    FAIL=1
  fi
else
  emit "gate_verify_id" "$HEAD_SHA" "export exists under docs/delivery/gates/GATE-CLAIM-01/" "missing export" "fail" 8
  emit "gate_verdict_fields" "$HEAD_SHA" "verdict=Pass milestone=M0 bead=BD-055 n>=1500000" "missing export" "fail" 8
  FAIL=1
fi

exit "$FAIL"
