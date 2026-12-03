#!/usr/bin/env bash
# BD-048 e2e: §7.4 UuTerm checks, FMT-REFCLASS-1 refclass/floor TOML loads,
# OPEN-CLAIM-2 seedless mode, family floors, and G-UU (FFOREST-REF-490).
# Command: bash e2e/claim_uu.sh > target/e2e/claim_uu.ndjson
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
FIX="tests/fixtures/uu"

if [[ ! -d "$FIX" ]]; then
  echo "missing fixture dir: $FIX" >&2
  exit 5
fi

REQ_FILE="$(mktemp)"
OUT_FILE="$(mktemp)"
trap 'rm -f "$REQ_FILE" "$OUT_FILE"' EXIT

python3 -I - "$FIX" "$REQ_FILE" <<'PY'
import json, pathlib, sys

fix = pathlib.Path(sys.argv[1])
req_file = pathlib.Path(sys.argv[2])

valid = (fix / "refclass_valid.toml").read_text(encoding="utf-8")
inverted = (fix / "refclass_inverted.toml").read_text(encoding="utf-8")
bad_eps = (fix / "refclass_bad_eps.toml").read_text(encoding="utf-8")
empty = (fix / "refclass_empty.toml").read_text(encoding="utf-8")
floor_010 = (fix / "uu_floor_010.toml").read_text(encoding="utf-8")
floor_dup = (fix / "uu_floor_dup.toml").read_text(encoding="utf-8")

reqs = [
    {"op": "load_refclass", "toml": valid},
    {"op": "load_refclass", "toml": inverted},
    {"op": "load_refclass", "toml": bad_eps},
    {"op": "load_refclass", "toml": empty},
    {"op": "load_floor", "toml": floor_010},
    {"op": "load_floor", "toml": floor_dup},
    {"claim_json": (fix / "claim_missing_uu.json").read_text(encoding="utf-8"), "floor_toml": valid, "op": "check_claim", "refclass_toml": valid},
    {"claim_json": (fix / "claim_two_terms.json").read_text(encoding="utf-8"), "floor_toml": valid, "op": "check_claim", "refclass_toml": valid},
    {"claim_json": (fix / "claim_catchall_049.json").read_text(encoding="utf-8"), "floor_toml": valid, "op": "check_claim", "refclass_toml": valid},
    {"claim_json": (fix / "claim_catchall_050.json").read_text(encoding="utf-8"), "floor_toml": valid, "op": "check_claim", "refclass_toml": valid},
    {"claim_json": (fix / "claim_floor010_009.json").read_text(encoding="utf-8"), "floor_toml": floor_010, "op": "check_claim", "refclass_toml": valid},
    {"claim_json": (fix / "claim_floor010_010.json").read_text(encoding="utf-8"), "floor_toml": floor_010, "op": "check_claim", "refclass_toml": valid},
    {"claim_json": (fix / "claim_flipmargin_joint.json").read_text(encoding="utf-8"), "floor_toml": empty, "op": "check_claim", "refclass_toml": empty},
    {"claim_json": (fix / "claim_seedless_catchall.json").read_text(encoding="utf-8"), "floor_toml": empty, "op": "check_claim", "refclass_toml": empty},
]
req_file.write_text("\n".join(json.dumps(r, sort_keys=True, separators=(",", ":"), ensure_ascii=False) for r in reqs) + "\n", encoding="utf-8")
PY

set +e
CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run -q -j 1 --locked -p fforest-claim --example uu_probe \
  < "$REQ_FILE" > "$OUT_FILE"
PROBE_EXIT=$?
if [[ "$PROBE_EXIT" -eq 0 && "$(grep -c '^{' "$OUT_FILE" || true)" -eq 0 ]]; then
  RAW_TEST="$(mktemp)"
  CARGO_PROFILE_DEV_DEBUG=0 \
    cargo test -q -j 1 --locked -p fforest-claim --example uu_probe -- --nocapture \
    > "$RAW_TEST" 2>&1
  PROBE_EXIT=$?
  sed -n 's/^UU_RESP://p' "$RAW_TEST" > "$OUT_FILE"
  rm -f "$RAW_TEST"
