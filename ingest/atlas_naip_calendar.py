"""Align public acquisition dates and activity polygons to the export grid.

A dated seamline at a cell center is evidence for the source date. It
cannot certify image registration or the order of overlapping image
objects in an independently mosaicked export. Never fill missing dates
from the filename or break a tie between two different flight dates.
"""
import argparse
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
import zlib

import numpy as np
from rasterio import Affine
from rasterio.features import rasterize
import shapely as sh
from shapely.geometry import shape

from atlas_naip import Archive, pack, sha
from atlas_naip_dates import campaign, reader, retrieve
from atlas_naip_images import WINDOWS, read_plan
from lidar_footprints import activities, project
from lidar_surfaces import write


CAPTURES = "f5dcc5a1f03bdc1f681ee11d55044726c5ae4e250ad0c8fd491b0a8843aa2fe9"
UNDATED = 254
CONFLICT = 255
SPECIAL = {0: "gap", UNDATED: "undated", CONFLICT: "conflict"}


@dataclass(frozen=True)
class Window:
    x: int
    y: int
    rows: int
    columns: int

    @classmethod
    def from_plan(cls, item):
        w = item["window"]
        return cls(int(w["left"]), int(w["top"]), 3*w["height"], 3*w["width"])

    def bounds(self, margin=0):
        return self.x-margin, self.y-self.rows-margin, self.x+self.columns+margin, self.y+margin

    def zeros(self):
        return np.zeros((self.rows, self.columns), dtype=np.uint8)

    def centers(self, geometry):
        """GDAL pixel centers, with a two-cell margin for large source geometries."""
        if sh.get_num_coordinates(geometry) > 3000:
            clipped = sh.clip_by_rect(geometry, *self.bounds(2))
            if clipped.is_empty:
                return self.zeros()
            if not clipped.is_valid:
                clipped = sh.intersection(geometry, sh.box(*self.bounds(2)))
            geometry = clipped
        return rasterize([(geometry, 1)], out=self.zeros(), all_touched=False,
                         transform=Affine(1, 0, self.x, 0, -1, self.y))

    def probes(self):
        index = np.linspace(0, self.rows*self.columns-1, 83, dtype=int)
        r, c = np.divmod(index, self.columns)
        return r, c, self.x+c+.5, self.y-r-.5


def combine(values, mask, code):
    # Overlap of polygons from the same day does not create ambiguity.
    overlap = mask & (values != 0) & (values != code)
    values[mask] = code
    values[overlap] = CONFLICT


def counts(grid, inside, dates):
    histogram = np.bincount(grid[inside != 0], minlength=256)
    result = {}
    for i in np.flatnonzero(histogram):
        name = SPECIAL[i] if i in SPECIAL else dates[i-1]
        result[name] = int(histogram[i])
    return result


class Dates:
    def __init__(self, features, shapes):
        if not features or len(features) != len(shapes) or not np.all(sh.is_valid(shapes)):
            raise ValueError("Missing or invalid date polygons")
        self.dates = sorted({r["date"] for r in features if r["date"]})
        if len(self.dates) >= UNDATED:
            raise ValueError("Too many acquisition dates")
        self.ids = [r["id"] for r in features]
        self.codes = [self.dates.index(r["date"])+1 if r["date"] else UNDATED for r in features]
        self.tree = sh.STRtree(shapes)
        sh.prepare(self.tree.geometries)

    def grid(self, window):
        grid = window.zeros()
        bounds = sh.box(*window.bounds())
        r, c, x, y = window.probes()
        check = np.zeros(r.shape, dtype=np.uint8)
        used = []
        for i in sorted(self.tree.query(bounds)):
            feature = self.tree.geometries[i]
            if not feature.intersects(bounds):
                continue
            combine(check, sh.intersects_xy(feature, x, y), self.codes[i])
            if feature.covers(bounds):
                mask = np.ones_like(grid, dtype=bool)
            else:
                mask = window.centers(feature) != 0
            if mask.any():
                combine(grid, mask, self.codes[i])
                used.append(self.ids[i])
        if not np.array_equal(check, grid[r, c]):
            raise ValueError("Date raster disagrees with independent point-in-polygon check")
        return grid, used


