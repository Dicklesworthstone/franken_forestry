#!/usr/bin/env bash
# BD-059 e2e: WP-01 exit verification — verifies clean tree, GATE-TIME-01/GATE-UNIT-01/GATE-CLAIM-01
# exports, xtask check-contracts/check-refusals/check-claims/check-caps, xtask api-listing listings
# and CONTRACT.md digests, staged close reason, and WP-01 closed-bead check-close-reasons.
# Usage: bash e2e/wp01_exit.sh > target/e2e/wp01_exit.ndjson
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

XTASK_BIN="${FFOREST_XTASK_BIN:-xtask}"

emit() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 - "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
step, sha, expected, observed, verdict, rc = sys.argv[1:7]
print(json.dumps({
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-059",
    "step": step,
    "input_sha256": sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}, separators=(",", ":")))
PY
}

FAIL=0
TMPDIR_WORK="$(mktemp -d)"
trap 'rm -rf "$TMPDIR_WORK"' EXIT

# 1. Assert a clean tree.
DIRTY="$(git status --porcelain --untracked-files=all || true)"
HEAD_SHA="$(git rev-parse HEAD)"
if [ -z "$DIRTY" ]; then
  emit "clean_tree" "$HEAD_SHA" "clean checkout" "clean checkout" "pass" 0
else
  emit "clean_tree" "$HEAD_SHA" "clean checkout" "dirty checkout" "fail" 8
  FAIL=1
fi

# 2. Verify newest FMT-GATEREC-1 export for GATE-TIME-01, GATE-UNIT-01, and GATE-CLAIM-01.
GATE_IDS=()
for pair in "GATE-TIME-01:BD-053:time" "GATE-UNIT-01:BD-054:units" "GATE-CLAIM-01:BD-055:claim"; do
  IFS=':' read -r GATE BEAD SCOPE <<< "$pair"
  LATEST="$(ls -t "docs/delivery/gates/${GATE}"/*.json 2>/dev/null | head -n 1 || true)"
  if [ -z "$LATEST" ]; then
    emit "gate_export_${GATE}" "$HEAD_SHA" "verified Pass M0 ${BEAD} export" "missing export under docs/delivery/gates/${GATE}/" "fail" 8
    FAIL=1
    continue
  fi
  REC_SHA="$(shasum -a 256 "$LATEST" | awk '{print $1}')"
  set +e
  VER_OUT="$("$XTASK_BIN" gate verify "$LATEST" 2>&1)"
  VER_RC=$?
  set -e
  META_CHECK="$(python3 - "$LATEST" "$BEAD" "$SCOPE" <<'PY'
import json, pathlib, sys
rec = json.loads(pathlib.Path(sys.argv[1]).read_text())
want_bead, want_scope = sys.argv[2], sys.argv[3]
ok = (
    rec.get("verdict") == "Pass"
    and rec.get("milestone") == "M0"
    and rec.get("bead") == want_bead
    and rec.get("scope") == want_scope
    and rec.get("exit_code") == 0
)
gid = pathlib.Path(sys.argv[1]).stem
print(("OK:" if ok else "BAD:") + f"id={gid} verdict={rec.get('verdict')} milestone={rec.get('milestone')} scope={rec.get('scope')} bead={rec.get('bead')}")
PY
)"
  if [ "$VER_RC" -eq 0 ] && [[ "$META_CHECK" == OK:* ]]; then
    GATE_IDS+=("$(basename "$LATEST" .json)")
    emit "gate_export_${GATE}" "$REC_SHA" "GateRecordId verified, verdict=Pass, milestone=M0, scope=${SCOPE}, bead=${BEAD}" "${META_CHECK}" "pass" 0
  else
    emit "gate_export_${GATE}" "$REC_SHA" "GateRecordId verified, verdict=Pass, milestone=M0, scope=${SCOPE}, bead=${BEAD}" "verify_rc=${VER_RC} ${META_CHECK} ${VER_OUT}" "fail" 8
    FAIL=1
  fi
done

