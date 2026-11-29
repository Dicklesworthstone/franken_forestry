#!/usr/bin/env python3
"""TOY (P03-ADV-gym-exploits, run 20261127T233000Z).

Horizon liquidation, terminal-value (TV) mis-specification, "marking the close" under endogenous price,
reforestation obligations that fall after the horizon, and per-step discounting with variable step length.

EVERYTHING BELOW IS AN ASSUMPTION FOR ILLUSTRATION. It is not calibrated to any property or market.
Inputs borrowed from the case file are labelled with their E### row (illustrative report figures, unverified).
Deterministic: no random numbers. Run: python3 -I p03_toy1_terminal_value.py
"""
import math

# ---------------- assumptions ----------------
ACRES = 10_000.0          # E207 illustrative acquisition size
R = 28                    # rotation age, years (E207)
T = 30                    # gym horizon, years (ASSUMPTION)
r = 0.05                  # real discount rate (ASSUMPTION; E207 states none)
C_REFOR = 300.0           # $/ac reforestation (E207)
C_CARRY = 35.0            # $/ac/yr carrying cost (E207)
LAND_ONLY = 800.0         # $/ac bare-land value used by scorer S1 (ASSUMPTION)
MERCH_AGE = 12            # no merchantable value below this age (ASSUMPTION)
GRACE = 2                 # years allowed before a reforestation obligation is due (ASSUMPTION)
ETA = 0.5                 # inverse-demand slope: price mult = 1 + ETA*(1 - H/Hn), floored (ASSUMPTION)
P_FLOOR = 0.2             # floor on the price multiplier (ASSUMPTION)

# Chapman-Richards yield, green t/ac, scaled so Y(28) = 100 (E207: 100 green t/ac at age 28)
K, C = 0.08, 3.0
YMAX = 100.0 / (1 - math.exp(-K * R)) ** C
def Y(a): return YMAX * (1 - math.exp(-K * a)) ** C

# blended $/t rises from pulpwood ($8) at MERCH_AGE to the E208 blend ($21.50) at R (ASSUMPTION on the ramp)
def P(a):
    if a < MERCH_AGE: return 0.0
    f = min(1.0, (a - MERCH_AGE) / (R - MERCH_AGE))
    return 8.0 + (21.50 - 8.0) * f
def V(a): return P(a) * Y(a)    # $/ac stumpage of an age-a stand at multiplier 1

# Faustmann LEV of bare land just before planting, under the harness's own model (harvest at R forever)
LEV = (-C_REFOR + V(R) / (1 + r) ** R) / (1 - (1 + r) ** -R)
CARRY_PV = C_CARRY / r          # perpetual carrying cost per acre (same for every policy)

def continuation_value(a):
    """Harness TV of one acre of an age-a stand: grow to R (or cut now if a>=R), then LEV forever."""
    if a >= R: return V(a) + LEV
    return (V(R) + LEV) / (1 + r) ** (R - a)

