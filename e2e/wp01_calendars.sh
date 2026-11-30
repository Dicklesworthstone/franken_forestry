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
BUILD_LOG="${LOG}.build.json"
cargo build --locked --offline -p fforest-core --example calendar_probe --message-format=json >"$BUILD_LOG"
python3 -I - "$LOG" "$BUILD_LOG" <<'PY'
import datetime
import hashlib
import json
import pathlib
import subprocess
import sys

log, build = map(pathlib.Path, sys.argv[1:])
binary = None
for line in build.read_text().splitlines():
    item = json.loads(line)
    if item.get('reason') == 'compiler-artifact' and item.get('target', {}).get('name') == 'calendar_probe':
        binary = item.get('executable') or binary
if binary is None:
    raise SystemExit('build did not return the probe executable')

def date(y, m, d):
    return {'year': y, 'month': m, 'day': d}
ttpt = {'source': 'ttpt', 'periods': 'Bimonthly'}
ldaf = {'source': 'ldaf', 'periods': 'Quarterly'}
growth = {'year_boundary': {'month': 3, 'day': 1}, 'region': 'fixture-gulf-south'}
def aggregate(start, end):
    return {'Dates': {'start': start, 'end': end}}
cases = [
    ('ttpt_leap', {'op': 'reporting', 'calendar': ttpt, 'date': date(2024, 2, 29)}, 0,
     {'period': {'source': 'ttpt', 'start': date(2024, 1, 1), 'end': date(2024, 2, 29)}, 'days': 60}),
    ('ldaf_century', {'op': 'reporting', 'calendar': ldaf, 'date': date(1900, 2, 28)}, 0,
     {'period': {'source': 'ldaf', 'start': date(1900, 1, 1), 'end': date(1900, 3, 31)}, 'days': 90}),
    ('growth_ticks', {'op': 'growth', 'calendar': growth, 'from': date(2023, 2, 28), 'to': date(2025, 3, 1)}, 0,
     {'ticks': [date(2023, 3, 1), date(2024, 3, 1), date(2025, 3, 1)]}),
    ('whole_period_union', {'op': 'boundary', 'calendar': {'Reporting': ttpt},
     'declared': aggregate(date(2024, 1, 1), date(2024, 4, 30))}, 0, {'aligned': True}),
    ('foreign_boundary', {'op': 'boundary', 'calendar': {'Reporting': ldaf},
     'declared': aggregate(date(2024, 1, 1), date(2024, 2, 29))}, 3, 'FFOREST-REF-118'),
    ('partial_growth_year', {'op': 'boundary', 'calendar': {'Growth': growth},
     'declared': aggregate(date(2024, 3, 1), date(2025, 2, 27))}, 3, 'FFOREST-REF-118'),
    ('invalid_leap_boundary', {'op': 'growth', 'calendar': dict(growth, year_boundary={'month': 2, 'day': 29}),
     'from': date(2023, 1, 1), 'to': date(2025, 1, 1)}, 8, 'FFOREST-REF-218'),
    ('bounded_output', {'op': 'growth', 'calendar': growth,
     'from': date(-10000, 1, 1), 'to': date(10000, 1, 1)}, 2, 'FFOREST-REF-110'),
]
failed = False
with log.open('w', encoding='utf8') as output:
    for step, request, exit_code, expected in cases:
        raw = json.dumps(request, sort_keys=True, separators=(',', ':')).encode()
        result = subprocess.run([binary], input=raw, capture_output=True)
        if result.stderr:
            sys.stderr.buffer.write(result.stderr)
        try:
            observed = json.loads(result.stdout)
        except ValueError:
            observed = {'invalid_stdout': result.stdout.decode('utf8', 'replace')}
        if isinstance(expected, str):
            observed = observed.get('code')
        ok = observed == expected and result.returncode == exit_code
        failed |= not ok
        row = {'ts': datetime.datetime.now(datetime.timezone.utc).isoformat().replace('+00:00', 'Z'),
               'bead': 'BD-038', 'step': step, 'input_sha256': hashlib.sha256(raw).hexdigest(),
               'expected': expected, 'observed': observed, 'exit_code': result.returncode,
               'verdict': 'pass' if ok else 'fail'}
        line = json.dumps(row, sort_keys=True, separators=(',', ':'))
        print(line)
        output.write(line + '\n')
sys.exit(8 if failed else 0)
PY
