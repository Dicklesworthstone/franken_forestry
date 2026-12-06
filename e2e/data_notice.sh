#!/usr/bin/env bash
# BD-094: FMT-NOTICE-1 attribution generator, SHA256SUMS golden layout, and terms_sha256 guard E2E.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

mkdir -p e2e/logs
LOG="e2e/logs/data_notice.jsonl"
: > "$LOG"
FAIL=0

emit_line() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-094","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" | tee -a "$LOG"
}

GOLDEN_DIR="ingest/crates/fforest-ingest/tests/golden/notice"
SUM_SHA="$(shasum -a 256 "$GOLDEN_DIR/SHA256SUMS" | awk '{print $1}')"

set +e
(cd "$GOLDEN_DIR" && shasum -a 256 -c SHA256SUMS) >/dev/null 2>&1
RC=$?
set -e
if [ "$RC" -eq 0 ]; then
  emit_line "golden_sha256sums" "$SUM_SHA" '{"exit":0}' '{"exit":0}' "pass" 0
else
  emit_line "golden_sha256sums" "$SUM_SHA" '{"exit":0}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

set +e
cargo test -q -j 1 --locked -p fforest-core --lib data_contract::notice_bundle::tests:: >/dev/null 2>&1
RC=$?
set -e
if [ "$RC" -eq 0 ]; then
  emit_line "core_detached_notice_check" "$SUM_SHA" '{"exit":0}' '{"exit":0}' "pass" 0
else
  emit_line "core_detached_notice_check" "$SUM_SHA" '{"exit":0}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

set +e
cargo test -q -j 1 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib licence::notice::tests:: >/dev/null 2>&1
RC=$?
set -e
if [ "$RC" -eq 0 ]; then
  emit_line "ingest_notice_suite" "$SUM_SHA" '{"exit":0,"code":253}' '{"exit":0}' "pass" 0
else
  emit_line "ingest_notice_suite" "$SUM_SHA" '{"exit":0,"code":253}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

[ "$FAIL" -eq 0 ] || exit 8
