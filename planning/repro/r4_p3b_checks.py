#!/usr/bin/env python3
"""Independent R4 P3B arithmetic. Run with python3 -I; standard library only."""

from collections import Counter
from fractions import Fraction as F
from itertools import accumulate, product
from math import ceil, comb, erfc, exp, inf, log, sqrt
from random import Random

checks = []


def check(name, actual, expected):
    checks.append(actual == expected)
    print(f"{name}: {actual} [{'PASS' if checks[-1] else f'DRIFT expected {expected}'}]")


def display(number, places=2):
    """Round an exact result once, half to even."""
    scale = 10**places
    return round(number * scale) / scale


def fs1():
    """Roll stands forward by year, then independently price each opening age."""
    rotation, thin_age, horizon = 28, 15, 30
    acreage = Counter(i % rotation for i in range(1000))
    acreage = {age: stands * 100 for age, stands in acreage.items()}
    check("FS-1 age buckets", (sum(acreage.values()), Counter(acreage.values())),
          (100_000, {3600: 20, 3500: 8}))
    price, yield_at_cut = (8, 18, 28), (20, 25, 55)
    final = sum(qty * p for qty, p in zip(yield_at_cut, price))
    check("FS-1 final stumpage per acre", final, 2150)
    thin = 20 * price[0]
    replant, carry = 300, 35
    real = F(21, 20)
    inflation = F(51, 50)
    nominal = real * inflation
    check("FS-1 matched nominal rate", nominal - 1, F(71, 1000))
    bare = (thin / real**thin_age + final / real**rotation - replant
            - sum(carry / real**t for t in range(1, rotation + 1))) / (1 - 1 / real**rotation)
    check("FS-1 bare LEV before replant", display(bare), -263.15)

    def stand_value(age):
        cut_in = rotation - age
        thin_pv = thin / real**(thin_age - age) if age < thin_age else 0
        return (thin_pv + (final + bare) / real**cut_in
                - sum(carry / real**t for t in range(1, cut_in + 1)))

    def forest_value(ages):
        return sum(area * stand_value(age) for age, area in ages.items())

    opening = forest_value(acreage)
    pac, hybrid = [], []
    for year in range(1, horizon + 1):
        cut, thinned = acreage[rotation - 1], acreage[thin_age - 1]
        volume = [qty * cut for qty in yield_at_cut]
        volume[0] += 20 * thinned
        stumpage = sum(qty * p for qty, p in zip(volume, price))
        pac.append(stumpage - replant * cut - carry * sum(acreage.values()))
        uplift = [bid - expense - base for bid, expense, base in zip((28, 41, 49), (18, 20, 20), price)]
        remaining, contribution, operating_cost = 125_000, 0, 0
        for grade in sorted(range(len(volume)), key=uplift.__getitem__, reverse=True):
            served = min(volume[grade], remaining)
            remaining -= served
            contribution += served * uplift[grade]
            operating_cost += served * (18, 20, 20)[grade]
        hybrid.append(pac[-1] + contribution - 60_000)
        if year == 1:
            cost_plus = F(operating_cost, 10)
            check("FS-1 first-year volumes and cash", (volume, pac[-1], hybrid[-1]),
                  ([142_000, 87_500, 192_500], 3_551_000, 3_828_500))
            check("FS-1 cost-plus (base, fee, remaining increment)",
                  (operating_cost, cost_plus, hybrid[-1] - pac[-1] - cost_plus),
                  (2_425_000, 242_500, 35_000))
        acreage = {(age + 1) % rotation: area for age, area in acreage.items()}

    terminal = forest_value(acreage)
    terminal_pv = terminal / real**horizon
    check("FS-1 year-30 mark and discounted mark dollars",
          (display(terminal), display(terminal_pv)), (73_255_938.71, 16_949_772.20))
    for title, cash, expected in (
        ("PAC", pac, (56_098_290.13, 73_048_062.32, 730.48, -126.952, 73.048)),
        ("hybrid", hybrid, (60_385_232.57, 77_335_004.77, 773.35, -122.665, 77.335)),
    ):
        stream = [*cash]
        stream[-1] += terminal
        real_pv = sum(amount / real**t for t, amount in enumerate(stream, 1))
        nominal_pv = sum(amount * inflation**t / nominal**t for t, amount in enumerate(stream, 1))
        check(f"FS-1 {title} exact real = nominal", real_pv == nominal_pv, True)
        check(f"FS-1 {title} operating, total, per acre, NPV $m, PV $m",
              (display(real_pv - terminal_pv), display(real_pv), display(real_pv / 100_000),
               display((real_pv - 200_000_000) / 1_000_000, 3), display(real_pv / 1_000_000, 3)),
              expected)
        if title == "PAC":
            check("FS-1 PAC exact opening age-state identity", real_pv == opening, True)


