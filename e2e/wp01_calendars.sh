#!/usr/bin/env bash
# BD-038 civil reporting/growth calendars and G-TIME-1, without implicit site zones.
set -euo pipefail
if [[ $# -ne 0 ]]; then
  echo 'usage: bash e2e/wp01_calendars.sh' >&2
  exit 2
fi
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-target/e2e/wp01_calendars.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"
set +e
OUT="$(CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run --locked --offline -q -j 1 -p fforest-core --example calendar_probe </dev/null 2>&1)"
RC=$?
set -e
TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS" "$LOG" "$RC" "$OUT" <<'PY'
import json, sys
ts, log, rc, raw = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
rows = []
for line in raw.splitlines():
    s = line.strip()
    if s.startswith('{"bead":"BD-038"'):
        obj = json.loads(s)
        obj["ts"] = ts
        rows.append(obj)
if rc != 0 or len(rows) != 8 or any(r.get("verdict") != "pass" for r in rows):
    sys.stderr.write(f"calendar_probe failed: rc={rc} rows={len(rows)}\n{raw}\n")
    sys.exit(8)
with open(log, "a", encoding="utf-8") as fh:
    for r in rows:
        enc = json.dumps(r, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        print(enc)
        fh.write(enc + "\n")
PY
