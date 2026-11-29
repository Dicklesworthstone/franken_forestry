#!/usr/bin/env python3
"""B2 probe: parse an FVS summary-table file (*.sum / *.sum.save) and compute
regime contrasts against the first run (the control).

Read-only analysis of an FVS regression fixture. Usage:
    python3 -I b2_fvs_sum_contrast.py <path/to/snt01.sum.save>

Column layout (28 columns) is inferred from the fixture itself: year, age, TPA,
BA, SDI, CCF, TopHt, QMD, TCuFt, MCuFt, SCuFt, BdFt | removals RTPA, RTCuFt,
RMCuFt, RSCuFt, RBdFt | after-treatment BA, SDI, CCF, TopHt, QMD | period length,
accretion (cuft/ac/yr), mortality (cuft/ac/yr), MAI, forest type, size/stock.
The column naming is an inference [U]; the arithmetic below uses only TPA, QMD,
TCuFt, BdFt, the removal volumes, period length, accretion and mortality.
"""
import sys


def parse(path):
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
            cur["rows"].append({
                "year": int(f[0]), "age": int(f[1]), "tpa": f[2], "ba": f[3],
                "qmd": f[7], "tcuft": f[8], "mcuft": f[9], "bdft": f[11],
                "r_tpa": f[12], "r_tcuft": f[13], "r_bdft": f[16],
                "plen": f[22], "acc": f[23], "mort": f[24],
            })
    return runs


def summarize(run):
    rows = run["rows"]
    last = rows[-1]
    rem_cuft = sum(r["r_tcuft"] for r in rows)
    rem_bdft = sum(r["r_bdft"] for r in rows)
    mort_cuft = sum(r["mort"] * r["plen"] for r in rows)
    acc_cuft = sum(r["acc"] * r["plen"] for r in rows)
    return {
        "label": run["label"], "span": f'{rows[0]["year"]}-{last["year"]}',
        "tpa_end": last["tpa"], "qmd_end": last["qmd"],
        "tcuft_end": last["tcuft"], "bdft_end": last["bdft"],
        "rem_cuft": rem_cuft, "rem_bdft": rem_bdft,
        "total_cuft": last["tcuft"] + rem_cuft,
        "total_bdft": last["bdft"] + rem_bdft,
        "mort_cuft": mort_cuft, "acc_cuft": acc_cuft,
    }


def main():
    runs = parse(sys.argv[1])
    sums = [summarize(r) for r in runs]
    hdr = ("run", "label", "span", "TPA_end", "QMD_end", "TCuFt_end", "BdFt_end",
           "rem_CuFt", "rem_BdFt", "total_CuFt", "total_BdFt", "mort_CuFt", "acc_CuFt")
    print("\t".join(hdr))
    for i, s in enumerate(sums):
        print("\t".join(str(x) for x in (
            i, s["label"], s["span"], s["tpa_end"], s["qmd_end"], s["tcuft_end"],
            s["bdft_end"], round(s["rem_cuft"]), round(s["rem_bdft"]),
            round(s["total_cuft"]), round(s["total_bdft"]), round(s["mort_cuft"]),
            round(s["acc_cuft"]))))
    c = sums[0]
    print("\ncontrasts vs run 0 (same stand, same start year 1990, runs 1-2 only):")
    for i in (1, 2):
        s = sums[i]
        print(f"run {i}: standing TCuFt {100*(s['tcuft_end']/c['tcuft_end']-1):+.1f}%  "
              f"standing BdFt {100*(s['bdft_end']/c['bdft_end']-1):+.1f}%  "
              f"total(standing+removed) TCuFt {100*(s['total_cuft']/c['total_cuft']-1):+.1f}%  "
              f"total BdFt {100*(s['total_bdft']/c['total_bdft']-1):+.1f}%  "
              f"QMD {s['qmd_end']} vs {c['qmd_end']}  "
              f"cumulative mortality {round(s['mort_cuft'])} vs {round(c['mort_cuft'])} cuft/ac")
    # Mortality share of the control's gross growth.
    print(f"\nrun 0 cumulative mortality / cumulative accretion = "
          f"{c['mort_cuft']/c['acc_cuft']:.2f}")


if __name__ == "__main__":
    main()
