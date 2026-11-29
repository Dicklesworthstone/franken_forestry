"""P02-SB power arithmetic. Run: python3 -I p02_power.py
All inputs are either verified cadences (cited in the raw output) or explicit sensitivity grids.
No effect size here is an estimate of real forecaster skill; delta is swept.
"""
import math
import random
from statistics import NormalDist

N = NormalDist()
ALPHA = 0.05
POWER = 0.80


def fixed_n_required(delta, alpha=ALPHA, power=POWER):
    """One-sided paired z-test on standardized score differences d_i ~ (delta, 1)."""
    z = N.inv_cdf(1 - alpha) + N.inv_cdf(power)
    return math.ceil((z / delta) ** 2)


def mde_fixed(n, alpha=ALPHA, power=POWER):
    """Minimum detectable standardized effect at n independent resolutions."""
    z = N.inv_cdf(1 - alpha) + N.inv_cdf(power)
    return z / math.sqrt(n)


def mixture_e_power(delta, n_max, tau, alpha=ALPHA, reps=4000, seed=7):
    """Anytime-valid normal-mixture martingale (unit variance known) on d_i ~ N(delta,1).
    M_n = (1+n tau^2)^-1/2 exp(tau^2 S_n^2 / (2(1+n tau^2))) ; reject when M_n >= 1/alpha
    (two-sided mixture; Ville). Returns P(reject by n_max)."""
    rng = random.Random(seed)
    thr = math.log(1 / alpha)
    hits = 0
    for _ in range(reps):
        s = 0.0
        for n in range(1, n_max + 1):
            s += rng.gauss(delta, 1.0)
            v = 1 + n * tau * tau
            logm = -0.5 * math.log(v) + tau * tau * s * s / (2 * v)
            if logm >= thr and s > 0:
                hits += 1
                break
    return hits / reps


