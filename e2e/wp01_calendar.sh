#!/usr/bin/env bash
# BD-038 e2e: zone rules from the pinned tzdata release, site days, reporting and growth periods,
# and G-TIME-1. Runs the ten steps of the calendar_probe example.
# Usage: bash e2e/wp01_calendar.sh
set -euo pipefail
if [[ $# -ne 0 ]]; then
  echo 'usage: bash e2e/wp01_calendar.sh' >&2
  exit 2
fi
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-target/e2e/wp01_calendar.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"
set +e
OUT="$(CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run --locked --offline -q -j 2 -p fforest-core --example calendar_probe </dev/null 2>&1)"
RC=$?
set -e
python3 -I - "$LOG" "$RC" "$OUT" <<'PY'
import datetime, json, sys
log, rc, raw = sys.argv[1], int(sys.argv[2]), sys.argv[3]
STEPS = [
    "tzdata_release_named", "posix_footer_2100", "ticket_0359_previous_day", "ttpt_jul_aug",
    "ldaf_q1", "custom_wrap_tiles", "day_of_year_0229_refused", "growth_leap_year_366",
    "boundary_mismatch_118", "golden_period_rule_custom",
]
ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
rows = [json.loads(s) for s in map(str.strip, raw.splitlines()) if s.startswith('{"bead":"BD-038"')]
with open(log, "a", encoding="utf-8") as out:
    for row in rows:
        line = json.dumps({"ts": ts, **row}, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        print(line)
        out.write(line + "\n")
if rc != 0 or [r["step"] for r in rows] != STEPS or any(r["verdict"] != "pass" for r in rows):
    sys.stderr.write(f"calendar_probe failed: rc={rc} rows={len(rows)}\n{raw}\n")
    sys.exit(8)
PY
