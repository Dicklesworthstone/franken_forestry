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

# ======================= AUD03b additions (auditor variant; original file untouched) =======================
# Lines above are copied verbatim from p03_toy7_multiple_comparisons.py lines 1-19 (noise anchors, se, z05).
print("AUD03b TOY7 VARIANTS")
print(f"SD_OWNER {SD_OWNER:.2f} pp, SE on 10 seeds {se:.3f} pp, one-sided z05 {z05:.4f}")
# (1) The original draws each null submission's estimate independently. On ONE fixed held-out seed set, the
#     estimates of different null policies share seed noise. Model: est_j = se*(sqrt(rho)*Z_common + sqrt(1-rho)*Z_j).
REPS = 20000
for rho in (0.0, 0.5, 0.8):
    for k in (14, 50):
        hits = 0; tot = 0.0
        for _ in range(REPS):
            zc = rng.gauss(0, 1)
            b = max(se * (math.sqrt(rho) * zc + math.sqrt(1 - rho) * rng.gauss(0, 1)) for _ in range(k))
            tot += b; hits += b > z05 * se
        print(f"(1) rho {rho:.1f}, {k:2d} null submissions on one fixed set: mean best {tot/REPS:+.2f} pp; "
              f"P(any 'significant') {100*hits/REPS:.1f}%")
# (2) Fresh draws per submission but NO alpha spending (each tested at 5%): same as rho = 0 above, i.e. freshness
#     alone without spending does not fix multiplicity; spending is the operative part of the lane in this toy.
hits = sum(any(rng.gauss(0, 1) > z05 for _ in range(14)) for _ in range(REPS)) / REPS
print(f"(2) 14 null requests, fresh draws each, fixed 5% level (no spending): P(any false promotion) {100*hits:.1f}%")
