#!/usr/bin/env bash
# BD-034: compare independent canonical fixtures and exercise real refusal exits.
set -euo pipefail
if [[ $# -ne 0 ]]; then
  echo 'usage: bash e2e/wp01_measurand.sh' >&2
  exit 2
fi
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-target/e2e/wp01_measurand.ndjson}"
mkdir -p "$(dirname "$LOG")"
BUILD_LOG="${LOG}.build.json"
cargo build --locked --offline -p fforest-core --example measurand_probe --message-format=json >"$BUILD_LOG"
python3 -I - "$ROOT" "$LOG" "$BUILD_LOG" <<'PY'
import datetime
import hashlib
import json
import pathlib
import subprocess
import sys

root, log, build = map(pathlib.Path, sys.argv[1:])
binary = None
for line in build.read_text().splitlines():
    item = json.loads(line)
    if item.get('reason') == 'compiler-artifact' and item.get('target', {}).get('name') == 'measurand_probe':
        binary = item.get('executable') or binary
if binary is None:
    raise SystemExit('build did not return the probe executable')

cases = [
    ('encode', 'encode', 0, 'golden'),
    ('compare', 'compare', 0, {'equal': False}),
    ('mapped', 'mix', 0, {'card': '11' * 32, 'status': 'Mapped'}),
    ('unmapped', 'mix', 3, 'FFOREST-REF-113'),
    ('kind_change', 'register', 3, 'FFOREST-REF-113'),
]
failed = False
with log.open('w', encoding='utf8') as output:
    for name, operation, exit_code, expected in cases:
        data = (root / 'crates/fforest-core/tests/fixtures/measurand' / (name + '.json')).read_bytes()
        request = json.dumps({'op': operation, 'input': json.loads(data)}, sort_keys=True, separators=(',', ':')).encode()
        result = subprocess.run([binary], input=request, capture_output=True)
        if result.stderr:
            sys.stderr.buffer.write(result.stderr)
        try:
            observed = json.loads(result.stdout)
        except ValueError:
            observed = {'invalid_stdout': result.stdout.decode('utf8', 'replace')}
        if expected == 'golden':
            golden = (root / 'crates/fforest-core/tests/golden/units/measurand_plain.json').read_bytes()
            expected = json.loads(golden)
            ok = result.stdout == golden + b'\n'
        elif isinstance(expected, str):
            observed = observed.get('code')
            ok = observed == expected
        else:
            ok = observed == expected
        ok = ok and result.returncode == exit_code
        failed |= not ok
        row = {
            'ts': datetime.datetime.now(datetime.timezone.utc).isoformat().replace('+00:00', 'Z'),
            'bead': 'BD-034', 'step': name, 'input_sha256': hashlib.sha256(request).hexdigest(),
            'expected': expected, 'observed': observed, 'verdict': 'pass' if ok else 'fail',
            'exit_code': result.returncode,
        }
        line = json.dumps(row, sort_keys=True, separators=(',', ':'))
        print(line)
        output.write(line + '\n')
sys.exit(8 if failed else 0)
PY
