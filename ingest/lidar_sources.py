"""Export public 3DEP provenance, additive EPT counts and clip offsets.

Replays the selected subtrees and all source hashes. Clip ordinals follow
the original per-activity sorted path order. A row with zero points still
participates in the clip digest. No database path is a source identifier.
"""
import argparse
from collections import Counter
from datetime import datetime
import json
from pathlib import Path

from atlas_capture import digest
from lidar_capture import KEY, ORIGIN, Source
from lidar_footprints import activities, check
from lidar_points import Clips, inverse, manifest, margins, pack, sha
from lidar_report import indexed
from lidar_surfaces import write
from lidar_tiles import FOOTPRINT_HASH, plan, source_name
from treatment_history_report import tabulate


def validate(key, url, retrieved, size, checksum, body):
    if (not KEY.fullmatch(key) or url != ORIGIN+key or not size or size != len(body)
            or sha(body) != checksum or datetime.fromisoformat(retrieved).tzinfo is None):
        raise ValueError(f"Unverifiable public object {key}")


def index(bundle, feet, source):
    expected, projects = {}, {}
    for name, part in bundle["projects"].items():
        work, = [u for u in feet["projects"].values() if source_name(u) == name]
        doc = source.get_json(name+"/ept.json")
        files = source.get_json(name+"/ept-sources/manifest.json")
        row = manifest(name, doc, files)
        flags = row["flag_false"]
        expected[name+"/ept.json"] = None
        expected[name+"/ept-sources/manifest.json"] = None
        for page in part["hierarchies"]:
            expected[f"{name}/ept-hierarchy/{page}.json"] = None
        points = 0
        for node, (n, hits) in part["tiles"].items():
            if not hits or sorted(set(hits)) != hits or n <= 0:
                raise ValueError(f"Unexpected point membership at {node}")
            expected[f"{name}/ept-data/{node}.laz"] = n
            points += n
        if points > doc["points"]:
            raise ValueError(f"Selected count exceeds project size in {name}")
        projects[name] = dict(survey=name, start=work["start"], end=work["end"],
                              published=work["published"], quality=work["quality"],
                              wesm_vertical=work["vertical"], ept_horizontal=doc["srs"]["horizontal"],
                              ept_vertical=doc["srs"].get("vertical"), source_files=row["file_count"],
                              marked_uninserted=flags, project_points=row["file_points"],
                              selected_pages=len(part["hierarchies"]), selected_tiles=len(part["tiles"]),
                              selected_points=points, work_unit_url=work["link"],
                              metadata_url=work["metadata"])
    return expected, projects


def objects(source, clips, expected):
    """Sequential SQLite scan and deterministic export independent of retrieval order."""
    nodes = dict((key, (n, sha256)) for key, n, sha256 in clips.db.execute("select path,count,sha from nodes"))
    rows = {}
    for item in source.db.execute("select key,url,retrieved,bytes,sha256,body from objects order by rowid"):
        key, url, retrieved, size, checksum, body = item
        validate(*item)
        if key not in expected or key in rows:
            raise ValueError(f"Unexpected or duplicate EPT object {key}")
        n = expected[key]
        if n is not None and nodes.pop(key, None) != (n, checksum):
            raise ValueError(f"Stored node not bound to source object {key}")
        rows[key] = (url, retrieved, size, checksum, n)
        if len(rows) % 25000 == 0:
            print("rehashed", len(rows), "of", len(expected), flush=True)
    if nodes or expected.keys() != rows.keys():
        raise ValueError("Incomplete EPT inventory or unplanned nodes")
    return rows


def object_rows(rows):
    for key in sorted(rows):
        url, timestamp, size, checksum, points = rows[key]
        yield dict(key=key, url=url, retrieved=timestamp, bytes=size, sha256=checksum,
                   uncut_points=points)


def clip_rows(data, frozen, area):
    """Return the inclusive start and exclusive end of every clip in this activity."""
    for key in sorted(frozen):
        start = 0
        receipts = []
        for path, fingerprint, count, checksum in data(key):
            if (area[key] != fingerprint or count < 0
                    or (count == 0 and checksum != sha(b""))):
                raise ValueError(f"Clip differs from its polygon {key}")
            receipts.append([path, count, checksum])
            yield dict(activity_cn=key, key=path, first_ordinal=start, end_exclusive=start+count,
                       points=count, sha256=checksum, area_sha256=fingerprint)
            start += count
        files, expected, n = frozen[key]
        if ([r[0] for r in receipts] != sorted(files) or sha(pack(receipts)) != expected
                or start != n):
            raise ValueError(f"Clip digest, range or membership changed for {key}")


def export(base, *, index_only=False):
    root = base/"structure"
    geo = root/"footprints-first.json"
    check(geo, FOOTPRINT_HASH)
    feet = json.loads(geo.read_bytes())
    path = root/"treatments-all.json"
    bundle = json.loads(path.read_bytes())
    with Source(root) as source:
        if pack(plan(base, geo, set(bundle["years"]), source)) != path.read_bytes():
            raise ValueError("Changed traversal")
        expected, projects = index(bundle, feet, source)
        selected = sum(r["selected_points"] for r in projects.values())
        print("projects", len(projects), "objects", len(expected), "LAZ files",
              sum(r["selected_tiles"] for r in projects.values()), "points", selected, flush=True)
        print("vertical CRS in EPT", sum(bool(r["ept_vertical"]) for r in projects.values()),
              "in WESM", Counter(r["wesm_vertical"] for r in projects.values()))
        print("publisher source rows with inserted false",
              {k: r["marked_uninserted"] for k, r in projects.items() if r["marked_uninserted"]})
        if index_only:
            return
        out = root/"field"
        records = indexed(out/"structure.csv")
        activities_by_path = inverse(bundle)
        if records.keys() != activities_by_path.keys():
            raise ValueError("Missing field observations")
        frozen = {k: (files, records[k]["clip_sha256"], int(records[k]["buffered_points"]))
                  for k, files in activities_by_path.items()}
        _, shapes = activities(base)
        _, areas = margins(shapes, frozen, bundle["padding_m"])
        with Clips(root) as clips:
            rows = objects(source, clips, expected)
            if (clips.db.execute("select count(*) from clips").fetchone()[0] !=
                    sum(len(files) for files in activities_by_path.values())):
                raise ValueError("Unplanned clips")

            def read_activity(key):
                return clips.db.execute("select path,area,count,sha from clips where id=? order by path",
                                        (key,))

            outputs = {"objects.csv.gz": tabulate(object_rows(rows), compressed=True),
                       "projects.csv": tabulate(projects.values()),
                       "clips.csv.gz": tabulate(clip_rows(read_activity, frozen, areas), compressed=True)}
    registry = dict(objects=len(rows), bytes=sum(r[2] for r in rows.values()), uncut_points=selected,
                    clips=sum(len(v) for v in activities_by_path.values()),
                    buffered_memberships=sum(x[2] for x in frozen.values()),
                    selection=digest(path), measurements=digest(out/"measurements.json"),
                    footprints=FOOTPRINT_HASH, products={
                        name: dict(bytes=len(data), sha256=sha(data)) for name, data in outputs.items()})
    print("inventory", {k: v for k, v in registry.items() if type(v) is int}, flush=True)
    outputs["acquisition.json"] = (json.dumps(registry, sort_keys=True, indent=2)+"\n").encode()
    for name, data in outputs.items():
        write(out/name, data)
        print(name, len(data), sha(data), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("--index-only", action="store_true", help="Check the plan without publishing")
    opts = parser.parse_args()
    export(opts.base, index_only=opts.index_only)
