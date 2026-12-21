"""Reproduce the website's four field assets from the retained atlas inputs.

By default compare the bytes without writing. An explicit --output directory
must be new, so generating a candidate cannot change the published inputs.
"""
import argparse
import csv
from hashlib import sha256
import json
import math
from pathlib import Path
import sys

import numpy as np
from pyproj import Proj, Transformer
import shapefile

WEB = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(WEB.parent/"ingest"))
from atlas_locator import BOUNDARIES, SOURCE
from atlas_verify import checked, index, require
from atlas_verify_pairs import RELEASE
from atlas_verify_sections import ALBERS, batches
from lidar_footprints import check
from lidar_points import Clips, POINT
from lidar_surfaces import centers, read, transform_all
from lidar_terrain import evaluate, PIXEL, RETURN_CLASSES, support_mask

COUNTIES = "b39b5f4fe15a83eddafa77c582cb5cfd897b6f2d15404eeab96e93d0a3eef9de"
MEASURES = ("all_acres", "all_volume_ft3", "all_growth_ft3_yr", "all_removals_ft3_yr")
# FIA uses the previous identifiers for Miami-Dade and Oglala Lakota.
RECODE = {"12025": "12086", "46113": "46102"}
ACTIVITY = "4872222010602"
ORIGIN = np.array([420, 680])
SIDE, SAMPLE, FIRST = 160, 60_000, 24_000


def estimates(row):
    values = []
    for name in MEASURES:
        amount, error = row[name], row[name+"_se_pct"]
        # Use the displayed precision for amounts. Rounding errors up keeps
        # every integer threshold on the slider exact, including equality.
        values.append(int(float(f"{float(amount):.4g}")) if amount else None)
        values.append(math.ceil(float(error)*10)/10 if error else None)
    return values


def frame(p1, p2, longitude, latitude, left, top, scale):
    """Display coordinates for the 970 x 680 map and its two insets."""
    projection = Proj(proj="aea", R=1, lat_1=p1, lat_2=p2, lon_0=longitude, lat_0=latitude)

    def place(points):
        x, y = projection(*np.asarray(points).T)
        return np.rint(np.column_stack([left+x*scale, top-y*scale])*2).astype(int)
    return place


def outlines(shape, place):
    # Snap to half-pixels, remove consecutive duplicates and collinear
    # vertices, then store each ring as a start point followed by deltas.
    points = place(shape.points)
    rings = []
    for ring in np.split(points, shape.parts[1:]):
        ring = ring[np.r_[True, np.any(np.diff(ring, axis=0), axis=1)]]
        if len(ring) < 4:
            continue
        dx, dy = np.diff(ring, axis=0).T
        turns = dx[:-1]*dy[1:] != dy[:-1]*dx[1:]
        keep = ring[np.r_[True, turns, True]]
        if len(keep) > 3 and np.ptp(keep[:, 0]) > 1:
            rings.append(np.diff(keep, axis=0, prepend=[[0, 0]]).ravel().tolist())
    return rings


def county_map(base):
    table = base/"us-timberland/atlas/counties.csv"
    check(table, COUNTIES)
    check(base/BOUNDARIES, SOURCE)
    fia = {}
    with table.open(encoding="utf-8", newline="") as stream:
        for row in csv.DictReader(stream):
            key = RECODE.get(row["fia_fips"], row["fia_fips"])
            require(key not in fia, "Duplicate reporting area")
            fia[key] = row
    mainland = frame(29.5, 45.5, -96, 37.5, 500, 330, 1300)
    insets = {"02": frame(55, 65, -154, 50, 170, 700, 1300*.36),
              "15": frame(8, 18, -157, 13, 325, 790, 1300)}
    rows = {}
    with shapefile.Reader(str(base/BOUNDARIES)) as src:
        for item in src.iterShapeRecords():
            r = item.record
            if int(r.STATEFP) > 56:
                continue
            require(r.GEOID not in rows, "Duplicate Census county")
            values = 0
            if r.GEOID in fia:
                row = fia.pop(r.GEOID)
                require(row["state"] == r.STUSPS, "County joined to a different state")
                values = estimates(row)
            rings = outlines(item.shape, insets.get(r.STATEFP, mainland))
            rows[r.GEOID] = [r.NAME, r.STUSPS, values, rings]
    # Retain the reporting areas that lack an equivalent 2024 polygon.
    require(len(fia) == 12 and {r["state"] for r in fia.values()} == {"AK", "CT"},
            "Unexpected areas without a Census outline")
    for key, row in fia.items():
        rows[key] = [row["county"], row["state"], estimates(row), []]
    return json.dumps({"counties": [rows[k] for k in sorted(rows)]},
                      separators=(",", ":"), ensure_ascii=False).encode()


def crop(xy):
    return np.all((xy >= ORIGIN) & (xy < ORIGIN+SIDE), axis=1)


