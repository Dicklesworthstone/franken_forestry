# P3A round-3 integration: re-derivations for every number the R3 changes add to §13–§16 (DERIVATION).
# Run: python3 -I planning/repro/p3a_r3_integration.py   (standard library only; money in exact Fractions)
# Sections: 1 KILL-GROW-COST; 2 §14.4 reference request; 3 VOI particles; 4 KA-6 EVPI; 5 regime-search selection
# bias; 6 search and VOI cost; 7 Landbase atom bytes; 8 FIA expansion and REMPER law; 9 separability under max
# regret; 10 opening cuts and the tile-Lagrangian bound; 11 sustained-yield bisection; 12 §15.1 known answers.
import itertools
import random
from fractions import Fraction as F
from math import comb, exp, log, pi, sqrt
from statistics import NormalDist, mean, pstdev

FAILS = []


def check(name, got, want, tol=0.0):
    ok = abs(float(got) - float(want)) <= tol
    if not ok:
        FAILS.append(name)
    print(f"{'OK  ' if ok else 'FAIL'} {name}: {float(got):.6g} (want {float(want):.6g})")


# 1. KILL-GROW-COST. P4 §27.14: W_request = arms × (t_step + t_buck + t_score) × (1 + d) + M × t_table + t_fixed.
S, R, H_MAX, H_C, K, G = 2500, 200, 43, 60, 9, 975
ARMS, M, CAP_H = 473 * 4 * 6, 473 * 4, F(2712, 100)
C_BUCK = F(2, 10**6)
T_BUCK = S * R * F(3, 2) * F(H_MAX, 30) * C_BUCK              # 2.15 s per world-arm (§14.4), c_rec-independent


def w_request_h(c_rec, d, t_score=0, t_fixed=0):
    t_step = S * R * H_MAX * c_rec
    t_table = G * (R * H_C * c_rec + R * K * C_BUCK)
    return (ARMS * (t_step + T_BUCK + t_score) * (1 + d) + M * t_table + t_fixed) / 3600


def crossing(d):          # W_request is linear in c_rec: solve W(c) = cap exactly
    a = w_request_h(F(0), d)
    b = w_request_h(F(1, 10**9), d) - a
    return (CAP_H - a) / b   # in ns


print("§1 KILL-GROW-COST")
check("world-arms (473 × 4 × 6)", ARMS, 11352)
check("t_buck at H_max (s)", T_BUCK, 2.15, 1e-12)
check("W_request at 100 ns, d = 0.10 (core-h)", w_request_h(F(100, 10**9), F(1, 10)), 17.4, 0.05)
check("W_request at 300 ns, d = 0.10 (core-h)", w_request_h(F(300, 10**9), F(1, 10)), 33.5, 0.05)
check("cap crossing, d = 0.10 (ns)", crossing(F(1, 10)), 220.7, 0.05)
check("cap crossing, d = 0.05 (ns)", crossing(F(5, 100)), 234.8, 0.05)
old = ARMS * (S * R * H_MAX * F(300, 10**9) + T_BUCK) / 3600      # the retired text's sum: no (1 + d), no tables
check("retired 300 ns figure: stepping + bucking only (core-h)", old, 27.1, 0.05)

# 2. §14.4 reference request at P4 §27.20's n = 473
print("§2 reference request")
phys = ARMS * (S * R * H_MAX * F(100, 10**9) + T_BUCK) / 3600
check("physics at 100 ns (core-h)", phys, 13.56, 0.005)
roll = 64 * S * R * H_MAX * F(100, 10**9)                           # one FS-1 rollout, W = 64, R_s = 1, H = 43
check("rollout at H = 43 (s)", roll, 137.6, 1e-9)
check("one rollout per world-arm (core-h)", ARMS * roll / 3600, 434, 0.5)
check("rollouts / physics", ARMS * roll / 3600 / phys, 32, 0.05)

# 3. VOI particles. Stand quantity θ = world part + stand jitter, prior relative SD s = 0.25 split equally;
# W = 64 world quantiles × R_v = 16 jitter quantiles; two-action card kinked at the prior mean (act iff E[θ|y] > 0,
# V(act, θ) = θ, V(hold) = 0). Draw i takes world i mod W and jitter ⌊i/W⌋ mod R_v (§14.7's stratified rule).
N01 = NormalDist()


def quantiles(n, sd):
    return [sd * N01.inv_cdf((k + 0.5) / n) for k in range(n)]


