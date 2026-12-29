#!/usr/bin/env bash
# E2E verification harness for BD-141 (§13.7 Landbase CLI verbs: compile, verify, inspect,
# amend, diff). Emits one NDJSON line per step to ${E2E_LOG:-target/e2e/landbase_verbs.ndjson}
# with exact keys: ts, bead, step, input_sha256, expected, observed, verdict, exit_code.
set -euo pipefail

LOG_PATH="${E2E_LOG:-target/e2e/landbase_verbs.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

CARGO_EXTRA="${CARGO_EXTRA_ARGS:-}"
WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/fforest_bd141_e2e.XXXXXX")"
trap 'rm -rf "$WORKDIR"' EXIT

sha256_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

json_escape() {
  printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g' | tr '\n' ' '
}

FAIL=0

run_step() {
  local step="$1"
  local want_rc="$2"
  local want_substr="$3"
  local ts input_sha out rc verdict
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  input_sha="$(sha256_str "BD-141:$step")"
  rc=0
  # shellcheck disable=SC2086
  out="$(cargo run -q $CARGO_EXTRA -p fforest-cli --example landbase_verbs_probe -- "$WORKDIR" "$step" 2>&1)" || rc=$?
  if [[ "$rc" -eq "$want_rc" && "$out" == *"$want_substr"* ]]; then
    verdict="pass"
  else
    verdict="fail"
    FAIL=1
  fi
  printf '{"ts":"%s","bead":"BD-141","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$input_sha" "$(json_escape "$want_substr")" "$(json_escape "$out")" "$verdict" "$rc" | tee -a "$LOG_PATH"
}

run_step "registry_rows" 0 "landbase_rows=5"
run_step "compile_oracle_async" 0 "\"event\":\"job.accepted\""
run_step "job_result" 0 "data exchange promote"
run_step "promote_as_agent_refused" 7 "FFOREST-REF-330"
run_step "verify_staged_only" 8 "FFOREST-REF-267"
run_step "promote_as_mirror" 0 "promoted="
run_step "verify" 0 "\"landbase_id\""
run_step "inspect_coverage" 0 "\"Area\""
run_step "inspect_adjacency_known_empty" 0 "\"rows\":[]"
run_step "inspect_adjacency_unknown" 3 "FFOREST-REF-136"
run_step "inspect_routes_unknown" 3 "FFOREST-REF-136"
run_step "inspect_route_gap" 0 "\"Closed\""
run_step "amend_dry_run" 0 "\"landbase.amend.dry_run.v1\""
run_step "amend_from_136" 0 "\"supersedes\":"
run_step "inspect_after_amend" 0 "VerifiedClearcut"
run_step "inspect_superseded" 0 "\"freshness\":\"stale\""
run_step "diff" 0 "\"landbase.diff.v1\""
run_step "amend_stale_base" 6 "FFOREST-REF-135"
run_step "compile_geo_frozen" 3 "FFOREST-REF-159"
run_step "compile_bad_crs" 3 "FFOREST-REF-132"
run_step "compile_vertical_mismatch" 3 "FFOREST-REF-157"
run_step "oracle_failure" 5 "FFOREST-REF-553"
run_step "unknown_flag" 2 "FFOREST-REF-110"
run_step "real_world" 7 "FFOREST-REF-308"
run_step "envelope_fields" 0 "envelope_fields_ok=true"

exit "$FAIL"
