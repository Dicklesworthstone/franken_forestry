"""Freeze aerial campaign pairs and comparison areas before reading their colors."""
import argparse
from collections import Counter
from dataclasses import dataclass
from datetime import date
import json
from pathlib import Path

import numpy as np
from rasterio import Affine
from rasterio.features import rasterize
import shapely as sh

from atlas_naip import pack, sha
from atlas_naip_calendar import CAPTURES, SPECIAL, Window, frame, unpack
from atlas_naip_images import WINDOWS, read_plan
from lidar_footprints import activities, project
from lidar_surfaces import write
from treatment_history_report import tabulate

CALENDAR = "5c401aa347036ac803bcb82e06199d5457eb467ce0c7fc11a5e91eb40985ce93"
INSIDE, SHARED, CORE, DEEP, BAND, FAR = (1, 2, 4, 8, 16, 32)


@dataclass(frozen=True)
class Flight:
    feed: str
    start: date
    end: date

    @classmethod
    def from_histogram(cls, feed, counts):
        if not counts or set(counts).intersection(SPECIAL.values()):
            return None
        return cls(feed, date.fromisoformat(min(counts)), date.fromisoformat(max(counts)))


def choose(flights, completed, earlier=False):
    """Use all known flight days, never only the stated quarter-quad date."""
    before = sorted((x for x in flights if x and x.end < completed), key=lambda x: (x.end, x.feed))
    after = sorted((x for x in flights if x and x.start > completed), key=lambda x: (x.start, x.feed))
    if not before:
        return None, None, "no_before"
    if earlier:
        if len(before) < 2:
            return None, before[-1], "no_prior"
        a, b = before[-2:]
        reason = "overlap" if a.end >= b.start else "too_long" if (b.end-a.start).days > 1461 else "ok"
    else:
        if not after:
            return before[-1], None, "no_after"
        a, b = before[-1], after[0]
        reason = "too_long" if max((completed-a.start).days, (b.end-completed).days) > 1096 else "ok"
    return a, b, reason


def read_calendar(folder):
    raw = (folder/"calendar.json").read_bytes()
    if sha(raw) != CALENDAR:
        raise ValueError("Inconsistent calendar")
    data = json.loads(raw)
    blob = (folder/"calendar.bin").read_bytes()
    if (data["windows"] != WINDOWS or sha(pack(data["captures"])) != CAPTURES
            or len(blob) != data["length"] or sha(blob) != data["sha256"]):
        raise ValueError("Calendar does not match retained data")
    return data, blob


