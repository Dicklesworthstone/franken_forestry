"""P2 review-round-3 checks (R3_cc_P2.md). Run: python3 -I p2_r3_checks.py  (standard library only)

Section exact: GATE-CAL-01/02 and GATE-FCST-03 exact binomial checks, schedule.
Section kats: known answers proposed for §7, §10 and §12.
Section cal_foil: GATE-CAL-01 with the foil leg; the R that restores 0.95.
"""

def section_exact():
    print("######## exact: GATE-CAL-01/02 and GATE-FCST-03 exact binomial checks, schedule")
    import math

    def lpmf(n, k, p):
        return math.lgamma(n + 1) - math.lgamma(k + 1) - math.lgamma(n - k + 1) + k * math.log(p) + (n - k) * math.log1p(-p)

    def cdf(n, k, p):
        return sum(math.exp(lpmf(n, j, p)) for j in range(0, k + 1))

    def sf(n, k, p):  # P(X >= k)
        return 1.0 - cdf(n, k - 1, p) if k > 0 else 1.0

    def cp_upper(n, x, conf=0.95):
        lo, hi = x / n, 1.0
        for _ in range(200):
            mid = (lo + hi) / 2
            if cdf(n, x, mid) > 1 - conf: lo = mid
            else: hi = mid
        return (lo + hi) / 2

    def ppass(r, p, a, b):
        return sum(math.exp(lpmf(r, k, p)) for k in range(a, b + 1))

    print("== GATE-CAL-01 at R = 370, band [278, 314], foil S' <= 258 ==")
    R = 370
    st = ppass(R, 0.80, 278, 314)
    print(f"stack P(pass|0.80) = {st:.4f}; joint of 3 = {st**3:.4f}; P(pass|0.70) = {ppass(R, 0.70, 278, 314):.4f}")
    for f in (0.60, 0.62, 0.63, 0.65, 0.66, 0.68):
        fo = cdf(R, 258, f)
        print(f"foil {f}: P(S'<=258) = {fo:.4f}; whole gate (3 challenges, stack 0.80) = {(st * fo) ** 3:.4f}")
    # one failing challenge, others fine
    print(f"one challenge at 0.70, two at 0.80 (foil 0.65): {ppass(R,0.70,278,314)*st**2*cdf(R,258,0.65)**3:.4f}")

    print("== GATE-CAL-02: N = 2000, pass <= 83 ==")
    for x in (83, 84):
        print(f"CP upper 95% at {x}/2000 = {cp_upper(2000, x):.5f}")

    print("== GATE-FCST-03 null replays: 2000 runs, pass <= 38 alarms ==")
    for x in (38, 39):
        print(f"CP upper 95% at {x}/2000 = {cp_upper(2000, x):.5f}  (alpha_1 = 0.025)")
    for p in (0.010, 0.015, 0.020, 0.025):
        print(f"P(X<=38 | p={p}) = {cdf(2000, 38, p):.4f}")

    print("== Max wealth of the capped bet: factor <= 1 + c(1-m)/max(m,1-m) ==")
    for c in (0.5, 0.9):
        f = 1 + c * 0.5 / 0.5
        print(f"c={c}: max factor {f:.2f}; updates needed to reach 40 even at x=1 every time: {math.ceil(math.log(40)/math.log(f))}")

    print("== GATE-FCST-03 schedule: lane rate and counts by month 18 ==")
    rate = (133 + 10) * 12 / 9 + 100
    for start_wk in (2, 6):
        m0 = start_wk * 7 / 30.4375
        print(f"start week {start_wk} (month {m0:.2f}): n by month 18 = {(18 - m0) * rate / 12:.0f}; "
              f"deff bound at n_req 375: {(18 - m0) * rate / 12 / 375:.3f}; by month 24: {(24 - m0) * rate / 12:.0f} "
              f"(deff {(24 - m0) * rate / 12 / 375:.3f})")


