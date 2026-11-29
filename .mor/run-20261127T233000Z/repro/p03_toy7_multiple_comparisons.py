#!/usr/bin/env python3
"""TOY (P03-ADV-gym-exploits, run 20261127T233000Z).

Scorer multiple-comparison gaming and its defeat by a confirmation lane with alpha spending alpha_i = alpha/[i(i+1)]
(robotics plan §24.13; MOR_CASE E088-E089), plus the boundary of that defence (it is relative to the generator).
Noise anchors are taken from Toy 3 output (labelled DERIVED): per-seed SD of the paired NPV gain of a timing policy
vs fixed rotation was ~18.3 pp for one stand (SE 0.29 pp at n=4000) and ~8.4 pp for a regulated owner
(SE 0.42 pp at n=400). ALL OTHER INPUTS ARE ASSUMPTIONS. Run: python3 -I p03_toy7_multiple_comparisons.py
"""
import math, random
from statistics import NormalDist
N01 = NormalDist()
rng = random.Random(5)

SD_OWNER = 0.42 * math.sqrt(400)        # DERIVED from Toy 3 (pp)
SD_STAND = 0.29 * math.sqrt(4000)       # DERIVED from Toy 3 (pp)
ALPHA, N_SEEDS = 0.05, 10
se = SD_OWNER / math.sqrt(N_SEEDS)
z05 = N01.inv_cdf(1 - ALPHA)
print("TOY 7 — multiple comparisons (assumptions in header)")
print(f"  per-seed SD of paired gain: owner {SD_OWNER:.1f} pp, stand {SD_STAND:.1f} pp; fixed held-out set of "
      f"{N_SEEDS} seeds -> SE {se:.2f} pp (owner)")
REPS = 20000
for k in (1, 14, 50, 200):
    best = [max(rng.gauss(0, se) for _ in range(k)) for _ in range(REPS // (1 if k < 50 else 4))]
    p_any = sum(b > z05 * se for b in best) / len(best)
    print(f"  {k:3d} null submissions to one fixed held-out set: mean best reported 'improvement' "
          f"{sum(best)/len(best):+.2f} pp; P(at least one 'significant' at 5%) {100*p_any:.1f}% "
          f"(independence formula {100*(1-(1-ALPHA)**k):.1f}%)")

# confirmation lane: request i spends alpha_i on FRESH draws; count campaigns with any false promotion
CAMPAIGNS, REQS = 20000, 200
thr = [N01.inv_cdf(1 - ALPHA / (i * (i + 1))) for i in range(1, REQS + 1)]
false_any = sum(any(rng.gauss(0, 1) > thr[i] for i in range(REQS)) for _ in range(CAMPAIGNS)) / CAMPAIGNS
print(f"  confirmation lane, {REQS} null requests per campaign, fresh draws, alpha_i = alpha/[i(i+1)]: "
      f"P(any false promotion) {100*false_any:.2f}% (bound {100*ALPHA*REQS/(REQS+1):.2f}%)")

# cost of a retry in sealed worlds: seeds for 80% power to detect a true +2 pp owner-level gain
DELTA, zb = 2.0, N01.inv_cdf(0.80)
for i in (1, 10, 100):
    za = N01.inv_cdf(1 - ALPHA / (i * (i + 1)))
    n = ((za + zb) * SD_OWNER / DELTA) ** 2
    print(f"  request {i:3d}: alpha_i {ALPHA/(i*(i+1)):.2e} -> ~{math.ceil(n)} sealed owner-worlds for 80% power at +{DELTA} pp")

# boundary: a generator artefact passes the lane. Toy 3, setting sd 0.30 / half-life 1.5: OU gain +19.64%
# (z 24.5 at 2000 seeds) and RW gain -14.39%. Per-seed SD under OU = 19.64/24.5*sqrt(2000).
sd_ou = 19.64 / 24.5 * math.sqrt(2000)
z256 = 19.64 / (sd_ou / math.sqrt(256))
i_max = max(i for i in range(1, 10 ** 6, 1) if N01.inv_cdf(1 - ALPHA / (i * (i + 1))) < z256) if z256 > z05 else 0
print(f"  boundary: OU-exploiting timing policy on 256 fresh OU worlds: z ~ {z256:.1f} -> promoted at every request index "
      f"checked (searched up to {i_max:,}); the same policy loses ~14% under the RW generator. The lane bounds false promotion "
      f"relative to the sealed generator, not relative to forests.")
