#!/usr/bin/env bash
# e2e/wp08_witness_eligibility.sh: BD-282 INV-FCST-6 witness gate eligibility E2E probe.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${E2E_LOG:-${ROOT}/target/e2e/wp08_witness_eligibility.ndjson}"
mkdir -p "$(dirname "${LOG}")" "$ROOT/target/e2e"
SCRATCH="$(mktemp -d "$ROOT/target/e2e/scratch_bd282.XXXXXXXX")"
: > "${LOG}"
trap 'rm -rf "${SCRATCH}"' EXIT

if [[ -z "${WITNESS_PROBE_BIN:-}" ]]; then
  cargo build -j 2 --locked --manifest-path "$ROOT/Cargo.toml" -p fforest-ledger --example witness_eligibility_probe
  WITNESS_PROBE_BIN="${CARGO_TARGET_DIR:-$ROOT/target}/debug/examples/witness_eligibility_probe"
fi

sha_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

FAIL=0
run_step() {
  local step="$1" expected_rc="$2" expected_desc="$3"
  local ts rc out in_sha verdict="fail"
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  in_sha="$(sha_str "BD-282:${step}")"
  set +e
  out="$("$WITNESS_PROBE_BIN" "$step" "$SCRATCH" 2>&1)"
  rc=$?
  set -e
  if [[ "$rc" -eq "$expected_rc" ]] && {
    [[ "$expected_desc" != eligible && "$out" == "$expected_desc" ]] ||
    [[ "$expected_desc" == eligible && "$out" =~ ^eligible=[a-f0-9]{64}$ ]]
  }; then
    verdict="pass"
  else
    FAIL=1
    printf '%s expected %s (exit %s), observed %s (exit %s)\n' "$step" "$expected_desc" "$expected_rc" "$out" "$rc" >&2
  fi
  python3 - "$ts" "$step" "$in_sha" "$expected_desc" "${out:0:500}" "$verdict" "$rc" >> "$LOG" <<'PY'
import json, sys
ts, step, digest, expected, observed, verdict, rc = sys.argv[1:]
print(json.dumps(dict(ts=ts, bead="BD-282", step=step, input_sha256=digest,
                      expected=expected, observed=observed, verdict=verdict, exit_code=int(rc))))
PY
}

ref="FFOREST-REF-225 forecast.eligibility"
run_step "eligible" 0 "eligible"
run_step "late_receipt" 3 "$ref.step_gate"
run_step "manifest_mismatch" 3 "$ref.no_witness"
run_step "outage" 3 "$ref.no_witness"
run_step "overlap" 3 "$ref.step_gate"
run_step "input_after_cut" 3 "$ref.missing_or_late_input"
run_step "eval_outcome_info_set" 3 "$ref.info_set_resolves_own_study"
run_step "replay_batch" 3 "$ref.replay_world"
run_step "sim_exempt" 0 "exempt=sim"
run_step "corrected_receipt" 0 "eligible"
run_step "backfill" 3 "$ref.step_gate"

if [[ "${FAIL}" -ne 0 ]]; then
  exit 8
fi
