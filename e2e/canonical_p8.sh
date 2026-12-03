#!/usr/bin/env bash
# BD-058 e2e: §30.6 P-8 canonical JSON codec (`fforest-core::canonical`) via `p8_probe`.
# Runs the 137-byte golden, 12 non-canonical rejections (each refusing 218/exit 8),
# the 5 format drive vectors, FootprintRef (both granularities), PrincipalId, ForestTime, and YearFraction.
# Emits NDJSON with ts, bead, step, input_sha256, expected, observed, verdict, exit_code to stdout (and $E2E_LOG if set).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

BIN="${P8_PROBE_BIN:-}"
if [ -z "$BIN" ]; then
  CARGO_PROFILE_DEV_DEBUG=line-tables-only cargo build -q -j 1 -p fforest-core --example p8_probe --locked
  BIN="$ROOT/target/debug/examples/p8_probe"
fi

if [ -n "${E2E_LOG:-}" ]; then
  mkdir -p "$(dirname "$E2E_LOG")"
  : > "$E2E_LOG"
fi

FAIL=0
GOLDEN_SHA="920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83"

emit() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  local line
  line="$(python3 -c 'import json,sys; print(json.dumps({"ts":sys.argv[1],"bead":"BD-058","step":sys.argv[2],"input_sha256":sys.argv[3],"expected":sys.argv[4],"observed":sys.argv[5],"verdict":sys.argv[6],"exit_code":int(sys.argv[7])}, separators=(",",":")))' "$ts" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc")"
  printf '%s\n' "$line"
  if [ -n "${E2E_LOG:-}" ]; then
    printf '%s\n' "$line" >> "$E2E_LOG"
  fi
  if [ "$verdict" != "pass" ]; then
    FAIL=1
  fi
}

sha_of() {
  printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
}

run_accept() {
  local step="$1" payload="$2" expected="$3" needle="$4"
  local in_sha out rc verdict
  in_sha="$(sha_of "$payload")"
  set +e
  out="$(printf '%s' "$payload" | "$BIN" 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -eq 0 ] && printf '%s' "$out" | grep -qF "$needle"; then
    verdict="pass"
  else
    verdict="fail"
  fi
  emit "$step" "$in_sha" "$expected" "$out" "$verdict" "$rc"
}

run_reject() {
  local step="$1" payload="$2" expected="$3"
  local in_sha out rc verdict
  in_sha="$(sha_of "$payload")"
  set +e
  out="$(printf '%s' "$payload" | "$BIN" 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -eq 8 ] && printf '%s' "$out" | grep -qF "FFOREST-REF-218"; then
    verdict="pass"
  else
    verdict="fail"
  fi
  emit "$step" "$in_sha" "$expected" "$out" "$verdict" "$rc"
}

# 1. Committed 137-byte golden fixture file.
GOLDEN_FILE="$ROOT/crates/fforest-core/tests/fixtures/canonical/p8_golden.json"
GOLDEN_IN_SHA="$(shasum -a 256 "$GOLDEN_FILE" | awk '{print $1}')"
set +e
OUT="$("$BIN" < "$GOLDEN_FILE" 2>&1)"
RC=$?
set -e
if [ "$RC" -eq 0 ] && printf '%s' "$OUT" | grep -qF "len=137" && printf '%s' "$OUT" | grep -qF "sha256=$GOLDEN_SHA"; then
  VERDICT="pass"
else
  VERDICT="fail"
fi
emit "golden_137_file" "$GOLDEN_IN_SHA" "exit 0, len=137, sha256=$GOLDEN_SHA" "$OUT" "$VERDICT" "$RC"

# 2. Built-in golden encode + 5 format drive vectors + FootprintRef + PrincipalId + ForestTime + YearFraction.
run_accept "golden_137_encode" "STEP:golden_137" "exit 0, len=137, sha256=$GOLDEN_SHA" "sha256=$GOLDEN_SHA"
run_accept "fmt_gaterec_drive" "STEP:fmt_gaterec" "exit 0, P-8 roundtrip" "GATE-UNIT-01"
run_accept "fmt_surf_drive" "STEP:fmt_surf" "exit 0, P-8 roundtrip" "units list"
run_accept "fmt_millu_drive" "STEP:fmt_millu" "exit 0, Us(*b\"TX\") encodes as {\"Us\":\"5458\"}" '{"Us":"5458"}'
run_accept "fmt_faintent_drive" "STEP:fmt_faintent" "exit 0, P-8 roundtrip" "170141183460469231731687303715884105727"
run_accept "fmt_settle_drive" "STEP:fmt_settle" "exit 0, P-8 roundtrip" '"resolution":null'
run_accept "footprint_exact_golden" "STEP:footprint_exact" "exit 0, ExactFaces P-8 roundtrip" '"ExactFaces":{"faces":"33'
run_accept "footprint_envelope_golden" "STEP:footprint_envelope" "exit 0, ConservativeEnvelope P-8 roundtrip" '"area_slack_cm2":4200'
run_accept "principal_id_golden" "STEP:principal_id" "exit 0, PrincipalId::of derivation" '"model_id":"'
run_accept "forest_time_golden" "STEP:forest_time" "exit 0, ForestTime P-8 roundtrip" "bytes=1735689600000000"
run_accept "year_fraction_golden" "STEP:year_fraction" "exit 0, YearFraction P-8 roundtrip" '{"den":4,"num":"3"}'

# 3. 12 non-canonical / malformed rejection cases (each must refuse FFOREST-REF-218, exit 8).
run_reject "reject_whitespace" '{"a": 1}' "exit 8, FFOREST-REF-218 on whitespace"
run_reject "reject_trailing_newline" $'{"a":1}\n' "exit 8, FFOREST-REF-218 on trailing newline"
run_reject "reject_bom" $'\xef\xbb\xbf{"a":1}' "exit 8, FFOREST-REF-218 on UTF-8 BOM"
run_reject "reject_unsorted_keys" '{"b":1,"a":2}' "exit 8, FFOREST-REF-218 on unsorted keys"
run_reject "reject_duplicate_keys" '{"a":1,"a":2}' "exit 8, FFOREST-REF-218 on duplicate keys"
run_reject "reject_escaped_slash" '"\/"' "exit 8, FFOREST-REF-218 on escaped slash"
run_reject "reject_uppercase_hex" '"\u001F"' "exit 8, FFOREST-REF-218 on uppercase hex escape"
run_reject "reject_unpaired_surrogate" '"\ud800"' "exit 8, FFOREST-REF-218 on unpaired surrogate"
run_reject "reject_noncanonical_float_1_0" '1.0' "exit 8, FFOREST-REF-218 on noncanonical float 1.0"
run_reject "reject_negative_zero" '-0' "exit 8, FFOREST-REF-218 on -0"
run_reject "reject_literal_control" $'"a\nb"' "exit 8, FFOREST-REF-218 on literal control byte"
run_reject "reject_nonfinite_encode" "STEP:encode_nonfinite" "exit 8, FFOREST-REF-218 on NaN encode"

exit "$FAIL"
