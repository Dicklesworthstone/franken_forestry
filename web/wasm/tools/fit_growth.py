"""Builds the browser stand data from the USDA Forest Service's public FIA tables.

    python3 -I web/wasm/tools/fit_growth.py FOLDER web/static/data/held-plots.json > web/wasm/data/growth.json

FOLDER holds TX_PLOT.zip, TX_COND.zip and TX_TREE.zip from https://apps.fs.usda.gov/fia/datamart/CSV/. The script
finds pairs of visits to planted loblolly plots in nine East Texas counties with no cutting between, fits the
growth, survival and height equations that crates/fforest-growth evaluates, and scores them on plots left out of the
fit. The three plots the page shows are always left out. The second file holds the trees of the plots left out, so that
the engine can grow them itself in the browser. Needs numpy and scipy.
"""
import collections
import csv
import io
import json
import math
import pathlib
import sys
import zipfile

import numpy as np
from scipy.optimize import least_squares, minimize

COUNTIES = {"403": "Sabine", "405": "San Augustine", "419": "Shelby", "241": "Jasper", "351": "Newton", "5": "Angelina", "347": "Nacogdoches", "457": "Tyler", "373": "Polk"}
SHOWN = [("Sabine", "55", 2019), ("Jasper", "53", 2020), ("Shelby", "36", 2020)]
BASAL = 0.005454154
BARK = 0.88
LOBLOLLY = "131"


def table(folder, name):
    z = zipfile.ZipFile(folder / f"{name}.zip")
    member = next(n for n in z.namelist() if n.lower().endswith(".csv"))
    return csv.DictReader(io.TextIOWrapper(z.open(member), "utf-8", errors="replace"))


num = lambda s: float(s) if s not in ("", None) else None
code = lambda s: s.split(".")[0] if s else ""


def load(folder):
    plots = {r["CN"]: r for r in table(folder, "TX_PLOT") if code(r["COUNTYCD"]) in COUNTIES and code(r["PLOT_STATUS_CD"]) == "1"}
    conds = collections.defaultdict(list)
    for r in table(folder, "TX_COND"):
        if r["PLT_CN"] in plots:
            conds[r["PLT_CN"]].append(r)
    good = {}
    for cn, cs in conds.items():
        c = cs[0]
        if len(cs) == 1 and code(c["STDORGCD"]) == "1" and code(c["FORTYPCD"]) == "161" and c["STDAGE"]:
            good[cn] = c
    pairs = [(plots[cn]["PREV_PLT_CN"], cn) for cn in good if plots[cn]["PREV_PLT_CN"] in good and int(plots[cn]["INVYR"]) > 2003]
    need = {c for p in pairs for c in p}
    trees = collections.defaultdict(list)
    for r in table(folder, "TX_TREE"):
        if r["PLT_CN"] in need:
            trees[r["PLT_CN"]].append(r)
    return plots, good, pairs, trees


