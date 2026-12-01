#!/usr/bin/env bash
# Numeric BD-049 slice: registered point images with explicit unit bindings.
# These are synthetic arithmetic fixtures, not an admitted forestry card corpus.
set -euo pipefail
if [[ $# -ne 0 ]]; then
  echo 'usage: bash e2e/apply_card.sh' >&2
  exit 2
fi
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-target/e2e/apply_card.ndjson}"
mkdir -p "$(dirname "$LOG")"
BUILD_LOG="${LOG}.build.json"
cargo build --locked --offline -p fforest-core --example conversion_apply_probe --message-format=json >"$BUILD_LOG"
python3 -I - "$ROOT" "$LOG" "$BUILD_LOG" <<'PY'
import copy
import datetime
import hashlib
import json
import pathlib
import re
import subprocess
import sys

root, log, build = map(pathlib.Path, sys.argv[1:])
binary = None
for line in build.read_text().splitlines():
    item = json.loads(line)
    if item.get('reason') == 'compiler-artifact' and item.get('target', {}).get('name') == 'conversion_apply_probe':
        binary = item.get('executable') or binary
if binary is None:
    raise SystemExit('build did not return the probe executable')

fixtures = root / 'crates/fforest-core/tests/fixtures/conversion_apply'
def request(name, value, input_unit=21, output_unit=21, export=None):
    card = json.loads((fixtures / name).read_bytes())
    return {
        'card': card, 'book': [copy.deepcopy(card)],
        'input': {'ratio': value, 'unit': input_unit, 'measurand': copy.deepcopy(card['from'])},
        'binding': {'input': input_unit, 'output': output_unit}, 'export': export,
    }

def success(ratio, exact=None, rounding=None):
    return {'ratio': ratio, 'exact': exact, 'rounding': rounding, 'binding_retained': True}

def refusal(code, where):
    return {'code': 'FFOREST-REF-' + str(code), 'where': where}

cases = []
for name, value, expected in [('rising_segment', '5/1', '65/1'),
                              ('interior_knot', '10/1', '130/1'),
                              ('falling_segment', '15/1', '125/1')]:
    cases.append((name, request('card_interior.json', value), 0, success(expected)))
cases.append(('exact_third', request('card_thirds.json', '1/1'), 0, success('1/3')))
policy = {'rule': 'HalfEven', 'scale': 2, 'site': 'fixture-export'}
rounded = request('card_thirds.json', '1/1', export={'scale': 2, 'rounding': policy})
exact = {'mantissa': '33', 'scale': 2, 'unit': 21}
expected_record = {**policy, 'input': {'Fraction': '0001000100000000010003000000'}, 'output': exact}
cases.append(('third_explicit_rounding', rounded, 0, success('1/3', exact, expected_record)))
cases.append(('third_requires_rounding', request('card_thirds.json', '1/1', export={'scale': 2, 'rounding': None}),
              3, refusal(121, 'quantity.rounding')))
missing = request('card_interior.json', '5/1')
missing['book'] = []
cases.append(('registration_required', missing, 3, refusal(109, 'card.registration')))
changed = request('card_interior.json', '5/1')
changed['book'][0]['form']['Table'][1][1]['mantissa'] = '131'
cases.append(('same_id_changed_content', changed, 3, refusal(109, 'card.registration')))
cases.append(('declared_input_range', request('card_bounded.json', '1/1'), 3, refusal(210, 'domain.input')))
cases.append(('no_extrapolation', request('card_interior.json', '21/1'), 3, refusal(210, 'domain.input')))
cases.append(('unpinned_log_rule', request('card_log_label_only.json', '3/2', 16, 11),
              3, refusal(109, 'card.rule_edition')))
method = request('card_interior.json', '5/1')
method['input']['measurand']['method'] = 'fixture-other-method'
cases.append(('method_identity', method, 3, refusal(106, 'quantity.measurand.method')))

failed = False
with log.open('w', encoding='utf8') as output:
    for name, query, exit_code, expected in cases:
        data = json.dumps(query, sort_keys=True, separators=(',', ':')).encode()
        result = subprocess.run([binary], input=data, capture_output=True)
        if result.stderr:
            sys.stderr.buffer.write(result.stderr)
        try:
            raw = json.loads(result.stdout)
        except ValueError:
            raw = {'invalid_stdout': result.stdout.decode('utf8', 'replace')}
        if exit_code == 0:
            binding = raw.get('binding', {})
            context = binding.get('context', {})
            retained = (
                re.fullmatch('[0-9a-f]{64}', str(binding.get('id'))) is not None
                and re.fullmatch('[0-9a-f]{64}', str(raw.get('card'))) is not None
                and context.get('card') == raw.get('card')
                and context.get('from') == query['card']['from']
                and context.get('to') == query['card']['to']
                and context.get('input', {}).get('unit', {}).get('id') == query['binding']['input']
                and context.get('output', {}).get('unit', {}).get('id') == query['binding']['output']
                and raw.get('quantity', {}).get('measurand') == query['card']['to']
                and raw.get('quantity', {}).get('unit') == query['binding']['output']
            )
            observed = {
                'ratio': raw.get('quantity', {}).get('ratio'), 'exact': raw.get('exact'),
                'rounding': raw.get('rounding'), 'binding_retained': retained,
            }
        else:
            observed = {'code': raw.get('code'), 'where': raw.get('where')}
        ok = observed == expected and result.returncode == exit_code
        failed |= not ok
        row = {
            'ts': datetime.datetime.now(datetime.timezone.utc).isoformat().replace('+00:00', 'Z'),
            'bead': 'BD-049', 'step': name, 'input_sha256': hashlib.sha256(data).hexdigest(),
            'expected': expected, 'observed': observed, 'verdict': 'pass' if ok else 'fail',
            'exit_code': result.returncode,
        }
        line = json.dumps(row, sort_keys=True, separators=(',', ':'))
        print(line)
        output.write(line + '\n')
sys.exit(8 if failed else 0)
PY
