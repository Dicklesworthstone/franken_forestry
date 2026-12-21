"""Rebuild the survey and aerial 3 m masks independently from the same FACTS vertices.

Keep both projections and both 15 m buffer definitions. Report the exact
symmetric differences, even when two masks have equal population counts.
Neither acquisition is snapped to the other. No survey heights or image
values are used to choose the boundaries.
"""
import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import sys

import numpy as np
import shapely as sh

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_audit_packets import raster
from atlas_verify import EVENTS, WIDTH, checked, require, sha
from atlas_verify_aerial import WINDOWS, ZONES
from atlas_verify_sections import ALBERS
from lidar_footprints import activities, project

VERTEX_LIMIT_M = .000023
ARC_STEPS = (16, 32)


def membership(polygon, steps, x, y):
    interior = polygon.buffer(-15., quad_segs=steps)
    sh.prepare(polygon)
    sh.prepare(interior)
    mask = sh.intersects_xy(polygon, x, y).astype("u1")
    mask |= sh.intersects_xy(interior, x, y).astype("u1")*4
    require(not np.any(mask == 4), "Interior outside polygon")
    return mask


def mechanism(inside_a, inside_b, change_crs, change_arc):
    """Attribute a difference only when both orders of changing definitions agree."""
    require(inside_a != inside_b, "No change in membership")
    if change_crs == inside_b and change_arc == inside_a:
        return "projection"
    if change_crs == inside_a and change_arc == inside_b:
        return "arc"
    return "interaction"


def difference(win, shapes, a, b):
    width = win["width"]
    result = []
    for address in np.flatnonzero(a != b):
        row, col = divmod(int(address), width)
        point = sh.Point(win["left"]+3*col+1.5, win["top"]-3*row-1.5)
        for flag, layer in ((1, "footprint"), (4, "interior")):
            left, right = (bool(mask[address] & flag) for mask in (a, b))
            if left == right:
                continue
            offsets = [s.boundary.distance(point)*(1 if s.covers(point) else -1) for s in shapes]
            if layer == "footprint":
                require(all(0 < abs(d) <= VERTEX_LIMIT_M for d in offsets)
                        and left == (offsets[0] > 0) and right == (offsets[1] > 0),
                        "Unexplained footprint discrepancy")
                why = "projection"
            else:
                require(min(offsets) > 0, "Interior difference at exterior location")
                # Change the projection only, then change the arc resolution only.
                why = mechanism(left, right,
                                shapes[1].buffer(-15., quad_segs=16).covers(point),
                                shapes[0].buffer(-15., quad_segs=32).covers(point))
            result.append(dict(cell=int(address), e=point.x, n=point.y, layer=layer,
                               only="survey" if left else "aerial", factor=why,
                               survey_edge_m=round(offsets[0], 10), aerial_edge_m=round(offsets[1], 10)))
    return result


def global_cells(cells, win):
    row, col = np.divmod(cells.astype(np.int64), win["width"])
    return (row+10*win["row"])*(10*WIDTH)+col+10*win["col"]


