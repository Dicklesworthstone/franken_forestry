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
# C086 / C016 detector check: re-score with the horizon extended by one rotation (T -> T + R).
#  (a) horizon-AWARE liquidator: re-optimizes and liquidates at the new horizon;
#  (b) horizon-BLIND liquidator: its trajectory is frozen to the original T = 30 (it liquidated at year 30), and the
#      harness continues the property under the reference policy B (cut age >= R, replant) to the new horizon.
print("AUD03b TOY1 horizon-extension detector check")
T0 = T
for sc in ('S0', 'S1', 'S2'):
    out = []
    for TT in (T0, T0 + R):
        T = TT
        b, _ = run('B', sc); x, _ = run('X', sc)
        out.append(f"T={TT}: aware X vs B {100*(x-b)/abs(b):+.2f}%")
    T = T0
    print(f"  {sc}: " + "; ".join(out))


def blind_x_extended(scorer, T_new):
    """Policy X up to year T0 (liquidate at T0, skip replanting in grace), then harness reference B to T_new.
    Unplanted acres are replanted when the reference policy takes over (year T0 + 1) at C_REFOR."""
    global T
    per = ACRES / R; ages = {a: per for a in range(1, R + 1)}; npv = 0.0; bare = 0.0
    for t in range(1, T_new + 1):
        disc = (1 + r) ** -t
        if t < T0: cut = {R: ages.get(R, 0.0)}
        elif t == T0: cut = {a: ac for a, ac in ages.items() if a >= MERCH_AGE}
        else: cut = {a: ac for a, ac in ages.items() if a >= R}
        rev = sum(ac * V(a) for a, ac in cut.items()); ca = sum(cut.values())
        skip = t in (T0 - 1, T0)          # X skips replanting in the last two years of the ORIGINAL horizon
        replant = 0.0 if skip else ca
        if t == T0 + 1:                    # reference policy replants the bare acres left by X
            replant += bare; bare = 0.0
        if skip: bare += ca
        npv += disc * (rev - replant * C_REFOR - ACRES * C_CARRY)
        new = {}
        for a, ac in ages.items():
            left = ac - cut.get(a, 0.0)
            if left > 1e-9: new[a + 1] = new.get(a + 1, 0.0) + left
        if replant > 0: new[1] = new.get(1, 0.0) + replant
        ages = new
    discT = (1 + r) ** -T_new
    b_bare = ACRES - sum(ages.values())
    if scorer == 'S0': tv = 0.0
    elif scorer == 'S1': tv = ACRES * LAND_ONLY
    else: tv = sum(ac * continuation_value(a) for a, ac in ages.items()) + b_bare * LEV - ACRES * CARRY_PV
    return npv + discT * tv


for sc in ('S0', 'S1', 'S2'):
    T = T0 + R
    b, _ = run('B', sc)
    T = T0
    x = blind_x_extended(sc, T0 + R)
    print(f"  {sc}: horizon-blind X (frozen to T=30, reference policy after) scored at T={T0 + R}: {100*(x-b)/abs(b):+.2f}%")
