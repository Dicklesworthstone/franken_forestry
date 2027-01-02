#!/usr/bin/env bash
# e2e/wp14_card_contribute.sh: BD-452 M1 `substrate card contribute --prepare` E2E script.
# Run inside `xtask ci` on dsr (or with prebuilt XTASK_BIN and PROBE_BIN).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${E2E_LOG:-${ROOT}/target/e2e/BD-452.jsonl}"
mkdir -p "$(dirname "${OUT}")"
: > "${OUT}"

XTASK_BIN="${FFOREST_XTASK_BIN:-${XTASK_BIN:-${ROOT}/target/debug/xtask}}"
PROBE_BIN="${FFOREST_CONTRIBUTE_PROBE_BIN:-${PROBE_BIN:-${ROOT}/target/debug/examples/card_contribute_probe}}"
PIN="${PIN:-f2cc89fb856c8a187c5ff93f786ab399ffb9fa87}"
WORLD="shadow:bd452-e2e"

if [[ ! -x "${XTASK_BIN}" || ! -x "${PROBE_BIN}" ]]; then
  echo "missing XTASK_BIN=${XTASK_BIN} or PROBE_BIN=${PROBE_BIN}; build via rch first" >&2
  exit 5
fi

sha_concat() {
  if command -v shasum >/dev/null 2>&1; then
    cat "$@" | shasum -a 256 | awk '{print $1}'
  else
    cat "$@" | sha256sum | awk '{print $1}'
  fi
}

log_step() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  printf '{"ts":"%s","bead":"BD-452","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${in_sha}" "${expected}" "${observed}" "${verdict}" "${code}" >> "${OUT}"
  if [[ "${verdict}" != "pass" ]]; then
    echo "BD-452 step ${step} FAILED: expected=${expected} observed=${observed} exit=${code}" >&2
    exit 8
  fi
}

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/fforest-bd452.XXXXXX")"
trap 'rm -rf "${SCRATCH}"' EXIT

setup_scratch_repo() {
  local dest="$1"
  mkdir -p "${dest}/registries" "${dest}/corpus/fsim-seed-v1" "${dest}/corpus/twins" "${dest}/store"
  cp "${ROOT}/franken-stack.lock" "${dest}/franken-stack.lock"
  cp "${ROOT}/registries/upstream_asks.toml" "${dest}/registries/upstream_asks.toml"
  cp "${ROOT}/registries/card_conventions.toml" "${dest}/registries/card_conventions.toml"
  cp -R "${ROOT}/corpus/fsim-seed-v1/${PIN}" "${dest}/corpus/fsim-seed-v1/${PIN}"
  cp -R "${ROOT}/corpus/twins/pine-loblolly-fpl-gtr282-twin" "${dest}/corpus/twins/pine-loblolly-fpl-gtr282-twin"
}

snapshot_dir() {
  local dir="$1"
  python3 - "$dir" <<'PY'
import hashlib, os, sys
base = sys.argv[1]
rows = []
for r, _, files in os.walk(base):
    for f in files:
        p = os.path.join(r, f)
        rel = os.path.relpath(p, base).replace("\\", "/")
        h = hashlib.sha256(open(p, "rb").read()).hexdigest()
        rows.append(f"{rel} {h}")
for line in sorted(rows):
    print(line)
PY
}

# Step 1: row_registered
IN1="$(sha_concat "${ROOT}/registries/verbs.toml")"
set +e
OUT1="$("${XTASK_BIN}" check-verbs --static --root "${ROOT}" 2>&1)"
RC1=$?
set -e
if [[ ${RC1} -eq 0 ]] && grep -q 'name = "substrate card contribute"' "${ROOT}/registries/verbs.toml"; then
  log_step "row_registered" "${IN1}" "exit=0+row_present" "exit=0" "pass" 0
else
  printf '%s\n' "${OUT1}" >&2
  log_step "row_registered" "${IN1}" "exit=0+row_present" "exit=${RC1}" "fail" "${RC1}"
fi

# Prepare isolated scratch repo for steps 2-6
REPO="${SCRATCH}/repo"
setup_scratch_repo "${REPO}"
BEFORE_SNAP="${SCRATCH}/before.snap"
snapshot_dir "${REPO}" > "${BEFORE_SNAP}"

IN_LOB="$(sha_concat "${REPO}/corpus/twins/pine-loblolly-fpl-gtr282-twin/manifest.tsv" "${REPO}/corpus/twins/pine-loblolly-fpl-gtr282-twin/properties.tsv" "${REPO}/registries/upstream_asks.toml")"

