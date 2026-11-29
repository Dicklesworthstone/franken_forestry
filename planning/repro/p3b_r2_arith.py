#!/usr/bin/env python3
"""Reproduce the P3B fixture and operating-characteristic arithmetic with stdlib."""

from fractions import Fraction as Q
from math import comb, exp, fsum, lgamma, log, log1p, pi, sqrt


def cdf(k, n, p):
    if n < 100:
        return fsum(comb(n, j) * p**j * (1 - p)**(n - j) for j in range(k + 1))
    return fsum(
        exp(lgamma(n + 1) - lgamma(j + 1) - lgamma(n - j + 1) + j * log(p) + (n - j) * log1p(-p))
        for j in range(k + 1)
    )


def upper(k, n):
    lo, hi = 0.0, 1.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if cdf(k, n, mid) > 0.05:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def emc(t, h):
    w = 349 + 1.29 * t + 0.0135 * t**2
    k = 0.805 + 0.000736 * t - 0.00000273 * t**2
    k1 = 6.27 - 0.00938 * t - 0.000303 * t**2
    k2 = 1.91 + 0.0407 * t - 0.000293 * t**2
    kh = k * h
    return (1800 / w) * (kh / (1 - kh) + (k1 * kh + 2 * k1 * k2 * kh**2) / (1 + k1 * kh + k1 * k2 * kh**2))


def gates():
    print(f"WOOD-01 CP(0/36)={upper(0, 36):.8f}")
    for name, n, k, good in (
        ("WOOD-03", 24, 3, (0.95, 0.80, 0.70)),
        ("MILL-02", 20, 3, (0.95, 0.65)),
        ("DEC-01", 36, 4, (0.95, 0.80, 0.75)),
    ):
        print(name, f"CP({k}/{n})={upper(k, n):.8f}", [(p, round(cdf(k, n, 1-p), 8)) for p in good])
    print("VAL-02", f"SE={sqrt(0.8 * 0.2 / 1000):.8f}", [(p, round(cdf(799, 1000, p), 8)) for p in (0.82, 0.78)])
    print("MKT-03 chance match on all five independent fair signs", Q(1, 2)**5)
    print("cost caps, sec/resample and core-sec for 1000 at target", 0.05 * 22.4 * 3600 / 1000, 0.010 * 1000)
    print("DEC-04/ACCT-02 shared fixtures", 9 * (20 + 20 + 142 + 142))


def fixtures():
    print("annual loads on 90/365 calendar; old implicit tons/load", float(Q(422000 * 90, 365 * 25)),
          float(Q(422000 * 90, 365 * 4464)))
    print("truck lots/trafficable day and 40-day qty", (9 * 60) // 150 * 5, 3 * 5 * 25 * 40)
    print("cost-plus fee and residual", 2425000 // 10, 277500 - 2425000 // 10)
    print("PV legs/break-evens", 73048000 - 16950000, 77335000 - 16950000, 73048000 / 100000, 77335000 / 100000)
    print("NPV at $200m", 73048000 - 200000000, 77335000 - 200000000)
    overhead = (8 * .20, 15 * .35, 25 * .60)
    haul = (0, .04 * 22 * 6 * .40, .08 * 24 * 8 * .60)
    headroom = [sum(row) for row in zip(overhead, haul, (.7, 1.2, 5.6))]
    print("headroom, central share, carry PV", headroom, 100 * headroom[1] / 60, 35 / .05)
    print("report stumpage premium and LDAF suppression/revision", 21.50 / 18.37 - 1, 6 / 15, 8 / 15,
          44.96 / 62.48 - 1)
    print("sawmill feed/recovery, OSB input/EBITDA, pulp input/EBITDA", 200e6 / 180, 200e6 / 180 * 10 * .5,
          650000 * 1.17, 650000 * 252 - 143900000, 600000 * 4.5, 600000 * 190)
    paths = [7 + 22, 18 + 8, 23 + 0]
    assert max(paths) == 29 and paths[2] == 23
    print("bucking paths", paths)
    for slope, intercept in ((Q(1, 10), 10), (Q(1, 100), 19)):
        q = (36 - intercept) / (Q(1, 5) + slope)
        print("market equilibrium after shock", float(q), float(intercept + slope*q))
    values = [(0, 0), (70, 45), (55, 52), (20, 100)]
    for slate in (values[:3], values):
        best = tuple(map(max, zip(*slate)))
        print("max regret", [max(a - b for a, b in zip(best, row)) for row in slate])
    print("reserve EV flip, CVaR", Q(15, 22), Q(4, 5) * 1_000_000)
    print("decay factors before downgrade", 1 - .015 * (30 - 14), 1 - .005 * (90 - 45))
    print("ρ at annual steps", [2**(-1 / hl) for hl in (2, 4, 10)])
    print("η × share grid extrema per η", [(eta, float(eta*.03), float(eta*.10)) for eta in (0, .1, .25, .5, 1)])
    m = emc(82.2, .55)
    print("EMC and drying time", emc(21.1, .65), m, 18 * log((90 - m) / (15 - m)))
    beta, bare = Q(20, 21), -Q(26315, 100)
    carry, mu, rho = 35, Q(43, 2), Q(3, 10)
    cut = lambda p: 100 * p + bare
    wait = lambda mean: -carry + beta * (104 * mean + bare)
    print("reservation KAT", [(p, float(cut(p)), float(wait(mu + rho*(p-mu))), float(wait(p))) for p in (18, 25)])
    threshold = (wait((1-rho)*mu) - bare) / (100 - beta*104*rho)
    print("wait advantage and interpolated break", float(wait(mu + rho * (18-mu)) - cut(18)), float(threshold))
    evpi = 300 / sqrt(2*pi)
    sd = sqrt(300**2 / 2 - evpi**2)
    print("KA-6 EVPI, SD, SE at reviewer n=512 (illustration only)", evpi, sd, sd / sqrt(512))
    losses = [0, 1_000_000]
    weights = [.96, .04]
    risk = min(z + sum(w * max(0, loss-z) for w, loss in zip(weights, losses)) / .05 for z in losses)
    assert abs(risk - 800000) < 1e-6


if __name__ == "__main__":
    gates()
    fixtures()
