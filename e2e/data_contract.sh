#!/usr/bin/env bash
# BD-700 e2e: §20 ValueBridge, §20.8 Objective/Risk + RiskPreference, §26.8 QoE,
# §22.6 Rights, §14.4 FIA pair-corpus (FMT-FIAPAIR-1), TreeMapStandPrior and
# §23.4 PlanLineStaleNotice goldens, KA checks and FIA digest checks.
# Command: bash e2e/data_contract.sh > target/e2e/data_contract.ndjson
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
GOLDEN_DIR="tests/golden/data_contract"

if [[ ! -d "$GOLDEN_DIR" ]]; then
  echo "missing golden directory: $GOLDEN_DIR" >&2
  exit 5
fi

REQ_FILE="$(mktemp)"
OUT_FILE="$(mktemp)"
trap 'rm -f "$REQ_FILE" "$OUT_FILE"' EXIT

python3 -I - "$GOLDEN_DIR" "$REQ_FILE" <<'PY'
import json, pathlib, sys

golden_dir = pathlib.Path(sys.argv[1])
req_file = pathlib.Path(sys.argv[2])

manifest = [
    ("value_bridge_ka_fixed_stumpage.json", "ValueBridge"),
    ("value_bridge_ka_share_50_50.json", "ValueBridge"),
    ("value_bridge_ka_delivered.json", "ValueBridge"),
    ("value_bridge_all_parties.json", "ValueBridge"),
    ("capture_mechanisms_all.json", "VecCaptureMechanism"),
    ("objective_currency_cohort.json", "ObjectiveValue"),
    ("objective_ratio_per_acre.json", "ObjectiveValue"),
    ("objective_units_all.json", "VecObjectiveUnit"),
    ("risk_budget_cvar_limit.json", "RiskBudget"),
    ("risk_preference_minimax.json", "RiskPreference"),
    ("risk_preference_weighted.json", "RiskPreference"),
    ("qoe_check_report.json", "QoeCheckReport"),
    ("rights_bundle.json", "RightsBundle"),
    ("income_streams.json", "VecIncomeStream"),
    ("fia_holdout_manifest.json", "FiaHoldoutManifest"),
    ("fia_pair_corpus.json", "FiaPairCorpus"),
    ("tree_map_stand_prior.json", "TreeMapStandPrior"),
    ("plan_line_stale_notice.json", "PlanLineStaleNotice"),
]

lines = []
for name, kind in manifest:
    p = golden_dir / name
    p8 = p.read_text(encoding="utf-8")
    lines.append(json.dumps({"kind": kind, "op": "roundtrip", "p8": p8}, sort_keys=True, separators=(",", ":"), ensure_ascii=False))

lines.append(json.dumps({"op": "ka_checks"}, sort_keys=True, separators=(",", ":"), ensure_ascii=False))

m_p8 = (golden_dir / "fia_holdout_manifest.json").read_text(encoding="utf-8")
c_p8 = (golden_dir / "fia_pair_corpus.json").read_text(encoding="utf-8")
lines.append(json.dumps({"corpus_p8": c_p8, "manifest_p8": m_p8, "op": "fia_digests"}, sort_keys=True, separators=(",", ":"), ensure_ascii=False))

