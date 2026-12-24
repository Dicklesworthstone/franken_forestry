#!/usr/bin/env bash
# §10.9 M1 forecast verbs E2E harness (BD-770 + BD-285).
# Covers all 11 required NDJSON steps:
#   lanes, score_lane_from_lanes_id, monitor_show, investigate_open, investigate_open_again,
#   investigate_show, investigate_open_no_alarm (110/2), investigate_close_agent (330/7),
#   investigate_close_bad_signature (247/7), investigate_close_human ("1/10"),
#   monitor_show_after_rearm (epoch 0 + epoch 1 retained).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

E2E_LOG="${E2E_LOG:-target/e2e/wp08_forecast_m1.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

CARGO_ARGS=(run -q --locked -p fforest-ledger --example forecast_m1_probe --)
if [[ -n "${FFOREST_E2E_TARGET:-}" ]]; then
  CARGO_ARGS=(run -q --locked --target "$FFOREST_E2E_TARGET" -p fforest-ledger --example forecast_m1_probe --)
fi

PASS=1
emit_row() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 -I - "$E2E_LOG" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
log, step, in_sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-770",
    "step": step,
    "input_sha256": in_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}
with open(log, "a", encoding="utf-8") as fh:
    fh.write(json.dumps(row, sort_keys=True, separators=(",", ":")) + "\n")
PY
}

sha_of_str() {
  printf '%s' "$1" | python3 -I -c 'import hashlib,sys; print(hashlib.sha256(sys.stdin.buffer.read()).hexdigest())'
}

run_step() {
  local step="$1" expected="$2" check_py="$3"
  local out="" rc=0
  if [[ -n "${FORECAST_M1_PROBE_BIN:-}" && -x "${FORECAST_M1_PROBE_BIN:-}" ]]; then
    out="$("$FORECAST_M1_PROBE_BIN" "$step" 2>&1)" || rc=$?
  else
    out="$(cargo "${CARGO_ARGS[@]}" "$step" 2>&1)" || rc=$?
  fi
  local in_sha
  in_sha="$(sha_of_str "forecast_m1_probe:$step")"
  local verdict="fail"
  if [[ "$rc" -eq 0 ]]; then
    if python3 -I -c "$check_py" "$out" >/dev/null 2>&1; then
      verdict="pass"
    else
      PASS=0
    fi
  else
    PASS=0
  fi
  emit_row "$step" "$in_sha" "$expected" "$out" "$verdict" "$rc"
}

run_step "lanes" "lane=auction.wa_dnr,n_req=394,n_eff.diagnostic=true" '
import json, sys
d = json.loads(sys.argv[1])
row = d["lanes"][0]
assert row["lane"] == "auction.wa_dnr" and row["n_req"] == 394
assert row["n_eff"]["diagnostic"] is True and row["admission_count_basis"] == "raw_n"
assert row["projected_date"].startswith("projected 2027-05-")
'

run_step "score_lane_from_lanes_id" "committed=true,lane=auction.wa_dnr" '
import json, sys
d = json.loads(sys.argv[1])
assert d["result"]["committed"] is True and d["result"]["lane"] == "auction.wa_dnr"
'

run_step "monitor_show" "total=1,epoch=0" '
import json, sys
d = json.loads(sys.argv[1])
assert d["total"] == 1 and d["paths"][0]["epoch"] == 0
'

run_step "investigate_open" "committed=true" '
import json, sys
d = json.loads(sys.argv[1])
assert d["committed"] is True and d["case"]["state"] == "Open"
'

run_step "investigate_open_again" "byte_identical=true" '
import json, sys
d = json.loads(sys.argv[1])
assert d["byte_identical"] is True
'

run_step "investigate_show" "history_len=2" '
import json, sys
d = json.loads(sys.argv[1])
assert len(d["history"]) == 2
'

run_step "investigate_open_no_alarm" "FFOREST-REF-110,exit=2" '
import json, sys
d = json.loads(sys.argv[1])
assert d["code"] == "FFOREST-REF-110" and d["exit"] == 2
'

run_step "investigate_close_agent" "FFOREST-REF-330,exit=7" '
import json, sys
d = json.loads(sys.argv[1])
assert d["code"] == "FFOREST-REF-330" and d["exit"] == 7
'

run_step "investigate_close_bad_signature" "FFOREST-REF-247,exit=7" '
import json, sys
d = json.loads(sys.argv[1])
assert d["code"] == "FFOREST-REF-247" and d["exit"] == 7
'

run_step "investigate_close_human" "committed=true,h0_prime=1/10" '
import json, sys
d = json.loads(sys.argv[1])
assert d["committed"] is True and d["h0_prime"] == "1/10"
'

run_step "monitor_show_after_rearm" "total=2,epochs=[0,1]" '
import json, sys
d = json.loads(sys.argv[1])
assert d["total"] == 2 and sorted(p["epoch"] for p in d["paths"]) == [0, 1]
'

python3 -I - "$E2E_LOG" <<'PY'
import json, sys
rows = [json.loads(ln) for ln in open(sys.argv[1], encoding="utf-8")]
assert len(rows) == 11, f"expected 11 NDJSON rows, got {len(rows)}"
req = {"ts", "bead", "step", "input_sha256", "expected", "observed", "verdict", "exit_code"}
for r in rows:
    assert set(r.keys()) == req, f"bad keys: {r.keys()}"
    assert r["bead"] == "BD-770"
    assert r["verdict"] == "pass", f"failed step: {r}"
print(f"wp08_forecast_m1.sh: {len(rows)}/11 NDJSON steps passed -> {sys.argv[1]}")
PY

[[ "$PASS" -eq 1 ]]