# Step 2: contribute_prepare
set +e
OUT2="$(FFOREST_ROOT="${REPO}" FFOREST_STORE="${REPO}/store" "${PROBE_BIN}" --prepare pine-loblolly-fpl-gtr282 --world "${WORLD}" --json 2>&1)"
RC2=$?
set -e
PATCH_PATH="$(python3 -c 'import json,sys; d=json.loads(sys.argv[1]); print(d.get("patch_path",""))' "${OUT2}" 2>/dev/null || true)"
PATCH_SHA="$(python3 -c 'import json,sys; d=json.loads(sys.argv[1]); print(d.get("patch_sha256",""))' "${OUT2}" 2>/dev/null || true)"
if [[ ${RC2} -eq 0 ]] && [[ "${PATCH_PATH}" == "outbox/upstream/frankensim/UA-FSIM-1/${PATCH_SHA}.patch" ]] && [[ -f "${REPO}/${PATCH_PATH}" ]]; then
  DISK_SHA="$(sha_concat "${REPO}/${PATCH_PATH}")"
  if [[ "${DISK_SHA}" == "${PATCH_SHA}" ]]; then
    log_step "contribute_prepare" "${IN_LOB}" "outbox_path+sha256" "${PATCH_SHA}" "pass" 0
  else
    log_step "contribute_prepare" "${IN_LOB}" "sha256_match" "mismatch" "fail" 8
  fi
else
  printf '%s\n' "${OUT2}" >&2
  log_step "contribute_prepare" "${IN_LOB}" "outbox_path+sha256" "exit=${RC2}" "fail" "${RC2}"
fi

# Step 3: contribute_prepare_again (idempotency pack+pin)
set +e
OUT3="$(FFOREST_ROOT="${REPO}" FFOREST_STORE="${REPO}/store" "${PROBE_BIN}" --prepare pine-loblolly-fpl-gtr282 --world "${WORLD}" --json 2>&1)"
RC3=$?
set -e
PATCH_SHA3="$(python3 -c 'import json,sys; d=json.loads(sys.argv[1]); print(d.get("patch_sha256",""))' "${OUT3}" 2>/dev/null || true)"
HIT3="$(python3 -c 'import json,sys; d=json.loads(sys.argv[1]); print(str(d.get("idempotent_hit","")).lower())' "${OUT3}" 2>/dev/null || true)"
if [[ ${RC3} -eq 0 ]] && [[ "${PATCH_SHA3}" == "${PATCH_SHA}" ]] && [[ "${HIT3}" == "true" ]]; then
  log_step "contribute_prepare_again" "${IN_LOB}" "same_sha+idempotent_hit" "${PATCH_SHA3}" "pass" 0
else
  printf '%s\n' "${OUT3}" >&2
  log_step "contribute_prepare_again" "${IN_LOB}" "same_sha+idempotent_hit" "exit=${RC3},hit=${HIT3}" "fail" 8
fi

# Step 4: dry_run (fresh scratch repo; expected no new file)
REPO_DRY="${SCRATCH}/repo_dry"
setup_scratch_repo "${REPO_DRY}"
DRY_BEFORE="${SCRATCH}/dry_before.snap"
DRY_AFTER="${SCRATCH}/dry_after.snap"
snapshot_dir "${REPO_DRY}" > "${DRY_BEFORE}"
set +e
OUT4="$(FFOREST_ROOT="${REPO_DRY}" FFOREST_STORE="${REPO_DRY}/store" "${PROBE_BIN}" --prepare pine-loblolly-fpl-gtr282 --dry-run --world "${WORLD}" --json 2>&1)"
RC4=$?
set -e
snapshot_dir "${REPO_DRY}" > "${DRY_AFTER}"
if [[ ${RC4} -eq 0 ]] && cmp -s "${DRY_BEFORE}" "${DRY_AFTER}" && [[ ! -d "${REPO_DRY}/outbox" ]]; then
  log_step "dry_run" "${IN_LOB}" "exit=0+no_writes" "unchanged" "pass" 0
else
  printf '%s\n' "${OUT4}" >&2
  log_step "dry_run" "${IN_LOB}" "exit=0+no_writes" "exit=${RC4}" "fail" 8
fi

# Step 5: outbox_only (diff BEFORE_SNAP vs AFTER_SNAP on REPO)
AFTER_SNAP="${SCRATCH}/after.snap"
snapshot_dir "${REPO}" > "${AFTER_SNAP}"
DIFF_FILES="$(comm -13 "${BEFORE_SNAP}" "${AFTER_SNAP}" | awk '{print $1}')"
REMOVED_FILES="$(comm -23 "${BEFORE_SNAP}" "${AFTER_SNAP}" | awk '{print $1}')"
if [[ "${DIFF_FILES}" == "${PATCH_PATH}" ]] && [[ -z "${REMOVED_FILES}" ]]; then
  log_step "outbox_only" "${IN_LOB}" "only_outbox_changed" "${DIFF_FILES}" "pass" 0
else
  log_step "outbox_only" "${IN_LOB}" "only_outbox_changed" "diff=${DIFF_FILES},removed=${REMOVED_FILES}" "fail" 8
fi

