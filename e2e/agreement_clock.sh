#!/usr/bin/env bash
# BD-623 E2E: §40.8 data-agreement clock and schedule risk in `xtask schedule`.
# Runs against a scratch repository copy with a fixture registries/schedule.toml
# (never mutating the committed owner-set registries/schedule.toml).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${FFOREST_E2E_LOG:-$ROOT/e2e/logs/agreement_clock.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

XTASK_BIN=""
for cand in "$ROOT/target/debug/xtask" "$ROOT/.rch-target/debug/xtask"; do
  if [[ -x "$cand" ]]; then
    XTASK_BIN="$cand"
    break
  fi
done
if [[ -z "$XTASK_BIN" ]]; then
  cargo build -j 2 --locked -p xtask --manifest-path "$ROOT/Cargo.toml"
  XTASK_BIN="$ROOT/target/debug/xtask"
fi

TMP="$(mktemp -d "${TMPDIR:-/tmp}/ff_bd623_e2e.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

SCRATCH="$TMP/repo"
mkdir -p "$SCRATCH/registries" "$SCRATCH/.beads"

git -C "$SCRATCH" init -q -b main
git -C "$SCRATCH" config user.email "e2e@franken-forestry.invalid"
git -C "$SCRATCH" config user.name "FF E2E"

cat > "$SCRATCH/registries/schedule.toml" <<'TOML'
seed = 20261204
runs = 500
rework_q = "0/1"
default_p50 = 3
default_p90 = 5
[caps]
agent = 2
owner = 1
specialist = 1
TOML

cat > "$SCRATCH/.beads/issues.jsonl" <<'JSONL'
{"id":"ff-t-1","external_ref":"BD-330","status":"open","issue_type":"task","created_at":"2026-12-01T00:00:00Z","updated_at":"2026-12-01T00:00:00Z","labels":["p50:3","p90:5"],"dependencies":[]}
{"id":"ff-t-2","external_ref":"BD-621","status":"open","issue_type":"task","created_at":"2026-12-01T00:00:00Z","updated_at":"2026-12-01T00:00:00Z","labels":["p50:3","p90:5"],"dependencies":[]}
JSONL

# Empty partners.toml (OPEN-PARTNER-1 default)
: > "$SCRATCH/registries/partners.toml"

git -C "$SCRATCH" add -A
GIT_AUTHOR_DATE="2026-12-01T00:00:00Z" GIT_COMMITTER_DATE="2026-12-01T00:00:00Z" \
  git -C "$SCRATCH" commit -q -m "fixture root"

sha_file() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

emit() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 -I - "$LOG" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
path, step, sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-623",
    "step": step,
    "input_sha256": sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}
with open(path, "a", encoding="utf-8") as f:
    f.write(json.dumps(row, sort_keys=True) + "\n")
PY
}

FAIL=0
AS_OF="2027-04-15"

# Step 1: Zero-row register: exit 0 and the zero-row line.
SHA1="$(sha_file "$SCRATCH/registries/partners.toml")"
set +e
OUT1="$("$XTASK_BIN" schedule --root "$SCRATCH" --as-of "$AS_OF" 2>&1)"
RC1=$?
set -e
NEEDLE1="agreements: 0 sought (OPEN-PARTNER-1 default: public data only; registries/partners.toml live with no ratified row)"
if [[ $RC1 -eq 0 && "$OUT1" == *"$NEEDLE1"* ]]; then
  emit "zero_row_register" "$SHA1" "exit=0 + zero-row line" "exit=$RC1 zero-row line present" "pass" "$RC1"
else
  emit "zero_row_register" "$SHA1" "exit=0 + zero-row line" "exit=$RC1 $OUT1" "fail" "$RC1"
  FAIL=1
fi

# Step 2 & 3: Three fixture rows (on time, late, ratified) + late row dependent positive P90 shift.
cat > "$SCRATCH/registries/partners.toml" <<'TOML'
[[partner]]
id = "p-ontime"
data_scope = "synthetic on-time"
terms = "0000000000000000000000000000000000000000000000000000000000000001"
licence_tier = "T3"
labels = ["Internal"]
worlds = ["Shadow"]
retention = "30d"
erasure = "delete"
expires = "2028-12-31"
real_source_data = true
real_outcome_claim = false
real_action = false
granted = []
requested = "2027-03-01"
lead_time_days = [30, 90]
dependents = ["BD-330"]
ratified = false

[[partner]]
id = "p-late"
data_scope = "synthetic late"
terms = "0000000000000000000000000000000000000000000000000000000000000002"
licence_tier = "T3"
labels = ["Internal"]
worlds = ["Shadow"]
retention = "30d"
erasure = "delete"
expires = "2028-12-31"
real_source_data = true
real_outcome_claim = false
real_action = false
granted = []
requested = "2026-12-01"
lead_time_days = [30, 120]
dependents = ["BD-621"]
ratified = false

[[partner]]
id = "p-ratified"
data_scope = "synthetic ratified"
terms = "0000000000000000000000000000000000000000000000000000000000000003"
licence_tier = "T3"
labels = ["Internal"]
worlds = ["Shadow"]
retention = "30d"
erasure = "delete"
expires = "2028-12-31"
real_source_data = true
real_outcome_claim = false
real_action = false
granted = ["RealSourceData"]
requested = "2026-11-01"
lead_time_days = [15, 60]
dependents = ["BD-621"]
ratified = true
TOML

