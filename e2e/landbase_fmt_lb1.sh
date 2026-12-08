#!/usr/bin/env bash
# BD-121: §13.4 FMT-LB-1 34-table canonical binary layout and BLAKE3 root E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/landbase_fmt_lb1.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

GOLDEN="crates/fforest-landbase/tests/golden/fmt_lb1/lb1_min.bin"
GOLDEN_ROOT_FILE="crates/fforest-landbase/tests/golden/fmt_lb1/lb1_min.root.hex"
KEYS_FILE="crates/fforest-landbase/tests/golden/fmt_lb1/table_keys.txt"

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
KEYS_CSV="$(paste -sd, "$KEYS_FILE")"

emit() {
  local step="$1"
  local sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local rc="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-121","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" | tee -a "$LOG"
}

run_step() {
  local step="$1"
  local exp_rc="$2"
  local exp_json="$3"
  local expect_sub="$4"
  set +e
  local out
  if [ -n "${LB1_PROBE:-}" ]; then
    out="$(printf '%s\n' "$step" | "$LB1_PROBE")"
  else
    out="$(printf '%s\n' "$step" | cargo run -q --locked -p fforest-landbase --example lb1_probe)"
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

run_step "atom_fixed_width" 0 '"01020700020000000100000000000000030000000000000000000000040302013154890000000000"' \
  "01020700020000000100000000000000030000000000000000000000040302013154890000000000"
run_step "golden_roundtrip" 0 '{"identical":true}' '"identical":true'
run_step "golden_root" 0 "$(json_str "$GOLDEN_ROOT")" "$GOLDEN_ROOT"
run_step "overlap_kat" 0 '{"A":10,"B":10,"A|B":15}' '{"A":10,"B":10,"A|B":15}'
run_step "same_tuple_faces" 0 '{"rows":2,"distinct_faces":2}' '{"rows":2,"distinct_faces":2}'
run_step "truncated" 8 '{"code":130,"exit":8}' '"code":130'
run_step "unordered" 8 '{"code":130,"exit":8}' '"code":130'
run_step "missealed" 8 '{"code":130,"exit":8}' '"code":130'
run_step "amendment_trailer" 0 '{"root_unchanged":true}' '"root_unchanged":true'
run_step "faceid_overflow" 8 '{"code":130,"exit":8}' '"code":130'
run_step "table_keys" 0 "$(json_str "$KEYS_CSV")" "$KEYS_CSV"

[ "$FAIL" -eq 0 ] && exit 0 || exit 8
