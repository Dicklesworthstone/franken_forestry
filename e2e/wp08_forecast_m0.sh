#!/usr/bin/env bash
# BD-289 E2E harness: M0 FMT-BOOTCHAIN-1 import + live fforest forecast * verbs.
# Leaf steps run through the compiled `fforest` bin; owner study_commit & import steps run through
# `forecast_m0_probe`. Emits structured NDJSON with exact fields:
#   ts, bead ("BD-289"), step, input_sha256, expected, observed, verdict, exit_code
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
E2E_LOG="${E2E_LOG:-$ROOT/target/e2e/wp08_forecast_m0.ndjson}"
WORK_DIR="$ROOT/target/e2e/work_wp08_forecast_m0_$$"
mkdir -p "$(dirname "$E2E_LOG")" "$WORK_DIR"
: > "$E2E_LOG"

cleanup() {
  rm -rf "$WORK_DIR"
}
trap cleanup EXIT

FFOREST_BIN="${FFOREST_BIN:-$ROOT/target/debug/fforest}"
PROBE_BIN="${PROBE_BIN:-$ROOT/target/debug/examples/forecast_m0_probe}"

if [[ ! -x "$FFOREST_BIN" ]]; then
  cargo build -j 2 --locked -p fforest-cli --bin fforest >/dev/null
fi
if [[ ! -x "$PROBE_BIN" ]]; then
  cargo build -j 2 --locked -p fforest-ledger --example forecast_m0_probe >/dev/null
fi

sha256_str() {
  python3 -c 'import hashlib,sys; print(hashlib.sha256(sys.argv[1].encode()).hexdigest())' "$1"
}

head_at() {
  if [[ -d "$WORK_DIR/store/ledger" ]]; then
    "$PROBE_BIN" inspect "$WORK_DIR" | python3 -c 'import json,sys; print(json.dumps(json.load(sys.stdin)["head"]))'
  else
    echo null
  fi
}

log_step() {
  local step="$1" inp="$2" exp="$3" obs="$4" verdict="$5" code="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  python3 - "$E2E_LOG" "$ts" "$step" "$inp" "$exp" "$obs" "$verdict" "$code" "$before" "$(head_at)" <<'PY'
import json, sys
path, ts, step, inp, exp, obs, verdict, code, before, after = sys.argv[1:]
row = {
    "ts": ts,
    "before": json.loads(before),
    "after": json.loads(after),
    "bead": "BD-289",
    "step": step,
    "input_sha256": inp,
    "expected": exp,
    "observed": obs,
    "verdict": verdict,
    "exit_code": int(code),
}
with open(path, "a", encoding="utf-8") as fh:
    fh.write(json.dumps(row, sort_keys=True) + "\n")
PY
}

FAIL=0
run_probe() {
  local step="$1" exp_code="$2" exp_substr="$3"
  local out rc=0 before
  before="$(head_at)"
  out="$("$PROBE_BIN" "$step" "$WORK_DIR" 2>&1)" || rc=$?
  local verdict="pass"
  if [[ "$rc" -ne "$exp_code" ]] || [[ "$out" != *"$exp_substr"* ]]; then
    verdict="fail"
    FAIL=1
  fi
  log_step "$step" "$(sha256_str "$step")" "exit=$exp_code contains=$exp_substr" "$out" "$verdict" "$rc"
}

run_cli() {
  local step="$1" exp_code="$2" exp_substr="$3"
  shift 3
  local out rc=0 before
  before="$(head_at)"
  out="$("$FFOREST_BIN" "$@" 2>&1)" || rc=$?
  local verdict="pass"
  if [[ "$rc" -ne "$exp_code" ]] || [[ "$out" != *"$exp_substr"* ]]; then
    verdict="fail"
    FAIL=1
  fi
  log_step "$step" "$(sha256_str "$*")" "exit=$exp_code contains=$exp_substr" "$out" "$verdict" "$rc"
  LAST_OUT="$out"
}

Q_JSON="$("$PROBE_BIN" print_questions "$WORK_DIR")"
Q_TTPT="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["ttpt"])' "$Q_JSON")"
Q_PPI="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["ppi"])' "$Q_JSON")"
Q_AUC="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["auction"])' "$Q_JSON")"
Q_UNR="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["unrostered"])' "$Q_JSON")"
CLOCK_EARLY="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["clock_early_us"])' "$Q_JSON")"
CLOCK_LATE="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["clock_late_us"])' "$Q_JSON")"
NOW_DUE="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["now_due_us"])' "$Q_JSON")"

export FFOREST_STORE="$WORK_DIR/store"
export FFOREST_STORAGE_EVIDENCE="eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
export FFOREST_PRINCIPAL="agent:e2e:test:1:sess-bd289"
export FFOREST_LEDGER_CLOCK_US="$CLOCK_EARLY"

