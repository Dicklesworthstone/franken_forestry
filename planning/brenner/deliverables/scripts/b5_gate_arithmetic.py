#!/usr/bin/env python3
"""Pre-computed gate arithmetic for FrankenForestry Pass B5 (PQ-5).

Pure Python stdlib only (run with `python3 -I`). Computes exact binomial,
Clopper-Pearson, normal-approximation power, telescoping alpha-spending, and
CUSUM ARL_0 bounds for every M0-M4 gate and kill criterion so no threshold is
trivially satisfiable or statistically underpowered.
"""

import math


def binom_pmf(n: int, k: int, p: float) -> float:
    if p <= 0.0:
        return 1.0 if k == 0 else 0.0
    if p >= 1.0:
        return 1.0 if k == n else 0.0
    log_c = math.lgamma(n + 1) - math.lgamma(k + 1) - math.lgamma(n - k + 1)
    return math.exp(log_c + k * math.log(p) + (n - k) * math.log(1.0 - p))


def binom_cdf(n: int, k: int, p: float) -> float:
    return sum(binom_pmf(n, i, p) for i in range(0, k + 1))


def binom_sf(n: int, k: int, p: float) -> float:
    """P(X >= k) for X ~ Binomial(n, p)."""
    return sum(binom_pmf(n, i, p) for i in range(k, n + 1))


def clopper_pearson_upper(k: int, n: int, alpha: float = 0.05) -> float:
    """Exact one-sided (1 - alpha) Clopper-Pearson upper bound via bisection."""
    if k >= n:
        return 1.0
    lo, hi = k / n, 1.0
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        if binom_cdf(n, k, mid) > alpha:
            lo = mid
        else:
            hi = mid
    return hi


def clopper_pearson_two_sided(k: int, n: int, alpha: float = 0.05) -> tuple[float, float]:
    """Exact two-sided (1 - alpha) Clopper-Pearson CI."""
    if k == 0:
        lo = 0.0
    else:
        a, b = 0.0, k / n
        for _ in range(80):
            mid = 0.5 * (a + b)
            if binom_sf(n, k, mid) > alpha / 2.0:
                b = mid
            else:
                a = mid
        lo = a
    hi = clopper_pearson_upper(k, n, alpha / 2.0)
    return lo, hi


def norm_cdf(x: float) -> float:
    return 0.5 * (1.0 + math.erf(x / math.sqrt(2.0)))


def norm_ppf(p: float) -> float:
    """Inverse standard normal CDF via bisection (accurate to ~1e-12)."""
    lo, hi = -10.0, 10.0
    for _ in range(100):
        mid = 0.5 * (lo + hi)
        if norm_cdf(mid) < p:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def band_pass_prob(n: int, lo_frac: float, hi_frac: float, p_true: float) -> float:
    k_lo = math.ceil(lo_frac * n - 1e-12)
    k_hi = math.floor(hi_frac * n + 1e-12)
    return sum(binom_pmf(n, k, p_true) for k in range(k_lo, k_hi + 1))


