"""AUD02 focused check of C036 (run 20261127T233000Z). Auditor-written; imports P01's model unchanged.

Question: is P01's "thinning is positive in 94-100% of the grid" a property of the model or of the grid's lower
bound on the assumed saw-share gain (dsaw >= 0.05)? Re-evaluates the same grid with dsaw in {0, 0.025} added, and
with thinning stumpage discounted to 70% of clearcut pulpwood/CNS prices (C036's own defeater: thinning stumpage
is often below clearcut pulpwood). P01's lev() and opt_R() are reused; only inputs change.
Run: python3 -I aud02_thinning_check.py
"""
import importlib.util
import pathlib

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("p01_levers", HERE / "p01_levers.py")
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)  # module body only defines functions/constants; __main__ block does not run


def grid(dsaws, thin_price_factor=1.0):
    out = {}
    for site in m.SITES:
        for pname, pr in m.PRICES.items():
            for r in (0.04, 0.06):
                C0 = 375.0
                _, L0 = m.opt_R(site, pr, r, C0)
                # thinning revenue uses prices[0], prices[1]; final harvest uses all three. To discount only the
                # thinning, scale the thinning share of LEV: evaluate lev with a price tuple whose pulp/CNS are
                # scaled, then add back the final-harvest value difference. Simpler and exact: re-implement the
                # thinned LEV with a separate thinning price vector.
                d = []
                for phi in (0.3, 0.4):
                    for rho in (0.3, 0.6, 0.9):
                        for dsaw in dsaws:
                            best = -1e18
                            for R in range(12, 46):
                                if R <= 17:
                                    continue
                                q_th = float(m.Q(15, site)) * phi
                                thin_rev = q_th * (0.85 * pr[0] + 0.15 * pr[1]) * thin_price_factor
                                pv_thin = thin_rev * (1 + r) ** (R - 15)
                                q_final = max(float(m.Q(R, site)) - rho * q_th, 0.0)
                                p, c, s = (float(x) for x in m.shares(R))
                                shift = min(dsaw, p + c)
                                tp = min(shift, p)
                                p, c, s = p - tp, c - (shift - tp), s + shift
                                V = q_final * (p * pr[0] + c * pr[1] + s * pr[2])
                                lv = (V + pv_thin - C0 * (1 + r) ** R) / ((1 + r) ** R - 1)
                                best = max(best, lv)
                            d.append((dsaw, best - L0))
                out[(site, pname, r)] = d
    return out


def summarize(label, out, dsaw_filter=None):
    vals = []
    for k, d in out.items():
        vals.extend(v for ds, v in d if dsaw_filter is None or ds in dsaw_filter)
    a = np.array(vals)
    print(f"{label:58s} n={a.size:4d} share>0 {np.mean(a > 0):.2f} | dLEV min {a.min():7.1f} median {np.median(a):7.1f} max {a.max():7.1f} $/ac")


# 1. Consistency: P01's own grid through this re-implementation (must match p01_levers.out.txt section 2 shares)
base = grid((0.05, 0.10, 0.15))
summarize("P01 grid (dsaw 0.05-0.15), clearcut prices", base)
# 2. Add zero and small saw-share response
ext = grid((0.0, 0.025, 0.05, 0.10, 0.15))
summarize("dsaw = 0 only (no saw-share response)", ext, {0.0})
summarize("dsaw = 0.025 only", ext, {0.025})
# 3. Thinning stumpage at 70% of clearcut pulp/CNS
disc = grid((0.0, 0.025, 0.05, 0.10, 0.15), thin_price_factor=0.7)
summarize("dsaw = 0, thinning stumpage x0.7", disc, {0.0})
summarize("P01 dsaw range 0.05-0.15, thinning stumpage x0.7", disc, {0.05, 0.10, 0.15})