# 3. Run xtask check-contracts, check-refusals, check-claims, and check-caps.
for chk in check-contracts check-refusals check-claims check-caps; do
  set +e
  CHK_OUT="$("$XTASK_BIN" "$chk" 2>&1)"
  CHK_RC=$?
  set -e
  if [ "$CHK_RC" -eq 0 ]; then
    emit "xtask_${chk}" "$HEAD_SHA" "exit 0" "$(printf '%s' "$CHK_OUT" | tail -n 1)" "pass" 0
  else
    emit "xtask_${chk}" "$HEAD_SHA" "exit 0" "$(printf '%s' "$CHK_OUT" | tail -n 3 | tr '\n' ' ')" "fail" "$CHK_RC"
    FAIL=1
  fi
done

# 4. Run xtask api-listing for fforest-core and fforest-claim and compare against CONTRACT.md blocks.
for krate in fforest-core fforest-claim; do
  OUT_FILE="${TMPDIR_WORK}/${krate}.listing"
  set +e
  "$XTASK_BIN" api-listing "$krate" --root "$ROOT" > "$OUT_FILE" 2>"${TMPDIR_WORK}/${krate}.err"
  LIST_RC=$?
  set -e
  if [ "$LIST_RC" -ne 0 ]; then
    emit "api_listing_compare_${krate}" "$HEAD_SHA" "listing matches CONTRACT.md" "$(cat "${TMPDIR_WORK}/${krate}.err" | tr '\n' ' ')" "fail" "$LIST_RC"
    FAIL=1
    continue
  fi
  LIST_SHA="$(shasum -a 256 "$OUT_FILE" | awk '{print $1}')"
  CMP_MSG="$(python3 - "$ROOT/crates/${krate}/CONTRACT.md" "$OUT_FILE" "$krate" "$ROOT/crates/fforest-core/src/authz/CONTRACT.md" <<'PY'
import pathlib, sys
contract = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
live = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
krate = sys.argv[3]
authz_path = pathlib.Path(sys.argv[4])

def extract_block(md: str) -> str:
    in_sec = False
    in_blk = False
    buf = []
    for line in md.splitlines():
        if line.startswith("## "):
            in_sec = (line == "## Public types and formats")
        if not in_sec:
            continue
        if not in_blk and line.strip() == "```api-listing":
            in_blk = True
            continue
        if in_blk and line.strip() == "```":
            return "\n".join(buf) + ("\n" if buf else "")
        if in_blk:
            buf.append(line)
    return ""

embedded = extract_block(contract)
if embedded != live:
    print(f"BAD:embedded({len(embedded)}B)!=live({len(live)}B)")
    sys.exit(0)
if krate == "fforest-core":
    authz_md = authz_path.read_text(encoding="utf-8")
    authz_emb = extract_block(authz_md)
    authz_live = "".join(
        l + "\n" for l in live.splitlines()
        if len(l.split(" ", 2)) >= 2 and (l.split(" ", 2)[1] == "fforest_core::authz" or l.split(" ", 2)[1].startswith("fforest_core::authz::"))
    )
    if authz_emb != authz_live:
        print(f"BAD:authz_slice_mismatch({len(authz_emb)}B!={len(authz_live)}B)")
        sys.exit(0)
print(f"OK:lines={len(live.splitlines())}")
PY
)"
  if [[ "$CMP_MSG" == OK:* ]]; then
    emit "api_listing_compare_${krate}" "$LIST_SHA" "live listing matches CONTRACT.md" "${CMP_MSG} sha256:${LIST_SHA}" "pass" 0
  else
    emit "api_listing_compare_${krate}" "$LIST_SHA" "live listing matches CONTRACT.md" "$CMP_MSG" "fail" 8
    FAIL=1
  fi
done

# 5. Run xtask api-listing --check and record each crate's sha256:<hex>.
set +e
CHECK_OUT="$("$XTASK_BIN" api-listing --check --root "$ROOT" 2>&1)"
CHECK_RC=$?
set -e
CHECK_SHA="$(printf '%s' "$CHECK_OUT" | shasum -a 256 | awk '{print $1}')"
if [ "$CHECK_RC" -eq 0 ]; then
  emit "api_listing_check" "$CHECK_SHA" "exit 0 with core & claim sha256 digests" "$(printf '%s' "$CHECK_OUT" | tr '\n' '; ')" "pass" 0
