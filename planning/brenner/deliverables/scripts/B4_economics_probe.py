"""B4 synthetic economics checks. Python standard library only."""

from fractions import Fraction as Q
from itertools import product
import sys

ACRES = 100_000
ROTATION = 28
THIN_AGE = 15
YEARS = 30
RATE = Q(5, 100)
PRODUCTS = ("pulp", "chip_and_saw", "saw")
STUMPAGE = (8, 18, 28)
FINAL = (20, 25, 55)
THIN = 20
CARRY = 35
REPLANT = 300
OPTION_FEE = 60_000
STANDS = [(index % ROTATION, 100) for index in range(ACRES // 100)]
NORMAL_OUTLETS = ((160_000, 0), (55_000, 40_000), (130_000, 85_000))
SHOCK_OUTLETS = ((0, 150_000), *NORMAL_OUTLETS[1:])


def pv(value, years):
    return value / (1 + RATE) ** years


def finite_counterexamples():
    def feasible(flags):
        return all(flags[i] + flags[j] <= 1 for i, j in ((0, 1), (0, 2), (1, 2)))

    integers = list(product((0, 1), repeat=3))
    integer_best = max(sum(xs) * 100 for xs in integers if feasible(xs))
    half = (Q(1, 2),) * 3
    lp_best = sum(half) * 100
    assert feasible(half) and integer_best == 100 and lp_best == 150
    print(f"triangle candidates={len(integers)} integer={integer_best} lp={lp_best}")

    # Commitment is made before the state. Idle is a feasible outside option.
    returns = {"idle": (0, 0), "spot": (90, None), "reserve": (70, 45), "all_weather": (55, 52)}
    feasible_returns = {name: pair for name, pair in returns.items() if None not in pair}
    scenario_best = tuple(max(pair[i] for pair in feasible_returns.values()) for i in range(2))
    regret = {name: max(best - val for best, val in zip(scenario_best, pair))
              for name, pair in feasible_returns.items()}
    assert min(regret, key=regret.get) == "reserve"
    assert max(returns, key=lambda name: returns[name][0]) == "spot"
    print(f"commitment candidates={len(returns)} joint_feasible={len(feasible_returns)} regret={regret}")
    statewise_oracle = tuple(max(pair[i] for pair in returns.values() if pair[i] is not None)
                             for i in range(2))
    print(f"commitment statewise feasible oracle={statewise_oracle} "
          f"reserve regret={tuple(best-val for best,val in zip(statewise_oracle, returns['reserve']))}")

    # Directed cuts at allowable positions on one stem. Values already net of routing.
    cut_arcs = [(0, 1, 7), (0, 2, 18), (0, 3, 23), (1, 4, 22), (2, 4, 8), (3, 4, 0)]
    best = {4: 0}
    greedy = {4: 0}
    for pos in range(3, -1, -1):
        choices = [(dest, value) for start, dest, value in cut_arcs if start == pos]
        best[pos] = max(value + best[dest] for dest, value in choices)
        dest, value = max(choices, key=lambda arc: arc[1])
        greedy[pos] = value + greedy[dest]
    assert (best[0], greedy[0]) == (29, 23)
    print(f"bucking arcs={len(cut_arcs)} dynamic_program={best[0]} immediate_greedy={greedy[0]}")

    # Clearing curves cross at q=100, p=20. A common demand shock shifts intercept by -4.
    for slope in (Q(1, 10), Q(1, 100)):
        intercept = 20 - 100 * slope
        q_before = (40 - intercept) / (slope + Q(1, 5))
        q_after = (36 - intercept) / (slope + Q(1, 5))
        assert (q_before, intercept + slope * q_before) == (100, 20)
        print(f"demand shock supply_slope={slope} q={float(q_after):.3f} p={float(intercept + slope*q_after):.3f}")


def forest_value(age, land_expectation):
    # Existing stand after age-specific actions. Establishment is sunk for this stand.
    years_left = ROTATION - age
    value = pv(sum(q * p for q, p in zip(FINAL, STUMPAGE)) + land_expectation, years_left)
    value -= sum(pv(CARRY, t) for t in range(1, years_left + 1))
    if age < THIN_AGE:
        value += pv(THIN * STUMPAGE[0], THIN_AGE - age)
    return value


def dispatch(volumes, shock, hybrid, alternate_available=True):
    stumpage = (1, 18, 28) if shock else STUMPAGE
    bids = (22, 41, 49) if shock else (28, 41, 49)
    cost = (24, 24, 24) if shock else (18, 20, 20)
    outlet_caps = SHOCK_OUTLETS if shock else NORMAL_OUTLETS
    if shock and not alternate_available:
        outlet_caps = ((0, 0), *outlet_caps[1:])
    owner_cap = (50_000 if shock else 125_000) if hybrid else 0
    buyer_cap = 450_000
    delivered = [0] * len(PRODUCTS)
    margins = [bid - c - stump for bid, c, stump in zip(bids, cost, stumpage)]
    for i in sorted(range(len(PRODUCTS)), key=lambda i: (-margins[i], i)):
        if margins[i] > 0:
            delivered[i] = min(owner_cap, volumes[i])
            owner_cap -= delivered[i]
    buyer = [volume - send for volume, send in zip(volumes, delivered)]
    assert sum(buyer) <= buyer_cap
    assert sum(delivered) <= (50_000 if shock else 125_000)
    outlets = []
    for tag, volume, caps, owner, external in zip(PRODUCTS, volumes, outlet_caps, delivered, buyer):
        if volume > sum(caps):
            raise ValueError(f"outlet shortfall for {tag}: {volume-sum(caps)} green tons")
        owner_first = min(owner, caps[0])
        buyer_first = min(external, caps[0] - owner_first)
        routed = (owner_first + buyer_first, owner - owner_first + external - buyer_first)
        outlets.append(routed)
        assert volume == sum(routed) == owner + external
        assert all(0 <= q <= cap for q, cap in zip(routed, caps))
    stumpage_cash = sum(q * p for q, p in zip(buyer, stumpage))
    gate_cash = sum(q * p for q, p in zip(delivered, bids))
    logistics = sum(q * c for q, c in zip(delivered, cost))
    return stumpage_cash, gate_cash, logistics, delivered, outlets


def forestry_case(shock_years, hybrid, land_expectation):
    cohorts = list(STANDS)
    discounted_cash = Q(0)
    events = 0
    for year in range(1, YEARS + 1):
        mature = sum(area for age, area in cohorts if age + 1 == ROTATION)
        thin = sum(area for age, area in cohorts if age + 1 == THIN_AGE)
        events += sum(age + 1 == ROTATION for age, _ in cohorts)
        volumes = (mature * FINAL[0] + thin * THIN, mature * FINAL[1], mature * FINAL[2])
        shock = year <= shock_years
        stumpage_cash, gate_cash, logistics, delivered, outlets = dispatch(volumes, shock, hybrid)
        carry = ACRES * CARRY
        replant = mature * REPLANT
        fee = OPTION_FEE if hybrid else 0
        net = stumpage_cash + gate_cash - logistics - carry - replant - fee
        discounted_cash += pv(net, year)
        if year == 1:
            print(f"Y1 shock={shock} hybrid={hybrid} ac={mature,thin} t={volumes} "
                  f"owner_delivery={delivered} outlets={outlets} "
                  f"stump={stumpage_cash} gate={gate_cash} logistics={logistics} "
                  f"carry={carry} replant={replant} fee={fee} net={net}")
        cohorts = [((age + 1) % ROTATION, area) for age, area in cohorts]
    # At year 30, relinquish the delivery option and return to normal stumpage policy.
    terminal = sum(area * forest_value(age, land_expectation) for age, area in cohorts)
    value = discounted_cash + pv(terminal, YEARS)
    print(f"Y30 shock_years={shock_years} hybrid={hybrid} final_cut_events={events} "
          f"cash_pv={float(discounted_cash):.2f} terminal={float(terminal):.2f} "
          f"terminal_pv={float(pv(terminal, YEARS)):.2f} operating_pv={float(value):.2f} "
          f"per_acre={float(value/ACRES):.2f} npv_at_2000_per_acre={float(value-2000*ACRES):.2f}")
    return value, events


def main():
    finite_counterexamples()
    harvest = sum(q * p for q, p in zip(FINAL, STUMPAGE))
    cycle = -REPLANT + pv(THIN * STUMPAGE[0], THIN_AGE) + pv(harvest, ROTATION)
    cycle -= sum(pv(CARRY, t) for t in range(1, ROTATION + 1))
    land_expectation = cycle / (1 - pv(1, ROTATION))
    print(f"bare_land_lev={float(land_expectation):.2f} harvest_per_acre={harvest} "
          f"regulated_ac_per_year={ACRES/ROTATION:.2f}")
    delay_flip = (1 + RATE) * harvest + CARRY + RATE * land_expectation
    no_thin_flip = harvest + THIN * STUMPAGE[0] * (1 + RATE) ** (ROTATION - THIN_AGE)
    print(f"age29_gross_delay_flip_per_acre={float(delay_flip):.2f} "
          f"age28_gross_no_thin_flip_per_acre={float(no_thin_flip):.2f}")
    normal, events = forestry_case(0, False, land_expectation)
    hybrid, _ = forestry_case(0, True, land_expectation)
    shock, _ = forestry_case(1, False, land_expectation)
    shock_hybrid, _ = forestry_case(1, True, land_expectation)
    sustained, _ = forestry_case(30, False, land_expectation)
    sustained_hybrid, _ = forestry_case(30, True, land_expectation)
    assert normal == sum(area * forest_value(age, land_expectation) for age, area in STANDS)
    assert events == 1070 and pv(142_000 * 7, 1) == normal - shock
    assert hybrid > normal and shock_hybrid > shock
    assert sustained_hybrid - sustained == -sum(pv(OPTION_FEE, t) for t in range(1, YEARS + 1))
    print(f"option_increment_normal={float(hybrid-normal):.2f} "
          f"option_increment_y1_shock={float(shock_hybrid-shock):.2f} "
          f"option_increment_30y_shock={float(sustained_hybrid-sustained):.2f} base_identity=exact")
    try:
        dispatch((142_000, 87_500, 192_500), True, True, alternate_available=False)
    except ValueError as error:
        print(f"no alternate: {error}")
    else:
        raise AssertionError("missing alternate should make the schedule infeasible")
    saw_t = Q(200_000_000, 180)
    osb_t = Q(585_000) * Q(13, 10)
    pulp_t = Q(600_000) * Q(45, 10)
    print(f"mill examples saw_t={float(saw_t):.2f} saw_ebitda={110-50-18-8-10-6-6}m "
          f"osb_t={float(osb_t):.0f} osb_ebitda={float(Q(1638-1439, 10)):.1f}m "
          f"pulp_t={float(pulp_t):.0f} pulp_ebitda={(750-560)*600_000/1e6:.0f}m")


def scipy_oracle():
    # Optional existing external oracle. This does not execute the Rust solvers.
    import scipy
    from scipy.optimize import Bounds, LinearConstraint, linprog, milp

    triangle = [[1, 1, 0], [1, 0, 1], [0, 1, 1]]
    fixtures = [
        ("triangle", [100, 100, 100], triangle, [1, 1, 1], 150, 100),
        ("triangle_with_clique", [100, 100, 100], triangle + [[1, 1, 1]], [1, 1, 1, 1], 100, 100),
        ("two_period_greenup", [100, 80, 105, 60],
         [[1, 1, 0, 0], [0, 0, 1, 1], [1, 0, 1, 0], [1, 0, 0, 1],
          [0, 1, 1, 0], [0, 1, 0, 1]], [1] * 6, 172.5, 105),
    ]
    for name, values, rows, upper, lp_expected, integer_expected in fixtures:
        n = len(values)
        obj = [-value for value in values]
        lp = linprog(obj, A_ub=rows, b_ub=upper, bounds=[(0, 1)] * n, method="highs")
        mip = milp(obj, integrality=[1] * n, bounds=Bounds([0] * n, [1] * n),
                   constraints=LinearConstraint(rows, -float("inf"), upper))
        exact = max(sum(v*x for v, x in zip(values, bits))
                    for bits in product((0, 1), repeat=n)
                    if all(sum(a*x for a, x in zip(row, bits)) <= cap
                           for row, cap in zip(rows, upper)))
        assert lp.success and mip.success
        assert abs(lp.fun + lp_expected) < 1e-8 and abs(mip.fun + exact) < 1e-8
        assert exact == integer_expected
        print(f"scipy={scipy.__version__} fixture={name} lp={-lp.fun} mip={-mip.fun} enum={exact}")


if __name__ == "__main__":
    if sys.argv[1:] == ["--scipy-oracle"]:
        scipy_oracle()
    elif sys.argv[1:]:
        raise SystemExit("usage: B4_economics_probe.py [--scipy-oracle]")
    else:
        main()
