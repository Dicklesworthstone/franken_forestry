"""Match the two public FACTS layers to dated USGS 3DEP work units.

The input directory contains the national and us-timberland snapshots.
Analysis requires Shapely 2.1+ and pyproj. A footprint only identifies a
possible acquisition. It cannot certify the presence of a ground return.
"""
import argparse
import csv
from datetime import date, datetime, timezone
import hashlib
import json
from pathlib import Path
import sqlite3

WESM = "national/raw/WESM.gpkg"
TABLE = "national/treatments.csv"
HASHES = {
    WESM: "f13abdfd29d0be42d87f3baeeab4918bd79c079eb84d9b473b1d6416fa04663f",
    TABLE: "fdecf837a0e10d663839d43e8189bd280ff1d3aac7bb650d3186e82e912d6254",
    "us-timberland/harvest/events-0.geojson":
        "55e1031437c148c20a41e3200ac8b99926d8f33930d9266b950f75c4505d398d",
    "us-timberland/harvest/events-11.geojson":
        "1e77b2e73d44f45a2cb9cbdad5943650fbe5c47863d7597230efe25ea5977f0b",
}


def check(path, expected):
    with path.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != expected:
            raise ValueError(f"Changed input {path.name}")


def phase(start, end, completion):
    """Conservative ordering by the entire reported collection window."""
    when = date.fromisoformat(completion)
    lower = date.fromisoformat(start) if start else None
    upper = date.fromisoformat(end) if end else None
    if lower and upper and lower > upper:
        raise ValueError("Reversed acquisition window")
    if upper and upper < when:
        return "before"
    if lower and lower > when:
        return "after"
    return "overlap" if lower and upper else "unknown"


def wkb(blob):
    """Skip a GeoPackage header and its optional envelope, never the WKB type."""
    if len(blob) < 13 or blob[:3] != b"GP\x00" or blob[3] & 0xF0:
        raise ValueError("Invalid or empty GeoPackage feature")
    code = (blob[3] >> 1) & 7
    order = "little" if blob[3] & 1 else "big"
    if code > 4 or int.from_bytes(blob[4:8], order, signed=True) != 4269:
        raise ValueError("Unexpected WESM header")
    start = 8 + (0, 32, 48, 48, 64)[code]
    if len(blob) < start + 5:
        raise ValueError("Incomplete geometry")
    return blob[start:]


def project(geom, src, dst):
    from pyproj import Transformer
    import shapely as sh
    fn = Transformer.from_crs(src, dst, always_xy=True).transform
    return sh.transform(geom, fn, interleaved=False)


def activities(base):
    import shapely as sh
    from shapely.geometry import shape

    check(base / TABLE, HASHES[TABLE])
    with (base / TABLE).open(encoding="utf8", newline="") as f:
        records = {r["activity_cn"]: r for r in csv.DictReader(f)}
    geoms = {}
    for name, digest in HASHES.items():
        if not name.endswith(".geojson"):
            continue
        path = base / name
        check(path, digest)
        for feature in json.loads(path.read_bytes())["features"]:
            props = feature["properties"]
            key = str(props["activity_cn"])
            completed = datetime.fromtimestamp(props["date_completed"] / 1000, timezone.utc)
            if key in geoms or records[key]["completed"] != completed.date().isoformat():
                raise ValueError("Duplicate activity or completion date mismatch")
            geom = shape(feature["geometry"])
            if not geom.is_valid:
                geom = sh.make_valid(geom, method="structure", keep_collapsed=False)
            if geom.is_empty or geom.geom_type not in {"Polygon", "MultiPolygon"}:
                raise ValueError(f"Unsupported geometry for activity {key}")
            geoms[key] = geom
    if len(records) != 1357 or geoms.keys() != records.keys():
        raise ValueError("Incomplete activity roster")
    return records, geoms


def match(base):
    import shapely as sh

    records, geoms = activities(base)
    keys = sorted(geoms)
    # Query the source index in its own CRS. Compute areas in CONUS Albers.
    sites = project([geoms[k] for k in keys], 4326, 4269)
    tree = sh.STRtree(sites)
    areas = sh.area(project(sites, 4269, 5070))
    targets = {k: {"area_m2": round(float(areas[i]), 2), "workunits": []}
               for i, k in enumerate(keys)}
    projects = {}
    path = base / WESM
    check(path, HASHES[WESM])
    db = sqlite3.connect(path.resolve().as_uri() + "?mode=ro&immutable=1", uri=True)
    try:
        db.execute("pragma cache_size=-32768")
        db.execute("pragma temp_store=memory")
        srs = db.execute("select srs_id from gpkg_geometry_columns where table_name='WESM'")
        if srs.fetchall() != [(4269,)]:
            raise ValueError("Unexpected WESM spatial reference")
        boxes = db.execute("select id,minx,miny,maxx,maxy from rtree_WESM_geometry order by id")
        for fid, *bbox in boxes:
            if not tree.query(sh.box(*bbox)).size:
                continue
            row = db.execute("""
                select workunit,collect_start,collect_end,ql,p_method,vert_crs,
                       lpc_pub_date,lpc_link,metadata_link
                from WESM where fid=?
            """, (fid,)).fetchone()
            name, start, end, quality, method, vertical, pub, link, metadata = row
            if not link or not pub or "lidar" not in (method or "").lower():
                continue
            blob = db.execute("select geometry from WESM where fid=?", (fid,)).fetchone()[0]
            outline = sh.from_wkb(wkb(blob))
            repaired = not outline.is_valid
            if repaired:
                outline = sh.make_valid(outline, method="structure", keep_collapsed=False)
            sh.prepare(outline)
            for i in sorted(tree.query(outline, predicate="intersects")):
                full = outline.covers(sites[i])
                if full:
                    fraction = 1.0
                else:
                    shared = sh.intersection(sites[i], outline)
                    if shared.area <= 0:
                        continue
                    fraction = project(shared, 4269, 5070).area / areas[i]
                    if not 0 < fraction <= 1.00001:
                        raise ValueError("Invalid intersection area")
                key = keys[i]
                targets[key]["workunits"].append({
                    "fid": fid, "fraction": round(min(1., float(fraction)), 9),
                    "full": full, "phase": phase(start, end, records[key]["completed"]),
                })
                projects[str(fid)] = dict(name=name, start=start, end=end, quality=quality,
                                          method=method, vertical=vertical, published=pub,
                                          link=link, metadata=metadata, repaired=repaired)
    finally:
        db.close()
    return dict(inputs=HASHES, projects=projects, activities=targets)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    opts = parser.parse_args()
    print(json.dumps(match(opts.base), allow_nan=False, separators=(",", ":"), sort_keys=True))