SHA2="$(sha_file "$SCRATCH/registries/partners.toml")"
set +e
JSON2="$("$XTASK_BIN" schedule --root "$SCRATCH" --as-of "$AS_OF" --json 2>&1)"
RC2=$?
set -e
CHECK2="$(python3 -I - "$JSON2" <<'PY'
import json, sys
try:
    d = json.loads(sys.argv[1])
except Exception as e:
    print(f"ERR:bad_json:{e}")
    sys.exit(0)
ags = d.get("agreements", [])
ids = [a["id"] for a in ags]
dues = {a["id"]: a["due"] for a in ags}
flags = {a["id"]: (a["ratified"], a["late"]) for a in ags}
ok_rows = (
    ids == ["p-ratified", "p-late", "p-ontime"]
    and dues == {"p-ratified": "2026-12-31", "p-late": "2027-03-31", "p-ontime": "2027-05-30"}
    and flags == {"p-ratified": (True, False), "p-late": (False, True), "p-ontime": (False, False)}
)
late_row = next((a for a in ags if a["id"] == "p-late"), None)
shifts = late_row.get("p90_shift_days", []) if late_row else []
shift_val = next((s["shift_days"] for s in shifts if s["id"] == "BD-621"), 0)
print(f"ROWS={ok_rows} SHIFT={shift_val}")
PY
)"
if [[ $RC2 -eq 0 && "$CHECK2" == *"ROWS=True"* ]]; then
  emit "three_rows_due_and_flags" "$SHA2" "3 rows sorted by due with exact dates and flags" "$CHECK2" "pass" "$RC2"
else
  emit "three_rows_due_and_flags" "$SHA2" "3 rows sorted by due with exact dates and flags" "exit=$RC2 $CHECK2" "fail" "$RC2"
  FAIL=1
fi

SHIFT_NUM="$(printf '%s' "$CHECK2" | sed -n 's/.*SHIFT=\([-0-9]*\).*/\1/p')"
if [[ $RC2 -eq 0 && -n "$SHIFT_NUM" && "$SHIFT_NUM" -gt 0 ]]; then
  emit "late_dependent_positive_p90_shift" "$SHA2" "BD-621 shift_days > 0" "shift_days=$SHIFT_NUM" "pass" "$RC2"
else
  emit "late_dependent_positive_p90_shift" "$SHA2" "BD-621 shift_days > 0" "exit=$RC2 $CHECK2" "fail" "$RC2"
  FAIL=1
fi

# Step 5 (before mutating partners.toml): JSON report byte-identical across two runs with same seed and as-of.
set +e
JSON2B="$("$XTASK_BIN" schedule --root "$SCRATCH" --as-of "$AS_OF" --json 2>&1)"
RC2B=$?
set -e
if [[ $RC2 -eq 0 && $RC2B -eq 0 && "$JSON2" == "$JSON2B" ]]; then
  emit "json_byte_identical_two_runs" "$SHA2" "identical bytes across two runs" "bytes equal (${#JSON2} chars)" "pass" "$RC2B"
else
  emit "json_byte_identical_two_runs" "$SHA2" "identical bytes across two runs" "rc=$RC2/$RC2B len=${#JSON2}/${#JSON2B}" "fail" "$RC2B"
  FAIL=1
fi

# Step 4: Ratifying the late row removes its shift.
python3 -I - "$SCRATCH/registries/partners.toml" <<'PY'
import sys
p = sys.argv[1]
txt = open(p, encoding="utf-8").read()
old = 'id = "p-late"\n'
idx = txt.index(old)
end = txt.index('[[partner]]', idx + len(old))
block = txt[idx:end].replace('granted = []', 'granted = ["RealSourceData"]').replace('ratified = false', 'ratified = true')
open(p, "w", encoding="utf-8").write(txt[:idx] + block + txt[end:])
PY

SHA4="$(sha_file "$SCRATCH/registries/partners.toml")"
set +e
JSON4="$("$XTASK_BIN" schedule --root "$SCRATCH" --as-of "$AS_OF" --json 2>&1)"
RC4=$?
set -e
CHECK4="$(python3 -I - "$JSON4" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
late_row = next(a for a in d["agreements"] if a["id"] == "p-late")
print(f"RATIFIED={late_row['ratified']} LATE={late_row['late']} SHIFTS={len(late_row['p90_shift_days'])} LATE_LIST={len(d['late_agreements'])}")
PY
)"
if [[ $RC4 -eq 0 && "$CHECK4" == "RATIFIED=True LATE=False SHIFTS=0 LATE_LIST=0" ]]; then
  emit "ratifying_late_row_removes_shift" "$SHA4" "RATIFIED=True LATE=False SHIFTS=0 LATE_LIST=0" "$CHECK4" "pass" "$RC4"
else
  emit "ratifying_late_row_removes_shift" "$SHA4" "RATIFIED=True LATE=False SHIFTS=0 LATE_LIST=0" "exit=$RC4 $CHECK4" "fail" "$RC4"
  FAIL=1
fi

cat "$LOG"
exit "$FAIL"