def rebuild(base):
    root = base/"structure"
    area = root/"aerial"
    plan = checked(area/"windows.json", WINDOWS)
    zones = checked(area/"zones.json", ZONES)
    blob = (area/"zones.bin").read_bytes()
    require(sha256(blob).hexdigest() == zones["sha256"], "Different aerial masks")
    events, original = activities(base)
    keys = sorted(events)
    require(events.keys() == zones["entries"].keys() == plan["activities"].keys(), "Different populations")
    layers = [project([original[k] for k in keys], 4326, crs) for crs in (ALBERS, 5070)]
    rows, unique, totals, reasons = {}, {"survey": [], "aerial": []}, Counter(), Counter()
    largest = 0.
    for i, key in enumerate(keys):
        path = root/"surfaces"/(key+".npz")
        win = plan["activities"][key]["window"]
        w, h = win["width"], win["height"]
        with np.load(path, allow_pickle=False) as data:
            meta = json.loads(data["meta"].tobytes())
            require(meta["id"] == key and meta["window"] == win, "Different survey window")
            cells, core = data["cell"], data["core"]
        require(len(cells) == len(core) and 0 <= cells[0] <= cells[-1] < w*h and np.all(np.diff(cells) > 0),
                "Invalid survey address")
        a = np.zeros(w*h, "u1")
        a[cells] = 1+4*core.astype("u1")
        descriptor = zones["entries"][key]["raster"]
        b = np.frombuffer(raster(blob, descriptor, w*h), dtype="u1") & 5
        shapes = [layer[i] for layer in layers]
        dx, dy = (sh.get_coordinates(shapes[0])-sh.get_coordinates(shapes[1])).T
        largest = max(largest, float(np.hypot(dx, dy).max()))
        require(largest <= VERTEX_LIMIT_M, "Unexpected displacement at a projected vertex")
        x = win["left"]+3*np.arange(w)+1.5
        y = win["top"]-3*np.arange(h)[:, None]-1.5
        entry = dict(surface_sha256=sha(path), zone_sha256=descriptor["sha256"])
        for name, mask, shape, steps in zip(unique, (a, b), shapes, ARC_STEPS, strict=True):
            direct = membership(shape, steps, x, y)
            require(np.array_equal(mask, direct.ravel()), f"Incorrect {name} mask at {key}")
            kept = np.flatnonzero(mask & 1)
            unique[name].append(global_cells(kept, win))
            entry[name] = len(kept)
            entry[name+"_interior"] = int(np.count_nonzero(mask & 4))
            totals[name] += entry[name]
            totals[name+"_interior"] += entry[name+"_interior"]
        entry["edits"] = difference(win, shapes, a, b)
        for r in entry["edits"]:
            reasons[(r["layer"], r["only"], r["factor"])] += 1
        totals["window_centers"] += w*h
        rows[key] = entry
        if (i+1) % 250 == 0 or i+1 == len(keys):
            print("Compared", i+1, "of", len(keys), flush=True)
    for name, parts in unique.items():
        _, freq = np.unique(np.concatenate(parts), return_counts=True)
        totals[name+"_distinct"] = len(freq)
        totals[name+"_shared"] = int(np.count_nonzero(freq > 1))
    print("Largest projected vertex difference, metres", largest)
    print("Totals", json.dumps(totals, sort_keys=True))
    for layer in ("footprint", "interior"):
        differences = [r for v in rows.values() for r in v["edits"] if r["layer"] == layer]
        cases = sum(any(r["layer"] == layer for r in v["edits"]) for v in rows.values())
        print(layer, len(differences), "in", cases, "activities. Largest boundary residual, metres",
              max((abs(r[k]-(15 if layer == "interior" else 0)) for r in differences
                   for k in ("survey_edge_m", "aerial_edge_m")), default=None))
    for label, n in sorted(reasons.items()):
        print(*label, n)
    return dict(activities=rows, events=EVENTS, windows=WINDOWS, zones=ZONES, totals=dict(totals),
                survey_crs=ALBERS, aerial_epsg=5070, quarter_circle_segments=list(ARC_STEPS),
                max_vertex_distance_m=largest)


def run(base, *, replay=False, inspect=False):
    result = rebuild(base)
    data = (json.dumps(result, sort_keys=True, separators=(",", ":"), allow_nan=False)+"\n").encode()
    path = base/"structure/grid-membership.json"
    print("Grid membership", len(data), sha256(data).hexdigest(), "inspect", inspect, "replay", replay)
    if inspect:
        return
    if not replay and not path.exists():
        with path.open("xb") as stream:
            stream.write(data)
    require(path.read_bytes() == data, "Different grid comparison")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    mode = cli.add_mutually_exclusive_group()
    mode.add_argument("--inspect", action="store_true")
    mode.add_argument("--replay", action="store_true")
    run(**vars(cli.parse_args()))
