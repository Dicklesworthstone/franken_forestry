#!/usr/bin/env bash
# BD-051 E2E: §7.5 claim-read guards (G-EXEC, G-AOA, G-WORLD, G-DISC, 104/210/211/212/213/215/216/234/236)
# and the six M0 claim-* library read functions.
# Command: bash e2e/claim_read.sh > target/e2e/claim_read.ndjson
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5

FIXTURES=(
  "tests/fixtures/claim_read/claim_known.json"
  "tests/fixtures/claim_read/claim_redacted.json"
  "tests/fixtures/claim_read/claim_not_observable.json"
  "tests/fixtures/claim_read/claim_transferred_outside.json"
  "tests/fixtures/claim_read/claim_sim_W-1.json"
  "tests/fixtures/claim_read/claim_assertion_disclosure.json"
  "tests/fixtures/claim_read/support_pair_uneven.json"
)

for f in "${FIXTURES[@]}"; do
  if [[ ! -f "$f" ]]; then
    echo "missing fixture: $f" >&2
    exit 5
  fi
done

CASES_FILE="$(mktemp)"
OUT_FILE="$(mktemp)"
trap 'rm -f "$CASES_FILE" "$OUT_FILE"' EXIT

for f in "${FIXTURES[@]}"; do
  tr -d '\n' < "$f" >> "$CASES_FILE"
  printf '\n' >> "$CASES_FILE"
done

set +e
CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run -q -j 1 --locked -p fforest-claim --example claim_read_probe \
  < "$CASES_FILE" > "$OUT_FILE" 2>/dev/null
PROBE_EXIT=$?
if [[ "$PROBE_EXIT" -ne 0 || "$(grep -c '^{' "$OUT_FILE" || true)" -lt "${#FIXTURES[@]}" ]]; then
  RAW_PROBE="$(mktemp)"
  CARGO_PROFILE_DEV_DEBUG=0 \
    cargo test -q -j 1 --locked -p fforest-claim --example claim_read_probe -- --nocapture \
    > "$RAW_PROBE" 2>&1
  PROBE_EXIT=$?
  sed -n 's/^CLAIM_READ_RESP://p' "$RAW_PROBE" > "$OUT_FILE"
  rm -f "$RAW_PROBE"
fi
set -e

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS" "$CASES_FILE" "$OUT_FILE" "$PROBE_EXIT" <<'PY'
import hashlib, json, pathlib, sys

ts = sys.argv[1]
case_lines = [l.strip() for l in pathlib.Path(sys.argv[2]).read_text(encoding="utf-8").splitlines() if l.strip()]
resp_lines = [l.strip() for l in pathlib.Path(sys.argv[3]).read_text(encoding="utf-8").splitlines() if l.strip().startswith("{")]
probe_exit = int(sys.argv[4])

records = []
fail = 0

if probe_exit != 0 or len(resp_lines) != len(case_lines):
    fail = 1
    records.append({
        "bead": "BD-051",
        "exit_code": probe_exit if probe_exit != 0 else 8,
        "expected": f"claim_read_probe exit 0 with {len(case_lines)} responses",
        "input_sha256": hashlib.sha256(b"claim_read_probe").hexdigest(),
        "observed": f"probe_exit={probe_exit} responses={len(resp_lines)}",
        "step": "claim_read_probe_execution",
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
            "bead": "BD-051",
            "exit_code": 0 if passed else int(resp.get("exit", 3)),
            "expected": "ok=True",
            "input_sha256": in_sha,
            "observed": resp_s,
            "step": step,
            "ts": ts,
            "verdict": "pass" if passed else "fail",
        })

for rec in records:
    print(json.dumps(rec, sort_keys=True, separators=(",", ":")))

sys.exit(fail)
PY
