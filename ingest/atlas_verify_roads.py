"""Portable checks of trip choices, alternative rankings and saved path geometry.

This reader never invokes the route solver. It checks all ranking inputs,
gap arithmetic and omissions. It reads the original SHP/DBF bytes directly
to check the edges used, including the state of every in-state segment.
Distance optimality on the full graph requires the separate GIS replay.
"""
import argparse
from collections import Counter, defaultdict
import gzip
import json
from math import asin, cos, dist, isfinite, radians, sin, sqrt
from pathlib import Path
from statistics import median
from struct import iter_unpack, unpack_from
import sys
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_verify import checked, grouped, products, require, table
from atlas_road_sources import CODES, INVENTORY, ROADS, candidates, sources

METHODS = ("state", "joined", "gaps", "substitute")
MATRIX = {"endpoints.csv", "separation.csv", "distances.csv.gz"}
OUTCOMES = {"choices.csv", "paths.jsonl.gz", "sensitivity.csv"}
TRIP_FIELDS = ("reason", "available", "excluded", "registry_id", "destination_state",
               "network_m", "origin_gap_m", "mill_gap_m", "with_gaps_m", "path")


def inventory(folder, pin):
    data = checked(folder/"manifest.json", pin)
    network = checked(folder/"network.json", data["network"])
    require(data["radius_m"] == 1000 and tuple(data["methods"]) == METHODS
            and network["inventory"] == INVENTORY and network["references"] == ROADS,
            "Different trip definition")
    products(folder, data, OUTCOMES)
    products(folder, network, MATRIX)
    return data, network


def trip(row):
    result = {k: row[k] or None for k in TRIP_FIELDS}
    for k in ("available", "excluded"):
        result[k] = int(row[k])
    for k in ("network_m", "origin_gap_m", "mill_gap_m", "with_gaps_m"):
        result[k] = float(row[k]) if row[k] else None
    return result


def view(folder, pin, keys):
    """Build the small display subset from checked tables and path vertices."""
    inventory(folder, pin)
    records, sites, lines, needed = defaultdict(list), {}, {}, set()
    for r in table(folder/"choices.csv"):
        k = r["activity_cn"]
        if k in keys:
            require(r["method"] == METHODS[len(records[k])], "Unexpected comparison")
            records[k].append(trip(r))
            if r["path"]:
                needed.add(r["path"])
    for r in table(folder/"endpoints.csv"):
        if r["role"] == "candidate":
            sites[r["key"]] = [float(r["lon"]), float(r["lat"])]
    with gzip.open(folder/"paths.jsonl.gz", "rb") as f:
        for line in f:
            p = json.loads(line)
            if p["path"] in needed:
                require(p["path"] not in lines, "Duplicate geometry")
                lines[p["path"]] = [p["vertices"][i] for i in p["keep"]]
    require(records.keys() == set(keys) and all(len(v) == 4 for v in records.values())
            and len(sites) == 52 and needed == lines.keys(), "Missing comparison inputs")
    return dict(sha256=pin, sites=sites, lines=lines, records=dict(records))


def pair(a, b):
    return (a, b) if a < b else (b, a)


