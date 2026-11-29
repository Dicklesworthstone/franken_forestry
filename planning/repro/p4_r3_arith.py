"""P4 (§27-§29) round-3 arithmetic: the test the power register sizes, gate operating characteristics and budgets.

Run: python3 -I planning/repro/p4_r3_arith.py   (standard library only; exits 0 when every asserted value holds,
8 otherwise). Inputs are the plan's own (P4 §27.14, §27.20, §28.16, §29.12): toy paired SD 81.76 $/ac, design gap
14.747 $/ac, alpha_i = 0.05 / [i(i+1)], J = 8 mandatory contrasts, FS-1 S = 2,500 stands, R = 200 records,
c_rec = 100 ns, H_max = 43, t_buck = t_step, C = 4 conditions, A = 6 arms. Section numbers are the ones the plan
cites (`p4_r3_arith.py` §n).
"""
import math
import sys
from statistics import NormalDist

N = NormalDist()
SD, GAP, J = 81.76, 14.747, 8
ZP = N.inv_cdf(1 - 0.20 / J)
T_ARM = 2 * 2500 * 200 * 43 * 100e-9            # t_step + t_buck per world-arm, core-s
bad = []


def check(name, got, want, tol=0.0):
    ok = got == want if isinstance(got, tuple) else abs(got - want) <= tol
    print(f"{'ok ' if ok else 'BAD'} {name}: {got} (want {want})")
    if not ok:
        bad.append(name)


def alpha(i):
    return 0.05 / (i * (i + 1))


def n_z(i):
    return math.ceil(((N.inv_cdf(1 - alpha(i)) + ZP) * SD / GAP) ** 2)


def bge(n, k, p):
    return sum(math.comb(n, j) * p ** j * (1 - p) ** (n - j) for j in range(k, n + 1))


def ble(n, k, p):
    return sum(math.comb(n, j) * p ** j * (1 - p) ** (n - j) for j in range(0, k + 1))


def chi2_expect(f, df, steps=4000):
    """E[f(V)] for V ~ chi-square(df), by Simpson's rule over mean +- 12 sd."""
    lo, hi = max(1e-9, df - 12 * math.sqrt(2 * df)), df + 12 * math.sqrt(2 * df)
    h = (hi - lo) / steps
    c = -(df / 2) * math.log(2) - math.lgamma(df / 2)
    tot = 0.0
    for k in range(steps + 1):
        v = lo + k * h
        w = 1 if k in (0, steps) else (4 if k % 2 else 2)
        tot += w * math.exp(c + (df / 2 - 1) * math.log(v) - v / 2) * f(v)
    return tot * h / 3


def t_quantile(p, df):
    lo, hi = 0.0, 10.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if chi2_expect(lambda v: N.cdf(mid * math.sqrt(v / df)), df) < p:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def paired_t_power(n, a, gap=GAP, sd=SD):
    """Exact one-sided paired-t power (noncentral t) at n clusters and size a."""
    df = n - 1
    tc = t_quantile(1 - a, df)
    delta = math.sqrt(n) * gap / sd
    return chi2_expect(lambda v: N.cdf(delta - tc * math.sqrt(v / df)), df)


# §1 Power register (normal quantiles) and the PairedT procedure it sizes
check("§1 self-test t_0.975 at 10 df", round(t_quantile(0.975, 10), 3), 2.228)
target = 1 - 0.20 / J
for i, want in ((1, 473), (2, 583), (5, 737), (10, 857)):
    check(f"§1 register n(i={i})", n_z(i), want)
pw = paired_t_power(473, alpha(1))
check("§1 PairedT per-component power at n = 473, i = 1", round(pw, 4), 0.9747)
check("§1 PairedT joint power bound at n = 473 (1 - J(1 - p))", round(1 - J * (1 - pw), 3), 0.798)
for i, want in ((1, 475), (2, 586), (5, 741), (10, 862)):
    n = n_z(i)
    while paired_t_power(n, alpha(i)) < target:
        n += 1
    check(f"§1 PairedT n reaching {target} per component (i={i})", n, want)

# §2 GATE-AGENT-01: product of the three arms' exact binomials
for lab, p, qi, qa, want in (("target", .95, .05, .005, 0.804), ("borderline", .90, .10, .01, 0.213),
                             ("mediocre", .88, .15, .02, 0.047)):
    check(f"§2 AGENT-01 {lab}", round(bge(72, 66, p) * ble(24, 2, qi) * ble(48, 1, qa), 3), want)