fi
set -e

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS" "$FIX" "$OUT_FILE" "$PROBE_EXIT" <<'PY'
import hashlib, json, pathlib, sys

ts = sys.argv[1]
fix = pathlib.Path(sys.argv[2])
out_lines = [l for l in pathlib.Path(sys.argv[3]).read_text(encoding="utf-8").splitlines() if l.strip().startswith("{")]
probe_exit = int(sys.argv[4])

spec = [
    ("refclass_valid.toml", "ok_count_2"),
    ("refclass_inverted.toml", "refuse_218_exit_8"),
    ("refclass_bad_eps.toml", "refuse_218_exit_8"),
    ("refclass_empty.toml", "ok_count_0"),
    ("uu_floor_010.toml", "ok_floor_1_10"),
    ("uu_floor_dup.toml", "refuse_218_exit_8"),
    ("claim_missing_uu.json", "refuse_490_exit_3"),
    ("claim_two_terms.json", "refuse_490_exit_3"),
    ("claim_catchall_049.json", "refuse_490_exit_3"),
    ("claim_catchall_050.json", "ok_roundtrip"),
    ("claim_floor010_009.json", "refuse_490_exit_3"),
    ("claim_floor010_010.json", "ok_roundtrip"),
    ("claim_flipmargin_joint.json", "ok_roundtrip"),
    ("claim_seedless_catchall.json", "refuse_490_exit_3"),
]

if probe_exit != 0 or len(out_lines) != len(spec):
    rec = {
        "bead": "BD-048",
        "exit_code": probe_exit if probe_exit != 0 else 8,
        "expected": f"probe exit 0 with {len(spec)} responses",
        "input_sha256": hashlib.sha256(b"uu_probe").hexdigest(),
        "observed": f"probe_exit={probe_exit} responses={len(out_lines)}",
        "step": "probe_execution",
        "ts": ts,
        "verdict": "fail",
    }
    print(json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
    sys.exit(8)

fail = 0
for (fname, expected), resp_s in zip(spec, out_lines):
    resp = json.loads(resp_s)
    in_sha = hashlib.sha256((fix / fname).read_bytes()).hexdigest()
    passed = False
    code = 0
    if expected == "ok_count_2":
        passed = resp.get("ok") is True and resp.get("count") == 2
        obs = f"ok={resp.get('ok')} count={resp.get('count')}"
    elif expected == "ok_count_0":
        passed = resp.get("ok") is True and resp.get("count") == 0
        obs = f"ok={resp.get('ok')} count={resp.get('count')}"
    elif expected == "ok_floor_1_10":
        passed = resp.get("ok") is True and resp.get("world_h_min") == "1/10"
        obs = f"ok={resp.get('ok')} world_h_min={resp.get('world_h_min')}"
    elif expected == "ok_roundtrip":
        passed = resp.get("ok") is True and resp.get("round_trip") is True
        obs = f"ok={resp.get('ok')} round_trip={resp.get('round_trip')}"
    elif expected == "refuse_218_exit_8":
        passed = resp.get("ok") is False and resp.get("code") == 218 and resp.get("exit") == 8
        obs = f"ok={resp.get('ok')} code={resp.get('code')} exit={resp.get('exit')}"
        code = int(resp.get("exit", 8))
    elif expected == "refuse_490_exit_3":
        passed = resp.get("ok") is False and resp.get("code") == 490 and resp.get("exit") == 3
        obs = f"ok={resp.get('ok')} code={resp.get('code')} exit={resp.get('exit')}"
        code = int(resp.get("exit", 3))
    else:
        obs = f"unknown expected {expected}"
    if not passed:
        fail = 1
    rec = {
        "bead": "BD-048",
        "exit_code": code,
        "expected": expected,
        "input_sha256": in_sha,
        "observed": obs,
        "step": fname,
        "ts": ts,
        "verdict": "pass" if passed else "fail",
    }
    print(json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False))

sys.exit(8 if fail else 0)
PY
