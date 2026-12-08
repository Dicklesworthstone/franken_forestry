#!/usr/bin/env bash
# BD-116 E2E verification harness for tools/bootchain/bootchain.py (python3 -I, stdlib only).
# Runs all 11 fixture steps against the frozen goldens in tools/bootchain/goldens/ and
# emits one JSON line per step to stdout and e2e/logs/data_bootchain.jsonl.
# Exit 0 iff every step passes; exit 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TOOL="${ROOT}/tools/bootchain/bootchain.py"
GOLD="${ROOT}/tools/bootchain/goldens"
LOG_DIR="${ROOT}/e2e/logs"
LOG_FILE="${LOG_DIR}/data_bootchain.jsonl"
mkdir -p "${LOG_DIR}"
: > "${LOG_FILE}"

TMP="$(mktemp -d)"
trap 'rm -rf "${TMP}"' EXIT

PASS_ALL=1
TS="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

sha_of() {
  python3 -I - "$1" <<'PY'
import hashlib, pathlib, sys
print(hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())
PY
}

emit() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local line
  line="$(python3 -I - "${TS}" "${step}" "${in_sha}" "${expected}" "${observed}" "${verdict}" "${code}" <<'PY'
import json, sys
ts, step, in_sha, expected, observed, verdict, code = sys.argv[1:]
print(json.dumps({
    "ts": ts,
    "bead": "BD-116",
    "step": step,
    "input_sha256": in_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(code),
}, separators=(",", ":")))
PY
)"
  printf '%s\n' "${line}" | tee -a "${LOG_FILE}"
  if [[ "${verdict}" != "pass" ]]; then
    PASS_ALL=0
  fi
}

# 1. golden_write: regenerate into TMP and compare byte-for-byte against frozen goldens.
REGEN="${TMP}/regen"
python3 -I "${TOOL}" write-goldens --out "${REGEN}" >/dev/null
G_SHA="$(sha_of "${GOLD}/golden.ndjson")"
R_SHA="$(sha_of "${REGEN}/golden.ndjson")"
if cmp -s "${GOLD}/golden.ndjson" "${REGEN}/golden.ndjson" && cmp -s "${GOLD}/SHA256SUMS" "${REGEN}/SHA256SUMS"; then
  emit "golden_write" "${G_SHA}" "${G_SHA}" "${R_SHA}" "pass" 0
else
  emit "golden_write" "${G_SHA}" "${G_SHA}" "${R_SHA}" "fail" 8
fi

# 2. golden_verify: exit 0 on frozen golden chain.
set +e
OUT="$(python3 -I "${TOOL}" verify --chain "${GOLD}/golden.ndjson" --info-dir "${GOLD}/info" --bd115-receipts "${GOLD}/bd115_receipts.json" --ids-csv "${GOLD}/ids.csv" 2>&1)"
RC=$?
set -e
if [[ ${RC} -eq 0 ]]; then
  emit "golden_verify" "${G_SHA}" "exit=0" "${OUT}" "pass" 0
else
  emit "golden_verify" "${G_SHA}" "exit=0" "${OUT}" "fail" "${RC}"
fi

# 3-5. neg_seq_gap, neg_broken_prev, neg_edited_line -> FFOREST-REF-218 exit 8.
for neg in neg_seq_gap neg_broken_prev neg_edited_line; do
  NF="${GOLD}/${neg}.ndjson"
  N_SHA="$(sha_of "${NF}")"
  set +e
  NOUT="$(python3 -I "${TOOL}" verify --chain "${NF}" --info-dir "${GOLD}/info" 2>&1)"
  NRC=$?
  set -e
  if [[ ${NRC} -eq 8 ]] && [[ "${NOUT}" == *"FFOREST-REF-218"* ]]; then
    emit "${neg}" "${N_SHA}" '{"code":"FFOREST-REF-218","exit":8}' "${NOUT}" "pass" 0
  else
    emit "${neg}" "${N_SHA}" '{"code":"FFOREST-REF-218","exit":8}' "rc=${NRC}:${NOUT}" "fail" 8
  fi
