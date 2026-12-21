"""Bounded, lossless activity packages for the file:// field explorer.

Only one activity is decoded at a time. The catalog pins the compressed
bytes. The package names its surface, clip and survey and preserves both
the satellite mask values and the full profile counts.
"""
import argparse
import base64
import csv
import gzip
import hashlib
import io
import json
from pathlib import Path
import re
import struct

import numpy as np
from pyproj import Transformer
import shapely as sh

from atlas_capture import digest
from atlas_structure import FLAGS, METHODS, activity, csv_bytes
from lidar_footprints import activities, check, project
from lidar_points import pack, sha
from lidar_report import Inventory, native_rows, polygons
from lidar_surfaces import write
from treatment_history_report import memberships

LINKS = {
    "treatment-access": "ebe3d869e312318f20ba300862c924dee055eae885089781a502329ca904eb73",
    "treatment-ref": "85e57d5cdd33704726e973e96c6061c634c2b7c768d5dace2dbae64ca0cc7507",
    "facilities": "3618667faf376307d8179e381a1fc114f9bb11e249675c429a942ab39c36d6fc",
}
KEY = re.compile(r"(?:AC)?[0-9]{1,24}")
TYPES = {"<i4", "<u2", "<f4", "|u1"}
VERSION = 1
MAX_BYTES = 80 * 1024 * 1024


def encode(meta, layers):
    """Frame JSON and typed little-endian arrays at four-byte offsets."""
    parts, layout = bytearray(), {}
    if set(meta).intersection(("layout", "version")) or not KEY.fullmatch(meta["id"]):
        raise ValueError("Ambiguous package header")
    for name, array in layers.items():
        if (not re.fullmatch("[a-z][a-z0-9_]*", name) or array.dtype.str not in TYPES
                or not array.ndim):
            raise ValueError(f"Invalid field array {name}")
        parts.extend(b"\0"*((-len(parts)) % 4))
        layout[name] = [array.dtype.str, len(parts), list(array.shape)]
        parts.extend(array.tobytes("C"))
    header = pack(dict(meta, version=VERSION, layout=layout))
    header += b" "*((-len(header)) % 4)
    frame = struct.pack("<I", len(header)) + header + bytes(parts)
    if len(frame) > MAX_BYTES:
        raise ValueError("Oversized activity")
    return gzip.compress(frame, compresslevel=4, mtime=0)


def decode(packet):
    """Read back the exact wire bytes including missing-value bit patterns."""
    data = gzip.decompress(packet)
    n, = struct.unpack_from("<I", data)
    if len(data) > MAX_BYTES or n % 4 or n+4 > len(data):
        raise ValueError("Invalid length")
    meta = json.loads(data[4:4+n])
    if meta.pop("version") != VERSION or not KEY.fullmatch(meta["id"]):
        raise ValueError("Unknown activity package")
    arrays = {}
    spans = []
    for name, (kind, offset, shape) in meta.pop("layout").items():
        if (not re.fullmatch("[a-z][a-z0-9_]*", name) or kind not in TYPES
                or type(offset) is not int or offset < 0 or offset % 4
                or not shape or any(type(d) is not int or d < 0 for d in shape)):
            raise ValueError("Invalid field type, shape or offset")
        a = np.ndarray(shape, dtype=kind, buffer=data, offset=n+4+offset)
        spans.append((offset, a.nbytes))
        arrays[name] = a
    end = 0
    for start, size in sorted(spans):
        if start != end + (-end) % 4:
            raise ValueError("Missing or overlapping data")
        end = start+size
    if n+4+end != len(data):
        raise ValueError("Unaccounted bytes")
    return meta, arrays


def encoded_script(key, packet):
    if not KEY.fullmatch(key):
        raise ValueError("Invalid activity ID")
    return b'window.fieldRecord("'+key.encode()+b'","'+base64.b64encode(packet)+b'");\n'


def rings(geom, win):
    """Actual projected footprint, retaining inner rings and multipart areas."""
    rings = []
    for part in sh.get_parts(geom):
        for ring in (part.exterior, *part.interiors):
            xy = np.asarray(ring.coords)[:, :2]
            local = (xy-[win["left"], win["top"]])*[1., -1.]
            rings.append(local.round(3).tolist())
    return rings


def local_cells(ids, win, columns):
    rows, cols = divmod(ids.astype(np.int64), columns)
    relative = np.column_stack([cols-win["col"], rows-win["row"]])
    if np.any(np.abs(relative) > np.iinfo(np.int32).max):
        raise ValueError("Locations outside encodable range")
    return relative.astype("<i4")


