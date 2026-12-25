#!/usr/bin/env bash
set -euo pipefail

# BD-307 E2E harness: all 10 §29.5 orientation steps.
E2E_LOG="${E2E_LOG:-e2e/logs/orientation.jsonl}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

PROBE_BIN="${ORIENTATION_PROBE_BIN:-}"
run_probe() {
  if [[ -n "$PROBE_BIN" ]]; then
    "$PROBE_BIN" "$@"
  else
    cargo run -q -p fforest-cli --example orientation_probe -- "$@"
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
    "bead": "BD-307",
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

# 1. bare fforest -> exit 0, world.kind unbound
OUT_BARE="$(run_probe bare)"
python3 - "$OUT_BARE" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert d["exit"] == 0 and d["world"]["kind"] == "unbound", d
PY
log_step "bare_fforest" "$(hash_str "bare")" "exit=0,world.kind=unbound" "ok" "pass" 0

# 2. fforest triage --json -> byte-identical to bare fforest
OUT_TRIAGE="$(run_probe triage)"
[[ "$OUT_BARE" == "$OUT_TRIAGE" ]]
log_step "triage_matches_bare" "$(hash_str "triage")" "byte_identical" "equal" "pass" 0

# 3. fforest triage --focus gym --json
OUT_GYM="$(run_probe triage-focus-gym)"
python3 - "$OUT_GYM" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
slices = {s["slice"]: s["state"] for s in d["data"]["triage"]["slices"]}
assert slices == {"ops": "skipped", "authority": "skipped", "gym": "computed", "forecasts": "skipped"}, slices
PY
log_step "triage_focus_gym" "$(hash_str "focus:gym")" "gym=computed,others=skipped" "ok" "pass" 0

# 4. fforest next --count 2
OUT_NEXT="$(run_probe next-count-2)"
python3 - "$OUT_NEXT" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert d["data"] == {} and len(d["next_actions"]) == 2, d
PY
log_step "next_count_2" "$(hash_str "next:2")" "data={},len(next_actions)=2" "ok" "pass" 0

# 5. fforest capabilities --json --cluster world
OUT_CAPS_W="$(run_probe caps-world)"
python3 - "$OUT_CAPS_W" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
verbs = [v["name"] for v in d["data"]["capabilities"]["verbs"]]
assert verbs == ["world list", "world show"], verbs
PY
log_step "capabilities_cluster_world" "$(hash_str "caps:world")" "verbs=[world list,world show]" "ok" "pass" 0

# 6. fforest world list
OUT_WLIST="$(run_probe world-list)"
python3 - "$OUT_WLIST" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
rows = d["data"]["worlds"]
assert len(rows) == 3, rows
by_kind = {r["view"]["kind"]: r for r in rows}
assert by_kind["sim"]["bindable"] is True and by_kind["replay"]["bindable"] is True and by_kind["real"]["bindable"] is False, by_kind
PY
log_step "world_list" "$(hash_str "world_list")" "sim+replay bindable, real non-bindable" "ok" "pass" 0

# 7. domain verb with no world -> 110/2 with fix world list
set +e
OUT_110="$(run_probe domain-unbound-110)"
RC_110=$?
set -e
python3 - "$OUT_110" "$RC_110" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert int(sys.argv[2]) == 2 and d["code"] == "FFOREST-REF-110" and d["fix_verb"] == "world list", (d, sys.argv[2])
PY
log_step "domain_unbound_110" "$(hash_str "unbound:110")" "110/2,fix=world list" "$OUT_110" "pass" "$RC_110"

# 8. deadline-0 fixture -> timeout, triage_slice_timeout warning, triage --focus next_action, exit 4
set +e
OUT_DL0="$(run_probe deadline-0)"
RC_DL0=$?
set -e
python3 - "$OUT_DL0" "$RC_DL0" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert int(sys.argv[2]) == 4 and d["status"] == "degraded" and d["exit"] == 4, (d, sys.argv[2])
slices = {s["slice"]: s["state"] for s in d["data"]["triage"]["slices"]}
assert slices["forecasts"] == "timeout", slices
assert any(w["code"] == "triage_slice_timeout" and "forecasts" in w["message"] for w in d["warnings"]), d["warnings"]
assert any(a["cmd"]["verb"] == "triage" and a["cmd"]["argv"] == ["--focus", "forecasts"] for a in d["next_actions"]), d["next_actions"]
PY
log_step "deadline_0_timeout" "$(hash_str "deadline:0")" "timeout,degraded,exit=4" "ok" "pass" "$RC_DL0"

# 9. locked-name fixture -> 322 listed, locked name absent
OUT_LOCK="$(run_probe caps-locked-322)"
python3 - "$OUT_LOCK" <<'PY'
import json, sys
raw = sys.argv[1]
assert "secret_locked_m2" not in raw, raw
d = json.loads(raw)
refs = {r["code"]: r for r in d["data"]["capabilities"]["refusals"]}
assert "FFOREST-REF-322" in refs and refs["FFOREST-REF-322"]["fix_cmd"] == "fforest capabilities --json", refs
PY
log_step "locked_322_no_leak" "$(hash_str "locked:322")" "322 listed, locked name absent" "ok" "pass" 0

# 10. fforest world show --world sim:<fixture W> -> bound_by: flag
OUT_WSHOW="$(run_probe world-show-flag)"
python3 - "$OUT_WSHOW" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
b = d["data"]["world"]
assert b["bound_by"] == "flag" and b["view"]["kind"] == "sim", b
PY
log_step "world_show_flag" "$(hash_str "world_show:flag")" "bound_by=flag,kind=sim" "ok" "pass" 0

echo "orientation.sh: 10/10 NDJSON steps passed -> $E2E_LOG"