def original_edges(archive):
    """Read multipart PolyLines without inventing edges between features or parts."""
    with zipfile.ZipFile(archive) as src:
        shp = memoryview(src.read(archive.stem+".shp"))
        dbf = src.read(archive.stem+".dbf")
    n, start, step = unpack_from("<IHH", dbf, 4)
    require(unpack_from(">I", shp)[0] == 9994 and unpack_from("<I", shp, 32)[0] == 3
            and 2*unpack_from(">I", shp, 24)[0] == len(shp), "Wrong PolyLine file")
    pos, attrs = 1, {}
    for k in range(32, start-1, 32):
        size = dbf[k+16]
        attrs[dbf[k:k+11].split(b"\0", 1)[0]] = slice(pos, pos+size)
        pos += size
    require(pos == step and b"MTFCC" in attrs, "Different road attributes")
    off = 100
    for row in range(n):
        number, words = unpack_from(">II", shp, off)
        end = off+8+2*words
        feature = shp[off+8:end]
        off = end
        require(number == row+1 and end <= len(shp), "Incomplete shape record")
        fields = dbf[start+row*step:start+(row+1)*step]
        if fields[0] == 42 or fields[attrs[b"MTFCC"]].strip() not in (b"S1100", b"S1200"):
            continue
        parts, points = unpack_from("<II", feature, 36)
        require(unpack_from("<I", feature)[0] == 3 and 44+4*parts+16*points == len(feature), "Wrong line")
        beginnings = set(unpack_from(f"<{parts}I", feature, 44))
        require(0 in beginnings and len(beginnings) == parts and max(beginnings) < points, "Wrong part")
        previous = None
        for i, xy in enumerate(iter_unpack("<dd", feature[44+4*parts:])):
            if i not in beginnings and previous != xy:
                yield pair(previous, xy)
            previous = xy
    require(off == len(shp), "Mismatched feature count")


def cartesian(xy):
    """GRS80 ellipsoid surface in geocentric metres."""
    lon, lat = map(radians, xy)
    f = 1/298.257222101
    e2 = f*(2-f)
    n = 6378137/sqrt(1-e2*sin(lat)**2)
    return n*cos(lat)*cos(lon), n*cos(lat)*sin(lon), n*(1-e2)*sin(lat)


def bounds(a, b):
    # A surface segment exceeds its chord. Use a conservative 6300 km
    # radius for the short-arc check, below the ellipsoid's curvature radii.
    d = dist(cartesian(a), cartesian(b))
    return d, 12600000*asin(d/12600000)


def distance(value, a, b):
    lower, upper = bounds(a, b)
    require(lower-.00001 <= value <= upper+.00001, "Gap or separation inconsistent with coordinates")