def array_data(inv, data):
    k = data["key"]
    loc, i = inv.loc, inv.index[k]
    inside, _, _, ring = memberships(loc, i)
    first, last = loc["offsets"][i:i+2]
    native = np.concatenate([inside, ring])
    cells = local_cells(loc["cells"][native], data["m"]["window"], inv.grid["width"])
    overlaps = loc["multiplicity"][inside]
    if (np.any(overlaps <= 0) or np.any(overlaps > 65535) or
            not np.array_equal(data["matrix"], inv.values[inside])):
        raise ValueError("Annual footprint membership changed")
    a = data["a"]
    arrays = {f: a[f] for f in ("cell", "first", "over2", "over5", "p95", "surface")}
    arrays.update(core=a["core"].astype("u1"), dem=data["values"]["usgs_m"],
                  native=cells, annual=inv.values[native], interior=loc["core"][first:last].astype("u1"),
                  multiplicity=overlaps.astype("<u2"), **data["points"])
    return arrays


def road(key, links, event):
    ref = links["treatment-ref"][key]
    if any(ref[f] != event[f] for f in ("state", "district", "activity", "completed")):
        raise ValueError("Different activity in route source")
    route = links["treatment-access"].get(key)
    out = dict(origin=ref["reference"], route=None)
    if not route:
        if any(event[field] for field in ("network_km", "registry_id", "mill_gap_km", "origin_gap_km")):
            raise ValueError("Missing route geometry")
        return out
    site = event["registry_id"]
    state, x, y, industries, flag = links["facilities"][site]
    if (flag != "Y" or "321113" not in industries or state != ref["state"] or route["registry_id"] != site
            or any(abs(float(route[f])-float(event[f])) > .00051 for f in
                   ("network_km", "mill_gap_km", "origin_gap_km"))):
        raise ValueError("Different route or destination")
    out["route"] = dict(route, candidate=[x, y])
    return out


def structure_study(inv, record, summary):
    """Evaluate on the same published six-decimal means, in original cell order."""
    def rows(items):
        return csv.DictReader(io.StringIO(csv_bytes(items).decode()))

    inside = record["inside"]
    ids = inv.loc["cells"][inside].tolist()
    _, core, single, _ = memberships(inv.loc, inv.index[record["key"]])
    groups = dict(footprint=ids, interior=inv.loc["cells"][core].tolist(),
                  unshared=inv.loc["cells"][single].tolist())
    series = dict(zip(ids, map(bytes, record["matrix"]), strict=True))
    tests, dispositions, bins = activity(next(rows([summary])), rows(native_rows(record, inv.grid["width"])),
                                         series, groups)
    marks = list(dispositions)
    if ids != [r["cell_id"] for r in marks]:
        raise ValueError("Misaligned cell labels")
    codes = np.array([[FLAGS.index(r[v]) for v in METHODS] for r in marks], dtype="u1").reshape(len(ids), 6)
    return dict(flags=list(FLAGS), variants=tests, bins=bins), codes, marks


