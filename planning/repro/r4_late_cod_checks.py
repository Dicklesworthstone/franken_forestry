#!/usr/bin/env python3
"""Reproduce arithmetic and small contract fixtures for the late P3A/P3B/P4 routes."""

from fractions import Fraction
from random import Random


def check(label, actual, expected):
    print(f"{label}: {actual}")
    if actual != expected:
        print(f"  expected {expected}")
        return 1
    return 0


def continuation_cost():
    # §14.4: each grid cell steps a stand for 60 years and bucks it at 9 ages.
    records = 200
    step = records * 60 * Fraction(100, 10**9)
    buck = records * 9 * Fraction(2, 10**6)
    cells = 5 * 13 * 3 * 5
    table = cells * (step + buck)
    shared = cells // 5 * step + cells * buck
    # §27.20 provides the design n. One table per condition and paired cluster.
    tables = 4 * 475
    hours = tables * table / 3600
    return sum((
        check("grid cells", cells, 975),
        check("seconds per tuple", table, Fraction("4.68")),
        check("seconds per tuple, shared stepping", shared, Fraction("3.744")),
        check("reference request tables", tables, 1900),
        check("reference request table core-hours", hours, Fraction("2.47")),
    ))


def carry_timing():
    carry, discount = 35, Fraction(20, 21)
    price = 18
    next_price = Fraction("21.50") + Fraction("0.30") * (price - Fraction("21.50"))
    bare = Fraction("-263.15")
    now = 100 * price + bare
    late = discount * (104 * next_price + bare - carry)
    late_with_start_year_carry = discount * (104 * next_price + bare) - carry
    bare_excluding_carry = bare + carry * discount / (1 - discount)
    no_carry_gain = discount * (104 * next_price + bare_excluding_carry) - (100 * price + bare_excluding_carry)
    return sum((
        check("start-year bias against waiting", late - late_with_start_year_carry, Fraction(5, 3)),
        check("gain from waiting, cents", round((late - now) * 100), 20472),
        check("carry cancels in the gain", late - now, no_carry_gain),
    ))


def quota_band():
    # Contract, outlet, product, period, accepted quantity on the signed basis.
    receipts = [
        ("A", "mill", "pulp", "summer", 3),
        ("A", "mill", "pulp", "summer", 2),
        ("B", "mill", "pulp", "summer", 4),
        ("A", "mill", "saw", "summer", 4),
        ("A", "mill", "pulp", "winter", 7),
    ]
    row = ("A", "mill", "pulp", "summer")
    accepted = sum(qty for *coordinates, qty in receipts if tuple(coordinates) == row)
    lo, hi = 5, 8
    return sum((
        check("contract-specific accepted volume", accepted, lo),
        check("closed band in every draw", [lo <= qty <= hi for qty in (4, accepted, 8, 9)],
              [False, True, True, False]),
    ))


def continuation_enclosure():
    rng = Random(20261128)
    # The diagonally opposite corners alone miss the extrema of 2x − y. The four corners bound
    # its bilinear interpolant. The nonlinear correction shows why the true value still needs a proof.
    corners = [2 * x - y for x in (0, 1) for y in (0, 1)]
    points = [(Fraction(rng.randrange(101), 100), Fraction(rng.randrange(101), 100)) for _ in range(64)]
    interior_peak = 2 * Fraction(1, 2) + 8 * Fraction(1, 2) * (1 - Fraction(1, 2))
    return sum((
        check("full cell bounds", (min(corners), max(corners)), (-1, 2)),
        check("bilinear draws within corner bounds", all(-1 <= 2 * x - y <= 2 for x, y in points), True),
        check("same-corner nonlinear peak escapes bounds", interior_peak > max(corners), True),
    ))


def main():
    drift = continuation_cost() + carry_timing() + quota_band() + continuation_enclosure()
    print(f"r4_late_cod_checks: drift={drift}")
    return int(drift != 0)


if __name__ == "__main__":
    raise SystemExit(main())
