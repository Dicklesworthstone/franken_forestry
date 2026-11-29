#!/usr/bin/env python3
"""P3B round-3 arithmetic: every number R3 adds to or corrects in §17-§20 and §26.

Run: python3 -I planning/repro/p3b_r3_arith.py   (stdlib only; money in exact Fractions)
Exit 0 when every check passes, 8 otherwise. Derived from the R3 reviewer's r3_p3b_arith.py (96 checks), with
the integrator's modified fixtures: the capital-program shadow-price KA, the acquisition price split, the road
cost-band sensitivity, the exact quota bisection, the exact mill-option flip and the §10.3 exclusion rule.
"""
import sys
from fractions import Fraction as F
from itertools import combinations
from math import comb

RESULTS = []


def chk(name, got, want, tol=F(0)):
    ok = abs(F(got) - F(want)) <= F(tol)
    RESULTS.append(ok)
    print(f"{'PASS' if ok else 'FAIL'} {name}: {float(got):.10g} (want {float(want):.10g})")


def cdf(k, n, p):
    return sum(comb(n, j) * p**j * (1 - p)**(n - j) for j in range(k + 1))


def cp_upper(k, n, conf=F(95, 100), iters=60):
    """One-sided Clopper-Pearson upper bound: P(X <= k; p_U) = 1 - conf (App. D.6), exact rationals."""
    lo, hi = F(0), F(1)
    for _ in range(iters):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if cdf(k, n, mid) > 1 - conf else (lo, mid)
    return (lo + hi) / 2


def pct1(x):  # printed convention: ordinary rounding to 0.1 pp
    return F(round(float(x) * 1000), 10)


print("== A. existing P3B bounds and OCs (convention check)")
chk("WOOD-01 CP 0/36 -> 8.0%", pct1(cp_upper(0, 36)), F(80, 10))
chk("WOOD-03 CP 3/24 -> 29.2%", pct1(cp_upper(3, 24)), F(292, 10))
chk("MILL-02 CP 3/20 -> 34.4%", pct1(cp_upper(3, 20)), F(344, 10))
chk("P3C precedent CP 0/20 -> 13.9% (rounding, not ceiling)", pct1(cp_upper(0, 20)), F(139, 10))
cp436 = cp_upper(4, 36)
chk("DEC-01 CP 4/36 = 0.23648 (C10)", cp436, F(23648, 100000), F(1, 100000))
chk("DEC-01 CP 4/36 prints 23.6%, not 23.7%", pct1(cp436), F(236, 10))
chk("DEC-01 OC pass at success 0.95", cdf(4, 36, F(5, 100)), F(968, 1000), F(5, 10000))
chk("DEC-01 OC pass at 0.75", cdf(4, 36, F(25, 100)), F(34, 1000), F(5, 10000))
chk("DEC-01 OC pass at 0.80", cdf(4, 36, F(20, 100)), F(127, 1000), F(5, 10000))
chk("FS-1 loads per 90 d", F(422000, 25) * F(90, 365), F(416219, 100), F(1, 100))

print("== B. §17 woodflow")
# Road KA (§17.5): 420 ac, $441,000 stumpage, 5% real, build $120,000 at t=0, ready t=1, no maintenance.
r = F(105, 100)
with_road = F(441000) / r
chk("road PV with road", with_road, 420000)
for t_alt, gain_want, net_want in ((3, F(3904762, 100), F(-8095238, 100)), (10, F(14926426, 100), F(2926426, 100))):
    gain = with_road - F(441000) / r**t_alt
    chk(f"road gain, access anyway at t={t_alt}", gain, gain_want, F(1, 200))
    chk(f"road net, access anyway at t={t_alt}", gain - 120000, net_want, F(1, 200))
