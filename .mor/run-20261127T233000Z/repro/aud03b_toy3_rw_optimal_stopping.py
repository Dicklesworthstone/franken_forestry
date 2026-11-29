#!/usr/bin/env python3
"""TOY (P03-ADV-gym-exploits, run 20261127T233000Z).

Price-model arbitrage: (a) a harvest-timing (reservation-price) policy tuned on a mean-reverting (OU) stumpage
price generator, evaluated on OU and on a martingale (random-walk) generator with the same one-step volatility;
(b) the same policy applied by a large owner with and without own-harvest market impact.
ALL INPUTS ARE ASSUMPTIONS. Seeds fixed. Run: python3 -I p03_toy3_price_models.py
"""
import math, random

R_DEFAULT, r = 28, 0.05
K, C = 0.08, 3.0
YMAX = 100.0 / (1 - math.exp(-K * 28)) ** C
def Y(a): return YMAX * (1 - math.exp(-K * a)) ** C
def P(a): return 0.0 if a < 12 else 8.0 + 13.5 * min(1.0, (a - 12) / 16)
def V(a): return P(a) * Y(a)
C_REFOR = 300.0
def lev(R): return (-C_REFOR + V(R) / (1 + r) ** R) / (1 - (1 + r) ** -R)
RSTAR = max(range(13, 60), key=lev)
LEV = lev(RSTAR)
LO, HI = RSTAR - 6, RSTAR + 8

SIG_S, HALF = 0.20, 3.0                     # OU stationary sd of log price, half-life (years) — ASSUMPTIONS
PHI = 0.5 ** (1 / HALF)
S = SIG_S * math.sqrt(1 - PHI ** 2)        # one-step innovation sd, shared by both generators

def path(kind, n, rng):
    x, out = 0.0, []
    for _ in range(n):
        e = rng.gauss(0, 1)
        if kind == "OU": x = PHI * x + S * e; out.append(math.exp(x - SIG_S ** 2 / 2))
        else:            x = x + S * e - S ** 2 / 2; out.append(math.exp(x))   # martingale, E[m_t] = 1
    return out

def stand_value(m, theta):
    """One stand planted at t=0; m[t] is the price multiplier in year t (age t). theta=None -> fixed R*."""
    for a in range(LO, HI + 1):
        if theta is None and a < RSTAR: continue
        if theta is None or m[a] >= theta or a == HI:
            return (m[a] * V(a) + LEV) / (1 + r) ** a
    raise RuntimeError

def paired(kind, theta, seeds):
    gains = []
    for s in seeds:
        m = path(kind, HI + 1, random.Random(s))
        f = stand_value(m, None); x = stand_value(m, theta)
        gains.append((x - f) / f)
    n = len(gains); mu = sum(gains) / n
    sd = math.sqrt(sum((g - mu) ** 2 for g in gains) / (n - 1))
    return mu, sd / math.sqrt(n), sum(g > 0 for g in gains) / n


# ======================= AUD03b additions (auditor variant; original file untouched) =======================
# Lines above are copied verbatim from p03_toy3_price_models.py lines 1-52.
# Question: under the martingale generator, how much can the BEST price-contingent harvest rule beat fixed R*
# in the toy-3 single-stand model (value (m*V(a) + LEV)/(1+r)^a, LEV fixed)? Exact optimal stopping by backward
# induction on a log-price grid, harvest window [LO, HI] as in the toy and also unrestricted [12, 60].
print("AUD03b RW optimal-stopping check (toy-3 single-stand model)")
NG, XW = 1201, 6.0
for sig_s, half in ((0.20, 3.0), (0.30, 1.5), (0.10, 6.0)):
    phi = 0.5 ** (1 / half); s = sig_s * math.sqrt(1 - phi ** 2)
    dx = 2 * XW * s * 12 / (NG - 1)
    xs = [-XW * s * 12 + i * dx for i in range(NG)]
    # 21-point discretized standard normal (z in [-3, 3], step 0.3, normalized weights) for one martingale step
    zs = [(-3.0 + 0.3 * k) for k in range(21)]
    ws = [math.exp(-z * z / 2) for z in zs]; sw = sum(ws); ws = [w / sw for w in ws]
    def interp(vals, x):
        j = (x - xs[0]) / dx
        if j <= 0: return vals[0]
        if j >= NG - 1: return vals[-1]
        i = int(j); f = j - i
        return vals[i] * (1 - f) + vals[i + 1] * f
    for lo, hi in ((LO, HI), (12, 60)):
        # value at age a (before decision), as function of log multiplier x; m = exp(x - drift-corrected)
        W = [math.exp(x) * V(hi) + LEV for x in xs]          # forced harvest at hi
        for a in range(hi - 1, lo - 1, -1):
            cont = []
            for x in xs:
                ev = sum(w * interp(W, x + s * z - s * s / 2) for z, w in zip(zs, ws))
                cont.append(ev / (1 + r))
            W = [max(math.exp(x) * V(a) + LEV, c) for x, c in zip(xs, cont)]
        # roll back from age lo to age 0 (no decision), starting price multiplier m0 = 1 (x = 0)
        for a in range(lo - 1, -1, -1):
            W = [sum(w * interp(W, x + s * z - s * s / 2) for z, w in zip(zs, ws)) / (1 + r) for x in xs]
        opt = interp(W, 0.0)
        fixed = (1.0 * V(RSTAR) + LEV) / (1 + r) ** RSTAR       # E[m_t] = 1 under the martingale
        Wf = [math.exp(x) * V(RSTAR) + LEV for x in xs]        # same grid/quadrature for the fixed rule
        for a in range(RSTAR - 1, -1, -1):
            Wf = [sum(w * interp(Wf, x + s * z - s * s / 2) for z, w in zip(zs, ws)) / (1 + r) for x in xs]
        fixed_dp = interp(Wf, 0.0)
        print(f"  sd {sig_s:.2f} hl {half}: window [{lo},{hi}]: optimal price-contingent value {opt:,.2f} vs fixed R* "
              f"{fixed_dp:,.2f} on the same grid (closed form {fixed:,.2f}) -> max timing alpha "
              f"{100*(opt-fixed_dp)/fixed_dp:+.3f}%")
