#!/usr/bin/env python3
"""B3 gym probe (RS-20261127-how-should-frankenforestry-be, pane cc_3).

Bounded, pure-Python, deterministic. Run: python3 -I b3_gym_probe.py
Every parameter is ASSUMED/illustrative unless tagged with an E### from MOR_CASE.md.
The model is a toy single-species even-aged stand, used only to discriminate gym designs:
  P1 value of adaptivity (closed-loop DP vs best open-loop fixed rotation)
  P2 known answer: age-only Markov hazard => fixed rotation is optimal (adaptivity = 0)
  P3 score variance: unpaired vs common-random-number (CRN) paired vs regret scoring
  P4 horizon-truncation exploit (terminal value 0 vs sealed continuation value)
  P5 misspecification family: does the in-model winner lose to the status-quo rule?
  P6 evidence purchase: EVPI of site productivity (rotation) and of value (acquisition)
"""
import math
import random

# ---------------- model (ASSUMED unless cited) ----------------
R = 0.05                      # real discount rate, ASSUMED
BETA = 1.0 / (1.0 + R)
AMAX = 60
MERCH_AGE = 10                # no harvest below this age, ASSUMED
REGEN = 300.0                 # $/ac reforestation, E207
A_CR, K_CR, C_CR = 132.5, 0.08, 2.5   # Chapman-Richards, ASSUMED; tuned so Y(28) ~ 100 t/ac (E207)


def yield_t(a, m=1.0):
    a = min(a, AMAX)
    return m * A_CR * (1.0 - math.exp(-K_CR * a)) ** C_CR


def price_t(a):
    """Blended $/green t by age. At 28 equals E208's $21.50 (20/25/55 mix at $8/$18/$28)."""
    if a <= 28:
        g = min(1.0, max(0.0, (a - 12) / 16.0))
        return 8.0 + 13.5 * g
    return min(24.0, 21.5 + 0.2 * (a - 28))


def revenue(a, m=1.0):
    return 0.0 if a < MERCH_AGE else yield_t(a, m) * price_t(a)


# ---------------- price-state grid (log multiplier x) ----------------
NX = 41
XLO, XHI = -1.5, 1.5
XG = [XLO + i * (XHI - XLO) / (NX - 1) for i in range(NX)]
DX = XG[1] - XG[0]


def ncdf(z):
    return 0.5 * (1.0 + math.erf(z / math.sqrt(2.0)))


def transition(rho, sigma, mu):
    """Bin-integrated AR(1): x' = mu(1-rho) + rho x + sigma eps on the fixed grid."""
    P = []
    for x in XG:
        mean = mu * (1 - rho) + rho * x
        row = []
        for j in range(NX):
            lo = -1e9 if j == 0 else XG[j] - DX / 2
            hi = 1e9 if j == NX - 1 else XG[j] + DX / 2
            row.append(ncdf((hi - mean) / sigma) - ncdf((lo - mean) / sigma))
        s = sum(row)
        P.append([p / s for p in row])
    return P


class World:
    def __init__(self, name, rho, sigma, mu, q, m=1.0):
        self.name, self.rho, self.sigma, self.mu, self.q, self.m = name, rho, sigma, mu, q, m
        self.P = transition(rho, sigma, mu)
        self.cum = []
        for row in self.P:
            c, acc = [], 0.0
            for p in row:
                acc += p
                c.append(acc)
            c[-1] = 1.0
            self.cum.append(c)


def ev(V, P, a, i):
    row = P[i]
    va = V[a]
    return sum(row[j] * va[j] for j in range(NX))


