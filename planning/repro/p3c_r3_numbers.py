"""P3C §21–§25 numbers re-derived for review round 3 (standard library only; exact Fractions for money).

Run: python3 -I planning/repro/p3c_r3_numbers.py      (exit 0 when every assertion holds, 8 otherwise)
Supersedes acct01_known_answers.py for KA-ACCT-1's cents (that script rounds each year and feeds the rounded
remainder back; §25.7 keeps the §194(a) monthly kernel exact and renders cumulative half-even cents).
 1. FMT-FAKEY-1 wire key: 'fforest1:' + unpadded base64url(SHA-256(logical)) is 52 bytes (FA cap 64).
 2. §21.1 tail arithmetic: cells, Chernoff bound, Poisson clusters, Bin(41, 0.95), bootstrap reuse, n_eff.
 3. Zero-failure bounds 1 - 0.05^(1/n) used by §21.9, §22.9, §23.7, §24.7, §25.7.
 4. §21.5 CVaR fixture and GATE-RISK-BACKBONE-01's k = 6 detectable shift.
 5. KA-ACCT-1..4 (§194, §611, §631(a), §631(b)) and KA-ACCT-5 (elimination) with the §857 fixture.
 6. §22.4 sealed-branch sizing (paired differences, chi-square SD bound) and KILL-CARB-CFBRANCH.
 7. §24.3 reconciliation known answer; GATE-FIELD-02/03 acceptance; the perfect-pass alarm size.
 8. GATE-ACCT-02 per-arm, independent-joint and union-bound pass probabilities.
"""
import base64
import hashlib
import math
import sys
from datetime import date
from decimal import ROUND_HALF_EVEN, Decimal
from fractions import Fraction as F
from statistics import NormalDist

Z = NormalDist()
OK = True


def check(label, got, want=None, tol=None):
    global OK
    if want is None:
        good = bool(got)
    elif tol is not None:
        good = abs(got - want) <= tol
    else:
        good = got == want
    OK &= good
    print(f"  {'ok ' if good else 'BAD'} {label}: {got}")


def cents(x: F) -> F:
    """Half-even to the cent, exactly."""
    e = x * 100
    lo = e.numerator // e.denominator
    fr = e - lo
    return F(lo + (1 if fr > F(1, 2) or (fr == F(1, 2) and lo % 2) else 0), 100)


def binom_cdf(k, n, p):
    return sum(math.comb(n, x) * p ** x * (1 - p) ** (n - x) for x in range(0, k + 1))


def binom_range(lo, hi, n, p):
    return sum(math.comb(n, x) * p ** x * (1 - p) ** (n - x) for x in range(lo, hi + 1))


def reg_gamma_p(a, x):
    """Regularized lower incomplete gamma P(a, x) by series (x < a + 1) or continued fraction."""
    if x <= 0:
        return 0.0
    gln = math.lgamma(a)
    if x < a + 1:
        s = term = 1.0 / a
        n = a
        for _ in range(10_000):
            n += 1
            term *= x / n
            s += term
            if abs(term) < abs(s) * 1e-15:
                break
        return s * math.exp(-x + a * math.log(x) - gln)
    b, c, d = x + 1 - a, 1e300, 1 / (x + 1 - a)
    h = d
    for i in range(1, 10_000):
        an = -i * (i - a)
        b += 2
        d = an * d + b
        d = 1 / (d if abs(d) > 1e-300 else 1e-300)
        c = b + an / c
        c = c if abs(c) > 1e-300 else 1e-300
        delta = d * c
        h *= delta
        if abs(delta - 1) < 1e-15:
            break
    return 1 - math.exp(-x + a * math.log(x) - gln) * h


def chi2_quantile(p, df):
    lo, hi = 0.0, 10.0 * df + 100
    for _ in range(200):
        mid = (lo + hi) / 2
        if reg_gamma_p(df / 2, mid / 2) < p:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def months_after(d0: date, d1: date) -> bool:
    """'Held more than 1 year': disposal after the anniversary of acquisition (day-after counting)."""
    try:
        anniv = d0.replace(year=d0.year + 1)
    except ValueError:  # 29 Feb
        anniv = date(d0.year + 1, 3, 1)
    return d1 > anniv


