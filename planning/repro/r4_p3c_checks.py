#!/usr/bin/env python3
"""Independent, stdlib-only Round 4 P3C arithmetic and fixture checks."""

from base64 import urlsafe_b64encode
from calendar import monthrange
from collections import defaultdict
from datetime import date
from fractions import Fraction as F
from hashlib import sha256
from math import ceil, comb, exp, expm1, log, sqrt
from random import Random
import re

DRIFT = []


def check(label, actual, expected):
    if actual != expected:
        DRIFT.append(label)
    print(f"{label} = {actual}" + ("" if actual == expected else f" (expected {expected})"))


def cents(value):
    return F(round(value * 100), 100)


def holding_over_year(acquired, disposed):
    year = acquired.year + 1
    day = min(acquired.day, monthrange(year, acquired.month)[1])
    return disposed > date(year, acquired.month, day)


def distribution(taxable, after_tax_foreclosure, excess_noncash):
    return max(F(0), F(9, 10) * (taxable + after_tax_foreclosure) - excess_noncash)


def tax_checks():
    # §194 vintage schedule: roll forward the remaining basis month by month.
    spend = F(25_000)
    eligible = spend - F(5_000)
    check("§194 cost-share exclusion", eligible, F(20_000))
    caps = {"individual": F(10_000), "married separate": F(5_000), "trust": F(0)}
    check("§194 expensed by filer", tuple(min(spend, cap) for cap in caps.values()), tuple(caps.values()))
    annual = defaultdict(F)
    remaining = spend - caps["individual"]
    check("§194 initial amortizable basis", remaining, F(15_000))
    for offset in range(84):
        tax_year, _ = divmod(2027 * 12 + 6 + offset, 12)
        deduction = remaining / (84 - offset)
        annual[tax_year] += deduction
        remaining -= deduction
    check("§194 first and last years", (min(annual), max(annual)), (2027, 2034))
    check("§194 exact exhaustion", remaining, F(0))
    total = F(0)
    rendered = []
    for deduction in annual.values():
        rendered.append(cents(total + deduction) - cents(total))
        total += deduction
    check("§194 cumulative cents", tuple(rendered), tuple(map(F, (
        "1071.43", "2142.86", "2142.85", "2142.86", "2142.86", "2142.85", "2142.86", "1071.43",
    ))))
    check("§194 total cents", sum(rendered), F(15_000))
    check("§194 independent rounding drift", sum(map(cents, annual.values())), F("15000.02"))
    check("§194 MFS and trust year 1", tuple(cents((spend - caps[k]) / 14) for k in ("married separate", "trust")),
          (F("1428.57"), F("1785.71")))

    # §611, then §631(a): preserve exact unit and use the rendered cut basis once.
    basis, stock, cut = F(600_000), F(40_000) + F(2_000), F(8_000)
    unit = basis / stock
    depletion = cents(unit * cut)
    check("§611 unit, depletion, remaining basis and stock",
          (unit, depletion, basis - depletion, stock - cut),
          (F(100, 7), F("114285.71"), F("485714.29"), F(34_000)))
    rng = Random(20261128)
    cut_marks = [0, *sorted(rng.sample(range(1, int(stock)), 5)), int(stock)]
    deducted = F(0)
    for left, right in zip(cut_marks, cut_marks[1:]):
        taken = right - left
        annual_depletion = min(basis, cents(basis * taken / stock))
        basis -= annual_depletion
        stock -= taken
        deducted += annual_depletion
    check("§611 six seeded cuts conserve cents", (deducted, basis, stock), (F(600_000), F(0), F(0)))
    cut_value = cut * F(28)
    check("§631(a) deemed proceeds, gain, replacement basis and ordinary spread",
          (cut_value, cut_value - depletion, cut_value, F(240_000) - cut_value),
          (F(224_000), F("109714.29"), F(224_000), F(16_000)))
    acquired = date(2027, 1, 1)
    check("§631(a) anniversary refusal 513", 0 if holding_over_year(acquired, date(2028, 1, 1)) else 513, 513)
    leap = date(2024, 2, 29)
    check("§631 Sim leap-date boundary", tuple(holding_over_year(leap, date(2025, m, d))
          for m, d in ((2, 28), (3, 1))), (False, True))
    elected = False
    check("§631(a) election absent", 0 if elected else 508, 508)

    # §631(b): the election changes only the retained-interest disposal date.
    received, harvested, sold = date(2027, 12, 30), date(2028, 1, 2), date(2028, 1, 2)
    dispositions = {"retain-cut": harvested, "retain-elect-paid": received, "outright": sold}
    check("§631(b) gain", F(50_000) - F(20_000), F(30_000))
    check("§631(b) date and eligibility", tuple((effective, holding_over_year(date(2026, 12, 31), effective))
          for effective in dispositions.values()), ((harvested, True), (received, False), (sold, True)))
    check("§631(b) outright date independent of harvest", dispositions["outright"], sold)
    rule_verified, world = False, "Shadow"
    check("§1231 character outside Sim held for OPEN-ACCT-1", 0 if rule_verified or world == "Sim" else 509, 509)
    check("§857 distribution, zero floor, prohibited-transaction tax",
          (distribution(F(100_000), F(10_000), F(5_000)), distribution(F(10), F(0), F(10)), F(12_000) * F(1)),
          (F(94_000), F(0), F(12_000)))


