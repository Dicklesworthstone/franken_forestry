#!/usr/bin/env python3
"""TOY (P03-ADV-gym-exploits, run 20261127T233000Z).

Part A: evaluate the published FVS Southern-variant loblolly (LP) large-tree diameter-growth and background
mortality equations (coefficients copied from the FVS SN Variant Overview, revised 2026-03-30, sections 4.7.1
and 5.0) to see WHICH extrapolation channels the equation form leaves open. This is an equation evaluation,
not an FVS run; FORTYPE/ECOUNIT/slope terms are held fixed and cancel in the ratios printed.

Part B: a generic optimizer-vs-truth-family toy on planting density. ALL Part B inputs are ASSUMPTIONS.
Run: python3 -I p03_toy2_growth_extrapolation.py
"""
import math, random

print("TOY 2A — FVS-SN loblolly equation channels (coefficients from SN-ovw; ratios only)")
b2, b3, b6, b7 = 1.163040, -0.000863, 0.005018, -0.003408
PLANT_LP = 0.245669
print(f"  PLANT switch on/off: DDS x{math.exp(PLANT_LP):.3f}")
for si0, si1 in [(70, 90), (90, 125), (125, 150)]:
    print(f"  SI {si0}->{si1}: DDS x{math.exp(b6*(si1-si0)):.3f}" + ("   (150 > LP SImax 125; clipping UNVERIFIED)" if si1 > 125 else ""))
for ba0, ba1 in [(120, 60), (120, 20), (120, 0)]:
    print(f"  stand BA {ba0}->{ba1} ft2/ac: per-tree DDS x{math.exp(b7*(ba1-ba0)):.3f} (bounded: exp of linear BA term)")
d_peak_dds = math.sqrt(b2 / (2 * -b3))
d_peak_dg = math.sqrt((b2 - 1) / (2 * -b3))
print(f"  DBH term: DDS peaks at DBH {d_peak_dds:.1f} in; diameter increment (~DDS/DBH) peaks at {d_peak_dg:.1f} in "
      f"(self-limiting; the separate large-tree bounding function is OFF for LP, DBHLOW=998)")
p0, p1 = 5.5876999, -0.0053480
for d in (6, 12, 24, 36):
    ri = 1 / (1 + math.exp(p0 + p1 * d))
    print(f"  background mortality LP at DBH {d:2d} in: {100*ri:.3f}%/yr (applies below 55% of SDImax; DBH is the only covariate)")

print()
print("TOY 2B — optimizer on the gym's own growth model vs a truth family (all inputs ASSUMPTIONS)")
rng = random.Random(20261127)
PRICE, AGE, RATE, C_SEED, C_FIX = 21.50, 28, 0.05, 0.10, 150.0
DF = (1 + RATE) ** -AGE
def truth_sat(n):   return 120 * (1 - math.exp(-n / 300))                       # saturating
def truth_stag(n):  return 132 * (1 - math.exp(-n / 320)) * math.exp(-n / 9000)  # saturating + stagnation
# calibration plots only span 400..900 trees/ac (ASSUMPTION: typical planting densities); noise sd 6 t/ac
xs = [rng.uniform(400, 900) for _ in range(40)]
ys = [truth_sat(x) + rng.gauss(0, 6) for x in xs]
lx = [math.log(x) for x in xs]
mx, my = sum(lx) / len(lx), sum(ys) / len(ys)
b = sum((a - mx) * (c - my) for a, c in zip(lx, ys)) / sum((a - mx) ** 2 for a in lx)
a0 = my - b * mx
def gym_model(n): return a0 + b * math.log(n)                                    # the gym's fitted yield model
rmse = {name: math.sqrt(sum((f(x) - y) ** 2 for x, y in zip(xs, ys)) / len(xs))
        for name, f in [("gym log-linear", gym_model), ("saturating", truth_sat), ("stagnation", truth_stag)]}
print("  in-sample RMSE on the 400..900 calibration plots (all three forms fit the data):",
      ", ".join(f"{k} {v:.2f}" for k, v in rmse.items()))
def npv(yield_fn, n): return PRICE * yield_fn(n) * DF - C_FIX - C_SEED * n
grid = range(100, 4001, 10)
def argmax(fn, lo, hi): return max((n for n in grid if lo <= n <= hi), key=fn)
n_free = argmax(lambda n: npv(gym_model, n), 100, 4000)      # optimizer allowed anywhere
n_dom = argmax(lambda n: npv(gym_model, n), 400, 900)        # validity-domain refusal outside 400..900
n_base = 600                                                 # baseline practice (ASSUMPTION)
print(f"  optimizer choice: unrestricted {n_free} trees/ac; with validity-domain refusal {n_dom}; baseline {n_base}")
for name, f in [("gym model (truth = planning model)", gym_model), ("truth: saturating", truth_sat),
                ("truth: stagnation", truth_stag)]:
    g_free = npv(f, n_free) - npv(f, n_base)
    g_dom = npv(f, n_dom) - npv(f, n_base)
    print(f"  {name:36s}: NPV gain vs baseline  unrestricted {g_free:+8.1f} $/ac   in-domain {g_dom:+8.1f} $/ac")
ranks = {name: (npv(f, n_free) > npv(f, n_dom)) for name, f in
         [("gym", gym_model), ("sat", truth_sat), ("stag", truth_stag)]}
print(f"  'unrestricted beats in-domain' by truth form: {ranks} -> ranking flips across the family => model-conditional")
