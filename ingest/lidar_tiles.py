"""Plan a complete additive EPT traversal for a dated set of activity polygons."""
import argparse
from collections import defaultdict
import json
import math
from pathlib import Path
import re

from lidar_capture import Source
from lidar_footprints import activities, check, project

ROOT = "0-0-0-0"
FOOTPRINT_HASH = "f1c937a287b3b1e089f166028ac5b452b00862b8b69ab51a2d49d714a15169ed"
# WESM links distinguish the older USGS_LPC_ delivery names from
# elevations supplied for other blocks or later topographic surveys.
PROJECTS = {"LA_CPRA_B5_2019", "LA_Sabine_River_Lidar_A1_2018",
            "LA_Sabine_River_Lidar_A4_2018", "LA_Sabine_River_Lidar_A6_2018",
            "TX_Neches_B2_2016", "TX_Neches_B3_2016", "TX_Eastern_B3_2018",
            "LA_Bayou_Nezpique_B1_2018"}
PADDING_M = 24


def coords(key):
    if not re.fullmatch(r"(?:0|[1-9][0-9]?)(?:-(?:0|[1-9][0-9]{0,9})){3}", key):
        raise ValueError(f"Invalid EPT node {key}")
    d, x, y, z = map(int, key.split("-"))
    if d > 32 or max(x, y, z) >= (1 << d):
        raise ValueError("Node outside octree")
    return d, x, y, z


def validate_hierarchy(root, nodes):
    """A subtree names its own root and all intermediate parents."""
    depth, *xyz = coords(root)
    if root not in nodes or nodes[root] == -1:
        raise ValueError("Missing EPT root count")
    for key, n in nodes.items():
        d, *index = coords(key)
        if d < depth or [v >> (d - depth) for v in index] != xyz:
            raise ValueError("Node outside subtree")
        if type(n) is not int or (n <= 0 and n != -1):
            raise ValueError("Invalid EPT point count")
        if d != depth:
            parent = "-".join(map(str, [d-1, *(v >> 1 for v in index)]))
            if nodes.get(parent, -1) == -1:
                raise ValueError("Broken EPT path")


def tile_bounds(bounds, key):
    d, *index = coords(key)
    steps = [(bounds[i+3]-bounds[i]) / (1 << d) for i in range(3)]
    low = [bounds[i]+v*steps[i] for i, v in enumerate(index)]
    return low + [v+s for v, s in zip(low, steps)]


def validate_schema(doc):
    if (doc["dataType"] != "laszip" or doc["hierarchyType"] != "json"
            or doc["srs"]["horizontal"] != "3857"
            or doc["srs"].get("vertical", "5703") != "5703"):
        raise ValueError("Unexpected EPT data or coordinate system")
    bounds = doc["bounds"]
    if (len(bounds) != 6 or not all(math.isfinite(x) for x in bounds)
            or any(bounds[i+3] <= bounds[i] for i in range(3))):
        raise ValueError("Invalid EPT bounds")
    fields = {field["name"]: field for field in doc["schema"]}
    if not {"X", "Y", "Z", "Classification", "ReturnNumber", "NumberOfReturns"} <= fields.keys():
        raise ValueError("Missing EPT field")
    if any(fields[a].get("scale") != 0.01 for a in "XYZ"):
        raise ValueError("Unexpected EPT resolution")


def source_name(record):
    name = record["name"]
    if name not in PROJECTS or str(record["vertical"]) != "5703":
        raise ValueError("Unsupported USGS survey or vertical CRS")
    delivery = record["link"].rstrip("/").rsplit("/", 1)[-1]
    if delivery == name:
        return "USGS_LPC_" + name if name == "LA_Bayou_Nezpique_B1_2018" else name
    if name.startswith("TX_") and delivery == "USGS_LPC_" + name + "_LAS_" + record["published"][:4]:
        return delivery
    raise ValueError("Unrecognized work-unit delivery")


def traverse(source, name, shapes):
    """Return point counts and every touched activity, including parent nodes."""
    import shapely as sh
    meta = name + "/ept.json"
    if source.writable:
        source.fetch([meta])
    doc = source.get_json(meta)
    validate_schema(doc)
    areas = sorted(shapes)
    tree = sh.STRtree([shapes[a] for a in areas])
    pending, visited, selected = [ROOT], set(), {}
    while pending:
        roots = sorted(pending)
        pending = []
        pages = [f"{name}/ept-hierarchy/{node}.json" for node in roots]
        if source.writable:
            source.fetch(pages)
        for root, page in zip(roots, pages):
            if root in visited:
                raise ValueError("Repeated EPT subtree")
            visited.add(root)
            nodes = source.get_json(page)
            validate_hierarchy(root, nodes)
            keys = list(nodes)
            # Search every Z branch. This is a horizontal footprint query.
            boxes = [tile_bounds(doc["bounds"], k) for k in keys]
            x, y, _, u, v, _ = zip(*boxes)
            ixs, hits = tree.query(sh.box(x, y, u, v), predicate="intersects")
            related = defaultdict(list)
            for i, j in zip(ixs, hits):
                related[keys[i]].append(areas[j])
            for node, ids in related.items():
                if nodes[node] == -1:
                    pending.append(node)
                elif node in selected:
                    raise ValueError("Repeated EPT tile")
                else:
                    selected[node] = [nodes[node], sorted(ids)]
    return {"hierarchies": sorted(visited), "tiles": selected}


def plan(base, footprints, years, source):
    """Choose the work unit with the largest mapped share, breaking ties by fid."""
    check(footprints, FOOTPRINT_HASH)
    coverage = json.loads(footprints.read_bytes())
    rows, geoms = activities(base)
    groups, targets = defaultdict(dict), {}
    for key, obs in coverage["activities"].items():
        if int(rows[key]["completed"][:4]) not in years:
            continue
        choices = sorted(obs["workunits"], key=lambda w: (-w["fraction"], w["fid"]))
        targets[key] = None
        if not choices:
            continue
        first = choices[0]
        record = coverage["projects"][str(first["fid"])]
        name = source_name(record)
        targets[key] = dict(name=name, **first)
        # Buffer in projected ground metres before converting to Web Mercator.
        boundary = project(geoms[key], 4326, 5070).buffer(PADDING_M)
        groups[name][key] = project(boundary, 5070, 3857)
    projects = {n: traverse(source, n, groups[n]) for n in sorted(groups)}
    return {"padding_m": PADDING_M, "years": sorted(years), "targets": targets, "projects": projects}


def objects(bundle):
    for name, project_data in bundle["projects"].items():
        for tile in sorted(project_data["tiles"], key=coords):
            yield f"{name}/ept-data/{tile}.laz"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("footprints", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("years", type=int, nargs="+")
    parser.add_argument("--fetch-index", action="store_true")
    parser.add_argument("--fetch-data", action="store_true")
    opts = parser.parse_args()
    with Source(opts.output.parent, writable=opts.fetch_index) as db:
        bundle = plan(opts.base, opts.footprints, set(opts.years), db)
        for name, meta in bundle["projects"].items():
            print(name, "pages", len(meta["hierarchies"]), "tiles", len(meta["tiles"]),
                  "points", sum(r[0] for r in meta["tiles"].values()), flush=True)
        payload = json.dumps(bundle, sort_keys=True, separators=(",", ":")).encode()
        if not opts.output.exists():
            with opts.output.open("xb") as f:
                f.write(payload)
        if opts.output.read_bytes() != payload:
            raise ValueError("Changed EPT plan")
    if opts.fetch_data:
        with Source(opts.output.parent, writable=True) as db:
            db.fetch(objects(bundle), workers=8)
