#!/usr/bin/env bash
# BD-047 e2e: §7.4 AbsenceClass A0-A4, FMT-SURVEYLIK-1, NL-11, G-ABS (122),
# 200 planted A0/A1 cells, KATs, continuity at q_min, correlated repeats & expiry.
# Command: bash e2e/wp01_absence.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
CASES="crates/fforest-claim/tests/fixtures/absence/cases.ndjson"
LOG="${E2E_LOG:-target/e2e/wp01_absence.ndjson}"
mkdir -p "$(dirname "$LOG")"

if [[ ! -f "$CASES" ]]; then
  echo "missing cases file: $CASES" >&2
  exit 5
fi

OUT_FILE="$(mktemp)"
trap 'rm -f "$OUT_FILE"' EXIT

set +e
CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run -q -j 1 --locked -p fforest-claim --example absence_probe \
  < "$CASES" > "$OUT_FILE"
PROBE_EXIT=$?
if [[ "$PROBE_EXIT" -eq 0 && "$(grep -c '^{' "$OUT_FILE" || true)" -eq 0 ]]; then
  RAW_PROBE="$(mktemp)"
  CARGO_PROFILE_DEV_DEBUG=0 \
    cargo test -q -j 1 --locked -p fforest-claim --example absence_probe -- --nocapture \
    > "$RAW_PROBE" 2>&1
  PROBE_EXIT=$?
  sed -n 's/^ABSENCE_RESP://p' "$RAW_PROBE" > "$OUT_FILE"
  rm -f "$RAW_PROBE"
fi
set -e

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS" "$CASES" "$OUT_FILE" "$PROBE_EXIT" "$LOG" <<'PY'
import hashlib, json, pathlib, sys

ts = sys.argv[1]
case_lines = [l.strip() for l in pathlib.Path(sys.argv[2]).read_text(encoding="utf-8").splitlines() if l.strip()]
resp_lines = [l.strip() for l in pathlib.Path(sys.argv[3]).read_text(encoding="utf-8").splitlines() if l.strip().startswith("{")]
probe_exit = int(sys.argv[4])
log_path = pathlib.Path(sys.argv[5])

refuse_122_steps = {
    "corr_unregistered_122",
    "corr_mixed_q_122",
    "corr_mixed_f_122",
    "low_q_clearance_122",
    "coverage_79_122",
    "outside_extent_122",
    "outside_season_122",
    "corr_clearance_122",
    "positive_detection_122",
    "survey_not_complete_122",
    "impossible_obs_122",
    "model_digest_mismatch_122",
}
refuse_218_steps = {
    "policy_missing_min_cov_218",
    "noncanonical_ratio_218",
}

records = []
fail = 0
if probe_exit != 0 or len(resp_lines) != len(case_lines):
    fail = 1
    records.append({
        "bead": "BD-047",
        "exit_code": probe_exit if probe_exit != 0 else 8,
        "expected": f"probe exit 0 with {len(case_lines)} responses",
        "input_sha256": hashlib.sha256(b"absence_probe").hexdigest(),
        "observed": f"probe_exit={probe_exit} responses={len(resp_lines)}",
        "step": "probe_execution",
        "ts": ts,
        "verdict": "fail",
    })
else:
    planted_not_obs = 0
    for case_s, resp_s in zip(case_lines, resp_lines):
        resp = json.loads(resp_s)
        step = resp["step"]
        in_sha = hashlib.sha256(case_s.encode("utf-8")).hexdigest()
        if step in refuse_122_steps:
            passed = resp.get("ok") is False and resp.get("code") == 122 and resp.get("exit") == 3
            exp_desc = "refuse_122_exit_3"
            obs = f"ok={resp.get('ok')} code={resp.get('code')} exit={resp.get('exit')}"
            code = int(resp.get("exit", 3))
        elif step in refuse_218_steps:
            passed = resp.get("ok") is False and resp.get("code") == 218 and resp.get("exit") == 8
            exp_desc = "refuse_218_exit_8"
            obs = f"ok={resp.get('ok')} code={resp.get('code')} exit={resp.get('exit')}"
            code = int(resp.get("exit", 8))
        elif step.startswith("planted_a0_") or step.startswith("planted_a1_"):
            passed = resp.get("ok") is True and resp.get("state") == "not_observable"
            if passed:
                planted_not_obs += 1
            exp_desc = "state=not_observable"
            obs = f"ok={resp.get('ok')} state={resp.get('state')} cl_code={resp.get('clearance_code')}"
            code = 0
        else:
            passed = resp.get("ok") is True
            exp_desc = "ok=True"
            obs = f"ok={resp.get('ok')} ratio={resp.get('ratio')}"
            code = 0
        if not passed:
            fail = 1
        records.append({
            "bead": "BD-047",
            "exit_code": code,
            "expected": exp_desc,
            "input_sha256": in_sha,
            "observed": obs,
            "step": step,
            "ts": ts,
            "verdict": "pass" if passed else "fail",
        })
    if planted_not_obs != 200:
        fail = 1

payload = "\n".join(json.dumps(r, sort_keys=True, separators=(",", ":"), ensure_ascii=False) for r in records) + "\n"
log_path.write_text(payload, encoding="utf-8")
sys.stdout.write(payload)
sys.exit(8 if fail else 0)
PY
