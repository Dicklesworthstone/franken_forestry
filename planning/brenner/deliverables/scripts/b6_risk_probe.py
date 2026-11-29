#!/usr/bin/env python3
"""B6 risk probe (pass B6, pane sub_6). Pure arithmetic, standard library only.

Every hazard rate below is ILLUSTRATIVE (a parameter grid), not a measured value
for any real ownership. The point is the shape of the answer: how far an
independence assumption, a short record or a long permanence horizon moves the
quantities a gym would score. Run: python3 -I b6_risk_probe.py
"""
import math

ACRE_M2 = 4046.8564224


def kl(q, p):
    """Bernoulli KL divergence KL(q || p)."""
    return q * math.log(q / p) + (1 - q) * math.log((1 - q) / (1 - p))


def poisson_sf(k, lam):
    """P(N >= k) for N ~ Poisson(lam)."""
    if k <= 0:
        return 1.0
    term, cdf = math.exp(-lam), 0.0
    for i in range(k):
        cdf += term
        term *= lam / (i + 1)
    return max(0.0, 1.0 - cdf)


def binom_cdf(k, n, p):
    return sum(math.comb(n, i) * p**i * (1 - p) ** (n - i) for i in range(0, k + 1))


print("== 1. FS-1 landbase in 30 m pixels ==")
area_ac = 100_000
pixels = area_ac * ACRE_M2 / 900.0
print(f"100,000 ac = {area_ac*ACRE_M2/1e6:.1f} km2 = {pixels:,.0f} pixels of 30 m")

print("\n== 2. P(annual burned area >= 5% of ownership): independent pixels vs clustered fires ==")
threshold_ac = 0.05 * area_ac
n = int(round(pixels))
for p in (0.001, 0.005, 0.01):
    q = 0.05
    log10_bound = -n * kl(q, p) / math.log(10)  # Chernoff upper bound on P(X/n >= q)
    line = f"BP p={p:.3f}/yr | independent pixels: P <= 10^{log10_bound:,.0f}"
    for s_ac in (1_000, 5_000, 20_000):
        lam = p * area_ac / s_ac  # expected fires per year (all burned area from fires of size s_ac)
        k = math.ceil(threshold_ac / s_ac)
        line += f" | fires of {s_ac:,} ac: lam={lam:.3f}, P={poisson_sf(k, lam):.4f}"
    print(line)

print("\n== 3. Order-statistic CI for the 95th percentile of annual loss from an n-year record ==")
for n_years in (41, 175):
    best = None
    # hi = n_years + 1 means "no finite upper order statistic": the record cannot bound q95 above.
    for lo in range(1, n_years + 1):
        for hi in range(lo, n_years + 2):
            # P(X_(lo) <= q95 <= X_(hi)) = P(lo <= B <= hi-1), B ~ Bin(n, 0.95)
            cov = binom_cdf(hi - 1, n_years, 0.95) - binom_cdf(lo - 1, n_years, 0.95)
            if cov >= 0.90 and (best is None or hi - lo < best[1] - best[0]):
                best = (lo, hi, cov)
    lo, hi, cov = best
    upper = "unbounded (beyond the record)" if hi == n_years + 1 else f"X_({hi})"
    print(f"n={n_years}: shortest 90% CI for q95 runs from X_({lo}) to {upper} (coverage {cov:.3f}); "
          f"P(max of record < q95) = {0.95**n_years:.3f}")
    # can the record bound a 1-in-100-year event at all?
    p_seen = 1 - 0.99**n_years
    print(f"   P(a 1%-per-year event appears at least once in {n_years} years) = {p_seen:.3f}")

print("\n== 4. Bootstrap diversity: distinct historical years drawn into one episode ==")
for rec in (41,):
    for ep in (30, 60):
        distinct = rec * (1 - ((rec - 1) / rec) ** ep)
        print(f"record {rec} yr, episode {ep} yr: expected distinct years {distinct:.1f} "
              f"({distinct/rec:.0%} of the record)")

print("\n== 5. Obligation re-opening: P(an obligation footprint burns inside its window) ==")
for p in (0.001, 0.005, 0.01):
    cells = [f"T={T}: {1-(1-p)**T:.3f}" for T in (12, 15, 20)]
    print(f"p={p:.3f}/yr  " + "  ".join(cells))

print("\n== 6. Permanence: P(at least one reversal-scale event within the commitment) ==")
for p in (0.003, 0.01, 0.02):
    cells = [f"{yrs} yr: {1-(1-p)**yrs:.3f}" for yrs in (40, 100)]
    print(f"p={p:.3f}/yr  " + "  ".join(cells))

print("\n== 7. CAR FPP v5.0 Table A.11 risk rating (contract quantity, not a probability) ==")
# risk = 1 - prod(1 - r_i); categories per FPP v5.0 Appendix A (PIA-only column).
for fin in (0.15, 0.07):
    for X in (0.02, 0.04, 0.08):
        for Y in (1.0, 0.7, 0.2):
            rs = [fin, 0.0, 0.02, 0.02, 0.02, X * Y, 0.03]
            risk = 1 - math.prod(1 - r for r in rs)
            print(f"financial {fin:.0%} | wildfire X={X:.0%} x Y={Y:.0%} | other catastrophic 3% -> "
                  f"risk rating {risk:.1%}")
print("Note: the 'other catastrophic events' (wind-throw, hurricane) term is a 3% default for every project,")
print("whatever its hurricane exposure: a rule-defined contract quantity, not a hazard estimate.")

print("\n== 8. Correlated regions in a company portfolio (FS-3): n_eff = N / (1 + (N-1) rho) ==")
for N in (3, 5, 10):
    cells = [f"rho={rho}: {N/(1+(N-1)*rho):.2f}" for rho in (0.0, 0.1, 0.3, 0.6)]
    print(f"N={N} regions  " + "  ".join(cells))

print("\n== 9. CAR wood-products leakage factor (FPP v5.0 Eq. 6.1 note) ==")
for dHWP in (1000.0, -1000.0):
    print(f"project change in long-lived HWP carbon {dHWP:+,.0f} tCO2e -> credited {0.8*dHWP:+,.0f} "
          f"(assumed market response 0.2 t per t)")

print("\n== 10. Tail-ignoring policies win most episodes: P(at least one major event in an episode) ==")
for p in (0.005, 0.01, 0.02):
    cells = [f"{yrs} yr: {1-(1-p)**yrs:.3f}" for yrs in (30, 60)]
    print(f"p={p:.3f}/yr  " + "  ".join(cells) + "   -> a policy that skips mitigation wins the episode"
          f" whenever no event occurs ({(1-p)**30:.0%} of 30-yr episodes)")

print("\n== 11. Paired-branch counterfactual (carbon additionality) sample size under CRN ==")
# SE of the paired mean difference = sd*sqrt(2(1-rho))/sqrt(N). Target: SE <= 10% of |gap|.
for rho in (0.0, 0.9, 0.99):
    for gap_sd in (0.2, 1.0):
        k = math.sqrt(2 * (1 - rho))
        N = math.ceil((k / (0.1 * gap_sd)) ** 2)
        print(f"rho={rho}: |gap|={gap_sd} sd -> N >= {N:,} paired branches")
