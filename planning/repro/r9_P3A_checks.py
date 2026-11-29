#!/usr/bin/env python3
"""Round-9 lane P3A checks (stdlib only, deterministic).

Usage:
  python3 -I planning/repro/r9_P3A_checks.py

Re-derives every number lane P3A added in round 9 (planning/reviews/R9_lane_P3A.md):
- row 7 (BD-163, BD-885): the §14.4 `ContrastFlip` grids and BD-885's three known answers;
- row 8 (BD-168): `HurdleCensoredEiv` probe (1) margin (17.9 SE) and the probe arithmetic;
- row 11 (BD-173): the §14.1 family-posterior 80% interval known answer (two-member Normal mixture);
- row 17 (BD-638, BD-887): the §14.8 GATE-GROW-VOI-01 (7) portfolio fixtures P1-P6 by exact enumeration (App. D.9
  EVSI with backward induction), and the paired-SE margin (>= 7) of each optimum at n = 4,096 under common draws;
- row 19 (BD-470): the §13.8 LCMS patch floor (5 pixels at 30 m).
Prints one line per check, ends with `drift=0`, exits 8 on any drift.
"""
from __future__ import annotations

import itertools
import math
import sys
from fractions import Fraction as F


def check(label: str, actual, expected) -> int:
    ok = actual == expected
    print(f"{label}: {actual}" + ("" if ok else f"  [EXPECTED {expected}]"))
    return 0 if ok else 1


def close(label: str, actual: float, expected: float, tol: float) -> int:
    ok = abs(actual - expected) <= tol
    print(f"{label}: {actual:.6f}" + ("" if ok else f"  [EXPECTED {expected} ± {tol}]"))
    return 0 if ok else 1


# ----------------------------------------------------------------------------- row 7: ContrastFlip (§14.4)
K_GRID = [F(1, 10), F(1, 5), F(1, 3), F(1, 2), F(1), F(2), F(3), F(5), F(10)]
A_GRID = [F(1, 2), F(2, 3), F(3, 4), F(7, 8), F(1), F(8, 7), F(4, 3), F(3, 2), F(2)]
L_GRID = [F(j, 8) for j in range(9)]


def contrast_flip(g, grid, x0):
    """§14.4: margin and ceiling of the sign change nearest x0 on the 9-point grid (40 halvings, default-side end);
    with no sign change the margin is the nearest bracket edge minus x0, at its ceiling."""
    s0 = g(x0) > 0
    best = None
    for lo, hi in zip(grid, grid[1:]):
        if (g(lo) > 0) != (g(hi) > 0):
            d = min(abs(lo - x0), abs(hi - x0))
            if best is None or d < best[0]:
                best = (d, lo, hi)
    if best is None:
        edge = min((grid[0], grid[-1]), key=lambda e: abs(e - x0))
        return edge - x0, abs(edge - x0)
    _, lo, hi = best
    for _ in range(40):
        mid = (lo + hi) / 2
        if (g(mid) > 0) == (g(lo) > 0):
            lo = mid
        else:
            hi = mid
    end = lo if (g(lo) > 0) == s0 else hi
    edge = grid[0] if end < x0 else grid[-1]
    return end - x0, abs(edge - x0)


def row7() -> int:
    d = 0
    d += check("row7 grids: 9 points each, reciprocal-symmetric k and a, default included",
               (len(K_GRID), len(A_GRID), len(L_GRID), all(1 / x in K_GRID for x in K_GRID),
                all(1 / x in A_GRID for x in A_GRID), F(1) in K_GRID and F(1, 2) in L_GRID),
               (9, 9, 9, True, True, True))
    m, c = contrast_flip(lambda k: k - F(452, 1000), K_GRID, F(1))
    d += close("row7 KAT g(k) = k - 0.452: margin", float(m), -0.548, 1e-12)
    d += check("row7 KAT g(k) = k - 0.452: ceiling 0.9 (lower edge side)", c, F(9, 10))
    m, c = contrast_flip(lambda a: a - F(17, 10), A_GRID, F(1))
    d += close("row7 KAT g(a) = a - 1.7: margin", float(m), 0.7, 1e-12)
    d += check("row7 KAT g(a) = a - 1.7: ceiling 1 (upper edge 2)", c, F(1))
    m, c = contrast_flip(lambda k: F(1), K_GRID, F(1))
    d += check("row7 KAT no flip: margin -0.9 at ceiling 0.9", (m, c), (F(-9, 10), F(9, 10)))
    return d


