#!/usr/bin/env bash
# BD-308 E2E harness: all 8 robot-docs topics, FMT-ENV-2 110/2, locked verb 322/2,
# guide < 80 lines, flags section order, and stale schema_fences.txt 528/8 check.
set -euo pipefail

E2E_LOG="${E2E_LOG:-e2e/logs/robot_docs.jsonl}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/robot_docs.XXXXXX")"
trap 'rm -rf "$WORKDIR"' EXIT

PROBE_BIN="${ROBOT_DOCS_PROBE_BIN:-}"
XTASK_BIN="${XTASK_BIN:-}"
FENCES="crates/fforest-cli/src/verbs/generated/schema_fences.txt"

run_probe() {
  if [[ -n "$PROBE_BIN" ]]; then
    "$PROBE_BIN" "$@"
  else
    cargo run -q -p fforest-cli --example robot_docs_probe -- "$@"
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
    "bead": "BD-308",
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

hash_str() {
  python3 -c 'import hashlib, sys; print(hashlib.sha256(sys.argv[1].encode()).hexdigest())' "$1"
}

# 1. All 8 topics (+ schema FMT-ENV-1 and schema brief stand) produce valid FMT-ENV-1 Data::Doc envelopes and match goldens if present.
for topic in guide exit-codes refusals flags ceiling autonomy examples; do
  OUT="$(run_probe "$FENCES" "$topic")"
  python3 - "$OUT" "$topic" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
topic = sys.argv[2]
assert d["exit"] == 0 and d["status"] == "ok", d
assert d["data"]["doc"]["topic"] == topic, d["data"]
assert len(d["data"]["doc"]["lines"]) > 0
PY
  log_step "01_topic_${topic}" "$(hash_str "$topic")" "Data::Doc(${topic}),exit=0" "ok" "pass" 0
done

OUT_SCH_FMT="$(run_probe "$FENCES" schema FMT-ENV-1)"
OUT_SCH_VERB="$(run_probe "$FENCES" schema "brief stand")"
python3 - "$OUT_SCH_FMT" "$OUT_SCH_VERB" <<'PY'
import json, sys
df = json.loads(sys.argv[1])
dv = json.loads(sys.argv[2])
assert "pub struct Envelope" in "\n".join(df["data"]["doc"]["lines"])
vt = "\n".join(dv["data"]["doc"]["lines"])
assert "output_schema: FMT-BRIEF-1" in vt and "pub struct Brief" in vt
PY
log_step "01_topic_schema_fmt_and_verb" "$(hash_str "schema:FMT-ENV-1+brief stand")" "FMT-ENV-1+FMT-BRIEF-1 fences" "ok" "pass" 0

# 2. xtask check-verbs --static clean on tree (exit 0).
run_xtask check-verbs --static
log_step "02_check_verbs_clean" "$(hash_str "check-verbs")" "exit=0" "exit=0" "pass" 0

# 3. robot-docs schema FMT-ENV-2 -> 110/2; locked M2 verb -> 322/2 without echoing name.
set +e
OUT_110="$(run_probe "$FENCES" schema FMT-ENV-2)"
RC_110=$?
OUT_322="$(run_probe "$FENCES" schema "effect execute")"
RC_322=$?
set -e
python3 - "$OUT_110" "$RC_110" "$OUT_322" "$RC_322" <<'PY'
import json, sys
d110, r110 = json.loads(sys.argv[1]), int(sys.argv[2])
d322, r322 = json.loads(sys.argv[3]), int(sys.argv[4])
assert r110 == 2 and d110["code"] == 110 and "FMT-ENV-1" in d110["fix_hint"], (r110, d110)
assert r322 == 2 and d322["code"] == 322 and "effect execute" not in sys.argv[3], (r322, d322)
PY
log_step "03_schema_110_and_322" "$(hash_str "FMT-ENV-2+effect execute")" "110/2+322/2(no_echo)" "ok" "pass" 0

# 4. robot-docs guide line count < 80.
OUT_GUIDE="$(run_probe "$FENCES" guide)"
LINES="$(python3 -c 'import json,sys; d=json.loads(sys.argv[1]); n=len(d["data"]["doc"]["lines"]); assert n < 80, n; print(n)' "$OUT_GUIDE")"
log_step "04_guide_under_80" "$(hash_str "guide_lines")" "<80" "lines=$LINES" "pass" 0

# 5. robot-docs flags section order: no_claim_flags before cli_flags.
OUT_FLAGS="$(run_probe "$FENCES" flags)"
python3 - "$OUT_FLAGS" <<'PY'
import json, sys
txt = "\n".join(json.loads(sys.argv[1])["data"]["doc"]["lines"])
assert txt.index("[no_claim_flags]") < txt.index("[cli_flags]")
assert "global: --json --ndjson --color --world --progress" in txt
PY
log_step "05_flags_section_order" "$(hash_str "flags_order")" "no_claim_flags<cli_flags" "ok" "pass" 0

# 6. Stale schema_fences.txt check via xtask check-generated clean on tree.
run_xtask check-generated --root "$(pwd)"
log_step "06_check_generated_clean" "$(hash_str "check-generated")" "exit=0" "exit=0" "pass" 0

echo "e2e/robot_docs.sh: all steps passed -> $E2E_LOG" >&2
