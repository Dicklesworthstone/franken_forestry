"""Compare both 3DEP work units on the exact same footprint cells.

The primary study is read-only. Use ground where both planes exist and
structure only where both have normalized first returns. Write an explicit
row for underpowered and empty comparisons and preserve every cell.
"""
import argparse
import base64
from math import isfinite
from pathlib import Path
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_capture import digest
from atlas_payload import decode, encode
from atlas_verify import FOOTPRINTS, PLAN, checked, index, require
from lidar_capture import Source
from lidar_footprints import activities
from lidar_points import Clips, inverse, margins, pack, sha
from lidar_sources import clip_rows, index as survey_index, object_rows, objects
from lidar_surfaces import read, write
from treatment_history_report import tabulate

SELECTION = "3b509c61b727f8aac162f51aa6157a4f467e2b37e7606a7bb5fb40c06e73cf6a"
MEASUREMENTS = "d5626dc198d84db0376e8eca84f5fdeb49720c90784f34ea74fb6e508ecb1695"
MIN_COMMON = 100


def categories(left, right):
    """Count mutually exclusive states. The union is support on at least one date."""
    return dict(primary_only=int((left & ~right).sum()), second_only=int((right & ~left).sum()),
                both=int((left & right).sum()), neither=int((~left & ~right).sum()))


def paired(values):
    require(np.isfinite(values).all(), "Invalid matched difference")
    if len(values) < MIN_COMMON:
        return dict(mean=None, mae=None, median_abs=None, p95_abs=None)
    errors = np.abs(values)
    middle, high = np.quantile(errors, [.5, .95])
    return dict(mean=float(values.mean()), mae=float(errors.mean()), median_abs=float(middle), p95_abs=float(high))


def masks(data):
    terrain, structure = np.isfinite(data["surface"][:, 0]), np.isfinite(data["p95"])
    require(np.array_equal(structure, terrain & (data["first"] > 0)) and
            np.all((data["first"] >= data["over5"]) & (data["over5"] >= 0)) and
            np.all(data["over5"][~structure] == 0), "Invalid coverage")
    return terrain, structure


def compare(key, primary, second):
    require(all(np.array_equal(primary[k], second[k]) for k in ("cell", "core")), "Misaligned surveys")
    a, b = masks(primary), masks(second)
    for zone, keep in (("footprint", np.ones(len(primary["cell"]), bool)), ("interior", primary["core"])):
        row = dict(activity_cn=key, zone=zone, centers=int(keep.sum()))
        for name, x, y in zip(("ground", "structure"), a, b, strict=True):
            row.update((name+"_"+k, v) for k, v in categories(x[keep], y[keep]).items())
        g, s = keep & a[0] & b[0], keep & a[1] & b[1]
        def cover(data):
            return 100.*data["over5"][s]/data["first"][s]
        for name, values in (
                ("ground_m", second["surface"][g, 0].astype(float)-primary["surface"][g, 0]),
                ("p95_m", second["p95"][s].astype(float)-primary["p95"][s]),
                ("cover5_pp", cover(second)-cover(primary))):
            row.update((name+"_"+k, v) for k, v in paired(values).items())
        yield row


def cell_rows(key, win, a, b):
    """Preserve the archived float32 values and raw first-return counts."""
    def values(data):
        for ground, first, p95, high in zip(data["surface"][:, 0].tolist(), data["first"].tolist(),
                                            data["p95"].tolist(), data["over5"].tolist(), strict=True):
            yield (ground if isfinite(ground) else None, first, p95 if isfinite(p95) else None,
                   high if isfinite(p95) else None)
    for cell, inside, x, y in zip(a["cell"].tolist(), a["core"].tolist(), values(a), values(b), strict=True):
        i, j = divmod(cell, win["width"])
        yield dict(activity_cn=key, cell=cell, easting_m=win["left"]+3*j+1.5, northing_m=win["top"]-3*i-1.5,
                   interior=inside, primary_ground_m=x[0], primary_first=x[1], primary_p95_m=x[2],
                   primary_over5=x[3], second_ground_m=y[0], second_first=y[1], second_p95_m=y[2],
                   second_over5=y[3])


def package(record, comparisons, win, data):
    key = record["activity_cn"]
    layers = dict(cell=data["cell"], core=data["core"].astype("u1"), ground=data["surface"][:, 0],
                  first=data["first"], p95=data["p95"], over5=data["over5"])
    meta = dict(id=key, window=win, record=record, comparisons=comparisons, minimum=MIN_COMMON)
    packet = encode(meta, layers)
    header, arrays = decode(packet)
    require(header == meta and layers.keys() == arrays.keys()
            and all(arrays[k].tobytes() == v.tobytes() for k, v in layers.items()), "Lossy survey package")
    data = b'window.secondRecord("'+key.encode()+b'","'+base64.b64encode(packet)+b'");\n'
    return data, dict(bytes=len(data), sha256=sha(data), packet_sha256=sha(packet))