def window3(win):
    if win.columns % 3 or win.rows % 3:
        raise ValueError("Expected exact multiple of 3 m")
    return Window(win.x, win.y, win.rows//3, win.columns//3)


def mask(grid, polygons):
    """Rasterize on the 3 m lattice using the same pixel centers as LiDAR."""
    areas = [(g, 1) for g in polygons if not g.is_empty]
    if not areas:
        return np.zeros((grid.rows, grid.columns), dtype=bool)
    if not all(g.is_valid for g, _ in areas):
        raise ValueError("Invalid comparison boundary")
    transform = Affine(3, 0, grid.x, 0, -3, grid.y)
    return rasterize(areas, out=grid.zeros(), transform=transform) != 0


def buffer(g, metres):
    return sh.buffer(g, metres, quad_segs=32)


def regions(win, focal, others):
    grid = window3(win)
    inside = mask(grid, [focal])
    shared = inside & mask(grid, others)
    core = mask(grid, [buffer(focal, -15)])
    deep = mask(grid, [buffer(focal, -24)])
    near = mask(grid, [buffer(focal, 36)])
    protected = mask(grid, [buffer(g, 12) for g in [focal, *others]])
    outer = near & ~protected
    far = outer & ~mask(grid, [buffer(focal, 24)])
    if np.any((outer & inside) | (deep & ~core) | (core & ~inside)):
        raise ValueError("Comparison zones violate nesting")
    return (inside*INSIDE + shared*SHARED + core*CORE + deep*DEEP + outer*BAND + far*FAR).astype("u1")


def probes(win, zones, focal, others):
    """Check raster buffers against direct distances away from arc approximation."""
    r, c, _, _ = window3(win).probes()
    points = sh.points(win.x + c*3 + 1.5, win.y - r*3 - 1.5)
    d = sh.distance(points, focal.boundary)
    inside = sh.intersects(focal, points)
    dist = np.full(r.shape, np.inf)
    for other in others:
        dist = np.minimum(dist, sh.distance(other, points))
    other_inside = dist == 0
    # At radius 36, 32 segments per quadrant give < 0.011 m sagitta.
    valid = np.all(np.abs(d[:, None]-[0, 12, 15, 24, 36]) > .02, axis=1) & (abs(dist-12) > .02)
    exterior = (~inside) & (d > 12) & (d < 36) & (dist > 12)
    wanted = (inside*INSIDE + (inside & other_inside)*SHARED + (inside & (d > 15))*CORE
              + (inside & (d > 24))*DEEP + exterior*BAND + (exterior & (d > 24))*FAR)
    if not np.array_equal(wanted[valid], zones[r[valid], c[valid]]):
        raise ValueError("Distance and raster checks disagree")
    return int(valid.sum())


def population(zones):
    return dict(inside=int(np.count_nonzero(zones & INSIDE)),
                shared=int(np.count_nonzero(zones & SHARED)),
                core=int(np.count_nonzero((zones & (CORE | SHARED)) == CORE)),
                deep=int(np.count_nonzero((zones & (DEEP | SHARED)) == DEEP)),
                near=int(np.count_nonzero(zones & BAND)), far=int(np.count_nonzero(zones & FAR)))


def timeline(key, rec, groups):
    completed = date.fromisoformat(rec["completed"])
    pairs = {f: Flight.from_histogram(f, c["counts"]) for f, c in rec["campaigns"].items()}
    for f, label in pairs.items():
        record = rec["campaigns"][f]
        hist = record["counts"]
        if sum(hist.values()) != rec["pixels"]:
            raise ValueError("Inconsistent date denominator")
        relation = "unknown"
        if label:
            relation = "before" if label.end < completed else "after" if label.start > completed else "overlap"
        known = {d: n for d, n in hist.items() if d not in SPECIAL.values()}
        yield dict(activity_cn=key, completed=rec["completed"], feed=f, campaign=groups[record["item"]]["year"],
                   relation=relation, first=min(known, default=""), last=max(known, default=""),
                   days=len(known), centers=rec["pixels"], dated=sum(known.values()),
                   undated=hist.get("undated", 0), conflicting=hist.get("conflict", 0), unmapped=hist.get("gap", 0),
                   **{k: ";".join(str(v) for v in values) for k, values in
                      (("dates", sorted(known)), ("centers_by_date", [known[d] for d in sorted(known)]))})


def run(base, ids=None):
    folder = base/"structure"/"aerial"
    plan = read_plan(folder)
    cal, calendar = read_calendar(folder)
    events, raw = activities(base)
    if plan["activities"].keys() != cal["records"].keys() or events.keys() != cal["records"].keys():
        raise ValueError("Different date and activity populations")
    keys = sorted(events)
    geometries = project([raw[k] for k in keys], 4326, 5070)
    tree = sh.STRtree(geometries)
    rows, times, checks = {}, [], 0
    blob = bytearray()
    pair_counts = Counter()
    if ids and (len(ids) != len(set(ids)) or not set(ids) <= events.keys()):
        raise ValueError("Unknown or repeated activities")
    for i, k in enumerate(keys):
        if ids and k not in ids:
            continue
        rec = cal["records"][k]
        win = Window.from_plan(plan["activities"][k])
        candidates = tree.query(sh.box(*win.bounds(12)))
        others = [geometries[j] for j in sorted(candidates) if j != i]
        zones = regions(win, geometries[i], others)
        direct = unpack(calendar, rec["inside"], win)[1::3, 1::3]
        if not np.array_equal(direct, zones & INSIDE):
            raise ValueError(f"Inconsistent interior centers at {k}")
        checks += probes(win, zones, geometries[i], others)
        entry = frame(blob, zones)
        if not np.array_equal(zones, unpack(blob, entry, window3(win))):
            raise ValueError("Grid changed during encoding")
        times.extend(timeline(k, rec, cal["groups"]))
        flights = [Flight.from_histogram(f, c["counts"]) for f, c in rec["campaigns"].items()]
        pair = {}
        for kind in ("event", "prior"):
            a, b, why = choose(flights, date.fromisoformat(rec["completed"]), kind == "prior")
            pair[kind] = dict(before=a.feed if a else None, after=b.feed if b else None, reason=why)
            pair_counts[kind+"/"+why] += 1
        rows[k] = dict(counts=population(zones), raster=entry, pairs=pair)
        if len(rows) % 200 == 0:
            print("aligned", len(rows), flush=True)
    meta = pack(dict(calendar=CALENDAR, entries=rows, sha256=sha(blob), length=len(blob)))
    flights = tabulate(times)
    if not ids:
        write(folder/"zones.bin", blob)
        write(folder/"zones.json", meta)
        write(folder/"flight-calendar.csv", flights)
    print("date support", dict(pair_counts))
    print("records", len(rows), "distance checks", checks, "timeline", len(times), sha(flights))
    print("bytes", len(blob), "grid", sha(blob), "metadata", sha(meta))


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--ids", nargs="+")
    options = cli.parse_args()
    run(options.base, options.ids)
