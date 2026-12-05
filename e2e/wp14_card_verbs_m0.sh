#!/usr/bin/env bash
# e2e/wp14_card_verbs_m0.sh: BD-821 M0 substrate card/ask CLI verbs E2E script.
# Run inside `xtask ci` on dsr.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${ROOT}/target/e2e"
OUT="${OUT_DIR}/BD-821.jsonl"
mkdir -p "${OUT_DIR}"
: > "${OUT}"

FFOREST_BIN="${FFOREST_BIN:-${ROOT}/target/debug/fforest}"
XTASK_BIN="${XTASK_BIN:-${ROOT}/target/debug/xtask}"
PIN="${PIN:-f2cc89fb856c8a187c5ff93f786ab399ffb9fa87}"
WORLD="shadow:bd821-e2e"

if [[ ! -x "${FFOREST_BIN}" || ! -x "${XTASK_BIN}" ]]; then
  echo "missing FFOREST_BIN=${FFOREST_BIN} or XTASK_BIN=${XTASK_BIN}; build via rch first" >&2
  exit 5
fi

sha_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$@" | awk '{print $1}' | paste -sd, -
  else
    sha256sum "$@" | awk '{print $1}' | paste -sd, -
  fi
}

IN_SHA="$(sha_file "${ROOT}/registries/verbs.toml" "${ROOT}/registries/upstream_asks.toml")"

log_step() {
  local step="$1" expected="$2" observed="$3" verdict="$4" code="$5"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  printf '{"ts":"%s","bead":"BD-821","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "${ts}" "${step}" "${IN_SHA}" "${expected}" "${observed}" "${verdict}" "${code}" >> "${OUT}"
  if [[ "${verdict}" != "pass" ]]; then
    echo "BD-821 step ${step} FAILED: expected=${expected} observed=${observed} exit=${code}" >&2
    exit 1
  fi
}

# Step 1: rows_registered
set +e
"${XTASK_BIN}" check-verbs --static --root "${ROOT}" >/dev/null 2>&1
rc=$?
set -e
if [[ $rc -eq 0 ]]; then log_step "rows_registered" "exit=0" "exit=0" "pass" 0; else log_step "rows_registered" "exit=0" "exit=${rc}" "fail" "$rc"; fi

# Step 2: card_show_sitka
out="$(FFOREST_ROOT="${ROOT}" "${FFOREST_BIN}" substrate card show spruce-sitka-fpl-gtr282 --property modulus_of_elasticity_bending --world "${WORLD}" --json)"
if [[ "${out}" == *'"line":49'* && "${out}" == *'"unit":"MPa"'* ]]; then
  log_step "card_show_sitka" "line=49,MPa" "matched" "pass" 0
else
  log_step "card_show_sitka" "line=49,MPa" "mismatch" "fail" 1
fi

# Step 3: card_show_unlanded_537
set +e
out="$(FFOREST_ROOT="${ROOT}" "${FFOREST_BIN}" substrate card show unlanded-pine-fpl-gtr282 --property specific_gravity_basic --world "${WORLD}" --json 2>/dev/null)"
rc=$?
set -e
if [[ $rc -eq 6 && "${out}" == *'"code":"FFOREST-REF-537"'* ]]; then
  log_step "card_show_unlanded_537" "exit=6,537" "exit=${rc}" "pass" "$rc"
else
  log_step "card_show_unlanded_537" "exit=6,537" "exit=${rc}" "fail" "$rc"
fi

# Step 4: card_explain_loblolly
out="$(FFOREST_ROOT="${ROOT}" "${FFOREST_BIN}" substrate card explain pine-loblolly-fpl-gtr282 --law wood_moisture --world "${WORLD}" --json)"
if [[ "${out}" == *'"twin_id":"pine-loblolly-fpl-gtr282-twin"'* && "${out}" == *'"UA-FSIM-3"'* ]]; then
  log_step "card_explain_loblolly" "twin+asks" "matched" "pass" 0
else
  log_step "card_explain_loblolly" "twin+asks" "mismatch" "fail" 1
fi

# Step 5: card_verify_pin
out="$(FFOREST_ROOT="${ROOT}" "${FFOREST_BIN}" substrate card verify --pin "${PIN}" --world "${WORLD}" --json)"
if [[ "${out}" == *'"pack_count":36'* ]]; then
  log_step "card_verify_pin" "pack_count=36" "matched" "pass" 0
else
  log_step "card_verify_pin" "pack_count=36" "mismatch" "fail" 1
fi

# Step 6: card_verify_tampered_530
SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/fforest-bd821.XXXXXX")"
trap 'rm -rf "${SCRATCH}"' EXIT
mkdir -p "${SCRATCH}/corpus/fsim-seed-v1" "${SCRATCH}/registries"
cp -R "${ROOT}/corpus/fsim-seed-v1/${PIN}" "${SCRATCH}/corpus/fsim-seed-v1/${PIN}"
cp "${ROOT}/registries/card_conventions.toml" "${SCRATCH}/registries/card_conventions.toml"
printf 'x' >> "${SCRATCH}/corpus/fsim-seed-v1/${PIN}/data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv"
set +e
out="$(FFOREST_ROOT="${SCRATCH}" "${FFOREST_BIN}" substrate card verify --pin "${PIN}" --world "${WORLD}" --json 2>/dev/null)"
rc=$?
set -e
if [[ $rc -eq 6 && "${out}" == *'"code":"FFOREST-REF-530"'* ]]; then
  log_step "card_verify_tampered_530" "exit=6,530" "exit=${rc}" "pass" "$rc"
else
  log_step "card_verify_tampered_530" "exit=6,530" "exit=${rc}" "fail" "$rc"
fi

# Step 7: ask_list_roundtrip
out="$(FFOREST_ROOT="${ROOT}" "${FFOREST_BIN}" substrate ask list --repo frankensim --world "${WORLD}" --json)"
if [[ "${out}" == *'"UA-FSIM-1"'* && "${out}" == *'"UA-FSIM-13"'* ]]; then
  log_step "ask_list_roundtrip" "UA-FSIM-1..13" "matched" "pass" 0
else
  log_step "ask_list_roundtrip" "UA-FSIM-1..13" "mismatch" "fail" 1
fi
