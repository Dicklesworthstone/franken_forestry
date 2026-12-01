"""Independent Fraction oracle for exact single-market curve intersections.

Run from any directory to regenerate clearing_oracle.tsv beside this script.
Every segment pair is intersected algebraically; this deliberately does not
use the production solver's merged-knot scan. Prices enter as integer cents
and expected prices leave as exact major-currency fractions.
"""

from fractions import Fraction as F
from pathlib import Path
from random import Random


def line(a, b):
    slope = F(b[1] - a[1], b[0] - a[0])
    return slope, F(a[1]) - slope * a[0]


def at(curve, q):
    for a, b in zip(curve, curve[1:]):
        if a[0] <= q <= b[0]:
            m, c = line(a, b)
            return m * q + c
    raise ValueError("outside supplied support")


def solve(supply, demand):
    if supply[0][1] > demand[0][1]:
        return "NoTrade", None, F(demand[0][1], 100), F(supply[0][1], 100)
    cap = min(supply[-1][0], demand[-1][0])
    roots = []
    for sa, sb in zip(supply, supply[1:]):
        sm, sc = line(sa, sb)
        for da, db in zip(demand, demand[1:]):
            dm, dc = line(da, db)
            lo, hi = max(sa[0], da[0]), min(sb[0], db[0], cap)
            if lo > hi:
                continue
            if sm == dm:
                if sc == dc:
                    roots.append(F(lo))
            else:
                q = (dc - sc) / (sm - dm)
                if lo <= q <= hi:
                    roots.append(q)
    if roots:
        q = min(roots)
        p = at(supply, q) / 100
        assert p == at(demand, q) / 100
        return "Cleared", q, p, p
    return "CapacityBound", F(cap), at(supply, cap) / 100, at(demand, cap) / 100


def rational(value):
    return "-" if value is None else f"{value.numerator}/{value.denominator}"


def knots(curve):
    return ";".join(f"{q}:{p}" for q, p in curve)


def main():
    cases = [
        ("plan_base_a", [(0, 1000), (150, 2500)], [(0, 4000), (150, 1000)]),
        ("plan_base_b", [(0, 1900), (150, 2050)], [(0, 4000), (150, 1000)]),
        ("plan_shift_a", [(0, 1000), (150, 2500)], [(0, 3600), (150, 600)]),
        ("plan_shift_b", [(0, 1900), (150, 2050)], [(0, 3600), (150, 600)]),
        ("overlap", [(0, 1000), (40, 2000), (60, 2000), (100, 3000)],
         [(0, 3000), (40, 2000), (60, 2000), (100, 1000)]),
        ("multiple_crossings", [(0, 100), (30, 900), (60, 100), (100, 900)],
         [(0, 500), (100, 500)]),
        ("zero_equality", [(0, 100), (100, 900)], [(0, 100), (100, 500)]),
        ("short_capacity", [(0, 100), (40, 200)], [(0, 900), (100, 300)]),
    ]
    rng = Random(0xF0E57)
    for i in range(128):
        curves = []
        for side in range(2):
            qs = [0] + sorted(rng.sample(range(10, 161, 10), rng.randrange(2, 7)))
            ps = [rng.randrange(0, 10001) for _ in qs]
            if i % 3:
                ps[0] = 1000 if side == 0 else 9000
            curves.append(list(zip(qs, ps)))
        cases.append((f"piecewise_{i:03}", *curves))
    rows = ["# name\tsupply_q_cents\tdemand_q_cents\tkind\tq\tlower_major\tupper_major"]
    for name, supply, demand in cases:
        kind, q, lo, hi = solve(supply, demand)
        rows.append("\t".join([name, knots(supply), knots(demand), kind,
                               rational(q), rational(lo), rational(hi)]))
    Path(__file__).with_name("clearing_oracle.tsv").write_text("\n".join(rows) + "\n")
    print(f"wrote {len(cases)} exact clearing cases")


if __name__ == "__main__":
    main()
