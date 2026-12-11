#!/usr/bin/env bash
# BD-164 e2e: ADR-GROW-08 biological-capital roll-forward and INV-GROW-2 (701) / INV-GROW-13 (711)
# separation across 7 cases via pure stdin/stdout K1 probe `rollforward_probe`.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/wp05_rollforward.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FAIL=0

sha_str() {
  if command -v shasum >/dev/null 2>&1; then
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  else
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  fi
}

log_row() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  python3 - "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" >> "$LOG" <<'PY'
import json, sys
ts, step, sha, expected, observed, verdict, rc = sys.argv[1:8]
print(json.dumps({
    "ts": ts,
    "bead": "BD-164",
    "step": step,
    "input_sha256": sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}, separators=(",", ":")))
PY
}

run_case() {
  local step="$1" want_rc="$2" want_substr="$3"
  local sha rc out clean_out verdict
  sha="$(sha_str "$step")"
  rc=0
  out="$(printf '%s\n' "$step" | cargo run -q -p fforest-growth --example rollforward_probe 2>&1)" || rc=$?
  clean_out="$(printf '%s' "$out" | tail -n 1)"
  verdict="fail"
  if [[ "$rc" -eq "$want_rc" ]] && [[ "$clean_out" == *"$want_substr"* ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  log_row "$step" "$sha" "rc=${want_rc},${want_substr}" "$clean_out" "$verdict" "$rc"
}

run_case "identity"          0 "\"exit_code\":0"
run_case "unbooked-harvest"  3 "\"refusal_code\":711"
run_case "duplicate-booking" 3 "\"refusal_code\":711"
run_case "residual-701"      8 "\"refusal_code\":701"
run_case "reclass"           0 "reclass_balanced=true"
run_case "class-move"        0 "\"exit_code\":0"
run_case "drain-table"       0 "\"exit_code\":0"

if [[ "$FAIL" -ne 0 ]]; then
  echo "e2e/wp05_rollforward.sh FAILED (see $LOG)" >&2
  exit 1
fi
echo "e2e/wp05_rollforward.sh PASS (log: $LOG)"
