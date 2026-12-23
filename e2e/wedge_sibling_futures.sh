#!/usr/bin/env bash
# Repeatable isolated E2E harness for `ff-wp-10-o5t.5`:
# Replays three single-variable sealed sibling wedge futures (`base`, `price_shift`,
# `inventory_shift`) plus `unchanged_replay` across two fresh isolated roots, verifies
# pre-cut invariance, positive controls, zero double-spend on restart/retry, terminal-rights
# & shared-mill-capacity reconciliation (147/185/190, -$153k ties + 1-cent neighbors),
# emits structured canonical NDJSON, and compares normalized digests across both runs
# (and across supported Linux x86_64 and Darwin aarch64 replay hosts).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

E2E_LOG="${E2E_LOG:-target/e2e/wedge_sibling_futures.ndjson}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

if [[ -z "${RUNNER_BIN:-}" ]]; then
  if [[ -x "$ROOT/target/debug/examples/wedge_sibling_futures_runner" ]]; then
    RUNNER_BIN="$ROOT/target/debug/examples/wedge_sibling_futures_runner"
  else
    cargo build -j 2 --locked -p fforest-cli --example wedge_sibling_futures_runner
    RUNNER_BIN="$ROOT/target/debug/examples/wedge_sibling_futures_runner"
  fi
fi

TMP_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/ff_wedge_o5t5.XXXXXX")"
trap 'rm -rf "$TMP_ROOT"' EXIT

TS="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
NORM1="$TMP_ROOT/norm_run1.p8.json"
NORM2="$TMP_ROOT/norm_run2.p8.json"
LOG1="$TMP_ROOT/run1.ndjson"
LOG2="$TMP_ROOT/run2.ndjson"

python3 -I - "$RUNNER_BIN" "$TMP_ROOT" "$LOG1" "$NORM1" "$LOG2" "$NORM2" "$TS" "$E2E_LOG" <<'PY'
import hashlib, json, platform, resource, subprocess, sys, time
from pathlib import Path

runner, tmp_root, log1, norm1, log2, norm2, ts, out_log = sys.argv[1:9]

EXPECTED_BRANCHES = [
    "pre_cut_invariance_and_preclose_610",
    "positive_control_price_shift_changes_outcome",
    "positive_control_inventory_shift_changes_outcome",
    "unchanged_replay_and_idempotent_retry",
    "refusal_147_undeclared_carry",
    "refusal_185_terminal_double_count",
    "refusal_190_partial_value_as_total",
    "shared_mill_slot_forbids_double_use",
    "liability_ledger_deduction",
    "thin_153k_unknown_tail_stays_unknown",
    "thin_153k_lower_tie_and_one_cent_neighbors",
    "thin_153k_upper_tie_and_one_cent_neighbors",
    "missing_one_endpoint_preserves_unknown",
    "end_to_end_sealed_branches_reconciled",
]

def run_once(idx: int, log_p: str, norm_p: str):
    t0 = time.perf_counter_ns()
    res = subprocess.run(
        [runner, str(Path(tmp_root) / f"run{idx}"), log_p, norm_p, ts],
        capture_output=True,
        text=True,
    )
    elapsed_ms = (time.perf_counter_ns() - t0) // 1_000_000
    ru = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    # macOS ru_maxrss is in bytes; Linux ru_maxrss is in KiB.
    rss_kb = (ru // 1024) if platform.system() == "Darwin" else ru
    if res.returncode != 0:
        sys.stderr.write(res.stdout)
        sys.stderr.write(res.stderr)
        raise SystemExit(f"run{idx} failed with exit {res.returncode}")
    rows = [json.loads(line) for line in Path(log_p).read_text().splitlines() if line.strip()]
    got = [r["branch"] for r in rows]
    if got != EXPECTED_BRANCHES:
        raise SystemExit(f"run{idx} step mismatch: got={got} expected={EXPECTED_BRANCHES}")
    for r in rows:
        if r.get("verdict") != "pass":
            raise SystemExit(f"run{idx} failed step: {r}")
        if r.get("peak_rss_kb", 0) == 0 and rss_kb > 0:
            r["peak_rss_kb"] = int(rss_kb)
    return rows, elapsed_ms, int(rss_kb)

rows1, ms1, rss1 = run_once(1, log1, norm1)
rows2, ms2, rss2 = run_once(2, log2, norm2)

b1 = Path(norm1).read_bytes()
b2 = Path(norm2).read_bytes()
h1 = hashlib.sha256(b1).hexdigest()
h2 = hashlib.sha256(b2).hexdigest()
if b1 != b2:
    raise SystemExit(f"normalized replay mismatch between run1 ({h1}) and run2 ({h2})")

with open(out_log, "w", encoding="utf-8") as f:
    for r in rows1 + rows2:
        f.write(json.dumps(r, sort_keys=True, separators=(",", ":")) + "\n")

summary = {
    "bead": "ff-wp-10-o5t.5",
    "failed": 0,
    "host": f"{platform.system()}-{platform.machine()}",
    "log": out_log,
    "normalized_sha256": h1,
    "peak_rss_kb": max(rss1, rss2),
    "runs": 2,
    "steps_per_run": len(EXPECTED_BRANCHES),
    "wall_ms": [ms1, ms2],
}
print(json.dumps(summary, sort_keys=True))
PY