def frame(blob, grid):
    data = grid.tobytes()
    raw = zlib.compress(data, level=3)
    start = len(blob)
    blob.extend(raw)
    return dict(offset=start, length=len(raw), sha256=sha(data))


def unpack(blob, entry, win):
    start, n = entry["offset"], entry["length"]
    if start < 0 or n < 1 or start+n > len(blob):
        raise ValueError("Bad acquisition raster extent")
    decoder = zlib.decompressobj()
    size = win.rows*win.columns
    data = decoder.decompress(blob[start:start+n], size+1)
    if (not decoder.eof or decoder.unused_data or len(data) != size
            or sha(data) != entry["sha256"]):
        raise ValueError("Changed acquisition date raster")
    return np.frombuffer(data, dtype=np.uint8).reshape(win.rows, win.columns)


def publish(base, ids=None):
    folder = base/"structure"/"aerial"
    plan = read_plan(folder)["activities"]
    events, geoms = activities(base)
    if ids and (len(set(ids)) != len(ids) or not set(ids) <= plan.keys()):
        raise ValueError("Unknown or repeated activities")
    keys = sorted(ids or plan)
    blob = bytearray()
    windows, records, groups = {}, {}, {}
    for k, geom in zip(keys, project([geoms[k] for k in keys], 4326, 5070), strict=True):
        windows[k] = win = Window.from_plan(plan[k])
        inside = win.centers(geom)
        r, c, x, y = win.probes()
        if not np.array_equal(inside[r, c], sh.intersects_xy(geom, x, y)):
            raise ValueError(f"Different activity geometry at {k}")
        records[k] = dict(inside=frame(blob, inside), pixels=int(inside.sum()),
                          completed=events[k]["completed"], campaigns={})
    feeds = {f+"/"+plan[k]["state"] for k in keys for f in plan[k]["flights"]}
    with Archive(folder/"dates.sqlite") as db:
        inventory = db.inventory()
        if sha(pack(inventory)) != CAPTURES:
            raise ValueError("Different date source inventory")
        read = reader(db, set(inventory), False)
        for item in sorted(feeds):
            year, _ = campaign(item)
            features = list(retrieve(item, read))
            dates = Dates(features, project([shape(r["geometry"]) for r in features], 4326, 5070))
            groups[item] = dict(year=year, dates=dates.dates, features=len(features))
            feed, state = item.split("/")
            totals = Counter()
            for k in keys:
                if plan[k]["state"] != state:
                    continue
                win, rec = windows[k], records[k]
                inside = unpack(blob, rec["inside"], win)
                grid, used = dates.grid(win)
                hist = counts(grid, inside, dates.dates)
                acquired = [d for d in hist if d not in SPECIAL.values()]
                wrong_year = any(int(d[:4]) != year for d in acquired)
                record = dict(item=item, ids=used, counts=hist, raster=frame(blob, grid))
                if not np.array_equal(grid, unpack(blob, record["raster"], win)):
                    raise ValueError("Date archive changed in transit")
                rec["campaigns"][feed] = record
                totals.update(windows=1, inside=rec["pixels"], mixed=int(len(acquired) > 1),
                              outside_year=int(wrong_year), no_date=int(not acquired),
                              **{k: hist.get(k, 0) for k in SPECIAL.values()})
            print(item, dict(totals), flush=True)
    if any(r["campaigns"].keys() != plan[k]["flights"].keys() for k, r in records.items()):
        raise ValueError("Incomplete aerial date coverage")
    meta = pack(dict(captures=inventory, windows=WINDOWS, records=records, groups=groups,
                     length=len(blob), sha256=sha(blob)))
    if not ids:
        write(folder/"calendar.bin", blob)
        write(folder/"calendar.json", meta)
    print("activities", len(keys), "independent probes", len(keys)*9*83,
          "calendar bytes", len(blob), "SHA-256", sha(blob), "metadata", sha(meta))


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--ids", nargs="+", help="inspect a subset without publishing")
    options = cli.parse_args()
    publish(options.base, options.ids)
