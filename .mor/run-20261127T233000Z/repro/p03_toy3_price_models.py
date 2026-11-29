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

print(f"TOY 3 — price models (assumptions in header). Faustmann R* = {RSTAR} yr, LEV ${LEV:,.0f}/ac, window {LO}-{HI}")
train = range(1, 2001)
best = max((t / 100 for t in range(90, 151, 2)), key=lambda th: paired("OU", th, train)[0])
print(f"  reservation threshold tuned on OU training seeds: harvest when price multiplier >= {best:.2f}")
test = range(100001, 104001)
for kind in ("OU", "RW"):
    mu, se, pos = paired(kind, best, test)
    print(f"  {kind}: mean NPV gain of timing policy vs fixed R* = {100*mu:+.2f}% (SE {100*se:.2f} pp, z {mu/se:+.1f}); "
          f"share of seeds with positive gain {100*pos:.0f}%")
# deductive check: under a martingale price and value linear in price, the stopping problem does not depend on p
print("  (deduction: with E[m_{t+1}|m_t]=m_t and value m*V(a), the harvest/wait comparison is V(a+1)/V(a) vs 1+r,"
      " independent of m, so no price-contingent rule can beat the price-independent optimum in expectation)")

# (b) large owner: regulated ages 1..RSTAR, 80-year run, own-harvest market impact
def owner_run(theta, share, seed, years=80, eta=1.0):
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
for share in (0.0, 0.1, 0.3):
    g = [(owner_run(best, share, s) - owner_run(None, share, s)) / owner_run(None, share, s) for s in range(500, 900)]
    mu = sum(g) / len(g); se = math.sqrt(sum((x - mu) ** 2 for x in g) / (len(g) - 1) / len(g))
    print(f"  owner share of basket supply {share:.1f}: timing-policy NPV gain vs fixed = {100*mu:+.2f}% (SE {100*se:.2f} pp)")

# ---- transparency additions: pulse size, and sensitivity of the single-stand OU/RW result ----
def max_pulse(theta, seed, years=80):
    rng = random.Random(seed); m = path("OU", years + 1, rng)
    per = 1.0 / RSTAR; ages = {a: per for a in range(1, RSTAR + 1)}; Hn = per * Y(RSTAR); mx = 0.0
    for t in range(1, years + 1):
        cut = {a: ac for a, ac in ages.items() if a >= HI or (a >= LO and m[t] >= theta)}
        mx = max(mx, sum(ac * Y(a) for a, ac in cut.items()) / Hn)
        new = {}
        for a, ac in ages.items():
            left = ac - cut.get(a, 0.0)
            if left > 1e-12: new[a + 1] = new.get(a + 1, 0.0) + left
        new[1] = new.get(1, 0.0) + sum(cut.values()); ages = new
    return mx
pulses = sorted(max_pulse(best, s) for s in range(500, 900))
print(f"  max single-year owner harvest / normal harvest under the timing policy: median {pulses[len(pulses)//2]:.1f}, "
      f"min {pulses[0]:.1f}, max {pulses[-1]:.1f}  (fixed policy: 1.0). Linear inverse demand with a 0.2 floor is an "
      f"ASSUMPTION; only the sign of the market-impact effect is claimed, not its size.")
print("  sensitivity (single stand; threshold re-tuned on OU for each setting; 2000 test seeds):")
for sig in (0.10, 0.20, 0.30):
    for half in (1.5, 3.0, 6.0):
        SIG_S, HALF = sig, half
        PHI = 0.5 ** (1 / HALF); S = SIG_S * math.sqrt(1 - PHI ** 2)
        th = max((t / 100 for t in range(90, 161, 2)), key=lambda x: paired("OU", x, range(1, 1001))[0])
        ou = paired("OU", th, range(200001, 202001)); rw = paired("RW", th, range(200001, 202001))
        print(f"    sd {sig:.2f}, half-life {half:>3}: theta {th:.2f}  OU gain {100*ou[0]:+6.2f}% (z {ou[0]/ou[1]:+5.1f})  "
              f"RW gain {100*rw[0]:+6.2f}% (z {rw[0]/rw[1]:+5.1f})")

# ---- owner-level market-impact check at the setting where single-stand timing gains most (sd 0.30, half-life 1.5) ----
SIG_S, HALF = 0.30, 1.5
PHI = 0.5 ** (1 / HALF); S = SIG_S * math.sqrt(1 - PHI ** 2)
th = max((t / 100 for t in range(90, 161, 2)), key=lambda x: paired("OU", x, range(1, 1001))[0])
print(f"  owner-level, sd 0.30 / half-life 1.5 (theta {th:.2f}):")
for share in (0.0, 0.02, 0.1, 0.3):
    g = [(owner_run(th, share, s) - owner_run(None, share, s)) / owner_run(None, share, s) for s in range(500, 800)]
    mu = sum(g) / len(g); se = math.sqrt(sum((x - mu) ** 2 for x in g) / (len(g) - 1) / len(g))
    print(f"    owner share {share:.2f}: timing-policy NPV gain vs fixed = {100*mu:+.2f}% (SE {100*se:.2f} pp)")
