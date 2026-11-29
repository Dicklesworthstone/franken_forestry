#!/usr/bin/env python3
"""R8 P2 checks (stdlib, seeded): the §7.4 calibration meet and the §10.9 GATE-FCST-03 rho estimator.

1. Calibration meet (§7.4, BD-045). Implements the meet exactly as §7.4 words it and checks, exhaustively over every
   flag set of size <= 2 drawn from a 9-flag universe: commutativity, associativity, `DriftAlarm` absorbing, then
   `NotCalibratable`, a kind surviving only when every input carries it, and an empty set acting as `Uncalibrated`.
2. rho estimator (§10.9, BD-116). With A = max(0, F/F_0.05 - 1), F_0.05 the lower 5% quantile of F(Q-1, Q(m-1)),
   the upper bound A/(m+A) covers rho with probability 0.95, and the same form with F_0.05 = 1 is the one-way
   ANOVA estimator (MSB - MSW)/(MSB + (m-1) MSW). Checked on seeded balanced archives
   (Q = 8 quarters, m = 72: §10.9's eight quarters and 576 due sales). At rho = 0 the clipped bound covers
   trivially, so coverage is checked at rho > 0.

Prints one line per check and `drift=0` last; exit 8 on any drift.
Run: python3 -I planning/repro/r8_P2_checks.py
"""
import itertools
import random
import sys

POSITIVE = ("ProspectivelyEvaluated", "NoDetectedDrift", "WithinTolerance", "SkillDemonstrated")
UNIVERSE = [("ProspectivelyEvaluated", "r1"), ("WithinTolerance", "r1"), ("WithinTolerance", "r2"),
            ("SkillDemonstrated", "r1"), ("Uncalibrated", None), ("DriftAlarm", "r1"), ("DriftAlarm", "r2"),
            ("HindcastOnly", "s1"), ("NotCalibratable", "n1")]


def norm(s):
    return frozenset(s) if s else frozenset({("Uncalibrated", None)})


def meet2(a, b):
    a, b = norm(a), norm(b)
    alarms = {f for f in a | b if f[0] == "DriftAlarm"}
    if alarms:
        return frozenset(alarms)
    nc = {f for f in a | b if f[0] == "NotCalibratable"}
    if nc:
        return frozenset(nc)
    common = {f[0] for f in a} & {f[0] for f in b}
    out = {f for f in a | b if f[0] in common}
    return frozenset(out) if out else frozenset({("Uncalibrated", None)})


def check_meet():
    sets = [frozenset()] + [frozenset(c) for k in (1, 2) for c in itertools.combinations(UNIVERSE, k)]
    bad = 0
    for a, b in itertools.product(sets, repeat=2):
        if meet2(a, b) != meet2(b, a):
            bad += 1
        m = meet2(a, b)
        if any(f[0] == "DriftAlarm" for f in a | b) and not all(f[0] == "DriftAlarm" for f in m):
            bad += 1
        for f in m:   # a positive or hindcast kind survives only when both inputs carry it
            if f[0] in POSITIVE + ("HindcastOnly",) and not ({f[0]} <= {g[0] for g in norm(a)} and
                                                            {f[0]} <= {g[0] for g in norm(b)}):
                bad += 1
    for a, b, c in itertools.product(sets, repeat=3):
        if meet2(meet2(a, b), c) != meet2(a, meet2(b, c)):
            bad += 1
    if meet2(frozenset(), frozenset()) != frozenset({("Uncalibrated", None)}):
        bad += 1
    print(f"calibration meet: {len(sets)} flag sets, {len(sets) ** 3} triples; violations={bad}")
    return bad


def f_null_quantile(q, df1, df2, n, rng):
    draws = sorted((rng.gammavariate(df1 / 2, 2) / df1) / (rng.gammavariate(df2 / 2, 2) / df2) for _ in range(n))
    return draws[int(q * n)]


def archive_f(Q, m, rho, rng):
    sb, sw = rho ** 0.5, (1 - rho) ** 0.5
    groups = []
    for _ in range(Q):
        u = rng.gauss(0, 1) * sb
        groups.append([u + rng.gauss(0, 1) * sw for _ in range(m)])
    means = [sum(g) / m for g in groups]
    grand = sum(means) / Q
    msb = m * sum((x - grand) ** 2 for x in means) / (Q - 1)
    msw = sum((y - mu) ** 2 for g, mu in zip(groups, means) for y in g) / (Q * (m - 1))
    return msb, msw


def check_rho():
    rng = random.Random(20261128)
    Q, m = 8, 72
    f05 = f_null_quantile(0.05, Q - 1, Q * (m - 1), 200_000, rng)
    bad = 0
    for rho in (0.01, 0.05, 0.2):
        reps, cover, ident = 3000, 0, 0
        for _ in range(reps):
            msb, msw = archive_f(Q, m, rho, rng)
            F = msb / msw
            A = max(0.0, F / f05 - 1)
            cover += rho <= A / (m + A)
            a1 = max(0.0, F - 1)
            anova = max(0.0, (msb - msw) / (msb + (m - 1) * msw))
            ident += abs(a1 / (m + a1) - anova) > 1e-12
        cov = cover / reps
        ok = abs(cov - 0.95) <= 0.015 and ident == 0
        bad += not ok
        print(f"rho={rho}: F_0.05={f05:.4f}; upper-bound coverage {cov:.4f} (target 0.95); "
              f"rho-hat vs ANOVA mismatches {ident}")
    return bad


def main():
    drift = check_meet() + check_rho()
    print(f"r8_P2: drift={drift}")
    return 0 if drift == 0 else 8


if __name__ == "__main__":
    sys.exit(main())
