#!/usr/bin/env bash
# BD-039 e2e: ADR-MONEY-01 Money, MoneyBasis, RateClaim, FxClaim, RoundingRule,
# FA pinned tables, largest-remainder posting, and DayCount KATs.
# Run from the repository root: bash e2e/wp01_money.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG="${E2E_LOG:-target/e2e/wp01_money.ndjson}"
mkdir -p "$(dirname "$LOG")"

OUT="$(CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run -q -j 1 --locked -p fforest-core --example money_probe)"

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS" "$LOG" "$OUT" <<'PY'
import json, pathlib, sys

ts, log_path, raw = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
lines = [l for l in raw.splitlines() if l.strip().startswith("{")]
if len(lines) != 14:
    sys.stderr.write(f"expected 14 NDJSON steps from money_probe, got {len(lines)}\n")
    sys.exit(8)
out_lines = []
fail = 0
for l in lines:
    o = json.loads(l)
    o["ts"] = ts
    if o.get("verdict") != "pass":
        fail = 1
    rendered = json.dumps(o, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    print(rendered)
    out_lines.append(rendered)
log_path.write_text("\n".join(out_lines) + "\n", encoding="utf-8")
sys.exit(8 if fail else 0)
PY