# Step 6: twin_marks_stripped
PATCH_FILE="${REPO}/${PATCH_PATH}"
if grep -q $'^+pack_id\tpine-loblolly-fpl-gtr282$' "${PATCH_FILE}" \
   && ! grep -q $'^+twin_of\t' "${PATCH_FILE}" \
   && grep -q 'UNCOMPILED' "${PATCH_FILE}"; then
  log_step "twin_marks_stripped" "${PATCH_SHA}" "upstream_pack_id+no_twin_of" "verified" "pass" 0
else
  log_step "twin_marks_stripped" "${PATCH_SHA}" "upstream_pack_id+no_twin_of" "failed" "fail" 8
fi

# patch_applies: the patch is one a maintainer can apply, to a tree that has none of its files
APPLY="${SCRATCH}/apply"
mkdir -p "${APPLY}"
set +e
git -C "${APPLY}" init -q && OUT_APPLY="$(git -C "${APPLY}" apply --check "${PATCH_FILE}" 2>&1)"
RC_APPLY=$?
set -e
if [[ ${RC_APPLY} -eq 0 ]]; then
  log_step "patch_applies" "${PATCH_SHA}" "git_apply_check=0" "exit=0" "pass" 0
else
  printf '%s\n' "${OUT_APPLY:-}" >&2
  log_step "patch_applies" "${PATCH_SHA}" "git_apply_check=0" "exit=${RC_APPLY}" "fail" 8
fi

# Step 7: malformed_draft_539
REPO_BAD="${SCRATCH}/repo_bad"
setup_scratch_repo "${REPO_BAD}"
mkdir -p "${REPO_BAD}/bad_draft"
printf 'corrupt-manifest-header\n' > "${REPO_BAD}/bad_draft/manifest.tsv"
printf 'frankensim.matdb-source.v1\n' > "${REPO_BAD}/bad_draft/properties.tsv"
IN7="$(sha_concat "${REPO_BAD}/bad_draft/manifest.tsv" "${REPO_BAD}/bad_draft/properties.tsv")"
set +e
OUT7="$(FFOREST_ROOT="${REPO_BAD}" FFOREST_STORE="${REPO_BAD}/store" "${PROBE_BIN}" --prepare pine-loblolly-fpl-gtr282 --draft "${REPO_BAD}/bad_draft" --world "${WORLD}" --json 2>&1)"
RC7=$?
set -e
if [[ ${RC7} -eq 8 ]] && [[ "${OUT7}" == *'"code":"FFOREST-REF-539"'* ]] && [[ ! -d "${REPO_BAD}/outbox" ]]; then
  log_step "malformed_draft_539" "${IN7}" "exit=8+539+no_writes" "exit=8,539" "pass" 0
else
  printf '%s\n' "${OUT7}" >&2
  log_step "malformed_draft_539" "${IN7}" "exit=8+539+no_writes" "exit=${RC7}" "fail" 8
fi

# Step 8: sent_without_time_218 (BD-454 decoder via xtask check-registries)
REPO_SENT="${SCRATCH}/repo_sent"
mkdir -p "${REPO_SENT}/registries" "${REPO_SENT}/corpus/twins" "${REPO_SENT}/planning"
cp -R "${ROOT}/planning/plan_parts" "${REPO_SENT}/planning/plan_parts"
cp "${ROOT}/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md" "${REPO_SENT}/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md"
cp -R "${ROOT}/registries/." "${REPO_SENT}/registries/"
cp -R "${ROOT}/corpus/twins/." "${REPO_SENT}/corpus/twins/"
# Control: the unmodified copy passes, so the refusal below comes from the planted row alone.
if ! OUT8="$("${XTASK_BIN}" check-registries --root "${REPO_SENT}" 2>&1)"; then
  printf '%s\n' "${OUT8}" >&2
  log_step "sent_without_time_218" "-" "control exit=0" "control refused" "fail" 8
fi
python3 - "${REPO_SENT}/registries/upstream_asks.toml" <<'PY'
import sys
p = sys.argv[1]
txt = open(p, "r", encoding="utf-8").read()
start = txt.index('id = "UA-FSIM-1"')
end = txt.index("[[ask]]", start)
row = txt[start:end]
assert row.count('status = "Drafted"') == 1, row
open(p, "w", encoding="utf-8").write(txt[:start] + row.replace('status = "Drafted"', 'status = "Sent"') + txt[end:])
PY
IN8="$(sha_concat "${REPO_SENT}/registries/upstream_asks.toml")"
set +e
OUT8="$("${XTASK_BIN}" check-registries --root "${REPO_SENT}" 2>&1)"
RC8=$?
set -e
if [[ ${RC8} -eq 8 ]] && [[ "${OUT8}" == *'FFOREST-REF-218'*'`UA-FSIM-1` field `sent`'* ]]; then
  log_step "sent_without_time_218" "${IN8}" "exit=8+218" "exit=8,218" "pass" 0
else
  printf '%s\n' "${OUT8}" >&2
  log_step "sent_without_time_218" "${IN8}" "exit=8+218" "exit=${RC8}" "fail" 8
fi

exit 0
