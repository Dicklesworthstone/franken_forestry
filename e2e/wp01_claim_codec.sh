#!/usr/bin/env bash
# BD-044 e2e: §7.4 Claim, Representation, ClaimCard, FMT-CLAIM-1/2 codecs, FMT-CAS-1 roots,
# planted rejections and 1,000 mutated-byte corpus lines.
# Run from the repository root: bash e2e/wp01_claim_codec.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG="${E2E_LOG:-target/e2e/wp01_claim_codec.ndjson}"
REQ="crates/fforest-claim/tests/fixtures/claim_codec/requests.ndjson"
mkdir -p "$(dirname "$LOG")"

if [[ ! -f "$REQ" ]]; then
  echo "missing request fixture: $REQ" >&2
  exit 5
fi

PROBE_OUT="$(mktemp)"
trap 'rm -f "$PROBE_OUT"' EXIT

set +e
CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run -q -j 1 --locked -p fforest-claim --example claim_codec_probe \
  < "$REQ" > "$PROBE_OUT"
PROBE_EXIT=$?
if [[ "$PROBE_EXIT" -eq 0 && "$(grep -c '^{' "$PROBE_OUT" || true)" -eq 0 ]]; then
  RAW_TEST="$(mktemp)"
  CARGO_PROFILE_DEV_DEBUG=0 \
    cargo test -q -j 1 --locked -p fforest-claim --example claim_codec_probe -- --nocapture \
    > "$RAW_TEST" 2>&1
  PROBE_EXIT=$?
  sed -n 's/^PROBE_RESP://p' "$RAW_TEST" > "$PROBE_OUT"
  rm -f "$RAW_TEST"
fi
set -e

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS" "$LOG" "$REQ" "$PROBE_OUT" "$PROBE_EXIT" <<'PY'
import hashlib, json, pathlib, sys

ts = sys.argv[1]
log_path = pathlib.Path(sys.argv[2])
req_lines = [l for l in pathlib.Path(sys.argv[3]).read_text(encoding="utf-8").splitlines() if l.strip()]
raw_out = pathlib.Path(sys.argv[4]).read_text(encoding="utf-8")
out_lines = [l for l in raw_out.splitlines() if l.strip().startswith("{")]
probe_exit = int(sys.argv[5])

if probe_exit != 0 or len(out_lines) != len(req_lines):
    # Log failure entry (including probe panic exit 101).
    rec = {
        "bead": "BD-044",
        "exit_code": probe_exit if probe_exit != 0 else 8,
        "expected": f"probe exit 0 with {len(req_lines)} responses",
        "input_sha256": hashlib.sha256(pathlib.Path(sys.argv[3]).read_bytes()).hexdigest(),
        "observed": f"probe_exit={probe_exit} responses={len(out_lines)}",
        "step": "probe_execution",
        "ts": ts,
        "verdict": "fail",
    }
    rendered = json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    print(rendered)
    log_path.write_text(rendered + "\n", encoding="utf-8")
    sys.exit(8)

fail = 0
records = []
for req_s, resp_s in zip(req_lines, out_lines):
    req = json.loads(req_s)
    resp = json.loads(resp_s)
    step = req["step"]
    expected = req["expected"]
    req_hex = req.get("hex", "")
    in_sha = resp.get("input_sha256") or hashlib.sha256(bytes.fromhex(req_hex) if req_hex else req_s.encode()).hexdigest()

    passed = False
    obs = ""
    code = 0

    if expected.startswith("v2_round_trip_id="):
        want_id = expected.split("=", 1)[1]
        passed = resp.get("ok") is True and resp.get("version") == 2 and resp.get("round_trip") is True and resp.get("id") == want_id
        obs = f"ok={resp.get('ok')} version={resp.get('version')} round_trip={resp.get('round_trip')} id={resp.get('id')}"
    elif expected.startswith("v1_round_trip_id="):
        want_id = expected.split("=", 1)[1]
        passed = resp.get("ok") is True and resp.get("version") == 1 and resp.get("round_trip") is True and resp.get("descriptive_interval") is True and resp.get("id") == want_id
        obs = f"ok={resp.get('ok')} version={resp.get('version')} descriptive={resp.get('descriptive_interval')} id={resp.get('id')}"
    elif expected == "sub_round_trip":
        passed = resp.get("ok") is True and resp.get("round_trip") is True
        obs = f"ok={resp.get('ok')} round_trip={resp.get('round_trip')}"
    elif expected.startswith("v1_encode_hex_match_id="):
        want_id = expected.split("=", 1)[1]
        passed = resp.get("ok") is True and resp.get("hex") == req_hex and resp.get("id") == want_id
        obs = f"ok={resp.get('ok')} hex_match={resp.get('hex') == req_hex} id={resp.get('id')}"
    elif expected.startswith("root="):
        want_root = expected.split("=", 1)[1]
        passed = resp.get("ok") is True and resp.get("root") == want_root
        obs = f"ok={resp.get('ok')} root={resp.get('root')}"
    elif expected == "card_range_Confidence_4/5":
        passed = resp.get("ok") is True and resp.get("has_range") is True and resp.get("kind") == "Confidence" and resp.get("level") == "4/5"
        obs = f"has_range={resp.get('has_range')} kind={resp.get('kind')} level={resp.get('level')}"
    elif expected == "card_range_none":
        passed = resp.get("ok") is True and resp.get("has_range") is False
        obs = f"has_range={resp.get('has_range')}"
    elif expected == "refuse_110_exit_2":
        passed = resp.get("ok") is False and resp.get("code") == 110 and resp.get("exit") == 2
        obs = f"ok={resp.get('ok')} code={resp.get('code')} exit={resp.get('exit')}"
        code = int(resp.get("exit", 0))
    elif expected == "refuse_218_exit_8":
        passed = resp.get("ok") is False and resp.get("code") == 218 and resp.get("exit") == 8
        obs = f"ok={resp.get('ok')} code={resp.get('code')} exit={resp.get('exit')}"
        code = int(resp.get("exit", 0))
    elif expected == "shape_218_8_usage_110_2":
        passed = resp.get("ok") is False and resp.get("data_code") == 218 and resp.get("data_exit") == 8 and resp.get("usage_code") == 110 and resp.get("usage_exit") == 2
        obs = f"data={resp.get('data_code')}/{resp.get('data_exit')} usage={resp.get('usage_code')}/{resp.get('usage_exit')}"
        code = int(resp.get("usage_exit", 0))
    elif expected == "ok_or_218_no_panic":
        passed = (resp.get("ok") is True) or (resp.get("ok") is False and resp.get("code") == 218 and resp.get("exit") == 8)
        obs = f"ok={resp.get('ok')} code={resp.get('code', 0)}"
        code = 0 if resp.get("ok") is True else int(resp.get("exit", 8))
    else:
        obs = f"unknown expected {expected}"

    if not passed:
        fail = 1
    rec = {
        "bead": "BD-044",
        "exit_code": code,
        "expected": expected,
        "input_sha256": in_sha,
        "observed": obs,
        "step": step,
        "ts": ts,
        "verdict": "pass" if passed else "fail",
    }
    rendered = json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    records.append(rendered)

log_path.write_text("\n".join(records) + "\n", encoding="utf-8")
passed_cnt = sum(1 for r in records if '"verdict":"pass"' in r)
print(f"BD-044 e2e: {passed_cnt}/{len(records)} passed (log: {log_path})")
sys.exit(8 if fail else 0)
PY
