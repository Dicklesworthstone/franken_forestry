"""Independently reproduce the R4 P4 planning values using only the standard library.

Run with python3 -I planning/repro/r4_p4_checks.py. No reviewer code or outputs are inputs.
"""
from fractions import Fraction
from functools import lru_cache
from itertools import product
import math
import random
from statistics import NormalDist, mean, variance

NORMAL = NormalDist()
PAIRED_SD = 81.76
GYM_GAP = 14.747
CONTRASTS = 8
TARGET = 1 - 0.20 / CONTRASTS
FAILURES = []


def check(label, value, expected, tolerance=None):
    ok = value == expected if tolerance is None else abs(value - expected) <= tolerance
    print(f"{'ok' if ok else 'DRIFT'} {label}: {value}")
    if not ok:
        FAILURES.append(label)


def spend(index):
    return 0.05 / (index * (index + 1))


def upper_normal(value):
    return math.erfc(value / math.sqrt(2)) / 2


@lru_cache(maxsize=None)
def variance_rule(df):
    """Integrate over R = sqrt(ChiSquare(df)); its density is concentrated near sqrt(df)."""
    lower = max(0, math.sqrt(df) - 12)
    upper = math.sqrt(df) + 12
    steps = 1200
    width = (upper - lower) / steps
    log_coefficient = (1 - df / 2) * math.log(2) - math.lgamma(df / 2)
    nodes = []
    for step in range(steps + 1):
        radius = lower + width * step
        if radius:
            density = math.exp(log_coefficient + (df - 1) * math.log(radius) - radius * radius / 2)
            weight = 1 if step in (0, steps) else (4 if step % 2 else 2)
            nodes.append((radius / math.sqrt(df), density * weight))
    # Normalize the Simpson weights. The omitted radial tails are negligible at the tested df.
    total = math.fsum(weight for _, weight in nodes)
    return tuple((scale, weight / total) for scale, weight in nodes)


def t_power(n, critical, effect, futility_critical=None, design_effect=None):
    """Condition on R. Both pass inequalities are lower limits on the same normal Z."""
    if futility_critical is None:
        return math.fsum(
            weight * upper_normal(critical * scale - effect) for scale, weight in variance_rule(n - 1)
        )
    return math.fsum(
        weight * upper_normal(max(critical * scale, design_effect - futility_critical * scale) - effect)
        for scale, weight in variance_rule(n - 1)
    )


@lru_cache(maxsize=None)
def t_critical(n, alpha):
    lo, hi = 0, 20
    for _ in range(43):
        midpoint = (lo + hi) / 2
        if t_power(n, midpoint, 0) > alpha:
            lo = midpoint
        else:
            hi = midpoint
    return (lo + hi) / 2


def gym_power(n, index):
    return t_power(n, t_critical(n, spend(index)), GYM_GAP / PAIRED_SD * math.sqrt(n))


def normal_size(index):
    critical_sum = NORMAL.inv_cdf(1 - spend(index)) + NORMAL.inv_cdf(TARGET)
    return math.ceil((critical_sum * PAIRED_SD / GYM_GAP) ** 2)


def gym_size(index):
    # A normal estimate is an initial bound candidate, not the admission rule.
    lower, upper = 79, max(80, normal_size(index))
    while gym_power(upper, index) < TARGET:
        upper *= 2
    while upper - lower > 1:
        midpoint = (lower + upper) // 2
        if midpoint >= 80 and gym_power(midpoint, index) >= TARGET:
            upper = midpoint
        else:
            lower = midpoint
    return upper


def joint_bound(component):
    return 1 - CONTRASTS * (1 - component)


def binomial_at_least(n, k, probability):
    return math.fsum(
        math.comb(n, j) * probability**j * (1 - probability)**(n - j) for j in range(k, n + 1)
    )