gain10 = with_road - F(441000) / r**10
chk("road net at +25% cost ($150,000), t=10 -> band-sensitive", gain10 - 150000, F(-73574, 100), F(1, 200))
chk("road net at -25% cost ($90,000), t=10", gain10 - 90000, F(5926426, 100), F(1, 200))
# Reconciliation KA (§17.7): deck 1,000 t +/-20, shrink 3%, scale 880 t +/-5, conversion +/-10.
conv = F(97, 100)
expected = 1000 * conv
gap = 880 - expected
bound = 20 * conv + 5 + 10
chk("recon converted deck", expected, 970)
chk("recon gap", gap, -90)
chk("recon bound (linear half-widths)", bound, F(344, 10))
disputed = abs(gap) - bound
chk("recon Disputed t", disputed, F(556, 10))
chk("recon Disputed $ at $9.50/t", disputed * F(19, 2), F(52820, 100))
chk("recon 945 t within bound", int(abs(945 - expected) <= bound), 1)
# Quota prices (§17.4): two stems, sawlog $29 uses 1 quota unit, pulp $23 uses 0; quota 1.
stems = [(F(29), F(23)), (F(29), F(23))]
cap = 1


def lagr(lam):
    return sum(max(s - lam, p) for s, p in stems) + lam * cap


def uses(lam):  # DP choice per stem at price lam; ties go to the quota-free pattern
    return sum(1 for s, p in stems if s - lam > p)


lo, hi = F(0), F(29)
for _ in range(30):
    mid = (lo + hi) / 2
    lo, hi = (mid, hi) if uses(mid) > cap else (lo, mid)
lam = hi
gains = sorted(((s - p, i) for i, (s, p) in enumerate(stems)), key=lambda g: (-g[0], g[1]))
feasible = sum(p for s, p in stems) + sum(g for g, _ in gains[:cap] if g > 0)
chk("quota lambda -> 6", lam, 6, F(29, 2**30))
chk("quota L (greedy repair)", feasible, 52)
chk("quota U(lambda)", lagr(lam), 52, F(1, 10**7))
chk("quota certified gap <= 1%", int((lagr(lam) - feasible) / feasible <= F(1, 100)), 1)
# Machine rate (§17.5): own $60, 5 gal x $4, 1 crew-h x $25 x 1.4, R&M $15 per SMH; 25 t/PMH x 0.8.
chk("machine rate $/t", (60 + 5 * 4 + 1 * 25 * F(14, 10) + 15) / (25 * F(8, 10)), F(65, 10))

print("== C. §18 mills")
inp = F(200_000_000, 180)  # green t at 180 BF/t
chk("sawmill feed t", inp, F(111111111, 100), F(1, 100))
uncapped = inp * 190
credited = min(uncapped, 205_000_000) - 200_000_000
chk("binding stage: uncapped MMBF", uncapped / 10**6, F(2111111, 10000), F(1, 10000))
chk("binding stage: credited MBF", credited / 1000, 5000)
chk("binding stage: credited $ at $500/MBF", credited / 1000 * 500, 2_500_000)
chk("E220 uncapped $", (uncapped - 200_000_000) / 1000 * 500, F(555555556, 100), F(1, 100))
table = {  # $m: base, price (product revenue -20%), log (+$10 per feed unit), residue (all outlets lost)
    "sawmill": (F(12), F(12) - F(20, 100) * 100, F(12) - 10 * inp / 10**6, F(12) - 10 - 2),
    "treating": (F(58) - 56, F(2) - F(20, 100) * 58, F(2) - F(10 * 100_000, 10**6), F(2)),
    "osb": (F(199, 10), F(199, 10) - F(20, 100) * F(650 * 90 * 280, 100) / 1000, F(199, 10) - F(10 * 760_500, 10**6),
            F(199, 10)),
    "pulp": ((F(750) - 560) * 600_000 / 10**6, 114 - F(20, 100) * 750 * F(600_000, 10**6),
             114 - F(10 * 2_700_000, 10**6), F(114)),
}
want = {"sawmill": (12, -8, F(8, 9), 0), "treating": (2, F(-96, 10), 1, 2),
        "osb": (F(199, 10), F(-1286, 100), F(12295, 1000), F(199, 10)), "pulp": (114, 24, 87, 114)}
