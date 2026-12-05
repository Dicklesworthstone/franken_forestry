#!/usr/bin/env bash
# e2e/wp14_cards_sync.sh: BD-448 FMT-CARDPIN-1 and xtask cards sync/verify E2E script.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${ROOT}/target/e2e"
OUT="${OUT_DIR}/BD-448.jsonl"
mkdir -p "${OUT_DIR}"
: > "${OUT}"

XTASK_BIN="${XTASK_BIN:-${ROOT}/target/debug/xtask}"
if [[ ! -x "${XTASK_BIN}" ]]; then
  echo "missing executable XTASK_BIN=${XTASK_BIN}; build xtask via rch first" >&2
  exit 5
fi

PIN="${PIN:-f2cc89fb856c8a187c5ff93f786ab399ffb9fa87}"
ORIGIN="${ORIGIN:-${ROOT}/target/xtask/origins/frankensim.git}"
SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/fforest-bd448.XXXXXX")"
trap 'rm -rf "${SCRATCH}"' EXIT

sha_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$@" | awk '{print $1}' | paste -sd, -
  else
    sha256sum "$@" | awk '{print $1}' | paste -sd, -
  fi
}

log_step() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  printf '{"ts":"%s","bead":"BD-448","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${in_sha}" "${expected}" "${observed}" "${verdict}" "${code}" >> "${OUT}"
  if [[ "${verdict}" != "pass" ]]; then
    echo "BD-448 step ${step} FAILED: expected=${expected} observed=${observed} exit=${code}" >&2
    exit 1
  fi
}

# Step 1: sync
set +e
sync_out="$("${XTASK_BIN}" cards sync --pin "${PIN}" --origin "${ORIGIN}" --root "${SCRATCH}" 2>&1)"
rc=$?
set -e
cp_json="${SCRATCH}/corpus/fsim-seed-v1/${PIN}/cardpin.json"
in_sha="$(sha_file "${cp_json}" 2>/dev/null || echo none)"
if [[ $rc -eq 0 && -f "${cp_json}" ]]; then
  log_step "sync" "${in_sha}" "exit=0" "exit=${rc}" "pass" "$rc"
else
  log_step "sync" "${in_sha}" "exit=0" "exit=${rc}" "fail" "$rc"
fi

# Step 2: count_files (72)
file_count="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(len(d["files"]))' "${cp_json}")"
if [[ "${file_count}" == "72" ]]; then
  log_step "count_files" "${in_sha}" "72" "${file_count}" "pass" 0
else
  log_step "count_files" "${in_sha}" "72" "${file_count}" "fail" 1
fi

# Step 3: verify_clean
set +e
ver_out="$("${XTASK_BIN}" cards verify --pin "${PIN}" --origin "${ORIGIN}" --root "${SCRATCH}" 2>&1)"
rc=$?
set -e
if [[ $rc -eq 0 ]]; then
  log_step "verify_clean" "${in_sha}" "exit=0" "exit=${rc}" "pass" "$rc"
else
  log_step "verify_clean" "${in_sha}" "exit=0" "exit=${rc}" "fail" "$rc"
fi

# Step 4: planted_byte (exit 6, 530)
target="${SCRATCH}/corpus/fsim-seed-v1/${PIN}/data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv"
cp "${target}" "${SCRATCH}/backup.tsv"
printf '\n' >> "${target}"
set +e
pb_out="$("${XTASK_BIN}" cards verify --pin "${PIN}" --root "${SCRATCH}" 2>&1)"
rc=$?
set -e
mv "${SCRATCH}/backup.tsv" "${target}"
if [[ $rc -eq 6 && "${pb_out}" == *"FFOREST-REF-530"* ]]; then
  log_step "planted_byte" "${in_sha}" "exit=6,530" "exit=${rc}" "pass" "$rc"
else
  log_step "planted_byte" "${in_sha}" "exit=6,530" "exit=${rc}" "fail" "$rc"
fi

# Step 5: planted_extra_file (exit 6, 530)
extra="${SCRATCH}/corpus/fsim-seed-v1/${PIN}/unlisted.tsv"
printf 'stray\n' > "${extra}"
set +e
pe_out="$("${XTASK_BIN}" cards verify --pin "${PIN}" --root "${SCRATCH}" 2>&1)"
rc=$?
set -e
rm -f "${extra}"
if [[ $rc -eq 6 && "${pe_out}" == *"FFOREST-REF-530"* ]]; then
  log_step "planted_extra_file" "${in_sha}" "exit=6,530" "exit=${rc}" "pass" "$rc"
else
  log_step "planted_extra_file" "${in_sha}" "exit=6,530" "exit=${rc}" "fail" "$rc"
fi

# Step 6: abbrev_rev (exit 8, 529)
set +e
ab_out="$("${XTASK_BIN}" cards sync --pin "${PIN:0:10}" --origin "${ORIGIN}" --root "${SCRATCH}" 2>&1)"
rc=$?
set -e
if [[ $rc -eq 8 && "${ab_out}" == *"FFOREST-REF-529"* ]]; then
  log_step "abbrev_rev" "${in_sha}" "exit=8,529" "exit=${rc}" "pass" "$rc"
else
  log_step "abbrev_rev" "${in_sha}" "exit=8,529" "exit=${rc}" "fail" "$rc"
fi

# Step 7: licence_rows_recorded
if [[ "${sync_out}" == *'"licences":36'* ]]; then
  log_step "licence_rows_recorded" "${in_sha}" "licences=36" "licences=36" "pass" 0
else
  log_step "licence_rows_recorded" "${in_sha}" "licences=36" "${sync_out}" "fail" 1
fi
