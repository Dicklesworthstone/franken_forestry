#!/usr/bin/env bash
# Independent execution-identity & toy-receipt rejection E2E harness
# (ff-wp-10-o5t.16, ff-wp-10-o5t.17).
# Runs twice in fresh isolated roots, compares normalized canonical outputs
# (excluding documented volatile timings only), validates exact ordered steps,
# and emits structured NDJSON (`ts`, `bead`, `step`, `input_sha256`, `expected`,
# `observed`, `verdict`, `exit_code`).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
E2E_LOG="${E2E_LOG:-$ROOT/target/e2e/wedge_execution_identity.ndjson}"
WORK_DIR="${E2E_WORK_DIR:-$ROOT/target/e2e/work_wedge_exec_id_$$}"
mkdir -p "$(dirname "$E2E_LOG")" "$WORK_DIR/run1" "$WORK_DIR/run2"
: > "$E2E_LOG"

cleanup() {
  rm -rf "$WORK_DIR"
}
trap cleanup EXIT

RUNNER_BIN="${RUNNER_BIN:-$ROOT/target/debug/examples/wedge_execution_identity_runner}"
if [[ ! -x "$RUNNER_BIN" ]]; then
  cargo build -j 2 --locked -p fforest-cli --example wedge_execution_identity_runner
fi

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
"$RUNNER_BIN" "$WORK_DIR/run1" "$E2E_LOG" "$WORK_DIR/norm1.json" "$TS"
"$RUNNER_BIN" "$WORK_DIR/run2" "$WORK_DIR/run2.ndjson" "$WORK_DIR/norm2.json" "$TS"

python3 -I - "$E2E_LOG" "$WORK_DIR/run2.ndjson" "$WORK_DIR/norm1.json" "$WORK_DIR/norm2.json" <<'PY'
import hashlib, json, sys
from pathlib import Path

log1, log2, norm1, norm2 = [Path(p) for p in sys.argv[1:5]]
expected_steps = [
    "preflight_underfunded_613",
    "preflight_wrong_commitment_627",
    "clean_forest_admit_and_preclose_610",
    "moved_head_refused_627",
    "clean_forest_oracle_accept",
    "restart_and_post_disclosure_retry",
    "authentic_toy_same_score_rejected",
    "defect_swap_world",
    "defect_swap_baseline_impl",
    "defect_swap_history_cut",
    "defect_swap_seed_coords",
    "defect_missing_arm_dup",
    "defect_capacity_interrupt",
    "sibling_futures_public_invariance",
]
required_keys = {"ts", "bead", "step", "input_sha256", "expected", "observed", "verdict", "exit_code"}

for tag, path in [("run1", log1), ("run2", log2)]:
    rows = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]
    got_steps = [r["step"] for r in rows]
    if got_steps != expected_steps:
        raise SystemExit(f"{tag}: ordered steps mismatch: got {got_steps}, want {expected_steps}")
    for r in rows:
        if set(r.keys()) != required_keys:
            raise SystemExit(f"{tag}: step {r['step']} keys mismatch: {sorted(r.keys())}")
        if r["verdict"] != "pass":
            raise SystemExit(f"{tag}: step {r['step']} FAILED: {r}")

b1, b2 = norm1.read_bytes(), norm2.read_bytes()
if b1 != b2:
    raise SystemExit(f"normalized repeat mismatch:\n  run1={b1!r}\n  run2={b2!r}")

run1_rows = [json.loads(line) for line in log1.read_text(encoding="utf-8").splitlines() if line.strip()]
refused_steps = {"preflight_underfunded_613", "preflight_wrong_commitment_627", "moved_head_refused_627"}
mismatch_steps = {
    "authentic_toy_same_score_rejected",
    "defect_swap_world",
    "defect_swap_baseline_impl",
    "defect_swap_history_cut",
    "defect_swap_seed_coords",
    "defect_missing_arm_dup",
    "defect_capacity_interrupt",
}
print(json.dumps({
    "bead": "ff-wp-10-o5t.17",
    "steps": len(expected_steps),
    "run": len(run1_rows),
    "refused": sum(1 for r in run1_rows if r["step"] in refused_steps),
    "skipped": len(expected_steps) - len(run1_rows),
    "mismatched": sum(1 for r in run1_rows if r["step"] in mismatch_steps),
    "repeats": 2,
    "normalized_sha256": hashlib.sha256(b1).hexdigest(),
    "normalized": json.loads(b1.decode("utf-8")),
    "verdict": "pass",
}, sort_keys=True))
PY