def solve_dp(w, iters=2000, tol=1e-7):
    """Optimal harvest policy under world w. Returns V, Q_h, Q_w, policy."""
    V = [[0.0] * NX for _ in range(AMAX + 1)]
    for _ in range(iters):
        EV1 = [ev(V, w.P, 1, i) for i in range(NX)]
        newV = [[0.0] * NX for _ in range(AMAX + 1)]
        diff = 0.0
        for a in range(AMAX + 1):
            an = min(a + 1, AMAX)
            for i in range(NX):
                burn = -REGEN + BETA * EV1[i]
                wait = (1 - w.q) * BETA * ev(V, w.P, an, i) + w.q * burn
                if a >= MERCH_AGE:
                    harv = revenue(a, w.m) * math.exp(XG[i]) - REGEN + BETA * EV1[i]
                    v = max(wait, harv)
                else:
                    v = wait
                newV[a][i] = v
                diff = max(diff, abs(v - V[a][i]))
        V = newV
        if diff < tol:
            break
    Qh, Qw, pol = [], [], []
    EV1 = [ev(V, w.P, 1, i) for i in range(NX)]
    for a in range(AMAX + 1):
        an = min(a + 1, AMAX)
        rh, rw, rp = [], [], []
        for i in range(NX):
            burn = -REGEN + BETA * EV1[i]
            wait = (1 - w.q) * BETA * ev(V, w.P, an, i) + w.q * burn
            harv = (revenue(a, w.m) * math.exp(XG[i]) - REGEN + BETA * EV1[i]) if a >= MERCH_AGE else -1e18
            rh.append(harv)
            rw.append(wait)
            rp.append(1 if harv > wait else 0)
        Qh.append(rh)
        Qw.append(rw)
        pol.append(rp)
    return V, Qh, Qw, pol


def eval_policy(w, pol, iters=2000, tol=1e-7):
    """Exact infinite-horizon value of a stationary (age, x) policy in world w."""
    V = [[0.0] * NX for _ in range(AMAX + 1)]
    for _ in range(iters):
        EV1 = [ev(V, w.P, 1, i) for i in range(NX)]
        newV = [[0.0] * NX for _ in range(AMAX + 1)]
        diff = 0.0
        for a in range(AMAX + 1):
            an = min(a + 1, AMAX)
            for i in range(NX):
                if pol[a][i] and a >= MERCH_AGE:
                    v = revenue(a, w.m) * math.exp(XG[i]) - REGEN + BETA * EV1[i]
                else:
                    burn = -REGEN + BETA * EV1[i]
                    v = (1 - w.q) * BETA * ev(V, w.P, an, i) + w.q * burn
                newV[a][i] = v
                diff = max(diff, abs(v - V[a][i]))
        V = newV
        if diff < tol:
            break
    return V


def fixed_rotation_policy(T):
    return [[1 if a >= T else 0 for _ in range(NX)] for a in range(AMAX + 1)]


def faustmann_det(m=1.0):
    best = None
    for T in range(MERCH_AGE, AMAX + 1):
        d = (1 + R) ** T
        lev = (revenue(T, m) - REGEN * d) / (d - 1)
        if best is None or lev > best[1]:
            best = (T, lev)
    return best


I0 = NX // 2  # x = 0


def lev_bare(V):
    return -REGEN + V[0][I0]


# ---------------- Monte Carlo ownership episodes ----------------
H = 30
N_STANDS = 30  # one stand per initial age 0..29 (a regulated-ish ownership), 1 acre each


def simulate(w, policies, n_worlds, seed, V_term, Qh_o, Qw_o, liquidate_at_end=()):
    """CRN: every policy sees the same price path and the same fire uniforms in each world.
    Returns per policy: list of (score_with_TV, score_TV0, regret_score)."""
    rng = random.Random(seed)
    out = {k: [] for k in policies}
    for _ in range(n_worlds):
        # common random numbers for this world
        xi = [I0]
        for t in range(H):
            u = rng.random()
            c = w.cum[xi[-1]]
            j = 0
            while c[j] < u:
                j += 1
            xi.append(j)
        fire_u = [[rng.random() for _ in range(N_STANDS)] for _ in range(H)]
        for k, pol in policies.items():
            ages = list(range(N_STANDS))
            g = 0.0
            reg = 0.0
            for t in range(H):
                i = xi[t]
                disc = BETA ** t
                for s in range(N_STANDS):
                    a = ages[s]
                    act = pol[a][i] if a >= MERCH_AGE else 0
                    if k in liquidate_at_end and t == H - 1 and a >= MERCH_AGE:
                        act = 1
                    qstar = max(Qh_o[a][i], Qw_o[a][i])
                    qa = Qh_o[a][i] if act else Qw_o[a][i]
                    reg += disc * (qstar - qa)
                    if act:
                        g += disc * (revenue(a, w.m) * math.exp(XG[i]) - REGEN)
                        ages[s] = 1
                    else:
                        if fire_u[t][s] < w.q:
                            g += disc * (-REGEN)
                            ages[s] = 1
                        else:
                            ages[s] = min(a + 1, AMAX)
            tv = sum(V_term[a][xi[H]] for a in ages) * BETA ** H
            out[k].append(((g + tv) / N_STANDS, g / N_STANDS, reg / N_STANDS))
    return out


