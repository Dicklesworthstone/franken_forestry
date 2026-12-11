#!/usr/bin/env bash
# BD-182 e2e: GATE-REG-LEGAL-01 (Known answer, M1) and KILL-REG-LEGAL reviewed-library fallback.
# Runs register_legal01_run_slot, evaluates all 60 hand-authored specs via pure K2 probe
# `regime_legal_probe` emitting 60 NDJSON lines (`ts, bead, step, input_sha256, expected,
# observed, verdict, exit_code`), verifies KILL-REG-LEGAL across all 6 families, and optionally
# invokes `xtask gate record GATE-REG-LEGAL-01 --milestone M1 --scope testpit:regime-legal-60
# --bead BD-182` when `FFOREST_RECORD_GATE=1` on a registered host.
#
# Run: bash e2e/regime_legal.sh 2>&1 | tee target/e2e/regime_legal.ndjson
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

CARGO_JOBS="${CARGO_JOBS:-2}"

# 1. Verify B3D-LEAD-09 register_run_slot (Inserted / duplicate 240 / dirty-tree 240).
cargo test -j "$CARGO_JOBS" -q -p xtask --lib gates::tests::register_legal01_run_slot >/dev/null

# 2. Evaluate all 60 hand-authored specs through pure K2 regime_legal_probe and emit 60 NDJSON lines.
RAW_LINES="$(printf 'all-60\n' | cargo run -j "$CARGO_JOBS" -q -p fforest-market --example regime_legal_probe)"

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 - "$TS" <<'PY' <<<"$RAW_LINES"
import json, sys

ts = sys.argv[1]
rows = [line.strip() for line in sys.stdin if line.strip()]
if len(rows) != 60:
    sys.stderr.write(f"e2e/regime_legal.sh: expected 60 spec lines, got {len(rows)}\n")
    sys.exit(1)

failed = 0
for raw in rows:
    obj = json.loads(raw)
    out = {
        "ts": ts,
        "bead": obj["bead"],
        "step": obj["step"],
        "input_sha256": obj["input_sha256"],
        "expected": obj["expected"],
        "observed": obj["observed"],
        "verdict": obj["verdict"],
        "exit_code": int(obj["exit_code"]),
    }
    if out["verdict"] != "PASS":
        failed += 1
    print(json.dumps(out, separators=(",", ":")))

if failed != 0:
    sys.stderr.write(f"e2e/regime_legal.sh: {failed} spec(s) failed\n")
    sys.exit(1)
PY

# 3. Verify KILL-REG-LEGAL switches every killed family to the frozen reviewed library.
printf 'killed-library\n' | cargo run -j "$CARGO_JOBS" -q -p fforest-market --example regime_legal_probe >/dev/null

# 4. Optional formal gate recording on a registered host (fails closed if unregistered).
if [[ "${FFOREST_RECORD_GATE:-0}" == "1" ]]; then
  cargo run -j "$CARGO_JOBS" -q -p xtask -- gate record GATE-REG-LEGAL-01 \
    --milestone M1 \
    --scope testpit:regime-legal-60 \
    --bead BD-182 -- \
    cargo test -j "$CARGO_JOBS" -p fforest-market --release -- --ignored gate_reg_legal_01
fi