done

# 6. late_receipt -> FFOREST-REF-225 listed, exit 0.
LF="${GOLD}/neg_late_receipt.ndjson"
L_SHA="$(sha_of "${LF}")"
set +e
LOUT="$(python3 -I "${TOOL}" verify --chain "${LF}" --info-dir "${GOLD}/info" --availability "${GOLD}/availability.json" 2>&1)"
LRC=$?
set -e
if [[ ${LRC} -eq 0 ]] && [[ "${LOUT}" == *"FFOREST-REF-225"* ]]; then
  emit "late_receipt" "${L_SHA}" '{"code":"FFOREST-REF-225"}' "${LOUT}" "pass" 0
else
  emit "late_receipt" "${L_SHA}" '{"code":"FFOREST-REF-225"}' "rc=${LRC}:${LOUT}" "fail" 8
fi

# 7. info_files: every info/<hex>.json exists and matches SHA256SUMS.
if (cd "${GOLD}" && python3 -I - <<'PY'
import hashlib, pathlib, sys
for line in pathlib.Path("SHA256SUMS").read_text(encoding="utf-8").splitlines():
    hx, rel = line.split("  ", 1)
    assert hashlib.sha256(pathlib.Path(rel).read_bytes()).hexdigest() == hx, rel
info_files = list(pathlib.Path("info").glob("*.json"))
assert len(info_files) == 2
PY
); then
  emit "info_files" "$(sha_of "${GOLD}/SHA256SUMS")" "all info/*.json & SHA256SUMS valid" "ok" "pass" 0
else
  emit "info_files" "$(sha_of "${GOLD}/SHA256SUMS")" "all info/*.json & SHA256SUMS valid" "mismatch" "fail" 8
fi

# 8. archive_drill: 7 outputs per lane, reproduces frozen report digest.
SPANS="${TMP}/spans.json"
printf '{"bc.bcts.auction":1,"tx.ttpt.pine_saw":5,"us.bls.wpu0811":10}' > "${SPANS}"
DRILL_OUT="${TMP}/drill.json"
python3 -I "${TOOL}" archive-drill \
  --archive-dir "${GOLD}/archive" \
  --ids-csv "${GOLD}/ids.csv" \
  --bd115-receipts "${GOLD}/bd115_receipts.json" \
  --spans-json "${SPANS}" \
  --out "${DRILL_OUT}" >/dev/null
EXP_D_SHA="$(sha_of "${GOLD}/archive_drill_report.golden.json")"
OBS_D_SHA="$(sha_of "${DRILL_OUT}")"
if [[ "${EXP_D_SHA}" == "${OBS_D_SHA}" ]]; then
  emit "archive_drill" "${EXP_D_SHA}" "${EXP_D_SHA}" "${OBS_D_SHA}" "pass" 0
else
  emit "archive_drill" "${EXP_D_SHA}" "${EXP_D_SHA}" "${OBS_D_SHA}" "fail" 8
fi

# 9. no_prospective_spend: drill runs inside directory with zero chain file & reports 0 spent.
if python3 -I - "${DRILL_OUT}" <<'PY'
import json, pathlib, sys
d = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
assert d["prospective_resolutions_spent"] == 0
for lane in ("tx.ttpt.pine_saw", "bc.bcts.auction", "us.bls.wpu0811"):
    row = d["lanes"][lane]
    for k in ("n", "sd_d", "max_abs_d_over_sd", "out_of_span_rate", "quarter_design", "rho_hat", "rho_upper"):
        assert k in row and row[k] is not None, (lane, k)
PY
then
  emit "no_prospective_spend" "${OBS_D_SHA}" "prospective_resolutions_spent=0" "0" "pass" 0
else
  emit "no_prospective_spend" "${OBS_D_SHA}" "prospective_resolutions_spent=0" "failed" "fail" 8
fi