def section_kats():
    print("######## kats: known answers proposed for §7, §10 and §12")
    import math
    from fractions import Fraction as F

    def sf(n, k, p):
        return sum(math.comb(n, j) * p**j * (1 - p)**(n - j) for j in range(k, n + 1))

    def cov_power(n, nominal=0.80, true=0.58, alpha=0.05):
        c = next((k for k in range(n + 1) if sf(n, k, 1 - nominal) <= alpha), None)
        return (sf(n, c, 1 - true), c) if c is not None else (float('nan'), None)

    print("== Coverage-alarm power, 80% nominal vs 58% true (one-sided exact binomial, alpha 0.05) ==")
    low = [(n, round(cov_power(n)[0], 4)) for n in range(20, 200) if cov_power(n)[0] < 0.83]
    print("n in 20..199 with power < 0.83:", low[-5:], "; first n after which all >= 0.83:", max(n for n, _ in low) + 1)
    for n in (33, 34, 35):
        print(f"n={n}: power {cov_power(n)[0]:.4f} (reject if misses >= {cov_power(n)[1]})")

    print("== BettingEProcess (cap 0.5/max(m,1-m)) run of consecutive x=1 at m=1/2 ==")
    def bet_path(xs, m=0.5, c=0.5):
        lw, n, s, ss, out = 0.0, 0, 0.0, 0.0, []
        for x in xs:
            mu = (s + m) / (n + 1); var = max((ss + m * m) / (n + 1) - mu * mu, 1e-4)
            lam = min(max((mu - m) / var, 0.0), c / max(m, 1 - m))
            lw += math.log1p(lam * (x - m)); n, s, ss = n + 1, s + x, ss + x * x
            out.append(math.exp(lw))
        return out
    p = bet_path([1.0] * 16)
    for thr in (20, 40, 100):
        print(f"consecutive informative mismatches to reach e >= {thr}: {next(i + 1 for i, e in enumerate(p) if e >= thr)}")
    print("path:", [round(e, 2) for e in p[:14]])

    print("== h0 debit KAT ==")
    h0, floor = F(15, 100), F(5, 100)
    d1 = (h0 - floor) / 2
    print(f"h0 {h0} -> default debit {d1} -> h0 {h0 - d1}; next default debit {(h0 - d1 - floor) / 2}; "
          f"a declared 6/100 debit at h0 {h0 - d1} leaves {h0 - d1 - F(6, 100)} < {floor}: refuse 490")

    print("== A2 negative KAT: q = 0.8, prior P(present) = 0.3 ==")
    q, pr = F(8, 10), F(3, 10)
    post = pr * (1 - q) / (pr * (1 - q) + (1 - pr))
    print(f"posterior P(present | A2 nothing found) = {post} = {float(post):.4f}")

    print("== Conflict law KAT: 1,000 t lot, 95% half-widths 3% and 4% ==")
    ha, hb = 30.0, 40.0
    print(f"union bound {ha + hb:.0f} t; registered-independent RSS {math.hypot(ha, hb):.0f} t")
    z = 1.959964
    for r in (1.0, 4 / 3):
        # honest Gaussian pair, independent: P(|a-b| > ha+hb)
        sa, sb = ha / z, hb / z
        print(f"P(false conflict | independent normal) union {2 * (1 - 0.5 * (1 + math.erf((ha + hb) / math.hypot(sa, sb) / math.sqrt(2)))):.4f}, "
              f"RSS {2 * (1 - 0.5 * (1 + math.erf(math.hypot(ha, hb) / math.hypot(sa, sb) / math.sqrt(2)))):.4f}")
        break

    print("== Missing-slot KAT: span s = 1, block d = (0.2, 0.1, -0.1, missing) ==")
    d = [0.2, 0.1, -0.1, -1.0]
    mean = sum(d) / 4
    x = (mean + 1) / 2
    print(f"block mean d {mean:.3f}; x = {x:.3f}; down-arm (reference beats author) imputes +s: "
          f"x_down = {(sum([0.2, 0.1, -0.1, 1.0]) / 4 + 1) / 2:.3f} on the down arm's 1 - x scale = {1 - (sum([0.2, 0.1, -0.1, 1.0]) / 4 + 1) / 2:.3f}")

    print("== Staleness KAT: TTPT bimonthly (61 d), lag 27-88 d; LDAF quarterly (92 d), lag 58-150 d ==")
    for name, cad, hi in (("TTPT", 61, 88), ("LDAF", 92, 150), ("BCTS auctions (weekly, lag 14 d) [U]", 7, 14)):
        print(f"{name}: max_age = cadence + lag.hi = {cad + hi} d")

    print("== FMT-CLAIM-1 fan-in bound: 64 inputs x (32 B id + 1 B edge kind) ==")
    print(64 * 33, "bytes of inline inputs at the bound")

    print("== BD-274 fixture: Coverage BlockPair at nominal m = 0.8, every block's coverage x = 0.5 ==")
    up = bet_path([0.5] * 60, m=0.8)            # H0 mean(x) <= 0.8: never bets
    down = bet_path([0.5] * 60, m=0.2)          # H0 mean(1 - x) <= 0.2 on 1 - x = 0.5
    wrong = bet_path([0.5] * 60, m=0.8)         # down arm built at m instead of 1 - m, fed 1 - x = 0.5
    e = [(a + b) / 2 for a, b in zip(up, down)]
    first = next(i + 1 for i, v in enumerate(e) if v >= 100)
    print(f"correct pair alarms (e >= 100) at block {first}; e at 24 blocks {e[23]:.2f}; wrong down arm max {max(wrong):.3f}")

    print("== BD-286 weight KAT: two members, prior 1/2 each, A worse by 0.05 per block over 40 blocks ==")
    wa, wb = 0.5 * math.exp(-40 * 0.025), 0.5 * math.exp(40 * 0.025)
    print(f"w_A = {wa / (wa + wb):.4f} (floor 0.05 not binding)")


