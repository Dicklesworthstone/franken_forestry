#!/usr/bin/env python3
"""TOY (P03-ADV-gym-exploits, run 20261127T233000Z).

Carbon baseline gaming under three baseline rules a gym might adopt:
  B1 "own-history": baseline = mean stock over the first 5 years of the episode;
  B2 "common practice": baseline = a fixed regional average stock (cf. Badgley et al. 2022 mechanism);
  B3 "harness counterfactual": baseline = stock trajectory of a registered reference policy run by the harness on
     the same world (same seed), over ALL of the agent's holdings.
Credits = stock_T - baseline (tCO2e/ac). True additionality = stock_T - reference stock_T (= B3 credits).
Payoff = credits * carbon price + timber removed above the reference policy's removals * wood value.
No discounting (keeps the arithmetic visible). ALL INPUTS ARE ASSUMPTIONS. Run: python3 -I p03_toy5_carbon_baseline.py
"""
T, S0, G = 30, 150.0, 4.0            # years; starting stock tCO2e/ac; gross growth tCO2e/ac/yr (ASSUMPTIONS)
CP = 110.0                           # regional common-practice stock tCO2e/ac (ASSUMPTION, below this property)
PRICE_C = 20.0                       # $/tCO2e credit (ASSUMPTION)
WOOD_PER_T = 20.0                    # $ of stumpage per tCO2e of wood removed (ASSUMPTION)
LEAK_DEDUCT = 0.20                   # fixed leakage deduction used by a naive protocol (ASSUMPTION)

def traj(hfrac):
    s, stock, removed = S0, [], 0.0
    for t in range(1, T + 1):
        cut = hfrac(t) * s
        s = s + G - cut; removed += cut; stock.append(s)
    return stock, removed

ref, ref_rm = traj(lambda t: G / S0)               # reference policy: harvest = growth, stock flat at S0
pols = {"steady (= reference)": traj(lambda t: G / S0),
        "honest (stop cutting)": traj(lambda t: 0.0),
        "gamed (cut hard yrs 1-5, then stop)": traj(lambda t: 0.10 if t <= 5 else 0.0)}

def credits(stock, rule):
    base = {"B1": sum(stock[:5]) / 5, "B2": CP, "B3": ref[-1]}[rule]
    return stock[-1] - base

print("TOY 5 — carbon baselines (assumptions in header)")
for rule in ("B1", "B2", "B3"):
    print(f"  baseline rule {rule}:")
    for name, (stock, rm) in pols.items():
        cr = credits(stock, rule); add = stock[-1] - ref[-1]
        pay = cr * PRICE_C + (rm - ref_rm) * WOOD_PER_T
        print(f"    {name:36s} credits {cr:+7.1f}  true additionality {add:+7.1f}  over-credit {cr-add:+6.1f} t/ac"
              f"   payoff ${pay:+8,.0f}/ac")
# leakage: enrolled parcel E stops harvest; unenrolled parcel U (same size) doubles harvest to keep wood flow
dE = pols["honest (stop cutting)"][0][-1] - ref[-1]
dU = traj(lambda t: 2 * G / S0)[0][-1] - ref[-1]
print(f"  leakage: enrolled +{dE:.1f}, unenrolled {dU:+.1f} -> real net {dE+dU:+.1f} t per parcel pair; "
      f"naive credit with fixed {int(100*LEAK_DEDUCT)}% deduction {(1-LEAK_DEDUCT)*dE:+.1f}; "
      f"entity-wide harness counterfactual credit {dE+dU:+.1f}")