def n_for_mixture_power(delta, tau, target=POWER, alpha=ALPHA):
    lo, hi = 2, 20000
    # coarse search on a grid then refine
    grid = [2, 5, 10, 15, 20, 30, 40, 60, 80, 100, 150, 200, 300, 400, 600, 800, 1200, 1600, 2400, 3200]
    prev = None
    for g in grid:
        p = mixture_e_power(delta, g, tau, alpha, reps=1500)
        if p >= target:
            hi = g
            lo = prev if prev else 2
            break
        prev = g
    else:
        return None
    while hi - lo > max(2, lo // 20):
        mid = (lo + hi) // 2
        if mixture_e_power(delta, mid, tau, alpha, reps=1500) >= target:
            hi = mid
        else:
            lo = mid
    return hi


def n_eff(periods, m, rho):
    """Effective independent resolutions: m equicorrelated questions per period, independent periods."""
    return periods * m / (1 + (m - 1) * rho)


def binom_tail_ge(n, k, p):
    return sum(math.comb(n, j) * p ** j * (1 - p) ** (n - j) for j in range(k, n + 1))


def coverage_test_power(n, nominal, true, alpha=ALPHA):
    """One-sided exact binomial test H0: coverage >= nominal, reject if misses too many.
    Count misses X ~ Bin(n, 1-cov). Reject if X >= c where P(X>=c | 1-nominal) <= alpha."""
    c = None
    for k in range(0, n + 1):
        if binom_tail_ge(n, k, 1 - nominal) <= alpha:
            c = k
            break
    if c is None:
        return float('nan'), None
    return binom_tail_ge(n, c, 1 - true), c


def main():
    print("== 1. Fixed-n required independent resolutions (one-sided alpha=0.05, power=0.80) ==")
    for d in (0.05, 0.1, 0.15, 0.2, 0.3, 0.5, 0.8):
        print(f"delta={d:<5} n={fixed_n_required(d)}")

    print("\n== 2. Minimum detectable standardized effect (fixed-n) ==")
    for n in (5, 10, 15, 20, 30, 50, 100, 200, 400, 1000, 3000):
        print(f"n={n:<5} MDE delta={mde_fixed(n):.3f}")

    print("\n== 3. Anytime-valid normal-mixture e-process: n for 80% power (Monte Carlo) ==")
    for d in (0.1, 0.2, 0.3, 0.5):
        for tau in (d, 0.25):
            nn = n_for_mixture_power(d, tau)
            print(f"delta={d:<4} tau={tau:<5} n80~{nn}  (fixed-n {fixed_n_required(d)}; ratio {nn / fixed_n_required(d):.2f})")

    print("\n== 4. Effective n per resolution lane (equicorrelated within period) ==")
    lanes = {
        # name: (periods at 6, 12, 24 months, m questions per period)
        "TTPT bimonthly, strict (5 products [U])": ((1, 4, 10), 5),
        "LDAF quarterly, strict (5 products [U])": ((0, 2, 6), 5),
        "PPI WPU0811 monthly, strict": ((5, 11, 23), 1),
    }
    for name, (pers, m) in lanes.items():
        for rho in (0.0, 0.5, 0.8):
            vals = [n_eff(p, m, rho) for p in pers]
            mdes = [mde_fixed(v) if v > 0 else float('inf') for v in vals]
            print(f"{name:<42} rho={rho:<3} n_eff(6/12/24)=" + ", ".join(f"{v:.1f}" for v in vals)
                  + " | MDE=" + ", ".join(f"{x:.2f}" for x in mdes))

    print("\n== 5. Interval-coverage alarm power (exact binomial, one-sided alpha=0.05) ==")
    for nominal, true in ((0.80, 0.58), (0.80, 0.70), (0.90, 0.80)):
        for n in (6, 12, 24, 36, 60, 120):
            pw, c = coverage_test_power(n, nominal, true)
            print(f"nominal={nominal} true={true} n={n:<4} reject-if-misses>={c} power={pw:.2f}")

    print("\n== 6. FIA moving-window arithmetic (equal-weight k-panel window) ==")
    print("If state estimate E_t averages k panels and each panel has 1/k of plots:")
    print("  SE(single panel) = sigma*sqrt(k); weight of new panel = 1/k;")
    print("  SD(E_t - E_{t-1} | dropped panel known) = sigma/sqrt(k)")
    for sigma in (0.03, 0.05, 0.10):
        for k in (5, 7, 10):
            print(f"  sigma={sigma:.2f} k={k:<2} new-panel SE={sigma * math.sqrt(k):.3f} "
                  f"resolution surprise SD={sigma / math.sqrt(k):.4f} "
                  f"true 5% shift in new panel moves E_t by {0.05 / k:.4f}")

    print("\n== 7. Binary event lane (Brier), Monte Carlo ==")
    # Climatology baseline p0; skilled forecaster sees a noisy signal. Report delta = mean(dBrier)/sd(dBrier).
    rng = random.Random(11)
    for p0 in (0.05, 0.1, 0.2):
        for auc_like in (0.65, 0.75, 0.85):
            # forecaster: logit(p_i) = logit(p0) + b*z_i where z_i ~ N(mu_y,1) separates events; pick b,mu to hit AUC
            mu = math.sqrt(2) * N.inv_cdf(auc_like)
            diffs = []
            for _ in range(200000):
                y = 1 if rng.random() < p0 else 0
                z = rng.gauss(mu if y else 0.0, 1.0)
                # Bayes-calibrated posterior given z
                lr = math.exp(mu * z - mu * mu / 2)
                p = p0 * lr / (p0 * lr + (1 - p0))
                diffs.append((p0 - y) ** 2 - (p - y) ** 2)
            mean = sum(diffs) / len(diffs)
            sd = math.sqrt(sum((x - mean) ** 2 for x in diffs) / (len(diffs) - 1))
            d = mean / sd
            print(f"p0={p0:<4} AUC={auc_like:<4} delta={d:.3f} n80(fixed)={fixed_n_required(d)}")

    print("\n== 8. Georgia FIA publication lag (END_INVYR -> POP_EVAL.CREATED_DATE), from GA_POP_EVAL.csv ==")
    lag = {2014: "2015-09-02", 2015: "2016-07-28", 2016: "2018-02-12", 2017: "2019-02-25", 2018: "2020-03-12",
           2019: "2021-01-28", 2020: "2022-02-16", 2021: "2022-12-23", 2022: "2024-02-12", 2023: "2025-01-22",
           2024: "2025-12-04", 2025: "2026-07-27"}
    import datetime as dt
    months = []
    for y, s in lag.items():
        d = dt.date.fromisoformat(s)
        m = (d - dt.date(y, 12, 31)).days / 30.44
        months.append(m)
        print(f"  INVYR {y}: created {s}  lag {m:.1f} months after year end")
    ms = sorted(months)
    print(f"  min {ms[0]:.1f}  median {(ms[5] + ms[6]) / 2:.1f}  max {ms[-1]:.1f} months")


if __name__ == "__main__":
    main()


def extra():
    print("\n== 9. Alpha spending alpha_i = alpha/[i(i+1)] (robotics ADR, E088): sample-size inflation ==")
    zb = N.inv_cdf(POWER)
    base = (N.inv_cdf(1 - ALPHA) + zb) ** 2
    for i in (1, 2, 5, 10, 20, 50):
        a = ALPHA / (i * (i + 1))
        f = (N.inv_cdf(1 - a) + zb) ** 2 / base
        print(f"  submission i={i:<3} alpha_i={a:.2e} fixed-n inflation x{f:.2f}  (delta=0.3 -> n={math.ceil(f * fixed_n_required(0.3))})")

    print("\n== 10. Catastrophe-frequency lane: Poisson rate ratio 2 (one-sided alpha=0.05, power 0.8) ==")
    z = N.inv_cdf(1 - ALPHA) + zb
    # variance-stabilized: 2(sqrt(mu1)-sqrt(mu0)) >= z, mu1 = 2 mu0
    mu0 = (z / (2 * (math.sqrt(2) - 1))) ** 2
    print(f"  expected events under H0 needed: mu0={mu0:.1f} (mu1={2 * mu0:.1f})")
    for lam in (0.1, 0.02, 0.01, 0.002):
        ex = mu0 / lam
        print(f"  annual rate per independent unit {lam}: independent unit-years needed {ex:,.0f}; over 2 years -> {ex / 2:,.0f} independent units")

    print("\n== 11. FIA resolution within 24 months of R=Jan 1 (strict: INVYR = year(R)) ==")
    lags = [8.0, 6.9, 13.4, 13.8, 14.4, 12.9, 13.5, 11.7, 13.4, 12.7, 11.1, 6.8]
    within = sum(1 for x in lags if x <= 12.0)
    print(f"  Georgia years with lag <= 12.0 months: {within}/{len(lags)} = {within / len(lags):.2f}")


extra()