# ----------------------------------------------------------------------------- row 8: HurdleCensoredEiv probe 1
def row8() -> int:
    d = 0
    sigma_y = math.sqrt(2 * 0.15 ** 2 + 2 * 0.1 ** 2 / 12)  # two endpoint errors plus two 0.1-in rounding steps
    d += close("row8 zero-growth SD of observed dDBH (0.15 in errors, 0.1 in rounding)", sigma_y, 0.21602, 5e-6)
    d += check("row8 probe (1) bound 0.05 in in SEs of a 6,000-stem mean", round(0.05 / (sigma_y / math.sqrt(6000)), 1),
               17.9)
    p = 0.9545
    tail = sum(math.comb(100, j) * p ** j * (1 - p) ** (100 - j) for j in range(90, 101))
    d += check("row8 P(>=90/100 | 0.9545) per Wald criterion and over the three Wald criteria",
               (round(tail, 3), round(tail ** 3, 3)), (0.994, 0.982))
    return d


# ----------------------------------------------------------------------------- row 11: family 80% interval
def phi(x: float) -> float:
    return 0.5 * (1 + math.erf(x / math.sqrt(2)))


def mixture_quantile(w, mu, s, q):
    lo, hi = min(mu) - 10 * max(s), max(mu) + 10 * max(s)
    for _ in range(200):
        mid = (lo + hi) / 2
        if sum(wi * phi((mid - m) / si) for wi, m, si in zip(w, mu, s)) < q:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def row11() -> int:
    d = 0
    w1 = 1 / (1 + math.exp(-2.0))
    d += close("row11 BD-846 weights from sum-loglik (-10, -12): w1", w1, 0.880797, 5e-7)
    w = (w1, 1 - w1)
    q10 = mixture_quantile(w, (0.0, 2.0), (1.0, 1.0), 0.10)
    q90 = mixture_quantile(w, (0.0, 2.0), (1.0, 1.0), 0.90)
    d += close("row11 KAT mixture q10 (mu = (0, 2), sd = (1, 1))", q10, -1.2084, 5e-5)
    d += close("row11 KAT mixture q90", q90, 1.8060, 5e-5)
    d += close("row11 KAT: single N(0,1) q90 for contrast", mixture_quantile((1.0,), (0.0,), (1.0,), 0.9), 1.2816, 5e-5)
    return d


# ----------------------------------------------------------------------------- row 17: VOI portfolio (§14.7)
class Fixture:
    """Finite world: omega = (theta, errors) with exact prior; each menu row maps omega to a signal; values V(a, theta)
    at the late decision (zero lead, so delay = 0)."""

    def __init__(self, name, omegas, actions, value, rows, budget, two_stage):
        self.name, self.omegas, self.actions, self.value = name, omegas, actions, value
        self.rows, self.budget, self.two_stage = rows, budget, two_stage  # rows: list of (name, cost, signal_fn)


def best_action(fx, members):
    """members: list of (prob, omega) consistent with the observed signals; returns (action, unnormalized value)."""
    best = None
    for a in fx.actions:
        v = sum(p * fx.value(a, om[0]) for p, om in members)
        if best is None or v > best[1]:
            best = (a, v)
    return best


def value_given(fx, members, bought):
    """Expected unnormalized late value of observing the rows in `bought` (then acting) over `members`."""
    groups = {}
    for p, om in members:
        key = tuple(fx.rows[r][2](om) for r in sorted(bought))
        groups.setdefault(key, []).append((p, om))
    return sum(best_action(fx, g)[1] for g in groups.values())


def cost(fx, rows):
    return sum(fx.rows[r][1] for r in rows)


def policies(fx):
    """Every budget-feasible policy with its exact net: one-stage sets, or (S1, optimal S2 per stage-1 class)."""
    n = len(fx.rows)
    members = list(fx.omegas)
    base = best_action(fx, members)[1]
    out = {}
    for k in range(n + 1):
        for s1 in itertools.combinations(range(n), k):
            if cost(fx, s1) > fx.budget:
                continue
            if not fx.two_stage:
                out[(s1, ())] = value_given(fx, members, s1) - base - cost(fx, s1)
                continue
            groups = {}
            for p, om in members:
                groups.setdefault(tuple(fx.rows[r][2](om) for r in s1), []).append((p, om))
            total, rule = F(0), []
            rest = [r for r in range(n) if r not in s1]
            for key, g in sorted(groups.items()):
                pg = sum(p for p, _ in g)
                opts = []
                for j in range(len(rest) + 1):
                    for s2 in itertools.combinations(rest, j):
                        if cost(fx, s1) + cost(fx, s2) <= fx.budget:
                            opts.append((value_given(fx, g, s2) - pg * cost(fx, s2), s2))
                v, s2 = max(opts, key=lambda o: (o[0], [-x for x in o[1]]))
                total += v
                rule.append((key, s2))
            out[(s1, tuple(rule))] = total - base - cost(fx, s1)
    return out, base


