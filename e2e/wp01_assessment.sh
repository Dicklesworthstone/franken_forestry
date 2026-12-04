#!/usr/bin/env bash
# BD-045 e2e: §7.4 ClaimAssessment, nine-state derivation & precedence, NL-1 colour
# composition, calibration meet, hand-entered 232 refusal, FMT-ASSESS-1 digest,
# ClaimCard::render, and capability-minted CalibrationEvidence / VerifiedHumanAct.
# Command: bash e2e/wp01_assessment.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
SCENARIOS="crates/fforest-claim/tests/fixtures/assessment/scenarios.ndjson"
LOG="${E2E_LOG:-target/e2e/wp01_assessment.ndjson}"
mkdir -p "$(dirname "$LOG")"

if [[ ! -f "$SCENARIOS" ]]; then
  echo "missing scenarios file: $SCENARIOS" >&2
  exit 5
fi

OUT_FILE="$(mktemp)"
CAP_FILE="$(mktemp)"
trap 'rm -f "$OUT_FILE" "$CAP_FILE"' EXIT

set +e
CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run -q -j 1 --locked -p fforest-claim --example assessment_probe \
  < "$SCENARIOS" > "$OUT_FILE"
PROBE_EXIT=$?
if [[ "$PROBE_EXIT" -eq 0 && "$(grep -c '^{' "$OUT_FILE" || true)" -eq 0 ]]; then
  RAW_PROBE="$(mktemp)"
  CARGO_PROFILE_DEV_DEBUG=0 \
    cargo test -q -j 1 --locked -p fforest-claim --example assessment_probe -- --nocapture \
    > "$RAW_PROBE" 2>&1
  PROBE_EXIT=$?
  sed -n 's/^ASSESS_RESP://p' "$RAW_PROBE" > "$OUT_FILE"
  rm -f "$RAW_PROBE"
fi

RAW_CAP="$(mktemp)"
CARGO_PROFILE_DEV_DEBUG=0 \
  cargo test -q -j 1 --locked -p fforest-claim --lib claim::assess::tests::e2e_capability_scenarios -- --nocapture \
  > "$RAW_CAP" 2>&1
CAP_EXIT=$?
sed -n 's/^ASSESS_CAP_RESP://p' "$RAW_CAP" > "$CAP_FILE"
rm -f "$RAW_CAP"
set -e

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS" "$SCENARIOS" "$OUT_FILE" "$PROBE_EXIT" "$CAP_FILE" "$CAP_EXIT" "$LOG" <<'PY'
import hashlib, json, pathlib, sys

ts = sys.argv[1]
scen_lines = [l.strip() for l in pathlib.Path(sys.argv[2]).read_text(encoding="utf-8").splitlines() if l.strip()]
probe_lines = [l.strip() for l in pathlib.Path(sys.argv[3]).read_text(encoding="utf-8").splitlines() if l.strip().startswith("{")]
probe_exit = int(sys.argv[4])
cap_lines = [l.strip() for l in pathlib.Path(sys.argv[5]).read_text(encoding="utf-8").splitlines() if l.strip().startswith("{")]
cap_exit = int(sys.argv[6])
log_path = pathlib.Path(sys.argv[7])

