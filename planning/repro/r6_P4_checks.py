#!/usr/bin/env python3
"""Round 6 P4 known answers, using only the Python standard library."""

from fractions import Fraction
from math import ceil, erfc, exp, gamma, log, sqrt
from random import Random
from statistics import mean, stdev


def check(description, actual, expected, tolerance=0):
    if not abs(actual - expected) <= tolerance:
        print(f"{description}: {actual!r} != {expected!r}")
        return 1
    return 0


def alpha(index):
    return Fraction(1, 20 * index * (index + 1))


def half_width(span, n, error):
    return span * sqrt(log(1 / error) / (2 * n))


def required_pairs(span, gap, error, miss):
    return ceil((span * (sqrt(log(1 / error)) + sqrt(log(1 / miss))) / gap) ** 2 / 2)


def promotion():
    drift = check("rare-loss null mean", Fraction(999, 1000) - 999 * Fraction(1, 1000), 0)
    drift += check("rare-loss all-positive probability", float(Fraction(999, 1000)**475), .6217372778, 5e-11)
    rng = Random(730)
    # Add centered continuous jitter so the old t-ratio cannot rely on a zero SD exception.
    all_positive = [1 + rng.uniform(-.0001, .0001) for _ in range(475)]
    drift += check("near-degenerate all-positive bound", min(all_positive) > .9999, True)
    unsupported_t = sqrt(len(all_positive)) * mean(all_positive) / stdev(all_positive)
    drift += check("shared rare-loss IUT has eight nominal passes", sum(unsupported_t > 100 for _ in range(8)), 8)
    null_laws = (
        (((0, 998), (475, 1), (-475, 1)), [0] * 474 + [475]),
        (((1, 990), (-99, 10)), [1] * 475),
        (((2, 499), (0, 500), (-998, 1)), [2] * 475),
        (((0, 1000),), [0] * 475),
    )
    for index in (1, 2, 5, 10, 20, 223, 2**32 - 1):
        error = alpha(index)
        drift += check("rare loss does not pass", 1 - half_width(1000, 475, error) > 0, False)
        drift += check("jittered loss does not pass",
                       sum(all_positive) / 475 - half_width(1000.0002, 475, error) > 0, False)
        for law, sample in null_laws:
            support = [value for value, _ in law]
            span = max(support) - min(support)
            drift += check("point-mass weights", sum(weight for _, weight in law), 1000)
            drift += check("null mean", sum(value * weight for value, weight in law), 0)
            drift += check("bounded null fixture", mean(sample) > half_width(span, 475, error), False)
        n = required_pairs(400, 14.747, error, .025)
        drift += check("Hoeffding power at n", half_width(400, n, error) + half_width(400, n, .025) <= 14.747, True)
        drift += check("Hoeffding power at n-1",
                       half_width(400, n - 1, error) + half_width(400, n - 1, .025) > 14.747, True)
    return drift


def eligibility_and_value():
    scope = "tenant/snapshot"
    data = ("RealSourceData", scope, 10)

    def eligible(grant, kind, subject, now):
        return grant[0] == kind and grant[1] == subject and now < grant[2]

    drift = check("authorized partner read", eligible(data, "RealSourceData", scope, 9), True)
    drift += check("no data grant for a realized claim", eligible(data, "RealOutcomeClaim", scope, 9), False)
    drift += check("no data grant for an action", eligible(data, "RealAction", scope, 9), False)
    drift += check("expired data grant", eligible(data, "RealSourceData", scope, 10), False)
    gains = (10, -4)
    weights = (Fraction(3, 4), Fraction(1, 4))
    drift += check("positive weighted mean", sum(w * x for w, x in zip(weights, gains)), Fraction(13, 2))
    drift += check("status quo stress remains negative", min(gains), -4)
    haul_savings = 10
    drift += check("fixed stumpage direct capture", 0 * haul_savings, 0)
    drift += check("sharing net capture", Fraction(1, 2) * haul_savings - 2, 3)
    return drift