def timing():
    rate, carry, bare, level, pull = F(21, 20), F(35), F(-5263, 20), F(43, 2), F(3, 10)

    def cut(price, continuation):
        return 100 * price + continuation

    def wait(price, continuation, shift, annual_carry):
        conditional_price = level + shift * (price - level)
        return (104 * conditional_price + continuation - annual_carry) / rate

    low, high = map(F, (18, 25))
    wait_low = wait(low, bare, pull, carry)
    wait_high = wait(high, bare, pull, carry)
    cut_low, cut_high = (cut(p, bare) for p in (low, high))
    martingale = wait(low, bare, 1, carry)
    gain = wait_low - cut_low
    slope = ((cut_high - wait_high) - (cut_low - wait_low)) / (high - low)
    flip = low + gain / slope
    check("one-step exact cash", (cut_low, wait_low, martingale, cut_high, wait_high, flip),
          (F(30737, 20), F(12191, 7), F(31477, 21), F(44737, 20), F(13647, 7), F(205781, 9840)))
    check("one-step rounded cash", tuple(display(x) for x in (wait_low, martingale, wait_high, flip, gain)),
          (1741.57, 1498.90, 1949.57, 20.91, 204.72))
    check("carry timing seam", carry - carry / rate, F(5, 3))
    check("proper annual carry cancels", gain == wait(low, bare + carry / (rate - 1), pull, 0)
          - cut(low, bare + carry / (rate - 1)), True)


def normal_cdf(x):
    return erfc(-x / sqrt(2)) / 2


