"""Topology and raster accounting for the public FACTS footprint comparison.

A face is a region with the same activity membership everywhere in its
interior. Counting pairs alone overstates the shared area at higher orders.
The checks below reconstruct every original polygon area, the union, and
the intersections calculated separately with a direct spatial join.
"""
from collections import Counter, defaultdict
from itertools import combinations
import math

import numpy as np
from pyproj import Geod
import shapely as sh

from atlas_audit_packets import raster
from atlas_verify import require
from atlas_verify_aerial import CALENDAR, WINDOWS, ZONES, checked, read_grid
from lidar_footprints import project


ACRE = 4046.8564224


def overlay(shapes):
    """Node all boundaries in the equal-area projection. Retain actual overlap order."""
    require(all(g.geom_type in ("Polygon", "MultiPolygon") and g.is_valid
                and not g.is_empty and g.area > 0 for g in shapes), "Non-polygon or changed topology")
    tree = sh.STRtree(shapes)
    pieces = sh.get_parts(sh.polygonize(sh.get_parts(sh.union_all(sh.boundary(shapes)))))
    memberships = defaultdict(list)
    faces, features = tree.query(sh.point_on_surface(pieces), predicate="within")
    for i, j in zip(faces.tolist(), features.tolist(), strict=True):
        memberships[i].append(j)
    areas = defaultdict(list)
    for i, js in memberships.items():
        areas[tuple(sorted(js))].append(pieces[i].area)
    totals = {ids: math.fsum(values) for ids, values in sorted(areas.items())}
    require(math.isclose(math.fsum(totals.values()), sh.union_all(shapes).area, rel_tol=1.e-11, abs_tol=1.e-4),
            "Shared area does not reconstruct union")
    parts = defaultdict(list)
    pairs = defaultdict(list)
    for ids, area in totals.items():
        require(area > 0 and len(ids) == len(set(ids)), "Duplicate or empty face")
        for eq in ids:
            parts[eq].append(area)
        for pair in combinations(ids, 2):
            pairs[pair].append(area)
    for j, raw in enumerate(shapes):
        require(math.isclose(math.fsum(parts[j]), raw.area, rel_tol=1.e-10, abs_tol=1.e-5),
                "Face partition changed source area")
    x, y = tree.query(shapes, predicate="intersects")
    select = x < y
    x, y = x[select], y[select]
    direct = sh.area(sh.intersection(shapes[x], shapes[y]))
    for j, k, size in zip(x, y, direct, strict=True):
        require(math.isclose(size, math.fsum(pairs.pop((j, k), ())), rel_tol=1.e-10, abs_tol=1.e-5),
                "Face partition changed pair area")
    require(not pairs, "Unexpected shared region")
    return totals, {ids: len(values) for ids, values in areas.items()}


def rings(raw, mapped, geod):
    """Compute ellipsoid area on the original lon/lat rings and lengths in metres."""
    area, _ = geod.geometry_area_perimeter(sh.orient_polygons(raw))
    require(area > 0 and raw.is_valid, "Unsupported original rings")
    parts = sh.get_parts(mapped)
    holes = [r for part in parts for r in part.interiors]
    gap = math.fsum(sh.Polygon(r).area for r in holes)
    require(abs(mapped.area+gap-math.fsum(sh.Polygon(p.exterior).area for p in parts)) < .0001,
            "Interior rings inconsistent")
    return dict(mapped_ac=mapped.area/ACRE, ellipsoid_ac=area/ACRE,
                difference_m2=mapped.area-area, parts=len(parts), holes=len(holes), holes_ac=gap/ACRE,
                perimeter_m=mapped.length, vertices=sh.get_num_coordinates(mapped).item())


