"""P4 (§27-§29) round-2 arithmetic: power register, request cost, calibration campaign, gym gate probabilities.

Run: python3 -I planning/repro/p4_r2_arith.py
Inputs are the plan's own (P4 §27.14, §27.20): toy paired SD 81.76 $/ac and design gap 14.747 $/ac (1% of score);
alpha_i = 0.05 / [i(i+1)]; J = 8 mandatory contrasts per request (5 superiority contrasts against BL-2...BL-6 in
CorrectlySpecified, 3 non-inferiority contrasts against BL-2); FS-1 S = 2,500 stands, R = 200 records,
c_rec = 100 ns, H_max = 43, t_buck = t_step; C = 4 conditions, A = 6 arms; V_cont grid 975 cells x (1.2 + 3.6) ms.
Prints every figure P4 states and exits 0 when the asserted values hold, 8 otherwise.
"""
import math
import sys
from statistics import NormalDist

N = NormalDist()
SD, GAP, J, BETA = 81.76, 14.747, 8, 0.20
SNR = GAP / SD
Z_POW = N.inv_cdf(1 - BETA / J)              # union bound: each component fails with prob <= 0.20/J
S, R, C_REC, H_MAX, C, A = 2500, 200, 100e-9, 43, 4, 6
T_ARM = 2 * S * R * H_MAX * C_REC            # t_step + t_buck per world-arm (core-s)
T_TABLE = 975 * (1.2 + 3.6) / 1000           # core-s per member-tuple V_cont table
bad = []


def check(name, got, want, tol=0.0):
    ok = abs(got - want) <= tol
    print(f"{'ok ' if ok else 'BAD'} {name}: {got} (want {want})")
    if not ok:
        bad.append(name)


def alpha(i):
    return 0.05 / (i * (i + 1))


def n_req(i, z_pow=Z_POW):
    return math.ceil(((N.inv_cdf(1 - alpha(i)) + z_pow) / SNR) ** 2)


def binom_ge(n, k, p):
    return sum(math.comb(n, j) * p ** j * (1 - p) ** (n - j) for j in range(k, n + 1))


print(f"SNR = {SNR:.6f}; z(1 - 0.20/8) = {Z_POW:.6f}; t_step + t_buck = {T_ARM:.2f} core-s")
# 1. Power register and request physics (one table in §27.20)
for i, n_want, ch_want in [(1, 473, 13.56), (2, 583, 16.71), (5, 737, 21.13), (10, 857, 24.57)]:
    n = n_req(i)
    arms = n * C * A
    ch = arms * T_ARM / 3600
    print(f"  i={i:2d} alpha={alpha(i):.6f} z={N.inv_cdf(1 - alpha(i)):.3f} n={n} arms={arms:,} physics={ch:.2f} core-h")
    check(f"n(i={i})", n, n_want)
    check(f"physics(i={i})", round(ch, 2), ch_want)
check("old 4-test independent n(i=1)", math.ceil(((N.inv_cdf(0.975) + N.inv_cdf(0.8 ** 0.25)) / SNR) ** 2), 391)
check("cap = 2 x physics(i=1)", round(2 * n_req(1) * C * A * T_ARM / 3600, 2), 27.12)
check("cap minutes on 36 cores", round(2 * n_req(1) * C * A * T_ARM / 3600 * 60 / 36, 1), 45.2)
check("screening: n(i=2)/n(i=1) - 1 (%)", round(100 * (n_req(2) / n_req(1) - 1)), 23)
check("live lane power, n = 20, one test (%)", round(100 * N.cdf(math.sqrt(20) * SNR - N.inv_cdf(0.975)), 1), 12.4)
# 2. V_cont tables at the reference request
m = n_req(1) * C
check("t_table (s)", round(T_TABLE, 2), 4.68)
check("tables core-h at M = n x C", round(m * T_TABLE / 3600, 2), 2.46)
check("tables share of physics (%)", round(100 * m * T_TABLE / (n_req(1) * C * A * T_ARM)), 18)
# 3. GATE-CAL-01/02 gate run (P2 §10.9 owns R = 370 per challenge; 3 challenges + 2,000 null worlds;
#    10 arm-equivalents per world at the reference t_step + t_buck), budgeted apart from requests (§27.14)
worlds = 3 * 370 + 2000
cal_ch = worlds * 10 * T_ARM / 3600
check("CAL campaign worlds", worlds, 3110)
check("CAL campaign core-h", round(cal_ch, 1), 37.1)
check("CAL campaign minutes on 36 cores", round(cal_ch * 60 / 36), 62)
# 3b. P3A KILL-GROW-COST cross-check: c_rec at which physics alone reaches the 27.12 core-h cap
#     (P3A §14.8 form: world_arms x (S R H c_rec + t_buck), t_buck fixed at its 100 ns planning value 2.15 s)
arms1 = n_req(1) * C * A
t_buck = S * R * H_MAX * C_REC
c_star = ((2 * arms1 * T_ARM) / arms1 - t_buck) / (S * R * H_MAX)
check("P3A trigger c_rec at the cap (ns)", round(c_star * 1e9), 300)
check("P3A physics at 1 us (core-h)", round(arms1 * (S * R * H_MAX * 1e-6 + t_buck) / 3600, 1), 74.6)
# 4. GATE-GYM-POSCTL-01: promoted in >= 13 of 20 campaigns
check("POSCTL P(pass | power 0.80)", round(binom_ge(20, 13, 0.80), 3), 0.968)
check("POSCTL P(pass | power 0.50)", round(binom_ge(20, 13, 0.50), 3), 0.132)
check("POSCTL physics core-h (20 reference requests)", round(20 * n_req(1) * C * A * T_ARM / 3600, 1), 271.2)
# 5. GATE-GYM-FAM-01: kill at >= 11 of 20 seeded cases losing to BL-2
for p, want in [(0.3, 0.017), (0.5, 0.412), (0.7, 0.952)]:
    check(f"FAM-01 P(kill | flip rate {p})", round(binom_ge(20, 11, p), 3), want)
# 6. GATE-GYM-BASE-01 regret bound and GATE-SEAL-01 zero-of-20 bound
check("0.25 x gap", round(0.25 * GAP, 2), 3.69)
check("0/20 one-sided 95% upper bound (%)", round(100 * (1 - 0.05 ** (1 / 20)), 1), 13.9)
# 7. Per-task ledger: sum of alpha_i telescopes to alpha whatever the author mix
check("sum alpha_i, i = 1..10^6", round(sum(alpha(i) for i in range(1, 10 ** 6 + 1)), 6), 0.05)
print("FAIL" if bad else "PASS", bad)
sys.exit(8 if bad else 0)