expected_probe = {
    "state_redacted_suppressed": ("state", "redacted", True),
    "state_redacted_mnpi": ("state", "redacted", True),
    "state_not_applicable": ("state", "not_applicable", True),
    "state_not_observable_a0": ("state", "not_observable", True),
    "state_not_observable_a1": ("state", "not_observable", True),
    "state_not_observable_fuzzed": ("state", "not_observable", True),
    "state_not_observable_row": ("state", "not_observable", True),
    "state_stale_expires_eq": ("state", "stale", True),
    "state_not_stale_before_expiry": ("state", "estimated", True),
    "state_stale_landbase": ("state", "stale", True),
    "state_stale_revised_source": ("state", "stale", True),
    "state_conflicted": ("state", "conflicted", True),
    "state_indeterminate_straddles": ("state", "indeterminate", True),
    "state_indeterminate_unbounded_flip": ("state", "indeterminate", True),
    "state_unknown_a4": ("state", "unknown", True),
    "state_unknown_partial_id": ("state", "unknown", True),
    "state_unknown_refused": ("state", "unknown", False),
    "state_estimated_a2": ("state", "estimated", True),
    "state_known_a3": ("state", "known", True),
    "card_closed_drops_range": ("state", "estimated", False),
    "precedence_redacted_over_stale": ("state", "redacted", True),
    "precedence_na_over_not_obs": ("state", "not_applicable", True),
    "precedence_stale_over_conflicted": ("state", "stale", True),
    "precedence_conflicted_over_indeterminate": ("state", "conflicted", True),
    "color_verified_verified": ("color", "Verified", 3),
    "color_validated_overlap": ("color", "Validated", 2),
    "color_validated_disjoint": ("color", "Estimated", 1),
    "color_estimated_absorbs": ("color", "Estimated", 1),
    "meet_shared_within_tolerance": ("meet", ["WithinTolerance", "WithinTolerance"], None),
    "meet_alarm_absorbs": ("meet", ["DriftAlarm"], None),
    "meet_not_calibratable_absorbs": ("meet", ["NotCalibratable"], None),
    "meet_hindcast_vs_prospective": ("meet", ["Uncalibrated"], None),
    "meet_skill_shared": ("meet", ["SkillDemonstrated", "SkillDemonstrated"], None),
    "meet_empty_uncalibrated": ("meet", ["Uncalibrated"], None),
    "hand_entered_score_refuses_232": ("refuse", 232, 3),
}

expected_cap = {
    "cap_prospective_receipt": ("ok", ["ProspectivelyEvaluated"], "Estimated", False),
    "cap_quiet_monitor": ("ok", ["NoDetectedDrift"], "Estimated", False),
    "cap_crossing_with_baseline": ("ok", ["SkillDemonstrated"], "Estimated", False),
    "cap_crossing_no_baseline": ("ok", ["Uncalibrated"], "Estimated", False),
    "cap_within_tolerance_scoped": ("ok", ["WithinTolerance"], "Validated", False),
    "cap_within_tolerance_unscoped": ("ok", ["Uncalibrated"], "Estimated", False),
    "cap_within_tolerance_no_cert": ("ok", ["Uncalibrated"], "Estimated", False),
    "cap_hindcast_trap": ("ok", ["HindcastOnly"], "Estimated", False),
    "cap_hindcast_no_split": ("ok", ["Uncalibrated"], "Estimated", False),
    "cap_drift_alarm_same_scope_suspends": ("ok", ["DriftAlarm"], "Verified", False),
    "cap_drift_alarm_other_scope_leaves_validated": ("ok", ["WithinTolerance", "DriftAlarm"], "Validated", False),
    "cap_unbound_receipt_232": ("refuse", 232, 3, None),
    "cap_authority_verified_acts": ("ok", ["Uncalibrated"], "Estimated", True),
}

records = []
fail = 0

if probe_exit != 0 or len(probe_lines) != len(scen_lines):
    fail = 1
    records.append({
        "bead": "BD-045",
        "exit_code": probe_exit if probe_exit != 0 else 8,
        "expected": f"probe exit 0 with {len(scen_lines)} responses",
        "input_sha256": hashlib.sha256(b"assessment_probe").hexdigest(),
        "observed": f"probe_exit={probe_exit} responses={len(probe_lines)}",
        "step": "probe_execution",
        "ts": ts,
        "verdict": "fail",
    })
