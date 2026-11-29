"""AUD02 focused check of C033/C034/C040/C041 arithmetic (run 20261127T233000Z). Auditor-written; stdout only.
Inputs are P01's stated ranges plus figures the auditor fetched (see aud02_sources.txt for URLs and SHA-256).
Run: python3 -I aud02_baseline_check.py
"""
# --- Q3-2026 South-wide pine stumpage, UADA Q3-2026 PDF (fetched): pulp, CNS, saw $/t
P = (5.18, 16.78, 23.88)
print("25/25/50 mix value $/t:", round(0.25 * P[0] + 0.25 * P[1] + 0.5 * P[2], 3))
print("report 20/25/55 mix at Q3-2026 $/t:", round(0.20 * P[0] + 0.25 * P[1] + 0.55 * P[2], 3), "vs report $21.50")
print("report pulp premium %:", round(100 * (8 / P[0] - 1), 1), "| CNS premium %:", round(100 * (18 / P[1] - 1), 1),
      "| saw premium %:", round(100 * (28 / P[2] - 1), 1))
print("spreads pulp->CNS, CNS->saw $/t:", round(P[1] - P[0], 2), round(P[2] - P[1], 2))

# --- C033 baseline: envelope implied by P01's own input ranges
h = (4.0, 6.0, 8.0)
pbar = (15.0, 17.4, 20.0)
carry = (15.0, 25.0, 35.0)
refor = (300.0 / 28, 375.0 / 26.5, 450.0 / 25)
gross = [a * b for a, b in zip(h, pbar)]
print("gross $/ac/yr low/central/high:", [round(g, 1) for g in gross])
print("net envelope from stated ranges: min", round(gross[0] - carry[2] - refor[2], 1),
      "| central", round(gross[1] - carry[1] - refor[1], 1), "| max", round(gross[2] - carry[0] - refor[0], 1))
print("P01 pairing low (low gross, low cost):", round(gross[0] - carry[0] - refor[0], 1),
      "| high (high gross, high cost):", round(gross[2] - carry[2] - refor[2], 1), "| P01 reported 35/60/110")

# --- Rayonier Southern Timber, FY2025 10-K and Q4-2025 release (fetched via EDGAR)
ebitda, vol = 130.1e6, 6.841e6
for ac in (1.690e6, 1.715e6, 1.750e6):
    print(f"Rayonier ST: ${ebitda / ac:5.1f}/ac/yr EBITDA, {vol / ac:4.2f} t/ac/yr at {ac / 1e6:.3f}M ac")
print("Rayonier sales/t (sales $228.3M):", round(228.3e6 / vol, 2), "$/t vs Q4-2025 net stumpage $17.57/t")
print("upper-bound capex/ac if all $50.0M consolidated capex were Southern:", round(50.0e6 / 1.69e6, 1))

# --- report deal (E207)
gross_r = 333 * 2150
net_r = (gross_r - 350_000 - 300 * 333) / 10_000
print("report deal net $/ac/yr:", round(net_r, 2), "| gross $/ac/yr:", round(gross_r / 10_000, 2))
print("Rayonier/report ratio at 1.69-1.75M ac:", round(ebitda / 1.75e6 / net_r, 2), "-", round(ebitda / 1.69e6 / net_r, 2))

# --- C041 sums against C040 table
robust, market, contested = (3.0, 10.6, 34.3), (1.0, 5.7, 25.6), (0.0, 5.2, 32.7)
c = robust[1] + market[1]
print("robust+market central:", round(c, 1), "| % of $60:", round(100 * c / 60, 1), "| $M/yr:", round(c * 1e5 / 1e6, 2),
      "| capitalized at 4-5%: $M", round(c * 1e5 / 0.05 / 1e6, 1), "-", round(c * 1e5 / 0.04 / 1e6, 1))
print("robust+market HIGH sum:", round(robust[2] + market[2], 1), "$/ac/yr vs doubling threshold $60")
print("robust central without L3 (reclassified uncalibrated):", round(robust[1] - 2.0, 1))

# --- Kim & Cieszewski 2015 (JFES 31(1):38-46) Table 6, fetched
print("per-bid effect $0.8403/t on mean $44/t =", round(100 * 0.8403 / 44, 2), "% per bid; sealed-bid $2.091/t =",
      round(100 * 2.091 / 44, 2), "%")