def bridge_checks():
    # §25.3/4 reference perimeter, transfer lots, and cash bridge.
    routes = {"standing": "REIT", "harvest": "TRS", "delivered": "TRS", "manufacture": "TRS"}
    check("TRS reference routing", tuple(routes.values()), ("REIT", "TRS", "TRS", "TRS"))
    check("perimeter vote threshold", (F(4, 5) > F(1, 2), F(1, 2) > F(1, 2)), (True, False))
    qty = F(10_000)
    transfer_gross, historical_cost = qty * F(25), qty * F(10)
    first, second = ((transfer_gross - historical_cost) * remain / qty for remain in (F(3_000), F(1_000)))
    check("KA-ACCT-5 first and second inventory, second income, downstream NCI",
          (-first, -second, first - second, F(0) * first), (F(-45_000), F(-15_000), F(30_000), F(0)))
    wc_change = F(50_000) - F(80_000)
    ocf = F(500_000) + wc_change - F(20_000) - F(10_000)
    fcf = ocf - F(60_000) - F(40_000)
    distributable = fcf - F(50_000) - F(15_000) + F(25_000)
    check("KA-ACCT-6 WC, OCF, FCF, distributable cash", (wc_change, ocf, fcf, distributable),
          (F(-30_000), F(440_000), F(340_000), F(300_000)))
    check("KA-ACCT-6 equal- and unequal-basis residuals",
          tuple(F(120_000) - decline for decline in (F(120_000), F(100_000))), (F(0), F(20_000)))