else:
    for scen_s, resp_s in zip(scen_lines, probe_lines):
        resp = json.loads(resp_s)
        step = resp.get("step", "unknown")
        in_sha = hashlib.sha256(scen_s.encode("utf-8")).hexdigest()
        spec = expected_probe.get(step)
        passed = False
        code = 0
        if spec is None:
            exp_desc = "known step"
            obs = f"unknown step {step}"
        elif spec[0] == "state":
            exp_state, exp_range = spec[1], spec[2]
            exp_desc = f"state={exp_state} card_has_range={exp_range}"
            passed = (
                resp.get("ok") is True
                and resp.get("state") == exp_state
                and resp.get("card_has_range") is exp_range
                and resp.get("deterministic") is True
                and resp.get("digest_matches") is True
            )
            obs = f"ok={resp.get('ok')} state={resp.get('state')} card_has_range={resp.get('card_has_range')}"
        elif spec[0] == "color":
            exp_col, exp_rank = spec[1], spec[2]
            exp_desc = f"color={exp_col} rank={exp_rank}"
            passed = (
                resp.get("ok") is True
                and resp.get("color") == exp_col
                and resp.get("rank") == exp_rank
                and (exp_col != "Estimated" or resp.get("bounded") is False)
            )
            obs = f"ok={resp.get('ok')} color={resp.get('color')} rank={resp.get('rank')} bounded={resp.get('bounded')}"
        elif spec[0] == "meet":
            exp_flags = spec[1]
            exp_desc = f"flags={exp_flags}"
            passed = resp.get("ok") is True and resp.get("flags") == exp_flags
            obs = f"ok={resp.get('ok')} flags={resp.get('flags')}"
        else:
            exp_code, exp_exit = spec[1], spec[2]
            exp_desc = f"refuse_{exp_code}_exit_{exp_exit}"
            passed = resp.get("ok") is False and resp.get("code") == exp_code and resp.get("exit") == exp_exit
            obs = f"ok={resp.get('ok')} code={resp.get('code')} exit={resp.get('exit')}"
            code = int(resp.get("exit", 3))
        if not passed:
            fail = 1
        records.append({
            "bead": "BD-045",
            "exit_code": code,
            "expected": exp_desc,
            "input_sha256": in_sha,
            "observed": obs,
            "step": step,
            "ts": ts,
            "verdict": "pass" if passed else "fail",
        })

if cap_exit != 0 or len(cap_lines) != len(expected_cap):
    fail = 1
    records.append({
        "bead": "BD-045",
        "exit_code": cap_exit if cap_exit != 0 else 8,
        "expected": f"cap harness exit 0 with {len(expected_cap)} responses",
        "input_sha256": hashlib.sha256(b"e2e_capability_scenarios").hexdigest(),
        "observed": f"cap_exit={cap_exit} responses={len(cap_lines)}",
        "step": "capability_harness",
        "ts": ts,
        "verdict": "fail",
    })
else:
    for resp_s in cap_lines:
        resp = json.loads(resp_s)
        step = resp.get("step", "unknown")
        in_sha = hashlib.sha256(step.encode("utf-8")).hexdigest()
        spec = expected_cap.get(step)
        passed = False
        code = 0
        if spec is None:
            exp_desc = "known cap step"
            obs = f"unknown step {step}"
        elif spec[0] == "ok":
            exp_flags, exp_col, exp_att = spec[1], spec[2], spec[3]
            exp_desc = f"flags={exp_flags} color={exp_col} attested={exp_att}"
            passed = (
                resp.get("ok") is True
                and resp.get("flags") == exp_flags
                and resp.get("color") == exp_col
                and resp.get("attested") is exp_att
            )
            obs = f"ok={resp.get('ok')} flags={resp.get('flags')} color={resp.get('color')} attested={resp.get('attested')}"
        else:
            exp_code, exp_exit = spec[1], spec[2]
            exp_desc = f"refuse_{exp_code}_exit_{exp_exit}"
            passed = resp.get("ok") is False and resp.get("code") == exp_code and resp.get("exit") == exp_exit
            obs = f"ok={resp.get('ok')} code={resp.get('code')} exit={resp.get('exit')}"
            code = int(resp.get("exit", 3))
        if not passed:
            fail = 1
        records.append({
            "bead": "BD-045",
            "exit_code": code,
            "expected": exp_desc,
            "input_sha256": in_sha,
            "observed": obs,
            "step": step,
            "ts": ts,
            "verdict": "pass" if passed else "fail",
        })

payload = "\n".join(json.dumps(r, sort_keys=True, separators=(",", ":"), ensure_ascii=False) for r in records) + "\n"
log_path.write_text(payload, encoding="utf-8")
sys.stdout.write(payload)
sys.exit(8 if fail else 0)
PY
