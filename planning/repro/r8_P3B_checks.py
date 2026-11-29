#!/usr/bin/env python3
"""Round-8 Lane P3B checks (stdlib only, deterministic).

Usage:
  python3 -I planning/repro/r8_P3B_checks.py

Re-derives the §17.7 fixed-price check known answer added for VALIDATION_PROBE_R7 §9.2 row 13 (D4): daily outlet
headroom under `MillClosure` and `Curtailment` shocks, fill in descending netback order, `unmatched_volume` and
`stranded_lots[]`. Prints `drift=0` on success and exits 8 on drift.
"""
from __future__ import annotations

import sys
from fractions import Fraction as F


def check(label: str, actual, expected) -> int:
    ok = actual == expected
    print(f"{label}: {actual}" + ("" if ok else f"  [EXPECTED {expected}]"))
    return 0 if ok else 1


def headroom(hi: F, days: int, closure_day: int | None, curtail: tuple[int, int, int, int] | None) -> F:
    """Exact sum over days of hi/days times the day factor: 0 from the closure day (1-based) on, shifts/running on
    curtailment days (first, last, shifts, running), else 1."""
    total = F(0)
    for d in range(1, days + 1):
        f = F(1)
        if closure_day is not None and d >= closure_day:
            f = F(0)
        elif curtail is not None and curtail[0] <= d <= curtail[1]:
            f = F(curtail[2], curtail[3])
        total += hi / days * f
    return total


def fill(cut: F, outlets: list[tuple[str, F, F]]) -> tuple[dict[str, F], F]:
    """Fill outlets (name, netback, headroom) by descending netback, ties by name; negative netback takes nothing."""
    left, taken = cut, {}
    for name, netback, room in sorted(outlets, key=lambda o: (-o[1], o[0])):
        q = min(left, room) if netback >= 0 else F(0)
        taken[name] = q
        left -= q
    return taken, left


def main() -> int:
    drift = 0
    a = headroom(F(600), 30, None, (21, 30, 1, 2))
    b = headroom(F(300), 30, 11, None)
    drift += check("outlet A headroom (600 t, 1 of 2 shifts on days 21-30)", a, F(500))
    drift += check("outlet B headroom (300 t, closes on day 11)", b, F(100))
    taken, unmatched = fill(F(1000), [("A", F(12), a), ("B", F(9), b), ("C", F(-1), F(1000))])
    drift += check("filled A, B, C (C has a negative netback)", (taken["A"], taken["B"], taken["C"]),
                   (F(500), F(100), F(0)))
    drift += check("unmatched_volume", unmatched, F(400))
    stranded = [("landing-1", "sawlog", "period-1", unmatched)] if unmatched > 0 else []
    drift += check("stranded_lots count and quantity sum", (len(stranded), sum(x[3] for x in stranded)),
                   (1, unmatched))
    drift += check("filled + unmatched = cut", sum(taken.values()) + unmatched, F(1000))
    print(f"r8_P3B: 6 checks; drift={drift}")
    return 8 if drift else 0


if __name__ == "__main__":
    sys.exit(main())
