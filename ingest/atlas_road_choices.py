"""Apply the four predeclared trip screens and reconstruct the selected paths.

Only the mapped portion can be priced. The endpoint gaps are straight lines.
A zero-length mapped portion stays unsupported, even when it wins a ranking.
"""
import argparse
from collections import Counter, defaultdict
import gzip
import io
from pathlib import Path
from statistics import median
import sys

import numpy as np
from scipy.sparse.csgraph import dijkstra
from shapely import LineString

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_road_graph import (EPSILON, GEOD, canonical, csv_bytes, digest, inputs, retain, scoped)
from atlas_verify import checked, grouped, products, require, table

SCREENS = ("state", "joined", "gaps", "substitute")
RADIUS = 1000
TABLES = {"endpoints.csv", "separation.csv", "distances.csv.gz"}


def compare(key, event, ends, local, joint, separation):
    home = event["state"]
    start = ends["activity", key]
    sites = {k: ends["candidate", k] for k in joint}
    excluded = set()
    for method in SCREENS:
        # The common origin gap cancels when ranking destinations.
        values = local if method == "state" else joint
        gap_weight = int(method in ("gaps", "substitute"))
        available = values.keys()-excluded
        def score(k):
            return values[k]+gap_weight*sites[k]["gap_m"], sites[k]["gap_m"], k
        winner = min(available, key=score) if available else None
        stop = sites[winner] if winner else None
        network = values.get(winner)
        total = network+start["gap_m"]+stop["gap_m"] if winner else None
        valid = network is not None and network > 0
        scope = home if method == "state" else "both"
        path = f"{scope}-{start['node']}-{stop['node']}" if valid else None
        why = "ok" if valid else "coincident" if winner else "no_origin" if not start["eligible"] else "unreachable"
        yield dict(activity_cn=key, state=home, district=event["district"], method=method, reason=why,
                   available=len(available), excluded=len(excluded), registry_id=winner,
                   destination_state=stop["state"] if stop else None, network_m=network,
                   origin_gap_m=start["gap_m"], mill_gap_m=stop["gap_m"] if stop else None,
                   with_gaps_m=total, path=path)
        if method == "gaps" and winner:
            excluded = {k for k in joint if sites[k]["node"] == stop["node"]
                        or separation[tuple(sorted((winner, k)))] <= RADIUS}


def reproduce(record, old):
    if not old:
        require(record["reason"] != "ok", "New in-state support")
        return
    require(record["reason"] == "ok" and record["registry_id"] == old["registry_id"]
            and all(round(record[f+"_m"]/1000, 3) == old[f+"_km"] for f in ("network", "origin_gap", "mill_gap")),
            "Different in-state route "+record["activity_cn"])


def select(folder, data, ends, refs, mills):
    separation = {(r["first"], r["second"]): float(r["metres"]) for r in table(folder/"separation.csv")}
    entries = iter(grouped(folder/"distances.csv.gz"))
    for key in sorted(refs):
        local, joint = {}, {}
        for site in sorted(mills):
            row = next(entries)
            require((row["activity_cn"], row["registry_id"]) == (key, site), "Wrong distance order")
            if row["state_m"]:
                local[site] = float(row["state_m"])
            if row["both_m"]:
                joint[site] = float(row["both_m"])
        choices = list(compare(key, data["treatment-ref"][key], ends, local, joint, separation))
        reproduce(choices[0], data["treatment-access"].get(key))
        yield choices
    require(next(entries, None) is None, "Extra distances")


def summarize(groups):
    regions = defaultdict(list)
    for choices in groups:
        r = choices[0]
        for region in ("All", r["state"], r["district"]):
            regions[region].append(choices)
    for area, cases in sorted(regions.items()):
        for col, method in enumerate(SCREENS):
            # Compare consecutive screens only on common positive lengths.
            n = Counter()
            mapped, gaps, increments = [], [], []
            for choices in cases:
                item = choices[col]
                n[item["reason"]] += 1
                if item["reason"] != "ok":
                    continue
                n["other_state"] += item["destination_state"] != item["state"]
                gap = item["origin_gap_m"]+item["mill_gap_m"]
                mapped.append(item["network_m"])
                gaps.append(gap)
                n["long_gaps"] += gap >= item["network_m"]
                if not col or choices[col-1]["reason"] != "ok":
                    continue
                previous = choices[col-1]
                n["changed"] += item["registry_id"] != previous["registry_id"]
                increments.append(item["with_gaps_m"]-previous["with_gaps_m"])
            yield dict(region=area, method=method, activities=len(cases), supported=n["ok"],
                       coincident=n["coincident"], no_origin=n["no_origin"], unreachable=n["unreachable"],
                       other_state=n["other_state"], gaps_at_least_road=n["long_gaps"],
                       median_network_m=median(mapped) if mapped else None,
                       median_gaps_m=median(gaps) if gaps else None, common=len(increments),
                       different_candidate=n["changed"] if increments else None,
                       median_change_with_gaps_m=median(increments) if increments else None)


