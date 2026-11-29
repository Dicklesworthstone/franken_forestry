"""R3 Part V numbers (DERIVATION). Run: python3 -I planning/repro/p5_r3_numbers.py ; exits 1 on any mismatch."""
import base64
import hashlib
from decimal import Decimal as D
from fractions import Fraction as F
from math import isclose, sqrt
from statistics import NormalDist

BAD = []


def show(label, value, ok):
    print(("PASS " if ok else "FAIL ") + f"{label}: {value}")
    if not ok:
        BAD.append(label)


def eq53(p12, pg, mp, m):          # FPL-GTR-282 Eq. 5-3, M below M_p
    return p12 * (p12 / pg) ** ((12 - m) / (mp - 12))


# §32.13 GATE-CARD-01a: Sitka (properties.tsv:49,61,64) and the FPL white-ash example
sitka = [eq53(10800, 8500, 27, m) for m in (12, 18, 24)]
show("Sitka Eq.5-3 at 12/18/24 % (MPa)", sitka,
     [round(x, 3) for x in sitka] == [10800.0, 9813.452, 8917.023])
ash = eq53(103000, 66000, 24, 8)
show("white ash 8 % (kPa), |x-119500| <= 50", ash, abs(ash - 119500) <= 50 and round(ash, 1) == 119472.6)

# §32.5 Eq. 4-5 Hailwood-Horrobin EMC at 21.1 C, h = 0.65
t, h = 21.1, 0.65
w, k, k1, k2 = (c0 + c1 * t + c2 * t * t for c0, c1, c2 in
                ((349, 1.29, 0.0135), (0.805, 0.000736, -0.00000273),
                 (6.27, -0.00938, -0.000303), (1.91, 0.0407, -0.000293)))
kh = k * h
emc = 1800 / w * (kh / (1 - kh) + (k1 * kh + 2 * k1 * k2 * kh * kh) / (1 + k1 * kh + k1 * k2 * kh * kh))
show("EMC % (21.1 C, h 0.65)", emc, round(emc, 4) == 11.9585)

# §32.5 Eq. 4-9 loblolly S0 12.3 %, FSP 30 % at M = 15 %; §32.4 SG hazard
s = D("0.123") * (1 - D(15) / D(30))
show("loblolly S, V/V_green", (s, 1 - s), s == D("0.0615") and 1 - s == D("0.9385"))
bias = D("0.51") / D("0.47") - 1
show("0.51 vs 0.47 overstatement", bias, round(bias * 100, 2) == D("8.51"))

# §30.8 INV-CX-3: E113 spawn medians 4.4-10.7 us/task
tasks = 2500 * 30 * 100
spawn = [tasks * x * 1e-6 for x in (4.4, 10.7)]
show("7.5M stand-year tasks: spawn s; 100 tasks ms", (tasks, spawn, 100 * 10.7e-3),
     tasks == 7_500_000 and isclose(spawn[0], 33.0) and isclose(spawn[1], 80.25) and isclose(100 * 10.7e-3, 1.07))

# §30.3 ADR-SUB-04: WS-KILN study count, 10 s per run
runs = 3 * 4 * 5 * 5 + 30
show("WS-KILN runs and minutes at 10 s", (runs, runs * 10 / 60), runs == 330 and runs * 10 / 60 == 55)

# §33.8 fixture mill_universe_2county and the split perturbation band
alloc = (D("1.00") / 2, D("1.00") / 2, D("0.60"))
show("2-county allocation, residual", (alloc, (D("1.00") - alloc[0] - alloc[1]) / D("1.00")),
     alloc == (D("0.50"), D("0.50"), D("0.60")))
arms = ((F(85, 100), F(98, 100)), (F(102, 100), F(115, 100)))
mean = sum((a + b) / 2 for a, b in arms) / 2
inside = F(4, 100) / F(30, 100)               # P(|u-1| < 0.02) under continuous [0.85, 1.15]
five = 1 - (1 - inside) ** 5
show("split band E[u]; continuous-band hit rate per mill and over 5", (mean, float(inside), float(five)),
     mean == 1 and round(float(inside) * 100, 1) == 13.3 and round(float(five) * 100, 1) == 51.1)

# §32.8 KAT surface_2x2: values [0,2,4,6] row-major (last axis fastest) on [0,1]^2
v = {(0, 0): 0, (0, 1): 2, (1, 0): 4, (1, 1): 6}
x, y = F(1, 2), F(1, 2)
bil = sum(val * (x if i else 1 - x) * (y if j else 1 - y) for (i, j), val in v.items())
clamp = (max(F(0), min(F(1), F(-1))), F(1, 2))
show("surface_2x2 at (1/2,1/2); clamp of (-1,1/2)", (bil, clamp), bil == 3 and clamp == (0, F(1, 2)))

# §33.9 KAT campaign_two_blocks: Brier losses in [0,1]; improvement = baseline - candidate
worst = F(0) - F(1)                           # registered worst improvement: loss lower - upper
b1 = (F(1 - 0) + worst) / 2
b2 = F(1 - 0)
show("campaign_two_blocks block scores", (b1, b2), b1 == 0 and b2 == 1)

# §33.9 / P2 §10.5 MDE delta = (z_.95 + z_.80)/sqrt(n_eff); TTPT n_eff 12-50
z = NormalDist().inv_cdf(0.95) + NormalDist().inv_cdf(0.80)
show("z sum; MDE at n_eff 50 and 12", (z, z / sqrt(50), z / sqrt(12)),
     round(z, 3) == 2.486 and z / sqrt(50) >= 0.35 and round(z / sqrt(12), 2) == 0.72)

# §34.3 case 9: nearest-rank p99 over 300 posts; case 2: compact wire key under FA's 64-byte cap
show("nearest-rank p99 index of 300", -(-99 * 300 // 100), -(-99 * 300 // 100) == 297)
key = b"fforest1:acme:pool:sabine:harvest:2027-01:g0:p0"
wire = b"fforest1:" + base64.urlsafe_b64encode(hashlib.sha256(key).digest()).rstrip(b"=")
show("FMT-FAKEY-1 wire key", (len(wire), wire.decode()),
     len(wire) == 52 and wire == b"fforest1:1Zk-HBHWSTmMWYJuWpdR6pVN96-seFP4AmGQNZGFo1s" and len(wire) <= 64)

print(f"problems={len(BAD)}")
raise SystemExit(1 if BAD else 0)
