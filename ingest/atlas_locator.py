"""Build a small Albers locator from the retained 2024 Census county layer."""
import argparse
from collections import defaultdict
import json
from pathlib import Path

import numpy as np
from pyproj import Transformer
import shapefile
import shapely as sh
from shapely.geometry import shape

from atlas_payload import LINKS
from lidar_footprints import check
from lidar_points import pack, sha
from lidar_surfaces import inventory, write

BOUNDARIES = "us-timberland/cb_2024_us_county_5m.zip"
SOURCE = "a867f8734059b45d1d54a0ba56189dd7e73c42eb451418fa56de44c35232614b"
REFERENCE = "national/results/treatment-ref.json"


def outlines(geoms):
    """Only display geometry is rounded. The locator does no point selection by county."""
    shapes = []
    for polygon in sh.get_parts(geoms):
        if not polygon.is_empty and polygon.area >= 1e6:
            for line in (polygon.exterior, *polygon.interiors):
                coords = np.rint(np.asarray(line.coords)[:, :2]).astype(int)
                shapes.append(coords.tolist())
    return shapes


def locator(base):
    check(base/BOUNDARIES, SOURCE)
    check(base/REFERENCE, LINKS["treatment-ref"])
    records = json.loads((base/REFERENCE).read_bytes())
    history, grid = inventory(base)
    if history.keys() != records.keys():
        raise ValueError("Reference point inventory differs")
    forward = Transformer.from_crs(4326, grid["crs"], always_xy=True)
    x, y = forward.transform(*zip(*(d["reference"] for d in records.values())), errcheck=True)
    x0, y0, x1, y1 = int(min(x))-32000, int(min(y))-23000, int(max(x))+32000, int(max(y))+23000
    region = sh.box(x0, y0, x1, y1)
    tr = Transformer.from_crs(4269, grid["crs"], always_xy=True)
    groups = defaultdict(list)
    counties = {}
    with shapefile.Reader(str(base/BOUNDARIES)) as src:
        for item in src.iterShapeRecords():
            row = item.record.as_dict()
            if row["STUSPS"] not in {"TX", "LA", "AR", "MS", "OK"}:
                continue
            g = sh.transform(shape(item.shape.__geo_interface__), tr.transform, interleaved=False)
            if not g.is_valid:
                g = sh.make_valid(g, method="structure", keep_collapsed=False)
            if not region.intersects(g):
                continue
            clipped = region.intersection(g)
            groups[row["STUSPS"]].append(clipped)
            counties[row["GEOID"]] = dict(name=row["NAMELSAD"], state=row["STUSPS"],
                                           rings=outlines(clipped.simplify(240)))
    states = {key: outlines(sh.union_all(parts).simplify(180)) for key, parts in groups.items()}
    if not all(states.get(st) for st in ("TX", "LA")):
        raise ValueError("Incomplete locator")
    return dict(counties=counties, states=states, extent=[x0, y0, x1, y1],
                source=SOURCE, references=LINKS["treatment-ref"], grid=grid)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    base = parser.parse_args().base
    data = locator(base)
    body = pack(data)
    write(base/"structure"/"locator.json", body)
    print("2024 Census", len(data["counties"]), "outlines", sorted(data["states"]),
          data["extent"], "metres", len(body), "bytes", sha(body))