def witness(g, adjacency, prev, root, start, expected):
    """Preserve the full vertex sequence. Use a separate simplified line to draw it."""
    track = [start]
    while track[-1] != root:
        node = int(prev[track[-1]])
        require(node >= 0 and len(track) < len(prev), "Incomplete route")
        track.append(node)
    links = np.asarray(adjacency[track[:-1], track[1:]]).ravel()
    xy = g[0][track]
    require(np.all(links > 0) and abs(links.sum()-expected) < EPSILON
            and abs(GEOD.line_length(*xy.T)-expected) < EPSILON, "Different selected length")
    lookup = {tuple(p): j for j, p in enumerate(xy)}
    line = LineString(xy).simplify(.001, preserve_topology=False)
    keep = [lookup[p] for p in line.coords]
    require(len(lookup) == len(track) and keep == sorted(set(keep)) and keep[0] == 0
            and keep[-1] == len(track)-1, "Invalid simplified path")
    return dict(vertices=xy.tolist(), keep=keep)


def geometry(g, groups):
    jobs = defaultdict(lambda: defaultdict(dict))
    for choices in groups:
        for r in choices:
            if r["path"]:
                scope, first, last = r["path"].split("-")
                by_start = jobs[scope][int(last)]
                require(by_start.setdefault(int(first), r["network_m"]) == r["network_m"], "Different trip")
    for scope, nodes in sorted(jobs.items()):
        adjacency = scoped(g, scope)[0]
        for i, (root, paths) in enumerate(sorted(nodes.items()), 1):
            # Resolve the selected paths on the reconstructed graph.
            dist, prev = dijkstra(adjacency, directed=False, indices=root, return_predecessors=True)
            for start, length in sorted(paths.items()):
                require(abs(length-dist[start]) < EPSILON, "Different distance on replay")
                yield dict(path=f"{scope}-{start}-{root}", **witness(g, adjacency, prev, root, start, length))
            if i == len(nodes) or i % 5 == 0:
                print(scope, "reconstructed", i, "of", len(nodes), "selected endpoints", flush=True)


def run(base, pin, replay):
    folder = base/"structure/access"
    network = checked(folder/"network.json", pin)
    products(folder, network, TABLES)
    g, ends, refs, mills, data, receipts = inputs(base)
    require(network["sources"] == receipts and network["graph_sha256"] == digest(b"".join(a.tobytes() for a in g))
            and csv_bytes(ends[k] for k in sorted(ends)) == (folder/"endpoints.csv").read_bytes(),
            "Vertex or snapping change")
    groups = list(select(folder, data, ends, refs, mills))
    summaries = list(summarize(groups))
    for row in summaries:
        if row["region"] == "All":
            print("All", row, flush=True)
    output = io.BytesIO()
    n = vertices = shown = 0
    with gzip.GzipFile(fileobj=output, mode="wb", mtime=0, compresslevel=4) as target:
        for item in geometry(g, groups):
            n += 1
            vertices += len(item["vertices"])
            shown += len(item["keep"])
            target.write(canonical(item))
    files = {name: retain(folder, name, body, replay) for name, body in (
        ("choices.csv", csv_bytes(r for choices in groups for r in choices)),
        ("sensitivity.csv", csv_bytes(summaries)), ("paths.jsonl.gz", output.getvalue()))}
    info = dict(network=pin, radius_m=RADIUS, methods=SCREENS, paths=n, vertices=vertices,
                display_vertices=shown, products=files)
    release = retain(folder, "manifest.json", canonical(info), replay)
    print("Route evidence", n, "paths", vertices, "vertices", shown, "displayed")
    print("Choices", release["sha256"], "replay", replay)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--pin", required=True)
    cli.add_argument("--replay", action="store_true")
    run(**vars(cli.parse_args()))
