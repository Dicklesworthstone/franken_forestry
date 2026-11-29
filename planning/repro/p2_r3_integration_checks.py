"""P2 R3 integration: independent re-derivation of the numbers P2 adopts from R3_cc_P2.md (standard library only).

Run: python3 -I planning/repro/p2_r3_integration_checks.py
GATE-CAL-01 is checked with exact binomials. The stack count S and the foil count S' come from the same worlds and
slot, so the whole-gate figure is given two ways: the product (S, S' independent) and the union lower bound
1 - sum of the six failure chances, which holds under any dependence between them.
"""
import math
from fractions import Fraction as Fr


def pmf(n, k, p):
    return math.exp(math.lgamma(n + 1) - math.lgamma(k + 1) - math.lgamma(n - k + 1)
                    + k * math.log(p) + (n - k) * math.log1p(-p))


def cdf(n, k, p):
    return sum(pmf(n, j, p) for j in range(0, k + 1))


def band(n, p, lo, hi):
    return sum(pmf(n, j, p) for j in range(lo, hi + 1))


def cal01(r, foil):
    lo, hi, cut = math.ceil(0.75 * r), math.floor(0.85 * r), math.ceil(0.70 * r) - 1
    st, fo = band(r, 0.80, lo, hi), cdf(r, cut, foil)
    return lo, hi, cut, st, fo, (st * fo) ** 3, 1 - 3 * ((1 - st) + (1 - fo)), band(r, 0.70, lo, hi)


def bet_path(xs, m):
    """fs-eproc BettingEProcess (aggressiveness 0.5) on the sequence xs; returns wealth after each step."""
    n, sx, sxx, logw, out = 0, 0.0, 0.0, 0.0, []
    cap = 0.5 / max(m, 1 - m)
    for x in xs:
        mu = (sx + m) / (n + 1)
        var = max((sxx + m * m) / (n + 1) - mu * mu, 1e-4)
        lam = min(max((mu - m) / var, 0.0), cap)
        logw += math.log(1 + lam * (x - m))
        n, sx, sxx = n + 1, sx + x, sxx + x * x
        out.append(math.exp(logw))
    return out


def main():
    print("== GATE-CAL-01: band [0.75R, 0.85R], foil cut S' < 0.70R; stack mu 0.80; three challenges ==")
    for r in (370, 488, 500, 600):
        for foil in (0.62, 0.65, 0.66):
            lo, hi, cut, st, fo, prod, union, null = cal01(r, foil)
            print(f"R {r} band [{lo},{hi}] cut {cut} foil {foil}: stack {st:.4f}, foil leg {fo:.4f}, "
                  f"whole gate {prod:.4f} (union bound {union:.4f}); stack P(pass | 0.70) {null:.4f}")
    first = next(r for r in range(370, 700) if (cal01(r, 0.65)[3] * cal01(r, 0.65)[4]) ** 3 >= 0.95)
    print(f"smallest R with whole-gate P(pass) >= 0.95 at foil 0.65: {first}")
    for r in (370, 500):
        worlds = 3 * r + 2000
        core_h = worlds * 10 * 4.30 / 3600
        print(f"cost at R {r}: {worlds} worlds x 10 arm-equivalents x 4.30 core-s = {core_h:.1f} core-h, "
              f"{core_h / 36 * 60:.0f} min on 36 cores")

    print("== Calibrated threshold: exact one-sided binomial coverage alarm, 80% nominal vs 58% true ==")
    for n in (33, 34, 35):
        c = next(k for k in range(n + 1) if 1 - cdf(n, k - 1, 0.20) <= 0.05)
        print(f"n {n}: alarm at >= {c} misses; power {1 - cdf(n, c - 1, 0.42):.3f}")

    print("== KATs ==")
    d = [0.2, 0.1, -0.1, -1.0]                       # s = 1, fourth slot missing -> -s on the up arm
    dbar = sum(d) / 4
    print(f"missing slot: dbar {dbar:.2f}, x {(dbar + 1) / 2:.2f}")
    path = bet_path([0.5] * 40, 0.2)                 # down arm of a BlockPair at nominal 0.8, coverage 0.5
    e = [(1 + w) / 2 for w in path]                  # up arm never bets (x = 0.5 < m = 0.8)
    print(f"BlockPair at nominal 0.8, coverage 0.5: e at block 24 {e[23]:.1f}; first block with e >= 100: "
          f"{next(i + 1 for i, v in enumerate(e) if v >= 100)}; a down arm built at m on 1 - x: "
          f"{bet_path([0.5] * 40, 0.8)[-1]:.1f}")
    w = bet_path([1.0] * 13, 0.5)
    print(f"exclusion, plug-in bet: 12 vs 13 consecutive mismatches give e {w[11]:.1f} and {w[12]:.1f}")
    lam = 1.8
    print(f"exclusion, fixed lambda {lam}: 4 and 5 mismatches give {(1 + lam / 2) ** 4:.2f} and "
          f"{(1 + lam / 2) ** 5:.2f} (bar 20 at K = 1); growth > 0 only above mismatch rate "
          f"{math.log(1 - lam / 2) / (math.log(1 - lam / 2) - math.log(1 + lam / 2)):.3f}; "
          f"growth-optimal lambda at rate p is 2(2p - 1)")
    print(f"weight KAT: 0.05 worse a block over 40 blocks: w = {1 / (1 + math.exp(0.05 * 40)):.3f}")
    h0 = Fr(3, 20)
    print(f"h0 debit: {h0} -> {h0 - (h0 - Fr(1, 20)) / 2}; declared 6/100 at 1/10 leaves {Fr(1, 10) - Fr(6, 100)}")
    sa, sb = 30 / 1.959964, 40 / 1.959964
    sd = math.hypot(sa, sb)
    print(f"conflict law: limit {30 + 40} t (RSS {math.hypot(30, 40):.0f} t); honest independent false conflict "
          f"{math.erfc(70 / sd / math.sqrt(2)):.4f} (sum) and {math.erfc(50 / sd / math.sqrt(2)):.4f} (RSS)")
    prior, q = Fr(3, 10), Fr(4, 5)
    print(f"A2 posterior: {prior * (1 - q) / (prior * (1 - q) + (1 - prior))}")
    print(f"fan-in bound: 64 x (32-byte digest + 1-byte edge kind) = {64 * 33} B")
    print(f"conformal minimum: smallest n with ceil((n+1) 0.95) <= n: "
          f"{next(n for n in range(2, 100) if math.ceil((n + 1) * 0.95 - 1e-12) <= n)}")
    print(f"staleness: TTPT 61 + 72 = {61 + 72} d on the verified 46-72 d window (61 + 88 = {61 + 88} d on the "
          f"27-88 d scheduling envelope); LDAF 92 + 150 = {92 + 150} d")


if __name__ == "__main__":
    main()
