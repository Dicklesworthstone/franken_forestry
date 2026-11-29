#!/usr/bin/env python3
"""B2 Fermi arithmetic for forest-state size and simulation cost.
Every input is labelled with its source: E### (MOR_CASE), X-B2-n (this pass's
probes), or [U] (assumption / unverified practice). Usage: python3 -I b2_fermi.py
"""
import math

AC_M2 = 4046.8564224          # m^2 per acre (exact definition)
PIX_M2 = 30.0 * 30.0          # TreeMap pixel, E255/E285

def line(label, value, note=""):
    print(f"{label:<66} {value:>16} {note}")

print("== 1. Support counts for FS-1 (100,000 ac, question_of_record FS-1)")
A = 100_000
pix = A * AC_M2 / PIX_M2
line("30 m pixels in 100,000 ac", f"{pix:,.0f}", "E255")
fia_density_ac = 6_000          # one permanent plot per ~6,000 ac, E252 (DIGEST)
line("FIA permanent plots expected inside 100,000 ac", f"{A / fia_density_ac:.1f}", "E252")
for stand_ac in (40, 100):      # [U] typical southern plantation stand size
    line(f"stands at {stand_ac} ac mean size", f"{A / stand_ac:,.0f}", "[U]")
stands = A / 40                 # conservative (more stands)
recs = 200                      # [U] tree records per stand after compression; FVS fixture snt01.tre has 30
line("pixel tree lists / stand tree lists (records ratio, same recs each)", f"{pix / stands:.0f}x", "derived")

print("\n== 2. Cruise sampling error vs FIA at ownership scale")
for cv, n in ((0.30, 15), (0.50, 15), (0.30, 25)):   # [U] plot-to-plot CV, plots per stand
    line(f"stand cruise SE% (CV={cv:.0%}, n={n})", f"{100 * cv / math.sqrt(n):.1f}%", "[U] inputs")
n_fia = A / fia_density_ac
line("ownership-level SE% from FIA alone (CV=100% across conditions)", f"{100 * 1.0 / math.sqrt(n_fia):.0f}%", "[U] CV")
line("ownership SE% from 2,500 independent stand cruises at 7.7%", f"{7.7 / math.sqrt(stands):.2f}%", "sampling only")

print("\n== 3. Compute per world-episode (growth), FS-1")
years, members = 30, 64          # 30 simulated years (FS-1); 64 particles [DESIGN]
ns_probe = 9.8                   # X-B2-1 measured (synthetic FVS-SN form), single thread under load
ns_plan = 100.0                  # planning number: 10x the probe for full variant logic [TARGET]
tree_steps = stands * recs * years * members
line("tree-steps per episode (2,500 stands x 200 rec x 30 y x 64 members)", f"{tree_steps:.2e}", "")
for ns in (ns_probe, ns_plan):
    s1 = tree_steps * ns * 1e-9
    line(f"  single-thread seconds at {ns:.0f} ns/tree-step", f"{s1:,.0f}", "")
    line(f"  36-core seconds (ideal scaling) at {ns:.0f} ns/tree-step", f"{s1 / 36:,.1f}", "E008 36 cores")

print("\n== 4. Merchandising (bucking) cost, FS-1")
us_buck = 2.1                    # X-B2-1 measured, one stem, 3 products, 1-ft grid
tpa_harvest = 1.5                # [U] each record harvested ~1.5 times on average (thin + final) over 30 y
stems_bucked = stands * recs * members * tpa_harvest
line("records bucked per episode (record = representative stem)", f"{stems_bucked:.2e}", "")
line("  single-thread seconds at 2.1 us/stem", f"{stems_bucked * us_buck * 1e-6:,.0f}", "")
# Reporting: projecting merchandised yield every year for every record multiplies this by years.
line("  if every record is re-bucked every year for reporting (x30)", f"{stems_bucked / tpa_harvest * years * us_buck * 1e-6:,.0f} s", "-> cache by (record, spec)")

print("\n== 5. Memory per world")
bytes_rec = 32                   # [DESIGN] f32 dbh, ht, cr, tpa, defect; u16 species; u8 codes; u32 id
mem = stands * recs * members * bytes_rec
line("resident tree records, all members (GiB)", f"{mem / 2**30:.2f}", "")
line("FS-3 at 2,000,000 ac (x20) (GiB)", f"{20 * mem / 2**30:.1f}", "E008 256 GiB host")
line("pixel-unit alternative for FS-1 (GiB)", f"{pix * recs * members * bytes_rec / 2**30:,.0f}", "")

print("\n== 6. Contrast determinacy (common draws), GB-12 form")
sigma = 0.20                     # [U] 1-SD relative error of a 30-year stand volume level
for rho in (0.0, 0.5, 0.9, 0.97):
    sd = sigma * math.sqrt(2 - 2 * rho)
    line(f"SD of a regime contrast, sigma=20% each arm, rho={rho}", f"{100 * sd:.1f}%", "")
true_contrast = 0.10             # [U] a 10% regime difference
rho_req = 1 - (true_contrast / 2) ** 2 / (2 * sigma ** 2)
line("rho needed so a 10% contrast is 2 SD from zero", f"{rho_req:.3f}", "derived")

print("\n== 7. Assimilation cadence vs rotation")
for name, rot, remeas in (("FS-1 loblolly", 28, 6), ("FS-2 Douglas-fir", 50, 10)):  # E207, FS-2; E252
    line(f"{name}: FIA remeasurement intervals per rotation ({rot} y / {remeas} y)", f"{rot / remeas:.1f}", "E252")
line("FIA remeasurements resolvable inside a 24-month program window (South)", f"{24 / 12 / 6 * 100:.0f}% of a panel cycle", "annual panels")
# FIA annualized design: ~1/5..1/7 of plots measured each year in the East/South (E252: 5-7 y cycle)
for cyc in (5, 7):
    line(f"share of a state's plots remeasured per year, {cyc}-y cycle", f"{100 / cyc:.0f}%", "E252")