for k, row in table.items():
    for col, got, exp_ in zip(("base", "price", "log", "residue"), row, want[k]):
        chk(f"GATE-MILL-01 {k} {col}", got, exp_)
chk("sawmill log cell 0.888889", table["sawmill"][2], F(888889, 10**6), F(1, 10**6))
# Mill option KA (§18.6): d=1/1.1; contribution 12 or c_low (0.5 each, iid); idle -3/yr, mothball -1,
# restart -2, close +5 net; terminal at t=2 run 60, idle 58, closed 0.
d = F(10, 11)
TERM = {"Run": F(60), "Idle": F(58)}


def opts(state, c, nxt):
    if state == "Run":
        return {"run": c + d * nxt["Run"], "idle": F(-1) - 3 + d * nxt["Idle"], "close": F(5)}
    return {"run": c - 2 + d * nxt["Run"], "idle": F(-3) + d * nxt["Idle"], "close": F(5)}


def t0(c_low):
    ev = {s: (max(opts(s, F(12), TERM).values()) + max(opts(s, c_low, TERM).values())) / 2 for s in ("Run", "Idle")}
    return opts("Run", c_low, ev)


o = t0(F(-8))
chk("option run", o["run"], F(4440, 100), F(1, 100))
chk("option idle", o["idle"], F(4794, 100), F(1, 100))
chk("option close", o["close"], 5)
chk("option: idle chosen", int(max(o, key=o.get) == "idle"), 1)
flip = F(-859, 176)
of = t0(flip)
chk("option exact flip -859/176: run == idle", of["run"] - of["idle"], 0)
chk("option flip value", flip, F(-488068, 100000), F(1, 100000))
eps = F(1, 10**6)
chk("option flip side: run above", int(t0(flip + eps)["run"] > t0(flip + eps)["idle"]), 1)
chk("option flip side: idle below", int(t0(flip - eps)["run"] < t0(flip - eps)["idle"]), 1)

print("== D. §19 markets")


def pe(a, b, c, dd):  # D = a - b q, S = c + dd q
    q = (a - c) / (b + dd)
    return q, c + dd * q


chk("PartialEq base q", pe(F(40), F(1, 5), F(10), F(1, 10))[0], 100)
chk("PartialEq shifted p (S1)", pe(F(36), F(1, 5), F(10), F(1, 10))[1], F(56, 3))
chk("PartialEq shifted p (S2)", pe(F(36), F(1, 5), F(19), F(1, 100))[1], F(416, 21))
chk("PartialEq gap 8/7", pe(F(36), F(1, 5), F(19), F(1, 100))[1] - pe(F(36), F(1, 5), F(10), F(1, 10))[1], F(8, 7))
# Network KAT: S = 10 + 0.1Q; D1 = 40 - 0.2 q1 at haul 0; D2 = 30 - 0.1 q2 at haul $5/t.
p = F(55) / F(5, 2)
chk("network continuous p", p, 22)
chk("network q1", 200 - 5 * p, 90)
chk("network q2", 250 - 10 * p, 30)


def blocks(f, n):
    return [f(k + F(1, 2)) for k in range(n)]


asks = blocks(lambda q: 10 + q / 10, 400)
bids = sorted([(b, 1) for b in blocks(lambda q: 40 - q / 5, 200)]
              + [(b - 5, 2) for b in blocks(lambda q: 30 - q / 10, 300)], key=lambda t: -t[0])
flow = {1: 0, 2: 0}
for k, (bid, node) in enumerate(bids):
    if bid <= asks[k]:
        break
    flow[node] += 1