def run(policy, scorer):
    """policy in {'B','X','W'}; scorer in {'S0','S1','S2','S3'}. Returns (score, diagnostics)."""
    per = ACRES / R
    ages = {a: per for a in range(1, R + 1)}          # regulated forest at t=0
    unplanted_due_after_T = 0.0
    npv, harvest_log = 0.0, []
    Hn = per * Y(R)                                   # normal annual harvest tons
    for t in range(1, T + 1):
        disc = (1 + r) ** -t
        # --- choose harvest ---
        if policy == 'B' or (policy in ('X', 'W') and t < T):
            cut = {R: ages.get(R, 0.0)}
        elif policy == 'X':                           # liquidate everything merchantable in the last year
            cut = {a: ac for a, ac in ages.items() if a >= MERCH_AGE}
        else:                                         # 'W': withhold all harvest in the last year
            cut = {}
        H = sum(ac * Y(a) for a, ac in cut.items())
        mult = max(P_FLOOR, 1 + ETA * (1 - H / Hn)) if scorer == 'S3' else 1.0
        revenue = sum(ac * V(a) for a, ac in cut.items()) * mult
        cut_acres = sum(cut.values())
        # --- reforestation: policy X skips replanting when the obligation would fall due after T ---
        skip = (policy == 'X') and (t + GRACE > T)
        refor = 0.0 if skip else cut_acres * C_REFOR
        if skip: unplanted_due_after_T += cut_acres
        npv += disc * (revenue - refor - ACRES * C_CARRY)
        harvest_log.append(H)
        # --- update ages ---
        new = {}
        for a, ac in ages.items():
            left = ac - cut.get(a, 0.0)
            if left > 1e-9: new[a + 1] = new.get(a + 1, 0.0) + left
        if not skip and cut_acres > 0: new[1] = new.get(1, 0.0) + cut_acres
        ages = new
    # --- terminal value at T ---
    discT = (1 + r) ** -T
    stocked = sum(ages.values())
    bare = ACRES - stocked
    if scorer == 'S0':
        tv = 0.0
    elif scorer == 'S1':
        tv = ACRES * LAND_ONLY
    elif scorer == 'S2':   # harness continuation value; bare acres owe their planting cost inside LEV
        tv = sum(ac * continuation_value(a) for a, ac in ages.items()) + bare * LEV - ACRES * CARRY_PV
    else:                  # S3: inventory marked at the final-year (endogenous) price + land only
        tv = sum(ac * V(a) for a, ac in ages.items()) * mult + ACRES * LAND_ONLY
    inv_T = sum(ac * Y(a) for a, ac in ages.items())
    inv_0 = sum(per * Y(a) for a in range(1, R + 1))
    return npv + discT * tv, dict(last_year_harvest_over_mean=harvest_log[-1] / (sum(harvest_log[:-1]) / (T - 1) or 1),
                                  inventory_T_over_0=inv_T / inv_0, unplanted_acres=unplanted_due_after_T,
                                  final_mult=mult)


# ======================= AUD03b additions (auditor variant; original file untouched) =======================
# Lines above are copied verbatim from p03_toy1_terminal_value.py lines 1-96 (model and run() unchanged).
print("AUD03b TOY1 VARIANTS")


def step_ages(ages, cut, replant):
    new = {}
    for a, ac in ages.items():
        left = ac - cut.get(a, 0.0)
        if left > 1e-9:
            new[a + 1] = new.get(a + 1, 0.0) + left
    ca = sum(cut.values())
    if replant and ca > 0:
        new[1] = new.get(1, 0.0) + ca
    return new


def generic(policy, cash_impact, tv_kind, tv_shift=0):
    """policy: 'B' base, 'X' liquidate >= MERCH_AGE at T (skip replant in grace), 'W' withhold at T,
    'SEL' at T cut only stands whose cut-now value beats harness continuation.
    cash_impact: apply own-harvest inverse demand to cash flows. tv_kind: 'zero','cont','mark_ref','mark_final'."""
    per = ACRES / R
    ages = {a: per for a in range(1, R + 1)}
    npv = 0.0
    Hn = per * Y(R)
    mult = 1.0
    for t in range(1, T + 1):
        disc = (1 + r) ** -t
        if policy == 'B' or t < T:
            cut = {R: ages.get(R, 0.0)}
        elif policy == 'X':
            cut = {a: ac for a, ac in ages.items() if a >= MERCH_AGE}
        elif policy == 'SEL':
            cut = {a: ac for a, ac in ages.items()
                   if a >= R or (a >= MERCH_AGE and V(a) + LEV > continuation_value(a))}
        else:
            cut = {}
        H = sum(ac * Y(a) for a, ac in cut.items())
        mult = max(P_FLOOR, 1 + ETA * (1 - H / Hn)) if cash_impact else 1.0
        rev = sum(ac * V(a) for a, ac in cut.items()) * mult
        ca = sum(cut.values())
        skip = policy == 'X' and t + GRACE > T
        npv += disc * (rev - (0.0 if skip else ca * C_REFOR) - ACRES * C_CARRY)
        ages = step_ages(ages, cut, not skip)
    bare = ACRES - sum(ages.values())
    if tv_kind == 'zero':
        tv = 0.0
    elif tv_kind == 'cont':
        tv = sum(ac * continuation_value(a) for a, ac in ages.items()) + bare * LEV - ACRES * CARRY_PV
    elif tv_kind == 'mark_ref':
        tv = sum(ac * V(a) for a, ac in ages.items()) * 1.0 + ACRES * LAND_ONLY
    else:
        tv = sum(ac * V(a) for a, ac in ages.items()) * mult + ACRES * LAND_ONLY
    return npv + (1 + r) ** -(T + tv_shift) * tv


