"""Export the two one-cohort examples for the home page, without running growth in the browser.

Run as a Cargo runner to export on the worker, or read an existing store.
    rch exec --require-remote -- cargo run -j 2 --locked -q --target x86_64-unknown-linux-gnu \
        --config 'target.x86_64-unknown-linux-gnu.runner=["python3","-BI","web/tools/rotation.py","--run"]' \
        -p fforest-cli --example forest_stand -- ./sim-rotations --rotations
    python3 -BI web/tools/rotation.py ./sim-rotations

The input is the saved store (example.json, forest/stands/S1.json and the two
forest/columns/*.json). Compare stdout to web/src/model/rotation.json.
Times are January boundaries, after any cut but before this year's growth.
Trees planted this year enter the volume account at age one next year.
"""
import json
import math
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile

START = 2026
END = 2075


def packed(x):
    """The tree slab stores measurements at single precision."""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def check(condition, message):
    if not condition:
        raise ValueError(message)


def close(a, b, context):
    check(math.isclose(a, b, rel_tol=0, abs_tol=1e-8), f"{context} ({a} vs {b})")


def read_arm(root, arm, stand, thin):
    column = arm["column"]
    check(re.fullmatch(r"COL-[a-f0-9]{64}", column), "invalid column ID")
    saved = json.loads((root / "forest/columns" / f"{column}.json").read_bytes())
    production = arm["production"]
    check(production == saved["production"] and production["unit"] == "ft3/ac", "expected cubic feet per acre")
    basis = production["basis"]
    check(saved["column"]["regime"] == arm["regime"], "regime differs from the summary")
    check(saved["world"] == basis["world"] == stand["world"] and "Sim" in saved["world"],
          "expected the same simulated world")
    check(saved["column"]["belief"] == basis["belief"] and basis["belief"]["cut"] == stand["cut"]
          and basis["belief"]["stand"] == saved["column"]["stand"] == stand["meta"]["stand"] == "S1"
          and basis["horizon_y"] == saved["horizon_y"] == stand["horizon_y"], "wrong stand or horizon")
    check(arm["validity"] == saved["column"]["validity"] == {"out": [["m-fvs-sn-v1", 12]], "out_share": "6/25"},
          "review the validity warning on the figure")
    rotation = arm["rotation"]
    check(rotation == saved["rotation"], "column differs from the example summary")
    cuts = {h["cut_on"]["year"]: h for h in rotation["harvests"]}
    plants = {p["planted_on"]["year"]: p for p in rotation["plantings"]}
    check(len(rotation["harvests"]) == 2 + int(thin) and list(cuts) == ([2026] if thin else []) + [2041, 2073],
          "unexpected harvests")
    check(len(rotation["plantings"]) == 2 and list(plants) == [2042, 2074], "unexpected planting years")
    dates = [h["cut_on"] for h in cuts.values()] + [p[k] for p in plants.values() for k in ("planted_on", "established_on")]
    check(all(d["day"] == d["month"] == 1 for d in dates), "expected January 1 boundaries")
    balances = [s["balance"] for s in saved["step_witnesses"]]
    check(len(balances) == END - START + 1, "expected 50 balances")

    # Standing and removed volume come directly from the Rust balances.
    # In this particular fixture all live trees are alike. Recover diameter
    # from their volume, the supplied height increment and surviving density.
    tree, = stand["trees"]
    stock, = stand["survival"]
    rates = stand["rates"]
    tpa, height = tree["tpa"], tree["ht_ft"]
    check(tree["species"] == 131 and tree["tpa"] == 220 and stock["group"] == "131",
          "the diagrams assume 220 loblolly pines")
    survival = math.exp(0.2 * math.log1p(-rates["mortality_probability_5y"]))
    removed = 0.0
    rows = []
    for i, b in enumerate(balances):
        year = START + i
        check(all(len(v) == 6 and all(math.isfinite(x) for x in v) for v in b.values()), f"{year} product vectors")
        close(sum(b["reclass_in"]), sum(b["reclass_out"]), f"{year} reclassification")
        if i:
            check(b["opening"] == balances[i - 1]["closing"], f"{year} opening does not follow previous closing")
        else:
            close(sum(b["opening"]), production["opening"], "initial volume")
        for k in range(6):
            close(b["opening"][k] + b["accretion"][k] - b["mortality"][k] - b["removals"][k]
                  + b["reclass_in"][k] - b["reclass_out"][k] + b["storage_adjustment"][k],
                  b["closing"][k], f"{year} product {k}")
        cut = sum(b["removals"])
        check((cut > 0) == (year in cuts) and cut >= 0, f"{year} removal")
        if year in cuts:
            harvest = cuts[year]
            close(tpa, harvest["opening_tpa"], f"{year} trees before harvest")
            close(tpa - harvest["removed_tpa"], harvest["residual_tpa"], f"{year} trees after harvest")
            tpa = harvest["residual_tpa"]
            check((tpa > 0) == (year == START), f"{year} residual stock")
        removed += cut
        standing = sum(b["opening"]) - cut
        if tpa:
            dbh = packed(math.sqrt(standing / (0.42 * math.pi / 576 * height * tpa)))
            close(standing, 0.42 * math.pi / 576 * dbh**2 * height * tpa, f"{year} packed tree volume")
            if not i:
                close(dbh, tree["dbh_in"], "initial diameter")
            elif year - 1 in plants:
                close(dbh, packed(stock["stock_dbh_in"]), f"{year} age-one diameter")
        else:
            close(standing, 0, f"{year} bare stand")
            height = dbh = 0.0
        planted = plants[year]["planted_tpa"] if year in plants else 0
        rows.append(dict(year=year, trees=tpa, dbh=dbh, height=height, volume=standing, removed=removed, planted=planted))
        if planted:
            check(not tpa and plants[year]["established_on"]["year"] == year + 1, "expected age-one establishment")
            tpa = plants[year]["stored_tpa"]
            close(tpa, planted * stock["first_year_survival"], f"{year} survivors")
            height = packed(stock["stock_ht_ft"])
        elif tpa:
            tpa = packed(tpa * survival)
            height = packed(height + rates["height_increment_ft_5y"] / 5)
    close(removed, production["removals"], "all removals")
    close(standing, production["standing"], "terminal stock")
    close(standing + removed, production["standing_plus_removals"], "total wood")
    felled = [dict(year=year, trees=h["removed_tpa"]) for year, h in cuts.items()]
    return column, felled, rows