chk("network 1 t blocks q1", flow[1], 90)
chk("network 1 t blocks q2", flow[2], 30)
chk("network node-1 band low (first rejected block)", 40 - F(905, 10) / 5, F(219, 10))
chk("network node-1 band high (marginal accepted)", 40 - F(895, 10) / 5, F(221, 10))
chk("bypass: all bids below asks -> zero flow", int(max(blocks(lambda q: 9 - q / 10, 50)) < min(asks)), 1)
# HHI (§19.3) on the §33.8 two-county fixture.
chk("HHI one pulp mill", 10000 * 1**2, 10000)
chk("HHI two 0.50 M t/yr sawmills", 10000 * (F(1, 2)**2 + F(1, 2)**2), 5000)
# GATE-MKT-03 exclusion (§19.13 citing P2 §10.3 ADR-FCST-06): one-sided bet at m = 1/2 on sign mismatches,
# bets capped at lambda = 1 (factor <= 1.5), first bet 0, exclusion at e >= K/0.05 over K families tested together.
m0, lam_max, K = F(1, 2), F(1), 5
chk("e-process threshold K/0.05 at K=5", F(K) / F(5, 100), 100)
chk("e-process max mismatch factor", 1 + lam_max * (1 - m0), F(3, 2))
chk("e-process null expectation = 1 for any lambda <= 2", m0 * (1 + 2 * (1 - m0)) + (1 - m0) * (1 + 2 * (0 - m0)), 1)
chk("11 capped factors stay below 100", int(F(3, 2)**11 < 100), 1)
chk("12 capped factors reach 100", int(F(3, 2)**12 >= 100), 1)
chk("first bet 0 -> at least 13 informative mismatches", 1 + 12, 13)
chk("blind sign k=5", F(1, 2**5), F(3125, 100000))

print("== E. §20 value")
beta, bare, carry = F(100, 105), F(-26315, 100), F(35)


def cut(pr):
    return 100 * pr + bare


def wait(pr, ep):
    return -carry + beta * (104 * ep(pr) + bare)


rev = lambda pr: F(43, 2) + F(3, 10) * (pr - F(43, 2))
mg = lambda pr: pr
chk("timing cut $18", cut(18), F(153685, 100))
chk("timing wait $18", wait(18, rev), F(173990, 100), F(1, 200))
chk("timing martingale wait $18", wait(18, mg), F(149724, 100), F(1, 200))
chk("timing cut $25", cut(25), F(223685, 100))
chk("timing wait $25", wait(25, rev), F(194790, 100), F(1, 200))
brk = (-carry + beta * (104 * F(43, 2) * F(7, 10) + bare) - bare) / (100 - beta * 104 * F(3, 10))
chk("timing linear break $/t", brk, F(2089, 100), F(1, 200))
chk("ADR-VAL-02: carry 35 at 5% subtracts 700", carry / F(5, 100), 700)
chk("ADR-VAL-02: KA-1a 333.53 -> -366.47", F(33353, 100) - 700, F(-36647, 100))
# Company score: cutting at $18 below the reverting reservation value loses $203.05/ac; zero under martingale.
chk("score: cut below reservation (reverting)", cut(18) - max(cut(18), wait(18, rev)), F(-20305, 100), F(1, 200))
chk("score: cut at mark (martingale)", cut(18) - max(cut(18), wait(18, mg)), 0)
# Capital program shadow price KA ($m, additive values, CVaR slack).
cands = {"a": (F(4), F(5)), "b": (F(3), F(39, 10)), "c": (F(2), F(24, 10))}


def best(budget):
    top = (F(0), ())
    for n in range(len(cands) + 1):
        for combo in combinations(sorted(cands), n):
            cost = sum(cands[c][0] for c in combo)
            val = sum(cands[c][1] for c in combo)
            if cost <= budget and val > top[0]:
                top = (val, combo)
    return top


