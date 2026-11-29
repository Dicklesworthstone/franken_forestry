"""Recompute every worked number in Appendix D, and the lead's worked numbers in §1.4, §2 and §36.2.

Run: python3 -I planning/repro/appendix_d.py   (stdlib only; exit 8 if any printed value drifts from the text)
Each check prints `name: computed (text says X)`. The owning part governs a gate or known answer; this script
checks that Appendix D and the lead's sections agree with it.
"""
import math
import sys
from fractions import Fraction as F
from statistics import NormalDist

N = NormalDist()
bad = []


def check(name, got, want, tol):
    ok = abs(got - want) <= tol
    print(f"{'ok ' if ok else 'BAD'} {name}: {got:.6g} (text {want})")
    if not ok:
        bad.append(name)


def binom_cdf(k, n, p):
    lp, lq = math.log(p), math.log1p(-p)
    return sum(math.exp(math.lgamma(n + 1) - math.lgamma(x + 1) - math.lgamma(n - x + 1) + x * lp + (n - x) * lq)
               for x in range(k + 1))


def cp_upper(k, n, alpha):
    """One-sided Clopper-Pearson upper bound: P(X <= k; n, p) = alpha."""
    lo, hi = k / n, 1.0
    for _ in range(80):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if binom_cdf(k, n, mid) > alpha else (lo, mid)
    return hi


# D.1 discounting and value
check("D.1 1.05^-30", 1.05 ** -30, 0.231377, 5e-7)
check("D.1 e^-1.5", math.exp(-1.5), 0.223130, 5e-7)
check("D.1 1.05^-6", 1.05 ** -6, 0.7462, 5e-5)
check("D.1 step-discount inflation", 1.05 ** -6 / 1.05 ** -30, 3.23, 5e-3)
g = F(105, 100) ** 28
lev = (2150 - 300 * g) / (g - 1)
thin = 160 * F(105, 100) ** 13 / (g - 1)
check("D.1 KA-1a LEV, no carry", float(lev), 333.53, 5e-3)
check("D.1 KA-1a LEV, $35 carry", float(lev - F(35) / F(5, 100)), -366.47, 5e-3)
check("D.1 KA-1b thin revenue (20 t/ac pulp at $8/t)", 20 * 8, 160, 0)
check("D.1 KA-1b thin term", float(thin), 103.32, 5e-3)
check("D.1 KA-1b LEV, no carry", float(lev + thin), 436.85, 5e-3)
check("D.1 KA-1b LEV, $35 carry", float(lev + thin - 700), -263.15, 5e-3)
check("D.1 KA-7 NPV", -100 + 600 / 1.05 ** 35, 8.77, 5e-3)

# D.2 and D.3 sample sizes and alpha spending
z80 = N.inv_cdf(0.8)
c = (N.inv_cdf(0.95) + z80) ** 2
check("D.2 n coefficient", c, 6.18, 5e-3)
check("D.2 n at delta 0.2", math.ceil(c / 0.04), 155, 0)
check("D.2 MDE coefficient z_0.95 + z_0.80", math.sqrt(c), 2.486, 5e-4)
for i, want in ((1, 1.27), (2, 1.69), (5, 2.31), (10, 2.80), (20, 3.30)):
    a = 0.05 / (i * (i + 1))
    check(f"D.3 multiplier i={i}", (N.inv_cdf(1 - a) + z80) ** 2 / c, want, 5e-3)
check("D.3 bound over 200 requests (%)", 100 * 0.05 * (1 - 1 / 201), 4.975, 5e-4)

# D.4 design effect and D.5 quarterly wealth / replay screen
check("D.4 n_eff of 600 at rho 0.5", 600 / (1 + 11 * 0.5), 92.3, 0.05)
check("D.5 quarterly max wealth 1.5^7 (8 quarters, 1st bet 0)", 1.5 ** 7, 17.1, 0.05)
check("D.5 replay minimum due sales (8 quarters x 72)", 8 * 72, 576, 0)

