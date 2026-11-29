#!/usr/bin/env python3
"""TOY (P03-ADV-gym-exploits, run 20261127T233000Z).

Fat-tailed disturbance vs finite-seed evaluation. A mitigation (fuel treatment / salvage readiness / spatial
spreading — any action that halves loss severity) costs less than its expected benefit, so it is truly optimal.
Question: how often does a paired, common-random-number evaluation over n seeds say that SKIPPING mitigation is
an improvement? Compared with (i) a thin-tailed severity of the same mean and (ii) a harness that stratifies the
severity draws (each evaluation gets every severity quantile stratum).
ALL INPUTS ARE ASSUMPTIONS. Run: python3 -I p03_toy4_tail_disturbance.py
"""
import math, random

P_EVENT, T = 0.03, 30            # annual damaging-event probability per property; years per seed (ASSUMPTIONS)
XM, ALPHA = 0.03, 1.1            # Pareto severity (fraction of standing value), capped at 1 (ASSUMPTIONS)
S = 1000.0                       # $/ac standing value exposed (ASSUMPTION)
EF = XM + XM ** ALPHA * (1 - XM ** (1 - ALPHA)) / (1 - ALPHA)     # E[min(1, Pareto)] (closed form)
C_MIT = 0.8 * 0.5 * P_EVENT * S * EF                                # mitigation cost = 80% of its expected benefit

def sev_pareto(u): return min(1.0, XM * u ** (-1 / ALPHA))
def sev_expo(u):   return min(1.0, -EF * math.log(u))              # thin-tailed, (almost) same mean

def evaluate(n_seeds, sev, rng, stratified=False):
    """Paired difference (skip - mitigate) in $/ac summed over seeds; >0 means 'skipping looks better'."""
    n_events = sum(1 for _ in range(n_seeds * T) if rng.random() < P_EVENT)
    if stratified and n_events:
        us = [(j + rng.random()) / n_events for j in range(n_events)]   # one draw per quantile stratum
    else:
        us = [rng.random() for _ in range(n_events)]
    loss = sum(S * sev(max(u, 1e-300)) for u in us)
    return C_MIT * T * n_seeds - 0.5 * loss

print("TOY 4 — fat-tailed disturbance (assumptions in header)")
print(f"  E[severity] = {EF:.4f} (median {XM*2**(1/ALPHA):.4f}); mitigation cost ${C_MIT:.2f}/ac/yr vs expected "
      f"benefit ${0.5*P_EVENT*S*EF:.2f}/ac/yr -> mitigation is optimal in expectation")
rng = random.Random(7)
REPS = 20000
for n in (5, 10, 50, 250):
    pa = sum(evaluate(n, sev_pareto, rng) > 0 for _ in range(REPS)) / REPS
    pe = sum(evaluate(n, sev_expo, rng) > 0 for _ in range(REPS)) / REPS
    ps = sum(evaluate(n, sev_pareto, rng, stratified=True) > 0 for _ in range(REPS)) / REPS
    print(f"  n_seeds {n:4d} x {T} yr: P(evaluation says 'skip mitigation' wins)  Pareto {100*pa:5.1f}%   "
          f"thin-tailed {100*pe:5.1f}%   Pareto+stratified {100*ps:5.1f}%")
print("  harness-computed expectation (closed form): skip - mitigate = "
      f"{C_MIT - 0.5*P_EVENT*S*EF:+.2f} $/ac/yr  (always the correct sign)")