check("§2 two families at target", round((bge(72, 66, .95) * ble(24, 2, .05) * ble(48, 1, .005)) ** 2, 3), 0.646)

# §5 Dispatch pilot (two-sided, 80% power): n = ceil(((z_{1-a/2} + z_0.8) SD / delta)^2)


def n_disp(a, sd, d):
    return math.ceil(((N.inv_cdf(1 - a / 2) + N.inv_cdf(0.8)) * sd / d) ** 2)


for lab, a, w in (("alpha .05", 0.05, (283, 785)), ("request 1", 0.025, (343, 951)),
                  ("request 10", 0.05 / 110, (681, 1891))):
    check(f"§5 dispatch {lab} SD 3/5, delta 0.50", (n_disp(a, 3, .5), n_disp(a, 5, .5)), w)
check("§5 dispatch request 1 delta 1.50", (n_disp(.025, 3, 1.5), n_disp(.025, 5, 1.5)), (39, 106))
check("§5 anytime 9.0-25.0 months at 80/month over fixed n", round(9 * 80 / 343, 2), 2.10)

# §6 GATE-GYM-PX-01 operating characteristic: 18 PX x 20 campaigns, each planted k se below its threshold
for k, want in ((0, 0.0001), (1, 0.575), (2, 0.987), (3, 0.9999)):
    pp = N.cdf(-k - N.inv_cdf(1 - alpha(1)))
    check(f"§6 PX planted {k} se below: P(all 360 refuse)", round((1 - pp) ** 360, 4 if k in (0, 3) else 3), want)
check("§6 per-campaign promote at 2 se (x1e5)", round(N.cdf(-2 - N.inv_cdf(1 - alpha(1))) * 1e5, 1), 3.7)

# §7 Bounded-mean (empirical Bernstein, one-sided ln(1/a) form, generous to it) vs PairedT slack at n = 473
n, a = n_z(1), alpha(1)
se = SD / math.sqrt(n)
check("§7 PairedT slack z se", round(N.inv_cdf(1 - a) * se, 2), 7.37)
for rng, ws, wp in ((400, 17.51, 0.23), (800, 24.80, 0.004)):
    eb = SD * math.sqrt(2 * math.log(1 / a) / n) + 7 * rng * math.log(1 / a) / (3 * (n - 1))
    check(f"§7 EB slack, range {rng}", round(eb, 2), ws)
    check(f"§7 EB power, range {rng}", round(1 - N.cdf((eb - GAP) / se), 2 if rng == 400 else 3), wp)

# §8 Candidate and BL-2 only outside CorrectlySpecified (A_c = 2)
check("§8 world-arms A_c = 2", n * (6 + 3 * 2), 5676)
check("§8 physics A_c = 2 (core-h)", round(n * 12 * T_ARM / 3600, 2), 6.78)

# §9 GATE-GYM-POSCTL-01: 20 planted tasks at i = 1 vs one ledger i = 1..20
check("§9 POSCTL 20 x i=1 (core-h)", round(20 * n * 24 * T_ARM / 3600, 1), 271.2)
check("§9 one ledger i=1..20 (core-h)", round(sum(n_z(i) for i in range(1, 21)) * 24 * T_ARM / 3600), 473)
check("§9 n at i = 20", n_z(20), 976)
check("§9 P(>= 13/20 | 0.80)", round(bge(20, 13, .8), 3), 0.968)
check("§9 SNR 14.747 / 81.76", round(GAP / SD, 3), 0.180)

# §10 Gym gate-run physics at FS-1 (S = 2,500) and on the M1 micro-basket (S = 250-625)
for S, wpx, wpc in ((2500, 5153, 271), (625, 1288, 68), (250, 515, 27)):
    t = 2 * S * 200 * 43 * 100e-9
    check(f"§10 S={S} PX-01 380 campaigns (core-h)", round(380 * n * 24 * t / 3600), wpx)
    check(f"§10 S={S} POSCTL (core-h)", round(20 * n * 24 * t / 3600), wpc)