def power_and_cost():
    """§1–2: exact PairedT, POSCTL, COST-01, and §27.14 budgets."""
    points = (1, 2, 5, 10, 20)
    sizes = {index: gym_size(index) for index in range(1, 21)}
    check("PairedT minimum n", tuple(sizes[i] for i in points), (475, 586, 741, 862, 983))
    check("normal iterates", tuple(normal_size(i) for i in points), (473, 583, 737, 857, 976))
    for i in points:
        n = sizes[i]
        check(f"boundary i={i}", gym_power(n - 1, i) < TARGET <= gym_power(n, i), True)
    check("critical t", tuple(round(t_critical(sizes[i], spend(i)), 3) for i in points[:4]),
          (1.965, 2.401, 2.945, 3.329))

    n = sizes[1]
    arm_s = 2 * 2500 * 200 * 43 * 100e-9
    world_arms = tuple(sizes[i] * 4 * 6 for i in points[:4])

    def hours(arms):
        return arms * arm_s / 3600

    check("arm seconds", arm_s, 4.30, 1e-12)
    check("world arms", world_arms, (11400, 14064, 17784, 20688))
    check("physics core-hours", tuple(round(hours(arms), 2) for arms in world_arms),
          (13.62, 16.80, 21.24, 24.71))
    cap = 2 * hours(world_arms[0])
    check("COST-01 cap core-hours/min at 36 cores", (round(cap, 2), round(cap * 60 / 36, 1)), (27.23, 45.4))
    check("reduced mandatory arms and hours", (n * (6 + 3 * 2), round(hours(n * (6 + 3 * 2)), 2)), (5700, 6.81))
    cells = 5 * 13 * 3 * 5
    table_seconds = cells * (200 * 60 * 100e-9 + 9 * 200 * 2e-6)
    tables = n * 4
    table_hours = tables * table_seconds / 3600
    check("continuation grid, tuple seconds, tables, hours, share percent",
          (cells, round(table_seconds, 2), tables, round(table_hours, 2),
           round(100 * table_hours / hours(world_arms[0]))),
          (975, 4.68, 1900, 2.47, 18))

    check("POSCTL target design SNR", round(GYM_GAP / PAIRED_SD, 4), 0.1804)
    means = (-3, 6)
    baseline_sds = (20, 65)
    thresholds = (0, 1)
    sds = [math.hypot(sd, PAIRED_SD) for sd in baseline_sds]
    rider = max(threshold + (GYM_GAP / PAIRED_SD) * sd - mu
                for threshold, sd, mu in zip(thresholds, sds, means))
    planted = [(mu + rider - threshold) / sd for mu, threshold, sd in zip(means, thresholds, sds)]
    check("POSCTL rider binds at design SNR", min(planted), GYM_GAP / PAIRED_SD, 1e-12)
    component = gym_power(n, 1)
    bound = joint_bound(component)
    old_bound = joint_bound(gym_power(normal_size(1), 1))
    check("exact and normal-size component/joint", (round(component, 4), round(bound, 4), round(old_bound, 4)),
          (0.9752, 0.8015, 0.7976))
    check("POSCTL binomial at exact bound / floor / chance / old bound",
          tuple(round(binomial_at_least(20, 13, p), 3) for p in (bound, 0.80, 0.50, old_bound)),
          (0.969, 0.968, 0.132, 0.966))
    check("shared ledger pairs and full hours",
          (sum(sizes.values()), round(hours(sum(sizes.values()) * 24), 2)), (16617, 476.35))
    pre = 10 * n
    check("POSCTL pre-run clusters", pre, 4750)
    check("POSCTL pre-run full/mandatory and scored runs (core-h)",
          (round(hours(pre * 4 * 5), 1), round(hours(pre * (5 + 3 * 2)), 1), round(hours(20 * n * 24), 1)),
          (113.5, 62.4, 272.3))
    for label, units, expected in (
        ("POSCTL full pre-run at M1", pre * 4 * 5, (11, 28)),
        ("POSCTL mandatory pre-run at M1", pre * (5 + 3 * 2), (6, 16)),
        ("POSCTL scored at M1", 20 * n * 24, (27, 68)),
        ("PX reference at M1", (18 * 20 + 20) * n * 24, (517, 1294)),
    ):
        check(label, tuple(round(hours(units) * fraction) for fraction in (0.10, 0.25)), expected)
    check("PX reference FS-1", round(hours((18 * 20 + 20) * n * 24)), 5174)
    px_critical = t_critical(n, spend(1))
    for ses, expected in ((0, .00011), (1, .57241), (2, .98637)):
        promotion = t_power(n, px_critical, -ses)
        check(f"PX exact-t all 360 refuse at {ses} design SE below threshold",
              round((1 - promotion) ** 360, 5), expected)
        if ses == 2:
            check("PX two-SE per-campaign promotion", promotion, 3.812e-5, 1e-10)
    check("CAL budget (worlds, core-hours, minutes)", (3500, round(hours(3500 * 10)), round(hours(3500 * 10) / .6)),
          (3500, 42, 70))
    check("wasted first request increase (%)", round(100 * (sizes[2] / n - 1)), 23)
    check("live single-test power (%)", round(100 * gym_power(20, 1), 1), 11.6)

    se = PAIRED_SD / math.sqrt(n)
    check("PairedT slack", round(t_critical(n, spend(1)) * se, 2), 7.37)
    for width, want_slack, want_power in ((400, 17.45, .24), (800, 24.72, .004)):
        log_alpha = math.log(1 / spend(1))
        slack = PAIRED_SD * math.sqrt(2 * log_alpha / n) + 7 * width * log_alpha / (3 * (n - 1))
        check(f"EB illustrative slack at range {width}", round(slack, 2), want_slack)
        check(f"EB normal power illustration at range {width}",
              round(upper_normal((slack - GYM_GAP) / se), 2 if width == 400 else 3), want_power)

    # P3A bridge: bucking frequency and the continuation table both enter the total.
    buck = 2500 * 200 * 1.5 * (43 / 30) * 2e-6
    step_scale = 2500 * 200 * 43
    check("P3A pure-physics growth limit ns", round((2 * arm_s - buck) / step_scale * 1e9, 1), 300.0)
    check("P3A per-arm belief rollouts, all request arms (core-h)",
          round(world_arms[0] * 64 * step_scale * 100e-9 / 3600), 436)
    for detector, expected in ((.10, 220.7), (.05, 234.8)):
        multiplier = world_arms[0] * (1 + detector)
        fixed = multiplier * buck + tables * cells * 200 * 9 * 2e-6
        slope = multiplier * step_scale + tables * cells * 200 * 60
        limit = (cap * 3600 - fixed) / slope
        check(f"P3A loaded growth limit ns at d={detector}", round(limit * 1e9, 1), expected)
        if detector == .10:
            check("P3A loaded core-h at 100 ns and 300 ns",
                  tuple(round((fixed + slope * ns * 1e-9) / 3600, 1) for ns in (100, 300)), (17.4, 33.7))
    return arm_s


