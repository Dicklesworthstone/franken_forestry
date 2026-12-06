#!/usr/bin/env bash
# BD-096: G-DATA-ABS (254), G-DATA-OBS (255, 256, 273), and G-DATA-SYNTH (259) evidence guards E2E.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

mkdir -p e2e/logs
LOG="e2e/logs/data_evidence_guards.jsonl"
: > "$LOG"
FAIL=0

emit_line() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-096","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" | tee -a "$LOG"
}

MASK_SHA="$(shasum -a 256 crates/fforest-core/tests/golden/data_contract/covmask_gedi.json | awk '{print $1}')"

set +e
cargo test -q -j 1 --locked -p fforest-core --lib data_contract::obs_guard::tests:: >/dev/null 2>&1
RC=$?
set -e
if [ "$RC" -eq 0 ]; then
  emit_line "core_obs_and_synth_guards" "$MASK_SHA" '{"exit":0,"codes":[255,256,259,273]}' '{"exit":0}' "pass" 0
else
  emit_line "core_obs_and_synth_guards" "$MASK_SHA" '{"exit":0,"codes":[255,256,259,273]}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

set +e
cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib compile::tests:: >/dev/null 2>&1
RC=$?
set -e
if [ "$RC" -eq 0 ]; then
  emit_line "ingest_covmask_absence_suite" "$MASK_SHA" '{"exit":0,"code":254}' '{"exit":0}' "pass" 0
else
  emit_line "ingest_covmask_absence_suite" "$MASK_SHA" '{"exit":0,"code":254}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

[ "$FAIL" -eq 0 ] || exit 8
