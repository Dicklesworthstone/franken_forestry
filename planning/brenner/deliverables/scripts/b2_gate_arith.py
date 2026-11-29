#!/usr/bin/env python3
"""B2 gate arithmetic: exact binomial pass probabilities for the coverage and
contrast-agreement gates, and the reconciliation-bias recovery gate.
Usage: python3 -I b2_gate_arith.py
"""
import math


def binom_cdf(k, n, p):
    """P(X <= k) for X ~ Binomial(n, p); exact sum (log-space for stability)."""
    if k < 0:
        return 0.0
    if k >= n:
        return 1.0
    tot = 0.0
    for i in range(0, k + 1):
        lp = (math.lgamma(n + 1) - math.lgamma(i + 1) - math.lgamma(n - i + 1)
              + i * math.log(p) + (n - i) * math.log1p(-p))
        tot += math.exp(lp)
    return min(tot, 1.0)


def p_in_band(n, p, lo, hi):
    """P(lo <= X/n <= hi)."""
    k_lo = math.ceil(lo * n - 1e-12)
    k_hi = math.floor(hi * n + 1e-12)
    return binom_cdf(k_hi, n, p) - binom_cdf(k_lo - 1, n, p)


def norm_cdf(z):
    return 0.5 * (1 + math.erf(z / math.sqrt(2)))


print("GATE-GROW-HOLDOUT-01: 80% intervals, pass band [0.72, 0.88]")
for n in (100, 200, 400):
    row = [f"n={n:<4}"]
    for p in (0.65, 0.72, 0.80, 0.88, 0.90, 0.95):
        row.append(f"P(pass|cov={p:.2f})={p_in_band(n, p, 0.72, 0.88):.4f}")
    print("  ".join(row))

print("\nGATE-GROW-CONTRAST-01 draft (rejected): PASS >= 0.90 is a coin flip at a=0.90")
print("GATE-GROW-CONTRAST-01 final: m=100 stand types, PASS >= 0.88, KILL < 0.75")
for m, thr in ((50, 0.90), (100, 0.88)):
    for a in (0.70, 0.75, 0.80, 0.85, 0.90, 0.95):
        k_pass = math.ceil(thr * m - 1e-12)
        k_kill = math.ceil(0.75 * m - 1e-12)  # kill if X < k_kill
        p_pass = 1 - binom_cdf(k_pass - 1, m, a)
        p_kill = binom_cdf(k_kill - 1, m, a)
        print(f"m={m:<3} thr={thr:.2f} true agreement={a:.2f}: P(PASS)={p_pass:.4f}  P(KILL)={p_kill:.4f}  "
              f"P(DOWNGRADE)={1 - p_pass - p_kill:.4f}")

print("\nGATE-RECON-01: recover a planted cruiser bias of +8% within +/-3%")
cruise_se, conv_sd = 7.7, 5.0          # % ; X-B2-3 cruise SE; [U] green-weight conversion SD
resid = math.hypot(cruise_se, conv_sd)
for n in (20, 40, 80):
    se = resid / math.sqrt(n)
    p = 2 * norm_cdf(3.0 / se) - 1
    print(f"n={n:<3} stands: per-stand residual SD {resid:.1f}%, SE of bias {se:.2f}%, "
          f"P(|bias_hat - 8%| <= 3%) = {p:.3f}")
