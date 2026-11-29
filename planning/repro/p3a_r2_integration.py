"""Re-derive every number P3A states that its round-2 integration added or changed (stdlib only).

Usage: python3 -I planning/repro/p3a_r2_integration.py
Exits 1 on the first value that disagrees with the plan text. Exact rationals where P3A says exact.
Sections, in plan order:
  §13.1  FS-1 cell counts.            §13.4  coverage-atom largest-remainder rounding (a worked cell).
  §14.1  memory, allocations, the independent-error share.
  §14.3  ESS/N at a 20:1 Bayes factor; the FS-3 R_s = 8 memory.
  §14.4  t_table, the reference request, KILL-GROW-COST's 300 ns trigger, the actor rollout.
  §14.7  the VOI stop constant; GATE-GROW-VOI-01's binomial.
  §14.8  RECOVER-01 (joint and per-coefficient), SBC-01 bins, HOLDOUT-01's Hargreaves index, CONTRAST-01 at rho = 0.
  §15.1  KA-1a/KA-1b on the pinned stumpage table, margins, thresholds, the fragile alternative table.
  §16.3  the safe dual bound on a small LP with a deliberately wrong dual.
"""
from fractions import Fraction as F
from math import acos, comb, cos, erf, exp, pi, sin, sqrt, tan, radians
import sys


def check(label, got, want, tol):
    ok = abs(got - want) <= tol
    print(f"{'ok ' if ok else 'BAD'} {label}: {got:.6f} (plan {want})")
    if not ok:
        sys.exit(1)


def binom_tail(n, k, p):
    return sum(comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(k, n + 1))


def phi(x):
    return 0.5 * (1 + erf(x / sqrt(2)))


def inv_phi(p):
    lo, hi = -10.0, 10.0
    for _ in range(200):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if phi(mid) < p else (lo, mid)
    return (lo + hi) / 2


GIB = 2 ** 30

# §13.1 FS-1 = 100,000 ac
m2 = F(100000) * F(4046856422, 1000000)          # international acre = 4,046.856422 m²
check("§13.1 cells at 30 m", float(m2 / 900), 449651, 1)
check("§13.1 cells at 10 m", float(m2 / 100), 4046856, 1)

