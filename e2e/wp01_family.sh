#!/usr/bin/env bash
# BD-046 e2e: §7.4 MeasurandFamily, NL-9 transforms, G-MEAS (113), INV-CLAIM-4 (104/114),
# FMT-CAUSAL-1 admission, paired-mean KAT=3, and BranchRef::of.
# Command: bash e2e/wp01_family.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
CASES="crates/fforest-claim/tests/fixtures/family/cases.ndjson"
LOG="${E2E_LOG:-target/e2e/wp01_family.ndjson}"
mkdir -p "$(dirname "$LOG")"

if [[ ! -f "$CASES" ]]; then
  echo "missing cases file: $CASES" >&2
  exit 5
fi

OUT_FILE="$(mktemp)"
trap 'rm -f "$OUT_FILE"' EXIT

set +e
CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run -q -j 1 --locked -p fforest-claim --example family_probe \
  < "$CASES" > "$OUT_FILE"
PROBE_EXIT=$?
if [[ "$PROBE_EXIT" -eq 0 && "$(grep -c '^{' "$OUT_FILE" || true)" -eq 0 ]]; then
  RAW_PROBE="$(mktemp)"
  CARGO_PROFILE_DEV_DEBUG=0 \
    cargo test -q -j 1 --locked -p fforest-claim --example family_probe -- --nocapture \
    > "$RAW_PROBE" 2>&1
  PROBE_EXIT=$?
  sed -n 's/^FAMILY_RESP://p' "$RAW_PROBE" > "$OUT_FILE"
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

expected = {
    "nl9_world_to_contract_renderer": ("ok", None),
    "nl9_contract_to_contract_renderer": ("ok", None),
    "nl9_cf_to_contract_refuse_113": ("refuse", 113),
    "nl9_world_to_popeffect_causal": ("ok", None),
    "nl9_contract_to_popeffect_refuse_113": ("refuse", 113),
    "nl9_world_to_cf_branch": ("ok", None),
    "nl9_mc_to_cf_branch": ("ok", None),
    "nl9_contract_to_cf_refuse_113": ("refuse", 113),
    "nl9_nothing_becomes_world_113": ("refuse", 113),
    "nl9_card_keeps_world": ("ok", None),
    "nl9_card_changes_family_113": ("refuse", 113),
    "nl9_no_via_change_113": ("refuse", 113),
    "mix_edition_unmapped_113": ("refuse", 113),
    "mix_edition_mapped_ok": ("ok", None),
    "mix_edition_reversed_113": ("refuse", 113),
    "mix_family_no_renderer_113": ("refuse", 113),
    "mix_family_with_renderer_ok": ("ok", None),
    "inv4_sealed_real_114": ("refuse", 114),
    "inv4_sealed_replay_114": ("refuse", 114),
    "inv4_sealed_sim_ok": ("ok", None),
    "inv4_real_cf_measured_104": ("refuse", 104),
    "inv4_real_cf_elicited_ok": ("ok", None),
    "causal_randomized_ok": ("ok", None),
    "causal_unidentified_104": ("refuse", 104),
    "causal_obs_randomization_104": ("refuse", 104),
    "causal_unmodelled_interference_104": ("refuse", 104),
    "causal_within_cluster_ind_104": ("refuse", 104),
    "causal_pop_no_transport_104": ("refuse", 104),
    "causal_transport_missing_result_104": ("refuse", 104),
    "causal_transport_wrong_digest_104": ("refuse", 104),
    "causal_transport_wrong_pop_104": ("refuse", 104),
    "causal_transport_ok": ("ok", None),
    "causal_overlap_outside_104": ("refuse", 104),
    "causal_overlap_inside_ok": ("ok", None),
    "causal_partial_confidence_104": ("refuse", 104),
    "paired_mean_kat_is_3": ("ok", None),
    "branch_ref_of_golden": ("ok", None),
}

records = []
fail = 0
if probe_exit != 0 or len(resp_lines) != len(case_lines):
    fail = 1
    records.append({
        "bead": "BD-046",
        "exit_code": probe_exit if probe_exit != 0 else 8,
        "expected": f"probe exit 0 with {len(case_lines)} responses",
        "input_sha256": hashlib.sha256(b"family_probe").hexdigest(),
        "observed": f"probe_exit={probe_exit} responses={len(resp_lines)}",
        "step": "probe_execution",
        "ts": ts,
        "verdict": "fail",
    })
else:
    for case_s, resp_s in zip(case_lines, resp_lines):
        resp = json.loads(resp_s)
        step = resp["step"]
        in_sha = hashlib.sha256(case_s.encode("utf-8")).hexdigest()
        kind, exp_code = expected[step]
        if kind == "ok":
            passed = resp.get("ok") is True
            exp_desc = "ok=True"
            obs = f"ok={resp.get('ok')}"
            code = 0
        else:
            passed = resp.get("ok") is False and resp.get("code") == exp_code and resp.get("exit") == 3
            exp_desc = f"refuse_{exp_code}_exit_3"
            obs = f"ok={resp.get('ok')} code={resp.get('code')} exit={resp.get('exit')}"
            code = int(resp.get("exit", 3))
        if not passed:
            fail = 1
        records.append({
            "bead": "BD-046",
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