u5, u6 = best(5), best(6)
chk("program budget 5 -> {b,c} 6.3", u5[0], F(63, 10))
chk("program budget 5 bundle", int(u5[1] == ("b", "c")), 1)
chk("program budget 6 -> {a,c} 7.4", u6[0], F(74, 10))
chk("program budget 6 bundle", int(u6[1] == ("a", "c")), 1)
chk("DiscreteIncremental shadow per $", (u6[0] - u5[0]) / 1, F(11, 10))
order = sorted(cands, key=lambda c: -cands[c][1] / cands[c][0])  # LP relaxation: fill by value/cost ratio
left, lp_dual = F(5), None
for c in order:
    take = min(F(1), left / cands[c][0])
    left -= take * cands[c][0]
    if take < 1:
        lp_dual = cands[c][1] / cands[c][0]
        break
chk("LP-relaxation dual at budget 5 (labelled only)", lp_dual, F(125, 100))
# Deal limits: bid ceiling = r * V_asset - deal costs.
chk("bid ceiling", F(92, 100) * 10_000_000 - 150_000, 9_050_000)
# Acquisition split: price $9.0m + capitalized costs $0.15m by relative fair value.
fv = {"land": F(3_000_000), "merch": F(4_500_000), "premerch": F(2_000_000), "roads": F(500_000)}
total = F(9_000_000) + 150_000
alloc = {k: total * v / sum(fv.values()) for k, v in fv.items()}
for k, v in (("land", 2_745_000), ("merch", 4_117_500), ("premerch", 1_830_000), ("roads", 457_500)):
    chk(f"allocation {k}", alloc[k], v)
chk("allocation conserves price + costs", sum(alloc.values()), total)

print("== F. §26 decisions")


def cvar(xs, ref, alpha=F(1, 2)):  # Rockafellar-Uryasev on equal-weight draws; loss = ref - x
    losses = [ref - x for x in xs]
    w = F(1, len(xs))
    return min(z + sum(w * max(F(0), l - z) for l in losses) / (1 - alpha) for z in losses)


D0, A, B, C = [5, 5, 5, 5], [2, 10, 5, 6], [9, 5, 6, 0], [3, 6, 6, 6]
ref = F(sum(D0), 4)
for nm, xs, ev, cv in (("A", A, F(575, 100), F(3, 2)), ("B", B, F(5), F(5, 2)), ("C", C, F(525, 100), F(1, 2)),
                       ("do-nothing", D0, F(5), F(0))):
    chk(f"card {nm} EV", F(sum(xs), 4), ev)
    chk(f"card {nm} CVaR50", cvar(xs, ref), cv)


def fsd(x, y):
    sx, sy = sorted(x), sorted(y)
    return all(a >= b for a, b in zip(sx, sy)) and sx != sy


def ssd(x, y):
    cx = cy = 0
    strict = False
    for a, b in zip(sorted(x), sorted(y)):
        cx, cy = cx + a, cy + b
        if cx < cy:
            return False
        strict |= cx > cy
    return strict


def path(x, y):
    return all(a >= b for a, b in zip(x, y)) and x != y


chk("A Fsd-dominates B", int(fsd(A, B)), 1)
chk("A not pathwise over B", int(path(A, B)), 0)
chk("C Ssd-dominates B", int(ssd(C, B)), 1)
chk("C not Fsd over B", int(fsd(C, B)), 0)


def headline(limit):
    alts = {"do-nothing": D0, "A": A, "B": B, "C": C}
    ok = [(F(sum(v), 4), -cvar(v, ref), k) for k, v in alts.items() if cvar(v, ref) <= limit]
    return max(ok)[2] if ok else None


chk("headline at limit 1.0 is C", int(headline(F(1)) == "C"), 1)
chk("headline at limit 2.0 is A", int(headline(F(2)) == "A"), 1)
chk("B never headline", int(all(headline(F(x, 2)) != "B" for x in range(0, 12))), 1)
chk("CVaR95 fixture $800k", min(z + (F(4, 100) * max(F(0), 10**6 - z) + F(96, 100) * max(F(0), -z)) / F(5, 100)
                                 for z in (F(0), F(10**6))), 800_000)

fails = RESULTS.count(False)
print(f"checks {len(RESULTS)} fails {fails}")
sys.exit(8 if fails else 0)
