#!/usr/bin/env python3
"""Independent verification of every numeric and structural claim applied in the R4 late-routed sweep (agy_1).

Target parts: lead (P01, P6, P7, App. A-D, G-I), P2, P3C.
Stdlib only; run via: python3 -I planning/repro/r4_late_agy_checks.py
Exit 0 on drift=0, exit 8 otherwise.
"""
import math
import random
import re
import subprocess
import sys
from fractions import Fraction as F
from pathlib import Path
from statistics import NormalDist

ROOT = Path(__file__).resolve().parents[2]
FRANKENSIM = ROOT.parent / "frankensim"
FSIM_PIN = "f2cc89fb85"
N = NormalDist()
SEED = 2026112841  # independent seed for late-routed verification
bad = []


def check(name, got, want, tol=0.0):
    ok = abs(got - want) <= tol
    print(f"{'ok ' if ok else 'BAD'} {name}: got={got:.6g} want={want:.6g}")
    if not ok:
        bad.append(name)


def check_bool(name, cond, detail=""):
    print(f"{'ok ' if cond else 'BAD'} {name}" + (f": {detail}" if detail else ""))
    if not cond:
        bad.append(name)


def binom_cdf(k, n, p):
    if p <= 0.0:
        return 1.0
    if p >= 1.0:
        return 1.0 if k >= n else 0.0
    lp, lq = math.log(p), math.log1p(-p)
    return sum(
        math.exp(math.lgamma(n + 1) - math.lgamma(x + 1) - math.lgamma(n - x + 1) + x * lp + (n - x) * lq)
        for x in range(k + 1)
    )


def cp_upper(k, n, alpha):
    lo, hi = k / n, 1.0
    for _ in range(90):
        mid = (lo + hi) / 2.0
        lo, hi = (mid, hi) if binom_cdf(k, n, mid) > alpha else (lo, mid)
    return hi


# 1. GATE-FCST-03 (§36.2, §40.5, App. D.4, App. D.5): null-replay alarm bound and quarterly wealth cap
check("FCST-03 CP 95% UB at 38/2000", cp_upper(38, 2000, 0.05), 0.02483, 2e-5)
check_bool("FCST-03 38 <= 0.025 and 39 > 0.025",
           cp_upper(38, 2000, 0.05) <= 0.025 < cp_upper(39, 2000, 0.05),
           f"pU(38)={cp_upper(38, 2000, 0.05):.5f}, pU(39)={cp_upper(39, 2000, 0.05):.5f}")
check("FCST-03 P(pass <=38/2000) at 1.5% null", binom_cdf(38, 2000, 0.015), 0.937, 1e-3)

# Quarterly wealth cap: BettingEProcess at m=0.5, aggr=0.5 -> lambda_max = 1.0, max factor = 1 + 1*(1-0.5) = 1.5.
# First bet is 0 (lambda_1 = 0), so after 8 quarters there are 7 betting steps -> max wealth 1.5^7.
max_w_8q = F(3, 2) ** 7
check("D.5 max quarterly wealth after 8 quarters (1.5^7)", float(max_w_8q), 17.0859375, 1e-9)
check_bool("D.5 8q max wealth < 40 (1/0.025)", max_w_8q < 40, f"{float(max_w_8q):.4f} < 40")
first_cross_q = next(q for q in range(1, 30) if F(3, 2) ** (q - 1) >= 40)
check("D.5 first possible quarterly crossing of 40", first_cross_q, 11, 0)
check("D.5 minimum replay horizon due sales (8q * 72)", 8 * 72, 576, 0)

