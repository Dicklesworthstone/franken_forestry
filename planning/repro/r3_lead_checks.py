"""Arithmetic behind the lead parts' round-3 numbers: §2 GATE-VALUE-01 and GATE-OPEX-01.

Run: python3 -I planning/repro/r3_lead_checks.py   (stdlib only; seeded Monte Carlo; about 10 s; exit 8 on drift)
Supersedes the GATE-VALUE-01 and GATE-OPEX-01 sections of r2_lead_checks.py, which assumed independent conditions
and bounded the geometric (log) mean of weekly cost ratios. Each check prints `name: computed (text says X)`.

GATE-VALUE-01 (§2). ADR-GYM-07's contrast vector: J = 8 (BL-2…BL-6 in CorrectlySpecified, BL-2 in each of the three
  other conditions), every lower bound > 0 at alpha_1 = 0.025. P4 §27.20's union bound sizes each contrast for power
  1 - 0.20/J, so joint power >= 0.80 needs no independence. Futility: some contrast's upper bound at alpha_1/J below
  $2.1/ac/yr, so a true $2.1 everywhere is killed with P <= alpha_1. Lower bounds on P(futility) need no
  independence (P(some) >= P(one)); the independent value is printed beside it.
GATE-OPEX-01 (§2). The owner pays the arithmetic mean weekly cost ratio. Under lognormal weeks the mean of log
  ratios bounds the geometric mean, which is lower by exp(-s^2/2), so that test passes too often at a true mean of
  0.5. Cox's lognormal-mean bound exp(ybar + s^2/2 -/+ t*sqrt(s^2/n + s^4/(2(n-1)))) targets the arithmetic mean;
  its size is checked by simulation under lognormal and gamma weeks (CV about 0.3).
"""
import math
import random
import sys
from statistics import NormalDist, mean, stdev

N = NormalDist()
bad = []


def check(name, got, want, tol):
    ok = abs(got - want) <= tol
    print(f"{'ok ' if ok else 'BAD'} {name}: {got:.6g} (text {want})")
    if not ok:
        bad.append(name)


def t_cdf(x, df, ncp=0.0, steps=4000):
    """P(T <= x) for a (noncentral) t: integrate Phi(x*sqrt(V/df) - ncp) over V ~ chi2(df), Simpson's rule."""
    def chi2_pdf(v):
        return math.exp((df / 2 - 1) * math.log(v) - v / 2 - (df / 2) * math.log(2) - math.lgamma(df / 2))
    a, b = 1e-9, df + 40 * math.sqrt(2 * df)
    h = (b - a) / steps
    s = 0.0
    for i in range(steps + 1):
        v = a + i * h
        w = 1 if i in (0, steps) else (4 if i % 2 else 2)
        s += w * chi2_pdf(v) * N.cdf(x * math.sqrt(v / df) - ncp)
    return s * h / 3


def t_quantile(p, df):
    lo, hi = 0.0, 10.0
    for _ in range(80):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if t_cdf(mid, df) < p else (lo, mid)
    return (lo + hi) / 2


# ---- §2 GATE-VALUE-01 ----
ann = (1 - 1.05 ** -30) / 0.05
sd, a1, gap = 81.76, 0.025, 2.1
z1 = N.inv_cdf(1 - a1)
snr = gap * ann / sd
check("§2 annuity factor", ann, 15.372, 5e-4)
check("§2 SNR at $2.1", snr, 0.395, 5e-4)
for J, want_n in ((4, 84), (8, 99)):
    n = math.ceil(((z1 + N.inv_cdf(1 - 0.20 / J)) / snr) ** 2)
    check(f"§2 n per condition, union bound, J = {J}", n, want_n, 0)