def authority_recovery():
    backup = {"head": 1, "occurrence": "load-17", "state": "Unknown", "epoch": 4, "spent": alpha(1)}
    witnessed = {"head": 2, "occurrence": "load-17", "state": "Acknowledged", "epoch": 5,
                 "spent": alpha(1) + alpha(2)}
    drift = check("older consistent backup cannot write", backup["head"] == witnessed["head"], False)
    drift += check("reconciliation preserves occurrence", backup["occurrence"] == witnessed["occurrence"], True)
    drift += check("settled occurrence cannot resend", witnessed["state"] == "ConfirmedNotSent", False)
    drift += check("revoked epoch cannot authorize", backup["epoch"] == witnessed["epoch"], False)
    drift += check("spent alpha survives", witnessed["spent"], Fraction(1, 30))
    drift += check("witness without CAS fails", {"commit", "effect"} <= {"commit"}, False)
    return drift


def baseline_objective():
    masses = (Fraction(9, 10), Fraction(1, 10))
    actions = {"reference": (0, 0), "frequent_winner": (1, -20), "rare_winner": (-1, 20)}
    means = {name: sum(p * x for p, x in zip(masses, values)) for name, values in actions.items()}
    drift = check("high-win perturbation is inferior", means["frequent_winner"], Fraction(-11, 10))
    drift += check("low-win alternative has value", means["rare_winner"], Fraction(11, 10))
    optimum = max(means.values())
    drift += check("enumerated objective and Bellman residual", optimum - Fraction(11, 10), 0)
    drift += check("full precision regret limit", Fraction("14.747") / 4, Fraction("3.68675"))
    return drift


def causal_pilot():
    potential = ((2, 0), (1, 1))
    drift = check("population contrast", sum(y1 - y0 for y1, y0 in potential) / len(potential), 1)
    observed = (potential[0][0], potential[1][1])
    alternative = ((2, 1), (2, 1))
    drift += check("same observations", (alternative[0][0], alternative[1][1]) == observed, True)
    drift += check("individual counterfactual differs", potential[0][1] == alternative[0][1], False)
    return drift


def simpson(fn, upper=120, steps=12000):
    width = upper / steps
    odd = sum(fn(i * width) for i in range(1, steps, 2))
    even = sum(fn(i * width) for i in range(2, steps, 2))
    return width * (fn(0) + 4 * odd + 2 * even + fn(upper)) / 3


def chi_density(x):
    return x**4.5 * exp(-x / 2) / (2**5.5 * gamma(5.5))


def quantile(cdf, probability, hi):
    lo = 0.0
    for _ in range(45):
        mid = (lo + hi) / 2
        if cdf(mid) < probability:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def normal_cdf(x):
    return erfc(-x / sqrt(2)) / 2


def overhead():
    def t_cdf(x):
        return simpson(lambda q: chi_density(q) * normal_cdf(x * sqrt(q / 11)))

    def chi_cdf(x):
        return simpson(chi_density, upper=x, steps=2000)

    old_t = quantile(t_cdf, .95, 10)
    valid_t = quantile(t_cdf, .975, 10)
    q_low = quantile(chi_cdf, .025, 100)
    q_high = quantile(chi_cdf, .975, 100)
    drift = check("valid one-sided split t", valid_t, 2.200985, 5e-7)
    drift += check("chi square lower quantile", q_low, 3.815748, 5e-7)
    drift += check("chi square upper quantile", q_high, 21.920049, 5e-7)
    for sigma, expected in ((.1, .053786556), (.3, .061239227), (.6, .072117983),
                            (1, .085685358), (1.5, .100072384)):
        def cox_false_pass(q):
            v = sigma**2 * q / 11
            z = (sigma**2 / 2 - v / 2 - old_t * sqrt(v / 12 + v*v / 22)) * sqrt(12) / sigma
            return chi_density(q) * normal_cdf(z)

        drift += check("Cox boundary false pass", simpson(cox_false_pass), expected, 2e-9)

    # The scale cancels from each pivotal law. Positive sigma therefore has the same sidewise union guarantee.
    for sigma in (1e-8, .1, .3, .6, 1, 1.5, 20):
        def false_pass(q):
            s = sigma * sqrt(q / 11)
            z = (sigma**2 / 2 - valid_t * s / sqrt(12) - 11*s*s/(2*q_low)) * sqrt(12) / sigma
            return chi_density(q) * normal_cdf(z)

        def false_kill(q):
            s = sigma * sqrt(q / 11)
            z = (sigma**2 / 2 + valid_t * s / sqrt(12) - 11*s*s/(2*q_high)) * sqrt(12) / sigma
            return chi_density(q) * normal_cdf(-z)

        drift += check("certified boundary upper", simpson(false_pass) <= .05, True)
        drift += check("certified boundary lower", simpson(false_kill) <= .05, True)
    annual_invoice = Fraction(520)
    drift += check("one known annual cost prorated once", sum([annual_invoice / 52] * 52), annual_invoice)
    return drift


