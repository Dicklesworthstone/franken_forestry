"""Check the exact survey and aerial footprints and insets with the standard library."""
import argparse
from array import array
from collections import Counter
import json
from pathlib import Path
import re
import sys
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_audit_packets import raster
from atlas_verify import EVENTS, checked, index, require, sha
from atlas_verify_aerial import WINDOWS, ZONES

RELEASE = "9d92f938683f925438d43fbf17cac59bfb46e57e237568360760eabdbb91b3cd"
MASK_BITS = bytes(b & 5 for b in range(256))
LAYER = {"footprint": 1, "interior": 4}


def inventory(source):
    data = checked(source/"grid-membership.json", RELEASE)
    require((data["events"], data["windows"], data["zones"]) == (EVENTS, WINDOWS, ZONES)
            and data["aerial_epsg"] == 5070 and data["quarter_circle_segments"] == [16, 32]
            and data["max_vertex_distance_m"] <= .000023 and len(data["activities"]) == 1357,
            "Unexpected membership study")
    return data


def vector(archive, name, kind, size, columns=None):
    """Read at most size rows of a fixed-width NPY v1 array without a pickle loader."""
    require(kind in ("<i4", "<u2", "<f4", "|b1", "|u1") and (columns is None or columns == 5),
            "Unsupported survey format")
    stride = (columns or 1)*int(kind[-1])
    info = archive.getinfo(name+".npy")
    require(info.file_size <= 1024+size*stride, "Oversized survey vector")
    blob = archive.read(info)
    start = 10+int.from_bytes(blob[8:10], "little")
    require(blob[:8] == b"\x93NUMPY\x01\x00" and start % 16 == 0 and start <= 1024, "Wrong NPY version")
    header = blob[10:start].decode("ascii")
    cols = "" if columns is None else " "+str(columns)
    match = re.fullmatch(r"\{'descr': '([^']+)', 'fortran_order': False, 'shape': \(([0-9]+),"
                         +cols+r"\), \} *\n", header)
    data = blob[start:]
    require(match and match[1] == kind and int(match[2]) <= size
            and len(data) == int(match[2])*stride, "Wrong NPY header")
    return data


def survey_mask(path, key, win, pin):
    require(sha(path) == pin, f"Different survey at {key}")
    n = win["width"]*win["height"]
    with zipfile.ZipFile(path) as archive:
        meta = json.loads(vector(archive, "meta", "|u1", 1_000_000))
        require(meta["id"] == key and meta["window"] == win, "Wrong survey identity")
        address = array("i")
        require(address.itemsize == 4, "Need 32-bit integers")
        address.frombytes(vector(archive, "cell", "<i4", n))
        if sys.byteorder == "big":
            address.byteswap()
        inset = vector(archive, "core", "|b1", n)
    require(len(address) == len(inset) and not inset.translate(None, b"\x00\x01"), "Invalid survey inset")
    result = bytearray(n)
    previous = -1
    for cell, inside in zip(address, inset, strict=True):
        if not previous < cell < n:
            raise ValueError("Invalid survey cell")
        result[cell] = 5 if inside else 1
        previous = cell
    return result


def totals(entry, survey, interior, aerial, surface):
    require(survey == entry["survey"] and interior == entry["survey_interior"]
            and aerial == entry["aerial"] and surface == entry["surface_sha256"],
            "Unmatched 3 m grid denominator or source")
    for layer, bit in LAYER.items():
        suffix = "" if bit == 1 else "_interior"
        deltas = Counter(e["only"] for e in entry["edits"] if e["layer"] == layer)
        require(entry["survey"+suffix]-deltas["survey"] == entry["aerial"+suffix]-deltas["aerial"],
                "3 m membership difference does not reconcile")


def compare(a, b, win, entry):
    """Every difference must have the stated position, direction and layer."""
    require(len(a) == len(b) == win["width"]*win["height"], "Different window sizes")
    require(a.count(5) == entry["survey_interior"] and b.count(5) == entry["aerial_interior"]
            and a.count(1)+a.count(5) == entry["survey"] and b.count(1)+b.count(5) == entry["aerial"],
            "Different mask populations")
    remaining = bytearray(a)
    seen = set()
    for row in entry["edits"]:
        cell = row["cell"]
        require(type(cell) is int and 0 <= cell < len(a) and row["layer"] in LAYER
                and row["only"] in ("survey", "aerial"), "Invalid membership edit")
        bit = LAYER[row["layer"]]
        y, x = divmod(cell, win["width"])
        require(row["e"] == win["left"]+3*x+1.5 and row["n"] == win["top"]-3*y-1.5,
                "Incorrect edge coordinates")
        require((cell, bit) not in seen and (a[cell] ^ b[cell]) & bit
                and bool(a[cell] & bit) == (row["only"] == "survey"), "Wrong membership change")
        distances = row["survey_edge_m"], row["aerial_edge_m"]
        if bit == 1:
            require(row["factor"] == "projection" and all(0 < abs(d) <= .000023 for d in distances)
                    and (distances[0] > 0) == bool(a[cell] & 1) and (distances[1] > 0) == bool(b[cell] & 1),
                    "Wrong projected boundary")
        else:
            require(row["factor"] in ("arc", "projection", "interaction") and min(distances) > 0,
                    "Wrong inset diagnostic")
        remaining[cell] ^= bit
        seen.add((cell, bit))
    require(remaining == b, "Undocumented center mismatch")


def verify(base):
    source = base/"structure"
    data = inventory(source)
    windows = checked(source/"aerial/windows.json", WINDOWS)["activities"]
    zones = checked(source/"aerial/zones.json", ZONES)
    require(sha(source/"aerial/zones.bin") == zones["sha256"], "Different aerial zone bytes")
    blob = (source/"aerial/zones.bin").read_bytes()
    field = index(source/"field/structure.csv")
    require(field.keys() == data["activities"].keys() == windows.keys() == zones["entries"].keys(),
            "Different activity sets")
    counts, changed = Counter(), Counter()
    for i, (key, entry) in enumerate(sorted(data["activities"].items()), 1):
        win = windows[key]["window"]
        f, z = field[key], zones["entries"][key]
        totals(entry, int(f["centers"]), int(f["core_centers"]), z["counts"]["inside"], f["surfaces_sha256"])
        require(z["raster"]["sha256"] == entry["zone_sha256"], "Wrong aerial raster")
        a = survey_mask(source/"surfaces"/(key+".npz"), key, win, entry["surface_sha256"])
        b = raster(blob, z["raster"], len(a)).translate(MASK_BITS)
        compare(a, b, win, entry)
        counts["window_centers"] += len(a)
        for name in ("survey", "aerial", "survey_interior", "aerial_interior"):
            counts[name] += entry[name]
        changed.update((r["layer"], r["factor"], r["only"]) for r in entry["edits"])
        if i % 250 == 0 or i == len(field):
            print("Checked", i, "of", len(field), flush=True)
    require(all(count == data["totals"][name] for name, count in counts.items()), "Wrong grid totals")
    print(json.dumps(dict(counts), sort_keys=True))
    for label, n in sorted(changed.items()):
        print(*label, n)
    print("Every membership difference reconciled", RELEASE)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    verify(cli.parse_args().base)
