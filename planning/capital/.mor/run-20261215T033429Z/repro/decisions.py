"""Executable examples for Forestry capital tasks. Synthetic arithmetic only."""
from fractions import Fraction
from itertools import product

# An event is (date, positive cost, positive receipt), all in property cents.
def replay(events):
    balance = required = 0
    first = None
    for date in sorted({e[0] for e in events}):
        balance -= sum(cost for t, cost, _ in events if t == date)
        required = max(required, -balance)
        if balance < 0 and first is None:
            first = date
        balance += sum(receipt for t, _, receipt in events if t == date)
    return balance, required, first


def harvest(amount, when, opening):
    offers = (([], [(when, 0, amount)]), ([], [(2, 100, 0), (3, 0, 151)]))
    results = {}
    for i, j in product(range(2), repeat=2):
        name = ('X' * i + 'Y' * j) or 'idle'
        results[name] = replay(offers[0][i] + offers[1][j])
    eligible = [name for name, (_, requirement, _) in results.items() if requirement <= opening]
    return max(eligible, key=lambda k: results[k][0]), results['XY'], eligible


original = harvest(100, 1, 0)
revised = harvest(99, 1, 0)
restored = harvest(99, 1, 1)
same_day = harvest(100, 2, 0)
assert original == ('XY', (151, 0, None), ['idle', 'X', 'XY'])
assert revised == ('X', (150, 1, 2), ['idle', 'X'])
assert restored == ('XY', (150, 1, 2), ['idle', 'X', 'XY'])
assert same_day == ('X', (151, 100, 2), ['idle', 'X'])
for label, result in zip(('original', 'revised', 'restored', 'same-day'),
                         (original, revised, restored, same_day), strict=True):
    print(label, 'winner', result[0], 'XY (value, opening needed, first gap at zero)', result[1])

# Equal weights, baseline 1, alpha 2/3. The worst third is the largest loss.
def quantile_integrals(outcomes):
    ordered = sorted(outcomes)
    return tuple(Fraction(sum(ordered[:k]), 3) for k in (1, 2, 3))


a, b = (0, 1, 3), (0, 2, 2)
qa, qb = quantile_integrals(a), quantile_integrals(b)
assert qa[-1] == qb[-1] == Fraction(4, 3)
assert max(1-x for x in a) == max(1-x for x in b) == 1
assert qa[0] == qb[0] and qa[1] == Fraction(1, 3) and qb[1] == Fraction(2, 3)
print('EV 4/3 and CVaR 1 for both. Lower quantile integral at 2/3:', qa[1], qb[1])