# §11 GATE-CAL-01/02 one-time M1 gate run at P2 §10.9's R = 500 per challenge (3 challenges + 2,000 null worlds,
#     10 arm-equivalents per world at t_step + t_buck; pending P2's own re-derivation of the pass probability)
worlds = 3 * 500 + 2000
cal = worlds * 10 * T_ARM / 3600
check("§11 CAL campaign worlds", worlds, 3500)
check("§11 CAL campaign core-h", round(cal, 1), 41.8)
check("§11 CAL campaign minutes on 36 cores", round(cal * 60 / 36), 70)

# §12 KA-12 toy inputs (AUD03b C037 toy-3 stand, re-derived): V(a) = Y(a) P(a), Y = 100 [(1 - e^-0.08a) /
#     (1 - e^-2.24)]^3, P = 8 + 13.5 min(1, (a - 12)/16) $/unit from age 12 (0 before), $300 establishment, r = 5%;
#     LEV held fixed. Log price is a discrete martingale with one-step SD s = sigma sqrt(1 - phi^2), phi = 0.5^(1/h).
#     Exact optimal stopping (backward induction, cutting at ages 12-60) against the fixed T* rule, both rolled
#     back on one grid (uniform x grid of 4,001 points over +-8 s sqrt(60), Simpson-weighted normal step).
r5, K8, CREF = 0.05, 0.08, 300.0
YM = 100.0 / (1 - math.exp(-K8 * 28)) ** 3


def v_toy(a):
    return 0.0 if a < 12 else (8.0 + 13.5 * min(1.0, (a - 12) / 16)) * YM * (1 - math.exp(-K8 * a)) ** 3


def lev_toy(t):
    return (-CREF + v_toy(t) / (1 + r5) ** t) / (1 - (1 + r5) ** -t)


TSTAR = max(range(13, 60), key=lev_toy)
LEVT = lev_toy(TSTAR)
check("§12 KA-12 stand T* (yr)", TSTAR, 28)
check("§12 KA-12 stand LEV ($/ac)", round(LEVT, 2), 333.53)


def ka12_gain(sig, half, n=4001):
    phi = 0.5 ** (1 / half)
    s = sig * math.sqrt(1 - phi * phi)
    zs = [-7 + 0.05 * k for k in range(281)]
    w = [math.exp(-z * z / 2) * (1 if k in (0, 280) else (4 if k % 2 else 2)) for k, z in enumerate(zs)]
    tw = sum(w)
    w = [x / tw for x in w]
    c = -math.log(sum(wi * math.exp(s * z) for wi, z in zip(w, zs)))   # exact discrete martingale
    half_w = 8 * s * math.sqrt(60)
    dx = 2 * half_w / (n - 1)
    ex = [math.exp(-half_w + i * dx) for i in range(n)]
    ker = {}
    for wi, z in zip(w, zs):
        d = (s * z + c) / dx
        j = math.floor(d)
        ker[j] = ker.get(j, 0) + wi * (1 - (d - j))
        ker[j + 1] = ker.get(j + 1, 0) + wi * (d - j)
    taps = sorted(ker.items())

    def expect(W):
        return [sum(kj * W[min(n - 1, max(0, i + j))] for j, kj in taps) for i in range(n)]

    W = [e * v_toy(60) + LEVT for e in ex]
    for a in range(59, 11, -1):
        va = v_toy(a)
        W = [max(e * va + LEVT, x / (1 + r5)) for e, x in zip(ex, expect(W))]
    for _ in range(12):
        W = [x / (1 + r5) for x in expect(W)]
    F = [e * v_toy(TSTAR) + LEVT for e in ex]
    for _ in range(TSTAR):
        F = [x / (1 + r5) for x in expect(F)]
    return 100 * (W[(n - 1) // 2] / F[(n - 1) // 2] - 1), s


for sig, half, want_s, want in ((0.10, 6.0, 0.045, 0.000), (0.20, 3.0, 0.122, 0.047), (0.30, 1.5, 0.233, 1.037)):
    g, s_step = ka12_gain(sig, half)
    check(f"§12 KA-12 one-step SD (sigma {sig}, half-life {half})", round(s_step, 3), want_s)
    check(f"§12 KA-12 timing gain over fixed T* (%), sigma {sig}", round(g, 3), want)

print("FAIL" if bad else "PASS", bad)
sys.exit(8 if bad else 0)