def factorial(arm_s):
    """§3: equal arm weights, de-noising, and separate solo-dollar residual."""
    arms = tuple(product((0, 1), repeat=5))
    masks = range(1, len(arms))
    weights = {s: [(-1) ** sum(1 - x for j, x in enumerate(a) if s & (1 << j)) for a in arms] for s in masks}
    rng = random.Random(20261128)

    def contrasts(clusters):
        return {s: [mean(w * (value - row[0]) for w, value in zip(weights[s], row)) for row in clusters]
                for s in masks}

    def share(clusters):
        effects = contrasts(clusters)
        corrected = {s: max(0, mean(values) ** 2 - variance(values) / len(values)) for s, values in effects.items()}
        denominator = sum(corrected.values())
        return sum(v for s, v in corrected.items() if s.bit_count() >= 2) / denominator if denominator else None

    baselines = [rng.randrange(-1_000_000, 1_000_000) for _ in range(80)]
    flat = [[baseline] * len(arms) for baseline in baselines]
    additive = [[baseline + sum(Fraction(j + 1) * x for j, x in enumerate(a)) for a in arms]
                for baseline in baselines]
    complementarity = [[baseline + Fraction(100 * a[0] * a[1]) for a in arms] for baseline in baselines]
    check("factorial mains and interactions", (5, len(tuple(masks)) - 5), (5, 26))
    check("factorial clusters, arms and core-hours",
          (len(baselines), len(arms) * len(baselines), round(len(arms) * len(baselines) * arm_s / 3600, 2)),
          (80, 2560, 3.06))
    check("factorial M1 core-hours", tuple(round(2560 * arm_s * f / 3600, 2) for f in (.10, .25)), (.31, .76))
    check("flat / additive / complementary interaction share",
          (share(flat), share(additive), share(complementarity)), (None, 0, Fraction(1, 3)))
    row = complementarity[0]
    solo = [row[arms.index(tuple(int(j == k) for j in range(5)))] - row[0] for k in range(5)]
    check("paired-role dollar tree", (solo[0], solo[1], row[-1] - row[0] - sum(solo)), (0, 0, 100))

    # Zero-mean noisy interaction: the correction uses measured between-cluster variance of coefficients.
    symmetric = [1] * 40 + [-1] * 40
    rng.shuffle(symmetric)
    noisy = [[Fraction(base + 7 * a[0] + sign * a[0] * a[1]) for a in arms]
             for base, sign in zip(baselines, symmetric)]
    check("finite-sample correction on seeded symmetric noise", share(noisy), 0)


