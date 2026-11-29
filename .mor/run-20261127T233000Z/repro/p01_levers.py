"""P01-FQ-value-levers reproduction script (run 20261127T233000Z).

Stylized, assumption-labelled Fermi models for a southern pine (loblolly) plantation. Nothing here is calibrated
data; every parameter is either an [S] search-checked public figure, a [REPORT] illustrative figure from
deep-research-result-chatgpt.md, or an [A] modelling assumption. Run: python3 -I p01_levers.py
"""
import math
import numpy as np

RNG_SEED = 20261127

# ---------------------------------------------------------------- yield and product model [A]
# Total green tons/acre (no thinning): Chapman-Richards Q(a) = A (1 - exp(-k a))^c.
SITES = {
    # name: (A, k, c). "report" tuned so Q(28) ~ 100 t/ac (E207); "intensive" ~ 2x (modern genetics + fert) [A]
    "report": (165.0, 0.055, 2.2),
    "intensive": (300.0, 0.065, 2.3),
}


def Q(a, site):
    A, k, c = SITES[site]
    a = np.asarray(a, dtype=float)
    return A * (1.0 - np.exp(-k * a)) ** c


def shares(a):
    """Product shares (pulp, cns, saw) by stand age [A]; ~21/26/53 at age 28 to echo E207's 20/25/55."""
    a = np.asarray(a, dtype=float)
    f_cns_plus = 0.80 / (1.0 + np.exp(-(a - 15.0) / 3.0))
    f_saw = 0.75 / (1.0 + np.exp(-(a - 25.0) / 3.5))
    f_saw = np.minimum(f_saw, f_cns_plus)
    return 1.0 - f_cns_plus, f_cns_plus - f_saw, f_saw


PRICES = {
    "S2026_southwide": (5.18, 16.78, 23.88),  # [S] TMS South-wide Q3 2026 via UADA
    "REPORT_E207": (8.0, 18.0, 28.0),  # [REPORT] illustrative
    "MS_Q2_2026": (4.77, 12.52, 22.03),  # [S] Mississippi Q2 2026
}


def stand_value(a, site, prices, saw_bonus=0.0):
    p, c, s = shares(a)
    if saw_bonus:
        shift = np.minimum(saw_bonus, p + c)
        s = s + shift
        # take the shift from pulp first, then cns
        take_p = np.minimum(shift, p)
        p = p - take_p
        c = c - (shift - take_p)
    pp, pc, ps = prices
    return Q(a, site) * (p * pp + c * pc + s * ps)


def lev(R, site, prices, r, C0, thin=None):
    """Faustmann LEV ($/ac, bare land) excluding annual costs (they shift LEV by -c/r, not R*)."""
    V = float(stand_value(R, site, prices))
    pv_thin = 0.0
    if thin is not None:
        t_th, phi, rho, dsaw = thin
        if R <= t_th + 2:
            return -1e9
        q_th = float(Q(t_th, site)) * phi
        thin_rev = q_th * (0.85 * prices[0] + 0.15 * prices[1])
        pv_thin = thin_rev * (1 + r) ** (R - t_th)  # compounded to rotation end
        # final volume reduced by rho * removed tons; saw share boosted by dsaw
        q_final = max(float(Q(R, site)) - rho * q_th, 0.0)
        p, c, s = (float(x) for x in shares(R))
        shift = min(dsaw, p + c)
        tp = min(shift, p)
        p, c, s = p - tp, c - (shift - tp), s + shift
        V = q_final * (p * prices[0] + c * prices[1] + s * prices[2])
    return (V + pv_thin - C0 * (1 + r) ** R) / ((1 + r) ** R - 1)


def opt_R(site, prices, r, C0, thin=None, lo=12, hi=45):
    best = max(range(lo, hi + 1), key=lambda R: lev(R, site, prices, r, C0, thin))
    return best, lev(best, site, prices, r, C0, thin)


