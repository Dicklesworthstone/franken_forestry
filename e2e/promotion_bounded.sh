#!/usr/bin/env bash
set -euo pipefail

# BD-730 (§27.9) E2E verification for checked finite-sample promotion procedure & PX-14 cross-check.
# Emits one 8-key NDJSON line per step to stdout (and optional ${E2E_LOG}):
#   ts, bead ("BD-730"), step, input_sha256, expected, observed, verdict, exit_code.

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

BIN="${PROMOTION_BOUNDED_BIN:-}"

run_test() {
  local name="$1"
  if [[ -n "$BIN" ]]; then
    "$BIN" --exact "$name" --nocapture
  else
    cargo test -q -p fforest-gym --test promotion_bounded -- --exact "$name" --nocapture
  fi
}

file_sha256() {
  python3 - "$1" <<'PY'
import hashlib, pathlib, sys
print(hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())
PY
}

emit_ndjson() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local line
  line="$(python3 - "$step" "$in_sha" "$expected" "$observed" "$verdict" "$code" <<'PY'
import datetime, json, sys
step, in_sha, expected, observed, verdict, code = sys.argv[1:7]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-730",
    "step": step,
    "input_sha256": in_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(code),
}
print(json.dumps(row, sort_keys=True, separators=(",", ":")))
PY
)"
  echo "$line"
  if [[ -n "${E2E_LOG:-}" ]]; then
    mkdir -p "$(dirname "$E2E_LOG")"
    echo "$line" >> "$E2E_LOG"
  fi
}

if [[ -n "${E2E_LOG:-}" ]]; then
  mkdir -p "$(dirname "$E2E_LOG")"
  : > "$E2E_LOG"
fi

MANIFEST_SHA="$(file_sha256 crates/fforest-gym/tests/fixtures/px14/known_answers_px14.toml)"
RARE_SHA="$(file_sha256 crates/fforest-gym/tests/fixtures/px14/px14-rare.json)"
ALL_PASS=1

run_step() {
  local step="$1" in_sha="$2" expected="$3"
  shift 3
  local ok=1
  local rc=0
  for tname in "$@"; do
    set +e
    run_test "$tname" >/dev/null 2>&1
    rc=$?
    set -e
    if [[ "$rc" -ne 0 ]]; then
      ok=0
      break
    fi
  done
  if [[ "$ok" -eq 1 ]]; then
    emit_ndjson "$step" "$in_sha" "$expected" "tests_passed:$*" "pass" "0"
  else
    emit_ndjson "$step" "$in_sha" "$expected" "test_failed:$*" "fail" "$rc"
    ALL_PASS=0
  fi
}

# Step 1: Load FMT-KA-1 PX-14 manifest & verify row digests / consumer order 630 / 527.
run_step "manifest-digests" "$MANIFEST_SHA" "5_px14_rows_verified_and_630_527_enforced" \
  score_consumer_order_630

# Step 2: Run PX-14 battery across all 5 laws and all 7 indices.
run_step "px14-battery" "$MANIFEST_SHA" "all_5_null_laws_reject_across_7_indices" \
  px14_named_nulls_reject px14_every_row_every_index

# Step 3: Run KA-PROMO-RARE and cross-check byte-exact against BD-735 frozen case.
run_step "ka-promo-rare-bd735" "$RARE_SHA" "rare_rejects_and_matches_bd735_bytes" \
  ka_promo_rare_rejects ka_promo_rare_cross_check_bd735

# Step 4: Trigger FFOREST-REF-628 twice (missing witness; PairedT production test).
run_step "refuse-628" "$MANIFEST_SHA" "missing_witness_and_paired_t_refuse_628" \
  witness_missing_refuses_628 paired_t_production_refuses_628 clipping_cannot_prove_support witness_digest_unresolved_628

# Step 5: Trigger post-admission premise breach & study fault (Inconclusive retaining spend) + KA-8 (612).
run_step "post-admission-breach" "$MANIFEST_SHA" "breach_and_study_fault_inconclusive_ka8_612" \
  breach_after_admission_inconclusive support_disposition_values study_fault_inconclusive_keeps_denominator ka8_ineligible_612

# Step 6: Run 200 planted-null diagnostic (labelled diagnostic-only) + mb-1 proof + monotone power.
run_step "diagnostic-200-nulls" "$MANIFEST_SHA" "diagnostic_rate_within_0.0498_labelled_diagnostic" \
  prop_hoeffding_size prop_bound_monotone_in_n mb1_support_proof_and_power_sizing bounded_lb_formula bounded_ub_formula bounded_outward_rounding alpha_controller_side zero_width_singleton iut_all_legs_required

if [[ "$ALL_PASS" -ne 1 ]]; then
  exit 8
fi
exit 0
