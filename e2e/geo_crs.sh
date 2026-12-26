#!/usr/bin/env bash
# E2E probe for BD-136 (fforest-geo::crs — FMT-CRS-1 registry, registered transforms, 132/157/218).
set -euo pipefail

E2E_LOG="${E2E_LOG:-target/e2e/geo_crs.ndjson}"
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
  cargo run -q $CARGO_EXTRA_ARGS --manifest-path ingest/Cargo.toml -p fforest-geo --example geo_crs_probe -- "$step" >"$out_file" 2>"$err_file"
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
  printf '{"ts":"%s","bead":"BD-136","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$expected" "$esc_obs" "$verdict" "$rc" >> "$E2E_LOG"
}

run_step "registry_digest"           "registry_digest="      0 "registry_digest="
run_step "forward_5070"              "round_trip_ok"         0 "rt_lon="
run_step "forward_3005"              "round_trip_ok"         0 "rt_lon="
run_step "forward_utm"               "round_trip_ok"         0 "rt_lon="
run_step "epsg1188"                  "acc_mm=Some(4000)"     0 "acc_mm=Some(4000)"
run_step "unregistered_nad27"        "FFOREST-REF-132"       3 "FFOREST-REF-132"
run_step "unregistered_proj_string"  "FFOREST-REF-132"       3 "FFOREST-REF-132"
run_step "vertical_navd88"           "EPSG:5703"             0 "vertical_code=EPSG:5703"
run_step "vertical_ngvd29"           "FFOREST-REF-157"       3 "FFOREST-REF-157"
run_step "vertical_cgvd2013_no_epoch" "FFOREST-REF-157"      3 "FFOREST-REF-157"
run_step "registry_bad_key"          "FFOREST-REF-218"       8 "FFOREST-REF-218"
run_step "receipt_sealed"            "axis_swap=true"        0 "axis_swap=true"
run_step "transforms_row_digest"     "transforms_row_digest" 0 "transforms_row_digest="

cat "$E2E_LOG"
test "$PASS_ALL" -eq 1