def section_rotation():
    print("\n=== 1. Deterministic rotation: optimum and flatness (no thinning) ===")
    print("site | prices | r | C0 | R* | LEV* $/ac | loss% at R*-3, R*+3, R*-5, R*+5 | loss $/ac/yr (x r) at +-3")
    rows = []
    for site in SITES:
        for pname, pr in PRICES.items():
            for r in (0.04, 0.05, 0.06):
                for C0 in (300.0, 450.0):
                    Rs, L = opt_R(site, pr, r, C0)
                    losses = []
                    for d in (-3, 3, -5, 5):
                        losses.append(100 * (L - lev(Rs + d, site, pr, r, C0)) / L if L > 0 else float("nan"))
                    l3 = max(L - lev(Rs - 3, site, pr, r, C0), L - lev(Rs + 3, site, pr, r, C0)) * r
                    l5 = max(L - lev(Rs - 5, site, pr, r, C0), L - lev(Rs + 5, site, pr, r, C0)) * r
                    rows.append((site, pname, r, C0, Rs, L, losses, l3, l5))
                    print(f"{site:9s} | {pname:15s} | {r:.2f} | {C0:.0f} | {Rs:2d} | {L:8.0f} | "
                          + ", ".join(f"{x:5.1f}" for x in losses) + f" | {l3:5.2f} | +-5: {l5:5.2f}")
    return rows


def section_thinning():
    print("\n=== 2. Thinning: dLEV(thin) - LEV(no thin), each at own optimum rotation ===")
    print("grid: phi (fraction removed at age 15) {0.3,0.4}; rho (fraction of removed tons not regrown) {0.3,0.6,0.9};")
    print("      dsaw (saw-share boost at final) {0.05,0.10,0.15}")
    out = {}
    for site in SITES:
        for pname, pr in PRICES.items():
            for r in (0.04, 0.06):
                C0 = 375.0
                R0, L0 = opt_R(site, pr, r, C0)
                d = []
                for phi in (0.3, 0.4):
                    for rho in (0.3, 0.6, 0.9):
                        for dsaw in (0.05, 0.10, 0.15):
                            Rt, Lt = opt_R(site, pr, r, C0, thin=(15, phi, rho, dsaw))
                            d.append(Lt - L0)
                d = np.array(d)
                out[(site, pname, r)] = d
                print(f"{site:9s} | {pname:15s} | r={r:.2f} | LEV0={L0:6.0f} | dLEV min {d.min():7.0f} "
                      f"median {np.median(d):7.0f} max {d.max():7.0f} | share>0 {np.mean(d > 0):.2f} "
                      f"| median |dLEV|*r = {np.median(np.abs(d)) * r:5.2f} $/ac/yr")
    return out


# ---------------------------------------------------------------- price-contingent timing [A]
def simulate_paths(n, T, sigma, half_life, rng):
    """Log price multiplier m_t. half_life=None => driftless martingale (random walk in log, E[e^m]=1)."""
    m = np.zeros((n, T + 1))
    if half_life is None:
        eps = rng.standard_normal((n, T))
        m[:, 1:] = np.cumsum(sigma * eps - 0.5 * sigma ** 2, axis=1)
        return m
    phi = math.exp(-math.log(2) / half_life)
    s_stat = sigma / math.sqrt(1 - phi ** 2)
    mu = -0.5 * s_stat ** 2
    m[:, 0] = mu + s_stat * rng.standard_normal(n)
    eps = rng.standard_normal((n, T))
    for t in range(T):
        m[:, t + 1] = mu + phi * (m[:, t] - mu) + sigma * eps[:, t]
    return m


def stand_pv_paths(m, site, prices, r, C0, R_fixed, policy, theta=None, lo=None, hi=None):
    """PV of an infinite-ish sequence of rotations on one acre, starting bare at t=0, along each price path."""
    n, T1 = m.shape
    T = T1 - 1
    disc = (1 + r) ** -np.arange(T1)
    vals = {a: float(stand_value(a, site, prices)) for a in range(0, 80)}
    pv = np.zeros(n)
    for i in range(n):
        age = 0
        tot = -C0
        for t in range(1, T + 1):
            age += 1
            harvest = False
            if policy == "fixed":
                harvest = age == R_fixed
            else:
                if age >= lo and (math.exp(m[i, t]) >= theta or age >= hi):
                    harvest = True
            if harvest:
                tot += disc[t] * (vals[age] * math.exp(m[i, t]) - C0)
                age = 0
        pv[i] = tot
    return pv