# Negative fixture: unsorted ValueBridge party_splits must refuse 218.
share_obj = json.loads((golden_dir / "value_bridge_ka_share_50_50.json").read_text(encoding="utf-8"))
share_obj["party_splits"] = list(reversed(share_obj["party_splits"]))
bad_p8 = json.dumps(share_obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
lines.append(json.dumps({"kind": "ValueBridge", "op": "roundtrip", "p8": bad_p8}, sort_keys=True, separators=(",", ":"), ensure_ascii=False))

req_file.write_text("\n".join(lines) + "\n", encoding="utf-8")
PY

set +e
CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run -q -j 1 --locked -p fforest-core --example data_contract_probe \
  < "$REQ_FILE" > "$OUT_FILE"
PROBE_EXIT=$?
if [[ "$PROBE_EXIT" -eq 0 && "$(grep -c '^{' "$OUT_FILE" || true)" -eq 0 ]]; then
  RAW_TEST="$(mktemp)"
  CARGO_PROFILE_DEV_DEBUG=0 \
    cargo test -q -j 1 --locked -p fforest-core --example data_contract_probe -- --nocapture \
    > "$RAW_TEST" 2>&1
  PROBE_EXIT=$?
  sed -n 's/^BD700_RESP://p' "$RAW_TEST" > "$OUT_FILE"
  rm -f "$RAW_TEST"
fi
set -e

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS" "$GOLDEN_DIR" "$REQ_FILE" "$OUT_FILE" "$PROBE_EXIT" <<'PY'
import hashlib, json, pathlib, sys

ts = sys.argv[1]
golden_dir = pathlib.Path(sys.argv[2])
req_lines = [l for l in pathlib.Path(sys.argv[3]).read_text(encoding="utf-8").splitlines() if l.strip()]
raw_out = pathlib.Path(sys.argv[4]).read_text(encoding="utf-8")
out_lines = [l for l in raw_out.splitlines() if l.strip().startswith("{")]
probe_exit = int(sys.argv[5])

if probe_exit != 0 or len(out_lines) != len(req_lines):
    rec = {
        "bead": "BD-700",
        "exit_code": probe_exit if probe_exit != 0 else 8,
        "expected": f"probe exit 0 with {len(req_lines)} responses",
        "input_sha256": hashlib.sha256(pathlib.Path(sys.argv[3]).read_bytes()).hexdigest(),
        "observed": f"probe_exit={probe_exit} responses={len(out_lines)}",
        "step": "probe_execution",
        "ts": ts,
        "verdict": "fail",
    }
    print(json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
    sys.exit(8)

golden_names = [
    "value_bridge_ka_fixed_stumpage.json",
    "value_bridge_ka_share_50_50.json",
    "value_bridge_ka_delivered.json",
    "value_bridge_all_parties.json",
    "capture_mechanisms_all.json",
    "objective_currency_cohort.json",
    "objective_ratio_per_acre.json",
    "objective_units_all.json",
    "risk_budget_cvar_limit.json",
    "risk_preference_minimax.json",
    "risk_preference_weighted.json",
    "qoe_check_report.json",
    "rights_bundle.json",
    "income_streams.json",
    "fia_holdout_manifest.json",
    "fia_pair_corpus.json",
    "tree_map_stand_prior.json",
    "plan_line_stale_notice.json",
]

fail = 0
for idx, (req_s, resp_s) in enumerate(zip(req_lines, out_lines)):
    req = json.loads(req_s)
    resp = json.loads(resp_s)
    op = req["op"]
    if idx < len(golden_names):
        step = f"golden:{golden_names[idx]}"
        expected = "p8_roundtrip_exact"
        in_sha = resp.get("input_sha256", hashlib.sha256(req["p8"].encode()).hexdigest())
        passed = resp.get("ok") is True and resp.get("round_trip") is True
        obs = f"ok={resp.get('ok')} round_trip={resp.get('round_trip')}"
        code = 0 if passed else int(resp.get("exit", 8))
    elif op == "ka_checks":
        step = "ka_300k_three_mechanisms"
        expected = "fixed=0 share=7500000 delivered=22500000"
        in_sha = hashlib.sha256(req_s.encode()).hexdigest()
        passed = resp.get("ok") is True and resp.get("fixed_net") == 0 and resp.get("share_net") == 7500000 and resp.get("delivered_net") == 22500000
        obs = f"ok={resp.get('ok')} fixed={resp.get('fixed_net')} share={resp.get('share_net')} delivered={resp.get('delivered_net')}"
        code = 0 if passed else 8
    elif op == "fia_digests":
        step = "fia_fmt_fiapair_1_digests"
        expected = "snapshot_sha256_manifest_holdout_corpus_digest_match"
        in_sha = hashlib.sha256(req_s.encode()).hexdigest()
        passed = resp.get("ok") is True
        obs = f"ok={resp.get('ok')} manifest={resp.get('manifest_digest')} corpus={resp.get('corpus_digest')}"
        code = 0 if passed else 8
    else:
        step = "negative:unsorted_value_bridge_party_splits"
        expected = "refuse_218_exit_8"
        in_sha = resp.get("input_sha256", hashlib.sha256(req["p8"].encode()).hexdigest())
        passed = resp.get("ok") is False and resp.get("code") == 218 and resp.get("exit") == 8
        obs = f"ok={resp.get('ok')} code={resp.get('code')} exit={resp.get('exit')}"
        code = 0 if passed else 8

    if not passed:
        fail = 1
    rec = {
        "bead": "BD-700",
        "exit_code": code,
        "expected": expected,
        "input_sha256": in_sha,
        "observed": obs,
        "step": step,
        "ts": ts,
        "verdict": "pass" if passed else "fail",
    }
    print(json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False))

sys.exit(8 if fail else 0)
PY