# Independent seeded null-replay check confirming 0.0064-0.0068 is a ~1.5% model sensitivity band for m_b=2, 3 SD clip
def sim_pair_null_rate(rho, n_paths=4000, quarters=8, sales_per_q=72, m_b=2, clip_sd=3.0, seed=SEED):
    rng = random.Random(seed)
    sd_q = math.sqrt(rho)
    sd_e = math.sqrt(1.0 - rho)
    blocks_per_q = sales_per_q // m_b
    alarms = 0
    for _ in range(n_paths):
        sx = 0.0
        sx2 = 0.0
        n_obs = 0
        log_w = 0.0
        alarmed = False
        for _q in range(quarters):
            q_shock = rng.gauss(0.0, sd_q)
            for _b in range(blocks_per_q):
                d_sum = 0.0
                for _k in range(m_b):
                    d = q_shock + rng.gauss(0.0, sd_e)
                    if d > clip_sd:
                        d = clip_sd
                    elif d < -clip_sd:
                        d = -clip_sd
                    d_sum += d
                x = 0.5 * (1.0 + (d_sum / m_b) / clip_sd)
                if n_obs == 0:
                    lam = 0.0
                else:
                    mu = (sx + 0.5) / (n_obs + 1.0)
                    var = max((sx2 + 0.25) / (n_obs + 1.0) - mu * mu, 1e-4)
                    lam = min(max((mu - 0.5) / var, 0.0), 1.0)
                log_w += math.log(1.0 + lam * (x - 0.5))
                sx += x
                sx2 += x * x
                n_obs += 1
                if log_w >= math.log(40.0):
                    alarmed = True
                    break
            if alarmed:
                break
        if alarmed:
            alarms += 1
    return alarms / n_paths


r_0064 = sim_pair_null_rate(0.0064, n_paths=4000, seed=SEED)
r_0068 = sim_pair_null_rate(0.0068, n_paths=4000, seed=SEED + 1)
check_bool("D.5 null replay sensitivity band at rho=0.0064 near 1.5%",
           0.008 <= r_0064 <= 0.025, f"rate={r_0064:.4f} (4000 paths)")
check_bool("D.5 null replay sensitivity band at rho=0.0068 near 1.5%",
           0.008 <= r_0068 <= 0.025, f"rate={r_0068:.4f} (4000 paths)")

# 2. App. D.1 matched real/nominal replay (§20.3): exact Fisher cancellation
r_real = F(5, 100)
infl = F(2, 100)
r_nom = (1 + r_real) * (1 + infl) - 1
check("D.1 Fisher nominal rate (5% real, 2% infl)", float(r_nom), 0.071, 1e-12)
all_cancel = all(((1 + infl) ** t) / ((1 + r_nom) ** t) == F(1, 1) / ((1 + r_real) ** t) for t in range(1, 31))
check_bool("D.1 exact real/nominal discount cancellation t=1..30", all_cancel)

# 3. P3C §25.3 QoE class 1 interval classification against SustainedYieldClaim [lo, hi]
def classify_qoe1(harvest, lo, hi):
    assert lo <= hi
    if harvest > F(11, 10) * hi:
        return "Flag198"
    if harvest <= F(11, 10) * lo:
        return "Clear"
    return "Indeterminate"


check_bool("P3C §25.3 QoE1 > 1.10*hi flags", classify_qoe1(F(1101, 10), F(90), F(100)) == "Flag198")
check_bool("P3C §25.3 QoE1 <= 1.10*lo clears", classify_qoe1(F(99), F(90), F(100)) == "Clear")
check_bool("P3C §25.3 QoE1 overlap indeterminate", classify_qoe1(F(105), F(90), F(100)) == "Indeterminate")

# 4. P3C §22.9 KILL-CARB-CFBRANCH TOST equivalence arithmetic (≥ 27/30 cases)
z95 = N.inv_cdf(0.95)
p_tost_zero = 2.0 * N.cdf(0.15 / 0.04 - z95) - 1.0
p_ge27 = 1.0 - binom_cdf(26, 30, p_tost_zero)
p_tost_edge = N.cdf((0.15 - 0.15) / 0.04 - z95)  # upper one-sided limit at boundary
check("P3C §22.9 TOST single-case pass at gap=0", p_tost_zero, 0.965, 5e-4)
check("P3C §22.9 TOST P(>=27/30) at gap=0", p_ge27, 0.980, 5e-4)
check("P3C §22.9 TOST boundary pass at gap=0.15C", p_tost_edge, 0.050, 5e-4)

# 5. P2 §8.4 QuantityKind coverage of all 57 seed-v1 wood properties & 8 axes at frankensim@f2cc89fb85
# Map every property/axis directly from the pinned git objects (read-only).
p2_text = (ROOT / "planning/plan_parts/P2.md").read_text(encoding="utf-8")
m_qk = re.search(r"pub enum QuantityKind\s*\{([^}]+)\}", p2_text)
qk_variants = set(re.findall(r"\b([A-Z][A-Za-z0-9]+)\b", m_qk.group(1))) if m_qk else set()
required_10 = {
    "Stress", "Density", "Force", "EnergyDensity", "SpecificHeat",
    "ThermalConductivity", "Temperature", "InvTemp", "InvTemp2", "Dimensionless",
}
check_bool("P2 §8.4 QuantityKind contains all 10 matdb physical kinds",
           required_10.issubset(qk_variants),
           f"missing={sorted(required_10 - qk_variants)}")