def section_timing():
    print("\n=== 3. Price-contingent harvest timing vs fixed rotation (one acre, 150-yr horizon, CRN) ===")
    rng = np.random.default_rng(RNG_SEED)
    site, pname, r, C0 = "report", "S2026_southwide", 0.05, 375.0
    prices = PRICES[pname]
    Rs, L = opt_R(site, prices, r, C0)
    T = 150
    print(f"site={site}, prices={pname}, r={r}, C0={C0}: R*={Rs}, deterministic LEV*={L:.0f} $/ac")
    print("sigma | half-life | theta* (train) | mean PV fixed | mean gain $/ac | gain % | gain $/ac/yr | sd(paired diff) | sd(unpaired PV) | n for 80% power, paired | unpaired")
    res = []
    for sigma in (0.10, 0.20):
        for hl in (None, 10, 4, 2):
            mtr = simulate_paths(400, T, sigma, hl, rng)
            mte = simulate_paths(1500, T, sigma, hl, rng)
            lo, hi = max(Rs - 6, 12), Rs + 8
            base_tr = stand_pv_paths(mtr, site, prices, r, C0, Rs, "fixed")
            best = (None, -1e18)
            for th in (0.9, 1.0, 1.05, 1.1, 1.2, 1.3, 1.45):
                g = stand_pv_paths(mtr, site, prices, r, C0, Rs, "res", th, lo, hi).mean() - base_tr.mean()
                if g > best[1]:
                    best = (th, g)
            th = best[0]
            a = stand_pv_paths(mte, site, prices, r, C0, Rs, "fixed")
            b = stand_pv_paths(mte, site, prices, r, C0, Rs, "res", th, lo, hi)
            d = b - a
            gain = d.mean()
            sd_d = d.std(ddof=1)
            sd_u = a.std(ddof=1)
            z = 1.96 + 0.84
            n_pair = (z * sd_d / gain) ** 2 if gain > 0 else float("inf")
            n_unp = 2 * (z * sd_u / gain) ** 2 if gain > 0 else float("inf")
            hl_s = "RW" if hl is None else str(hl)
            print(f"{sigma:.2f} | {hl_s:>4s} | {th:.2f} | {a.mean():7.0f} | {gain:7.1f} | {100 * gain / a.mean():5.1f} | "
                  f"{gain * r:5.2f} | {sd_d:7.1f} | {sd_u:7.1f} | {n_pair:9.0f} | {n_unp:9.0f}")
            res.append((sigma, hl, th, a.mean(), gain, sd_d, sd_u))
    return res


# ---------------------------------------------------------------- carbon break-even [A]
def regulated_flows(Rbase, Rnew, site, prices, C0, years=300):
    """Regulated forest: Rbase equal-area cohorts aged 0..Rbase-1; from t=1 harvest at age Rnew. Returns per-acre
    annual net harvest value and standing green tons per year."""
    ages = np.arange(Rbase, dtype=float)  # cohort ages at t=0
    area = np.full(Rbase, 1.0 / Rbase)
    cash = np.zeros(years + 1)
    stock = np.zeros(years + 1)
    stock[0] = float((area * Q(ages, site)).sum())
    for t in range(1, years + 1):
        ages = ages + 1
        cut = ages >= Rnew
        if cut.any():
            cash[t] += float((area[cut] * (stand_value(ages[cut], site, prices) - C0)).sum())
            ages[cut] = 0
        stock[t] = float((area * Q(ages, site)).sum())
    return cash, stock


def section_carbon():
    print("\n=== 4. Carbon via rotation extension: break-even $/tCO2e (regulated forest, per acre) ===")
    print("CO2e per green ton stem = 0.5 dry x 0.5 C x 44/12 = 0.917; whole-tree factor 1.25 [A]; credits = annual")
    print("increments of stock above baseline (no reversal); buffer 0% / 20%; project cost $0 / $3 per ac/yr [A]")
    f_co2 = 0.5 * 0.5 * 44 / 12 * 1.25
    out = []
    for site in SITES:
        for pname in ("S2026_southwide", "REPORT_E207"):
            prices = PRICES[pname]
            for r in (0.04, 0.06):
                C0 = 375.0
                Rs, _ = opt_R(site, prices, r, C0)
                cb, sb = regulated_flows(Rs, Rs, site, prices, C0)
                disc = (1 + r) ** -np.arange(len(cb))
                for dR in (5, 10, 15):
                    cn, sn = regulated_flows(Rs, Rs + dR, site, prices, C0)
                    dpv = float(((cb - cn) * disc).sum())  # PV of timber income given up
                    # Non-regulated after the switch -> stock oscillates; smooth over one new rotation and credit
                    # only new highs of the smoothed excess (ratchet), so oscillation is not double-counted.
                    extra = sn - sb
                    w = Rs + dR
                    sm = np.convolve(extra, np.ones(w) / w, mode="full")[: len(extra)]
                    sm[:w] = np.cumsum(extra[:w]) / np.arange(1, w + 1)
                    credited = np.maximum.accumulate(np.maximum(sm, 0.0))
                    inc = np.diff(credited)
                    co2 = inc * f_co2
                    ss_b = float(np.mean([Q(a, site) for a in range(Rs)]))
                    ss_n = float(np.mean([Q(a, site) for a in range(Rs + dR)]))
                    pv_co2 = float((co2 * disc[1:]).sum())
                    tot_co2 = float(co2.sum())
                    be0 = dpv / pv_co2
                    pv_cost = 3.0 * (1 - (1 + r) ** -40) / r  # $3/ac/yr for 40 yrs
                    be1 = (dpv + pv_cost) / (0.8 * pv_co2)
                    out.append((site, pname, r, Rs, dR, dpv, tot_co2, be0, be1))
                    print(f"{site:9s} | {pname:15s} | r={r:.2f} | R*={Rs} +{dR:2d} | PV timber lost {dpv:6.0f} $/ac | "
                          f"credits {tot_co2:5.1f} tCO2e/ac (steady-state check {(ss_n - ss_b) * f_co2:5.1f}) | "
                          f"break-even {be0:6.1f} (gross) / {be1:6.1f} (20% buffer, $3/ac/yr) $/t | net $/ac/yr at "
                          + ", ".join(f"${pc}: {(pc * 0.8 * pv_co2 - dpv - pv_cost) * r:6.2f}" for pc in (7.75, 18.25)))
    return out