class Builder:
    def __init__(self, base):
        self.inv = Inventory(base)
        events, geoms = activities(base)
        if events != self.inv.events:
            raise ValueError("Changed activity table")
        self.geoms = geoms
        self.links = {}
        for name, expected in LINKS.items():
            src = base/"national"/"results"/(name+".json")
            check(src, expected)
            self.links[name] = json.loads(src.read_bytes())
        if (self.links["treatment-ref"].keys() != events.keys()
                or not self.links["treatment-access"].keys() <= events.keys()):
            raise ValueError("Unknown routes")
        self.roads = {k: road(k, self.links, r) for k, r in events.items()}
        self.tr = Transformer.from_crs(4326, self.inv.grid["crs"], always_xy=True)
        self.expanded = digest(self.inv.root/"change.npz")

    def build(self, key, receipts=None):
        record = self.inv.bundle(key)
        win = record["m"]["window"]
        shape = project(self.geoms[key], 4326, self.inv.grid["crs"])
        meta = dict(id=key, window=win, rings=rings(shape, win), geo=self.roads[key],
                    event=record["event"], summary=polygons(record), profile=record["profile"],
                    acquisition=record["survey"], chronology=record["history"],
                    change_sha256=self.expanded, ninside=len(record["inside"]))
        arrays = array_data(self.inv, record)
        meta["structure"], arrays["screen"], marks = structure_study(self.inv, record, meta["summary"])
        if receipts is not None:
            for name, rows in (("structure-contrasts.csv", meta["structure"]["variants"]),
                               ("structure-bins.csv", meta["structure"]["bins"]),
                               ("structure-membership.csv.gz", marks)):
                if rows:
                    data = csv_bytes(rows)
                    if name not in receipts:
                        receipts[name] = hashlib.sha256(data)
                    else:
                        receipts[name].update(data.split(b"\n", 1)[1])
        packet = encode(meta, arrays)
        parsed, unpacked = decode(packet)
        if (parsed != meta or arrays.keys() != unpacked.keys() or any(
                a.dtype != unpacked[n].dtype or a.shape != unpacked[n].shape
                or a.tobytes() != unpacked[n].tobytes() for n, a in arrays.items())):
            raise ValueError(f"Non-reversible activity package {key}")
        return meta, encoded_script(key, packet), sha(packet)

    def row(self, key, meta, data, checksum):
        x, y = self.tr.transform(*self.roads[key]["origin"], errcheck=True)
        r, h = meta["summary"], meta["chronology"]
        observed = int(h["footprint_completed_observed"] or 0)
        removed = h["footprint_completed_removal"]
        if not observed and removed not in (None, "", 0, "0"):
            raise ValueError(f"Removal without observed centers for {key}")
        return dict(id=key, x=round(x), y=round(y), state=r["state"], district=r["district"],
                    activity=r["activity"], completed=r["completed"], survey=r["survey"],
                    phase=r["phase"], coverage=r["structure_pct"], full=r["full_footprint"],
                    acres=float(r["reported_acres"]), height=r["median_cell_p95_m"],
                    removal=int(removed) if observed else None, observed=observed,
                    nearby=int(h["neighbour_cells"]), shared=int(h["shared_cells"]),
                    routed=bool(meta["geo"]["route"]), samples=r["sampled_returns"],
                    returns=r["normalized_returns"], centers=r["centers"], supported=r["supported"],
                    comparison=meta["structure"]["variants"][0]["reason"],
                    survey_position=meta["structure"]["variants"][0]["survey_position"],
                    script_sha256=sha(data), sha256=checksum, bytes=len(data))

    def publish(self, folder, keys, replay=False):
        folder.mkdir(exist_ok=True)
        if list(keys) != sorted(set(keys)):
            raise ValueError("Invalid activity order")
        receipts = {}
        rows = []
        for i, key in enumerate(keys):
            path = folder/(key+".js")
            meta, data, checksum = self.build(key, receipts)
            if replay and not path.is_file():
                raise ValueError(f"Missing activity package {key}")
            write(path, data)
            rows.append(self.row(key, meta, data, checksum))
            if i % 50 == 49 or i+1 == len(keys):
                print("reconciled", i+1, "of", len(keys), "through", key, flush=True)
        study = {k: v.hexdigest() for k, v in receipts.items()}
        if folder.resolve() == (self.inv.root/"inspect").resolve():
            if set(study) != {"structure-contrasts.csv", "structure-bins.csv", "structure-membership.csv.gz"}:
                raise ValueError("Missing comparison evidence")
            for name, expected in study.items():
                path = self.inv.root/"field"/name
                opener = gzip.open if name.endswith(".gz") else open
                with opener(path, "rb") as stream:
                    if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
                        raise ValueError(f"Display and comparison table differ for {name}")
        catalog = pack(dict(version=VERSION, change_sha256=self.expanded, study_sha256=study,
                            grid=self.inv.grid, rows=rows))
        index = folder/"catalog.json"
        if replay and not index.is_file():
            raise ValueError("Missing catalog")
        write(index, catalog)
        print("catalog", len(rows), "scripts", sum(r["bytes"] for r in rows), "bytes",
              "catalog SHA-256", sha(catalog))
        return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("--sample", type=Path, help="Isolate a test selection under the data disk tmp")
    parser.add_argument("--ids", nargs="+")
    parser.add_argument("--replay", action="store_true")
    args = parser.parse_args()
    builder = Builder(args.base)
    if args.sample is not None:
        if (not args.ids or args.sample.resolve().parent != (args.base/"tmp").resolve()
                or len(args.ids) != len(set(args.ids))):
            raise ValueError("Test output needs unique IDs and an isolated directory")
        builder.publish(args.sample, sorted(args.ids), args.replay)
    else:
        if args.ids is not None:
            raise ValueError("Partial data cannot replace the current catalog")
        builder.publish(builder.inv.root/"inspect", builder.inv.keys, args.replay)
