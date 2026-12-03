#!/usr/bin/env bash
# BD-033 e2e: ExactQty definitional constants, exact binary64 rounding (121/218),
# UNREGISTERED / undeclared-foot imports (107), and constant round-trip <= 1 unit.
# Run from the repository root: bash e2e/wp01_exact.sh
# Writes 8 NDJSON lines to ${E2E_LOG:-target/e2e/wp01_exact.ndjson} and stdout.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG="${E2E_LOG:-target/e2e/wp01_exact.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

set +e
OUT="$(CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run --locked -q -j 1 -p fforest-core --example exact_probe </dev/null 2>&1)"
RC=$?
set -e

TS_NOW="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS_NOW" "$LOG" "$RC" "$OUT" <<'PY'
import json, sys
ts, log_path, rc, raw = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
rows = []
for line in raw.splitlines():
    s = line.strip()
    if s.startswith('{"bead":"BD-033"'):
        obj = json.loads(s)
        obj["ts"] = ts
        rows.append(obj)
if len(rows) != 8 or rc != 0 or any(r.get("verdict") != "pass" for r in rows):
    sys.stderr.write(f"exact_probe failed: rc={rc} rows={len(rows)}\n{raw}\n")
    sys.exit(8)
with open(log_path, "a", encoding="utf-8") as fh:
    for r in rows:
        enc = json.dumps(r, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        print(enc)
        fh.write(enc + "\n")
PY