# ---------------------------------------------------------------- report IRR reconstruction (E207/E210)
def irr(cfs):
    lo, hi = -0.5, 0.5
    f = lambda x: sum(c / (1 + x) ** t for t, c in enumerate(cfs))
    for _ in range(200):
        mid = (lo + hi) / 2
        if f(mid) > 0:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def section_irr():
    print("\n=== 5. Reconstructing the report's 3.8% IRR (E207, E210) ===")
    print("CF_t = 333 ac x $2,150 x (1+g)^t - $35 x 10,000 x 1.02^(t-1)? - $300 x 333; buy $20.0m; exit at yr 20 = $20.0m x (1+h)^20")
    for cost_infl in (0.0, 0.02):
        grid = {}
        for g in (0.0, 0.02, 0.04):
            for h in (0.0, 0.02, 0.04):
                cfs = [-20.0e6]
                for t in range(1, 21):
                    rev = 333 * 2150 * (1 + g) ** t
                    cost = (35 * 10000 + 300 * 333) * (1 + cost_infl) ** (t - 1)
                    cf = rev - cost
                    if t == 20:
                        cf += 20.0e6 * (1 + h) ** 20
                    cfs.append(cf)
                grid[(g, h)] = irr(cfs)
        print(f"cost inflation {cost_infl:.0%}:  rows timber g, cols land h (0/2/4%)")
        for g in (0.0, 0.02, 0.04):
            print(f"  g={g:.0%}: " + "  ".join(f"{100 * grid[(g, h)]:5.2f}%" for h in (0.0, 0.02, 0.04)))
    print("report grid:   g=0%: 1.3 3.1 5.0 | g=2%: 2.1 3.8 5.5 | g=4%: 3.1 4.5 6.1")


def section_baseline():
    print("\n=== 6. FS-1 baseline cash per acre per year (100,000 ac) ===")
    p26 = PRICES["S2026_southwide"]
    mix = (0.25, 0.25, 0.50)
    avg = sum(m * p for m, p in zip(mix, p26))
    print(f"mix 25/25/50 at S2026 South-wide prices -> ${avg:.2f}/t (Rayonier weighted net stumpage 2025: $18.6-19.8/t [S])")
    for h in (3.7, 5.0, 6.0, 8.0):
        rev = h * avg
        for carry, C0, R in ((15, 300, 28), (35, 450, 25)):
            net = rev - carry - C0 / R
            print(f"harvest {h:.1f} t/ac/yr: gross ${rev:6.1f}/ac/yr; carry ${carry} + reforest ${C0}/{R}yr -> net ${net:6.1f}/ac/yr; "
                  f"FS-1 net ${net * 1e5 / 1e6:5.2f}M/yr")
    for acres in (1.65e6, 1.75e6, 1.9e6):
        print(f"Rayonier S. Timber 2025 Adj EBITDA $130.1M / {acres / 1e6:.2f}M ac [U] = ${130.1e6 / acres:5.1f}/ac/yr; "
              f"harvest 6.95 Mt -> {6.95e6 / acres:4.2f} t/ac/yr")


if __name__ == "__main__":
    np.set_printoptions(precision=3)
    section_baseline()
    section_rotation()
    section_thinning()
    section_carbon()
    section_irr()
    section_timing()