# Owner & bootstrap import steps (via forecast_m0_probe)
run_probe "study_commit" 0 '"purpose":"Calibration"'
run_probe "import_golden" 0 '"imported_count":4'
run_probe "neg_seq_gap" 8 '"code":"FFOREST-REF-218"'
run_probe "neg_broken_prev" 8 '"code":"FFOREST-REF-218"'
run_probe "neg_edited_line" 8 '"code":"FFOREST-REF-218"'
run_probe "neg_bad_token" 8 '"code":"FFOREST-REF-218"'
run_probe "late_receipt" 0 '"code":"FFOREST-REF-225"'
run_probe "info_unsnapshotted" 0 '"code":"FFOREST-REF-225"'

INPUTS="$("$PROBE_BIN" stage_inputs "$WORK_DIR")"
export FFOREST_INFO_SET
FFOREST_INFO_SET="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["info"])' "$INPUTS")"
python3 -I "$ROOT/e2e/forecast_inputs.py" "$FFOREST_BIN" "$PROBE_BIN" "$WORK_DIR" "$E2E_LOG" "$INPUTS" "$Q_JSON"

# Live CLI leaf steps through the compiled `fforest` binary
run_cli "register_ttpt" 0 '"lane":"ttpt.pine_saw"' \
  forecast register --question "$Q_TTPT" --dist '{"Closed":{"Normal":{"mu":32,"sd":2}}}' \
  --rule strict --baseline persistence --world real:public --json

run_cli "register_ppi" 0 '"lane":"ppi.wpu0811"' \
  forecast register --question "$Q_PPI" --dist '{"Closed":{"Normal":{"mu":210,"sd":5}}}' \
  --rule strict --baseline seasonal --world real:public --json

run_cli "register_no_study" 3 '"code":"FFOREST-REF-221"' \
  forecast register --question "$Q_UNR" --dist '{"Closed":{"Normal":{"mu":10,"sd":1}}}' \
  --rule strict --baseline persistence --world real:public --json

run_cli "register_auction_live" 3 '"code":"FFOREST-REF-239"' \
  forecast register --question "$Q_AUC" --dist '{"Closed":{"Normal":{"mu":1.1,"sd":0.2}}}' \
  --rule availability --baseline persistence --world real:public --json

run_cli "register_bare_number" 3 '"code":"FFOREST-REF-239"' \
  forecast register --question "$Q_TTPT" --dist '42' \
  --rule strict --baseline persistence --world real:public --json

FFOREST_LEDGER_CLOCK_US="$CLOCK_LATE" \
  run_cli "register_late" 3 '"code":"FFOREST-REF-222"' \
  forecast register --question "$Q_TTPT" --dist '{"Closed":{"Normal":{"mu":32,"sd":2}}}' \
  --rule strict --baseline persistence --world real:public --json

run_cli "due" 0 '"expected_available":' \
  forecast due --now "$NOW_DUE" --world real:public --json

# Stage mirrored outcome snapshot, dry-run resolve for confirm_digest, then commit resolve
"$PROBE_BIN" stage_resolve_snapshot "$WORK_DIR" >/dev/null
DRY_OUT="$("$FFOREST_BIN" forecast resolve --question "$Q_TTPT" --dry-run --world real:public --json)"
CONFIRM="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["confirm_digest"])' "$DRY_OUT")"
run_cli "resolve_fixture" 0 '"dry_run":false' \
  forecast resolve --question "$Q_TTPT" --confirm "$CONFIRM" --world real:public --json

run_cli "ledger" 0 '"records":[' \
  forecast ledger --world real:public --json

if [[ "$FAIL" -ne 0 ]]; then
  echo "wp08_forecast_m0: FAILED (see $E2E_LOG)" >&2
  exit 1
fi
python3 -I - "$E2E_LOG" <<'PY_END'
import json, sys
from pathlib import Path

path = Path(sys.argv[1])
rows = [json.loads(line) for line in path.read_text().splitlines()]
total = 17 + 50
if len(rows) != total or len({row["step"] for row in rows}) != total:
    raise SystemExit(f"expected {total} distinct checks, got {len(rows)} rows")
for row in rows:
    # 270 records a revision while preserving the original scored snapshot.
    if row["step"] == "backfill_stored":
        valid = (row["exit_code"] == 6
                 and row["observed"] == ["FFOREST-REF-270", [[2, 1], [3, 1]]]
                 and row["before"] != row["after"])
    else:
        valid = not row["exit_code"] or row["before"] == row["after"]
    if row["verdict"] != "pass" or not valid:
        raise SystemExit(f"failed step {row['step']}")
    row["denominator"] = total
path.write_text("".join(json.dumps(row, sort_keys=True) + "\n" for row in rows))
PY_END
echo "wp08_forecast_m0: ALL STEPS PASSED ($E2E_LOG)"
