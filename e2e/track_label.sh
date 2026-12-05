#!/usr/bin/env bash
set -euo pipefail

# BD-600 E2E verification for fforest-core::claim::track (ADR-TRACK-01).
# Command: FFOREST_E2E_LOG=e2e/logs/track_label.ndjson bash e2e/track_label.sh

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FFOREST_E2E_LOG:-$ROOT/e2e/logs/track_label.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

log_step() {
  local step="$1" input_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  printf '{"ts":"%s","bead":"BD-600","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$code" >> "$LOG_PATH"
}

cd "$ROOT"

TRACK_RS="$ROOT/crates/fforest-core/src/claim/track.rs"
GOLDEN="$ROOT/crates/fforest-core/tests/golden/track.json"
MISSING="$ROOT/crates/fforest-core/tests/fixtures/track/missing_track.json"

track_sha="$(sha256_file "$TRACK_RS")"
golden_sha="$(sha256_file "$GOLDEN")"
missing_sha="$(sha256_file "$MISSING")"

TMP_OUT="$(mktemp)"
trap 'rm -f "$TMP_OUT"' EXIT

# Step 1: Run all claim::track unit + 1000-case Philox property tests.
set +e
cargo test -j 2 --locked -p fforest-core --lib -- claim::track >"$TMP_OUT" 2>&1
rc=$?
set -e
cat "$TMP_OUT"

if [ "$rc" -eq 0 ]; then
  log_step "unit_and_prop_claim_track" "$track_sha" "exit=0" "exit=0" "pass" 0
else
  log_step "unit_and_prop_claim_track" "$track_sha" "exit=0" "exit=$rc" "fail" "$rc"
  exit 1
fi

# Step 2: Confirm golden round-trip passed inside claim::track::tests::track_p8_golden.
if grep -q 'claim::track::tests::track_p8_golden ... ok' "$TMP_OUT"; then
  log_step "decode_track_p8_golden" "$golden_sha" "golden_roundtrip_ok" "golden_roundtrip_ok" "pass" 0
else
  log_step "decode_track_p8_golden" "$golden_sha" "golden_roundtrip_ok" "missing_or_failed" "fail" 1
  exit 1
fi

# Step 3: Confirm planted label-less fixture refused decode in track_label_required.
if grep -q 'claim::track::tests::track_label_required ... ok' "$TMP_OUT"; then
  log_step "planted_missing_track_decode_error" "$missing_sha" "decode_error_naming_track" "decode_error_naming_track" "pass" 0
else
  log_step "planted_missing_track_decode_error" "$missing_sha" "decode_error_naming_track" "missing_or_failed" "fail" 1
  exit 1
fi

# Step 4: Confirm planted Sim/Replay-as-realized fixture refused 114 (exit 3).
if grep -q 'claim::track::tests::sim_replay_realized_refused_114 ... ok' "$TMP_OUT"; then
  log_step "planted_sim_as_realized_114_exit3" "$track_sha" "FFOREST-REF-114_exit_3" "FFOREST-REF-114_exit_3" "pass" 0
else
  log_step "planted_sim_as_realized_114_exit3" "$track_sha" "FFOREST-REF-114_exit_3" "missing_or_failed" "fail" 1
  exit 1
fi

# Step 5: Verify compile_fail doctests and positive twin for Track/TrackRecord.
set +e
cargo test -j 2 --locked --doc -p fforest-core -- claim::track >"$TMP_OUT" 2>&1
rc=$?
set -e
cat "$TMP_OUT"
if [ "$rc" -eq 0 ]; then
  log_step "doctests_track_compile_fail" "$track_sha" "exit=0" "exit=0" "pass" 0
else
  log_step "doctests_track_compile_fail" "$track_sha" "exit=0" "exit=$rc" "fail" "$rc"
  exit 1
fi

exit 0
