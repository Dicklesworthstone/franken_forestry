"""Validate and clip additive public EPT tiles without losing their original keys.

Each activity keeps all return classes out to the analysis margin. A second
pass screens return flags and interpolates a surface. Storing integer cm
avoids a second lossy quantization and enables byte-identical replay.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import io
import json
from pathlib import Path
import shutil
import sqlite3
import threading

from lidar_capture import Source
from lidar_footprints import activities, project
from lidar_tiles import coords, plan, tile_bounds, validate_schema

POINT = [("x", "<i4"), ("y", "<i4"), ("z", "<i4"), ("cls", "u1"),
         ("flags", "u1"), ("ret", "u1"), ("nret", "u1"), ("strip", "<u2")]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def pack(value):
    return json.dumps(value, separators=(",", ":"), sort_keys=True, allow_nan=False).encode()


def manifest(name, doc, sources):
    """Check whole-project source counts independently from the selected nodes."""
    validate_schema(doc)
    if not sources or len({r["path"] for r in sources}) != len(sources):
        raise ValueError("Duplicate or empty source manifest")
    for row in sources:
        if (name not in row["path"].split("/") or type(row["points"]) is not int
                or row["points"] < 0 or type(row["inserted"]) is not bool):
            raise ValueError(f"Unrecognized USGS project or source row for {name}")
    if sum(r["points"] for r in sources) != doc["points"]:
        raise ValueError(f"Source totals disagree for {name}")
    # Older Neches exports mark every source 'inserted: false'. Preserve the
    # discrepancy even when the sum matches. Never claim source completeness.
    return {"file_count": len(sources), "file_points": doc["points"],
            "flag_false": sum(not r["inserted"] for r in sources)}


_worker = threading.local()


def prepared(wkb):
    """Confine each GEOS prepared polygon and its lazy index to one worker."""
    import shapely as sh
    if not isinstance(wkb, bytes):
        raise TypeError("Only immutable polygon bytes may cross workers")
    if not hasattr(_worker, "polygons"):
        _worker.polygons = {}
    cache = _worker.polygons
    if wkb not in cache:
        if len(cache) >= 256:
            cache.clear()
        polygon = sh.from_wkb(wkb)
        sh.prepare(polygon)
        cache[wkb] = polygon
    return cache[wkb]


def clip(doc, node, count, shapes, raw):
    import laspy
    import numpy as np
    import shapely as sh

    las = laspy.read(io.BytesIO(raw), laz_backend=laspy.LazBackend.Lazrs)
    h = las.header
    if h.point_count != count or len(las.points) != count or count < 1:
        raise ValueError(f"Hierarchy count mismatch at {node}")
    fields = {r["name"]: r for r in doc["schema"]}
    # Entwine serializes the LAZ header offsets at six significant digits
    # in some projects. Use the *file's* scale/offset for its stored integers.
    # Check both coordinate extents below, independent of that convention.
    schema = [fields[c]["offset"] for c in "XYZ"]
    offsets = h.offsets.tolist()
    if (not np.array_equal(h.scales, [0.01] * 3)
            or any(a not in (b, float(format(b, ".6g"))) for a, b in zip(offsets, schema))
            or any(type(x) not in (int, float) or x != int(x) for x in offsets)
            or "ClassFlags" not in las.point_format.extra_dimension_names):
        raise ValueError(f"Point schema mismatch at {node}")
    crs = h.parse_crs()
    if crs is None or crs.to_epsg() != 3857:
        raise ValueError(f"Missing or inconsistent horizontal projection at {node}")
    bounds = tile_bounds(doc["bounds"], node)
    stats, xyz = {"header": offsets}, []
    for j, axis in enumerate("XYZ"):
        values = np.asarray(las[axis], dtype="int64") + 100 * int(offsets[j])
        lo, hi = int(values.min()), int(values.max())
        if (lo < -2147483648 or hi > 2147483647 or lo/100 < bounds[j] - .011
                or hi/100 > bounds[j+3] + .011 or abs(lo/100 - h.mins[j]) > .011
                or abs(hi/100 - h.maxs[j]) > .011):
            raise ValueError(f"Inconsistent point extent {axis} at {node}")
        stats[axis] = [lo, hi]
        xyz.append(values)
    x, y = xyz[0] / 100., xyz[1] / 100.
    flags = np.asarray(las["ClassFlags"], dtype="uint8")
    # LAS 1.2 also carries the first three flags on the classification byte.
    for bit, attr in enumerate(("synthetic", "key_point", "withheld")):
        flags = flags | (np.asarray(las[attr], dtype="uint8") << bit)
    values = [*xyz, np.asarray(las.classification), flags, np.asarray(las.return_number),
              np.asarray(las.number_of_returns), np.asarray(las.point_source_id)]
    result = {}
    for key, wkb in shapes.items():
        keep = sh.intersects_xy(prepared(wkb), x, y)
        pts = np.empty(int(keep.sum()), dtype=POINT)
        for field, data in zip(pts.dtype.names, values):
            pts[field] = data[keep]
        data = pts.tobytes()
        result[key] = len(pts), sha(data), data
    return count, sha(raw), stats, result


class Clips:
    """Each SQLite transaction publishes whole clips, including empty ones."""
    def __init__(self, root, *, writable=False):
        path = (Path(root) / "returns.sqlite").resolve().as_uri()
        mode = "rwc" if writable else "ro"
        self.db = sqlite3.connect(path + "?mode=" + mode, uri=True, timeout=60)
        self.db.execute("pragma temp_store=memory")
        self.db.execute("pragma cache_size=-65536")
        if writable:
            self.db.execute("pragma journal_mode=WAL")
            self.db.execute("pragma synchronous=FULL")
            self.db.executescript("""
              create table if not exists nodes(
                path text primary key, count integer not null, sha text not null, extent text not null);
              create table if not exists clips(
                path text not null, id text not null, area text not null,
                count integer not null, sha text not null, points blob not null,
                primary key(path,id), check(length(points)=18*count));
              create index if not exists activities on clips(id,path);
            """)

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.db.close()

    def read(self, key, paths, area):
        import numpy as np
        rows = self.db.execute(
            "select path,area,count,sha,points from clips where id=? order by path", (key,))
        expected = set(paths)
        parts, receipts = [], []
        for path, footprint, n, digest, raw in rows:
            if path not in expected or footprint != area or sha(raw) != digest or len(raw) != 18*n:
                raise ValueError(f"Unexpected clip for {key} in {path}")
            expected.remove(path)
            receipts.append([path, n, digest])
            if n:
                parts.append(np.frombuffer(raw, dtype=POINT))
        if expected:
            raise ValueError(f"{len(expected)} missing clips for {key}")
        return (np.concatenate(parts) if parts else np.empty(0, dtype=POINT)), sha(pack(receipts))


def margins(geoms, keys, padding):
    import shapely as sh
    shapes = {k: project(project(geoms[k], 4326, 5070).buffer(padding), 5070, 3857)
              for k in keys}
    bodies = {k: sh.to_wkb(b, byte_order=1) for k, b in shapes.items()}
    return bodies, {k: sha(b) for k, b in bodies.items()}


def inverse(bundle):
    out = {k: [] for k, v in bundle["targets"].items() if v}
    for name, data in bundle["projects"].items():
        for node, (_, ids) in data["tiles"].items():
            for key in ids:
                if name != bundle["targets"][key]["name"]:
                    raise ValueError("Tile from a different survey")
                out[key].append(f"{name}/ept-data/{node}.laz")
    return out


def process(root, bundle, geoms, source, workers, *, replay=False, ready=False):
    if ready and replay:
        raise ValueError("Replay requires every planned tile")
    # Read the index once and release the snapshot before decoding any
    # points. A concurrent capture may keep appending complete objects.
    available = {r[0] for r in source.db.execute("select key from objects")} if ready else None
    shapes, fingerprints = margins(geoms, inverse(bundle), bundle["padding_m"])
    with Clips(root, writable=not replay) as clips, ThreadPoolExecutor(max_workers=workers) as pool:
        db = clips.db
        for name, project_data in bundle["projects"].items():
            doc = source.get_json(name + "/ept.json")
            info = manifest(name, doc, source.get_json(name + "/ept-sources/manifest.json"))
            nodes = sorted(project_data["tiles"], key=coords)
            if available is not None:
                expected = len(nodes)
                nodes = [node for node in nodes if f"{name}/ept-data/{node}.laz" in available]
                print(name, "capture in progress, available", len(nodes), "of", expected, flush=True)
            total = retained = 0
            print(name, info, flush=True)
            for start in range(0, len(nodes), 8*workers):
                if shutil.disk_usage(root).free < 64 * 1024**3:
                    raise OSError("Insufficient storage for analysis")
                pending = {}
                for node in nodes[start:start + 8*workers]:
                    n, ids = project_data["tiles"][node]
                    path = f"{name}/ept-data/{node}.laz"
                    old = db.execute("select count,sha,extent from nodes where path=?", (path,)).fetchone()
                    known = {k: (a, r, s) for k, a, r, s in db.execute(
                        "select id,area,count,sha from clips where path=?", (path,))}
                    if old and old[0] != n:
                        raise ValueError(f"Changed tile count for {path}")
                    if any(known[k][0] != fingerprints[k] for k in ids if k in known):
                        raise ValueError(f"Changed search area for {path}")
                    total += n
                    retained += sum(known[k][1] for k in ids if k in known)
                    chosen = {k: shapes[k] for k in ids if replay or k not in known}
                    if not chosen:
                        continue
                    raw = source.read(path)
                    job = pool.submit(clip, doc, node, n, chosen, raw)
                    pending[path] = (old, known, job)
                with db:
                    for path, (old, known, job) in pending.items():
                        n, digest, extent, rows = job.result()
                        entry = (n, digest, pack(extent).decode())
                        if old is None and not replay:
                            db.execute("insert into nodes values(?,?,?,?)", (path, *entry))
                        elif old != entry:
                            raise ValueError(f"Changed receipt for {path}")
                        for key, (count, checksum, data) in rows.items():
                            sig = (fingerprints[key], count, checksum)
                            if key not in known and not replay:
                                db.execute("insert into clips values(?,?,?,?,?,?)", (path, key, *sig, data))
                                retained += count
                            elif known.get(key) != sig:
                                raise ValueError(f"Changed clip {key} in {path}")
                            elif replay:
                                stored, = db.execute("select points from clips where path=? and id=?",
                                                     (path, key)).fetchone()
                                if stored != data:
                                    raise ValueError(f"Changed point bytes for {key} in {path}")
                if start % (workers*160) == 0 or start+8*workers >= len(nodes):
                    print(name, min(start+8*workers, len(nodes)), "/", len(nodes),
                          "tile points", total, "buffered observations", retained, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("footprints", type=Path)
    parser.add_argument("plan", type=Path)
    parser.add_argument("--workers", type=int, choices=range(1, 5), default=2)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--replay", action="store_true", help="Re-decode all source files without writing")
    mode.add_argument("--ready", action="store_true", help="Only clip files already captured, never a final check")
    args = parser.parse_args()
    with Source(args.plan.parent) as source:
        bundle = json.loads(args.plan.read_bytes())
        verified = plan(args.base, args.footprints, set(bundle["years"]), source)
        if pack(verified) != args.plan.read_bytes():
            raise ValueError("The EPT plan changed")
        _, geoms = activities(args.base)
        process(args.plan.parent, bundle, geoms, source, args.workers, replay=args.replay, ready=args.ready)