def endpoints(folder, data):
    origins, sites = {}, {}
    mills = candidates(data["facilities"])
    nodes = {}
    for r in table(folder/"endpoints.csv"):
        key, node = r["key"], int(r["node"])
        if r["role"] == "activity":
            start = data["treatment-ref"][key]
            region, xy = start["state"], tuple(start["reference"])
            dest, cutoff = origins, 25000
        else:
            require(r["role"] == "candidate", "Unknown endpoint kind")
            region, x, y = mills[key]
            dest, cutoff, xy = sites, 10000, (x, y)
        gap = float(r["gap_m"])
        snap = (float(r["snap_lon"]), float(r["snap_lat"]))
        require(region == r["state"] and xy == (float(r["lon"]), float(r["lat"]))
                and nodes.setdefault(node, snap) == snap and int(r["limit_m"]) == cutoff
                and str(gap <= cutoff) == r["eligible"] and key not in dest, "Different endpoint")
        distance(gap, xy, snap)
        dest[key] = dict(state=region, node=node, xy=xy, gap=gap, valid=gap <= cutoff)
    require(len(origins) == 1357 and origins.keys() == data["treatment-ref"].keys()
            and len(sites) == 52 and sites.keys() == mills.keys(), "Wrong endpoint roster")
    nearby = defaultdict(set)
    seen = set()
    for r in table(folder/"separation.csv"):
        a, b, gap = r["first"], r["second"], float(r["metres"])
        require(a < b and (a, b) not in seen, "Duplicate separation")
        seen.add((a, b))
        distance(gap, sites[a]["xy"], sites[b]["xy"])
        if gap <= 1000:
            nearby[a].add(b)
            nearby[b].add(a)
    require(len(seen) == len(sites)*(len(sites)-1)//2, "Incomplete candidates")
    return origins, sites, nodes, nearby


def validate_matrix(rows, key, origin, sites, coverage, reached):
    lengths = [{}, {}]
    for mid in sorted(sites):
        row = next(rows)
        require((row["activity_cn"], row["registry_id"]) == (key, mid), "Changed trip matrix")
        site = sites[mid]
        for i, (scope, field) in enumerate(((origin["state"], "state_m"), ("both", "both_m"))):
            if i == 0 and site["state"] != scope:
                require(not row[field], "Out-of-state candidate in local network")
                continue
            coverage[scope, "pairs"] += 1
            if row[field]:
                value = float(row[field])
                require(origin["valid"] and site["valid"] and isfinite(value) and value >= 0
                        and (value == 0) == (origin["node"] == site["node"]), "Unsupported length")
                lengths[i][mid] = value
                coverage[scope, "measured"] += 1
                reached[scope].add(mid)
        if mid in lengths[0]:
            require(mid in lengths[1] and lengths[1][mid] <= lengths[0][mid]+1e-6, "Longer joined trip")
    return lengths


def rankings(key, row, sites, origin, local, both, nearby):
    # Independently sort the complete lists before removing the winning cluster.
    def order(lengths, with_gaps):
        return sorted(lengths, key=lambda m: (lengths[m]+(sites[m]["gap"] if with_gaps else 0),
                                               sites[m]["gap"], m))
    all_gaps = order(both, True)
    backup = []
    if all_gaps:
        first = all_gaps[0]
        backup = [m for m in all_gaps if m not in nearby[first] and sites[m]["node"] != sites[first]["node"]]
    for i, options in enumerate((order(local, False), order(both, False), all_gaps, backup)):
        m = options[0] if options else None
        scope = row["state"] if i == 0 else "both"
        measured = (local if i == 0 else both).get(m)
        reason = "no_origin" if not origin["valid"] else "unreachable" if not m else (
            "coincident" if measured == 0 else "ok")
        yield dict(activity_cn=key, state=row["state"], district=row["district"], method=METHODS[i],
                   reason=reason, available=len(options), excluded=len(all_gaps)-len(options) if i == 3 else 0,
                   registry_id=m, destination_state=sites[m]["state"] if m else None, network_m=measured,
                   origin_gap_m=origin["gap"], mill_gap_m=sites[m]["gap"] if m else None,
                   with_gaps_m=measured+origin["gap"]+sites[m]["gap"] if m else None,
                   path=f"{scope}-{origin['node']}-{sites[m]['node']}" if reason == "ok" else None)


def exact(row, obj):
    require(row == {k: "" if v is None else str(v) for k, v in obj.items()},
            "Changed selection or summary "+str(obj.get("activity_cn", obj.get("region"))))


def summaries(folder, rows):
    regions = {"All", *(r["state"] for r in rows), *(r["district"] for r in rows)}
    stream = iter(table(folder/"sensitivity.csv"))
    for area in sorted(regions):
        previous = {}
        for method in METHODS:
            selected = [r for r in rows if r["method"] == method and area in ("All", r["state"], r["district"])]
            reasons = Counter(r["reason"] for r in selected)
            valid = {r["activity_cn"]: r for r in selected if r["reason"] == "ok"}
            common = previous.keys() & valid.keys()
            changed = sum(valid[k]["registry_id"] != previous[k]["registry_id"] for k in common)
            gaps = [r["origin_gap_m"]+r["mill_gap_m"] for r in valid.values()]
            mapped = [r["network_m"] for r in valid.values()]
            expected = dict(region=area, method=method, activities=len(selected), supported=len(valid),
                            coincident=reasons["coincident"], no_origin=reasons["no_origin"],
                            unreachable=reasons["unreachable"],
                            other_state=sum(r["state"] != r["destination_state"] for r in valid.values()),
                            gaps_at_least_road=sum(g >= d for g, d in zip(gaps, mapped, strict=True)),
                            median_network_m=median(mapped) if valid else None,
                            median_gaps_m=median(gaps) if valid else None, common=len(common),
                            different_candidate=changed if common else None,
                            median_change_with_gaps_m=median(valid[k]["with_gaps_m"]-previous[k]["with_gaps_m"]
                                                            for k in common) if common else None)
            exact(next(stream), expected)
            previous = valid
    require(next(stream, None) is None, "Unexpected region")
    return len(regions)*len(METHODS)


def paths(base, origin_nodes, expected, manifest):
    remaining = {scope: set() for scope in (*CODES, "both")}
    n = vertices = displayed = 0
    with gzip.open(base/"structure/access/paths.jsonl.gz", "rb") as f:
        for line in f:
            obj = json.loads(line)
            key = obj["path"]
            scope, first, last = key.split("-")
            coords, keep = list(map(tuple, obj["vertices"])), obj["keep"]
            require(coords[0] == origin_nodes[int(first)] and coords[-1] == origin_nodes[int(last)]
                    and len(coords) == len(set(coords)) and len(coords) > 1 and keep == sorted(set(keep))
                    and keep[0] == 0 and keep[-1] == len(coords)-1, "Different trip endpoints or sequence")
            low, high = 0., 0.
            for a, b in zip(coords, coords[1:]):
                remaining[scope].add(pair(a, b))
                d, arc = bounds(a, b)
                low += d
                high += arc
            require(low-.0001 <= expected.pop(key) <= high+.0001, "Wrong route length")
            n += 1
            vertices += len(coords)
            displayed += len(keep)
    require(not expected and (n, vertices, displayed) ==
            (manifest["paths"], manifest["vertices"], manifest["display_vertices"]), "Missing paths")
    distinct = {k: len(v) for k, v in remaining.items()}
    for state, code in CODES.items():
        for edge in original_edges(base/"national/raw"/f"tl_2025_{code}_prisecroads.zip"):
            remaining[state].discard(edge)
            remaining["both"].discard(edge)
    require(not any(remaining.values()), "Path traversed a non-road edge")
    print("Paths", n, "vertices", vertices, "display", displayed, "different edges by scope", distinct)


def verify(base, pin):
    folder = base/"structure/access"
    info, network = inventory(folder, pin)
    data, inputs = sources(base)
    require(network["sources"] == inputs, "Wrong road releases")
    origins, sites, nodes, nearby = endpoints(folder, data)
    rows, coverage, reached, expected = [], Counter(), defaultdict(set), {}
    matrix = iter(grouped(folder/"distances.csv.gz"))
    selections = iter(table(folder/"choices.csv"))
    for key, origin in sorted(origins.items()):
        local, joint = validate_matrix(matrix, key, origin, sites, coverage, reached)
        event = data["treatment-ref"][key]
        for r in rankings(key, event, sites, origin, local, joint, nearby):
            exact(next(selections), r)
            if r["path"]:
                require(expected.setdefault(r["path"], r["network_m"]) == r["network_m"], "Trip length conflict")
            if r["method"] == "state":
                orig = data["treatment-access"].get(key)
                require(bool(orig) == (r["reason"] == "ok"), "Changed original support")
                if orig:
                    require(orig["registry_id"] == r["registry_id"] and all(
                        abs(orig[k+"_km"]*1000-r[k+"_m"]) <= .500001
                        for k in ("network", "origin_gap", "mill_gap")), "Changed original choice")
            rows.append(r)
    for scope, stats in network["networks"].items():
        require(all(stats[k] == coverage[scope, k] for k in ("pairs", "measured"))
                and reached[scope] <= stats["reached"].keys(), "Coverage mismatch")
    require(next(matrix, None) is None and next(selections, None) is None, "Unexpected records")
    print("Compared", dict(coverage), "choices", len(rows), "summaries", summaries(folder, rows), flush=True)
    paths(base, nodes, expected, info)
    print("Verified trip sensitivity", pin, "No commercial or road access verification.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--pin", required=True)
    verify(**vars(cli.parse_args()))
