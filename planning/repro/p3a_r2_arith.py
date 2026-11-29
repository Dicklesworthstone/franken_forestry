"""Re-derive the numbers P3A states after the round-2 integration (stdlib only; exact where the plan says exact).

SUPERSEDED by planning/repro/p3a_r2_integration.py (R2 P3A integration, 2026-11-28). Kept for lineage; the plan
cites the newer script.

Usage: python3 -I planning/repro/p3a_r2_arith.py
Sections:
  1. GATE-GROW-RECOVER-01: P(PASS) for the joint region and for the per-coefficient rule (exact binomial).
  2. KA-1a/KA-1b on the pinned stumpage table G(T) = 2150 + 125(T - 28) - 6(T - 28)^2 (exact rationals).
  3. KILL-GROW-COST: the c_rec at which the reference request's physics alone reaches the 22.4 core-h cap.
  4. t_table at planning values.
  5. The §14.1 independent-error share; the Hargreaves sanity value; the VOI stopping constant.
"""
from fractions import Fraction as F
from math import comb, erf, sqrt


def binom_tail(n, k, p):
    """P(X >= k) for X ~ Bin(n, p)."""
    return sum(comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(k, n + 1))


def phi(x):
    return 0.5 * (1 + erf(x / sqrt(2)))


print("1. RECOVER-01, PASS if >= 90 of 100 replicates recover")
p2 = 2 * phi(2.0) - 1
print(f"   per-coefficient P(|z| <= 2) = {p2:.4f}")
for label, p in (("joint region, calibrated", p2), ("p = 0.85", 0.85), ("p = 0.80", 0.80)):
    print(f"   {label:26s} P(PASS) = {binom_tail(100, 90, p):.4f}")
for k in (2, 5, 8):
    pk = p2 ** k
    print(f"   every coefficient, k = {k}: p = {pk:.3f}, P(PASS) = {binom_tail(100, 90, pk):.3g}")

print("2. KA-1a / KA-1b on the pinned table (5% real, $300 replant, thin $160 at age 15, carry $35/yr)")
r = F(105, 100)


def G(T):
    return 2150 + 125 * (T - 28) - 6 * (T - 28) ** 2


def lev(T, thin):
    a = r ** T
    cash = G(T) - 300 * a + (160 * r ** (T - 15) if thin else 0)
    return cash / (a - 1)


for thin in (False, True):
    vals = {T: lev(T, thin) for T in range(16, 41)}
    best = max(vals, key=vals.get)
    second = max((v for T, v in vals.items() if T != best))
    nb = [T for T, v in vals.items() if v == second][0]
    print(f"   {'thinned' if thin else 'unthinned':9s} T* = {best}, LEV = {float(vals[best]):.6f}"
          f" ({float(vals[best] - 700):.6f} with carry); runner-up T = {nb}, margin {float(vals[best] - second):.4f}")
    print("      " + ", ".join(f"T={T}: {float(vals[T]):.3f}" for T in (26, 27, 28, 29, 30)))
alt = {T: (2150 + 120 * (T - 28) - 3 * (T - 28) ** 2 + 160 * r ** (T - 15) - 300 * r ** T) / (r ** T - 1)
       for T in range(16, 41)}
ab = max(alt, key=alt.get)
print(f"   b = 120, c = 3 thinned: T* = {ab}, margin over 28 = {float(alt[ab] - alt[28]):.4f}")
lev_c = lev(28, False) - 700
thr_un = F(105, 100) * 2150 + 35 + F(5, 100) * lev_c
print(f"   unthinned age-29 flip threshold {float(thr_un):.4f}; (thr - G(29))/(1.05^29 - 1) = "
      f"{float((thr_un - G(29)) / (r ** 29 - 1)):.4f}")

print("3. KILL-GROW-COST M1 trigger")
arms, cap_s, t_buck, recs, h = 391 * 4 * 6, 22.4 * 3600, 2.15, 2500 * 200, 43
t_step = cap_s / arms - t_buck
print(f"   world-arms {arms}; t_step at cap {t_step:.3f} s; c_rec = {t_step / (recs * h) * 1e9:.1f} ns")
print(f"   physics at 1 us: {arms * (recs * h * 1e-6 + t_buck) / 3600:.2f} core-h;"
      f" at 100 ns: {arms * (recs * h * 1e-7 + t_buck) / 3600:.2f} core-h")

print("4. t_table at planning values (G = 975, R = 200, H_c = 60, K = 9)")
step_cell, buck_cell = 200 * 60 * 100e-9, 200 * 9 * 2e-6
print(f"   per cell {step_cell * 1e3:.1f} ms + {buck_cell * 1e3:.1f} ms; t_table = {975 * (step_cell + buck_cell):.3f} s;"
      f" stepping 195 physics cells: {195 * step_cell + 975 * buck_cell:.3f} s")

print("5. Small checks")
v_ind, v_cm = 0.077 ** 2 / 2500, 0.05 ** 2
print(f"   relative SD {0.077 / 50:.5f}; variance share {v_ind / (v_ind + v_cm):.5f}")
print(f"   Hargreaves at Ra = 15 mm/d, 30/18 C: {0.0023 * 15 * (24 + 17.8) * sqrt(12):.3f} mm/d")
lo, hi = 2.0, 3.0
for _ in range(60):
    mid = (lo + hi) / 2
    lo, hi = (mid, hi) if 2 * (1 - phi(mid)) > 0.01 else (lo, mid)
print(f"   two-sided z at alpha = 0.01 (five looks x 0.01 = 0.05 family-wise): {lo:.3f}")
