"""P01 lever headroom table and gym compute table (run 20261127T233000Z). Pure arithmetic on labelled inputs.
Headroom = value of the optimal decision minus a competent professional baseline, $/acre/yr, FS-1 (100,000 ac).
It is an upper bound on what any agent could add, NOT an AI-uplift estimate. Run: python3 -I p01_table.py
"""
AC = 100_000

# baseline (low, central, high)
h = (4.0, 6.0, 8.0)  # harvest green t/ac/yr [A]; Rayonier ~3.7-4.2 [S+U acreage]
pbar = (15.0, 17.4, 20.0)  # $/t weighted stumpage [S]: S2026 mix 17.4; Rayonier 2025 18.6-19.8
gross = tuple(a * b for a, b in zip(h, pbar))
net = (35.0, 60.0, 110.0)  # $/ac/yr net cash after carry + reforestation (p01_levers section 6; Rayonier EBITDA ~68-79)

L = {}
# computed in p01_levers.py
L["L1 rotation timing, deterministic (baseline within +-3..5 yr)"] = ("robust", 0.7, 1.2, 5.6)
L["L2 price-contingent timing (RW -> 0; OU half-life 10..2 yr, sigma .1-.2)"] = ("contested", 0.0, 1.0, 5.6)
L["L3 thinning regime fine-tuning (25-50% of wrong-binary cost 3-9)"] = ("robust", 0.7, 2.0, 4.5)
L["L10 carbon enrolment / extension choice (net -34..+10.6 at $7.75-18.25)"] = ("contested", 0.0, 1.5, 10.6)

# arithmetic levers
def merch(u, spread, hh, capture):
    return u * spread * hh * capture
L["L5 merchandising + destination (u 1-6% upgraded; spread $7-11.6/t [S]; +dest $0.25-1.5/t; capture .3-1)"] = (
    "market-model", merch(0.01, 7.1, h[0], 0.3) + 0.25 * h[0] * 0.3,
    merch(0.03, 9.0, h[1], 0.6) + 0.6 * h[1] * 0.6,
    merch(0.06, 11.6, h[2], 1.0) + 1.5 * h[2] * 1.0)
L["L6 sale format & procurement (1-5% of gross stumpage) [per-bidder effect missing]"] = (
    "market-model", 0.01 * gross[0], 0.025 * gross[1], 0.05 * gross[2])
L["L7 logging & haul (2-8% of $19-24/t cut&haul [S]; landowner capture 0-60%)"] = (
    "robust", 0.02 * 19 * h[0] * 0.0, 0.04 * 22 * h[1] * 0.4, 0.08 * 24 * h[2] * 0.6)
L["L4 silviculture targeting (5-15% of intensive-vs-report LEV gap ~$650/ac, x r) [unscoreable w/o calibrated response]"] = (
    "uncalibrated", 0.05 * 650 * 0.04 * 0.5, 0.10 * 650 * 0.05, 0.15 * 650 * 0.06)
L["L9 HBU (f 1-5% of acres over 30y; premium $500-3000/ac; agent +10-30% of premium)"] = (
    "contested", 0.01 * 500 * 0.1 / 30, 0.02 * 1500 * 0.2 / 30, 0.05 * 3000 * 0.3 / 30)
L["L12 capital allocation, FS-3 (turnover 2-10%/yr x edge 0-5% x $1.8-3k/ac; sign can be negative)"] = (
    "contested", 0.0, 0.05 * 0.02 * 2500, 0.10 * 0.05 * 3000)
L["L13 overhead/labour (mgmt+G&A $8-25/ac/yr [A/U] x automatable 20-60%)"] = (
    "robust", 8 * 0.2, 15 * 0.35, 25 * 0.6)
L["L11 tax structure (competent baseline already optimal; errors only)"] = ("constraint", 0.0, 0.0, 0.0)
L["L8 mill recovery/kiln (FS-1 owns no mills)"] = ("n/a FS-1", 0.0, 0.0, 0.0)

print(f"FS-1 baseline: gross stumpage ${gross[0]:.0f}/{gross[1]:.0f}/{gross[2]:.0f} per ac/yr; net cash ${net[0]:.0f}/{net[1]:.0f}/{net[2]:.0f}; "
      f"FS-1 net ${net[0] * AC / 1e6:.1f}/{net[1] * AC / 1e6:.1f}/{net[2] * AC / 1e6:.1f}M/yr")
print(f"{'lever':112s} | class        |  low | cent | high $/ac/yr | central % of net cash | FS-1 central $k/yr")
groups = {}
for k, (cls, lo, ce, hi) in L.items():
    print(f"{k:112s} | {cls:12s} | {lo:4.1f} | {ce:4.1f} | {hi:5.1f} | {100 * ce / net[1]:5.1f}% | {ce * AC / 1e3:7.0f}")
    g = groups.setdefault(cls, [0, 0, 0])
    g[0] += lo; g[1] += ce; g[2] += hi