def sample_cloud(root, meta, grid, rng):
    """Sample ordered source returns inside the 160 m display square."""
    window = meta["window"]
    width = window["width"]
    cells = grid["cell"]
    center = centers(cells, width)
    planes = grid["surface"][:, :3].astype(float)
    lookup = np.full(window["height"]*width, -1, dtype=np.int32)
    lookup[cells] = np.arange(len(cells))
    transform = Transformer.from_crs(3857, ALBERS, always_xy=True)
    pieces = []
    with Clips(root) as clips:
        # batches verifies the digest of every clip and the ordered inventory.
        for raw in batches(clips.db, ACTIVITY, meta):
            points = raw.view(POINT)
            x, y = transform_all(points, transform, window)
            xy = np.column_stack((x, y))
            cell = lookup[(y//PIXEL).astype(int)*width+(x//PIXEL).astype(int)]
            valid = support_mask(points) & np.isin(points["cls"], RETURN_CLASSES)
            keep = crop(xy) & valid & (cell >= 0) & np.isfinite(planes[cell, 0])
            heights = points["z"][keep]/100 - evaluate(xy[keep], planes, center, cell[keep])
            pieces.append(np.column_stack((xy[keep], heights, points["cls"][keep], points["ret"][keep])))
    cloud = np.concatenate(pieces)
    cloud = cloud[(cloud[:, 2] > -2) & (cloud[:, 2] < 48)]
    first = cloud[cloud[:, 4] == 1, 2]
    require(len(cloud) >= SAMPLE and first.size > 0, "Insufficient returns in the Sabine crop")
    bins = np.histogram(np.clip(first, 0, 39.9), bins=np.arange(0, 42, 2))[0]
    stats = dict(returns=len(cloud), first=len(first), bins=[round(float(v), 5) for v in bins/len(first)])
    selected = cloud[rng.permutation(len(cloud))[:SAMPLE]]
    # Six bytes per return. Reserve the upper x bit for the class 2 ground flag.
    xy = np.floor((selected[:, :2]-ORIGIN)/SIDE*[32768, 65536]).astype("<u2")
    xy[:, 0] |= (selected[:, 3] == 2).astype("<u2") << 15
    z = np.rint((selected[:, 2]+2)*1000)
    packed = np.column_stack((xy, z)).astype("<u2")
    return stats, packed[:FIRST].tobytes(), packed[FIRST:].tobytes()


def sabine(root):
    other = root/"second-survey"
    manifest = checked(other/"manifest.json", RELEASE)
    table = other/"surveys.csv"
    check(table, manifest["products"][table.name]["sha256"])
    row = index(table)[ACTIVITY]
    require((row["second_phase"], row["primary_phase"]) == ("before", "after"),
            "Surveys do not bracket the recorded completion date")
    rng = np.random.default_rng(int(ACTIVITY))
    grids, stats = {}, {}
    near, rest = bytearray(), bytearray()
    for label, folder, role in (("before", other, "second"), ("after", root, "primary")):
        path = folder/"surfaces"/(ACTIVITY+".npz")
        check(path, row[role+"_sha256"])
        meta, grid = read(path)
        if grids:
            require(window == meta["window"] and np.array_equal(grids["before"]["cell"], grid["cell"]),
                    "The two surveys use different footprint cells")
        window = meta["window"]
        grids[label] = grid
        stats[label], mobile, extra = sample_cloud(folder, meta, grid, rng)
        near.extend(mobile)
        rest.extend(extra)

    # The headline uses every paired center, independently of the sample.
    common = np.isfinite(grids["before"]["p95"]) & np.isfinite(grids["after"]["p95"])
    inside = crop(centers(grids["before"]["cell"], window["width"]))
    for name, use in (("crop", common & inside), ("activity", common)):
        require(use.any(), "No common Sabine observations")
        result = {"centers": len(common)} if name == "activity" else {}
        result["cells"] = int(use.sum())
        for label, grid in grids.items():
            p95 = grid["p95"][use].mean(dtype=float)
            cover = (grid["over5"][use]/grid["first"][use]).mean()*100
            result[label] = dict(p95_m=round(float(p95), 3), cover5_pct=round(float(cover), 3))
        stats[name] = result
    return {"static/data/sabine-near.bin": near, "static/data/sabine-rest.bin": rest,
            "src/model/sabine.json": (json.dumps(stats, indent=1, allow_nan=False)+"\n").encode()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path, help="Retained atlas data directory")
    parser.add_argument("--output", type=Path, help="Write a new directory instead of checking web/")
    args = parser.parse_args()
    files = {"static/data/counties.json": county_map(args.base), **sabine(args.base/"structure")}
    if args.output:
        args.output.mkdir()
    for name, data in files.items():
        if args.output:
            path = args.output/name
            path.parent.mkdir(exist_ok=True, parents=True)
            with path.open("xb") as stream:
                stream.write(data)
        else:
            require((WEB/name).read_bytes() == data, f"Different website data in {name}")
        print(sha256(data).hexdigest(), len(data), name)


if __name__ == "__main__":
    main()
