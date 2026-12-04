#!/usr/bin/env bash
# BD-050 E2E: §7.5 NL-1…NL-14 derivation engine and INV-CLAIM-5 ensemble joins.
# Command: bash e2e/claim_derive.sh > target/e2e/claim_derive.ndjson
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5

FIXTURES=(
  "tests/fixtures/derive/dag_three_level.json"
  "tests/fixtures/derive/dag_world_mismatch.json"
  "tests/fixtures/derive/dag_audit_mnpi.json"
  "tests/fixtures/derive/dag_ensemble_spaces.json"
  "tests/fixtures/derive/dag_contract_calibration.json"
  "tests/fixtures/derive/dag_refused_fallback.json"
)

for f in "${FIXTURES[@]}"; do
  if [[ ! -f "$f" ]]; then
    echo "missing fixture: $f" >&2
    exit 5
  fi
done

CASES_FILE="$(mktemp)"
OUT_FILE="$(mktemp)"
PROP_FILE="$(mktemp)"
trap 'rm -f "$CASES_FILE" "$OUT_FILE" "$PROP_FILE"' EXIT

for f in "${FIXTURES[@]}"; do
  tr -d '\n' < "$f" >> "$CASES_FILE"
  printf '\n' >> "$CASES_FILE"
done

set +e
CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run -q -j 1 --locked -p fforest-claim --example derive_probe \
  < "$CASES_FILE" > "$OUT_FILE" 2>/dev/null
PROBE_EXIT=$?
if [[ "$PROBE_EXIT" -ne 0 || "$(grep -c '^{' "$OUT_FILE" || true)" -lt "${#FIXTURES[@]}" ]]; then
  RAW_PROBE="$(mktemp)"
  CARGO_PROFILE_DEV_DEBUG=0 \
    cargo test -q -j 1 --locked -p fforest-claim --example derive_probe -- --nocapture \
    > "$RAW_PROBE" 2>&1
  PROBE_EXIT=$?
  sed -n 's/^DERIVE_RESP://p' "$RAW_PROBE" > "$OUT_FILE"
  rm -f "$RAW_PROBE"
fi

CARGO_PROFILE_DEV_DEBUG=0 \
  cargo test --release -q -j 1 --locked -p fforest-claim --lib claim::nl_props -- --nocapture \
  > "$PROP_FILE" 2>&1
PROP_EXIT=$?
set -e

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS" "$CASES_FILE" "$OUT_FILE" "$PROBE_EXIT" "$PROP_FILE" "$PROP_EXIT" <<'PY'
import hashlib, json, pathlib, re, sys

ts = sys.argv[1]
case_lines = [l.strip() for l in pathlib.Path(sys.argv[2]).read_text(encoding="utf-8").splitlines() if l.strip()]
resp_lines = [l.strip() for l in pathlib.Path(sys.argv[3]).read_text(encoding="utf-8").splitlines() if l.strip().startswith("{")]
probe_exit = int(sys.argv[4])
prop_text = pathlib.Path(sys.argv[5]).read_text(encoding="utf-8", errors="replace")
prop_exit = int(sys.argv[6])

records = []
fail = 0

if probe_exit != 0 or len(resp_lines) != len(case_lines):
    fail = 1
    records.append({
        "bead": "BD-050",
        "exit_code": probe_exit if probe_exit != 0 else 8,
        "expected": f"derive_probe exit 0 with {len(case_lines)} responses",
        "input_sha256": hashlib.sha256(b"derive_probe").hexdigest(),
        "observed": f"probe_exit={probe_exit} responses={len(resp_lines)}",
        "step": "derive_probe_execution",
        "ts": ts,
        "verdict": "fail",
    })
else:
    for case_s, resp_s in zip(case_lines, resp_lines):
        resp = json.loads(resp_s)
        step = resp.get("step", "unknown")
        in_sha = hashlib.sha256(case_s.encode("utf-8")).hexdigest()
        passed = resp.get("ok") is True
        if not passed:
            fail = 1
        records.append({
            "bead": "BD-050",
            "exit_code": 0 if passed else int(resp.get("exit", 3)),
            "expected": "ok=True",
            "input_sha256": in_sha,
            "observed": resp_s,
            "step": step,
            "ts": ts,
            "verdict": "pass" if passed else "fail",
        })

prop_lines = [l.strip() for l in prop_text.splitlines() if l.strip().startswith("NL_PROP ")]
if prop_exit != 0 or len(prop_lines) < 15:
    fail = 1
    records.append({
        "bead": "BD-050",
        "exit_code": prop_exit if prop_exit != 0 else 8,
        "expected": "15 NL_PROP lines (>=100000 dags each), exit 0",
        "input_sha256": hashlib.sha256(b"claim::nl_props").hexdigest(),
        "observed": f"prop_exit={prop_exit} nl_prop_lines={len(prop_lines)}",
        "step": "nl_props_suite",
        "ts": ts,
        "verdict": "fail",
    })
else:
    for pl in prop_lines:
        kv = dict(re.findall(r"(\w+)=([^\s]+)", pl))
        rule = kv.get("rule", "unknown")
        dags = int(kv.get("dags", "0"))
        seed = kv.get("seed", "")
        passed = dags >= 100000 and len(seed) == 64
        if not passed:
            fail = 1
        records.append({
            "bead": "BD-050",
            "exit_code": 0 if passed else 8,
            "expected": f"rule={rule} dags>=100000",
            "input_sha256": hashlib.sha256(pl.encode("utf-8")).hexdigest(),
            "observed": pl,
            "step": f"nl_props:{rule}",
            "ts": ts,
            "verdict": "pass" if passed else "fail",
        })

for rec in records:
    print(json.dumps(rec, sort_keys=True, separators=(",", ":")))

sys.exit(fail)
PY