# D.6 exact binomial
check("D.6 p_U(83; 2000)", cp_upper(83, 2000, 0.05), 0.0496, 5e-5)
check("D.6 p_U(84; 2000)", cp_upper(84, 2000, 0.05), 0.0501, 5e-5)
check("D.6 0/20 bound", 1 - 0.05 ** (1 / 20), 0.1391, 5e-5)

# D.9 value of information
check("D.9 KA-6 EVPI", 300 * N.pdf(0), 119.68, 5e-3)

# D.11 basal-area constant
check("D.11 k_BA = pi/576", math.pi / 576, 0.0054541539, 5e-11)
check("D.11 k_BA print form", round(math.pi / 576, 6), 0.005454, 0)

# §1.4: FS-1 at the comparator's harvest rate (4 t/ac/yr x $17.4/t, less carry and reforestation per year)
gross = 4 * 17.4
check("§1.4 net cash, high", gross - 15 - 300 / 28, 44, 0.5)
check("§1.4 net cash, low", gross - 35 - 450 / 25, 17, 0.5)
check("§1.4 net cash, central", gross - 25 - 375 / 26.5, 30, 0.5)
check("§1.4 share multiplier, central", 60 / (gross - 25 - 375 / 26.5), 2.0, 0.05)
check("§1.4 share multiplier, high cash", 60 / (gross - 15 - 300 / 28), 1.4, 0.05)
check("§1.4 share multiplier, low cash", 60 / (gross - 35 - 450 / 25), 3.6, 0.05)
check("§1.4 market-model share (%)", 100 * 5.7 / 60, 9.5, 0.05)
check("§1.4 robust + market ($/ac/yr)", 16.3 - 2.0, 14.3, 1e-9)
check("§1.4 share of $60 (%)", 100 * 14.3 / 60, 24, 0.5)
check("§1.4 capitalised at 5% ($M)", 14.3e5 / 0.05 / 1e6, 29, 0.5)
check("§1.4 capitalised at 4% ($M)", 14.3e5 / 0.04 / 1e6, 36, 0.5)

# §2 GATE-VALUE-01 normal planning reference (exact PairedT n = 101, futility and GATE-OPEX-01: r4_lead_checks.py)
ann = (1 - 1.05 ** -30) / 0.05
z1 = N.inv_cdf(1 - 0.025)
check("§2 annuity factor", ann, 15.37245, 5e-6)
snr = 2.1 * ann / 81.76
check("§2 SNR at $2.1", snr, 0.395, 5e-4)
J = 8                                     # ADR-GYM-07's contrast vector; union bound (P4 §27.20)
n_joint = math.ceil(((z1 + N.inv_cdf(1 - 0.20 / J)) / snr) ** 2)
check("§2 normal-planning n per condition, union bound, J = 8", n_joint, 99, 0)
p_one = N.cdf(snr * math.sqrt(n_joint) - z1)
check("§2 normal joint P(pass) at $2.1, union bound", 1 - J * (1 - p_one), 0.804, 5e-4)
check("§2 normal P(pass) bound at $0.7, n = 99", N.cdf(0.7 * ann / 81.76 * math.sqrt(n_joint) - z1), 0.258, 5e-4)
# exact PairedT (n = 101) and GATE-OPEX-01: planning/repro/r4_lead_checks.py

# §36.2 re-runs of GATE-CAL-02 (N = 2,000): largest k with CP upper bound <= 0.05 at 1 - alpha_j
for j, a, k_want, pp in ((1, 0.05, 83, (0.998, 0.947, 0.042)), (2, 0.025, 80, (0.995, 0.897, 0.020)),
                          (3, 0.05 / 6, 76, (0.982, 0.788, 0.006))):
    k = max(x for x in range(60, 120) if cp_upper(x, 2000, a) <= 0.05)
    check(f"§36.2 run {j} threshold", k, k_want, 0)
    for p, want in zip((0.03, 0.035, 0.05), pp):
        check(f"§36.2 run {j} P(pass) at {p:.1%}", binom_cdf(k, 2000, p), want, 6e-4)

print(f"drift={len(bad)}")
sys.exit(8 if bad else 0)