print("\nby class (simple sums; levers overlap, highs are not jointly achievable):")
for cls, (lo, ce, hi) in groups.items():
    print(f"  {cls:12s}: low {lo:5.1f}  central {ce:5.1f}  high {hi:5.1f} $/ac/yr | central {100 * ce / net[1]:5.1f}% of central net cash")

# reference magnitudes outside FS-1
print("\nFS-3 mill reference (REPORT E218/E243, illustrative): 1-3% value recovery on $110m revenue = "
      f"${0.01 * 110:.1f}-{0.03 * 110:.1f}M/yr per 200 MMBF mill; mill draws 1.11 Mt/yr; at 50% sawlog share and 6 t/ac/yr "
      f"that is the sawlog output of ~{1.11e6 / (0.5 * 6) / 1e3:.0f}k ac -> ${0.01 * 110e6 / (1.11e6 / 3):.1f}-{0.03 * 110e6 / (1.11e6 / 3):.1f}/supplying-ac/yr")
print(f"Tax structure reference: 21% federal corporate rate x net cash ${net[0]:.0f}-{net[2]:.0f} = "
      f"${0.21 * net[0]:.1f}-{0.21 * net[2]:.1f}/ac/yr (a one-time structural choice, not a recurring agent lever)")

# ---------------------------------------------------------------- compute
print("\n=== gym compute for FS-1 (30 simulated years) ===")
trees = (2.5e7, 5.0e7)  # 250-500 trees/ac averaged over age classes and non-plantation acres [A]
records = (2.0e4, 4.0e5)  # 1,000-4,000 stands x 20-100 tree records [A]
ns_di = (170e-9, 380e-9)  # measured numpy, contended host (p01_compute.out.txt)
ns_dd = (2.3e-6, 3.0e-6)  # measured, incl. kd-tree build each year
buck = (2e-6, 50e-6)  # s per harvested stem, bucking DP [A]
stems_cut = (2.5e7, 6.0e7)
Y = 30
ep = {
    "R1 strata (500-5,000)": (500 * Y * 1e-6, 5000 * Y * 1e-5),
    "R2 tree records": (records[0] * Y * ns_di[0], records[1] * Y * ns_di[1]),
    "R3 individual trees, distance-independent": (trees[0] * Y * ns_di[0], trees[1] * Y * ns_di[1]),
    "R4 individual trees, distance-dependent": (trees[0] * Y * (ns_di[0] + ns_dd[0]), trees[1] * Y * (ns_di[1] + ns_dd[1])),
    "+ per-stem bucking (any R3/R4)": (stems_cut[0] * buck[0], stems_cut[1] * buck[1]),
}
print(f"tree-years per replicate: R3/R4 {trees[0] * Y:.1e}-{trees[1] * Y:.1e}; R2 records {records[0] * Y:.1e}-{records[1] * Y:.1e}")
for k, (a, b) in ep.items():
    print(f"  {k:45s}: {a:10.3g} - {b:10.3g} core-s per episode")
designs = {"robust lever, CRN": (5, 10, 2), "central": (10, 300, 3), "prove timing null to +-$0.5/ac/yr": (20, 20000, 5)}
print("episodes = worlds x paths x policies:")
for name, (w, n, p) in designs.items():
    E = w * n * p
    line = f"  {name:36s} {w:>3d} x {n:>6d} x {p} = {E:>9,d} episodes |"
    for k in ("R2 tree records", "R3 individual trees, distance-independent", "R4 individual trees, distance-dependent"):
        a, b = ep[k]
        line += f" {k.split()[0]} {E * a / 3600:.3g}-{E * b / 3600:.3g} core-h;"
    print(line)
# paths needed to bound a timing effect to +-$0.5/ac/yr (=$10/ac PV at r=5%): n = (2.8 sd / 10)^2
for sd in (116.1, 482.7):
    print(f"paths to bound timing gain within +-$0.5/ac/yr given paired sd ${sd}/ac: {(2.8 * sd / 10) ** 2:,.0f}")
# LLM-in-loop tokens
for steps, tok in ((30, 2e4), (30, 2e5)):
    print(f"LLM-in-loop: {steps} steps x {tok:.0e} tokens = {steps * tok:.1e} tokens/episode; x 9,000 episodes = {steps * tok * 9000:.1e} tokens")
print(f"30 m pixels in 100,000 ac: {AC * 4046.86 / 900:,.0f}; daily pixel-steps over 30 y: {AC * 4046.86 / 900 * 365 * 30:.2e}")
print(f"state memory R3/R4: {trees[1]:.0e} trees x 48-96 B = {trees[1] * 48 / 1e9:.1f}-{trees[1] * 96 / 1e9:.1f} GB per world")
