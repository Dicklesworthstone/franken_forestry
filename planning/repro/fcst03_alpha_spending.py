"""GATE-FCST-03 feasibility at M3 (P2 §10.9; R1 integration with MOR C062/C066).

Run: python3 -I planning/repro/fcst03_alpha_spending.py
Same anytime-valid test as .mor/run-20261127T233000Z/repro/p02_power.py: a two-sided normal-mixture
e-process on standardized paired score differences d_i ~ N(delta, 1), mixing scale tau = delta, rejecting
when M_n >= 1/alpha_i with S_n > 0. alpha_i = alpha/[i(i+1)] (E089). First-hit times from one simulation per
alpha give n80, the smallest n with P(reject by n) >= 0.8. Two seeds show the Monte Carlo spread.
Lane rate: about 290 resolutions per year (C062: BCTS 133 licences + 10 no-bid sales in Apr-Dec 2025, WA DNR
about 100 sales in FY2026), assumed independent after conditioning on appraisal, so n_eff = n at best.
"""
import math
import random
from statistics import NormalDist

N = NormalDist()
ALPHA, POWER, DELTA = 0.05, 0.80, 0.2


def fixed_n(delta, alpha):
    return math.ceil(((N.inv_cdf(1 - alpha) + N.inv_cdf(POWER)) / delta) ** 2)


def n80(delta, alpha, tau, seed, nmax=2000, reps=6000):
    rng = random.Random(seed)
    thr, t2, hits = math.log(1 / alpha), tau * tau, []
    for _ in range(reps):
        s, hit = 0.0, nmax + 1
        for n in range(1, nmax + 1):
            s += rng.gauss(delta, 1.0)
            v = 1 + n * t2
            if s > 0 and -0.5 * math.log(v) + t2 * s * s / (2 * v) >= thr:
                hit = n
                break
        hits.append(hit)
    hits.sort()
    return hits[math.ceil(POWER * reps) - 1]


def main():
    rate = (133 + 10) * 12 / 9 + 100          # resolutions per year
    print(f"lane rate {rate:.0f}/yr; by month 18: {18 * rate / 12:.0f}; fixed-n at alpha: {fixed_n(DELTA, ALPHA)}")
    for i in (0, 1, 2, 3, 5):
        a = ALPHA if i == 0 else ALPHA / (i * (i + 1))
        ns = [n80(DELTA, a, DELTA, seed) for seed in (11, 29)]
        months = [12 * n / rate for n in ns]
        print(f"i={i} alpha_i={a:.5f} anytime n80={ns} -> month {min(months):.1f}-{max(months):.1f}")


if __name__ == "__main__":
    main()