# §13.4 largest remainder on one 30 m cell: exact atom areas (cm²) summing to 9,000,000
atoms = [F(9000001, 3), F(8999998, 3), F(9000001, 3)]   # fractional parts 1/3, 1/3, 1/3: a three-way tie
assert sum(atoms) == 9000000, sum(atoms)
floors = [a.numerator // a.denominator for a in atoms]
rest = 9000000 - sum(floors)
order = sorted(range(len(atoms)), key=lambda i: (-(atoms[i] - floors[i]), i))
for i in order[:rest]:
    floors[i] += 1
check("§13.4 atoms sum to the cell after largest remainder", sum(floors), 9000000, 0)
assert floors == [3000001, 2999999, 3000000], floors   # the tie goes to the lowest idx

# §14.1 memory at 2,500 stands x 200 records x 64 draws
for label, stands, rs, rec_b, want in [("FS-1 R_s=1 27 B", 2500, 1, 27, 0.80), ("FS-1 R_s=1 32 B", 2500, 1, 32, 0.95),
                                       ("FS-1 R_s=8 27 B", 2500, 8, 27, 6.4), ("FS-3 R_s=1 27 B", 50000, 1, 27, 16.1),
                                       ("FS-3 R_s=1 32 B", 50000, 1, 32, 19.1), ("FS-3 R_s=8 27 B", 50000, 8, 27, 129),
                                       ("FS-3 R_s=8 32 B", 50000, 8, 32, 153)]:
    check(f"§14.1 memory {label} (GiB)", stands * 200 * 64 * rs * rec_b / GIB, want, 0.5 * 10 ** -(len(str(want).split('.')[-1]) if '.' in str(want) else 0) + 1e-9)
check("§14.1 Vec allocations per FS-1 world (M)", 2500 * 64 * 9 / 1e6, 1.44, 1e-9)
check("§14.1 Vec allocations at FS-3 (M)", 50000 * 64 * 9 / 1e6, 28.8, 1e-9)
rel_sd = 0.077 / sqrt(2500)
share = (0.077 ** 2 / 2500) / (0.05 ** 2 + 0.077 ** 2 / 2500)
check("§14.1 independent relative SD", rel_sd, 0.00154, 5e-6)
check("§14.1 independent variance share", share, 0.00095, 5e-6)

# §14.3 ADR-GROW-09: two members at a 20:1 Bayes factor
w = [F(20, 21), F(1, 21)]
check("§14.3 ESS/N at 20:1", float(1 / sum(x * x for x in w) / 2), 0.5499, 5e-5)

# §14.4 cost terms (planning values)
c_rec, c_buck = 100e-9, 2.0e-6
t_table = 975 * (200 * 60 * c_rec + 200 * 9 * c_buck)
check("§14.4 t_table (s)", t_table, 4.68, 5e-3)
check("§14.4 t_table, 195 physics cells (s)", 195 * 200 * 60 * c_rec + 975 * 200 * 9 * c_buck, 3.74, 5e-3)
arms = 391 * 4 * 6
check("§14.4 reference world-arms", arms, 9384, 0)
t_step43 = 2500 * 200 * 43 * c_rec
t_buck43 = 2500 * 200 * 1.5 * 43 / 30 * c_buck
check("§14.4 t_step at H_max (s)", t_step43, 2.15, 1e-9)
check("§14.4 t_buck at H_max (s)", t_buck43, 2.15, 1e-9)
check("§14.4 reference physics (core-h)", arms * (t_step43 + t_buck43) / 3600, 11.21, 5e-3)
cap = 22.4 * 3600
c_star = (cap / arms - t_buck43) / (2500 * 200 * 43)
check("§14.8 KILL-GROW-COST trigger c_rec (ns)", c_star * 1e9, 300, 0.5)
check("§14.8 t_step at the trigger (s)", cap / arms - t_buck43, 6.44, 5e-3)
check("§14.8 physics at 1 µs (core-h)", arms * (2500 * 200 * 43 * 1e-6 + t_buck43) / 3600, 61.6, 0.05)
roll30 = 64 * 2500 * 200 * 30 * c_rec
check("§14.4 rollout single-thread (s)", roll30, 96, 1e-9)
check("§14.4 rollout per world-arm (core-h)", arms * 64 * 2500 * 200 * 43 * c_rec / 3600, 359, 1)
check("§14.4 slab rebuild pass (MB)", 2500 * 200 * 27 / 1e6, 13.5, 1e-9)

# §14.7 VOI stop: Bonferroni over five looks at 0.05 family-wise, two-sided
check("§14.7 z per look", inv_phi(1 - 0.01 / 2), 2.576, 5e-4)
check("GATE-GROW-VOI-01 P(>=97 | 0.99)", binom_tail(100, 97, 0.99), 0.982, 5e-4)
check("GATE-GROW-VOI-01 P(>=97 | 0.95)", binom_tail(100, 97, 0.95), 0.258, 5e-4)
check("GATE-GROW-VOI-01 P(>=97 | 0.90)", binom_tail(100, 97, 0.90), 0.008, 5e-4)

# §14.8 RECOVER-01
p2se = 2 * phi(2) - 1
check("§14.8 per-replicate p (joint region)", p2se, 0.9545, 5e-5)
check("§14.8 P(PASS | 0.9545)", binom_tail(100, 90, p2se), 0.994, 5e-4)
check("§14.8 P(PASS | 0.85)", binom_tail(100, 90, 0.85), 0.099, 5e-4)
check("§14.8 P(PASS | 0.80)", binom_tail(100, 90, 0.80), 0.006, 5e-4)
check("§14.8 per-coefficient rule, k = 2", binom_tail(100, 90, p2se ** 2), 0.725, 5e-4)
check("§14.8 per-coefficient rule, k = 5", binom_tail(100, 90, p2se ** 5), 0.0034, 5e-5)
print(f"    per-coefficient rule, k = 8: {binom_tail(100, 90, p2se ** 8):.3g} (review: 5e-7)")
# SBC-01: 64 draws give 65 rank values; 13 bins of 5; 10 quantities at alpha 0.001 each
assert 13 * 5 == 64 + 1
check("§14.8 SBC-01 family-wise false fail", 1 - (1 - 0.001) ** 10, 0.00996, 5e-5)
# HOLDOUT-01 Hargreaves, FAO-56 eq. 52, sanity at Ra = 15 mm/day, tmax 30, tmin 18
check("§14.8 Hargreaves at Ra = 15 mm/day (mm/day)", 0.0023 * 15 * (24 + 17.8) * sqrt(12), 4.996, 5e-4)
phi_lat, J = radians(31), 196                     # 31°N, 15 July
dr = 1 + 0.033 * cos(2 * pi * J / 365)
dl = 0.409 * sin(2 * pi * J / 365 - 1.39)
ws = acos(-tan(phi_lat) * tan(dl))
ra_mm = 0.408 * (24 * 60 / pi) * 0.0820 * dr * (ws * sin(phi_lat) * sin(dl) + cos(phi_lat) * cos(dl) * sin(ws))
check("§14.8 Ra at 31°N in mid-July (mm/day)", ra_mm, 16.6, 0.1)
# CONTRAST-01 at rho = 0 is binomial over 100 stand types
check("§14.8 CONTRAST-01 P(>=88 | 0.90), rho = 0", binom_tail(100, 88, 0.90), 0.80, 0.01)

# §15.1 KA-1a/KA-1b, exact rationals
r = F(105, 100)


def G(T, b=125, c=6):
    return 2150 + b * (T - 28) - c * (T - 28) ** 2


def lev(T, thin, b=125, c=6):
    gross = G(T, b, c) + (160 * r ** (T - 15) if thin else 0) - 300 * r ** T
    return gross / (r ** T - 1)


check("§15.1 1.05^28", float(r ** 28), 3.920129, 5e-7)
for thin, nocarry, carry in [(False, 333.533625, -366.466375), (True, 436.852297, -263.147703)]:
    v = lev(28, thin)
    check(f"§15.1 LEV(28) {'thinned' if thin else 'unthinned'}", float(v), nocarry, 5e-6)
    check(f"§15.1 LEV(28) {'thinned' if thin else 'unthinned'} with carry", float(v - F(35) / F(5, 100)), carry, 5e-6)
check("§15.1 thin add-on", float(160 * r ** 13 / (r ** 28 - 1)), 103.32, 5e-3)
for thin in (False, True):
    best = max(range(16, 41), key=lambda T: lev(T, thin))
    check(f"§15.1 T* {'thinned' if thin else 'unthinned'}", best, 28, 0)
check("§15.1 G(27), G(29)", G(27) + G(29) / 10000, 2019.2269, 1e-9)
check("§15.1 margin unthinned over 29", float(lev(28, False) - lev(29, False)), 1.66, 5e-3)
check("§15.1 margin thinned over 27", float(lev(28, True) - lev(27, True)), 2.86, 5e-3)
check("§15.1 thinned LEV(26)", float(lev(26, True)), 423.745, 5e-4)
check("§15.1 thinned LEV(30)", float(lev(30, True)), 425.066, 5e-4)
alt = max(range(16, 41), key=lambda T: lev(T, True, 120, 3))
check("§15.1 alternative table thinned T*", alt, 27, 0)
check("§15.1 alternative table margin", float(lev(27, True, 120, 3) - lev(28, True, 120, 3)), 0.0671, 5e-5)
for label, cont, want in [("thinned", lev(28, True) - 700, 2279.34), ("unthinned", lev(28, False) - 700, 2274.18)]:
    check(f"§15.1 age-29 flip threshold, {label} continuation", float(r * 2150 + 35 + F(5, 100) * cont), want, 5e-3)
check("§15.1 thin break-even premium", float(160 * r ** 13), 301.70, 5e-3)

# §16.3 safe dual bound: max 3x1 + 2x2, x1 + x2 <= 4, x1 + 3x2 <= 6, 0 <= x <= 3 (optimum 11 at x = (3, 1))
c_, A, b_, u = [F(3), F(2)], [[F(1), F(1)], [F(1), F(3)]], [F(4), F(6)], [F(3), F(3)]


def bound(y):
    y = [max(F(0), yi) for yi in y]                 # clip to sign on <= rows
    red = [c_[j] - sum(A[i][j] * y[i] for i in range(2)) for j in range(2)]
    return sum(b_[i] * y[i] for i in range(2)) + sum(u[j] * max(F(0), red[j]) for j in range(2))


for y in ([F(2), F(0)], [F(1, 2), F(1, 2)], [F(-1), F(5)], [F(0), F(0)]):
    U = bound(y)
    print(f"    dual {[str(v) for v in y]} -> U = {U}")
    assert U >= 11, U
check("§16.3 best dual gives the optimum", float(bound([F(2), F(0)])), 11, 0)
print("all P3A round-2 values reproduce")
