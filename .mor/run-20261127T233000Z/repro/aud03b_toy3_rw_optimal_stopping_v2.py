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
# Exact-as-practical optimal stopping under the martingale generator (v2 of aud03b_toy3_rw_optimal_stopping:
# Gauss-Hermite nodes, step renormalized so the discrete step is an exact martingale, fine grid, numpy interp).
import numpy as np
from numpy.polynomial.hermite_e import hermegauss
print("AUD03b RW optimal-stopping check v2 (toy-3 single-stand model; value (m V(a) + LEV)/(1+r)^a, LEV fixed)")
zn, wn = hermegauss(41); wn = wn / wn.sum()
for sig_s, half in ((0.20, 3.0), (0.30, 1.5), (0.10, 6.0)):
    phi = 0.5 ** (1 / half); s = sig_s * math.sqrt(1 - phi ** 2)
    c = -math.log(float(np.sum(wn * np.exp(s * zn))))          # exact discrete martingale: sum w e^{s z + c} = 1
    xs = np.linspace(-12 * s * math.sqrt(60), 12 * s * math.sqrt(60), 8001)
    Vv = {a: V(a) for a in range(0, 61)}
    def expect(W):
        return sum(w * np.interp(xs + s * z + c, xs, W) for z, w in zip(zn, wn))
    def rollback(W, steps):
        for _ in range(steps):
            W = expect(W) / (1 + r)
        return W
    Wf = rollback(np.exp(xs) * Vv[RSTAR] + LEV, RSTAR)
    fixed = float(np.interp(0.0, xs, Wf))
    closed = (V(RSTAR) + LEV) / (1 + r) ** RSTAR
    for lo, hi in ((LO, HI), (12, 60)):
        W = np.exp(xs) * Vv[hi] + LEV
        for a in range(hi - 1, lo - 1, -1):
            W = np.maximum(np.exp(xs) * Vv[a] + LEV, expect(W) / (1 + r))
        W = rollback(W, lo)
        opt = float(np.interp(0.0, xs, W))
        print(f"  sd {sig_s:.2f} hl {half}: window [{lo},{hi}]: optimal price-contingent {opt:,.3f}; fixed R* {fixed:,.3f} "
              f"(closed form {closed:,.3f}) -> max timing alpha under the martingale {100*(opt-fixed)/fixed:+.3f}%")
# Homogeneous control: same model with LEV term scaled by the current price (land value proportional to price,
# i.e. no establishment-cost non-homogeneity) -> the stopping rule should not depend on price; alpha should be ~0.
sig_s, half = 0.30, 1.5
phi = 0.5 ** (1 / half); s = sig_s * math.sqrt(1 - phi ** 2)
c = -math.log(float(np.sum(wn * np.exp(s * zn))))
xs = np.linspace(-12 * s * math.sqrt(60), 12 * s * math.sqrt(60), 8001)
def expect(W):
    return sum(w * np.interp(xs + s * z + c, xs, W) for z, w in zip(zn, wn))
Wf = np.exp(xs) * (V(RSTAR) + LEV)
for _ in range(RSTAR): Wf = expect(Wf) / (1 + r)
W = np.exp(xs) * (V(60) + LEV)
for a in range(59, 11, -1):
    W = np.maximum(np.exp(xs) * (V(a) + LEV), expect(W) / (1 + r))
for _ in range(12): W = expect(W) / (1 + r)
f0, o0 = float(np.interp(0.0, xs, Wf)), float(np.interp(0.0, xs, W))
print(f"  homogeneous control (LEV scaled by price), sd 0.30 hl 1.5, window [12,60]: alpha {100*(o0-f0)/f0:+.4f}%")
