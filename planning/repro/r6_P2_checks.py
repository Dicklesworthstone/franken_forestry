#!/usr/bin/env python3
"""Independent standard-library checks of the R6 P2 counterexamples and replacement fixtures."""

from fractions import Fraction as Q
import hashlib
from itertools import permutations, product
import json
import math
import random
import sys


def require(condition, message):
    if not condition:
        raise ValueError(message)


def legacy_wealth(values, target):
    wealth, total, squares = 1.0, 0.0, 0.0
    for count, value in enumerate(values, start=1):
        mean = (total + target) / count
        variance = max((squares + target**2) / count - mean**2, 1e-4)
        bet = min(max((mean - target) / variance, 0), 0.5 / max(target, 1 - target))
        wealth *= 1 + bet * (value - target)
        total += value
        squares += value**2
    return wealth


def insertion_ranks(order):
    return tuple(sum(previous < value for previous in order[:i]) + 1 for i, value in enumerate(order))


def check_m01():
    rank = 0.5 / 101
    for value in (rank, 1 - rank):
        path = [(legacy_wealth([value] * n, 0.6) + legacy_wealth([1 - value] * n, 0.6)) / 2
                for n in range(1, 21)]
        require(max(path[:-1]) < 100 <= path[-1], "M01 legacy crossing")
        require(math.isclose(path[-1], 111.98989219670906, rel_tol=1e-13), "M01 legacy wealth")

    # Initial labels distinguish equal values only for this exhaustive permutation oracle.
    multiset = [(0, 0), (0, 1), (1, 0), (2, 0)]
    ranks = {insertion_ranks(order) for order in permutations(multiset)}
    require(ranks == set(product(*(range(1, n + 1) for n in range(1, 5)))), "M01 rank factorization")
    rng = random.Random(650)
    rank_rng = random.Random(651)
    nulls = (lambda: 0, lambda: rng.randrange(2), lambda: round(rng.gauss(0, 1), 1),
             lambda: rng.randrange(5), lambda: 0 if rng.randrange(2) else rng.random())
    counts = []
    for draw in nulls:
        alarms = 0
        for _ in range(400):
            seen = []
            up = down = 1.0
            crossed = False
            for n in range(1, 65):
                value = draw()
                lo = 1 + sum(previous < value for previous in seen)
                hi = 1 + sum(previous <= value for previous in seen)
                u = (rank_rng.randint(lo, hi) - 0.5) / n
                seen.append(value)
                up *= 1 + (u - 0.5)
                down *= 1 - (u - 0.5)
                crossed |= (up + down) / 2 >= 100
            alarms += crossed
        counts.append(alarms)
    require(counts == [0, 0, 0, 2, 2], f"M01 seeded whole-stream alarms {counts}")
    print(f"M01 legacy e={path[-1]:.14f} at 20, whole-stream null replay alarms={counts}/400 each")


def check_m02():
    train = (Q(7, 8), Q(15, 16))
    frozen_mean = (len(train) + Q(1, 2) - sum(train)) / (len(train) + 1)
    integrated = sum((hi - lo) * (i + Q(1, 2)) / 3
                     for i, (lo, hi) in enumerate(zip((Q(0), *train), (*train, Q(1)))))
    require(frozen_mean == integrated == Q(11, 48), "M02 valid atypical reference")
    shared_factors = [(0, 0), (2, 2)]
    require(sum(a * b for a, b in shared_factors) / 2 == 2, "M02 shared shock")
    require(sorted(a for a, _ in shared_factors) == sorted(b for _, b in shared_factors), "M02 marginals")
    common_pits = [(Q(1, 4), Q(1, 4)), (Q(3, 4), Q(3, 4))]
    require(sum(second for _, second in common_pits) / 2 == Q(1, 2), "M02 PIT marginal mean")
    require([second for first, second in common_pits if first > Q(1, 2)] == [Q(3, 4)], "M02 PIT conditional mean")
    require(insertion_ranks([0, 1, 2, 3]) == (1, 2, 3, 4), "M02 adaptive increasing residuals")
    print(f"M02 frozen-reference conditional mean={frozen_mean}; shared-shock product mean=2")