def voi_run(s, m, w, rv, floor, n=4096, seed=20261128):
    rng = random.Random(seed)
    sw = s / sqrt(2) if rv > 1 else s
    world = quantiles(w, sw)
    jit = quantiles(rv, s / sqrt(2)) if rv > 1 else [0.0]
    parts = [a + b for a in world for b in jit]       # particle (r, v) at index r × rv + v
    prior_act = 1 if mean(parts) > 0 else 0
    deg, d = 0, []
    for i in range(n):
        r, v = i % w, (i // w) % rv
        th = parts[r * rv + v]
        y = th + rng.gauss(0.0, m)
        lw = [-(y - x) ** 2 / (2 * m * m) for x in parts]
        mx = max(lw)
        wt = [exp(z - mx) for z in lw]
        sw_ = sum(wt)
        wt = [z / sw_ for z in wt]
        if 1.0 / sum(z * z for z in wt) < floor:
            deg += 1
        act = 1 if sum(a * b for a, b in zip(wt, parts)) > 0 else 0
        d.append((th if act else 0.0) - (th if prior_act else 0.0))
    ev = mean(d)
    se = pstdev(d) / sqrt(n)
    return deg / n, ev, se


def evsi_continuous(s, m):           # E[max(E[θ|y], 0)] for θ ~ N(0, s²), y = θ + N(0, m²)
    return s * s / sqrt(s * s + m * m) / sqrt(2 * pi)


print("§3 VOI particles (s = 0.25)")
for m in (0.10, 0.05):
    deg64, ev64, se64 = voi_run(0.25, m, 64, 1, 8)
    deg1k, ev1k, se1k = voi_run(0.25, m, 64, 16, 32)
    exact = evsi_continuous(0.25, m)
    print(f"  m={m}: W=64, ESS<8 flags {deg64:.3f}, EVSI {ev64:.4f}±{se64:.4f}; "
          f"W×R_v=1,024, ESS<32 flags {deg1k:.3f}, EVSI {ev1k:.4f}±{se1k:.4f}; continuous {exact:.4f}")
    check(f"m={m}: 1,024-particle EVSI within 2.576 SE of continuous", abs(ev1k - exact) <= 2.576 * se1k, 1)
    check(f"m={m}: 64-draw rule flags > 5% (would be Indeterminate)", deg64 > 0.05, 1)
    check(f"m={m}: 1,024-particle rule flags ≤ 5%", deg1k <= 0.05, 1)

# 4. KA-6 EVPI, N(2000, 300) at ask $2,000: continuous σ·φ(0) against midpoint-quantile priors
print("§4 KA-6")
check("continuous EVPI ($/ac)", 300 / sqrt(2 * pi), 119.68, 0.005)
for w in (64, 1024):
    pts = quantiles(w, 300.0)
    print(f"  {w}-point midpoint prior EVPI {sum(max(p, 0.0) for p in pts) / w:.2f}")
check("1,024-point EVPI ($/ac)", sum(max(p, 0.0) for p in quantiles(1024, 300.0)) / 1024, 119.66, 0.005)

# 5. Regime-search selection bias (GATE-REG-SEARCH-01 (2) fixture). 256 specs with equal true advantage 0,
# per-draw SD $50/ac, successive halving on cumulative 16/32/64 common draws (keep ¼, then ½; ties to the lower
# spec id), top 8 re-run on an independent 64-draw holdout; replicate s uses random.Random(20261128 + s), drawing the
# 256 × 64 in-sample values spec by spec, then the holdout of the top 8 in rank order. Near ties: Holm over the 7
# one-sided z-tests of H0 "spec j ≥ winner" on holdout paired differences at family-wise 0.05.


def search_rep(seed, nspec=256, sd=50.0, k=8):
    rng = random.Random(seed)
    x = {j: [rng.gauss(0, sd) for _ in range(64)] for j in range(nspec)}
    alive = sorted(range(nspec), key=lambda j: (-mean(x[j][:16]), j))[: nspec // 4]
    alive = sorted(alive, key=lambda j: (-mean(x[j][:32]), j))[: len(alive) // 2]
    alive = sorted(alive, key=lambda j: (-mean(x[j][:64]), j))
    top = alive[:k]
    win = top[0]
    hold = {j: [rng.gauss(0, sd) for _ in range(64)] for j in top}
    ps = []
    for j in top[1:]:
        dd = [a - b for a, b in zip(hold[j], hold[win])]
        ps.append(N01.cdf(mean(dd) / (pstdev(dd) / sqrt(len(dd)))))
    rejected = 0
    for rank, p in enumerate(sorted(ps)):
        if p < 0.05 / (len(ps) - rank):
            rejected += 1
        else:
            break
    return mean(x[win]), mean(hold[win]), rejected == 0


print("§5 regime search")
res = [search_rep(20261128 + s) for s in range(200)]
ins, hw, tie = [a for a, _, _ in res], [b for _, b, _ in res], [c for _, _, c in res]
se_h = pstdev(hw) / sqrt(len(hw))
check("in-sample winner advantage ($/ac)", mean(ins), 17.28, 0.005)
check("holdout winner advantage ($/ac)", mean(hw), 0.06, 0.005)
check("holdout SE of the mean ($/ac)", se_h, 0.45, 0.005)
check("holdout mean within ±2.576 SE of 0", abs(mean(hw)) <= 2.576 * se_h, 1)
check("replicates keeping all top-8 near ties", sum(tie), 186)
res2 = [search_rep(7_000_000 + s) for s in range(1000)]          # independent seeds, 5× the replicates
i2, h2 = [a for a, _, _ in res2], [b for _, b, _ in res2]
print(f"  independent seeds, 1,000 replicates: in-sample {mean(i2):.2f}, holdout {mean(h2):.2f} "
      f"± {pstdev(h2) / sqrt(1000):.2f}, near ties kept {sum(c for _, _, c in res2)}/1000")
check("independent run: in-sample bias within 0.5 of 17.28", abs(mean(i2) - 17.28) <= 0.5, 1)
check("independent run: holdout within 2.576 SE of 0", abs(mean(h2)) <= 2.576 * pstdev(h2) / sqrt(1000), 1)

# 6. Costs at §14.4 planning values (c_rec 100 ns, c_buck 2 µs, 200 records)
print("§6 costs")
spec_draw = R * 30 * F(100, 10**9) + R * F(3, 2) * C_BUCK          # one stand, H = 30: 1.2 ms
draws = 4096 * 16 + 1024 * 16 + 512 * 32 + 8 * 64                  # cumulative draws reused across rounds
check("spec-draw (ms)", spec_draw * 1000, 1.2, 1e-12)
check("4,096-spec grammar, spec-draws", draws, 98816)
check("4,096-spec grammar (core-s)", draws * spec_draw, 118.58, 0.005)
cell = R * H_C * F(100, 10**9) + R * K * C_BUCK                    # one stand column: H_c = 60, K = 9 buckings
check("VOI value matrix, A = 6, 1,024 particles (core-s)", 6 * 1024 * cell, 29.49, 0.005)

# 7. Landbase fixed-width atom rows and integer widths
print("§7 Landbase bytes")
AC_M2 = F(40468564224, 10**7)
cells = 100000 * AC_M2 / 900
row = 4 + 2 + 2 + 2 + 6 * 4 + 4                                   # tile, row, col, idx, 6 layer slots, area
check("atom row bytes (padded to 40)", row, 38)
check("FS-1 atom table at 1.2 atoms/cell, 40 B (MB)", cells * F(12, 10) * 40 / 10**6, 21.6, 0.05)
check("2^32 cm² in acres", F(2**32, 10**4) / AC_M2, 106.13, 0.005)
check("one 1,024 × 1,024 tile (cm²) exceeds u32", 1024 * 1024 * 9_000_000 > 2**32, 1)

# 8. FIA expansion constants and the REMPER law
print("§8 FIA")
check("TPA_UNADJ subplot (4 × 24 ft radius)", 43560 / (4 * pi * 24 ** 2), 6.018, 0.0005)
check("TPA_UNADJ microplot (4 × 6.8 ft radius)", 43560 / (4 * pi * 6.8 ** 2), 74.965, 0.0005)
xb, rem = -3.2, 7.1
p1 = 1 - exp(-exp(xb))
check("cloglog offset ln(REMPER) = ADR-GROW-07 compounding", 1 - exp(-exp(xb + log(rem))), 1 - (1 - p1) ** rem, 1e-12)

# 9. Separability under max regret: two identical units, two scenarios, regrets per column (s1, s2).
print("§9 separability")
cols = {"X": (0, 6), "Y": (5, 0), "Z": (4, 4)}
unit_best = min(cols, key=lambda c: max(cols[c]))                  # per-unit minimax-regret column: Z
joint = min(itertools.product(cols, cols), key=lambda p: max(cols[p[0]][s] + cols[p[1]][s] for s in (0, 1)))
mr = lambda p: max(cols[p[0]][s] + cols[p[1]][s] for s in (0, 1))  # noqa: E731
check("per-unit minimax plan (Z, Z) max regret", mr((unit_best, unit_best)), 8)
check("joint minimax plan max regret (X, Y)", mr(joint), 6)

# 10. Opening cuts and the tile-Lagrangian bound on a 3 × 3 grid of units (exact rationals)
print("§10 cuts and bounds")
rng = random.Random(20261128)
units = [(r, c) for r in range(3) for c in range(3)]
area = {u: rng.randint(20, 60) for u in units}
adj = {u: [v for v in units if abs(u[0] - v[0]) + abs(u[1] - v[1]) == 1] for u in units}
LIMIT, FIXED = 120, {(0, 0)}                                       # (0, 0) is a pre-horizon opening


def components(open_set):
    seen, comps = set(), []
    for u in open_set:
        if u in seen:
            continue
        stack, comp = [u], set()
        while stack:
            a = stack.pop()
            if a in comp:
                continue
            comp.add(a)
            stack += [b for b in adj[a] if b in open_set]
        seen |= comp
        comps.append(comp)
    return comps


def connected(sset):
    return len(components(sset)) == 1


over = [set(c) for n in range(1, 10) for c in itertools.combinations(units, n)
        if connected(set(c)) and sum(area[u] for u in c) > LIMIT]
minimal = [c for c in over if not any(o < c for o in over)]
agree = 0
free = [u for u in units if u not in FIXED]
for n in range(len(free) + 1):
    for chosen in itertools.combinations(free, n):
        op = set(chosen) | FIXED
        legal = all(sum(area[u] for u in comp) <= LIMIT for comp in components(op))
        cuts_ok = all(sum(1 for u in c if u in op and u not in FIXED) <= len(c) - 1 - len(c & FIXED)
                      for c in minimal)
        agree += legal == cuts_ok
check("minimal connected-cover cuts ≡ max-opening legality (all 256 plans)", agree, 256)
val = {u: F(rng.randint(-10, 60)) for u in free}                   # value of opening a unit
cap = 4                                                            # coupling row: at most 4 openings in all
best = max(sum(val[u] for u in ch) for n in range(len(free) + 1) for ch in itertools.combinations(free, n)
           if all(sum(area[u] for u in comp) <= LIMIT for comp in components(set(ch) | FIXED)) and n <= cap)
tile_of = {u: 0 if u[1] < 2 else 1 for u in units}               # columns 0–1 and column 2


def tile_legal(open_set, t):     # opening rows inside tile t only: components on the tile's own subgraph
    sub = {u for u in open_set if tile_of[u] == t}
    seen = set()
    for u in sub:
        if u in seen:
            continue
        stack, comp = [u], set()
        while stack:
            a = stack.pop()
            if a in comp:
                continue
            comp.add(a)
            stack += [b2 for b2 in adj[a] if b2 in sub]
        seen |= comp
        if sum(area[v] for v in comp) > LIMIT:
            return False
    return True


ok, gaps = True, []
for lam in (F(0), F(5), F(17, 2), F(20)):          # λ ≥ 0 on the relaxed capacity row; cross-tile rows dropped
    u_bound = lam * cap
    for t in (0, 1):
        tf = [u for u in free if tile_of[u] == t]
        u_bound += max(sum(val[u] - lam for u in ch) for n in range(len(tf) + 1)
                       for ch in itertools.combinations(tf, n) if tile_legal(set(ch) | FIXED, t))
    ok &= u_bound >= best
    gaps.append(u_bound - best)
print("  exact optimum", best, "; U − optimum at λ = 0, 5, 8.5, 20:", [str(g) for g in gaps])
check("tile-Lagrangian U ≥ exact optimum for every λ ≥ 0 tried", ok, 1)

# 11. Sustained yield: 20 bisection probes on [0, hi] leave a bracket of width 2^-20 · hi
print("§11 sustained yield")
lo, hi, hstar = F(0), F(1), F(1, 3)
for _ in range(20):
    mid = (lo + hi) / 2
    lo, hi = (mid, hi) if mid <= hstar else (lo, mid)
check("bracket width after 20 probes (× hi)", hi - lo, F(1, 2**20), 0)

# 12. §15.1 known answers in exact rationals (GATE-REG-KA-01, GATE-REG-SEARCH-01 (1))
print("§12 §15.1 known answers")
b = F(105, 100)
u28 = b ** 28
lev_a = (2150 - 300 * u28) / (u28 - 1)
thin = 160 * b ** 13 / (u28 - 1)
check("KA-1a LEV, no carry", lev_a, 333.53, 0.005)
check("KA-1a LEV, with carry", lev_a - 700, -366.47, 0.005)
check("KA-1b LEV, no carry", lev_a + thin, 436.85, 0.005)


def lev_t(t, thinned, a=125, c=6):
    u = b ** t
    g = 2150 + a * (t - 28) - c * (t - 28) ** 2
    return (g - 300 * u + (160 * b ** (t - 15) if thinned else 0)) / (u - 1)


ages = range(16, 41)
best_t = max(ages, key=lambda t: lev_t(t, False))
check("search over ages 16–40: T* (unthinned)", best_t, 28)
check("margin over T = 29 ($/ac)", lev_t(28, False) - lev_t(29, False), 1.66, 0.005)

print("fails:", len(FAILS), FAILS)
