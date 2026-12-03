#!/usr/bin/env bash
# BD-042 e2e: EvidenceClass 81-pair NL-2 meet table, FMT-CONVCARD-1 goldens & CardRef,
# planted bad card/DistSpec rejections (218), ValidityBox checks, and MeasurandMapping (113).
# Run from the repository root: bash e2e/wp01_cards.sh
# Writes 5 NDJSON lines to ${E2E_LOG:-target/e2e/wp01_cards.ndjson} and stdout.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG="${E2E_LOG:-target/e2e/wp01_cards.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

set +e
OUT="$(CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run --locked -q -j 1 -p fforest-claim --example cards_probe </dev/null 2>&1)"
RC=$?
set -e

TS_NOW="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS_NOW" "$LOG" "$RC" "$OUT" <<'PY'
import json, sys
ts, log_path, rc, raw = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
rows = []
for line in raw.splitlines():
    s = line.strip()
    if s.startswith('{"bead":"BD-042"'):
        obj = json.loads(s)
        obj["ts"] = ts
        rows.append(obj)
if len(rows) != 5 or rc != 0 or any(r.get("verdict") != "pass" for r in rows):
    sys.stderr.write(f"cards_probe failed: rc={rc} rows={len(rows)}\n{raw}\n")
    sys.exit(8)
with open(log_path, "a", encoding="utf-8") as fh:
    for r in rows:
        enc = json.dumps(r, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        print(enc)
        fh.write(enc + "\n")
PY