# 10. daily_push: push to local bare fixture remote, collect synthetic GitReceive token, verify manifest.
BARE="${TMP}/remote.git"
WORK="${TMP}/work"
git init --bare -q "${BARE}"
git init -q "${WORK}"
git -C "${WORK}" config user.email "fixture@example.invalid"
git -C "${WORK}" config user.name "Fixture Owner"
git -C "${WORK}" remote add origin "${BARE}"
# Start with the 5 forecast lines (before receipt).
python3 -I - "${GOLD}/golden.ndjson" "${WORK}/chain.ndjson" <<'PY'
import pathlib, sys
lines = pathlib.Path(sys.argv[1]).read_bytes().splitlines()
pathlib.Path(sys.argv[2]).write_bytes(b"\n".join(lines[:5]) + b"\n")
PY
cp -R "${GOLD}/info" "${WORK}/info"
HOOK="${TMP}/token_hook.py"
cat > "${HOOK}" <<'PY'
import hashlib, json, pathlib, sys
sys.path.insert(0, str(pathlib.Path(sys.argv[1])))
from bootchain import encode_git_receive_token
manifest_hex, commit_id, refname = sys.argv[2], sys.argv[3], sys.argv[4]
ts = 1_772_319_600_000_000
tok = encode_git_receive_token(
    manifest_hex, commit_id, refname, ts,
    hashlib.sha256(b"fixture-hook-key").hexdigest(),
    b"\x55" * 64,
)
print(json.dumps({"token_hex": tok.hex(), "at_lo_us": ts - 1_000_000, "at_hi_us": ts}))
PY
PUSH_OUT="$(python3 -I "${TOOL}" daily-push \
  --repo "${WORK}" \
  --chain-rel "chain.ndjson" \
  --remote "origin" \
  --refname "refs/heads/bootchain" \
  --token-hook python3 -I "${HOOK}" "${ROOT}/tools/bootchain")"
if python3 -I "${TOOL}" verify --chain "${WORK}/chain.ndjson" --info-dir "${WORK}/info" >/dev/null; then
  emit "daily_push" "$(sha_of "${WORK}/chain.ndjson")" "verified manifest after push" "${PUSH_OUT}" "pass" 0
else
  emit "daily_push" "$(sha_of "${WORK}/chain.ndjson")" "verified manifest after push" "verify_failed" "fail" 8
fi

# 11. archive_inputs: planted non-BD-115 digest gives FFOREST-REF-218 exit 8.
BAD_ARCH="${TMP}/bad_archive"
mkdir -p "${BAD_ARCH}"
cp "${GOLD}/archive/"*.csv "${BAD_ARCH}/"
python3 -I - "${BAD_ARCH}/tx.ttpt.pine_saw.csv" <<'PY'
import pathlib, sys
p = pathlib.Path(sys.argv[1])
txt = p.read_text(encoding="utf-8")
lines = txt.splitlines()
parts = lines[1].split(",")
parts[6] = "f" * 64
lines[1] = ",".join(parts)
p.write_text("\n".join(lines) + "\n", encoding="utf-8")
PY
set +e
BOUT="$(python3 -I "${TOOL}" archive-drill --archive-dir "${BAD_ARCH}" --ids-csv "${GOLD}/ids.csv" --bd115-receipts "${GOLD}/bd115_receipts.json" 2>&1)"
BRC=$?
set -e
if [[ ${BRC} -eq 8 ]] && [[ "${BOUT}" == *"FFOREST-REF-218"* ]]; then
  emit "archive_inputs" "$(sha_of "${BAD_ARCH}/tx.ttpt.pine_saw.csv")" '{"code":"FFOREST-REF-218","exit":8}' "${BOUT}" "pass" 0
else
  emit "archive_inputs" "$(sha_of "${BAD_ARCH}/tx.ttpt.pine_saw.csv")" '{"code":"FFOREST-REF-218","exit":8}' "rc=${BRC}:${BOUT}" "fail" 8
fi

if [[ ${PASS_ALL} -eq 1 ]]; then
  exit 0
fi
exit 8
