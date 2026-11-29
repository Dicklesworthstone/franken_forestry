"""GATE-CAL-01/02 sizing, the calibration-gate compute cost and the §10.6 monitor alarm levels (P2 §10.6, §10.9).

Run: python3 -I planning/repro/cal_gates.py
1. GATE-CAL-01. Worlds are independent. In each world the sealer draws one hidden slot J uniformly from the 12
   scored slots, and I = 1 if the 80% interval covers at J. I is Bernoulli(mu) whatever the dependence between a
   world's slots, so the count S over R worlds is exactly Binomial(R, mu). Pass: S/R in [0.75, 0.85]. Sizing
   compares Hoeffding, KL-Chernoff and the exact binomial; three challenges must all pass with joint
   probability >= 0.95 at mu = 0.80 (0.95^(1/3) each), and P(pass | 0.70) <= 0.05 per challenge.
2. GATE-CAL-02. N = 2,000 independent null worlds; the cutoff is the largest k with P(X <= k | 0.05) <= 0.05.
3. Cost. W = (3R + N) worlds x A_cal arm-equivalents x 4.30 core-s per world-arm (P4 §27.14: t_step = 2,500 x 200
   x 43 x 100 ns = 2.15 s, t_buck = t_step). A_cal = 10 is ASSUMED, above truth + foil + an 8-member stack over 24
   of 43 periods (5.6).
4. Monitors on blocks of m = 12 PITs, T = 24 blocks: two-sided CUSUM (k = 0.5) threshold h for a null
   false-alarm probability <= 0.01 under within-block independence; the PIT e-process pair (fs-eproc
   BettingEProcess bet, alarm at 2/alpha_PIT = 200) on null sequences and on planted shifts.
"""
import math
import random
from statistics import NormalDist

PHI = NormalDist()
LO, HI = 0.75, 0.85


def binom_row(n, p):
    lp, lq = math.log(p), math.log1p(-p)
    lg = math.lgamma
    return [math.exp(lg(n + 1) - lg(k + 1) - lg(n - k + 1) + k * lp + (n - k) * lq) for k in range(n + 1)]


def band(r):
    return math.ceil(LO * r - 1e-9), math.floor(HI * r + 1e-9)


def ppass(r, p):
    a, b = band(r)
    return sum(binom_row(r, p)[a:b + 1])


def kl(a, b):
    return a * math.log(a / b) + (1 - a) * math.log((1 - a) / (1 - b))


def first(pred, lo=10, hi=5000):
    return next(r for r in range(lo, hi) if pred(r))


def robust(t):
    ok = lambda r: ppass(r, 0.8) >= t and ppass(r, 0.7) <= 0.05
    return first(lambda r: all(ok(x) for x in range(r, r + 40)))


def gate_cal01():
    print("== GATE-CAL-01 sizing (worlds per challenge) ==")
    for t in (0.95, 0.95 ** (1 / 3)):
        h = first(lambda r: 2 * math.exp(-2 * r * 0.0025) <= 1 - t and math.exp(-2 * r * 0.0025) <= 0.05)
        c = first(lambda r: math.exp(-r * kl(0.85, 0.8)) + math.exp(-r * kl(0.75, 0.8)) <= 1 - t
                  and math.exp(-r * kl(0.75, 0.7)) <= 0.05)
        print(f"target {t:.5f}: Hoeffding {h}, KL-Chernoff {c}, exact (every R from here on) {robust(t)}")
    for r in (246, 370):
        print(f"R = {r}: band {band(r)}, P(pass|0.80) {ppass(r, 0.8):.4f}, joint of 3 {ppass(r, 0.8) ** 3:.4f},"
              f" P(pass|0.70) {ppass(r, 0.7):.4f}")
    r = 370
    k70 = math.ceil(0.70 * r - 1e-9)                       # foil passes the "< 0.70" test when S' < k70
    for f in (0.60, 0.65, 0.66):
        print(f"foil coverage {f}: P(S'/R < 0.70) = {sum(binom_row(r, f)[:k70]):.4f}")


