"""Compare every primary fieldRecord callback with its independent source files.

Uses standard Python without running the JavaScript, GIS tools or the writer.
The catalog pins the activity roster and packet digests. This additionally
checks the bytes in each of the 22 arrays, including masked values, against
the original survey, profile, satellite, membership and comparison releases.
"""
import argparse
import base64
from collections import Counter, defaultdict
from math import prod
from pathlib import Path
from struct import iter_unpack
import sys
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_audit_packets import LIMIT, digest, inflate
from atlas_verify import (EVENTS, FIELD, FOOTPRINTS, HEIGHT, ID, MEASUREMENTS, PIN, WIDTH, by_activity,
                          checked, count, index, memberships, products, read_cells, require, sha, table)
from atlas_verify_catalog import read
from atlas_verify_grids import vector
from atlas_verify_pairs import POINTS
from atlas_verify_structure import CATEGORIES, OUTPUTS, RELEASE, VARIANTS

CATALOG = "895f0831c9068f2145721ffd7398c6a516c13736fee8a52313fa315da9bcb3b0"
ROADS = {"treatment-ref": "85e57d5cdd33704726e973e96c6061c634c2b7c768d5dace2dbae64ca0cc7507",
         "treatment-access": "ebe3d869e312318f20ba300862c924dee055eae885089781a502329ca904eb73",
         "facilities": "3618667faf376307d8179e381a1fc114f9bb11e249675c429a942ab39c36d6fc"}
FINE = {"cell": "<i4", "first": "<i4", "over2": "<i4", "over5": "<i4", "p95": "<f4",
        "surface": "<f4", "core": "|u1", "dem": "<f4"}


def layout(n, samples, inside, nearby):
    total = inside+nearby
    fields = {k: (kind, [n, 5] if k == "surface" else [n]) for k, kind in FINE.items()}
    fields.update(native=("<i4", [total, 2]), annual=("|u1", [total, 41]),
                  interior=("|u1", [inside]), multiplicity=("<u2", [inside]))
    fields.update({k: (kind, [samples]) for k, kind in POINTS.items()})
    fields["screen"] = ("|u1", [inside, 6])
    return fields


def unpack(data, entry, expected):
    key = entry["id"]
    prefix = b'window.fieldRecord("'+key.encode()+b'","'
    require(len(data) == entry["bytes"] and digest(data) == entry["script_sha256"]
            and data.startswith(prefix) and data.endswith(b'");\n'), "Different activity script")
    packet = base64.b64decode(data[len(prefix):-4], validate=True)
    require(digest(packet) == entry["sha256"], "Different activity packet")
    raw = inflate(packet, LIMIT, 31)
    n = int.from_bytes(raw[:4], "little")
    require(0 < n <= len(raw)-4 and n % 4 == 0, "Invalid field header")
    meta = read(raw[4:4+n])
    require(meta["id"] == key and meta["version"] == 1 and meta["layout"].keys() == expected.keys(),
            "Wrong array list or identity")
    body = memoryview(raw)[4+n:]
    offset, arrays = 0, {}
    for name, (kind, dims) in expected.items():
        at = (offset+3)//4*4
        end = at + int(kind[-1])*prod(dims)
        require(meta["layout"][name] == [kind, at, dims] and end <= len(body)
                and not any(body[offset:at]), "Wrong layout for "+name)
        arrays[name] = body[at:end]
        offset = end
    require(offset == len(body), "Trailing field data")
    return meta, arrays


def survey(source, record, meta, arrays):
    key = record["activity_cn"]
    n, m = count(record, "centers"), count(record, "sampled_returns")
    for kind in ("surfaces", "terrain", "sections"):
        f = source/kind/(key+".npz")
        require(sha(f) == record[kind+"_sha256"], "Different "+kind)
        with zipfile.ZipFile(f) as z:
            info = read(vector(z, "meta", "|u1", 1_000_000))
            require(info["id"] == key, "Wrong survey activity")
            if kind == "surfaces":
                require(info["window"] == meta["window"] and info["clip_sha256"] == record["clip_sha256"],
                        "Different survey window or clip")
                for name, dtype in FINE.items():
                    if name == "dem":
                        continue
                    stored = vector(z, name, "|b1" if name == "core" else dtype, n, 5 if name == "surface" else None)
                    require(arrays[name] == stored, "Different survey array "+name)
            elif kind == "terrain":
                require(info["geotiff_sha256"] == record["geotiff_sha256"]
                        and vector(z, "dem", "<f4", n) == arrays["dem"], "Different elevation sample")
            else:
                require(info["clip_sha256"] == record["clip_sha256"]
                        and info["surface_sha256"] == record["surfaces_sha256"]
                        and read(vector(z, "profile", "|u1", 1_000_000)) == meta["profile"],
                        "Different section profile")
                for name, dtype in POINTS.items():
                    require(vector(z, name, dtype, m) == arrays[name], "Different return field "+name)