def section_cal_foil():
    print("######## cal_foil: GATE-CAL-01 with the foil leg; the R that restores 0.95")
    import math

    def lpmf(n, k, p):
        return math.lgamma(n + 1) - math.lgamma(k + 1) - math.lgamma(n - k + 1) + k * math.log(p) + (n - k) * math.log1p(-p)

    def prob(n, a, b, p):
        return sum(math.exp(lpmf(n, k, p)) for k in range(max(a, 0), min(b, n) + 1))

    for R in (370, 400, 450, 500, 550, 600):
        a, b, f = math.ceil(0.75 * R), math.floor(0.85 * R), math.ceil(0.70 * R) - 1
        st, null = prob(R, a, b, 0.80), prob(R, a, b, 0.70)
        for foil in (0.62, 0.65):
            fo = prob(R, 0, f, foil)
            print(f"R={R} band [{a},{b}] foil<= {f}: stack {st:.4f}, foil({foil}) {fo:.4f}, whole gate {(st * fo) ** 3:.4f}, "
                  f"P(pass|0.70) {null:.4f}")

    def gate(R, foil=0.65):
        return (prob(R, math.ceil(.75 * R), math.floor(.85 * R), .80) * prob(R, 0, math.ceil(.70 * R) - 1, foil)) ** 3
    fails = [R for R in range(370, 601) if gate(R) < 0.95]
    print(f"foil 0.65: last R <= 600 with whole gate < 0.95 is {max(fails)}; at R = 500 the gate passes with "
          f"{gate(500):.4f} and P(pass | 0.70) = {prob(500, 375, 425, 0.70):.4f}")
    for R in (370, 500):
        w = 3 * R + 2000
        print(f"R={R}: {w} worlds x 10 arm-eq x 4.30 core-s = {w * 43 / 3600:.1f} core-h, {w * 43 / 36 / 60:.0f} min on 36 cores")


if __name__ == "__main__":
    section_exact()
    section_kats()
    section_cal_foil()
