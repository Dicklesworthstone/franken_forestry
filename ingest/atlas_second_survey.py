"""Acquire and replay the other work unit for every two-survey polygon.

Read the primary archive without writing to it. Give the supplementary
study its own source inventory, point clips and surfaces. The same activity
ID may have different dates, return ordinals and coverage in the two studies.
"""
import argparse
from collections import defaultdict
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_verify import FOOTPRINTS, PLAN, checked, require
from lidar_capture import Source
from lidar_footprints import activities, project
from lidar_points import pack, process as clip
from lidar_sources import index, validate
from lidar_surfaces import process as measure, write
from lidar_tiles import PADDING_M, objects, source_name, traverse


class Supplement(Source):
    """Copy existing GETs with their original receipts. Fetch only the missing ones."""

    def __init__(self, root, primary, *, writable=False):
        require(Path(root).resolve() != primary.root, "Supplement must have its own archive")
        super().__init__(root, writable=writable)
        self.primary = primary
        self.retained = {r[0] for r in primary.db.execute("select key from objects")}
        self.added = 0

    def fetch(self, keys, *, workers=4):
        require(self.writable, "Offline mode")
        reuse, pending = [], []
        for key in dict.fromkeys(keys):
            if self.db.execute("select 1 from objects where key=?", (key,)).fetchone():
                continue
            (reuse if key in self.retained else pending).append(key)
        for start in range(0, len(reuse), 32):
            with self.db:
                for key in reuse[start:start+32]:
                    row = self.primary.db.execute(
                        "select key,url,retrieved,bytes,sha256,body from objects where key=?", (key,)).fetchone()
                    validate(*row)
                    self.db.execute("insert into objects values(?,?,?,?,?,?)", row)
                    self.added += 1
        if pending:
            print("Reused", len(reuse), "additional objects. Fetching", len(pending), flush=True)
            super().fetch(pending, workers=workers)


def alternate(units, primary):
    """Preserve the selection rule even when a coverage statistic is disappointing."""
    require(1 <= len(units) <= 2 and len({u["fid"] for u in units}) == len(units),
            "Unexpected work-unit count")
    ordered = sorted(units, key=lambda u: (-u["fraction"], u["fid"]))
    require(ordered[0] == {k: primary[k] for k in ("fid", "fraction", "phase", "full")},
            "Primary selection differs from the footprint rule")
    return ordered[1] if len(ordered) == 2 else None


def plan(feet, primary, geoms, source):
    require(feet["activities"].keys() == geoms.keys() == primary["targets"].keys()
            and primary["padding_m"] == PADDING_M, "Different first survey roster or margin")
    groups, targets = defaultdict(dict), {}
    for key, obs in feet["activities"].items():
        first = primary["targets"][key]
        other = alternate(obs["workunits"], first)
        if other is None:
            continue
        name = source_name(feet["projects"][str(other["fid"])])
        require(name != first["name"], "Second survey equals the first")
        targets[key] = dict(name=name, **other)
        boundary = project(geoms[key], 4326, 5070).buffer(PADDING_M)
        groups[name][key] = project(boundary, 5070, 3857)
    require(len(targets) == 42, "Unexpected two-unit population")
    if source.writable:
        source.fetch(name+"/ept-sources/manifest.json" for name in sorted(groups))
    projects = {name: traverse(source, name, groups[name]) for name in sorted(groups)}
    return dict(padding_m=PADDING_M, primary=PLAN, footprints=FOOTPRINTS, targets=targets, projects=projects)


def run(base, *, fetch=False, replay=False, index_only=False, capture_only=False, workers=2):
    root = base.resolve(strict=True)/"structure"
    out = root/"second-survey"
    if fetch:
        out.mkdir(exist_ok=True)
    require(out.resolve(strict=True).parent == root and not out.is_symlink(), "Unexpected survey destination")
    feet = checked(root/"footprints-first.json", FOOTPRINTS)
    primary = checked(root/"treatments-all.json", PLAN)
    _, geoms = activities(base)
    footprint, selection = out/"footprints-first.json", out/"selection.json"
    with Source(root) as first, Supplement(out, first, writable=fetch) as db:
        bundle = plan(feet, primary, geoms, db)
        expected, projects = index(bundle, feet, db)
        for name, p in projects.items():
            print(name, "work-unit records", sum(t["name"] == name for t in bundle["targets"].values()),
                  "tiles", p["selected_tiles"], "points", p["selected_points"])
        print("Other surveys", len(projects), "objects", len(expected), "originally present",
              len(db.retained & expected.keys()), "additional", len(expected.keys()-db.retained),
              "LAZ tiles", sum(p["selected_tiles"] for p in projects.values()),
              "uncut points", sum(p["selected_points"] for p in projects.values()), flush=True)
        if fetch:
            write(footprint, (root/"footprints-first.json").read_bytes())
            write(selection, pack(bundle))
        require(footprint.read_bytes() == (root/"footprints-first.json").read_bytes()
                and selection.read_bytes() == pack(bundle), "Different supplementary traversal")
        if index_only:
            return
        if fetch:
            db.fetch(objects(bundle), workers=workers)
        rows = {key: (url, t, n, pin) for key, url, t, n, pin in db.db.execute(
            "select key,url,retrieved,bytes,sha256 from objects")}
        require(rows.keys() == expected.keys(), "Supplementary source set incomplete or unplanned")
        for key in db.retained & rows.keys():
            receipt = first.db.execute("select url,retrieved,bytes,sha256 from objects where key=?",
                                       (key,)).fetchone()
            require(rows[key] == receipt, "Different reused receipt")
        print("Verified object inventory", len(rows), "bytes", sum(r[2] for r in rows.values()),
              "copied this pass", db.added, flush=True)
        if capture_only:
            return
    output = out/"surfaces"
    if replay:
        require({p.stem for p in output.glob("*.npz") if not p.name.startswith("._")} == bundle["targets"].keys(),
                "Missing or unplanned supplementary surfaces")
    with Source(out) as db:
        clip(out, bundle, geoms, db, workers, replay=replay)
    measure(base, selection, output, replay=replay)
    print("Second survey complete", len(bundle["targets"]), "replay", replay)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    mode = cli.add_mutually_exclusive_group()
    mode.add_argument("--fetch", action="store_true", help="Copy retained GETs and fetch missing public EPT objects")
    mode.add_argument("--replay", action="store_true", help="Compare all clip and surface bytes offline")
    stage = cli.add_mutually_exclusive_group()
    stage.add_argument("--index-only", action="store_true", help="Stop at the hierarchy and object counts")
    stage.add_argument("--capture-only", action="store_true", help="Stop at the source inventory")
    cli.add_argument("--workers", type=int, choices=range(1, 5), default=2)
    run(**vars(cli.parse_args()))