def check_m10():
    # Model durable head publication independently of a real filesystem or storage fault injector.
    old_head, new_head = 1, 2
    paths = {"head": old_head, "writer.lock": 3}
    held_head, held_lock = paths["head"], paths["writer.lock"]
    paths["head"] = new_head
    require(paths["head"] != held_head, "M10 second writer acquires broken head lock")
    require(paths["writer.lock"] == held_lock, "M10 second writer cannot acquire stable lock")
    current = (2, 1, b"B")
    staged = (1, 0, b"A")
    require(staged != current and current[0] > staged[0], "M10 takeover rejects old expected head")
    head = None
    wins = 0
    for expected in (None, None):
        if expected == head:
            head = (1, 0, b"")
            wins += 1
    require(wins == 1, "M10 competing genesis")

    steps = ("cas_data", "cas_dir", "segment_data", "segment_dir", "temp_head", "rename", "head_dir", "ack")
    for cut in range(len(steps) + 1):
        completed = steps[:cut]
        restart = {old_head}
        if "rename" in completed:
            restart.add(new_head)
        if "head_dir" in completed:
            restart = {new_head}
        if new_head in restart:
            require({"cas_dir", "segment_dir", "temp_head"} <= set(completed), "M10 published reachability")
        if "ack" in completed:
            require(restart == {new_head}, "M10 ack survives")
    broken_ack_prefix = steps[:steps.index("head_dir")]
    require("rename" in broken_ack_prefix and "head_dir" not in broken_ack_prefix,
            "M10 a rename-only acknowledgement permits rollback")
    print("M10 staged epoch rejected; one genesis winner; durable publication cut matrix")


def check_a11():
    manifest = {"frames", "cas", "sources", "readers", "revocations", "outbox", "reservations", "alpha"}
    restored = manifest - {"cas"}
    require(not manifest <= restored, "A11 witness cannot fill missing CAS")
    backup = {"occurrence": "pending", "signing-epoch": "active", "spent": Q(1, 40)}
    later = {"occurrence": "applied", "signing-epoch": "revoked", "spent": Q(1, 30)}
    recovered = backup | later
    require(recovered["occurrence"] == "applied", "A11 committed occurrence must never resend")
    require(recovered["signing-epoch"] == "revoked", "A11 revocation survives")
    require(recovered["spent"] > backup["spent"], "A11 consumed budget survives")
    print("A11 stale-backup fixture preserves occurrence, revocation and expenditure")


def check_m17():
    mean_variance = Q(10**2, 100)
    future_error_variance = mean_variance + 10**2
    require((mean_variance, future_error_variance) == (1, 101), "M17 distinct interval targets")
    target_accepts = {"future": {"prediction"}, "mean": {"confidence"}, "identified": {"partial"}}
    require("confidence" not in target_accepts["future"], "M17 reject wrong interval target")
    print("M17 mean-error vs future-error variance: 1 vs 101 in the normal fixture")


def check_m18():
    transform = lambda w: w / (1 - w)
    image = (transform(Q(9, 20)), transform(Q(11, 20)))
    require(image == (Q(9, 11), Q(11, 9)), "M18 wet-to-dry interval")
    require((image[1] - 1) / transform(Q(1, 20)) == Q(38, 9), "M18 old underestimate")
    require((9**2 - 100, 11**2 - 100) == (-19, 21), "M18 admitted nonlinear table")
    require((3 * 9 + 7, 3 * 11 + 7) == (34, 40), "M18 affine image")
    require(3**2 + 4**2 - 2 * 3 * 4 == 1, "M18 shared error difference variance")
    require(3**2 + 4**2 + 2 * 3 * 4 == 49, "M18 anticorrelated errors")
    q = Q(1, 10)
    require(2 * q * (1 - q) == Q(9, 50), "M18 skewed two-source false conflict")
    upper_tail = math.erfc(1.959963984540054 * 70 / 50 / math.sqrt(2))
    require(math.isclose(upper_tail, 0.00607049, abs_tol=5e-9), f"M18 legacy normal tail {upper_tail}")
    print(f"M18 moisture image={image}; legacy Gaussian summed-width tail={upper_tail:.8f}")


