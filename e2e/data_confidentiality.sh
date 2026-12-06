#!/usr/bin/env bash
# BD-095: G-DATA-CONF (INV-DATA-2) FIA de-fuzzing, TPO inversion, PII/entity scan, OCAP, and envelope hygiene E2E.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

mkdir -p e2e/logs
LOG="e2e/logs/data_confidentiality.jsonl"
: > "$LOG"
FAIL=0

emit_line() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-095","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" | tee -a "$LOG"
}

DICT="ingest/crates/fforest-ingest/tests/fixtures/confidentiality/dictionary.toml"
DICT_SHA="$(shasum -a 256 "$DICT" | awk '{print $1}')"
OUT_TMP="$(mktemp)"
trap 'rm -f "$OUT_TMP"' EXIT

set +e
cargo test -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib confidentiality::tests:: >"$OUT_TMP" 2>&1
RC=$?
set -e
if [ "$RC" -eq 0 ]; then
  emit_line "ingest_confidentiality_suite" "$DICT_SHA" '{"exit":0,"codes":[252,265,266,330,410]}' '{"exit":0}' "pass" 0
else
  emit_line "ingest_confidentiality_suite" "$DICT_SHA" '{"exit":0,"codes":[252,265,266,330,410]}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

# Verify zero synthetic protected dictionary tokens appear in runner stdout or JSONL log.
if grep -qiE "Acme Timber|Jane Example|742 Evergreen|North Ridge Forestry" "$OUT_TMP" "$LOG"; then
  emit_line "protected_token_hygiene_grep" "$DICT_SHA" '{"hits":0}' '{"hits":1}' "fail" 8
  FAIL=1
else
  emit_line "protected_token_hygiene_grep" "$DICT_SHA" '{"hits":0}' '{"hits":0}' "pass" 0
fi

[ "$FAIL" -eq 0 ] || exit 8