if FRANKENSIM.exists():
    packs_out = subprocess.check_output(
        ["git", "-C", str(FRANKENSIM), "ls-tree", "--name-only", FSIM_PIN, "data/matdb/seed-v1/"],
        text=True,
    ).splitlines()
    # Select the 35 clear-wood species packs (GTR-282 / GTR-190 excluding engineered/shell/model/treated) + EMC pack
    wood_packs = []
    for p in packs_out:
        name = Path(p).name
        if name == "wood-emc-hailwood-horrobin-fpl-gtr282":
            wood_packs.append(p)
        elif (name.endswith("-fpl-gtr282") or name.endswith("-fpl-gtr190")) and not any(
            name.startswith(pref) for pref in ("guitar-", "osb-", "plywood-", "waterborne-", "wood-")
        ):
            wood_packs.append(p)
    check("P5A/P2 seed-v1 wood + EMC pack count", len(wood_packs), 36, 0)
    props, axes = set(), set()
    for pack in wood_packs:
        files = subprocess.check_output(
            ["git", "-C", str(FRANKENSIM), "ls-tree", "-r", "--name-only", FSIM_PIN, pack],
            text=True,
        ).splitlines()
        for f in files:
            if not f.endswith(".tsv"):
                continue
            blob = subprocess.check_output(["git", "-C", str(FRANKENSIM), "show", f"{FSIM_PIN}:{f}"], text=True)
            for line in blob.splitlines():
                cols = line.split("\t")
                if not cols:
                    continue
                tag = cols[0]
                if tag == "scalar" and len(cols) >= 4:
                    props.add(cols[3])
                elif tag == "curve" and len(cols) >= 5:
                    props.add(cols[3])
                    axes.add(cols[4])
                elif tag == "validity" and len(cols) >= 3:
                    axes.add(cols[2])
    check("P5A/P2 seed-v1 unique properties", len(props), 57, 0)
    check("P5A/P2 seed-v1 unique axes", len(axes), 8, 0)

    def map_kind(k):
        if k.startswith(("modulus_of_elasticity_bending", "young_modulus", "compression_", "shear_parallel_")) or k in {
            "bending_modulus_of_elasticity", "moisture_law_green_bending_modulus",
            "bending_mor", "modulus_of_rupture", "tension_perpendicular_maximum",
        }:
            return "Stress"
        if k == "density":
            return "Density"
        if k.startswith("side_hardness"):
            return "Force"
        if k == "work_to_maximum_load":
            return "EnergyDensity"
        if k == "specific_heat_capacity":
            return "SpecificHeat"
        if k == "thermal_conductivity_transverse":
            return "ThermalConductivity"
        if k in {"temperature", "T"}:
            return "Temperature"
        if k.endswith("_per_celsius"):
            return "InvTemp"
        if k.endswith("_per_celsius_squared"):
            return "InvTemp2"
        if (
            k.startswith(("specific_gravity", "nu_", "poisson_ratio", "wood_emc_hailwood_horrobin_", "source_"))
            or k.endswith(("_over_el", "_shrinkage_green_to_ovendry"))
            or k in {
                "moisture_content", "fiber_saturation_moisture_content",
                "moisture_law_intersection_moisture_content", "relative_humidity",
                "clear_specimen", "engineering_reference_model",
            }
        ):
            return "Dimensionless"
        return None

    unmapped = sorted(k for k in (props | axes) if map_kind(k) not in qk_variants)
    check("P2 §8.4 unmapped seed-v1 properties/axes", len(unmapped), 0, 0)

# 6. check_types.py hardening check: strip Rust // comments containing commas/brackets before splitting enum variants
sys.path.insert(0, str(ROOT / "planning/tools"))
import check_types  # noqa: E402

sample_enum = """
pub enum SampleTier {
    T1, // comment with comma, unmatched ( and < inside
    T2, // another, comment
    T3,
}
"""
defs = check_types.defined(sample_enum)
check_bool("check_types.py enum comment-comma hardening",
           {"SampleTier", "T1", "T2", "T3"}.issubset(defs),
           f"defined={sorted(defs)}")

print(f"drift={len(bad)}")
sys.exit(8 if bad else 0)