def check_m03():
    def fits(mean, n, lo, hi):
        radius = math.sqrt(math.log(2 * 2 / 0.05) / (2 * n))
        return lo <= mean - radius and mean + radius <= hi

    require(not fits(Q(27, 34), 34, 0.75, 0.85), "M03 no equivalence from 34 quiet blocks")
    require(fits(0.8, 1000, 0.75, 0.85), "M03 stable and sufficiently precise")
    require(not fits(0.65, 1000, 0.75, 0.85), "M03 undercoverage")
    require(not fits(0.95, 1000, 0.75, 0.85), "M03 overcoverage")
    require(not fits(0.7, 1000, 0.75, 0.85) and not fits(0.9, 1000, 0.75, 0.85), "M03 subgroup")
    require(not fits(0.9, 1000, 0.4, 0.6), "M03 over-wide at nominal coverage")
    print("M03 tolerance-region fixtures distinguish quiet, calibrated, under-, over- and subgroup coverage")


def check_m05():
    second_type = Q(99, 100) * 1 - Q(1, 100) * 1000
    raw = (1 + second_type) / 2
    normalized = (1 + second_type / 1000) / 2
    require(raw == Q(-801, 200) and normalized == Q(99099, 200000), "M05 opposite estimand signs")
    require((1 + 1) / 2 > 0 > raw, "M05 positive observed raw sample does not fix inference")
    print(f"M05 expected raw={float(raw):.3f}, normalized={float(normalized):.6f}")


def check_m11():
    years = (29, 30, 35, 60, 100)
    powers = [(Q(20, 21) ** year).denominator.bit_length() for year in years]
    require(powers == [128, 132, 154, 264, 440] and 21**29 > 2**127 - 1, "M11 denominator sizes")
    cents = [round(100_000 * Q(20, 21)**year) for year in years[1:]]
    require(cents == [23138, 18129, 5354, 760], "M11 long horizon amounts")
    half_year_squared = 100_000**2 * Q(20, 21)
    require((97590 - Q(1, 2))**2 < half_year_squared < (97590 + Q(1, 2))**2,
            "M11 exact fractional-year rounding bracket")
    eps = Q(1, 2**200)
    require([round(Q(5, 2) + val) for val in (-eps, 0, eps)] == [2, 2, 3], "M11 positive tie")
    require([round(Q(-5, 2) + val) for val in (-eps, 0, eps)] == [-3, -2, -2], "M11 negative tie")
    require((2**4096 + 1).bit_length() > 128 * 32, "M11 denominator must refuse before allocation")
    print(f"M11 denominator bits={powers}, cents={cents}, half-year cents=97590")


def check_m07():
    paired_observed = [(9, 7), (12, 8)]
    effect = sum(treated - control for treated, control in paired_observed) / len(paired_observed)
    require(effect == 3, "M07 paired population contrast")
    # The same treated observation is compatible with either individual potential control outcome.
    require({9 - control for control in (6, 9)} == {0, 3}, "M07 individual effects unidentified")
    print("M07 randomized block estimate=3; individual effects remain unidentified")


def check_fs07():
    def negative(prior, detection, false_positive=Q(0)):
        present = prior * (1 - detection)
        absent = (1 - prior) * (1 - false_positive)
        return present / (present + absent)

    prior = Q(1, 2)
    weak = negative(prior, Q(2, 5))
    require(weak == Q(3, 8), "FS-07 weak negative updates")
    require(negative(weak, Q(2, 5)) == Q(9, 34), "FS-07 independent repeat differs from shared effort")
    require(negative(prior, Q(2, 5), Q(1, 10)) == Q(2, 5), "FS-07 false positives")
    require(negative(prior, Q(49, 100)) > negative(prior, Q(1, 2)) > negative(prior, Q(51, 100)),
            "FS-07 continuity across clearance threshold")
    historical = negative(Q(3, 10), Q(4, 5))
    later = historical + (1 - historical) * Q(1, 5)
    require(historical == Q(3, 38) and later == Q(5, 19), "FS-07 colonization case")
    require(historical * Q(4, 5) + (1 - historical) * Q(1, 5) == Q(47, 190), "FS-07 extinction case")
    print(f"FS-07 weak posterior={weak}; survey-time={historical}; next time={later}")


def check_m12():
    metres_per_inch = Q(254, 10_000)
    require(144 * metres_per_inch**3 == Q("0.002359737216"), "M12 exact board-foot volume")
    require((Q(3, 2) * Q(7, 2)) / (2 * 4) == Q(21, 32), "M12 actual vs nominal cross section")
    print("M12 exact actual board foot is 0.002359737216 cubic metres")


