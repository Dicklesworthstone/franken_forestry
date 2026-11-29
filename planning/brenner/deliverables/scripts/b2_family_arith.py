#!/usr/bin/env python3
"""B2 probe 2 (pane cc_2 restart): arithmetic for the belief-over-(forest, model) design.

Read-only. Deterministic. Usage:
    python3 -I b2_family_arith.py <path/to/snt01.sum.save>

Sections
  1. First-order mortality flip margin of the snt01 thin-vs-control contrast (FVS fixture, X-B2-2).
  2. How many FIA remeasured plot pairs move the weight between two growth-family members.
  3. Clustered (county) design effect on the holdout-coverage gate.
  4. Known-answer parameter-recovery gate, exact binomial.
  5. Ownership-scale uncertainty: common-mode model bias vs per-stand cruise error.
  6. Confirmation-campaign compute with B2 kernel costs (B3 / B5 workloads).

Inputs are labelled: E### (MOR_CASE), X-B2-n (this pass's probes), FIX (FVS fixture),
or [U] (assumption / unverified practice). Nothing here is a forestry result except
section 1, which only re-reads FVS's own regression output.
"""
import math
import sys


def parse_sum(path):
    runs, cur = [], None
    with open(path) as fh:
        for line in fh:
            tok = line.split()
            if not tok:
                continue
            if tok[0] == "-999":
                cur = {"label": tok[2], "rows": []}
                runs.append(cur)
                continue
            if cur is None or len(tok) < 28:
                continue
            f = [float(x) for x in tok[:28]]
            cur["rows"].append({"tcuft": f[8], "r_tcuft": f[13], "plen": f[22],
                                "acc": f[23], "mort": f[24]})
    return runs


def totals(run):
    rows = run["rows"]
    acc = sum(r["acc"] * r["plen"] for r in rows)
    mort = sum(r["mort"] * r["plen"] for r in rows)
    rem = sum(r["r_tcuft"] for r in rows)
    return {"start": rows[0]["tcuft"], "end": rows[-1]["tcuft"], "acc": acc, "mort": mort, "rem": rem}


def binom_sf(k, n, p):
    """P(X >= k), X ~ Binomial(n, p), exact."""
    tot = 0.0
    for i in range(k, n + 1):
        lp = (math.lgamma(n + 1) - math.lgamma(i + 1) - math.lgamma(n - i + 1)
              + i * math.log(p) + (n - i) * math.log1p(-p))
        tot += math.exp(lp)
    return min(tot, 1.0)


def p_in_band(n, p, lo, hi):
    k_lo = math.ceil(lo * n - 1e-12)
    k_hi = math.floor(hi * n + 1e-12)
    return binom_sf(k_lo, n, p) - binom_sf(k_hi + 1, n, p)


def line(label, value, note=""):
    print(f"{label:<78} {value:>14} {note}")