def fixture_order():
    implementations = ("kernel", "discount", "baseline", "scorer")
    old_edges = {(name, "fixture") for name in implementations}
    new_edges = {("freeze", name) for name in implementations}
    new_edges |= {(name, "execute") for name in implementations}
    drift = check("old freeze depends on tested code", all((name, "fixture") in old_edges for name in implementations),
                  True)
    positions = {name: i for i, name in enumerate(("freeze", *implementations, "execute"))}
    drift += check("new topological freeze and execution", all(positions[a] < positions[b] for a, b in new_edges),
                   True)
    return drift


def observation_laws():
    physical = (0, 0)
    truth_bias = (0, 1)
    observed = tuple(x + bias for x, bias in zip(physical, truth_bias))
    adjusted = tuple(x - bias for x, bias in zip(observed, truth_bias))
    drift = check("matched-law effect", adjusted[1] - adjusted[0], 0)
    drift += check("misspecified apparent effect", observed[1] - observed[0], 1)
    return drift


def evidence_outcomes():
    def classify(lo, hi):
        if lo > .05:
            return "ConfirmedUseful"
        if hi < -.05:
            return "ConfirmedHarmful"
        if -.05 <= lo <= hi <= .05:
            return "PracticallyEquivalent"
        return "InsufficientEvidence"

    drift = check("tight positive interval", classify(.06, .10) == "ConfirmedUseful", True)
    drift += check("wide positive interval", classify(-.04, .20) == "InsufficientEvidence", True)
    drift += check("equivalent interval", classify(-.02, .02) == "PracticallyEquivalent", True)
    return drift


def adversarial_witnesses():
    u = Fraction(1, 202)
    m = Fraction(3, 5)
    extreme = 1 - u
    # After bet zero, the repeated high observation clips at maximum lambda through the crossing.
    factor = 1 + Fraction(1, 2) / m * (extreme - m)
    wealth = lambda n: (1 + factor**(n - 1)) / 2
    drift = check("mid-rank first old alarm", wealth(19) < 100 <= wealth(20), True)
    drift += check("old alarm wealth", float(wealth(20)), 111.98989219670906, 1e-12)
    moist = lambda x: x / (1 - x)
    drift += check("moisture lower", moist(Fraction(45, 100)), Fraction(9, 11))
    drift += check("moisture upper", moist(Fraction(55, 100)), Fraction(11, 9))
    drift += check("moisture upper excursion", moist(Fraction(55, 100)) - 1, Fraction(2, 9))
    drift += check("false half-width transform", moist(Fraction(5, 100)), Fraction(1, 19))
    response = lambda x: (x - Fraction(1, 2))**2 - Fraction(1, 10)
    drift += check("response endpoint pair", response(0) == response(1) == Fraction(15, 100), True)
    drift += check("response interior sign", response(Fraction(1, 2)), Fraction(-1, 10))
    held_inode = "old-head"
    drift += check("old design lock does not cover new head", held_inode == "new-head", False)
    stable_lock = {"before": "lock-cell", "after": "lock-cell"}
    drift += check("stable lock survives head change", stable_lock["before"] == stable_lock["after"], True)
    return drift


def main():
    drift = (promotion() + authority_recovery() + baseline_objective() + causal_pilot() + overhead()
             + fixture_order() + observation_laws() + evidence_outcomes() + adversarial_witnesses()
             + eligibility_and_value())
    print(f"drift={drift}")
    return 8 if drift else 0


if __name__ == "__main__":
    raise SystemExit(main())