def stand(a, b, plots, conds, trees):
    """One plot measured twice, or None when it was cut, lost trees, or has too little pine."""
    opening = [t for t in trees[a] if code(t["STATUSCD"]) == "1" and num(t["DIA"]) and num(t["TPA_UNADJ"]) and num(t["HT"])]
    later = {t["PREV_TRE_CN"]: t for t in trees[b] if t["PREV_TRE_CN"]}
    if not opening or not plots[b]["REMPER"] or code(conds[b]["TRTCD1"]) in ("10", "20", "30"):
        return None
    if any(code(t["AGENTCD"]) == "80" or code(t["STATUSCD"]) == "3" for t in later.values()):
        return None
    met = [(t, later.get(t["CN"])) for t in opening]
    if sum(m is not None for _, m in met) < 0.95 * len(met):
        return None
    ba = lambda t: BASAL * num(t["DIA"]) ** 2 * num(t["TPA_UNADJ"])
    total = sum(map(ba, opening))
    if sum(ba(t) for t in opening if code(t["SPCD"]) == LOBLOLLY) < 0.8 * total:
        return None
    got = height = 0.0
    for t in sorted(opening, key=lambda t: -num(t["DIA"])):
        take = min(num(t["TPA_UNADJ"]), 40 - got)
        if take <= 0:
            break
        got += take
        height += take * num(t["HT"])
    top = height / got
    p, q = plots[a], plots[b]
    if any(code(p[k]) != code(q[k]) for k in ("UNITCD", "COUNTYCD", "PLOT")):
        raise ValueError(f"Plot identity changed between {a} and {b}")
    rows = []
    row_ids = []
    kept = set()
    for t, m in met:
        if m is None or code(t["SPCD"]) != LOBLOLLY or not num(t["CR"]):
            continue
        d = num(t["DIA"])
        alive = code(m["STATUSCD"]) == "1"
        kept.add(t["CN"])
        row_ids.append(t["CN"])
        rows.append((d, num(t["HT"]), num(t["CR"]), num(t["TPA_UNADJ"]), sum(ba(u) for u in opening if num(u["DIA"]) > d), alive, num(m["DIA"]) if alive else None, num(m["HT"]) if alive else None))
    # Everything else on the plot competes for light, so the engine gets it too. A tree with no crown on record gets 40%.
    rest = [[num(t["DIA"]), num(t["HT"]), int(num(t["CR"]) or 40), round(num(t["TPA_UNADJ"]), 4)] for t in opening if t["CN"] not in kept]
    return {
        "row_ids": row_ids, "rest": rest, "a": a, "b": b, "county": COUNTIES[code(p["COUNTYCD"])], "plot": code(p["PLOT"]), "from": [int(p["MEASYEAR"]), int(p["MEASMON"])], "to": [int(q["MEASYEAR"]), int(q["MEASMON"])],
        "now": [[num(t["DIA"]), num(t["HT"]), int(num(t["CR"])), round(num(t["TPA_UNADJ"]), 4)] for t in trees[b] if code(t["STATUSCD"]) == "1" and num(t["DIA"]) and num(t["HT"]) and num(t["CR"]) and num(t["TPA_UNADJ"])],
        "years": float(q["REMPER"]), "age": int(float(conds[a]["STDAGE"])), "ba": total, "top": top, "rows": rows, "n": len(opening), "pines": sum(code(t["SPCD"]) == LOBLOLLY for t in opening),
    }


def design(s, r):
    d, h, cr, _, bal, *_ = r
    return [1, math.log(d), d * d, math.log(cr / 100), h / s["top"], s["ba"], bal]


def growth_observed(r):
    return r[5] and r[6] and r[6] >= r[0] - 0.2


def growth_histories(stands, trees):
    """Collapse repeat observations using FIA's previous-tree links in the loaded visits."""
    previous = {t["CN"]: t["PREV_TRE_CN"] for visit in trees.values() for t in visit if t["PREV_TRE_CN"]}
    histories = set()
    for s in stands:
        for cn, row in zip(s["row_ids"], s["rows"], strict=True):
            if not growth_observed(row):
                continue
            chain = set()
            while cn in previous:
                if cn in chain:
                    raise ValueError(f"Cycle in FIA tree history at {cn}")
                chain.add(cn)
                cn = previous[cn]
            histories.add(cn)
    return len(histories)