def value_grid(half_life, bare_shift=0.0, widen=0.0):
    """Edge enclosure with exact lognormal mass/moment formulas and affine tail bounds.

    widen moves every cut and wait bound outward by that many $/ac at every age, and bare_shift moves the bare-land
    value; both default to 0, which leaves the fixture unchanged (B3D-WP-06a-113 margin check)."""
    level, sigma, rate, bare, carry = 21.5, .20, 1.05, -366.47 + bare_shift, 35
    pull = 2 ** (-1 / half_life)
    stationary_sd = sigma * sqrt(half_life / (2 * log(2)))
    innovation_sd = stationary_sd * sqrt(1 - pull**2)
    prices = [level * exp((i - 32) * stationary_sd / 8) for i in range(65)]
    low_edges, high_edges = [0, *prices], [*prices, inf]
    log_prices = [log(p) for p in prices]
    terminal_age = 30

    def cut_slope(age):
        return (2150 + 125 * (age - 28) - 6 * (age - 28)**2) / level

    def transition(price):
        if price == 0:
            return [1.0] + [0.0] * 65, 0.0
        log_mean = log(level) + pull * log(price / level)
        cdf = [0.0, *(normal_cdf((edge - log_mean) / innovation_sd) for edge in log_prices), 1.0]
        interior = [right - left for left, right in zip(cdf, cdf[1:])]
        upper_moment = (exp(log_mean + innovation_sd**2 / 2)
                        * normal_cdf((log_mean + innovation_sd**2 - log_prices[-1]) / innovation_sd))
        return interior, upper_moment

    def wait(price, values, envelope=None):
        probs, upper_moment = transition(price)
        if envelope is None:
            expected = sum(value * mass for value, mass in zip(values, probs))
        else:
            slope, intercept = envelope
            expected = sum(value * mass for value, mass in zip(values, probs[:-1]))
            expected += slope * upper_moment + intercept * probs[-1]
        return (expected - carry) / rate

    slope, intercept = cut_slope(terminal_age), bare
    lo_values = [slope * p + intercept for p in low_edges]
    hi_values = [slope * p + intercept for p in prices]
    unresolved, old_false, min_margin = {}, False, inf
    for age in range(terminal_age - 1, 24, -1):
        cut_lo = [cut_slope(age) * p + bare - widen for p in low_edges]
        cut_hi = [cut_slope(age) * p + bare + widen for p in prices]
        wait_lo = [wait(p, lo_values) - widen for p in low_edges]
        wait_hi = [wait(p, hi_values, (slope, intercept)) + widen for p in prices]
        unresolved[age] = [j for j in range(1, 65)
                           if cut_lo[j] < wait_hi[j] and wait_lo[j] < cut_hi[j]]
        min_margin = min([min_margin] + [max(cut_lo[j] - wait_hi[j], wait_lo[j] - cut_hi[j])
                                         for j in range(1, 65) if j not in unresolved[age]])
        if age == 29:
            def cut_minus_wait(price):
                mean = level * (price / level)**pull * exp(innovation_sd**2 / 2)
                return cut_slope(age) * price + bare - (slope * mean + intercept - carry) / rate
            lower, upper = prices[0], prices[-1]
            for _ in range(60):
                mid = (lower + upper) / 2
                if cut_minus_wait(mid) > 0:
                    upper = mid
                else:
                    lower = mid
            cutoff = (lower + upper) / 2
            bin_at_cutoff = next(j for j in range(1, 65) if prices[j - 1] < cutoff < prices[j])
            old_false = (cut_lo[bin_at_cutoff] < wait_lo[bin_at_cutoff]
                         and cut_hi[bin_at_cutoff] < wait_hi[bin_at_cutoff])
        lo_values = [max(c, w) for c, w in zip(cut_lo, wait_lo)]
        hi_values = [max(c, w) for c, w in zip(cut_hi, wait_hi)]
        if not all(lo <= hi for lo, hi in zip(lo_values, hi_values)):
            raise ArithmeticError(f"reversed enclosure at age {age}")
        # The tangent to E[P'|p] at p_max is a global upper bound by concavity (0 < pull < 1).
        max_price = prices[-1]
        mean_at_edge = level * (max_price / level)**pull * exp(innovation_sd**2 / 2)
        wait_slope = slope * mean_at_edge * pull / (max_price * rate)
        wait_intercept = (slope * mean_at_edge * (1 - pull) + intercept - carry) / rate
        slope, intercept = max(cut_slope(age), wait_slope), max(bare, wait_intercept)
    return unresolved, cutoff, bin_at_cutoff, old_false, min_margin


