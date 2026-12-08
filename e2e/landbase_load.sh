#!/usr/bin/env bash
# BD-122: §13.4-13.5 fforest_landbase::load, INV-LB-1, INV-LB-2, and §13.6 refusal rows E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/landbase_load.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

GOLDEN="crates/fforest-landbase/tests/golden/fmt_lb1/lb1_min.bin"
GOLDEN_ROOT_FILE="crates/fforest-landbase/tests/golden/fmt_lb1/lb1_min.root.hex"

sha256_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    sha256sum "$1" | awk '{print $1}'
  fi
}

json_str() {
  python3 -I - "$1" <<'PY'
import json, sys
print(json.dumps(sys.argv[1]))
PY
}

FAIL=0
GOLDEN_SHA="$(sha256_file "$GOLDEN")"
GOLDEN_ROOT="$(tr -d ' \r\n' < "$GOLDEN_ROOT_FILE")"

emit() {
  local step="$1"
  local sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-122","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" | tee -a "$LOG"
}

run_step() {
  local step="$1"
  local exp_rc="$2"
  local exp_json="$3"
  local expect_sub="$4"
  set +e
  local out
  if [ -n "${LOAD_PROBE:-}" ]; then
    out="$(printf '%s\n' "$step" | "$LOAD_PROBE")"
  else
    out="$(printf '%s\n' "$step" | cargo run -q --locked -p fforest-landbase --example load_probe)"
  fi
  local rc=$?
  set -e
  local obs_json
  obs_json="$(json_str "$out")"
  if [ "$rc" -eq "$exp_rc" ] && [[ "$out" == *"$expect_sub"* ]]; then
    emit "$step" "$GOLDEN_SHA" "$exp_json" "$obs_json" "pass" "$rc"
  else
    emit "$step" "$GOLDEN_SHA" "$exp_json" "$obs_json" "fail" "$rc"
    FAIL=1
  fi
}

run_step "load_ok" 0 "$(json_str "$GOLDEN_ROOT")" "$GOLDEN_ROOT"
run_step "bad_root" 8 '{"code":130,"exit":8}' '"code":130'
run_step "planted_leak" 8 '{"code":130,"exit":8,"where":"tile=0,0/cell=0,0"}' 'tile=0,0/cell=0,0'
run_step "digest_before_inv" 8 '{"code":130,"exit":8,"what":"table digest"}' 'table digest'
run_step "area_class_mismatch" 3 '{"code":134,"exit":3}' '"code":134'
run_step "area_bound" 0 '{"bound_cm2":1801}' '"bound_cm2":1801'
run_step "oracle_transferred" 0 '{"transferred":true}' '"transferred":true'
run_step "refusal_rows" 0 '{"rows":8,"fix_cmd_all_null":true}' '"rows":8,"fix_cmd_all_null":true'

[ "$FAIL" -eq 0 ] && exit 0 || exit 8
