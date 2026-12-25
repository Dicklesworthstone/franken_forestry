#!/usr/bin/env bash
# BD-309 E2E harness: all 7 doctor --json scenarios + tests/golden/doctor/vocabulary.ndjson match.
set -euo pipefail

E2E_LOG="${E2E_LOG:-e2e/logs/doctor.jsonl}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

mkdir -p target/e2e_work
WORKDIR="$(mktemp -d target/e2e_work/doctor.XXXXXX)"
trap 'rm -rf "$WORKDIR"' EXIT

PROBE_BIN="${DOCTOR_PROBE_BIN:-}"
run_probe() {
  if [[ -n "$PROBE_BIN" ]]; then
    "$PROBE_BIN" "$@"
  else
    cargo run -q -p fforest-cli --example doctor_probe -- "$@"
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
    "bead": "BD-309",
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

GOLDEN="tests/golden/doctor/vocabulary.ndjson"

# 1. Healthy fixture host (sealer separated, M1 separation absent, Real closed).
OUT1="$(run_probe healthy)"
python3 - "$OUT1" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert d["exit"] == 0 and d["status"] == "ok", d
comps = {c["component"]: c for c in d["data"]["doctor"]["components"]}
assert len(comps) == 10
assert comps["sealer"]["state"] == "healthy" and comps["sealer"]["details"] == "separated"
assert comps["separation"]["state"] == "unhealthy" and comps["separation"]["details"] == "absent"
assert comps["real"]["state"] == "healthy" and comps["real"]["details"] == "closed"
assert d["fallbacks_active"] == []
PY
log_step "01_healthy_host" "$(hash_str "healthy")" "10_components,sealer=separated,real=closed" "ok" "pass" 0

# 2. Stopped sealer -> matches golden vocabulary row 0 (sealer unhealthy/absent + KILL-GYM-SEAL).
OUT2="$(run_probe stopped_sealer)"
python3 - "$OUT2" "$GOLDEN" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
vocab = [json.loads(l) for l in open(sys.argv[2], encoding="utf-8") if l.strip()]
row = next(v for v in vocab if v["condition"] == "stopped_sealer")
comp = next(c for c in d["data"]["doctor"]["components"] if c["component"] == row["component"])
assert comp["state"] == row["state"] and comp["details"] == row["details"], (comp, row)
assert [f["kill"] for f in d["fallbacks_active"]] == row["fallbacks_active"], d["fallbacks_active"]
assert d["data"]["doctor"]["recommended_action"] == row["recommended_action"]
PY
log_step "02_stopped_sealer" "$(hash_str "stopped_sealer")" "sealer=unhealthy/absent,KILL-GYM-SEAL" "matched_golden" "pass" 0

# 3. Plant registry edit without regeneration -> matches golden vocabulary row 1 (stale_generated_verbs).
cp registries/verbs.toml "$WORKDIR/verbs_mutated.toml"
printf '\n# planted unsynced edit\n' >> "$WORKDIR/verbs_mutated.toml"
OUT3="$(run_probe stale_verbs "$WORKDIR/verbs_mutated.toml")"
python3 - "$OUT3" "$GOLDEN" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
vocab = [json.loads(l) for l in open(sys.argv[2], encoding="utf-8") if l.strip()]
row = next(v for v in vocab if v["condition"] == "stale_generated_verbs")
comp = next(c for c in d["data"]["doctor"]["components"] if c["component"] == row["component"])
assert comp["state"] == row["state"] and comp["details"] == row["details"], (comp, row)
assert d["data"]["doctor"]["recommended_action"] == row["recommended_action"]
PY
log_step "03_stale_generated_verbs" "$(hash_str "stale_verbs")" "registries=unhealthy/generated_stale" "matched_golden" "pass" 0

# 4. Plant duplicate runtime id -> matches golden vocabulary row 2 (duplicate_runtime).
OUT4="$(run_probe duplicate_runtime)"
python3 - "$OUT4" "$GOLDEN" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
vocab = [json.loads(l) for l in open(sys.argv[2], encoding="utf-8") if l.strip()]
row = next(v for v in vocab if v["condition"] == "duplicate_runtime")
comp = next(c for c in d["data"]["doctor"]["components"] if c["component"] == row["component"])
assert comp["state"] == row["state"] and comp["details"] == row["details"], (comp, row)
assert d["data"]["doctor"]["recommended_action"] == row["recommended_action"]
PY
log_step "04_duplicate_runtime" "$(hash_str "duplicate_runtime")" "pins=unhealthy/second_runtime_id" "matched_golden" "pass" 0

# 5. --component rider -> healthy, details pending (OPEN-SUB-RIDER default).
OUT5="$(run_probe component rider)"
python3 - "$OUT5" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert d["exit"] == 0
comps = d["data"]["doctor"]["components"]
assert len(comps) == 1
assert comps[0]["component"] == "rider"
assert comps[0]["state"] == "healthy"
assert comps[0]["details"] == "pending"
assert comps[0]["since"] is None
PY
log_step "05_component_rider" "$(hash_str "component:rider")" "rider=healthy/pending" "ok" "pass" 0

# 6. --component pinz -> refusal 110/2 with fix doctor --component pins.
set +e
OUT6="$(run_probe component pinz)"
RC6=$?
set -e
python3 - "$OUT6" "$RC6" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
rc = int(sys.argv[2])
assert rc == 2 and d["code"] == 110 and d["exit"] == 2, (rc, d)
assert d["fix_cmd"] == "doctor --component pins", d
PY
log_step "06_component_pinz_110" "$(hash_str "component:pinz")" "110/2,fix=doctor --component pins" "$OUT6" "pass" "$RC6"

# 7. Scratch ledger KILL-GEO-1 InsufficientEvidence assessment -> KILL-GEO-1 fallback listed + vocab NDJSON byte match.
OUT7="$(run_probe kill_geo_1 "$WORKDIR/ledger_geo")"
OUT_VOCAB="$(run_probe vocab_ndjson)"
python3 - "$OUT7" "$OUT_VOCAB" "$GOLDEN" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
fbs = d["fallbacks_active"]
assert any(
    f["kill"] == "KILL-GEO-1"
    and f["reason"] == "fforest-geo frozen: oracle-lane Landbases only (ADR-LB-03)"
    for f in fbs
), fbs
observed_lines = [l.strip() for l in sys.argv[2].splitlines() if l.strip()]
golden_lines = [l.strip() for l in open(sys.argv[3], encoding="utf-8").read().splitlines() if l.strip()]
assert observed_lines == golden_lines, (observed_lines, golden_lines)
PY
log_step "07_kill_geo_1_and_vocab_golden" "$(hash_str "kill_geo_1")" "KILL-GEO-1_fallback+vocab_golden_match" "ok" "pass" 0

echo "e2e/doctor.sh: 7/7 NDJSON steps passed -> $E2E_LOG" >&2