def forecast_examples():
    """Recompute the upstream P2 Monte Carlo examples with its pinned sampling denominators."""
    span = 5
    for mode, rho, seed, trials, limit, expected in (
        ("clip", 0, 7053, 4000, 4000, 540),
        ("refuse", 0, 9053, 4000, 4000, 546),
        ("refuse", .0068, 60226, 6000, 1200, 570),
    ):
        rng = Random(seed)
        crossings = []
        for _ in range(trials):
            total, squares, wealth = 0.0, 0.0, 1.0
            for seen in range(limit // 2):
                if seen % 36 == 0:
                    center = .2 + rng.gauss(0, 1) * sqrt(rho) if rho else .2
                observations = tuple(rng.gauss(center, sqrt(1 - rho)) for _ in range(2))
                if mode == "refuse" and any(abs(d) > span for d in observations):
                    break
                x = .5 + sum(min(span, max(-span, d)) for d in observations) / (4 * span)
                mean = (total + .5) / (seen + 1)
                variance = max(.0001, (squares + .25) / (seen + 1) - mean**2)
                stake = max(0, min(1, (mean - .5) / variance))
                wealth *= 1 + stake * (x - .5)
                if wealth >= 40:
                    crossings.append(2 * (seen + 1))
                    break
                total += x
                squares += x*x
        rank = ceil(.8 * trials) - 1
        n80 = sorted(crossings)[rank] if len(crossings) > rank else None
        check(f"P2 two-sale {mode} planning n80 at rho={rho}", n80, expected)


def market_gates():
    lam, alpha = F(9, 5), F(1, 20)
    mismatch, match = (1 + lam * (x - F(1, 2)) for x in (1, 0))
    check("fixed lambda mismatch/match factors", (mismatch, match), (F(19, 10), F(1, 10)))
    for k, count, boundaries in ((1, 5, (13.03, 24.76)), (5, 8, (89.39, 169.84))):
        threshold = k / alpha
        first = next(n for n in range(1, 20) if mismatch**n >= threshold)
        check(f"GATE-MKT-03 K={k} crossing", (first, display(mismatch**(first-1)), display(mismatch**first)),
              (count, *boundaries))
    check("five blind signs (%)", 100 * F(1, 2)**5, F(25, 8))
    forecast_examples()


def clearing():
    def cross(intercept, slope, shift):
        volume = (40 - shift - intercept) / (F(1, 5) + slope)
        return volume, intercept + slope * volume

    low, high = (10, F(1, 10)), (19, F(1, 100))
    check("unshifted crossings", (cross(*low, 0), cross(*high, 0)), ((100, 20), (100, 20)))
    a, b = cross(*low, 4), cross(*high, 4)
    check("shifted crossings", (a, b, b[1] - a[1]), ((F(260, 3), F(56, 3)), (F(1700, 21), F(416, 21)), F(8, 7)))
    check("round to qty thousandths and USD cents", tuple((display(q, 3), display(p)) for q, p in (a, b)),
          ((86.667, 18.67), (80.952, 19.81)))
    bids = sorted(((base - slope * F(2*i+1, 2), node, i)
                   for node, (base, slope) in enumerate(((40, F(1, 5)), (25, F(1, 10))))
                   for i in range(250)), reverse=True)
    accepted = [row for i, row in enumerate(bids) if row[0] > 10 + F(2*i+1, 20)]
    nodes = Counter(row[1] for row in accepted)
    node_one = sorted(bid for bid, node, _ in bids if node == 0)
    bounds = (node_one[-nodes[0]-1], node_one[-nodes[0]])
    check("network block clearing", (nodes, bounds), ({0: 90, 1: 30}, (F(219, 10), F(221, 10))))
    check("zero-trade bypass", sum(bid > 100 for bid, _, _ in bids), 0)
    check("HHI fixture", (10_000, 10_000 * 2 * F(1, 2)**2), (10_000, 5000))


def capital_and_cards():
    def enumerate_bundles(candidates, budget):
        feasible = []
        for taken in product((0, 1), repeat=len(candidates)):
            cost = sum(use * c for use, (c, _) in zip(taken, candidates))
            value = sum(use * v for use, (_, v) in zip(taken, candidates))
            if cost <= budget:
                feasible.append((value, taken))
        return max(feasible)

    optimum = enumerate_bundles([(8, 10), (-4, -2)], 5)
    check("sale funds linked acquisition (shortfall, available, optimum)", (8-5, 4, optimum), (3, 4, (8, (1, 1))))
    items = [(4, F(5)), (3, F(39, 10)), (2, F(12, 5))]
    v5, v6 = (enumerate_bundles(items, b)[0] for b in (5, 6))
    check("capital discrete increment and LP dual", (v5, v6, v6 - v5, items[0][1] / items[0][0]),
          (F(63, 10), F(74, 10), F(11, 10), F(5, 4)))

    weights, a, b = (F(3, 4), F(1, 4)), (0, 8), (1, 5)

    def lower_integral(values, probability):
        value, start = F(0), F(0)
        for outcome, weight in sorted(zip(values, weights)):
            value += outcome * min(weight, max(F(0), probability - start))
            start += weight
        return value

    comparison = tuple(lower_integral(b, p) - lower_integral(a, p) for p in accumulate(weights))
    check("weighted SSD differences at breakpoints and unweighted last difference",
          (comparison, sum(b) - sum(a)), ((F(3, 4), 0), -2))
    gates = [sum(comb(36, i) * (1-p)**i * p**(36-i) for i in range(5)) for p in (.95, .80, .75)]
    check("recourse gate design", (36 * 4, tuple(round(x, 3) for x in gates)), (144, (.968, .127, .034)))
    lo, hi = 0, 1
    for _ in range(60):
        p = (lo + hi)/2
        if sum(comb(36, i) * p**i * (1-p)**(36-i) for i in range(5)) > .05:
            lo = p
        else:
            hi = p
    check("recourse CP upper fail percentage", round(100 * (lo+hi)/2, 1), 23.6)


def woodflow():
    check("haul loaded rate and trafficable month", (9*60//150*5*25, 9*60//150*5*25*40), (375, 15_000))
    rate = F(21, 20)
    timber = 441_000
    with_road = timber / rate
    road = tuple(display(with_road - timber/rate**year - cost)
                 for year, cost in ((3, 120_000), (10, 120_000), (10, 150_000)))
    check("road appraisal", (with_road, road), (420_000, (-80952.38, 29264.26, -735.74)))
    paths = ((7, 22), (18, 8), (23, 0))
    check("buck greedy, DP and exact quota primal/dual",
          (sum(max(paths)), max(map(sum, paths)), 29+23, 2*max(29-6, 23)+6), (23, 29, 52, 52))
    check("bisection width ratio and sweep cap", (F(1, 2)**30 < F(1, 10**6), 5 * 30), (True, 150))
    check("registered bidder-count stress grid", [2**exponent for exponent in range(4)], [1, 2, 4, 8])
    check("OPEN-MKT-2 AR7 all-others fixture percentage", F(1411, 100) + F(1064, 100), F(99, 4))
    check("sawmill/report stumpage comparison percentage", display(100 * F(313, 1837), 1), 17.0)


def mills():
    delay = F(10, 11)

    def actions(low_later, low_now):
        running, idle = 60, 58
        next_running = sum(max(state + delay*running, -4 + delay*idle, 5)
                           for state in (12, low_later)) / 2
        next_idle = sum(max(state - 2 + delay*running, -3 + delay*idle, 5)
                        for state in (12, low_later)) / 2
        return low_now + delay*next_running, -4 + delay*next_idle, F(5)

    def flip(move_both):
        def margin(low):
            run, idle, _ = actions(low if move_both else -8, low)
            return run - idle
        x, y = F(-5), F(-4)
        return x - margin(x) * (y-x) / (margin(y)-margin(x))

    check("mill option exact now", actions(-8, -8), (F(5372, 121), F(5801, 121), 5))
    check("mill flip both periods vs now only", (flip(True), flip(False)), (F(-859, 176), F(-49, 11)))
    check("mill report bases (millions or stated units)",
          (100+10-98, 58-56, display(F(2, 58)*100, 1), 585_000*280, 585_000*F(13, 10),
           600_000*(750-560), 600_000*F(9, 2), display(F(200, 180), 3)),
          (12, 2, 3.4, 163_800_000, 760_500, 114_000_000, 2_700_000, 1.111))


def main():
    fs1()
    timing()
    _, cutoff, bin_at_cutoff, old_false, _ = value_grid(.5)
    check("old edge agreement on mixed bin", (round(cutoff, 4), bin_at_cutoff, old_false), (21.4156, 32, True))
    unresolved, cutoff, bin_at_cutoff, _, min_margin = value_grid(2)
    check("64-bin fixture count and age-29 bin set",
          (sum(map(len, unresolved.values())), unresolved[29], round(cutoff, 2), bin_at_cutoff),
          (38, list(range(29, 38)), 21.86, 33))
    # B3D-WP-06a-113: outward widening by $0.01/ac at every age, with bare shifted by 0 and +/-$0.005, keeps the
    # 38-cell count and age 29's bins; the smallest certified margin at the fixture is $0.1075/ac.
    widened = [value_grid(2, shift, .01) for shift in (0.0, .005, -.005)]
    check("38-cell margin: count and age-29 bins under $0.01/ac widening, bare 0/+0.005/-0.005",
          [(sum(map(len, grid[0].values())), grid[0][29]) for grid in widened], [(38, list(range(29, 38)))] * 3)
    check("38-cell margin: smallest certified margin at the fixture ($/ac)", round(min_margin, 4), 0.1075)
    market_gates()
    clearing()
    capital_and_cards()
    woodflow()
    mills()
    failures = checks.count(False)
    print(f"checks={len(checks)} drift={failures}")
    return int(failures > 0)


if __name__ == "__main__":
    raise SystemExit(main())