def realized_all(fx, pol):
    """Per-draw late value minus cost of a policy on every omega (common random numbers: one omega per draw for all
    policies). Actions come from the exact posterior of the rows bought on that path."""
    s1, rule = pol
    rule = dict(rule)

    def bought(om):
        b = list(s1)
        if fx.two_stage:
            b += list(rule.get(tuple(fx.rows[r][2](om) for r in s1), ()))
        return tuple(sorted(b))

    groups = {}
    for p, om in fx.omegas:
        b = bought(om)
        groups.setdefault((b, tuple(fx.rows[r][2](om) for r in b)), []).append((p, om))
    act = {k: best_action(fx, g)[0] for k, g in groups.items()}
    out = []
    for p, om in fx.omegas:
        b = bought(om)
        a = act[(b, tuple(fx.rows[r][2](om) for r in b))]
        out.append((p, fx.value(a, om[0]) - cost(fx, b)))
    return out


def paired_z(fx, pols, best, n=4096):
    rb = realized_all(fx, best)
    zs = []
    for other in pols:
        if other == best:
            continue
        ro = realized_all(fx, other)
        diffs = [(p, x - y) for (p, x), (_, y) in zip(rb, ro)]
        mean = sum(p * x for p, x in diffs)
        var = sum(p * (x - mean) ** 2 for p, x in diffs)
        se = math.sqrt(float(var)) / math.sqrt(n)
        zs.append(math.inf if se == 0 else float(mean) / se)
    return min(zs)


def bern(p_true):
    """Error variable: 0 (correct) with probability p_true, 1 (flipped) otherwise."""
    return [(F(p_true), 0), (1 - F(p_true), 1)]


def world(thetas, errs):
    """Product prior over theta values and independent error variables."""
    out = []
    for th, pt in thetas:
        for combo in itertools.product(*errs):
            p = pt
            for q, _ in combo:
                p *= q
            out.append((p, (th, tuple(e for _, e in combo))))
    return out


HALF = F(1, 2)
LH = [("L", HALF), ("H", HALF)]


def flipped(x, e):
    return x if e == 0 else ("H" if x == "L" else "L")


def fixtures():
    fx = []
    # P1 redundant: two independent 90% cruises of one stand; the second adds nothing.
    om = world(LH, [bern(F(9, 10)), bern(F(9, 10))])
    fx.append(Fixture("P1", om, ["defer", "harvest"],
                      lambda a, th: F(0) if a == "defer" else (F(100) if th == "H" else F(-100)),
                      [("A", F(10), lambda o: flipped(o[0], o[1][0])), ("B", F(20), lambda o: flipped(o[0], o[1][1]))],
                      F(30), False))
    # P2/P3 complementary: a joint supply contract pays only if both stands are H; exact cruises A ($8), B ($16).
    th2 = [((a, b), HALF * HALF) for a in "LH" for b in "LH"]
    om2 = world(th2, [])
    v2 = lambda a, th: F(0) if a == "no" else (F(120) if th == ("H", "H") else F(-80))
    rows2 = [("A", F(8), lambda o: o[0][0]), ("B", F(16), lambda o: o[0][1])]
    fx.append(Fixture("P2", om2, ["no", "sign"], v2, rows2, F(24), False))
    fx.append(Fixture("P3", om2, ["no", "sign"], v2, rows2, F(24), True))
    # P4 correlated: cruise A 80% ($1); cruise B by the same crew repeats A's error ($3); lidar C 80% independent ($1).
    om4 = world(LH, [bern(F(8, 10)), bern(F(8, 10))])
    v4 = lambda a, th: F(0) if a == "defer" else (F(100) if th == "H" else F(-200))
    rows4 = [("A", F(1), lambda o: flipped(o[0], o[1][0])), ("B", F(3), lambda o: flipped(o[0], o[1][0])),
             ("C", F(1), lambda o: flipped(o[0], o[1][1]))]
    fx.append(Fixture("P4", om4, ["defer", "harvest"], v4, rows4, F(4), False))
    # P5 shared: one flight covers three stands at 80% ($20); a cruise covers one stand at 90% ($15); budget 30.
    th5 = [(t, HALF ** 3) for t in itertools.product("LH", repeat=3)]
    om5 = world(th5, [bern(F(8, 10))] * 3 + [bern(F(9, 10))] * 3)
    acts5 = list(itertools.product((0, 1), repeat=3))
    v5 = lambda a, th: sum((F(100) if th[j] == "H" else F(-100)) * a[j] for j in range(3))
    rows5 = [("F", F(20), lambda o: tuple(flipped(o[0][j], o[1][j]) for j in range(3)))]
    rows5 += [(f"C{j + 1}", F(15), (lambda j: lambda o: flipped(o[0][j], o[1][3 + j]))(j)) for j in range(3)]
    fx.append(Fixture("P5", om5, acts5, v5, rows5, F(30), False))
    # P6 mill scale: scale bias b in {0, -8%}, volume v in {0.98, 1.02}; lump sum $970 or pay-as-cut 1000*v*(1+b).
    th6 = [((b, v), HALF * HALF) for b in (F(0), F(-8, 100)) for v in (F(98, 100), F(102, 100))]
    om6 = world(th6, [])
    v6 = lambda a, th: F(970) if a == "lump" else 1000 * th[1] * (1 + th[0])
    rows6 = [("scale-check", F(6), lambda o: o[0][0]), ("re-cruise", F(6), lambda o: o[0][1])]
    fx.append(Fixture("P6", om6, ["lump", "pac"], v6, rows6, F(6), False))
    return fx


