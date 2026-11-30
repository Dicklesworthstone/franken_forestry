#!/usr/bin/env python3
"""Round-9 lane P3BC checks (stdlib only, deterministic). Re-derives every number the lane added.

Usage: python3 -I r9_P3BC_checks.py [<repo root>]   (default: ~/projects/franken_forestry)
Prints one line per check and `r9_P3BC: N checks; drift=K`; exits 8 on drift.
"""
import csv
import math
import sys
from fractions import Fraction as F
from pathlib import Path

_HERE = Path(__file__).resolve()
ROOT = (Path(sys.argv[1]) if len(sys.argv) > 1
        else _HERE.parents[2] if (_HERE.parents[2] / "planning/plan_parts").is_dir()
        else Path("~/projects/franken_forestry").expanduser())
drift = 0
n = 0


def check(name, got, want):
    global drift, n
    n += 1
    ok = got == want
    drift += not ok
    print(f"{'ok ' if ok else 'DRIFT'} {name}: {got!r}" + ("" if ok else f" != {want!r}"))


def raupach(h, lam):
    x = math.sqrt(15 * lam)                      # c_d1 * 2 * lambda, c_d1 = 7.5
    dh = 1 - (1 - math.exp(-x)) / x
    us_uh = min(math.sqrt(0.003 + 0.3 * lam), 0.3)
    z0h = (1 - dh) * math.exp(0.193 - 0.4 / us_uh)
    return dh * h, z0h * h


# 1. §21.5 windthrow KA (BD-474 raupach_ka): z0, d > 1 m are accepted (ADR-LIFT-02).
d, z0 = raupach(20, 0.5)
check("raupach h=20 lambda=0.5 (d, z0)", (round(d, 2), round(z0, 2)), (13.17, 2.18))
d2, z02 = raupach(20, 0.25)
check("raupach h=20 lambda=0.25 (d, z0)", (round(d2, 2), round(z02, 2)), (11.16, 2.56))
check("baseline h=20 (0.67h, 0.10h)", (round(0.67 * 20, 2), round(0.10 * 20, 2)), (13.4, 2.0))
check("both Raupach z0 exceed fs-atmo's 1 m cap", (z0 > 1, z02 > 1), (True, True))
# Sign of the equal-h density fixture: halving tpa doubles D^2; M = G f rho D^2 d u*^2, u* = 0.4 U / ln(10/z0).
def moment(tpa, d_, z0_, U=30.0):
    D2 = 4046.86 / tpa
    us = 0.4 * U / math.log(10 / z0_)
    return 1.226 * D2 * d_ * us * us
check("lower density at equal h raises base moment (Raupach and baseline)",
      (moment(100, d2, z02) > moment(200, d, z0), moment(100, 13.4, 2.0) > moment(200, 13.4, 2.0)), (True, True))

# 2. §21.5 fuel strata KA (BD-895 decay_ka): x' = x e^-k + I.
k, I = 0.3, 1.0
xs = I / (1 - math.exp(-k))
check("x* = I/(1 - e^-k)", round(xs, 3), 3.858)
x = 0.2 * xs
for _ in range(3):
    x = x * math.exp(-k) + I
check("burn c=0.8 then 3 years: x3 (recursion)", round(x, 3), 2.603)
check("closed form x3 = x* + (x0 - x*) e^-3k", round(xs + (0.2 * xs - xs) * math.exp(-3 * k), 3), 2.603)
e3 = math.exp(-3 * k)
xpre = xs * (1 - e3) / (1 - 0.2 * e3)
xp = xs
for _ in range(200):                              # iterate the 3-year burn cycle to its fixed point
    xp = 0.2 * xp
    for _ in range(3):
        xp = xp * math.exp(-k) + I
check("3-year cycle pre-burn peak (closed form, iterated)", (round(xpre, 3), round(xp, 3)), (2.492, 2.492))

# 3. §17.5 10-K bridge KA (BD-214 bridge_ka), exact.
w = (F(4, 10), F(6, 10)); R = (F(40), F(30)); S = (F(25), F(10)); H = (F(6), F(9))
gross = sum(wi * (r - s) for wi, r, s in zip(w, R, S)) / sum(w)
c_top = (gross - H[1], gross - H[0])
check("C_top interval $/t", c_top, (F(9), F(12)))
def fires(prior):
    lo, hi = F(3, 4) * prior, F(5, 4) * prior
    return c_top[1] < lo or c_top[0] > hi        # all of the interval outside +-25% of the prior
check("bridge miss rule: $10/t holds, $6.50/t fires", (fires(F(10)), fires(F(13, 2))), (False, True))

# 4. Wiring: plan strings and bead rows.
p3b = (ROOT / "planning/plan_parts/P3B.md").read_text(encoding="utf-8")
p3c = (ROOT / "planning/plan_parts/P3C.md").read_text(encoding="utf-8")
check("§21.5 windthrow, fuel strata and §17.5 bridge present",
      ("**Windthrow** (FS-08" in p3c, "**Fuel strata** (FS-17" in p3c, "**10-K bridge (KILL-WOOD-2" in p3b),
      (True, True, True))
check("fs-atmo cap attributed to fs-atmo, lane never calls it", "1 m cap is fs-atmo's, never called here" in p3c, True)
check("§25.1 asserts the manifest at the pin, re-pin via GATE-SUB-02",
      ("asserts the `FaCapabilityManifest` at pin `b91345bc` with no re-pin" in p3c
       and "GATE-SUB-02 re-pin (§34.2)" in p3c), True)
beads = {r["id"]: r for r in csv.DictReader((ROOT / "planning/beads/beads.tsv").open(encoding="utf-8"), delimiter="\t")}
check("touched done_whens <= 800 chars",
      all(len(beads[b]["done_when"]) <= 800 for b in ("BD-195", "BD-214", "BD-380", "BD-474", "BD-502", "BD-691",
                                                      "BD-895")), True)
check("BD-474 no longer rejects z0/d > 1 m", "(> 1.0 m)" not in beads["BD-474"]["done_when"], True)
check("BD-502 asserts at the pin, not public f32c64a610",
      ("asserted at pinned b91345bc" in beads["BD-502"]["done_when"]
       and "verify public f32c64a610" not in beads["BD-502"]["done_when"]), True)
deps = {b: set(filter(None, beads[b]["depends"].split(","))) for b in beads}
check("edges: BD-691->BD-499, BD-895->{BD-691,BD-499}, BD-643->BD-895, BD-214->BD-907",
      ("BD-499" in deps["BD-691"], {"BD-691", "BD-499"} <= deps["BD-895"], "BD-895" in deps["BD-643"],
       "BD-907" in deps["BD-214"]), (True, True, True, True))
print(f"r9_P3BC: {n} checks; drift={drift}")
sys.exit(8 if drift else 0)
