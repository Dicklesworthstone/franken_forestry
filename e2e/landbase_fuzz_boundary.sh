#!/usr/bin/env bash
# BD-124: §13.5 INV-LB-4 fuzz floor, INV-LB-5 parsing boundary, and INV-LB-9 seeded vintages E2E.
set -u

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/landbase_fuzz_boundary.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FX="crates/fforest-landbase/tests/fixtures/fuzz"
FAIL=0

sha() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1"
  else
    shasum -a 256 "$1"
  fi | awk '{print $1}'
}

emit() {
  local v="fail"
  [ "$3" = "$4" ] && v="pass"
  [ "$v" = "fail" ] && FAIL=1
  printf '{"ts":"%s","bead":"BD-124","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$3" "$4" "$v" "$5" | tee -a "$LOG"
}

run_probe() {
  local step="$1"
  local fixture="$2"
  if [ -n "${FUZZ_PROBE:-}" ]; then
    { printf '%s\n' "$step"; [ -n "$fixture" ] && cat "$FX/$fixture"; } | "$FUZZ_PROBE"
  else
    { printf '%s\n' "$step"; [ -n "$fixture" ] && cat "$FX/$fixture"; } | cargo run -q --locked -p fforest-landbase --example landbase_fuzz_probe
  fi
}

probe() {
  local out rc code
  out="$(run_probe "$1" "$2")"
  rc=$?
  code="$(printf '%s' "$out" | sed -n 's/.*"code":"\([^"]*\)".*/\1/p')"
  emit "$1:$2" "$(sha "$FX/$2")" "$3 exit $4" "$code exit $rc" "$rc"
}

probe fuzz-floor county_to_stand.json FFOREST-REF-120 3
probe fuzz-floor county_to_cell.json FFOREST-REF-120 3
probe fuzz-floor grid_to_cell.json FFOREST-REF-120 3
probe fuzz-floor county_to_county.json ok 0
probe plot-recovery plot_to_parcel.json FFOREST-REF-252 7
probe plot-recovery plot_to_pixel.json FFOREST-REF-252 7
probe plot-recovery plot_to_imagery.json FFOREST-REF-252 7

out="$(run_probe vintage vintage_pair.json)"
rc=$?
rel="$(printf '%s' "$out" | grep -o -E 'distinct|equal' | head -n 1)"
emit vintage "$(sha "$FX/vintage_pair.json")" "distinct exit 0" "$rel exit $rc" "$rc"

printf 'cargo run -q --locked -p xtask -- check-allowlist' > target/e2e/bd124_cmd.txt
if [ -n "${XTASK_BIN:-}" ]; then
  out="$("$XTASK_BIN" check-allowlist 2>&1)"
  rc=$?
else
  out="$(cargo run -q --locked -p xtask -- check-allowlist 2>&1)"
  rc=$?
fi
geo="$(printf '%s\n' "$out" | grep -c -E '^main:.*(fforest-geo|fforest-ingest|tiff|gdal|proj|shapefile)' || true)"
emit check-allowlist "$(sha target/e2e/bd124_cmd.txt)" "exit 0 geo_in_main 0" "exit $rc geo_in_main $geo" "$rc"

[ "$FAIL" -eq 0 ] && exit 0 || exit 8