def fit(stands):
    live = [(s, r) for s in stands for r in s["rows"] if growth_observed(r)]
    # Diameter squared is left out: the fit does as well without it, and it would bend long projections upward.
    use = [0, 1, 3, 4, 5, 6]
    x = np.array([design(s, r) for s, r in live])[:, use]
    years = np.array([s["years"] for s, _ in live])
    dds = np.array([BARK**2 * (r[6] ** 2 - r[0] ** 2) for _, r in live]) * 5 / years
    scale = np.abs(x).max(0)
    z = x / scale
    # Log link, variance growing with the mean: least squares on (seen - fitted) / sqrt(fitted), reweighted.
    beta = np.zeros(len(use))
    beta[0] = math.log(dds.mean())
    for _ in range(40):
        mu = np.exp(np.clip(z @ beta, -6, 6))
        work = z @ beta + (dds - mu) / mu
        w = np.sqrt(mu)
        new, *_ = np.linalg.lstsq(z * w[:, None], work * w, rcond=None)
        if np.abs(new - beta).max() < 1e-10:
            break
        beta = new
    growth = np.zeros(7)
    growth[use] = beta / scale

    every = [(s, r) for s in stands for r in s["rows"]]
    xh = np.array([design(s, r) for s, r in every])
    keep = [0, 1, 4, 5, 6]
    zh = xh[:, keep]
    sh = np.abs(zh).max(0)
    zh = zh / sh
    t = np.array([s["years"] for s, _ in every])
    alive = np.array([r[5] for _, r in every])

    def loss(g):
        h = np.exp(np.clip(zh @ g, -14, 3)) * t
        return -(np.where(alive, -h, np.log(-np.expm1(-h))).sum()) + 1e-3 * (g[1:] ** 2).sum()

    start = np.zeros(len(keep))
    start[0] = -4.5
    got = minimize(loss, start, method="BFGS")
    hazard = np.zeros(7)
    hazard[keep] = got.x / sh

    grown = [(r[0], r[1], r[6], r[7]) for s, r in live if r[7] and r[7] > r[1] - 2]
    d0, h0, d1, h1 = map(np.array, zip(*grown))
    curve = lambda b, d: np.exp(b[0] + b[1] / (d + 1))
    ht = least_squares(lambda b: np.concatenate([(curve(b, d1) - curve(b, d0)) - (h1 - h0)]), [4.5, -7.0], loss="soft_l1", f_scale=3.0)
    return growth, hazard, ht.x, len(live), int((~alive).sum()), len(every)


def project(s, growth, hazard, height):
    trees = step(s, growth, hazard, height)
    return sum(BASAL * t[0] ** 2 * t[3] for t in trees), sum(t[3] for t in trees)


def step(s, growth, hazard, height):
    """The plot's trees after its interval, one year at a time, as the engine grows them."""
    trees = [[r[0], r[1], r[2], r[3], r[4]] for r in s["rows"]]
    other = s["ba"] - sum(BASAL * t[0] ** 2 * t[3] for t in trees)
    left = s["years"]
    while left > 1e-9:
        span = min(1.0, left)
        ba = other + sum(BASAL * t[0] ** 2 * t[3] for t in trees)
        order = sorted(trees, key=lambda t: -t[0])
        got = tall = 0.0
        for t in order:
            take = min(t[3], 40 - got)
            if take <= 0:
                break
            got += take
            tall += take * t[1]
        top = tall / got
        bal = {}
        run = 0.0
        for t in order:
            bal.setdefault(t[0], run)
            run += BASAL * t[0] ** 2 * t[3]
        moves = []
        for t in trees:
            x = np.array([1, math.log(t[0]), t[0] ** 2, math.log(t[2] / 100), t[1] / top, ba, bal[t[0]]])
            dds = math.exp(x @ growth)
            dib = BARK * t[0]
            grown = (math.sqrt(dib * dib + dds) - dib) / BARK * span / 5
            up = (math.exp(height[0] + height[1] / (t[0] + grown + 1)) - math.exp(height[0] + height[1] / (t[0] + 1)))
            moves.append((grown, up, math.exp(-math.exp(x @ hazard) * span)))
        for t, (g, u, k) in zip(trees, moves):
            t[0] += g
            t[1] += u
            t[3] *= k
        left -= span
    return trees


