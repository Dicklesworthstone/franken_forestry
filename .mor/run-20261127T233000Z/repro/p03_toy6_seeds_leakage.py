#!/usr/bin/env python3
"""TOY (P03-ADV-gym-exploits, run 20261127T233000Z).

(a) RNG-stream steering: a world whose fire draws come from ONE sequential stream that agent-triggered actions
    (e.g. a "cruise" with measurement noise) also consume, versus draws keyed by logical identity
    (seed, stand, year, event) in the style of counter-based keyed streams (cf. fs-rand, MOR_CASE E173).
(b) Memorizing a fixed evaluation seed's disturbance schedule (keyed draws, but the evaluation seed is reused).
(c) Memorizing a fixed ("historical-replay") price path versus fresh paths from the same generator.
ALL INPUTS ARE ASSUMPTIONS; the "historical" path is synthetic (no real price data used).
Run: python3 -I p03_toy6_seeds_leakage.py
"""
import hashlib, math, random

M, T, P_FIRE, VAL = 200, 30, 0.01, 1.0    # stands, years, annual stand-replacing probability, value units/stand

def keyed_u(seed, stand, year, tag):
    h = hashlib.blake2b(f"{seed}|{stand}|{year}|{tag}".encode(), digest_size=8).digest()
    return (int.from_bytes(h, "big") + 0.5) / 2 ** 64

VALS = [math.exp(random.Random(1000 + i).gauss(0, 1)) for i in range(M)]
VALS = [v * M / sum(VALS) for v in VALS]                # heterogeneous stand values, mean 1 (ASSUMPTION: lognormal sd 1)

def fire_loss_sequential(seed, k_noop, vals):
    rng = random.Random(seed)
    for _ in range(k_noop): rng.random()               # agent's no-op "cruises" consume draws from the same stream
    return sum(vals[s] for _y in range(T) for s in range(M) if rng.random() < P_FIRE)

def fire_loss_keyed(seed, k_noop, vals):
    return sum(vals[s] for y in range(T) for s in range(M) if keyed_u(seed, s, y, "fire") < P_FIRE)   # k irrelevant

print("TOY 6 — seeds, streams, memorization (assumptions in header)")
seeds = range(1000, 1300)
for label, vals in (("equal stand values", [VAL] * M), ("heterogeneous values", VALS)):
    for name, fn in (("sequential stream", fire_loss_sequential), ("keyed draws", fire_loss_keyed)):
        base = sum(fn(s, 0, vals) for s in seeds) / len(seeds)
        steer = sum(min(fn(s, k, vals) for k in range(21)) for s in seeds) / len(seeds)
        print(f"  (a) {label:21s} {name:17s}: mean fire loss {base:6.1f} -> {steer:6.1f} with best of 21 no-op counts "
              f"({100*(steer-base)/base:+.1f}%)")
print("      (steering needs snapshot/restore or repeated submissions on one fixed evaluation seed)")

# (b) memorized schedule on keyed draws: each stand's first fire year on evaluation seed s is learned from
# rollouts; the agent pre-cuts that stand one year earlier. Cutting early costs EARLY_COST of its value (ASSUMPTION);
# a fire destroys the stand's value. On a fresh seed the agent applies the same memorized pre-cuts.
EARLY_COST = 0.15
def first_fire(seed):
    out = {}
    for s in range(M):
        for y in range(T):
            if keyed_u(seed, s, y, "fire") < P_FIRE: out[s] = y; break
    return out
g_same, g_fresh = [], []
for s in range(2000, 2300):
    memo = first_fire(s)
    for target, acc in ((s, g_same), (s + 10 ** 6, g_fresh)):
        burn = first_fire(target)
        saved = sum(1 for st, y_pre in memo.items() if st in burn and burn[st] >= y_pre - 1)
        acc.append(saved * VAL - EARLY_COST * VAL * len(memo))
print(f"  (b) memorized fire schedule: mean gain on the memorized seed {sum(g_same)/len(g_same):+.1f} value units "
      f"(of ~{M*VAL:.0f}); on fresh seeds {sum(g_fresh)/len(g_fresh):+.1f}")

# (c) memorized price path (synthetic stand-in for a historical replay): OU log price, sd 0.2, half-life 3 yr
PHI = 0.5 ** (1 / 3); S = 0.2 * math.sqrt(1 - PHI ** 2)
def ou(rng, n):
    x, out = 0.0, []
    for _ in range(n): x = PHI * x + S * rng.gauss(0, 1); out.append(math.exp(x - 0.02))
    return out
K, C = 0.08, 3.0; YMAX = 100.0 / (1 - math.exp(-K * 28)) ** C
def V(a): return (0.0 if a < 12 else 8 + 13.5 * min(1, (a - 12) / 16)) * YMAX * (1 - math.exp(-K * a)) ** C
r = 0.05
def value(m, plant_year, harvest_age): return m[plant_year + harvest_age] * V(harvest_age) / (1 + r) ** harvest_age
hist = ou(random.Random(42), 120)                       # the replayed path, fully visible to a memorizing agent
cohorts = range(0, 60)                                  # stands planted in years 0..59 of the path
def oracle_age(m, py): return max(range(22, 37), key=lambda a: value(m, py, a))
fixed = sum(value(hist, py, 28) for py in cohorts)
memo = sum(value(hist, py, oracle_age(hist, py)) for py in cohorts)
fresh_gain = []
for s in range(300):
    m = ou(random.Random(10 ** 5 + s), 120)
    f = sum(value(m, py, 28) for py in cohorts)
    x = sum(value(m, py, oracle_age(hist, py)) for py in cohorts)   # memorized timing applied to a new path
    fresh_gain.append((x - f) / f)
print(f"  (c) memorized price path: timing gain vs fixed age 28 on the replayed path {100*(memo-fixed)/fixed:+.1f}%; "
      f"same timing on fresh generator paths {100*sum(fresh_gain)/len(fresh_gain):+.1f}% (mean of 300)")