def label(fx, pol):
    s1, rule = pol
    names = "{" + ",".join(fx.rows[r][0] for r in s1) + "}"
    if fx.two_stage:
        names += " then " + ";".join(f"{k}->{{{','.join(fx.rows[r][0] for r in s2)}}}" for k, s2 in rule)
    return names


EXPECT = {  # fixture: (optimum, its net, runner-up net)
    "P1": ("{A}", F(30), F(20)),
    "P2": ("{A,B}", F(6), F(2)),
    "P3": ("{A} then ('H',)->{B};('L',)->{}", F(14), F(10)),
    "P4": ("{A,C}", F(26), F(24)),  # {B,C} 24 (B repeats A's error), {A} and {C} 19
    "P5": ("{F}", F(70), F(50)),
    "P6": ("{scale-check}", F(9), F(0)),
}


def row17() -> int:
    d = 0
    for fx in fixtures():
        pols, _ = policies(fx)
        ranked = sorted(pols.items(), key=lambda kv: -kv[1])
        (best, net), (_, second) = ranked[0], ranked[1]
        d += check(f"row17 {fx.name} exact optimum, net, runner-up net", (label(fx, best), net, second),
                   EXPECT[fx.name])
        z = paired_z(fx, list(pols), best)
        d += check(f"row17 {fx.name} optimum leads every feasible policy by >= 7 paired SE at n = 4,096 (z = {z:.2f})",
                   z >= 7, True)
    # P6 EVSIs (scale check 15 vs re-cruise 4.6, §14.8 (7)) and P4 joint EVSIs
    fx = fixtures()
    p6 = fx[5]
    base = best_action(p6, p6.omegas)[1]
    d += check("row17 P6 EVSI scale-check, re-cruise", (value_given(p6, p6.omegas, (0,)) - base,
                                                       value_given(p6, p6.omegas, (1,)) - base), (F(15), F(23, 5)))
    p4 = fx[3]
    base = best_action(p4, p4.omegas)[1]
    d += check("row17 P4 EVSI {A}, {A,B}, {A,C}", tuple(value_given(p4, p4.omegas, s) - base
                                                         for s in ((0,), (0, 1), (0, 2))), (F(20), F(20), F(28)))
    return d


# ----------------------------------------------------------------------------- row 19: LCMS patch floor
def row19() -> int:
    area_m2 = 5 * 30 * 30
    return check("row19 LCMS 5-pixel floor at 30 m: ha and ac (2 dp)",
                 (area_m2 / 1e4, round(area_m2 / 4046.8564224, 2)),
                 (0.45, 1.11))


def main() -> int:
    drift = row7() + row8() + row11() + row17() + row19()
    print(f"drift={drift}")
    return 0 if drift == 0 else 8


if __name__ == "__main__":
    sys.exit(main())