def main():
    folder = pathlib.Path(sys.argv[1])
    plots, conds, pairs, trees = load(folder)
    stands = [s for a, b in pairs if (s := stand(a, b, plots, conds, trees))]
    shown = {next(s["a"] for s in stands if (s["county"], s["plot"], s["from"][0]) == k) for k in SHOWN}
    places = {(s["county"], s["plot"]) for s in stands if s["a"] in shown}
    rng = np.random.default_rng(131)
    names = sorted({(s["county"], s["plot"]) for s in stands} - places)
    out = {names[i] for i in rng.permutation(len(names))[: len(names) // 5]}
    train = [s for s in stands if (s["county"], s["plot"]) not in out | places]
    test = [s for s in stands if (s["county"], s["plot"]) in out]
    growth, hazard, height, live, died, every = fit(train)
    score = []
    for s in test + [s for s in stands if s["a"] in shown]:
        ba, tpa = project(s, growth, hazard, height)
        seen = sum(BASAL * r[6] ** 2 * r[3] for r in s["rows"] if r[5])
        start = sum(BASAL * r[0] ** 2 * r[3] for r in s["rows"])
        score.append({"county": s["county"], "plot": s["plot"], "from": s["from"][0], "years": s["years"], "age": s["age"], "start": round(start, 1), "seen": round(seen, 1), "model": round(ba, 1), "shown": s["a"] in shown})
    held = [r for r in score if not r["shown"]]
    miss = np.array([r["model"] - r["seen"] for r in held])
    seen = np.array([r["seen"] for r in held])
    r2 = 1 - (miss**2).sum() / ((seen - seen.mean()) ** 2).sum()
    fitted = {(s["county"], s["plot"]) for s in train}
    if fitted & (places | out) or places & out:
        raise ValueError("Training, test and illustration plots must be disjoint")
    visits = [{s[key] for s in stands if (s["county"], s["plot"]) in group for key in ("a", "b")}
              for group in (fitted, out, places)]
    if sum(map(len, visits)) != len(set.union(*visits)):
        raise ValueError("A plot visit belongs to multiple groups")
    print(f"Fit: {len(train)} intervals on {len(fitted)} plots, {live} growth observations "
          f"from {growth_histories(train, trees)} linked tree histories, "
          f"{died} deaths in {every} pine records", file=sys.stderr)
    print(f"Held out: {len(held)} intervals on {len(out)} plots, plus {len(places)} separate illustration plots", file=sys.stderr)
    print("dds", growth, "\nhazard", hazard, "\nheight", height, file=sys.stderr)
    print(f"held out: bias {miss.mean():.1f} ft2, median miss {np.median(np.abs(miss)):.1f} ft2, {np.median(np.abs(miss) / seen) * 100:.1f}%, R2 {r2:.3f}", file=sys.stderr)
    for r in score[-3:]:
        print(r, file=sys.stderr)
    for s in stands:
        if s["a"] in shown:
            old = dict(s, years=1.0, ba=0, rows=[(*t, 0) for t in s["now"]])
            path = []
            for _ in range(5):
                old["ba"] = sum(BASAL * r[0] ** 2 * r[3] for r in old["rows"])
                path.append(round(old["ba"]))
                old["years"] = 6.0
                old["rows"] = step(old, growth, hazard, height)
            print(s["county"], s["plot"], "basal area every 6 years from age", s["age"] + round(s["years"]), path, len(s["now"]), "trees", file=sys.stderr)
    if len(sys.argv) > 2:
        plots_out = [{
            "county": s["county"], "plot": s["plot"], "from": s["from"][0], "years": s["years"], "pines": len(s["rows"]),
            "seen": round(sum(BASAL * r[6] ** 2 * r[3] for r in s["rows"] if r[5]), 1),
            "trees": [[r[0], r[1], int(r[2]), round(r[3], 4)] for r in s["rows"]] + s["rest"],
        } for s in test]
        pathlib.Path(sys.argv[2]).write_text(json.dumps(plots_out, separators=(",", ":")) + "\n")
    where = {k: i for i, k in enumerate(SHOWN)}
    picked = sorted((s for s in stands if s["a"] in shown), key=lambda s: where[(s["county"], s["plot"], s["from"][0])])
    json.dump({
        "source": "USDA Forest Service, Forest Inventory and Analysis, Texas tables, FIA DataMart CSV",
        "counties": sorted(set(COUNTIES.values())),
        # Keep the published wire keys. "plots" counts intervals and "trees" counts growth observations.
        "fit": {"plots": len(train), "trees": live, "died": died, "bark": BARK, "growth": [float(f"{v:.8g}") for v in growth], "hazard": [float(f"{v:.8g}") for v in hazard], "height": [float(f"{v:.8g}") for v in height]},
        "score": {"plots": len(held), "median_ft2": round(float(np.median(np.abs(miss))), 1), "median_pct": round(float(np.median(np.abs(miss) / seen) * 100), 1), "r2": round(float(r2), 3), "rows": score},
        "plots": [{k: s[k] for k in ("county", "plot", "from", "to", "years", "age")} | {
            "now": sorted(s["now"], key=lambda t: -t[0]), "trees": [[r[0], r[1], int(r[2]), round(r[3], 4), r[6], r[7]] for r in sorted(s["rows"], key=lambda r: -r[0])]} for s in picked],
    }, sys.stdout, separators=(",", ":"))
    print()


if __name__ == "__main__":
    main()