def measure(keys, original):
    geod = Geod(ellps="WGS84")
    mapped = project([original[k] for k in keys], 4326, 5070)
    areas = {k: rings(original[k], g, geod) for k, g in zip(keys, mapped, strict=True)}
    totals, counts = overlay(mapped)
    rows = [dict(members="|".join(keys[j] for j in ids), multiplicity=len(ids),
                 regions=counts[ids], mapped_ac=a/ACRE) for ids, a in totals.items()]
    return areas, rows


def offsets(r, s, resolution):
    """Intersection of two image windows in integer metre coordinates."""
    first = max(int(r["left"]), int(s["left"]))
    last = min(int(p["left"])+p["width"]*3 for p in (r, s))
    top = min(int(r["top"]), int(s["top"]))
    bottom = max(int(p["top"])-p["height"]*3 for p in (r, s))
    require(first < last and top > bottom, "Empty block")
    for p in (r, s):
        coords = first-int(p["left"]), last-int(p["left"]), int(p["top"])-top, int(p["top"])-bottom
        require(all(x % resolution == 0 for x in coords), "Misaligned windows")
        left, right, y, z = (x//resolution for x in coords)
        yield slice(y, z), slice(left, right)


def count_raster(windows, layers, resolution):
    """Count shared centers at a single scale without allocating a statewide grid."""
    bounds = [sh.box(p["left"], p["top"]-3*p["height"], p["left"]+3*p["width"], p["top"]) for p in windows]
    tree = sh.STRtree(bounds)
    repeated, all_counts, by_pair = [], Counter(), {}
    for i, (box, own) in enumerate(zip(bounds, layers, strict=True)):
        require(own.dtype == np.uint8 and own.shape == (windows[i]["height"]*3//resolution,
                windows[i]["width"]*3//resolution) and own.max() <= 1, "Wrong mask")
        hits = np.zeros_like(own, dtype=np.uint16)
        for j in tree.query(box):
            if i == j or box.touches(bounds[j]):
                continue
            a, b = offsets(windows[i], windows[j], resolution)
            hits[a] += layers[j][b]
            if j > i:
                n = int((own[a] & layers[j][b]).sum())
                if n:
                    by_pair[i, int(j)] = n
        counts = np.bincount(hits[own != 0])
        total = int(counts.sum())
        require(total, "No interior samples")
        repeated.append((total, total-int(counts[0])))
        all_counts.update({j+1: int(n) for j, n in enumerate(counts) if n})
    require(all(n % order == 0 for order, n in all_counts.items()), "Fractional center")
    distinct = {k: n//k for k, n in sorted(all_counts.items())}
    require(sum(by_pair.values()) == sum(math.comb(k, 2)*n for k, n in distinct.items()), "Pair counts")
    return repeated, distinct, by_pair


def fine_centers(root, keys, scale):
    folder = root/"aerial"
    plan = checked(folder/"windows.json", WINDOWS)
    calendar = scale == 1
    require(scale in (1, 3) and plan["activities"].keys() == set(keys), "Unexpected scale or roster")
    if calendar:
        info, data = read_grid(folder, "calendar", CALENDAR)
    else:
        info, data = read_grid(folder, "zones", ZONES)
    windows, layers = [], []
    for k in keys:
        win = plan["activities"][k]["window"]
        source = info["records"][k]["inside"] if calendar else info["entries"][k]["raster"]
        h, w = win["height"]*3//scale, win["width"]*3//scale
        mat = np.frombuffer(raster(data, source, h*w), dtype=np.uint8).reshape(h, w)
        windows.append(win)
        layers.append(mat if calendar else mat & 1)
    repeated, totals, pairs = count_raster(windows, layers, scale)
    for key, (n, shared) in zip(keys, repeated, strict=True):
        if calendar:
            require(n == info["records"][key]["pixels"], "Changed calendar support")
        else:
            observed = info["entries"][key]["counts"]
            require((n, shared) == (observed["inside"], observed["shared"]), "Inconsistent shared centers")
    return dict(zip(keys, repeated, strict=True)), totals, {(keys[i], keys[j]): n for (i, j), n in pairs.items()}