def inputs(root, out):
    feet = checked(root/"footprints-first.json", FOOTPRINTS)
    primary = checked(root/"treatments-all.json", PLAN)
    measured = checked(root/"field/measurements.json", MEASUREMENTS)
    check = root/"field/structure.csv"
    require(digest(check) == measured["products"][check.name]["sha256"], "Different field table")
    second = checked(out/"selection.json", SELECTION)
    return feet, primary, second, index(check)


def write_tables(base, replay=False):
    root = base/"structure"
    out = root/"second-survey"
    views = out/"views"
    if not replay:
        views.mkdir(exist_ok=True)
    feet, first, bundle, field = inputs(root, out)
    paths = inverse(bundle)
    keys = sorted(paths)
    _, geoms = activities(base)
    _, polygons = margins(geoms, keys, bundle["padding_m"])

    def save(path, data):
        if replay:
            require(path.is_file(), f"Missing {path.name}")
        write(path, data)
        return dict(bytes=len(data), sha256=sha(data))

    records, tests, catalog, frozen = [], [], {}, {}
    def cells():
        for key in keys:
            ta, tb = first["targets"][key], bundle["targets"][key]
            sa, sb = (feet["projects"][str(t["fid"])] for t in (ta, tb))
            main, extra = (folder/"surfaces"/(key+".npz") for folder in (root, out))
            left, a = read(main)
            right, b = read(extra)
            require(left["window"] == right["window"] and ta == left["target"] and tb == right["target"]
                    and digest(main) == field[key]["surfaces_sha256"] and right["nodes"] == len(paths[key]),
                    "Different survey, location or clip list")
            s = right["summary"]
            record = dict(activity_cn=key, completed=field[key]["completed"], primary=ta["fid"], second=tb["fid"],
                          primary_name=ta["name"], second_name=tb["name"], primary_start=sa["start"],
                          primary_end=sa["end"], second_start=sb["start"], second_end=sb["end"],
                          primary_phase=ta["phase"], second_phase=tb["phase"], primary_fraction=ta["fraction"],
                          second_fraction=tb["fraction"], second_quality=sb["quality"],
                          primary_sha256=field[key]["surfaces_sha256"], second_sha256=digest(extra),
                          tile_memberships=right["nodes"], buffered_points=s["buffered_points"],
                          clip_sha256=right["clip_sha256"], observed_returns=s["observed_returns"],
                          first_screened=s["first_screened"], first_normalized=s["first_normalized"],
                          terrain=s["terrain"], supported=s["supported"], centers=s["centers"],
                          validation_bins=s["validation_bins"], predicted_bins=s["predicted_bins"], mae_m=s["mae_m"])
            frozen[key] = paths[key], record["clip_sha256"], record["buffered_points"]
            pair = list(compare(key, a, b))
            tests.extend(pair)
            records.append(record)
            body, info = package(record, pair, left["window"], b)
            save(views/(key+".js"), body)
            catalog[key] = info
            yield from cell_rows(key, left["window"], a, b)
    tables = {"centers.csv.gz": tabulate(cells(), compressed=True),
              "surveys.csv": tabulate(records), "comparisons.csv": tabulate(tests)}
    require(catalog.keys() == {p.stem for p in views.glob("*.js") if not p.name.startswith("._")},
            "Unexpected view inventory")
    with Source(out) as db, Clips(out) as clips:
        expected, projects = survey_index(bundle, feet, db)
        rows = objects(db, clips, expected)
        require(clips.db.execute("select count(*) from clips").fetchone()[0] == sum(map(len, paths.values())),
                "Different clip counts")
        def read_clips(key):
            return clips.db.execute("select path,area,count,sha from clips where id=? order by path", (key,))
        tables.update({"objects.csv.gz": tabulate(object_rows(rows), compressed=True),
                       "projects.csv": tabulate(projects.values()),
                       "clips.csv.gz": tabulate(clip_rows(read_clips, frozen, polygons), compressed=True)})
    products = {name: save(out/name, data) for name, data in tables.items()}
    registry = dict(footprints=FOOTPRINTS, primary=PLAN, selection=SELECTION, measurements=MEASUREMENTS,
                    minimum=MIN_COMMON, activities=len(records), objects=len(rows), bytes=sum(r[2] for r in rows.values()),
                    uncut_points=sum(r["selected_points"] for r in projects.values()),
                    clips=sum(map(len, paths.values())), buffered_memberships=sum(t[2] for t in frozen.values()),
                    products=products, views=catalog)
    stamp = save(out/"manifest.json", pack(registry)+b"\n")
    print("Second survey inventory", {k: v for k, v in registry.items() if type(v) is int})
    for zone in ("footprint", "interior"):
        subset = [r for r in tests if r["zone"] == zone]
        print(zone, {k: sum(r[k] for r in subset) for k in tests[0] if k == "centers" or
                     k.startswith(("structure_", "ground_")) and "_m_" not in k})
        print("Records gaining support", sum(r["structure_second_only"] > 0 for r in subset),
              "eligible for P95 comparison", sum(r["p95_m_mean"] is not None for r in subset))
    print("Second survey manifest", stamp["sha256"], "replay", replay)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--replay", action="store_true")
    write_tables(**vars(cli.parse_args()))