def main() -> int:
    print("1. FMT-FAKEY-1 wire key (FA b91345bc crates/fa-model/src/limits.rs:17: 64 bytes)")
    logical = "fforest1:acme:pool:sabine:harvest:2027-01:g0:p0"
    wire = "fforest1:" + base64.urlsafe_b64encode(hashlib.sha256(logical.encode("ascii")).digest()).decode().rstrip("=")
    print(f"     {logical} -> {wire}")
    check("golden wire key", wire, "fforest1:1Zk-HBHWSTmMWYJuWpdR6pVN96-seFP4AmGQNZGFo1s")
    check("wire key bytes", len(wire.encode()), 52)
    longer = "fforest1:sabine_pine_01:mill:sabine_north_chip_mill:depletion:2027-01:g12:p3"
    check(f"a realistic logical key exceeds 64 bytes ({len(longer)})", len(longer) > 64)
    check("key digest is 64 lowercase hex", len(hashlib.sha256(logical.encode()).hexdigest()), 64)

    print("2. §21.1 tail arithmetic")
    cells = F(100_000) * F("4046.8564224") / 900
    check("100,000 ac in 900 m2 cells (rounded)", round(cells), 449_651)
    n, p, q = 449_651, 0.005, 0.05
    kl = q * math.log(q / p) + (1 - q) * math.log((1 - q) / (1 - p))
    check("Chernoff exponent n*D/ln10 (bound 10^-13,896.7)", round(n * kl / math.log(10), 1), 13_896.7)
    lam = 0.005 * 100_000 / 5_000
    check("Poisson 5,000-ac fires: 1 - exp(-0.1)", round(1 - math.exp(-lam), 4), 0.0952)
    pb = 1 - binom_cdf(36, 41, 0.95)
    check("P(Bin(41, 0.95) >= 37) >= 0.90", round(pb, 3), 0.947)
    check("1 - 0.99^41", round(1 - 0.99 ** 41, 3), 0.338)
    check("0.99^30", round(0.99 ** 30, 3), 0.74)
    check("1 - 0.95^42 (record max covers q95)", round(1 - 0.95 ** 42, 3), 0.884)
    check("smallest n with 1 - 0.95^n >= 0.95", next(k for k in range(1, 200) if 1 - 0.95 ** k >= 0.95), 59)
    distinct = 41 * (1 - (40 / 41) ** 30)
    check("distinct years in a 30-draw bootstrap of 41", round(distinct, 1), 21.5)
    check("coverage after ten episodes, 1 - (40/41)^300", round(1 - (40 / 41) ** 300, 4), 0.9994)
    check("n_eff at rho = 0.3, five regions", round(5 / (1 + 4 * 0.3), 2), 2.27)

    print("3. zero-failure bounds 1 - 0.05^(1/n)")
    for k, want in ((12, 0.221), (36, 0.080), (50, 0.0582), (144, 0.0206), (200, 0.0149)):
        check(f"n = {k}", round(1 - 0.05 ** (1 / k), 4 if k in (50, 144, 200) else 3), want)
    check("n = 50 bound exceeds 5.8% (so '< 5.8%' was false)", 1 - 0.05 ** (1 / 50) > 0.058)
    check("n = 10^4 bound < 0.03%", 1 - 0.05 ** 1e-4 < 3e-4)
    check("n = 10^5 bound < 0.003%", 1 - 0.05 ** 1e-5 < 3e-5)

    print("4. §21.5 CVaR and GATE-RISK-BACKBONE-01")
    losses = [F(20), F(10)] + [F(0)] * 18
    w = [F(1, 20)] * 20

    def cvar(alpha, xs, ws):
        tail, acc, mass = 1 - alpha, F(0), F(0)
        for x, wt in sorted(zip(xs, ws), key=lambda t: -t[0]):
            take = min(wt, tail - mass)
            if take <= 0:
                break
            acc += take * x
            mass += take
        return acc / tail

    check("CVaR_0.90 of 20 equal draws (20, 10, 0 x 18)", cvar(F(9, 10), losses, w), F(15))
    check("CVaR_0.95 splits nothing: worst 5% = 20", cvar(F(19, 20), losses, w), F(20))
    check("CVaR_0.875 splits the boundary atom: (20 + 10 + 0.5*0)/2.5 = 12", cvar(F(7, 8), losses, w), F(12))
    check("breach P(loss > 10) is strict: 1/20", sum(wt for x, wt in zip(losses, w) if x > 10), F(1, 20))
    zk = Z.inv_cdf(1 - 0.05 / (2 * 6)) + Z.inv_cdf(0.95)
    check("k = 6 Bonferroni: shift detected with P >= 0.95 (SEs)", round(zk, 1), 4.3)

    print("5. KA-ACCT-1..5 and §857")
    amort = F(15_000)
    months = [6] + [12] * 6 + [6]
    exact = [amort * m / 84 for m in months]
    cum, prev, proj = F(0), F(0), []
    for e in exact:
        cum += e
        r = cents(cum)
        proj.append(r - prev)
        prev = r
    want = [F(x) for x in ("1071.43", "2142.86", "2142.85", "2142.86", "2142.86", "2142.85", "2142.86", "1071.43")]
    check("KA-ACCT-1 cumulative cents", [str(Decimal(x.numerator) / Decimal(x.denominator)) for x in proj])
    check("KA-ACCT-1 sequence", proj, want)
    check("KA-ACCT-1 sums to 15,000.00", sum(proj), F(15_000))
    rem, per = amort, []
    for _ in range(84):  # §194(a): basis at month end / months remaining incl. this one
        d = rem / (84 - len(per))
        per.append(d)
        rem -= d
    check("monthly kernel = basis/84 every month, exactly", all(x == amort / 84 for x in per) and rem == 0)
    check("MFS year 1 ($5,000 expensed)", cents(F(20_000) * 6 / 84), F("1428.57"))
    check("trust year 1 ($0 expensed)", cents(F(25_000) * 6 / 84), F("1785.71"))
    check("$5,000 cost-share outside gross income leaves $20,000 eligible", F(25_000) - 5_000, F(20_000))
    unit = F(600_000) / (40_000 + 2_000)
    dep = cents(8_000 * unit)
    check("KA-ACCT-2 unit 100/7", unit, F(100, 7))
    check("KA-ACCT-2 depletion", dep, F("114285.71"))
    check("KA-ACCT-2 remaining basis", 600_000 - dep, F("485714.29"))
    check("KA-ACCT-3 gain", 8_000 * 28 - dep, F("109714.29"))
    check("KA-ACCT-3 post-cut spread", 240_000 - 8_000 * 28, 16_000)
    check("KA-ACCT-3 negative: acquired 2027-01-01, cut 2028-01-01 is not > 1 year",
          not months_after(date(2027, 1, 1), date(2028, 1, 1)))
    check("KA-ACCT-4 gain 50,000 - 20,000", F(50_000) - 20_000, F(30_000))
    acq, paid, cut = date(2026, 12, 31), date(2027, 12, 30), date(2028, 1, 2)
    check("KA-ACCT-4 prepayment date 2027-12-30 fails holding", not months_after(acq, paid))
    check("KA-ACCT-4 cutting date 2028-01-02 qualifies", months_after(acq, cut))
    margin = F(25) - F(10)
    e1, e2 = 3_000 * margin, 1_000 * margin
    check("KA-ACCT-5 first close: inventory and income -45,000", e1, F(45_000))
    check("KA-ACCT-5 second close: inventory -15,000", e2, F(15_000))
    check("KA-ACCT-5 second close: income +30,000", e1 - e2, F(30_000))
    req = F(9, 10) * 100_000 + F(9, 10) * 10_000 - 5_000
    check("§857(a)(1) dividends-paid threshold", req, F(94_000))
    check("§857(b)(6)(A) 100% of 12,000", F(12_000) * 1, F(12_000))

    print("6. §22.4 sealed-branch sizing and KILL-CARB-CFBRANCH")
    check("N = ceil((SD/(0.04 C))^2) at SD = C", math.ceil((1 / 0.04) ** 2), 625)
    q05 = chi2_quantile(0.05, 49)
    fac = math.sqrt(49 / q05)
    check("chi2_0.05,49", round(q05, 2), 33.93)
    check("one-sided 95% SD bound factor from a 50-pair pilot", round(fac, 2), 1.20)
    check("N at pilot SD = C (bound 1.20 C)", math.ceil((fac / 0.04) ** 2), 903)
    se, m = 0.04, 0.15
    half = m - Z.inv_cdf(0.95) * se
    p0 = 2 * Z.cdf(half / se) - 1
    check("TOST per-case pass at a true zero gap", round(p0, 3), 0.965)
    check("P(>= 27 of 30) at a true zero gap", round(1 - binom_cdf(26, 30, p0), 3), 0.980)
    check("per-case pass at a true 0.15 C gap", round(Z.cdf((half - m) / se) - Z.cdf((-half - m) / se), 3), 0.05)

    print("7. §24.3 reconciliation, GATE-FIELD-02/03 and the perfect-pass alarm")
    P0, Rinv, H, y, m0 = F(1), F(1), F(1), F(1), F(0)
    Pp = P0 + H * Rinv * H
    mean = (P0 * m0 + H * Rinv * y) / Pp
    check("posterior mean 1/2", mean, F(1, 2))
    check("posterior variance 1/2", 1 / Pp, F(1, 2))
    check("GATE-FIELD-02 [170, 190] of 200 at 0.90", round(binom_range(170, 190, 200, 0.90), 3), 0.987)
    a80 = binom_range(170, 190, 200, 0.80)
    a975 = binom_range(170, 190, 200, 0.975)
    check("at 0.80 (rounds to 0.0430, not <= 0.043 exactly)", round(a80, 7), 0.0430216, tol=5e-7)
    check("at 0.975 <= 0.0431", a975 <= 0.0431)
    arm = 1 - binom_cdf(97, 103, 0.98)
    fal = binom_cdf(5, 103, 0.02)
    check("GATE-FIELD-03 caught arm >= 98/103 at 0.98", round(arm, 3), 0.982)
    check("GATE-FIELD-03 false arm <= 5/103 at 0.02", round(fal, 3), 0.982)
    check("GATE-FIELD-03 joint (independent arms)", round(arm * fal, 3), 0.965)
    check("caught arm at 0.90 <= 0.048", 1 - binom_cdf(97, 103, 0.90) <= 0.048)
    check("false arm at 0.10 <= 0.048", binom_cdf(5, 103, 0.10) <= 0.048)
    nmin = math.ceil(math.log(0.02) / math.log(0.97))
    check("alarm: smallest all-pass batch with 0.97^n <= 0.02", nmin, 129)

    print("8. GATE-ACCT-02")
    a = binom_cdf(8, 142, 0.02)
    check("per perturbed arm (<= 8 of 142 at 0.02)", round(a, 4), 0.9976)
    check("18 independent arms", round(a ** 18, 3), 0.958)
    check("union bound over 18 arms, any dependence", round(1 - 18 * (1 - a), 3), 0.957)
    check("arm at 0.10 <= 0.048", binom_cdf(8, 142, 0.10) <= 0.048)
    check("unambiguous 0/20 bound", round(1 - 0.05 ** (1 / 20), 3), 0.139)

    print("ALL OK" if OK else "FAILED")
    return 0 if OK else 8


if __name__ == "__main__":
    sys.exit(main())
