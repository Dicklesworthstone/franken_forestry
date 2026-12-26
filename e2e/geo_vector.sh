#!/usr/bin/env bash
# E2E probe for BD-135 (fforest-geo::{vector, shp}; partial — gpkg via fsqlite pending).
set -euo pipefail

E2E_LOG="${E2E_LOG:-target/e2e/geo_vector.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

CARGO_EXTRA_ARGS="${CARGO_EXTRA_ARGS:-}"
PASS_ALL=1

sha256_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

run_step() {
  local step="$1"
  local expected="$2"
  local want_exit="$3"
  local want_substr="$4"
  local ts
  ts=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
  local input_sha
  input_sha=$(sha256_str "$step")

  local out_file err_file
  out_file=$(mktemp)
  err_file=$(mktemp)
  set +e
  # shellcheck disable=SC2086
  cargo run -q $CARGO_EXTRA_ARGS --manifest-path ingest/Cargo.toml -p fforest-geo --example geo_vector_probe -- "$step" >"$out_file" 2>"$err_file"
  local rc=$?
  set -e

  local observed
  if [ "$rc" -eq 0 ]; then
    observed=$(tr -d '\r\n' < "$out_file")
  else
    observed=$(tr -d '\r\n' < "$err_file")
  fi
  rm -f "$out_file" "$err_file"

  local verdict="fail"
  if [ "$rc" -eq "$want_exit" ]; then
    if [ -z "$want_substr" ] || printf '%s' "$observed" | grep -q "$want_substr"; then
      verdict="pass"
    fi
  fi
  if [ "$verdict" != "pass" ]; then
    PASS_ALL=0
  fi

  local esc_obs
  esc_obs=$(printf '%s' "$observed" | sed 's/\\/\\\\/g; s/"/\\"/g')
  printf '{"ts":"%s","bead":"BD-135","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$expected" "$esc_obs" "$verdict" "$rc" >> "$E2E_LOG"
}

run_step "shp_round_trip"            "digest_match"      0 ""
run_step "wkb_round_trip"            "digest_match"      0 ""
run_step "wkt_round_trip"            "digest_match"      0 ""
run_step "gpkg_blob_round_trip"      "digest_match"      0 ""
run_step "invalid_self_intersection" "FFOREST-REF-131"   3 "FFOREST-REF-131"
run_step "invalid_unclosed_ring"     "FFOREST-REF-131"   3 "FFOREST-REF-131"
run_step "invalid_bad_hole"          "FFOREST-REF-131"   3 "FFOREST-REF-131"
run_step "quantization_collapse"     "FFOREST-REF-131"   3 "FFOREST-REF-131"
run_step "outside_subset"            "FFOREST-REF-158"   3 "FFOREST-REF-158"
run_step "drop_zm"                   "dropped_zm>0"      0 "dropped_zm_ordinates=5"
run_step "crs_evidence_reported"     "prj_digest"        0 "prj_digest="
run_step "crs_mismatch"              "FFOREST-REF-132"   3 "FFOREST-REF-132"

cat "$E2E_LOG"
test "$PASS_ALL" -eq 1
