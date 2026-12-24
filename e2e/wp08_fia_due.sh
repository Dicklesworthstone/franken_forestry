#!/usr/bin/env bash
set -euo pipefail

# BD-560 E2E harness: cross-workspace ingest freeze/promote -> main BD-880 import ->
# atomic candidate+reference registration -> planted negatives -> first-publication matching.
E2E_LOG="${E2E_LOG:-target/e2e/wp08_fia_due.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

mkdir -p target/e2e_work
WORKDIR="$(mktemp -d target/e2e_work/wp08_fia_due.XXXXXX)"
trap 'rm -rf "$WORKDIR"' EXIT

INGEST_BIN="${FIA_ROSTER_PROBE_BIN:-}"
MAIN_BIN="${FIA_DUE_PROBE_BIN:-}"

run_ingest() {
  if [[ -n "$INGEST_BIN" ]]; then
    "$INGEST_BIN" "$@"
  else
    cargo run -q --manifest-path ingest/Cargo.toml -p fforest-ingest --example fia_roster_probe -- "$@"
  fi
}

run_main() {
  if [[ -n "$MAIN_BIN" ]]; then
    "$MAIN_BIN" "$@"
  else
    cargo run -q -p fforest-ledger --example fia_due_probe -- "$@"
  fi
}

log_step() {
  local step="$1"
  local input_sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local exit_code="$6"
  python3 - "$E2E_LOG" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$exit_code" <<'PY'
import json, sys, time
log_path, step, input_sha, expected, observed, verdict, exit_code = sys.argv[1:]
row = {
    "ts": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    "bead": "BD-560",
    "step": step,
    "input_sha256": input_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(exit_code),
}
with open(log_path, "a", encoding="utf-8") as f:
    f.write(json.dumps(row, sort_keys=True, separators=(",", ":")) + "\n")
PY
}

hash_str() {
  python3 -c 'import hashlib, sys; print(hashlib.sha256(sys.argv[1].encode()).hexdigest())' "$1"
}

# 1. Freeze the fixture roster in ingest.
OUT_FREEZE="$(run_ingest freeze "$WORKDIR")"
ROSTER_ID="$(python3 -c 'import json,sys; d=json.loads(sys.argv[1]); assert d["row_count"]==3 and d["qualifies"] is True; print(d["snapshot_id"])' "$OUT_FREEZE")"
log_step "freeze_roster" "$(hash_str "freeze:$ROSTER_ID")" "row_count=3,qualifies=true" "$OUT_FREEZE" "pass" 0

# 2. Promote roster + rotation pin via mirror role (and check agent 330 refusal).
OUT_PROMOTE="$(run_ingest promote "$WORKDIR")"
ROT_ID="$(python3 -c 'import json,sys; d=json.loads(sys.argv[1]); assert d["roster_id"]==sys.argv[2] and d["agent_refused"]==330; print(d["rotation_id"])' "$OUT_PROMOTE" "$ROSTER_ID")"
log_step "promote_mirror_role" "$(hash_str "promote:$ROSTER_ID:$ROT_ID")" "agent_refused=330,promoted=2" "$OUT_PROMOTE" "pass" 0

# 3. Import promoted snapshots into main via BD-880 and check SnapshotId.
OUT_IMPORT="$(run_main import "$WORKDIR" "$ROSTER_ID" "$ROT_ID")"
python3 - "$OUT_IMPORT" "$ROSTER_ID" "$ROT_ID" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert d["roster_id"] == sys.argv[2], d
assert d["rotation_id"] == sys.argv[3], d
assert d["witnessed"] is True, d
PY
log_step "import_bd880" "$(hash_str "import:$ROSTER_ID:$ROT_ID")" "snapshot_id_match,witnessed=true" "$OUT_IMPORT" "pass" 0

# 4. Register candidate Bernoulli p + reference p=1/2 in one tx on one witness; verify counts-only receipt.
OUT_REG="$(run_main register "$WORKDIR" "$ROSTER_ID" "$ROT_ID")"
python3 - "$OUT_REG" "$ROSTER_ID" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert sorted(d.keys()) == ["candidates", "references", "refused", "roster", "roster_rows", "witness"], d
assert d["roster"] == sys.argv[2], d
assert d["roster_rows"] == 3 and d["candidates"] == 3 and d["references"] == 3, d
assert d["refused"] == {}, d
PY
log_step "register_fia_due" "$(hash_str "register:$ROSTER_ID")" "counts_only_receipt:3/3/3" "$OUT_REG" "pass" 0

# 5. Plant wrong-state (258), wrong-rotation (258), empty-roster (Pending), and late-witness (222/3).
OUT_NEG_ING="$(run_ingest planted_negatives "$WORKDIR")"
OUT_NEG_MAIN="$(run_main planted_late_witness "$WORKDIR" "$ROSTER_ID" "$ROT_ID")"
python3 - "$OUT_NEG_ING" "$OUT_NEG_MAIN" <<'PY'
import json, sys
di = json.loads(sys.argv[1])
dm = json.loads(sys.argv[2])
assert di == {"wrong_state": 258, "wrong_rotation": 258, "empty_roster": "Pending"}, di
assert dm["late_witness_code"] == 222 and dm["late_witness_exit"] == 3, dm
assert dm["outside_roster_code"] == 110 and dm["outside_roster_exit"] == 2, dm
PY
log_step "planted_negatives" "$(hash_str "planted:$ROSTER_ID")" "258/258/Pending/222/110" "$OUT_NEG_ING;$OUT_NEG_MAIN" "pass" 0

# 6. Publish fixture target frame outcomes in ingest, import via BD-880, and match to Resolution { kind: First }.
OUT_PUB="$(run_ingest publish_outcomes "$WORKDIR")"
OUTCOME_ID="$(python3 -c 'import json,sys; d=json.loads(sys.argv[1]); assert d["row_count"]==3; print(d["outcome_id"])' "$OUT_PUB")"
OUT_MATCH="$(run_main match "$WORKDIR" "$ROSTER_ID" "$ROT_ID" "$OUTCOME_ID")"
python3 - "$OUT_MATCH" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert d["resolved"] == 1 and d["unresolved"] == 2, d
assert d["kind"] == "First", d
PY
log_step "publish_and_match" "$(hash_str "match:$OUTCOME_ID")" "resolved=1,unresolved=2,kind=First" "$OUT_MATCH" "pass" 0

echo "wp08_fia_due.sh: 6/6 NDJSON steps passed -> $E2E_LOG"