J, n = 8, 99
se = sd / math.sqrt(n) / ann
cut = z1 * se
p1 = lambda h: 1 - N.cdf((cut - h) / se)              # one contrast passes at true headroom h
check("§2 se at n = 99 ($/ac/yr)", se, 0.535, 5e-4)
check("§2 per-contrast power at $2.1", p1(2.1), 0.976, 5e-4)
check("§2 union-bound joint power at $2.1", 1 - J * (1 - p1(2.1)), 0.80, 5e-3)
check("§2 P(pass) bound at $0.7 (one contrast)", p1(0.7), 0.26, 5e-3)
check("§2 P(pass) bound at $0", p1(0.0), 0.025, 5e-4)
zf = N.inv_cdf(1 - a1 / J)
cf = gap - zf * se
pf = lambda h: N.cdf((cf - h) / se)                   # one contrast's UB at alpha_1/J falls below $2.1
check("§2 P(futility) at $2.1, union bound", J * pf(2.1), 0.025, 5e-4)
for h, lo_want, ind_want in ((0.0, 0.88, 1.00), (0.7, 0.45, 0.99), (1.4, 0.08, 0.47)):
    check(f"§2 P(futility) at ${h}, lower bound", pf(h), lo_want, 5e-3)
    check(f"§2 P(futility) at ${h}, independent contrasts", 1 - (1 - pf(h)) ** J, ind_want, 5e-3)
n82 = 82
p82 = 1 - N.cdf((z1 * sd / math.sqrt(n82) / ann - gap) / (sd / math.sqrt(n82) / ann))
print(f"    (the retired n = 82: per-condition power {p82:.4f}; 4 independent {p82 ** 4:.3f}; "
      f"union bound {1 - 4 * (1 - p82):.3f} < 0.80)")

# ---- §2 GATE-OPEX-01 ----
weeks = 12
t95 = t_quantile(0.95, weeks - 1)
t90 = t_quantile(0.90, weeks - 1)
check("§2 t_0.95,11", t95, 1.796, 5e-4)
lsd = 0.3
g = 0.5 * math.exp(-lsd * lsd / 2)                    # geometric mean when the arithmetic mean is 0.5
ncp = (math.log(0.5) - math.log(g)) / (lsd / math.sqrt(weeks))
check("§2 log-mean 90% test: P(pass) at a true mean ratio of 0.5", 1 - t_cdf(t90, weeks - 1, ncp), 0.22, 5e-3)


def cox(x, t):
    y = [math.log(v) for v in x]
    yb, s2 = mean(y), stdev(y) ** 2
    hw = t * math.sqrt(s2 / len(y) + s2 * s2 / (2 * (len(y) - 1)))
    return math.exp(yb + s2 / 2 - hw), math.exp(yb + s2 / 2 + hw)


rng = random.Random(20261128)


def sim(r, dist, reps=40000):
    """P(PASS: UB <= 0.5) and P(KILL: LB > 1) for 12 weeks with arithmetic mean ratio r and CV about 0.3."""
    npass = nkill = 0
    for _ in range(reps):
        if dist == "lognormal":
            mu = math.log(r) - lsd * lsd / 2
            x = [math.exp(rng.gauss(mu, lsd)) for _ in range(weeks)]
        else:
            k = 1 / (lsd * lsd)
            x = [rng.gammavariate(k, r / k) for _ in range(weeks)]
        lo, hi = cox(x, t95)
        npass += hi <= 0.5
        nkill += lo > 1.0
    return npass / reps, nkill / reps


check("§2 Cox P(pass) at 0.35, lognormal", sim(0.35, "lognormal")[0], 0.97, 0.01)
check("§2 Cox P(pass) at 0.5, lognormal", sim(0.5, "lognormal")[0], 0.06, 0.01)
check("§2 Cox P(pass) at 0.5, gamma", sim(0.5, "gamma")[0], 0.05, 0.01)
check("§2 Cox P(kill) at 1.0, lognormal", sim(1.0, "lognormal")[1], 0.04, 0.01)
check("§2 Cox P(kill) at 1.3, lognormal", sim(1.3, "lognormal")[1], 0.88, 0.01)
hw = t95 * math.sqrt(lsd ** 2 / weeks + lsd ** 4 / (2 * (weeks - 1)))
check("§2 planted series at 0.35 (log-SD 0.3): Cox UB", 0.35 * math.exp(hw), 0.410, 5e-4)
check("§2 planted series at 1.3 (log-SD 0.3): Cox LB", 1.3 * math.exp(-hw), 1.109, 5e-4)

print(f"drift={len(bad)}")
sys.exit(8 if bad else 0)
