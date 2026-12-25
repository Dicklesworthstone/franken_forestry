#!/usr/bin/env bash
# BD-315 E2E harness: all 8 claim_ceiling.toml + G-CEIL-1 (492/3) + robot-docs ceiling steps.
set -euo pipefail

E2E_LOG="${E2E_LOG:-e2e/logs/claim_ceiling.jsonl}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/claim_ceiling.XXXXXX")"
trap 'rm -rf "$WORKDIR"' EXIT

PROBE_BIN="${CLAIM_CEILING_PROBE_BIN:-}"
XTASK_BIN="${XTASK_BIN:-}"
CEIL="registries/claim_ceiling.toml"

run_probe() {
  if [[ -n "$PROBE_BIN" ]]; then
    "$PROBE_BIN" "$@"
  else
    cargo run -q -p fforest-cli --example claim_ceiling_probe -- "$@"
  fi
}

run_xtask() {
  if [[ -n "$XTASK_BIN" ]]; then
    "$XTASK_BIN" "$@"
  else
    cargo run -q -p xtask -- "$@"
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
    "bead": "BD-315",
    "step": step,
    "input_sha256": input_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(exit_code),
}
line = json.dumps(row, sort_keys=True, separators=(",", ":"))
print(line)
with open(log_path, "a", encoding="utf-8") as f:
    f.write(line + "\n")
PY
}

sha_inputs() {
  python3 -c 'import hashlib,sys; h=hashlib.sha256(); [h.update(open(p,"rb").read()) for p in sys.argv[1:]]; print(h.hexdigest())' "$@"
}

BASE_SHA="$(sha_inputs planning/plan_parts/P7_lead.md "$CEIL")"

# 1. check-generated clean -> exit 0
run_xtask check-generated --root "$(pwd)"
log_step "01_check_generated_clean" "$BASE_SHA" "exit=0" "exit=0" "pass" 0

# 2. Plant a hand edit in scratch copy -> check-generated fails exit 8 (528)
mkdir -p "$WORKDIR/scratch/planning/plan_parts" "$WORKDIR/scratch/registries"
cp planning/plan_parts/P7_lead.md "$WORKDIR/scratch/planning/plan_parts/P7_lead.md"
python3 - "$CEIL" "$WORKDIR/scratch/registries/claim_ceiling.toml" <<'PY'
import pathlib, sys
src = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
pathlib.Path(sys.argv[2]).write_text(src.replace('decision = "Denied"', 'decision = "Allowed"', 1), encoding="utf-8")
PY
set +e
OUT2="$(run_xtask check-generated --root "$WORKDIR/scratch" --claim-ceiling-only 2>&1)"
RC2=$?
set -e
if [[ "$RC2" -ne 8 ]]; then
  log_step "02_hand_edit_fails_528" "$BASE_SHA" "exit=8" "rc=$RC2,$OUT2" "fail" "$RC2"
  exit 8
fi
log_step "02_hand_edit_fails_528" "$BASE_SHA" "exit=8,528" "rc=8" "pass" 8

# 3. Allowed case -> exit 0
OUT3="$(run_probe "$CEIL" allowed)"
python3 -c 'import json,sys; d=json.loads(sys.argv[1]); assert d["verdict"]=="allowed" and d["exit"]==0' "$OUT3"
log_step "03_allowed_passes" "$BASE_SHA" "allowed,exit=0" "$OUT3" "pass" 0

# 4..7. Refusal 492/3 cases (missing_row, missing_gate, wrong_scope, nipf_headroom)
for case_name in missing_row missing_gate wrong_scope nipf_headroom; do
  set +e
  OUT="$(run_probe "$CEIL" "$case_name")"
  RC=$?
  set -e
  python3 - "$OUT" "$RC" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
rc = int(sys.argv[2])
assert rc == 3 and d["code"] == 492 and d["exit"] == 3, (rc, d)
assert d["fix_cmd"] == "robot-docs ceiling", d
assert d["docs"] == "robot-docs#FFOREST-REF-492", d
PY
  log_step "04_${case_name}_492" "$BASE_SHA" "492/3,fix=robot-docs ceiling" "$OUT" "pass" "$RC"
done

# 8. robot-docs ceiling over real generated registries/claim_ceiling.toml
OUT8="$(run_probe "$CEIL" robot_docs_ceiling M1)"
python3 - "$OUT8" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert d["exit"] == 0 and d["data"]["doc"]["topic"] == "ceiling"
txt = "\n".join(d["data"]["doc"]["lines"])
assert "policy-beats-slate" in txt and "robust-class-headroom" in txt
assert "lifts_at=M2" in txt
PY
log_step "08_robot_docs_ceiling_generated" "$BASE_SHA" "lists_rows+lifting_milestone" "ok" "pass" 0

echo "e2e/claim_ceiling.sh: 8/8 NDJSON steps passed -> $E2E_LOG" >&2