def gate_cal02(n=2000):
    print("== GATE-CAL-02 ==")
    row = binom_row(n, 0.05)
    cdf = lambda k: sum(row[:k + 1])
    k = max(j for j in range(200) if cdf(j) <= 0.05)
    print(f"N = {n}: cutoff {k}; P(X<=83|0.05) {cdf(83):.6f}, P(X<=84|0.05) {cdf(84):.6f}")
    for p in (0.03, 0.035, 0.05):
        print(f"P(pass | {p}) = {sum(binom_row(n, p)[:k + 1]):.4f}")


def cost(r=370, n=2000, a_cal=10, s_per_arm=4.30, cores=36, ref_cap_core_h=22.4):
    worlds = 3 * r + n
    core_h = worlds * a_cal * s_per_arm / 3600
    print(f"== Cost == worlds {worlds}, {core_h:.1f} core-h, {core_h / cores * 60:.0f} min on {cores} cores,"
          f" {core_h / ref_cap_core_h:.2f} x the GATE-GYM-COST-01 cap; A_cal actual {10 * 24 / 43:.1f}")


class Bet:
    """fs-eproc BettingEProcess (frankensim/crates/fs-eproc/src/lib.rs:60): H0 mean <= m, x in [0, 1]."""

    def __init__(self, m):
        self.m, self.lw, self.n, self.s, self.ss = m, 0.0, 0, 0.0, 0.0

    def observe(self, x):
        mu = (self.s + self.m) / (self.n + 1)
        var = max((self.ss + self.m * self.m) / (self.n + 1) - mu * mu, 1e-4)
        lam = min(max((mu - self.m) / var, 0.0), 0.5 / max(self.m, 1 - self.m))
        self.lw += math.log1p(lam * (x - self.m))
        self.n, self.s, self.ss = self.n + 1, self.s + x, self.ss + x * x
        return self.lw


def pit_run(rng, blocks, m, shift, sd_ratio, thr=math.log(200)):
    """First block at which either averaged pair reaches 200, or None."""
    loc, disp = (Bet(0.5), Bet(0.5)), (Bet(1 / 3), Bet(2 / 3))
    for b in range(1, blocks + 1):
        u = [PHI.cdf((rng.gauss(0, 1) + shift) * sd_ratio) for _ in range(m)]
        xl = sum(u) / m
        xd = sum(4 * (v - 0.5) ** 2 for v in u) / m
        el = math.log((math.exp(loc[0].observe(xl)) + math.exp(loc[1].observe(1 - xl))) / 2)
        ed = math.log((math.exp(disp[0].observe(xd)) + math.exp(disp[1].observe(1 - xd))) / 2)
        if max(el, ed) >= thr:
            return b
    return None


def monitors(seed=20261127, reps=20000, t=24, m=12):
    print("== Monitors ==")
    rng = random.Random(seed)
    maxima = []
    for _ in range(reps):
        hi = lo = top = 0.0
        for _ in range(t):
            z = rng.gauss(0, 1)
            hi, lo = max(0.0, hi + z - 0.5), max(0.0, lo - z - 0.5)
            top = max(top, hi, lo)
        maxima.append(top)
    maxima.sort()
    print(f"CUSUM k=0.5, T={t}: h for P(alarm) <= 0.01 is {maxima[int(0.99 * reps)]:.2f} ({reps} null runs)")
    nulls = [pit_run(rng, t, m, 0.0, 1.0) for _ in range(4000)]
    print(f"PIT pair null false alarms over {t} blocks: {sum(x is not None for x in nulls)} of 4000")
    for name, shift, sd in (("location 0.5 sd", 0.5, 1.0), ("location 1 sd", 1.0, 1.0),
                            ("forecast sd 0.7x true", 0.0, 1 / 0.7)):
        hits = sorted(x or 10 ** 6 for x in (pit_run(rng, 200, m, shift, sd) for _ in range(2000)))
        print(f"PIT planted {name}: median alarm block {hits[1000]}, 90th pct {hits[1800]}")


if __name__ == "__main__":
    gate_cal01()
    gate_cal02()
    cost()
    monitors()
