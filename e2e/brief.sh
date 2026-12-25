#!/usr/bin/env bash
set -euo pipefail

# BD-310 E2E harness: all 9 §29.8 deterministic brief steps.
E2E_LOG="${E2E_LOG:-e2e/logs/brief.jsonl}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

PROBE_BIN="${BRIEF_PROBE_BIN:-}"
run_probe() {
  if [[ -n "$PROBE_BIN" ]]; then
    "$PROBE_BIN" "$@"
  else
    cargo run -q -p fforest-cli --example brief_probe -- "$@"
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
    "bead": "BD-310",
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

# 1. Run brief stand 20 times -> byte-identical output
BASE_OUT="$(SOURCE_DATE_EPOCH=1767225600 run_probe stand-small)"
for _ in $(seq 1 19); do
  NEXT_OUT="$(SOURCE_DATE_EPOCH=1767225600 run_probe stand-small)"
  [[ "$NEXT_OUT" == "$BASE_OUT" ]]
done
log_step "determinism_20_runs" "$(hash_str "$BASE_OUT")" "20/20 identical" "20/20 identical" "pass" 0

# 2. Overflow fixture at --budget-bytes 4096 -> omitted + pagination.truncated
OUT_OVF="$(run_probe stand-overflow)"
python3 - "$OUT_OVF" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert d["pagination"]["truncated"] is True, d["pagination"]
assert d["pagination"]["bytes_used"] <= 4096, d["pagination"]
assert len(d["data"]["brief"]["omitted"]) == 1 and d["data"]["brief"]["omitted"][0]["name"] == "claims", d["data"]["brief"]["omitted"]
PY
log_step "overflow_4096" "$(hash_str "$OUT_OVF")" "truncated=true,omitted=[claims]" "ok" "pass" 0

# 3. --since <base-digest> -> BriefDelta
OUT_DELTA="$(run_probe since-delta)"
python3 - "$OUT_DELTA" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
bd = d["data"]["brief_delta"]
assert len(bd["sections"][0]["added"]) == 1, bd
PY
log_step "since_delta" "$(hash_str "$OUT_DELTA")" "data=brief_delta" "ok" "pass" 0

# 4. --since unknown digest -> full brief + warning, exit 0
OUT_UNK="$(run_probe since-unknown)"
python3 - "$OUT_UNK" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert "brief" in d["data"] and d["exit"] == 0, d
assert any(w["code"] == "brief_base_unavailable" for w in d["warnings"]), d["warnings"]
PY
log_step "since_unknown" "$(hash_str "$OUT_UNK")" "full_brief+warning,exit=0" "ok" "pass" 0

# 5. --since revoked base -> full brief + warning, no revoked item
OUT_REV="$(run_probe since-revoked)"
python3 - "$OUT_REV" <<'PY'
import json, sys
raw = sys.argv[1]
assert "REVOKED-SECRET-TOKEN" not in raw, raw
d = json.loads(raw)
assert "brief" in d["data"] and any(w["code"] == "brief_base_unavailable" for w in d["warnings"]), d
PY
log_step "since_revoked" "$(hash_str "$OUT_REV")" "full_brief+warning,no_revoked" "ok" "pass" 0

# 6. --budget-tokens 1000 -> 110/2 with fix_hint naming --budget-bytes
set +e
OUT_TOK="$(run_probe budget-tokens-110)"
RC_TOK=$?
set -e
python3 - "$OUT_TOK" "$RC_TOK" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert int(sys.argv[2]) == 2 and d["code"] == "FFOREST-REF-110" and "--budget-bytes" in d["fix_hint"], (d, sys.argv[2])
PY
log_step "budget_tokens_110" "$(hash_str "$OUT_TOK")" "110/2,--budget-bytes hint" "$OUT_TOK" "pass" "$RC_TOK"

# 7. brief stand with wrong-kind id -> 110/2 naming both kinds, fix_cmd null
set +e
OUT_WK="$(run_probe wrong-kind-110)"
RC_WK=$?
set -e
python3 - "$OUT_WK" "$RC_WK" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert int(sys.argv[2]) == 2 and d["code"] == "FFOREST-REF-110" and "ClaimId" in d["what"] and "StandId" in d["what"] and d["fix_cmd"] is None, (d, sys.argv[2])
PY
log_step "wrong_kind_110" "$(hash_str "$OUT_WK")" "110/2,ClaimId+StandId,fix_cmd=null" "$OUT_WK" "pass" "$RC_WK"

# 8. brief company at M1 -> 322/2
set +e
OUT_CO="$(run_probe brief-company-322)"
RC_CO=$?
set -e
python3 - "$OUT_CO" "$RC_CO" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert int(sys.argv[2]) == 2 and d["code"] == "FFOREST-REF-322" and d["fix_verb"] == "capabilities", (d, sys.argv[2])
PY
log_step "brief_company_322" "$(hash_str "$OUT_CO")" "322/2,fix=capabilities" "$OUT_CO" "pass" "$RC_CO"

# 9. All six leaves validate against FMT-ENV-1 + unproduced Ref notice on portfolio & sale
OUT_SIX="$(run_probe all-six-leaves)"
python3 - "$OUT_SIX" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
assert d["ok"] is True and d["validated"] == 6, d
PY
log_step "all_six_leaves" "$(hash_str "$OUT_SIX")" "6/6 FMT-ENV-1 valid" "$OUT_SIX" "pass" 0

echo "brief.sh: 9/9 NDJSON steps passed -> $E2E_LOG"