def native(meta, arrays, groups, codes, multiplicity, flags):
    win, inside = meta["window"], groups["footprint"]
    interior = set(groups["interior"])
    require(meta["ninside"] == len(inside) and tuple(meta["structure"]["flags"]) == CATEGORIES,
            "Different footprint count or flag ordering")
    require(arrays["interior"] == bytes(int(k in interior) for k in inside)
            and all(multiplicity[k] == n for k, (n,) in zip(inside, iter_unpack("<H", arrays["multiplicity"]),
                                                           strict=True)), "Different shared or inset pixels")
    points = inside+groups["neighbour"]
    for cell, (x, y) in zip(points, iter_unpack("<ii", arrays["native"]), strict=True):
        row, col = divmod(cell, WIDTH)
        require((y+win["row"], x+win["col"]) == (row, col), "Displaced native pixel")
    require(arrays["annual"] == b"".join(codes[k] for k in points), "Different class or mask")
    for j, (k, row) in enumerate(zip(inside, flags, strict=True)):
        require(k == count(row, "cell_id") and arrays["screen"][6*j:6*j+6]
                == bytes(CATEGORIES.index(row[m]) for m in VARIANTS), "Different structure screen")


def as_csv(obj):
    return {k: "" if v is None else str(v) for k, v in obj.items()}


def roads(key, event, geo, maps):
    require(geo["origin"] == maps["treatment-ref"][key]["reference"], "Wrong route origin")
    route = maps["treatment-access"].get(key)
    if route is None:
        require(geo["route"] is None and not event["registry_id"], "Unexpected destination")
        return
    site = event["registry_id"]
    state, x, y, industries, status = maps["facilities"][site]
    require(status == "Y" and "321113" in industries and state == event["state"] and site == route["registry_id"]
            and geo["route"] == dict(route, candidate=[x, y]), "Changed candidate or mapped road")


def verify(base):
    root = base/"structure"
    field, history, folder = root/"field", root/"history", root/"inspect"
    catalog = checked(folder/"catalog.json", CATALOG)
    records = index(field/"structure.csv")
    keys = sorted(records)
    require(len(keys) == 1357 and all(ID.fullmatch(k) for k in keys)
            and keys == [r["id"] for r in catalog["rows"]]
            and (catalog["grid"]["width"], catalog["grid"]["height"]) == (WIDTH, HEIGHT)
            and {k+".js" for k in keys} == {p.name for p in folder.glob("*.js") if not p.name.startswith("._")},
            "Different primary roster or grid")
    products(field, checked(field/"measurements.json", MEASUREMENTS), FIELD)
    products(field, checked(field/"structure-comparison.json", RELEASE), OUTPUTS)
    units = checked(root/"footprints-first.json", FOOTPRINTS)["projects"]
    manifest = checked(history/"manifest.json", PIN)
    for name in ("activities.csv", "cell-years.csv.gz", "membership.csv.gz"):
        require(sha(history/name) == manifest["products"][name]["sha256"], "Changed "+name)
    require(sha(base/"national/treatments.csv") == EVENTS and sha(root/"change.npz") == catalog["change_sha256"],
            "Unexpected events or annual source")
    events = index(base/"national/treatments.csv")
    prior = index(history/"activities.csv")
    maps = {k: checked(base/"national/results"/(k+".json"), v) for k, v in ROADS.items()}
    codes, counts = read_cells(history)
    groups = memberships(history, records, counts)
    contrasts, bins = defaultdict(list), defaultdict(list)
    for rows, name in ((contrasts, "structure-contrasts.csv"), (bins, "structure-bins.csv")):
        for row in table(field/name):
            rows[row["activity_cn"]].append(row)
    require(set(keys) == contrasts.keys() == prior.keys() == events.keys() and bins.keys() <= set(keys),
            "Different activity tables")
    marks = by_activity(field/"structure-membership.csv.gz", records)
    total = Counter()
    for entry, (key, record, flags) in zip(catalog["rows"], marks, strict=True):
        try:
            a, b = len(groups[key]["footprint"]), len(groups[key]["neighbour"])
            n, m = count(record, "centers"), count(record, "sampled_returns")
            expected = layout(n, m, a, b)
            meta, arrays = unpack((folder/(key+".js")).read_bytes(), entry, expected)
            require(meta["event"] == events[key] and as_csv(meta["summary"]) == record
                    and meta["chronology"] == prior[key] and meta["acquisition"] == units[record["work_unit"]]
                    and meta["change_sha256"] == catalog["change_sha256"], "Different header")
            study = meta["structure"]
            require([as_csv(v) for v in study["variants"]] == contrasts[key]
                    and [as_csv(v) for v in study["bins"]] == bins[key], "Different structural comparison")
            roads(key, events[key], meta["geo"], maps)
            native(meta, arrays, groups[key], codes, counts, flags)
            survey(root, record, meta, arrays)
            total.update(activities=1, arrays=len(arrays), centers=n, samples=m, footprint=a, neighbour=b,
                         annual=41*(a+b), flags=6*a, bins=len(bins[key]), routes=int(bool(meta["geo"]["route"])))
        except (ValueError, KeyError, OSError) as e:
            raise ValueError(f"Difference in {key}: {e}") from e
        if total["activities"] % 100 == 0:
            print("Checked", total["activities"], "through", key, flush=True)
    print("Primary fieldRecord arrays", dict(sorted(total.items())))
    print("Matched original measurement, section, comparison, route and annual files", CATALOG)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    verify(parser.parse_args().base)