else
  emit "api_listing_check" "$CHECK_SHA" "exit 0 with core & claim sha256 digests" "$(printf '%s' "$CHECK_OUT" | tr '\n' ' ')" "fail" "$CHECK_RC"
  FAIL=1
fi

# 6. Run xtask check-close-reasons on a staged BD-059 close reason in a scratch root.
STAGED_ROOT="${TMPDIR_WORK}/staged_root"
mkdir -p "${STAGED_ROOT}/docs/delivery/artifacts"
printf '%s\n' "$CHECK_OUT" > "${TMPDIR_WORK}/api_check.out"
STAGED_B3="$(b3sum --no-names "${TMPDIR_WORK}/api_check.out")"
cp "${TMPDIR_WORK}/api_check.out" "${STAGED_ROOT}/docs/delivery/artifacts/${STAGED_B3}"
ln -s "$ROOT/registries" "${STAGED_ROOT}/registries"
ln -s "$ROOT/docs/delivery/gates" "${STAGED_ROOT}/docs/delivery/gates"
STAGED_JSONL="${TMPDIR_WORK}/staged_close.jsonl"
python3 - "$STAGED_JSONL" "$STAGED_B3" "$CHECK_OUT" "${GATE_IDS[*]:-none}" <<'PY'
import json, sys
out_path, b3, check_out, gids = sys.argv[1:5]
lines = " ".join(l.strip() for l in check_out.splitlines() if l.strip())
reason = f'output={b3} command=["xtask","api-listing","--check"] {lines} gates=[{gids}]'
row = {
    "id": "ff-bd-059-v4a",
    "external_ref": "BD-059",
    "status": "closed",
    "close_reason": reason,
}
with open(out_path, "w", encoding="utf-8") as f:
    f.write(json.dumps(row) + "\n")
PY
set +e
STAGED_OUT="$("$XTASK_BIN" check-close-reasons --root "$STAGED_ROOT" --issues "$STAGED_JSONL" 2>&1)"
STAGED_RC=$?
set -e
if [ "$STAGED_RC" -eq 0 ]; then
  emit "staged_close_reason" "$STAGED_B3" "exit 0 on staged BD-059 close reason" "$(printf '%s' "$STAGED_OUT" | tail -n 1)" "pass" 0
else
  emit "staged_close_reason" "$STAGED_B3" "exit 0 on staged BD-059 close reason" "$(printf '%s' "$STAGED_OUT" | tr '\n' ' ')" "fail" "$STAGED_RC"
  FAIL=1
fi

# 7. Run xtask check-close-reasons over closed JSONL rows of every WP-01 bead.
WP01_JSONL="${TMPDIR_WORK}/wp01_beads.jsonl"
python3 - "$ROOT/.beads/issues.jsonl" "$WP01_JSONL" <<'PY'
import json, pathlib, sys
wp01 = {f"BD-{n:03d}" for n in range(30, 60)} | {"BD-653", "BD-654", "BD-700", "BD-733", "BD-734", "BD-813"}
src, dst = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
out = []
for line in src.read_text(encoding="utf-8").splitlines():
    if not line.strip():
        continue
    row = json.loads(line)
    if row.get("external_ref") in wp01:
        out.append(line)
dst.write_text("\n".join(out) + ("\n" if out else ""), encoding="utf-8")
PY
WP01_SHA="$(shasum -a 256 "$WP01_JSONL" | awk '{print $1}')"
set +e
WP01_OUT="$("$XTASK_BIN" check-close-reasons --root "$ROOT" --issues "$WP01_JSONL" 2>&1)"
WP01_RC=$?
set -e
if [ "$WP01_RC" -eq 0 ]; then
  emit "wp01_close_reasons" "$WP01_SHA" "exit 0 over WP-01 closed rows" "$(printf '%s' "$WP01_OUT" | tail -n 1)" "pass" 0
else
  emit "wp01_close_reasons" "$WP01_SHA" "exit 0 over WP-01 closed rows" "$(printf '%s' "$WP01_OUT" | tail -n 3 | tr '\n' ' ')" "fail" "$WP01_RC"
  FAIL=1
fi

exit "$FAIL"
