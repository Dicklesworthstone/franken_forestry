"""AUD02 focused check of C032 (run 20261127T233000Z). Auditor-written; reads nothing, writes stdout only.

1. Recomputes P01's reconstructed IRR grid (E207/E210 inputs) at full precision, so rounding to the report's one
   decimal can be checked cell by cell.
2. Recomputes the C032 sub-claims: year-1 cash yield; IRR added by +2 pp land (h) and +2 pp timber (g).
3. Tests whether materially different, equally simple schedules also reproduce the report grid (C032's
   uniqueness defeater). A schedule "matches" if every cell rounds to the report's printed value.
Run: python3 -I aud02_irr_alternatives.py
"""

REPORT = {(0.0, 0.0): 1.3, (0.0, 0.02): 3.1, (0.0, 0.04): 5.0,
          (0.02, 0.0): 2.1, (0.02, 0.02): 3.8, (0.02, 0.04): 5.5,
          (0.04, 0.0): 3.1, (0.04, 0.02): 4.5, (0.04, 0.04): 6.1}
G = (0.0, 0.02, 0.04)


def irr(cfs, times=None):
    times = times if times is not None else list(range(len(cfs)))
    f = lambda x: sum(c / (1 + x) ** t for t, c in zip(times, cfs))
    lo, hi = -0.5, 0.5
    for _ in range(300):
        mid = (lo + hi) / 2
        if f(mid) > 0:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def schedule(g, h, variant):
    acres, price, carry, refor, buy, years = 333, 2150.0, 35.0 * 10000, 300.0 * 333, 20.0e6, 20
    cfs, times = [-buy], [0.0]
    for t in range(1, years + 1):
        rev_exp = t
        cost_mult = 1.0
        if variant == "rev_t_minus_1":
            rev_exp = t - 1
        if variant == "costs_inflate_with_g":
            cost_mult = (1 + g) ** (t - 1)
        rev = acres * price * (1 + g) ** rev_exp
        if variant == "357_ac_per_yr":
            rev = 357 * price * (1 + g) ** t
        cost = (carry + (357 * 300.0 if variant == "357_ac_per_yr" else refor)) * cost_mult
        cf = rev - cost
        tt = float(t) - (0.5 if variant == "mid_year" else 0.0)
        cfs.append(cf)
        times.append(tt)
    exit_v = buy * (1 + h) ** years
    if variant == "exit_land_only_plus_timber_g":
        exit_v = 10000 * 1000.0 * (1 + h) ** years + 10000 * 1000.0 * (1 + g) ** years
    if variant == "exit_year_21":
        cfs.append(exit_v)
        times.append(float(years + 1))
    else:
        cfs[-1] += exit_v
    return irr(cfs, times)


VARIANTS = ["P01_base", "mid_year", "rev_t_minus_1", "costs_inflate_with_g", "357_ac_per_yr",
            "exit_land_only_plus_timber_g", "exit_year_21"]

for v in VARIANTS:
    grid = {(g, h): 100 * schedule(g, h, v) for g in G for h in G}
    maxdev = max(abs(grid[k] - REPORT[k]) for k in REPORT)
    rounds = all(round(grid[k] + 1e-12, 1) == REPORT[k] for k in REPORT)
    print(f"{v:30s} max|dev| {maxdev:5.3f} pp | all cells round to report: {rounds}")
    if v == "P01_base":
        for g in G:
            print("    g=%2.0f%%: " % (100 * g) + "  ".join(f"{grid[(g, h)]:.4f}" for h in G))
        land = [grid[(g, G[i + 1])] - grid[(g, G[i])] for g in G for i in range(2)]
        timber = [grid[(G[i + 1], h)] - grid[(G[i], h)] for h in G for i in range(2)]
        print(f"    +2pp land h adds {min(land):.2f}-{max(land):.2f} pp; +2pp timber g adds {min(timber):.2f}-{max(timber):.2f} pp")
        around = (grid[(0.02, 0.04)] - grid[(0.02, 0.02)], grid[(0.02, 0.02)] - grid[(0.02, 0.0)],
                  grid[(0.04, 0.02)] - grid[(0.02, 0.02)], grid[(0.02, 0.02)] - grid[(0.0, 0.02)])
        print("    around base (g=h=2%%): land +%.2f / -%.2f pp; timber +%.2f / -%.2f pp" % around)
        for g in G:
            cf1 = 333 * 2150 * (1 + g) - (350000 + 99900)
            print(f"    year-1 cash yield at g={g:.0%}: ${cf1:,.0f} = {100 * cf1 / 20e6:.2f}% of $20.0m")
