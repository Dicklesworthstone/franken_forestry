#!/usr/bin/env python3
"""Lead recomputation of the external review's headline counterexamples (R6, 2026-11-28).

Independent of the lanes' scripts: each number below is recomputed from the plan-after-R5 rule or the review's own
setup, so the lead's integration report does not rest on any lane's word. Run with `python3 -I`; prints one line per
check and `drift=0` when every value matches its expected constant.
"""
import math
from fractions import Fraction as Fr

checks = []


def check(name, got, want, tol=0.0):
    ok = (got == want) if tol == 0 else abs(got - want) <= tol
    checks.append((name, ok))
    print(f"{'ok ' if ok else 'BAD'} {name}: got {got!r} want {want!r}")


# M01. Plan-after-R5 §10.6 BettingEProcess (H0 mean <= m on [0,1]): mu = (sum x + m)/(n+1),
# var = max((sum x^2 + m^2)/(n+1) - mu^2, 1e-4), lam = clip((mu - m)/var, 0, 0.5/max(m, 1-m)), first bet 0,
# wealth *= 1 + lam (x - m). DriftMonitor: u = (count(train < x) + 0.5)/(n_t + 1); arms on u and 1 - u at
# m = min(0.5 + max(1/sqrt(n_t), 0.02), 0.9); e = (up + down)/2; alarm at e >= 1/alpha.
class Bet:
    def __init__(self, m):
        self.m, self.w, self.n, self.sx, self.sx2 = m, 1.0, 0, 0.0, 0.0

    def step(self, x):
        m = self.m
        if self.n == 0:
            lam = 0.0
        else:
            mu = (self.sx + m) / (self.n + 1)
            var = max((self.sx2 + m * m) / (self.n + 1) - mu * mu, 1e-4)
            lam = min(max((mu - m) / var, 0.0), 0.5 / max(m, 1 - m))
        self.w *= 1 + lam * (x - m)
        self.n += 1; self.sx += x; self.sx2 += x * x
        return self.w


def drift_first_alarm(train, stream, alpha=0.01):
    nt = len(train); m = min(0.5 + max(1 / math.sqrt(nt), 0.02), 0.9)
    up, down = Bet(m), Bet(m)
    for i, x in enumerate(stream, 1):
        u = (sum(1 for t in train if t < x) + 0.5) / (nt + 1)
        e = (up.step(u) + down.step(1 - u)) / 2
        if e >= 1 / alpha:
            return i, e
    return None, e


i_tie, e_tie = drift_first_alarm([0.0] * 100, [0.0] * 200)
check("M01 all-zero residuals (stationary) alarm index", i_tie, 20)
check("M01 all-zero residuals alarm e", round(e_tie, 8), round(111.98989219670906, 8))
i_out, e_out = drift_first_alarm([k / 100 for k in range(100)], [5.0] * 200)
check("M01 mirror: plan KAT x > max(train) alarm index", i_out, 20)
check("M01 mirror: plan KAT e (= tie case by symmetry)", round(e_out, 8), round(e_tie, 8))

# M04. Contrast +1 w.p. 0.999, -999 w.p. 0.001 has mean 0; P(no tail draw in n = 475) = 0.999^475.
check("M04 mean of the contrast", Fr(999, 1000) * 1 + Fr(1, 1000) * (-999), Fr(0))
check("M04 P(all-positive sample, n=475)", round(0.999 ** 475, 10), 0.6217372778)

# M11. Annual 5% discounting in lowest terms is (20/21)^t; 21^t against signed i128.
I128 = 2 ** 127 - 1
check("M11 21^28 fits i128", 21 ** 28 <= I128, True)
check("M11 21^29 exceeds i128", 21 ** 29 > I128, True)
check("M11 bits of 21^30", (21 ** 30).bit_length(), 132)
check("M11 bits of 21^60", (21 ** 60).bit_length(), 264)

# FS-04. Observed increment Y ~ N(0, s^2) pure error; E[Y | Y > 0] = s sqrt(2/pi).
check("FS-04 truncated-mean factor", round(math.sqrt(2 / math.pi), 6), 0.797885)

# FS-14A. f(x) = (x - 0.5)^2 - 0.1 on [0, 1]: both endpoints +0.15, interior -0.1.
f = lambda x: (x - Fr(1, 2)) ** 2 - Fr(1, 10)
check("FS-14A f(0) = f(1)", (f(Fr(0)), f(Fr(1))), (Fr(3, 20), Fr(3, 20)))
check("FS-14A f(1/2)", f(Fr(1, 2)), Fr(-1, 10))

# EC-01. Zero discount, one share: NAV 100 -> earn 10, distribute 9, retain 1 -> NAV 101.
check("EC-01 actual wealth (paid + closing NAV)", 9 + 101, 110)
check("EC-01 stated objective (DistCash + closing NAV)", 10 + 101, 111)

# EC-04. Exact wet-to-dry moisture law T(w) = w/(1-w); w = 0.50 +/- 0.05.
T = lambda w: w / (1 - w)
lo, hi = T(Fr(45, 100)), T(Fr(55, 100))
check("EC-04 dry image lower", round(float(lo), 7), 0.8181818)
check("EC-04 dry image upper", round(float(hi), 7), 1.2222222)
check("EC-04 shortcut T(h) = T(0.05)", round(float(T(Fr(5, 100))), 7), 0.0526316)
check("EC-04 understatement factor", round(float((hi - 1) / T(Fr(5, 100))), 2), 4.22)

# EC-03. Combustion C6H10O5 + 6 O2 -> 6 CO2 + 5 H2O: dry solids become water, so dry-solid and water balances
# cannot close separately across a recovery boiler (IUPAC 2021 standard atomic weights, abridged).
C, H, O = 12.011, 1.008, 15.999
cell, water = 6 * C + 10 * H + 5 * O, 5 * (2 * H + O)
check("EC-03 water from 162.14 g cellulose (g)", round(water, 2), 90.08)

bad = sum(1 for _, ok in checks if not ok)
print(f"r6_lead_review_checks: {len(checks)} checks; drift={bad}")