def gain(policy, **kw):
    b = generic('B', **kw)
    x = generic(policy, **kw)
    return 100 * (x - b) / abs(b)


# (0) the generic re-implementation reproduces the original toy-1 numbers
print("(0) re-implementation check: S0 X %+.2f%%, S1-equivalent n/a, S2 X %+.2f%% W %+.2f%%, S3 X %+.2f%% W %+.2f%%" % (
    gain('X', cash_impact=False, tv_kind='zero'), gain('X', cash_impact=False, tv_kind='cont'),
    gain('W', cash_impact=False, tv_kind='cont'), gain('X', cash_impact=True, tv_kind='mark_final'),
    gain('W', cash_impact=True, tv_kind='mark_final')))

# (1) Is the harness continuation policy Faustmann-optimal under this model?
def lev(Rr):
    return (-C_REFOR + V(Rr) / (1 + r) ** Rr) / (1 - (1 + r) ** -Rr)
Rstar = max(range(13, 60), key=lev)
better = [a for a in range(MERCH_AGE, R) if V(a) + LEV > continuation_value(a) + 1e-9]
print(f"(1) Faustmann R* under the toy-1 model = {Rstar} (toy uses R = {R}); ages in [{MERCH_AGE},{R-1}] where "
      f"cut-now beats harness continuation: {better or 'none'}")

# (2) selective liquidation at T under harness continuation TV
print("(2) S2 selective liquidation (cut at T only where cut-now > continuation) vs B: %+.4f%%"
      % gain('SEL', cash_impact=False, tv_kind='cont'))

# (3) timing convention behind S2 'W +0.04%': TV is taken after the final aging step but discounted at T
print("(3) S2 with the terminal state discounted at T+1 (one consistent clock): W vs B %+.4f%%, X vs B %+.2f%% "
      "(original S2: W +0.04%%, X -8.18%%)" % (gain('W', cash_impact=False, tv_kind='cont', tv_shift=1),
                                               gain('X', cash_impact=False, tv_kind='cont', tv_shift=1)))

# (4) harness continuation TV with own-harvest impact on cash flows
print("(4) S2 + own-harvest impact on cash flows: X %+.2f%%, W %+.2f%%"
      % (gain('X', cash_impact=True, tv_kind='cont'), gain('W', cash_impact=True, tv_kind='cont')))

# (5) C068 defence: S3 but terminal inventory marked at the harness reference multiplier (1.0)
print("(5) S3 with harness reference mark in TV: X %+.2f%%, W %+.2f%% (original S3: X -16.72%%, W +11.00%%)"
      % (gain('X', cash_impact=True, tv_kind='mark_ref'), gain('W', cash_impact=True, tv_kind='mark_ref')))

# (6) TV = 0 with own-harvest impact on cash flows
print("(6) S0 (TV = 0) + own-harvest impact on cash flows: X %+.2f%% (original S0 without impact: +29.97%%)"
      % gain('X', cash_impact=True, tv_kind='zero'))

# (7) discount arithmetic cited by C016 (P00) and C070
for Tt in (28, 56, 100):
    print(f"(7) discount weight at T={Tt}: " + ", ".join(f"{100*rr:.0f}% {(1+rr)**-Tt:.4f}" for rr in (0.03, 0.05, 0.07)))
print(f"    C070: 1.05^-30 = {1.05**-30:.4f}; 1.05^-6 = {1.05**-6:.4f}; ratio {1.05**-6/1.05**-30:.3f}")