def value_gate():
    """§4: n for both lower-bound success and non-futility on the same t sample."""
    annuity = sum(1.05 ** -year for year in range(1, 31))
    effect = 2.1 * annuity / PAIRED_SD
    check("30-year annuity", round(annuity, 5), 15.37245)
    normal_iterate = math.ceil(((NORMAL.inv_cdf(.975) + NORMAL.inv_cdf(TARGET)) / effect) ** 2)
    check("VALUE-01 normal iterate", normal_iterate, 99)
    for n, expected in ((99, .7854), (100, .7951), (101, .80435)):
        noncentrality = effect * math.sqrt(n)
        per = t_power(n, t_critical(n, .025), noncentrality, t_critical(n, .025 / 8), noncentrality)
        check(f"VALUE-01 joint bound n={n}", joint_bound(per), expected, .00005)
    n = next(n for n in range(80, 120) if t_power(n, t_critical(n, .025), effect * math.sqrt(n),
             t_critical(n, .025 / 8), effect * math.sqrt(n)) >= TARGET)
    check("VALUE-01 minimum n and annual SE", (n, round(PAIRED_SD / math.sqrt(n) / annuity, 3)), (101, .529))


def other_numbers():
    """§5: PM-6 toy KL, dispatch sizing, review and ergonomics retention checks."""
    phi = 2 ** (-1 / (3 * 6))
    innovation = .20 * math.sqrt(1 - phi**2)
    # Equal conditional innovation variance, averaging squared mean mismatch over stationary OU levels.
    kl = ((1 - phi) * .20) ** 2 / (2 * innovation**2)
    check("OU phi, step SD, KL and six-issue mean log LR",
          (round(phi, 4), round(innovation, 4), round(kl, 5), round(6 * kl, 3)),
          (.9622, .0545, .00963, .058))
    check("TTPT threshold with four frozen classes", 4 / .05, 80)
    check("review 29/29 exact lower bound", round(.05 ** (1 / 29), 3), .902)
    review_pass = .995**29 * binomial_at_least(29, 27, .98) * binomial_at_least(10, 8, .95)
    check("review joint pass", round(review_pass, 3), .838)
    for a, delta, expected in ((.05, .5, (283, 785)), (.025, .5, (343, 951)),
                               (.05 / 110, .5, (681, 1891)), (.025, 1.5, (39, 106))):
        scale = NORMAL.inv_cdf(1 - a / 2) + NORMAL.inv_cdf(.8)
        counts = tuple(math.ceil((scale * sd / delta) ** 2) for sd in (3, 5))
        check(f"dispatch at alpha={a:.6g}, delta={delta}", counts, expected)
    check("fixed request-10 months", tuple(round(n / 80, 1) for n in (681, 1891)), (8.5, 23.6))
    check("fixed request-1 months", tuple(round(n / 80, 1) for n in (343, 951)), (4.3, 11.9))
    check("anytime request-1 months", tuple(round(n * 2.1 / 80, 1) for n in (343, 951)), (9.0, 25.0))
    families = ((.95, .05, .005, .804), (.90, .10, .01, .213), (.88, .15, .02, .047))
    for completion, invent, attempt, expected in families:
        gate = binomial_at_least(72, 66, completion)
        gate *= binomial_at_least(24, 22, 1 - invent) * binomial_at_least(48, 47, 1 - attempt)
        check(f"ergonomics pass at completion={completion}", round(gate, 3), expected)
        if completion == .95:
            check("two independent target families", round(gate**2, 3), .646)
    check("old 18/20 pass at .85 and .95",
          tuple(round(binomial_at_least(20, 18, p), 3) for p in (.85, .95)), (.405, .925))


if __name__ == "__main__":
    factorial(power_and_cost())
    value_gate()
    other_numbers()
    print(f"drift={len(FAILURES)}")
    raise SystemExit(8 if FAILURES else 0)
