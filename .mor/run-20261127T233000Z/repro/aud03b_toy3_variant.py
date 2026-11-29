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
# Lines above are copied verbatim from p03_toy3_price_models.py lines 1-52 (model, path(), stand_value(), paired()).
print("AUD03b TOY3 VARIANTS")


def owner_run(theta, share, seed, years=80, eta=1.0, cap=None):
    """Verbatim copy of the original owner_run (lines 67-89), plus an optional annual harvest cap in multiples
    of normal harvest (cap=None reproduces the original). Under a cap the oldest eligible stands are cut first."""
    rng = random.Random(seed)
    m = path("OU", years + 1, rng)
    per = 1.0 / RSTAR
    ages = {a: per for a in range(1, RSTAR + 1)}
    Hn = per * Y(RSTAR); npv = 0.0
    for t in range(1, years + 1):
        cut = {}
        for a, ac in ages.items():
            if theta is None:
                if a >= RSTAR: cut[a] = ac
            elif a >= HI or (a >= LO and m[t] >= theta): cut[a] = ac
        if cap is not None and theta is not None:
            room = cap * Hn; capped = {}
            for a in sorted(cut, reverse=True):
                take = min(cut[a], room / Y(a)) if Y(a) > 0 else cut[a]
                if take > 1e-15: capped[a] = take; room -= take * Y(a)
                if room <= 1e-12: break
            cut = capped
        H = sum(ac * Y(a) for a, ac in cut.items())
        price = max(0.2, m[t] * (1 - eta * share * (H / Hn - 1)))
        npv += (sum(ac * V(a) for a, ac in cut.items()) * price - C_REFOR * sum(cut.values())) / (1 + r) ** t
        new = {}
        for a, ac in ages.items():
            left = ac - cut.get(a, 0.0)
            if left > 1e-12: new[a + 1] = new.get(a + 1, 0.0) + left
        new[1] = new.get(1, 0.0) + sum(cut.values())
        ages = new
    tv = sum(ac * ((V(a) + LEV) if a >= RSTAR else (V(RSTAR) + LEV) / (1 + r) ** (RSTAR - a)) for a, ac in ages.items())
    return npv + tv / (1 + r) ** years


def owner_gain(theta, share, eta=1.0, cap=None, seeds=range(500, 800)):
    g = []
    for s in seeds:
        f = owner_run(None, share, s, eta=eta)
        g.append((owner_run(theta, share, s, eta=eta, cap=cap) - f) / f)
    mu = sum(g) / len(g); se = math.sqrt(sum((x - mu) ** 2 for x in g) / (len(g) - 1) / len(g))
    return 100 * mu, 100 * se


SIG_S, HALF = 0.30, 1.5
PHI = 0.5 ** (1 / HALF); S = SIG_S * math.sqrt(1 - PHI ** 2)
th = max((t / 100 for t in range(90, 161, 2)), key=lambda x: paired("OU", x, range(1, 1001))[0])
print(f"setting sd 0.30 / half-life 1.5, theta {th:.2f} (original reports theta 1.24)")
mu, se = owner_gain(th, 0.02, eta=1.0)
print(f"(0) reproduction: share 0.02, eta 1.0: {mu:+.2f}% (SE {se:.2f}) (original -5.38%)")
print("(1) price-flexibility sensitivity of the market-impact sign flip (same untuned policy):")
for eta in (0.1, 0.25, 0.5, 1.0):
    row = []
    for share in (0.0, 0.005, 0.01, 0.02, 0.05, 0.10):
        mu, se = owner_gain(th, share, eta=eta)
        row.append(f"share {share:.3f}: {mu:+6.2f}%")
    print(f"    eta {eta:4.2f}: " + "; ".join(row))
print("(2) harvest-capacity cap (price-taker, share 0): timing-policy gain vs fixed")
for cap in (1.25, 1.5, 2.0, 3.0, None):
    mu, se = owner_gain(th, 0.0, cap=cap)
    print(f"    cap {'none' if cap is None else f'{cap:.2f}x normal'}: {mu:+.2f}% (SE {se:.2f})")
SIG_S, HALF = 0.20, 3.0
PHI = 0.5 ** (1 / HALF); S = SIG_S * math.sqrt(1 - PHI ** 2)
th2 = max((t / 100 for t in range(90, 151, 2)), key=lambda x: paired("OU", x, range(1, 2001))[0])
mu, se = owner_gain(th2, 0.0, seeds=range(500, 900))
print(f"(3) default setting sd 0.20 / half-life 3.0 (theta {th2:.2f}), price-taker owner: {mu:+.2f}% (SE {se:.2f}) "
      f"(original prints -0.17%)")