def export(root):
    example = json.loads((root / "example.json").read_bytes())
    stand = json.loads((root / "forest/stands/S1.json").read_bytes())
    other = example["unthinned"]
    check(example["production"]["basis"] == other["production"]["basis"], "comparison bases differ")
    check(example["column"] != other["column"], "expected two different regimes")
    check(stand["cut"] == example["cut"] and stand["horizon_y"] == END - START, "wrong opening stand")
    for name, arm, thin in [("thinned", example, True), ("left", other, False)]:
        column, felled, rows = read_arm(root, arm, stand, thin)
        yield f' "{name}": {{"column": "{column}",\n "felled": {json.dumps(felled)},\n "years": [\n' + ",\n".join(
            "  " + json.dumps(row, allow_nan=False) for row in rows
        ) + "\n ]}"


def emit(root):
    units = dict(trees="trees/ac", dbh="in", height="ft", volume="ft3/ac", removed="ft3/ac", planted="seedlings/ac")
    print('{\n "units": ' + json.dumps(units) + ",\n" + ",\n".join(export(root)) + "\n}")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--run"]:
        binary = Path(sys.argv[2]).resolve()
        check(binary.name == "forest_stand" and sys.argv[3:] == ["./sim-rotations", "--rotations"],
              "expected forest_stand ./sim-rotations --rotations")
        with tempfile.TemporaryDirectory() as scratch:
            subprocess.run([binary, *sys.argv[3:]], cwd=scratch, stdout=subprocess.DEVNULL, check=True)
            emit(Path(scratch) / "sim-rotations")
    elif len(sys.argv) == 2:
        emit(Path(sys.argv[1]))
    else:
        raise SystemExit("usage: rotation.py STORE")
