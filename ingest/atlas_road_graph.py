"""Rebuild both 2025 TIGER graphs and measure all in-state and joined candidate distances.

The two graphs share only identical published vertices. Projected nearest
vertices are fixed in each endpoint's own state before joining. Edge lengths
are ellipsoidal. The undirected network cannot establish truck access.
"""
import argparse
from collections import Counter
import csv
import gzip
import io
import json
from pathlib import Path
import sys

import numpy as np
from pyproj import Geod, Transformer
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import dijkstra
from scipy.spatial import cKDTree
import shapefile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_road_sources import CODES, INVENTORY, ROADS, candidates, require, sources
from atlas_audit_packets import digest

BITS = {"LA": 1, "TX": 2, "both": 3}
GEOD = Geod(ellps="GRS80")
EPSILON = 1e-6  # metres, used only to check sums of floating point edge lengths


def canonical(data):
    return (json.dumps(data, allow_nan=False, sort_keys=True, separators=(",", ":"))+"\n").encode()


def csv_bytes(rows, compressed=False):
    stream = io.StringIO(newline="")
    writer = None
    for row in rows:
        if writer is None:
            writer = csv.DictWriter(stream, fieldnames=list(row), lineterminator="\n")
            writer.writeheader()
        require(set(writer.fieldnames) == row.keys(), "Inconsistent columns")
        writer.writerow(row)
    require(writer is not None, "No rows")
    raw = stream.getvalue().encode()
    return gzip.compress(raw, compresslevel=5, mtime=0) if compressed else raw


def retain(folder, name, data, replay):
    path = folder/name
    require(not path.is_symlink() and (not replay or path.is_file()), "Missing or redirected "+name)
    if not path.exists():
        folder.mkdir(exist_ok=True)
        with path.open("xb") as f:
            f.write(data)
    require(path.read_bytes() == data, "Different "+name)
    return dict(bytes=len(data), sha256=digest(data))


def lines(base):
    for state, code in CODES.items():
        path = base/"national/raw"/f"tl_2025_{code}_prisecroads.zip"
        with shapefile.Reader(str(path), encodingErrors="replace") as reader:
            for item in reader.iterShapeRecords():
                if item.record["MTFCC"] not in ("S1100", "S1200"):
                    continue
                xy = np.asarray(item.shape.points, dtype="<f8")
                require(item.shape.shapeType == shapefile.POLYLINE and xy.ndim == 2
                        and xy.shape[1] == 2 and np.all(np.isfinite(xy)), "Unexpected road shape")
                for part in np.split(xy, list(item.shape.parts)[1:]):
                    require(len(part) >= 2, "Short road part")
                    yield state, part


def graph(parts):
    # Byte ordering reproduces the original state vertex order when the
    # combined set is restricted back to one state. Never connect two parts.
    starts, raw, labels = [], [], []
    n = 0
    for state, part in parts:
        starts.append(n)
        raw.append(part)
        labels.append(np.full(len(part)-1, BITS[state], dtype="u1"))
        n += len(part)
    coordinates = np.ascontiguousarray(np.vstack(raw), dtype="<f8")
    unique, addresses = np.unique(coordinates.view("V16").ravel(), return_inverse=True)
    points = unique.view("<f8").reshape(-1, 2)
    addresses = addresses.ravel().astype("i4")
    keep = np.ones(n, dtype=bool)
    keep[starts] = False
    to = np.flatnonzero(keep)
    edges = np.sort(np.column_stack((addresses[to-1], addresses[to])), axis=1)
    # Multiple features can describe a segment. A repeated edge has one
    # length and belongs to the union of the contributing states.
    values, inverse = np.unique(edges.view("V8").ravel(), return_inverse=True)
    masks = np.zeros(len(values), dtype="u1")
    np.bitwise_or.at(masks, inverse.ravel(), np.concatenate(labels))
    pairs = values.view("i4").reshape(-1, 2)
    nodes = np.zeros(len(points), dtype="u1")
    for side in pairs.T:
        np.bitwise_or.at(nodes, side, masks)
    real = pairs[:, 0] != pairs[:, 1]
    (a, b), masks = pairs[real].T, masks[real]
    weights = GEOD.inv(*points[a].T, *points[b].T)[2]
    require(np.all(np.isfinite(weights)) and np.all(weights > EPSILON) and np.all(nodes),
            "Invalid length or node")
    return points, nodes, a, b, weights, masks


def endpoints(points, nodes, refs, mills):
    project = Transformer.from_crs(4269, 5070, always_xy=True)
    chosen = {}
    for state in CODES:
        ids = np.flatnonzero(nodes & BITS[state])
        tree = cKDTree(np.column_stack(project.transform(*points[ids].T, errcheck=True)))
        for role, values, limit in (("activity", refs, 25000), ("candidate", mills, 10000)):
            for key, (region, x, y) in sorted(values.items()):
                if state != region:
                    continue
                d, i = tree.query(project.transform(x, y, errcheck=True))
                k = int(ids[i])
                u, v = map(float, points[k])
                gap = GEOD.inv(x, y, u, v)[2]
                chosen[role, key] = dict(role=role, key=key, state=state, lon=x, lat=y, node=k,
                                          snap_lon=u, snap_lat=v, projected_m=float(d),
                                          gap_m=gap, limit_m=limit, eligible=gap <= limit)
    require(len(chosen) == len(refs)+len(mills), "Missing endpoint")
    return chosen