def main():
    print("== 1. snt01 thin-vs-control: first-order mortality flip margin (FIX)")
    runs = parse_sum(sys.argv[1])
    c, t = totals(runs[0]), totals(runs[1])
    d_acc = t["acc"] - c["acc"]
    d_mort = t["mort"] - c["mort"]
    contrast = (t["end"] + t["rem"]) - (c["end"] + c["rem"])
    line("control: gross accretion, mortality (cuft/ac over 50 y)", f"{c['acc']:.0f}, {c['mort']:.0f}", "FIX")
    line("thinned: gross accretion, mortality (cuft/ac over 50 y)", f"{t['acc']:.0f}, {t['mort']:.0f}", "FIX")
    line("contrast in total cubic (standing + removed), cuft/ac", f"{contrast:+.0f}", "FIX")
    line("  = d_accretion - d_mortality", f"{d_acc:+.0f} - ({d_mort:+.0f}) = {d_acc - d_mort:+.0f}", "identity (rounding)")
    k_star = -d_acc / -d_mort
    line("mortality multiplier k (both arms) at which the cubic contrast changes sign", f"{k_star:.3f}", "first order")
    line("  i.e. the sign survives unless FVS-SN overstates mortality by more than", f"{1 / k_star:.2f}x", "first order")

    print("\n== 2. FIA remeasurement pairs needed to move a family weight (log BF >= ln 20)")
    # Two members differ by a mean relative bias delta in 5-y plot volume growth; plot-level
    # residual CV of 5-y growth is cv. Expected log Bayes factor per pair ~ delta^2 / (2 cv^2)
    # (Gaussian, known variance). Clustered data: divide information by the design effect.
    target = math.log(20.0)
    for delta in (0.05, 0.10, 0.20):          # [U] member disagreement in untreated growth
        for cv in (0.5, 1.0):                  # [U] plot-level CV of 5-y net growth
            for m, icc in ((1, 0.0), (10, 0.1)):  # [U] plots per county, intra-county correlation
                deff = 1 + (m - 1) * icc
                n = math.ceil(target * deff * 2 * cv * cv / (delta * delta))
                line(f"delta={delta:.2f} cv={cv:.1f} plots/county={m:<2} icc={icc:.1f}", f"{n:,} pairs",
                     "B5 KILL-FF-DATA floor = 200")

    print("\n== 3. GATE-GROW-HOLDOUT-01: 80% intervals, band [0.72, 0.88], by effective n")
    for n_eff in (100, 200, 400):
        row = []
        for p in (0.65, 0.72, 0.80, 0.88, 0.95):
            row.append(f"{p:.2f}:{p_in_band(n_eff, p, 0.72, 0.88):.3f}")
        line(f"n_eff={n_eff}  P(pass | true coverage)", "  ".join(row))
    for m, icc in ((10, 0.05), (10, 0.10), (20, 0.10)):
        deff = 1 + (m - 1) * icc
        line(f"plot pairs needed for n_eff=200 at {m} plots/county, icc={icc:.2f}",
             f"{math.ceil(200 * deff):,} in >= {math.ceil(200 * deff / m)} counties", "[U] icc")

    print("\n== 4. GATE-GROW-RECOVER-01: refit recovers planted coefficients (within 2 SE)")
    p_ok = 2 * 0.5 * (1 + math.erf(2 / math.sqrt(2))) - 1
    for reps, k in ((100, 90), (200, 182)):
        line(f"replicates={reps}, PASS if >= {k} within 2 SE: P(PASS | calibrated p={p_ok:.3f})",
             f"{binom_sf(k, reps, p_ok):.4f}")
        for p in (0.85, 0.80):
            line(f"   P(PASS | SEs understated, true within-2SE rate p={p:.2f})", f"{binom_sf(k, reps, p):.4f}")

    print("\n== 5. Ownership-scale relative SD of standing volume (FS-1, 2,500 stands)")
    n_st = 2500                                  # X-B2 Fermi (40 ac stands)
    s_stand = 0.077                              # X-B2-3 stand cruise SE (CV 30 %, 15 plots) [U]
    for s_bias in (0.0, 0.05, 0.10, 0.20):       # [U] common-mode model or cruise-method bias
        tot = math.sqrt(s_bias ** 2 + s_stand ** 2 / n_st)
        share = (s_bias ** 2) / (tot ** 2) if tot > 0 else 0.0
        line(f"common-mode SD {s_bias:.2f} + independent stand SE 0.077", f"{100 * tot:.2f}%",
             f"common-mode share {100 * share:.1f}%")
    # Monte Carlo error from R_s tree-list realizations per stand, relative to the stand SE
    for r_s in (1, 4, 8, 16):
        line(f"per-stand MC SD with R_s={r_s} realizations, as a fraction of the stand SE",
             f"{1 / math.sqrt(r_s):.2f}")

    print("\n== 6. Confirmation-campaign compute with B2 kernel costs")
    ns_rec_year = (9.4, 100.0)                   # X-B2-1 measured (synthetic FVS-SN form); 10x planning
    recs = 200                                   # [DESIGN] records per stand after compression
    for name, stands, years, worlds, classes, arms in (
            ("B5 wedge request (25 stands)", 25, 30, 80, 5, 2),
            ("FS-1 full ownership (2,500 stands)", 2500, 30, 80, 5, 2)):
        rec_years = stands * recs * years * worlds * classes * arms
        for ns in ns_rec_year:
            s = rec_years * ns * 1e-9
            line(f"{name}: {rec_years:.2e} record-years at {ns:g} ns", f"{s:,.1f} s 1-core",
                 f"{s / 36:,.1f} s on 36 cores")
    harvest_stems = 2500 * recs * 1.5 * 80 * 5 * 2   # each record bucked ~1.5x over 30 y [U]
    line("FS-1 request: stems bucked (record = representative stem), at 2.0 us each",
         f"{harvest_stems * 2.0e-6:,.0f} s 1-core", f"{harvest_stems * 2.0e-6 / 36:,.0f} s on 36 cores")


if __name__ == "__main__":
    main()
