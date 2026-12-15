"""Bounded synthetic cases. No licenses, real accounts or solver executions."""
from itertools import product

# An independent source census requires two charges. The declared and
# submitted sets can accidentally agree when both omit the same charge.
populations = list(product((False, True), repeat=2))
pairs = list(product(populations, repeat=2))
matches = [(d, j) for d, j in pairs if d == j]
complete = [(d, j) for d, j in matches if all(d)]
assert (len(pairs), len(matches), len(complete)) == (16, 4, 1)
print("16 pairs, 4 matching populations, 1 covers both required charges")

# Keep all 3,200 tonnes shipped. Each outlet has capacity 1,600.
# The ceiling applies to shared debtor P on A and B at invoice time.
def allocate(earlier_collection):
    room = 1_040_000 - (480_000 - earlier_collection)
    choices = 0
    best = (-1, None)
    ties = 0
    for a in range(1601):
        for b in range(1600 - a, 1601):
            c = 3200 - a - b
            choices += 1
            exposure = 350 * a + 300 * b
            if exposure > room:
                continue
            settled = exposure + 150 * c
            if settled > best[0]:
                best = (settled, (a, b, c))
                ties = 1
            elif settled == best[0]:
                ties += 1
    assert choices == 1_282_401 and ties == 1
    print(choices, "physical mixes, prior collection", earlier_collection, "best", best)
    return best


assert allocate(0) == (800_000, (1600, 0, 1600))
assert allocate(480_000) == (1_040_000, (1600, 1600, 0))