def scoped(g, name):
    points, _, a, b, length, masks = g
    mask = (masks & BITS[name]) != 0
    i, j, w = a[mask], b[mask], length[mask]
    n = len(points)
    adjacency = csr_matrix((np.concatenate([w, w]), (np.concatenate([i, j]), np.concatenate([j, i]))),
                           shape=(n, n))
    require(adjacency.nnz == 2*len(i), "Repeated edge")
    return adjacency, i, j, w


def certify(dist, origin, i, j, weight):
    """Check optimality without relying on the solver's predecessors.

    No finite component edge may admit an improvement. Every finite point
    except the source needs a tight edge to a strictly smaller distance.
    Following these edges terminates at the sole permitted zero.
    """
    finite = np.isfinite(dist)
    require(dist[origin] == 0 and np.all(dist >= 0) and np.array_equal(finite[i], finite[j]),
            "Wrong source, distance or connected component")
    with np.errstate(invalid="ignore"):
        diff = dist[i]-dist[j]
    require(np.all((~finite[i]) | (np.abs(diff) <= weight+EPSILON)), "A shorter path exists")
    reached = np.zeros(len(dist), dtype=bool)
    reached[origin] = True
    reached[i[(diff > 0) & (np.abs(diff-weight) <= EPSILON)]] = True
    reached[j[(diff < 0) & (np.abs(diff+weight) <= EPSILON)]] = True
    require(np.array_equal(reached, finite), "Missing shortest path")
    return int(finite.sum())


def solve(g, snaps, refs, mills, name):
    adjacency, i, j, w = scoped(g, name)
    starts = [(k, snaps["activity", k]) for k in sorted(refs) if name in ("both", refs[k][0])]
    ends = [(k, snaps["candidate", k]) for k in sorted(mills) if name in ("both", mills[k][0])]
    lengths = {}
    reached = {}
    for k, (destination, site) in enumerate(ends, 1):
        if site["eligible"]:
            dist = dijkstra(adjacency, directed=True, indices=site["node"])
            reached[destination] = certify(dist, site["node"], i, j, w)
            for start, entry in starts:
                d = float(dist[entry["node"]])
                if entry["eligible"] and np.isfinite(d):
                    lengths[start, destination] = d
        if k % 5 == 0 or k == len(ends):
            print(name, "checked", k, "of", len(ends), "candidates", len(lengths), "distances", flush=True)
    report = dict(edges=len(w), edge_metres=float(w.sum()), reached=reached, pairs=len(starts)*len(ends),
                  measured=len(lengths))
    return lengths, report


def inputs(base):
    data, receipts = sources(base)
    refs = {k: (r["state"], *r["reference"]) for k, r in data["treatment-ref"].items()}
    mills = candidates(data["facilities"])
    require(Counter(v[0] for v in refs.values()) == {"LA": 1311, "TX": 46}
            and Counter(v[0] for v in mills.values()) == {"LA": 31, "TX": 21}, "Different origins or mills")
    g = graph(lines(base))
    snaps = endpoints(g[0], g[1], refs, mills)
    return g, snaps, refs, mills, data, receipts


def separations(mills):
    for a, (_, x, y) in sorted(mills.items()):
        for b, (_, u, v) in sorted(mills.items()):
            if b > a:
                yield dict(first=a, second=b, metres=GEOD.inv(x, y, u, v)[2])


def run(base, replay):
    folder = base/"structure/access"
    g, snaps, refs, mills, _, receipts = inputs(base)
    points, nodes, a, b, length, masks = g
    print("Graph vertices", len(points), "edges", len(a), "common vertices", int((nodes == 3).sum()),
          "common edges", int((masks == 3).sum()), flush=True)
    products = {}
    local, summaries = {}, {}
    for state in CODES:
        distances, summaries[state] = solve(g, snaps, refs, mills, state)
        local.update(distances)
    both, summaries["both"] = solve(g, snaps, refs, mills, "both")
    require(all(pair in both and both[pair] <= d+EPSILON for pair, d in local.items()),
            "Joining roads increased a distance")
    products["endpoints.csv"] = retain(folder, "endpoints.csv",
                                      csv_bytes(snaps[k] for k in sorted(snaps)), replay)
    products["separation.csv"] = retain(folder, "separation.csv", csv_bytes(separations(mills)), replay)
    rows = (dict(activity_cn=k, registry_id=m, state_m=local.get((k, m)), both_m=both.get((k, m)))
            for k in sorted(refs) for m in sorted(mills))
    products["distances.csv.gz"] = retain(folder, "distances.csv.gz", csv_bytes(rows, True), replay)
    meta = dict(sources=receipts, inventory=INVENTORY, references=ROADS,
                vertices=len(points), edges=len(a), shared_vertices=int((nodes == 3).sum()),
                shared_edges=int((masks == 3).sum()), networks=summaries,
                graph_sha256=digest(b"".join(v.tobytes() for v in g)), products=products)
    result = retain(folder, "network.json", canonical(meta), replay)
    print("Certified networks", [(s, len(d["reached"]), d["pairs"], d["measured"]) for s, d in summaries.items()])
    print("Road graph", result["sha256"], "replay", replay)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--replay", action="store_true")
    run(**vars(cli.parse_args()))