def check_m13():
    def digest(spec):
        return hashlib.sha256(json.dumps(spec, sort_keys=True).encode()).digest()

    procedure = {"model": "frozen-model", "prompt": "v1", "tools": "fixed", "fit": "none", "data": "mirror"}
    evidence = [(session, digest(procedure)) for session in range(10)]
    require(len({s for s, _ in evidence}) == 10 and len({d for _, d in evidence}) == 1, "M13 pooling key")
    require(digest(procedure | {"prompt": "v2"}) != evidence[-1][1], "M13 changed procedure resets eligibility")
    print("M13 ten execution sessions, one procedure; changed prompt changes evidence segment")


def check_m14():
    old_format, current_format = 1, 5
    require(old_format < current_format - 1 and old_format in {1, 5}, "M14 archived decoder needed")
    old_record = b"canonical v1 data"
    identity = hashlib.sha256(old_record).digest()
    archives = [{identity: "payload-key"}, {identity: "payload-key"}]
    accessible_keys = {"payload-key"}
    require(all(store[identity] in accessible_keys for store in archives), "M14 readable before erasure")
    accessible_keys.clear()
    require(all(store[identity] not in accessible_keys for store in archives), "M14 erased across backup copies")
    require(identity in archives[0], "M14 retained identity can record why replay is unavailable")
    print("M14 archived v1 replay needs its pinned reader and authorized payload key")


def check_m16():
    require((abs(12 - 12), abs(12 - 9)) == (0, 3), "M16 Dirac CRPS")
    require([(p - y) ** 2 for p, y in [(0, 0), (1, 1), (0, 1), (1, 0)]] == [0, 0, 1, 1], "M16 Brier")
    print("M16 proper scores penalize wrong point masses and endpoint event probabilities")


def check_m19():
    uint32_max = 2**32 - 1
    ms, us = Q(86_400_000, uint32_max), Q(86_400_000_000, uint32_max)
    require(math.isclose(float(ms), 0.0201165676, abs_tol=1e-10) and 20 < us < 21, "M19 day fractions")
    require(Q(44, 12) == Q(11, 3) != Q("44.0095") / Q("12.011"), "M19 convention vs atomic weights")
    nodes = [k / 20 for k in range(-140, 141)]
    weights = [math.exp(-z * z / 2) * (1 if i in (0, 280) else 2 + 2 * (i % 2))
               for i, z in enumerate(nodes)]
    total = math.fsum(weights)
    for sigma, half_life in ((0.1, 6), (0.2, 3), (0.3, 1.5)):
        scale = sigma * math.sqrt(1 - 0.5 ** (2 / half_life))
        normalizer = math.fsum(w * math.exp(scale * z) for z, w in zip(nodes, weights)) / total
        shifted = math.fsum(w * math.exp(scale * z) / normalizer for z, w in zip(nodes, weights)) / total
        require(normalizer > 1 and math.isclose(shifted, 1, abs_tol=1e-14), "M19 KA-12 price-level martingale")
    print(f"M19 day denominator/u32 max: ms={float(ms):.10f}, µs={float(us):.7f}")


def check_a14():
    levels = (-10, 10)
    require({(12 + u) - (10 + u) for u in levels} == {2}, "A14 shared latent term cancels")
    require(min((12 + u) - (10 + v) for u, v in product(levels, repeat=2)) == -18, "A14 independent terms")
    contrast = lambda u, v: 3 - 2 * u - 2 * v
    require(contrast(1, 0) == contrast(0, 1) == 1 and contrast(1, 1) == -1, "A14 joint reversal")
    print("A14 exact cancellation of shared term; independent and jointly adverse terms can flip choice")


if __name__ == "__main__":
    try:
        for check in (check_m01, check_m02, check_m10, check_a11, check_m17, check_m18,
                      check_m03, check_m05, check_m11, check_m07, check_fs07, check_m12, check_m13,
                      check_m14, check_m16, check_m19, check_a14):
            check()
    except ValueError as error:
        print(f"drift=1 {error}", file=sys.stderr)
        sys.exit(8)
    print("drift=0")