def main() -> None:
    print("=== 1. COVERAGE RESTORATION GATE ARITHMETIC (80% +/- 5pp => [0.75, 0.85]) ===")
    for label, R, steps in [
        ("Single 12-res run (mining pre-R7 mistake)", 1, 12),
        ("Pooled R=25 worlds x 12 res (n=300)", 25, 12),
        ("Pooled R=50 worlds x 12 res (n=600)", 50, 12),
        ("Pooled R=100 worlds x 12 res (n=1200)", 100, 12),
        ("Pooled R=200 worlds x 12 res (n=2400)", 200, 12),
    ]:
        n = R * steps
        p80 = band_pass_prob(n, 0.75, 0.85, 0.80)
        p70 = band_pass_prob(n, 0.75, 0.85, 0.70)
        p65 = band_pass_prob(n, 0.75, 0.85, 0.65)
        print(f"  {label:42s} | P(pass|0.80)={p80:.5f} | P(pass|0.70)={p70:.5f} | P(pass|0.65)={p65:.6f}")

    print("\n=== 2. CONTROL-WORLD FALSE-ALARM GATE (one-sided 95% CP upper <= 0.05) ===")
    for N in [500, 600, 1000, 1500, 2000]:
        # Max k whose 95% CP upper bound <= 0.05
        k_max = max(k for k in range(N) if clopper_pearson_upper(k, N, 0.05) <= 0.05)
        cp_at_38 = clopper_pearson_upper(round(0.038 * N), N, 0.05)
        p_pass_030 = binom_cdf(N, k_max, 0.030)
        p_pass_035 = binom_cdf(N, k_max, 0.035)
        p_pass_038 = binom_cdf(N, k_max, 0.038)
        p_pass_050 = binom_cdf(N, k_max, 0.050)
        p_pass_070 = binom_cdf(N, k_max, 0.070)
        print(
            f"  N={N:4d} | k_max={k_max:2d} ({k_max/N:.4f}) | CP95(3.8%)={cp_at_38:.4f} "
            f"| P(pass|3.0%)={p_pass_030:.4f} | P(pass|3.5%)={p_pass_035:.4f} "
            f"| P(pass|3.8%)={p_pass_038:.4f} | P(pass|5.0%)={p_pass_050:.4f} | P(pass|7.0%)={p_pass_070:.6f}"
        )

    print("\n=== 3. PROSPECTIVE REAL-WORLD FORECAST SCORING (2-SIDED 95% CP CI AT 80% HITS) ===")
    for n_eff in [6, 12, 18, 24, 35, 50, 100, 200, 500]:
        k = round(0.80 * n_eff)
        lo, hi = clopper_pearson_two_sided(k, n_eff, 0.05)
        # Also power to reject miscalibrated 55% coverage against 80% target at alpha=0.05 one-sided
        # Reject H0: p >= 0.80 if K <= k_crit where P(K <= k_crit | 0.80) <= 0.05
        k_crit = max((c for c in range(n_eff + 1) if binom_cdf(n_eff, c, 0.80) <= 0.05), default=-1)
        power_55 = binom_cdf(n_eff, k_crit, 0.55) if k_crit >= 0 else 0.0
        power_65 = binom_cdf(n_eff, k_crit, 0.65) if k_crit >= 0 else 0.0
        print(
            f"  n_eff={n_eff:3d} (k={k:3d}) | 95% CI=[{lo:.3f}, {hi:.3f}] (width={hi-lo:.3f}) "
            f"| k_crit={k_crit:3d} | power(p=0.55)={power_55:.3f} | power(p=0.65)={power_65:.3f}"
        )

    print("\n=== 4. CONFIRMATION LANE: TELESCOPING ALPHA_i = 0.05 / [i*(i+1)] & REQUIRED WORLDS R ===")
    alpha = 0.05
    cum = 0.0
    print("  Unadjusted false-promotion risk across m null submissions at alpha=0.05:")
    for m in [1, 5, 10, 14, 20, 30]:
        print(f"    m={m:2d}: 1 - 0.95^m = {1.0 - (0.95 ** m):.4f}")
    print("  Telescoping schedule & required paired worlds R for 80% / 90% power (one-sided paired z):")
    z_pow80 = norm_ppf(0.80)
    z_pow90 = norm_ppf(0.90)
    for i in [1, 2, 3, 5, 8, 10, 20]:
        ai = alpha / (i * (i + 1))
        cum = alpha * (1.0 - 1.0 / (i + 1))
        za = norm_ppf(1.0 - ai)
        # SNR = Delta / sigma_paired. Compute R for SNR = 0.25 (e.g. 2% gain / 8% sd), 0.50 (4%/8%), 0.75 (6%/8%)
        r_snr25_80 = math.ceil(((za + z_pow80) / 0.25) ** 2)
        r_snr50_80 = math.ceil(((za + z_pow80) / 0.50) ** 2)
        r_snr50_90 = math.ceil(((za + z_pow90) / 0.50) ** 2)
        r_snr75_80 = math.ceil(((za + z_pow80) / 0.75) ** 2)
        print(
            f"    i={i:2d} | alpha_i={ai:.6f} | cum={cum:.5f} | z_a={za:.3f} "
            f"| R(SNR=0.25,80%)={r_snr25_80:4d} | R(SNR=0.50,80%)={r_snr50_80:3d} "
            f"| R(SNR=0.50,90%)={r_snr50_90:3d} | R(SNR=0.75,80%)={r_snr75_80:3d}"
        )

    print("\n=== 5. EXPLOITATION-DETECTOR GATE: K MISSPECIFIED TRUTH FAMILIES ===")
    # Suppose an honest robust policy beats baseline by >= 0 in each of K=4 families with per-family pass prob q,
    # while a simulator-exploit policy beats baseline in the 1 matching family (q=0.99) and loses in misspecified families
    # (passing each misspecified family only by chance <= 0.10 or 0.05).
    for K in [3, 4, 5]:
        # Rule: must beat baseline on >= K-1 families and have zero catastrophic collapse (NPV loss > 10% in any family)
        # Honest policy: per-family pass p = 0.95
        p_honest_all = 0.95 ** K
        p_honest_k_minus_1 = sum(binom_pmf(K, j, 0.95) for j in range(K - 1, K + 1))
        # Exploiter: passes matched family (1.0), passes each of K-1 other families with prob 0.15
        p_exploit_all = 1.0 * (0.15 ** (K - 1))
        p_exploit_k_minus_1 = 1.0 * sum(binom_pmf(K - 1, j, 0.15) for j in range(K - 2, K))
        print(
            f"  K={K} families | Rule=ALL K: P(honest)={p_honest_all:.4f}, P(exploit)={p_exploit_all:.5f} "
            f"| Rule>={K-1}/{K}: P(honest)={p_honest_k_minus_1:.4f}, P(exploit)={p_exploit_k_minus_1:.5f}"
        )

    print("\n=== 6. MULTI-STREAM MONITOR CHANCE-KILL RATE (KILL-FF-MONITOR) ===")
    # Suppose M streams monitored over W steps/year; kill triggers if >= 2 false alarms occur in a year on control.
    # Poisson(lambda): P(X >= 2) = 1 - (1 + lambda) * exp(-lambda).
    # For P(X >= 2) <= 0.05, lambda <= 0.35536!
    lam_target = 0.35536
    p_ge2 = 1.0 - (1.0 + lam_target) * math.exp(-lam_target)
    p_ge2_at_1 = 1.0 - 2.0 * math.exp(-1.0)
    print(f"  Poisson P(X >= 2 | lambda=1.000) = {p_ge2_at_1:.4f} (26.4% chance-kill -> BROKEN)")
    print(f"  Poisson P(X >= 2 | lambda=0.355) = {p_ge2:.4f} (<= 5.0% chance-kill -> SAFE)")
    for M, W, desc in [
        (25, 12, "25 stands x 12 monthly obs/yr"),
        (12, 6, "12 price-product streams x 6 bimonthly obs/yr"),
        (30, 4, "30 strata x 4 quarterly obs/yr"),
    ]:
        arl0_req = (M * W) / lam_target
        # Siegmund approximation for two-sided standard-normal CUSUM (k=0.5):
        # One-sided ARL_0 ~= (exp(2*k*(h + 1.166)) - 1 - 2*k*(h + 1.166)) / (2*k^2), two-sided = one-sided / 2
        # For k=0.5: two-sided ARL_0 ~= (exp(h + 1.166) - 1 - (h + 1.166)) / 1.0
        lo_h, hi_h = 2.0, 20.0
        for _ in range(80):
            mid = 0.5 * (lo_h + hi_h)
            arl_2s = math.exp(mid + 1.166) - 1.0 - (mid + 1.166)
            if arl_2s < arl0_req:
                lo_h = mid
            else:
                hi_h = mid
        print(f"  {desc:46s} | M*W={M*W:3d} | min ARL_0={arl0_req:7.1f} | Siegmund h(k=0.5)={hi_h:.2f}")

    print("\n=== 7. FIA-CALIBRATED GROWTH RMSE GATE POWER (HELD-OUT REMEASURED PLOTS) ===")
    # Paired test of RMSE/MAE reduction >= 15% over regional null table on held-out FIA county clusters (C clusters)
    # Using cluster-level paired t/normal approximation: if true relative MAE gain = 20% with cluster SD = 15%,
    # SNR_cluster = 0.20 / 0.15 = 1.333 -> wait, what if true gain is 15% vs null 0% with cluster SD = 20% (SNR=0.75)?
    for C in [10, 15, 20, 30, 40]:
        za = norm_ppf(0.95)
        for snr in [0.50, 0.75, 1.00]:
            pw = 1.0 - norm_cdf(za - snr * math.sqrt(C))
            print(f"  Clusters C={C:2d} | cluster SNR={snr:.2f} | one-sided alpha=0.05 power={pw:.4f}")


if __name__ == "__main__":
    main()