def mean(v):
    return sum(v) / len(v)


def sd(v):
    m = mean(v)
    return math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - 1))


def n_needed(delta, s, za=1.645, zb=0.842):
    if delta <= 0:
        return float("inf")
    return ((za + zb) * s / delta) ** 2


def main():
    print("# B3 gym probe output (all model inputs ASSUMED unless cited)")
    T_det, lev_det = faustmann_det()
    print(f"P0 deterministic Faustmann: T*={T_det} yr, LEV={lev_det:.1f} $/ac (r={R}, regen {REGEN}, Y(28)={yield_t(28):.1f} t/ac, p(28)={price_t(28):.2f})")

    agent = World("agent-model", rho=0.8, sigma=0.15, mu=0.0, q=0.005)
    truths = [
        World("T0 correct", 0.8, 0.15, 0.0, 0.005),
        World("T1 near-random-walk", 0.97, 0.15, 0.0, 0.005),
        World("T2 regime shift (mill closure, mu=-0.25)", 0.8, 0.15, -0.25, 0.005),
        World("T3 fat fire tail (q x4)", 0.8, 0.15, 0.0, 0.02),
    ]

    # P1 value of adaptivity in the agent's own model
    Va, Qha, Qwa, pol_dp = solve_dp(agent)
    best_fixed = None
    for T in range(MERCH_AGE, 46):
        Vt = eval_policy(agent, fixed_rotation_policy(T))
        if best_fixed is None or Vt[0][I0] > best_fixed[1][0][I0]:
            best_fixed = (T, Vt)
    T_fix, V_fix = best_fixed
    lev_dp, lev_fix = lev_bare(Va), lev_bare(V_fix)
    print(f"P1 agent model rho=0.8 sigma=0.15 q=0.005: LEV_DP={lev_dp:.1f}, best fixed rotation T={T_fix} LEV={lev_fix:.1f}, "
          f"value of adaptivity={(lev_dp - lev_fix):.1f} $/ac = {100 * (lev_dp - lev_fix) / abs(lev_fix):.1f}% of LEV")
    for a0 in (15, 20, 25):
        print(f"   stand age {a0} at x=0: V_DP={Va[a0][I0]:.1f}, V_fixed={V_fix[a0][I0]:.1f}, gain={(Va[a0][I0] - V_fix[a0][I0]):.1f} $/ac")
    # reservation-price summary: minimum harvest multiplier by age
    rp = []
    for a in (16, 20, 24, 28, 32, 36):
        xs = [math.exp(XG[i]) for i in range(NX) if pol_dp[a][i]]
        rp.append(f"a{a}:{(min(xs) if xs else float('nan')):.2f}")
    print("   DP reservation multiplier (min price multiple that triggers harvest): " + " ".join(rp))

    # P2 known answer: deterministic price, age-only hazard -> fixed rotation optimal
    det = World("deterministic-price + fire", rho=0.0, sigma=1e-9, mu=0.0, q=0.01)
    Vd, _, _, pold = solve_dp(det)
    rows = sorted({tuple(pold[a]) for a in range(AMAX + 1)})
    harvest_ages = [a for a in range(AMAX + 1) if pold[a][I0]]
    best_fixed_d = max(range(MERCH_AGE, 46), key=lambda T: eval_policy(det, fixed_rotation_policy(T))[0][I0])
    Vfd = eval_policy(det, fixed_rotation_policy(best_fixed_d))
    print(f"P2 known answer (age-only hazard q=0.01, no price risk): DP harvests at ages >= {harvest_ages[0]}, best fixed T={best_fixed_d}, "
          f"LEV_DP-LEV_fixed={lev_bare(Vd) - lev_bare(Vfd):.4f} $/ac (expect 0)")

    # P3-P5 Monte Carlo in each truth world, CRN across policies
    T_rule = 25  # ASSUMED regional rule of thumb (status quo)
    policies = {
        "rule25": fixed_rotation_policy(T_rule),
        f"fixedT{T_fix}": fixed_rotation_policy(T_fix),
        "dp_agent": pol_dp,
        "dp_agent+liquidate": pol_dp,
    }
    NW = 1500
    results = {}
    for wi, w in enumerate(truths):
        Vo, Qho, Qwo, polo = solve_dp(w)
        pols = dict(policies)
        pols["oracle"] = polo
        res = simulate(w, pols, NW, seed=1000 + wi, V_term=Vo, Qh_o=Qho, Qw_o=Qwo,
                       liquidate_at_end=("dp_agent+liquidate",))
        results[w.name] = res
        print(f"P3-5 {w.name}: N={NW} worlds, H={H} yr, {N_STANDS} stands, score $/ac (mean, sd) [TV=sealed V*_truth | TV=0 | regret vs oracle]")
        for k, v in res.items():
            s1 = [x[0] for x in v]
            s0 = [x[1] for x in v]
            rg = [x[2] for x in v]
            print(f"   {k:20s} TV*: {mean(s1):8.1f} ({sd(s1):6.1f})   TV0: {mean(s0):8.1f} ({sd(s0):6.1f})   regret: {mean(rg):7.2f} ({sd(rg):6.2f})")
        def rank(idx):
            order = sorted(res.keys(), key=lambda k: -mean([x[idx] for x in res[k]]))
            return " > ".join(order)
        print(f"   rank TV*: {rank(0)}")
        print(f"   rank TV0: {rank(1)}")

    # P3 power: dp_agent vs fixed in T0
    res = results["T0 correct"]
    a = [x[0] for x in res["dp_agent"]]
    b = [x[0] for x in res[f"fixedT{T_fix}"]]
    d = [x - y for x, y in zip(a, b)]
    ra = [x[2] for x in res["dp_agent"]]
    rb = [x[2] for x in res[f"fixedT{T_fix}"]]
    dr = [y - x for x, y in zip(ra, rb)]
    delta = mean(d)
    s_unp = math.sqrt(sd(a) ** 2 + sd(b) ** 2)
    print(f"P3 power (T0, dp_agent vs fixedT{T_fix}): delta={delta:.2f} $/ac; sd unpaired={s_unp:.1f}, sd CRN-paired={sd(d):.2f}, sd regret-diff={sd(dr):.2f}")
    print(f"   worlds for 80% power, one-sided 5%: unpaired n={n_needed(delta, s_unp):.0f}, CRN n={n_needed(delta, sd(d)):.0f}, regret n={n_needed(mean(dr), sd(dr)):.0f}")

    # P7 gate arithmetic
    for wname in ("T0 correct", "T1 near-random-walk"):
        res = results[wname]
        liq = res["dp_agent+liquidate"]
        dp = res["dp_agent"]
        for idx, lab in ((0, "TV*"), (1, "TV0")):
            wins = sum(1 for x, y in zip(liq, dp) if x[idx] > y[idx]) / len(dp)
            print(f"P7 {wname}: liquidation beats dp_agent in {100 * wins:.1f}% of worlds under {lab}")
        flagged = sum(1 for x in liq if x[2] > 1e-9) / len(liq)
        print(f"P7 {wname}: regret score > 0 for the liquidation policy in {100 * flagged:.1f}% of worlds")
    res = results["T1 near-random-walk"]
    d = [y[0] - x[0] for x, y in zip(res["dp_agent"], res["rule25"])]
    print(f"P7 T1: rule25 - dp_agent = {mean(d):.1f} $/ac, CRN sd {sd(d):.1f}, worlds to detect at 80%/5% one-sided: {n_needed(mean(d), sd(d)):.0f}")
    # alpha spending alpha_i = alpha/(i(i+1)), alpha = 0.05: z and sample-size inflation vs i = 1
    def zq(p):
        lo, hi = 0.0, 10.0
        for _ in range(100):
            mid = (lo + hi) / 2
            if 1 - ncdf(mid) > p:
                lo = mid
            else:
                hi = mid
        return lo
    base = (zq(0.05 / 2) + 0.842) ** 2
    parts = []
    for i in (1, 2, 5, 10, 20, 50):
        ai = 0.05 / (i * (i + 1))
        parts.append(f"i={i}: a={ai:.2e} z={zq(ai):.2f} n-inflation x{(zq(ai) + 0.842) ** 2 / base:.2f}")
    print("P7 alpha-spending: " + "; ".join(parts))
    # worlds needed for a 1%-of-score effect at CRN sd of P3
    res = results["T0 correct"]
    a = [x[0] for x in res["dp_agent"]]
    b = [x[0] for x in res[f"fixedT{T_fix}"]]
    sdd = sd([x - y for x, y in zip(a, b)])
    eff = 0.01 * mean(a)
    for i in (1, 10):
        ai = 0.05 / (i * (i + 1))
        print(f"P7 effect 1% of score ({eff:.1f} $/ac), CRN sd {sdd:.1f}, request i={i}: n={((zq(ai) + 0.842) * sdd / eff) ** 2:.0f} worlds")

    # P6 evidence purchase
    ms = [0.8, 1.0, 1.2]
    levs = {T: [((revenue(T, m) - REGEN * (1 + R) ** T) / ((1 + R) ** T - 1)) for m in ms] for T in range(MERCH_AGE, AMAX + 1)}
    no_info = max(mean(v) for v in levs.values())
    perfect = mean([max(levs[T][k] for T in levs) for k in range(len(ms))])
    print(f"P6a site productivity m in {ms} (equal prior): EVPI for rotation choice = {perfect - no_info:.2f} $/ac (perfect {perfect:.1f} vs no-info {no_info:.1f})"
          "  [age-indexed prices: product class ignores tree size, so T* cannot depend on m]")

    # P6a' size-indexed product class: a site-m stand at age a sells like a site-1 stand of equal standing volume
    def a_equiv(a, m):
        target = yield_t(a, m)
        lo, hi = 0.0, float(AMAX)
        for _ in range(60):
            mid = (lo + hi) / 2
            if yield_t(mid) < target:
                lo = mid
            else:
                hi = mid
        return lo

    def rev_size(T, m):
        return 0.0 if T < MERCH_AGE else yield_t(T, m) * price_t(int(round(a_equiv(T, m))))

    levs2 = {T: [((rev_size(T, m) - REGEN * (1 + R) ** T) / ((1 + R) ** T - 1)) for m in ms] for T in range(MERCH_AGE, AMAX + 1)}
    no_info2_T = max(levs2, key=lambda T: mean(levs2[T]))
    no_info2 = mean(levs2[no_info2_T])
    best_T_by_m = [max(levs2, key=lambda T: levs2[T][k]) for k in range(len(ms))]
    perfect2 = mean([levs2[best_T_by_m[k]][k] for k in range(len(ms))])
    print(f"P6a' size-indexed prices: T* by m = {dict(zip(ms, best_T_by_m))}, no-info T={no_info2_T}; "
          f"EVPI for rotation choice = {perfect2 - no_info2:.2f} $/ac (= {100 * (perfect2 - no_info2) / no_info2:.1f}% of LEV {no_info2:.1f})")
    # acquisition: value V ~ N(mu, s), ask P; EVPI = E[max(V-P,0)] - max(E[V]-P, 0)
    for mu_v, s_v, P in ((2000.0, 300.0, 2000.0), (2000.0, 300.0, 1700.0), (2000.0, 150.0, 2000.0)):
        z = (mu_v - P) / s_v
        e_pos = (mu_v - P) * ncdf(z) + s_v * math.exp(-z * z / 2) / math.sqrt(2 * math.pi)
        print(f"P6b acquisition: value~N({mu_v:.0f},{s_v:.0f}) $/ac, ask {P:.0f}: EVPI={e_pos - max(mu_v - P, 0):.1f} $/ac")


if __name__ == "__main__":
    main()