def chi_square_cdf(value, df):
    # Even df uses the integer gamma tail. Odd df starts with erf and
    # advances the half-integer gamma by its elementary recurrence.
    from math import erfc, pi

    x = value / 2
    if df % 2 == 0:
        term = tail = exp(-x)
        for shape in range(1, df // 2):
            term *= x / shape
            tail += term
    else:
        tail = erfc(sqrt(x))
        term = exp(-x) * 2 * sqrt(x / pi)
        for index in range(df // 2):
            tail += term
            term *= x / (index + 1.5)
    return 1 - tail


def carbon_checks():
    pilot = 50
    df = pilot - 1
    left, right = 0.0, float(df)
    for _ in range(80):
        mid = (left + right) / 2
        if chi_square_cdf(mid, df) < 0.05:
            left = mid
        else:
            right = mid
    quantile = (left + right) / 2
    factor = sqrt(df / quantile)
    target = F(1, 25)

    def pairs(sd):
        return max(pilot, ceil((sd / target) ** 2))

    check("χ²(.05,49)", round(quantile, 6), 33.930306)
    check("upper SD factor", round(factor, 6), 1.201722)
    check("production N at zero SD, SD_upper=C, pilot SD=C", (pairs(F(0)), pairs(F(1)), pairs(factor)),
          (50, 625, 903))
    check("minimum production df", pairs(F(0)) - 1, 49)
    check("gap-only pairs", ceil((F(1) / (F(1, 10) * F(1, 10))) ** 2), 10_000)
    check("P(sample SE ≤ 0.04 C | true SD = C, N=625)", round(chi_square_cdf(624, 624), 3), 0.508)
    n = pairs(factor)
    check("P(sample SE ≤ 0.04 C | true SD = C, N=903) > .9999",
          chi_square_cdf((n - 1) * n * float(target) ** 2, n - 1) > 0.9999, True)


def risk_and_gate_checks():
    q_min = F(1, 2)
    check("default q_min is inclusive", tuple(q >= q_min for q in (F(49, 100), q_min, F(51, 100))),
          (False, True, True))
    check("FrankenSim contrast at z0=0.1h, from §21.3 fixture",
          tuple(F(height, 10) for height in (10, 15, 25)), (F(1), F(3, 2), F(5, 2)))
    check("historical years and moving/disjoint blocks", tuple(
          (2025 - 1984 + 2 - k, (2025 - 1984 + 1) // k) for k in (2, 3)), ((41, 21), (40, 14)))
    cells = round(F(100_000) * F("4046.8564224") / 900)
    p, q = 0.005, 0.05
    kl = q * log(q / p) + (1 - q) * log((1 - q) / (1 - p))
    check("tail fixture cell count and Chernoff exponent", (cells, round(cells * kl / log(10), 1)),
          (449_651, 13_896.7))
    check("Poisson event rate", round(-expm1(-0.005 * 100_000 / 5_000), 4), 0.0952)
    check("41-year order statistic coverage", round(float(binomial(41, F(19, 20), 37, 41)), 3), 0.947)
    no_event = F(99, 100)
    check("record has an event, episode has none, regional effective n",
          (round(float(1 - no_event**41), 3), round(float(no_event**30), 2), round(float(5 / (1 + 4 * F(3, 10))), 2)),
          (0.338, 0.74, 2.27))
    check("fixture CVaR at 90%", sum((F(20, 20), F(10, 20))) / F(1, 10), F(15))
    check("permanence losses", tuple(round(float(1 - (1 - rate)**100), 3) for rate in (F(3, 1000), F(1, 100))),
          (0.260, 0.634))
    seeded_strata = (4, 4, 4)
    challenged, controls = sum(seeded_strata), 6 + 42
    check("GATE-OBL-01 denominators", (challenged + controls, 3 * challenged, 3 * controls), (60, 36, 144))
    miss_bounds = tuple(-expm1(log(0.05) / n) for n in (12, 36, 144, 200, 10_000))
    check("zero-failure percentages, rounded", tuple(round(p * 100, 2) for p in miss_bounds),
          (22.09, 7.98, 2.06, 1.49, 0.03))
    check("contractor award fixture", tuple(0 if capacity >= 500 and current else 414
          for capacity, current in ((600, True), (400, True), (600, False))), (0, 414, 414))
    check("CAR mixed-edition negatives", len({("5.1", field, "5.0") for field in
          ("rule", "stock", "buffer", "HWP", "attestation")}), 5)
    check("CAR fixture digest", sha256(b"car_fpp_v5_0").hexdigest(),
          "19adcef33b803c16c44711ccd4f8cdf9ae05bb59dbf1fb428f256493278d26f7")
    check("CloseRuns for 18 tasks", ceil(F(18, 16)), 2)


def binomial(n, p, lo, hi):
    return sum(comb(n, k) * p**k * (1 - p)**(n - k) for k in range(lo, hi + 1))


def field_and_qoe_checks():
    area = F(100_000, 28)
    supply = area * 120
    loads = supply / 26
    check("FS-1 illustrative area, tonnes, loads, observations per day",
          tuple(map(round, (area, supply, loads, loads / 250))), (3571, 428571, 16484, 66))
    check("FS-1 and FS-3 illustrative effects per workday and FS-3 hours",
          (round(F(588, 250), 1), round(F(11_752, 250)), round(F(11_752, 250) * F(5, 60), 1)),
          (F("2.4"), 47, F("3.9")))
    coverage = [binomial(200, p, 170, 190) for p in (F(9, 10), F(4, 5), F(39, 40))]
    check("GATE-FIELD-02 coverage at spec and alternatives",
          (round(float(coverage[0]), 3), max(coverage[1:]) <= F("0.0431")), (0.987, True))
    n_min = next(n for n in range(1, 200) if F(97, 100)**n <= F(1, 50))
    field_arm = binomial(103, F(49, 50), 98, 103)
    check("GATE-FIELD-03 alarm n, arm and joint power, weak arm",
          (n_min, round(float(field_arm), 3), round(float(field_arm**2), 3),
           binomial(103, F(9, 10), 98, 103) <= F("0.048")), (129, 0.982, 0.965, True))
    acct_arm = binomial(142, F(49, 50), 134, 142)
    check("GATE-ACCT-02 unambiguous error boundary", round(1 - 0.05**(1 / 20), 3), 0.139)
    check("GATE-ACCT-02 arm, independent and union-bound power, weak arm and count",
          (round(float(acct_arm), 4), round(float(acct_arm**18), 3),
           1 - 18 * (1 - acct_arm) >= F("0.957"), binomial(142, F(9, 10), 134, 142) <= F("0.048"),
           (2 * 20 + 2 * 142) * 9), (0.9976, 0.958, True, True, 2916))


def wire_checks():
    def wire(family, generation):
        logical = f"fforest1:acme:pool:sabine:{family}:2027-01:g{generation}:p0".encode()
        return "fforest1:" + urlsafe_b64encode(sha256(logical).digest()).decode().rstrip("=")

    original, reversal, replacement = wire("harvest", 0), wire("reversal", 0), wire("harvest", 1)
    check("FMT-FAKEY-1 original", original, "fforest1:1Zk-HBHWSTmMWYJuWpdR6pVN96-seFP4AmGQNZGFo1s")
    check("FMT-FAKEY-1 reversal", reversal, "fforest1:3egHGGgx_ty6ogXyAIjUZb_ayyRIrI9z8r1tyzupxlU")
    check("distinct wire and batch keys", len({original, reversal, replacement}), 3)
    for key in (original, reversal, replacement):
        check("wire length and FA identifier validity",
              (len(key.encode("ascii")), bool(re.fullmatch(r"[A-Za-z0-9._:/-]{1,128}", key))), (52, True))
    check("FA feed validity", bool(re.fullmatch(r"[A-Za-z0-9._:/-]{1,64}", "fforest1")), True)


if __name__ == "__main__":
    tax_checks()
    bridge_checks()
    carbon_checks()
    risk_and_gate_checks()
    field_and_qoe_checks()
    wire_checks()
    print(f"drift={len(DRIFT)}")
    raise SystemExit(bool(DRIFT))
