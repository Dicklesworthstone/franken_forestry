"""SUPERSEDED for KA-ACCT-1's cents by planning/repro/p3c_r3_numbers.py (R3 P3C integration, 2026-11-28): that
script rounds the cumulative schedule, which is what P3C §25.7 now states. KA-ACCT-2 and KA-ACCT-3 here still agree.
Kept for lineage.

GATE-ACCT-01 known answers KA-ACCT-1...3 (P3C §25.7), in exact rationals, half-even to the cent.

Run: python3 -I planning/repro/acct01_known_answers.py
Statute text is P3C §25.1's (Cornell LII, fetched 2026-11-27): §194(a) 84 months from the first day of the first
month of the second half of the taxable year; §194(b)(1)(B) $10,000 per QTP per year, $5,000 married separate,
zero for a trust; Reg. 1.611-3(b)(2) unit = basis / (units at start + units acquired +/- estimate correction);
§631(a) gain = FMV on 1 January of the cut year - adjusted depletion basis, and that FMV is thereafter the cost of
the cut timber.
1. KA-ACCT-1 (§194). $25,000 on one QTP in calendar 2027. Each tax year takes remaining basis x months in the year
   / months left, rounded half-even to the cent, so the schedule conserves basis exactly. Compared with rounding
   basis x months / 84 per year independently. Married separate and trust variants give year 1.
2. KA-ACCT-2 (§611). Basis $600,000, 40,000 t at the start, +2,000 t estimate correction, 8,000 t cut. The unit is
   kept exact; only the deduction is rounded.
3. KA-ACCT-3 (§631(a)). FMV $28/t on 1 January of the cut year; logs later sold for $240,000.
Exit 0 when every asserted value holds, 8 otherwise.
"""
import sys
from decimal import ROUND_HALF_EVEN, Decimal
from fractions import Fraction as F

CENT = Decimal("0.01")


def cents(x: F) -> F:
    """Round an exact rational half-even to the cent and return it as an exact rational."""
    d = (Decimal(x.numerator) / Decimal(x.denominator)).quantize(CENT, rounding=ROUND_HALF_EVEN)
    # Decimal division keeps 28 digits; confirm no tie was mis-resolved by re-checking against the exact value.
    exact = x * 100
    lo = exact.numerator // exact.denominator
    frac = exact - lo
    want = lo + (1 if frac > F(1, 2) or (frac == F(1, 2) and lo % 2) else 0)
    assert F(d) * 100 == want, (x, d, want)
    return F(want, 100)


def s194(amortizable: F, first_months: int = 6, total: int = 84):
    """Per-tax-year §194(a) amortization for a calendar-year filer whose basis arises in year 1."""
    months = [first_months] + [12] * ((total - first_months) // 12)
    rest = total - sum(months)
    if rest:
        months.append(rest)
    left, basis, out = total, amortizable, []
    for m in months:
        d = cents(basis * m / left)
        out.append(d)
        basis -= d
        left -= m
    return months, out, basis


def fmt(x: F) -> str:
    return f"{float(x):,.2f}"


def main() -> int:
    ok = True

    def check(label, got, want):
        nonlocal ok
        good = got == want
        ok &= good
        print(f"  {'ok ' if good else 'BAD'} {label}: {got if not isinstance(got, F) else fmt(got)}")

    print("KA-ACCT-1, §194 (calendar 2027, $25,000 on one QTP)")
    spend = F(25_000)
    expensed = min(spend, F(10_000))
    months, sched, residue = s194(spend - expensed)
    print("  months per tax year:", months)
    print("  conserving schedule:", "; ".join(fmt(x) for x in sched), "| sum", fmt(sum(sched)))
    check("schedule sums to the amortizable basis", sum(sched), F(15_000))
    check("residue after month 84", residue, F(0))
    check("schedule", [fmt(x) for x in sched],
          ["1,071.43", "2,142.86", "2,142.86", "2,142.86", "2,142.85", "2,142.86", "2,142.85", "1,071.43"])
    naive = [cents(F(15_000) * m / 84) for m in months]
    check("independent rounding sums to 15,000.02", sum(naive), F(1_500_002, 100))
    mfs = s194(spend - F(5_000))[1][0]
    trust = s194(spend - F(0))[1][0]
    check("married separate: $5,000 expensed, year 1", mfs, F(142_857, 100))
    check("trust: $0 expensed, year 1", trust, F(178_571, 100))

    print("KA-ACCT-2, Reg. 1.611-3(b)(2)")
    basis, start, acquired, corr, cut = F(600_000), F(40_000), F(0), F(2_000), F(8_000)
    unit = basis / (start + acquired + corr)
    check("unit ($/t, exact)", unit, F(100, 7))
    print(f"  unit = {float(unit):.6f} $/t")
    dep = cents(cut * unit)
    check("depletion on 8,000 t", dep, F(11_428_571, 100))
    check("remaining basis", basis - dep, F(48_571_429, 100))
    check("remaining units (t)", start + acquired + corr - cut, F(34_000))
    rounded_unit = cents(unit)
    print(f"  (a unit rounded to the cent first would give {fmt(cut * rounded_unit)}: the fixture keeps it exact)")

    print("KA-ACCT-3, §631(a)")
    fmv = F(28)
    gain = cut * fmv - dep
    check("gain = FMV x cut - depletion basis", gain, F(10_971_429, 100))
    check("cost of the cut timber", cut * fmv, F(224_000))
    check("ordinary income on a $240,000 log sale, before haul and processing", F(240_000) - cut * fmv,
          F(16_000))
    print("ALL OK" if ok else "FAILED")
    return 0 if ok else 8


if __name__ == "__main__":
    sys.exit(main())
