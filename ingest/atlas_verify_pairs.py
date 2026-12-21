"""Verify supplementary work units against both original grids using standard Python.

Read the stored survey arrays, browser packets and CSV independently. This
checks archived measurements and provenance. Re-extracting returns and
fitting ground planes requires the separate GIS replay.
"""
import argparse
from array import array
import base64
from collections import Counter
from datetime import date
from hashlib import sha256
import json
import math
from pathlib import Path
from statistics import fmean, median, quantiles
import sys
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_audit_packets import digest, inflate, LIMIT
from atlas_verify import (FOOTPRINTS, PLAN, by_activity, checked, count, equal, index, products,
                          require, sha, verify_sources)
from atlas_verify_grids import vector
from atlas_verify_history import match

FILES = {"surveys.csv", "comparisons.csv", "centers.csv.gz", "projects.csv", "clips.csv.gz", "objects.csv.gz"}
RELEASE = "427cb2c3dff94c70d505421eb7f7fe55c23a7f36246662d64275c0b788615a9e"
SAMPLES = "d0ca6b843cdedb87daf9bbfa12938dc49bfc9541cb7694b24bcc1cec3976f705"
SELECTION = "3b509c61b727f8aac162f51aa6157a4f467e2b37e7606a7bb5fb40c06e73cf6a"
MEASUREMENTS = "d5626dc198d84db0376e8eca84f5fdeb49720c90784f34ea74fb6e508ecb1695"
FIELDS = {"cell": "<i4", "core": "|u1", "ground": "<f4", "first": "<i4", "p95": "<f4", "over5": "<i4"}
POINTS = {"ordinal": "<i4", "x_cm": "<i4", "y_cm": "<i4", "z_cm": "<i4", "height_mm": "<i4",
          "cls": "|u1", "ret": "|u1", "nret": "|u1", "strip": "<u2"}


def survey(path, key, target, pin, n):
    require(sha(path) == pin, f"Different survey files at {key}")
    with zipfile.ZipFile(path) as src:
        meta = json.loads(vector(src, "meta", "|u1", 1_000_000))
        require(meta["id"] == key and meta["target"] == target and meta["summary"]["centers"] == n,
                "Incorrect survey identity")
        raw = {}
        for name, kind in FIELDS.items():
            if name == "ground":
                planes = vector(src, "surface", "<f4", n, 5)
                ground = bytearray(len(planes)//5)
                for j in range(4):
                    ground[j::4] = planes[j::20]
                raw[name] = bytes(ground)
            else:
                raw[name] = vector(src, name, "|b1" if name == "core" else kind, n)
            require(len(raw[name]) == n*int(kind[-1]), "Different cell counts")
    require(not raw["core"].translate(None, b"\0\1"), "Incorrect inset flag")
    return meta, raw


def view(path, key, entry, *, sample=False):
    data = path.read_bytes()
    method, fields = (b"secondPoints", POINTS) if sample else (b"secondRecord", FIELDS)
    left, right = b'window.'+method+b'("'+key.encode()+b'","', b'");\n'
    require(len(data) == entry["bytes"] and digest(data) == entry["sha256"]
            and data.startswith(left) and data.endswith(right), f"Different view at {key}")
    payload = base64.b64decode(data[len(left):-len(right)], validate=True)
    require(digest(payload) == entry["packet_sha256"], "Different compressed input")
    raw = inflate(payload, LIMIT, 31)
    size = int.from_bytes(raw[:4], "little")
    require(0 < size <= len(raw)-4 and size % 4 == 0, "Different packet header")
    meta = json.loads(raw[4:4+size])
    require(meta["version"] == 1 and meta["id"] == key and meta["layout"].keys() == fields.keys(),
            "Incorrect survey packet")
    if sample:
        n = meta["profile"]["sampled"]
        require(type(n) is int and type(entry["eligible"]) is int and n >= 0
                and meta["profile"]["eligible"] == entry["eligible"]
                and n == entry["sampled"] == min(120000, entry["eligible"]), "Wrong point denominator")
    else:
        require(meta["record"]["activity_cn"] == key and meta["minimum"] == 100, "Incorrect activity")
        n = meta["record"]["centers"]
    values, offset, start = {}, 0, 4+size
    for name, kind in fields.items():
        at = (offset+3)//4*4
        require(meta["layout"][name] == [kind, at, [n]]
                and not any(raw[start+offset:start+at]), "Unexpected array layout")
        offset = at+n*int(kind[-1])
        values[name] = raw[start+at:start+offset]
    require(start+offset == len(raw), "Incorrect packet length")
    return meta, values


def sampled(out, surveys, pin):
    """Bind both browser callbacks to the same second return set without loading pickle or running JS."""
    manifest = checked(out/"samples.json", pin)
    products(out, manifest, {"height-profiles.csv"})
    entries = manifest["views"]
    require(manifest["surveys"] == RELEASE and entries.keys() == surveys.keys() and {k+".js" for k in entries}
            == {f.name for f in (out/"samples").glob("*.js") if not f.name.startswith("._")}, "Different point views")
    chain = sha256()
    for key, r, rows in by_activity(out/"height-profiles.csv", surveys):
        entry = entries[key]
        section = out/"sections"/(key+".npz")
        require(sha(section) == entry["section_sha256"], "Different second point file")
        meta, arrays = view(out/"samples"/(key+".js"), key, entry, sample=True)
        p = meta["profile"]
        require(meta["work_unit"] == count(r, "second") and meta["survey"] == r["second_name"]
                and meta["start"] == r["second_start"] and meta["end"] == r["second_end"]
                and meta["clip"] == r["clip_sha256"] and meta["surface"] == r["second_sha256"]
                and meta["section"] == entry["section_sha256"], "Wrong sample origin")
        with zipfile.ZipFile(section) as src:
            info = json.loads(vector(src, "meta", "|u1", 1_000_000))
            require(info["id"] == key and info["surface_sha256"] == r["second_sha256"]
                    and info["clip_sha256"] == r["clip_sha256"] and
                    json.loads(vector(src, "profile", "|u1", 1_000_000)) == p, "Different second profile")
            for name, kind in POINTS.items():
                require(vector(src, name, kind, p["sampled"]) == arrays[name], "Changed point "+name)
        require(p["classes"] == [1, 2, 3, 4, 5] and p["upper_after_low_m"] == [2, 5, 10, 15, 20, 25, 30, 40, 60]
                and p["method"] == "ordered-3m-midpoints-1" and p["eligible"] == entry["eligible"] ==
                sum(map(sum, p["by_class"])) and sum(p["first"]) == count(r, "first_normalized"),
                "Different histogram counts")
        for i, row in zip(range(11), rows, strict=True):
            classes = {"class_"+str(c): h[i] for c, h in zip(p["classes"], p["by_class"], strict=True)}
            equal(row, order=i, all_returns=sum(classes.values()), first_returns=p["first"][i], **classes)
        chain.update((" ".join((key, meta["clip"], meta["surface"], meta["section"]))+"\n").encode("ascii"))
    require(chain.hexdigest() == manifest["ordered_sha256"], "Different ordered section inventory")
    return entries


def unpack(raw):
    for key in FIELDS:
        blob = raw[key]
        if key == "core":
            yield blob
        else:
            x = array(FIELDS[key][1])
            require(x.itemsize == 4, "Need 32-bit floats and integers")
            x.frombytes(blob)
            if sys.byteorder != "little":
                x.byteswap()
            yield x


def cells(data):
    last = -1
    for cell, core, g, n, h, high in zip(*unpack(data), strict=True):
        require(cell > last and 0 <= high <= n and not math.isinf(g) and not math.isinf(h), "Invalid center")
        last = cell
        ground = g if math.isfinite(g) else None
        ok = ground is not None and n > 0
        require(math.isfinite(h) == ok and (ok or not high), "Measurement outside usable cells")
        yield cell, bool(core), ground, n, h if ok else None, high if ok else None


def state(a, b):
    return ("neither", "second_only", "primary_only", "both")[2*int(a is not None)+int(b is not None)]


def differences(values):
    if len(values) < 100:
        return dict(mean=None, mae=None, median_abs=None, p95_abs=None)
    errors = [abs(v) for v in values]
    return dict(mean=fmean(values), mae=fmean(errors), median_abs=median(errors),
                p95_abs=quantiles(errors, n=20, method="inclusive")[-1])


class Region:
    def __init__(self):
        self.counts = Counter({"centers": 0})
        for k in ("ground", "structure"):
            for where in ("neither", "primary_only", "second_only", "both"):
                self.counts[k+"_"+where] = 0
        self.delta = {"ground_m": [], "p95_m": [], "cover5_pp": []}

    def add(self, a, b):
        _, _, ga, na, ha, ca = a
        _, _, gb, nb, hb, cb = b
        self.counts["centers"] += 1
        self.counts["ground_"+state(ga, gb)] += 1
        self.counts["structure_"+state(ha, hb)] += 1
        if ga is not None and gb is not None:
            self.delta["ground_m"].append(gb-ga)
        if ha is not None and hb is not None:
            self.delta["p95_m"].append(hb-ha)
            self.delta["cover5_pp"].append(100*(cb*na-ca*nb)/(na*nb))

    def check(self, csv, key, zone):
        equal(csv, activity_cn=key, zone=zone, **self.counts)
        for name, values in self.delta.items():
            for suffix, expected in differences(values).items():
                match(csv, name+"_"+suffix, expected)


def check_csv(row, values):
    require(row.keys() == values.keys(), "Different table columns")
    equal(row, **values)


def verify_activity(root, out, key, record, csvs, cells_csv, entry, first, second, field, feet):
    n = count(record, "centers")
    a, x = survey(root/"surfaces"/(key+".npz"), key, first, field["surfaces_sha256"], n)
    b, y = survey(out/"surfaces"/(key+".npz"), key, second, record["second_sha256"], n)
    packet, z = view(out/"views"/(key+".js"), key, entry)
    win = a["window"]
    require(win == b["window"] == packet["window"] and x["cell"] == y["cell"] and x["core"] == y["core"]
            and y == z, "Different paired cell positions or values")
    check_csv(record, packet["record"])
    source = b["summary"]
    equal(record, completed=field["completed"], primary_sha256=field["surfaces_sha256"],
          tile_memberships=b["nodes"], clip_sha256=b["clip_sha256"],
          **{k: source[k] for k in ("terrain", "supported", "buffered_points", "first_screened",
                                    "first_normalized", "observed_returns", "validation_bins",
                                    "predicted_bins", "mae_m")})
    choices = sorted(feet["activities"][key]["workunits"], key=lambda u: (-u["fraction"], u["fid"]))
    for label, target, choice in zip(("primary", "second"), (first, second), choices, strict=True):
        unit = feet["projects"][str(choice["fid"])]
        start, end, completed = map(date.fromisoformat, (unit["start"], unit["end"], record["completed"]))
        phase = "before" if end < completed else "after" if start > completed else "overlap"
        require(start <= end and str(unit["vertical"]) == "5703" and choice["phase"] == phase and
                dict(choice, name=target["name"]) == target, "Unexpected work unit or phase")
        equal(record, **{label: choice["fid"], label+"_start": unit["start"], label+"_end": unit["end"],
                         label+"_phase": phase, label+"_fraction": choice["fraction"], label+"_name": target["name"]})
    equal(record, second_quality=feet["projects"][str(second["fid"])]["quality"])
    regions = {"footprint": Region(), "interior": Region()}
    first_count = valid_count = 0
    for p, q, row in zip(cells(x), cells(y), cells_csv, strict=True):
        cell, core = p[:2]
        i, j = divmod(cell, win["width"])
        require(i < win["height"], "Center beyond window")
        equal(row, activity_cn=key, cell=cell, easting_m=win["left"]+3*j+1.5, northing_m=win["top"]-3*i-1.5,
              interior=core, primary_ground_m=p[2], primary_first=p[3], primary_p95_m=p[4], primary_over5=p[5],
              second_ground_m=q[2], second_first=q[3], second_p95_m=q[4], second_over5=q[5])
        first_count += q[3]
        if q[4] is not None:
            valid_count += q[3]
        regions["footprint"].add(p, q)
        if core:
            regions["interior"].add(p, q)
    equal(record, first_screened=first_count, first_normalized=valid_count)
    for (zone, reg), row, info in zip(regions.items(), csvs, packet["comparisons"], strict=True):
        reg.check(row, key, zone)
        check_csv(row, info)
        prefix = "" if zone == "footprint" else "core_"
        secondary = source if zone == "footprint" else source["core"]
        for name, col in (("ground", "terrain"), ("structure", "supported")):
            common = reg.counts[name+"_both"]
            require(common+reg.counts[name+"_primary_only"] == count(field, prefix+col)
                    and common+reg.counts[name+"_second_only"] == secondary[col], "Different support count")
    return regions["footprint"].counts


def inventory(root, pin):
    out = root/"second-survey"
    data = checked(out/"manifest.json", pin)
    require((data["primary"], data["footprints"], data["selection"], data["measurements"]) ==
            (PLAN, FOOTPRINTS, SELECTION, MEASUREMENTS) and data["minimum"] == 100 and data["activities"] == 42,
            "Unexpected supplementary inventory")
    products(out, data, FILES)
    require(sha(out/"selection.json") == SELECTION, "Wrong supplementary selection")
    names = {f.name for f in (out/"views").glob("*.js") if not f.name.startswith("._")}
    require(names == {k+".js" for k in data["views"]}, "Missing or stale survey views")
    return data


def verify(base, pin):
    root = base/"structure"
    out = root/"second-survey"
    data = inventory(root, pin)
    first = checked(root/"treatments-all.json", PLAN)["targets"]
    plan = checked(out/"selection.json", SELECTION)
    feet = checked(root/"footprints-first.json", FOOTPRINTS)
    cohort = {k for k, r in feet["activities"].items() if len(r["workunits"]) == 2}
    original = checked(root/"field/measurements.json", MEASUREMENTS)
    require(sha(root/"field/structure.csv") == original["products"]["structure.csv"]["sha256"], "Different primary")
    fields = index(root/"field/structure.csv")
    surveys = index(out/"surveys.csv")
    require(len(cohort) == 42 and cohort == surveys.keys() == plan["targets"].keys() == data["views"].keys(),
            "Different two-unit population")
    verify_sources(out, surveys, plan, data)
    packets = sampled(out, surveys, SAMPLES)
    print("Point views", len(packets), "samples", sum(v["sampled"] for v in packets.values()),
          "eligible", sum(v["eligible"] for v in packets.values()), SAMPLES, flush=True)
    contrasts = by_activity(out/"comparisons.csv", surveys)
    rows = by_activity(out/"centers.csv.gz", surveys)
    totals = Counter()
    for (key, r, tests), (other, _, raw) in zip(contrasts, rows, strict=True):
        require(key == other, "Unmatched tables")
        counts = verify_activity(root, out, key, r, tests, raw, data["views"][key],
                                 first[key], plan["targets"][key], fields[key], feet)
        totals.update(counts)
        totals["activities"] += 1
        totals["gain"] += counts["structure_second_only"] > 0
        if totals["activities"] % 10 == 0:
            print("Checked", totals["activities"], "centers", totals["centers"], flush=True)
    print("Two-unit activities", json.dumps(totals, sort_keys=True))
    print("Matched surfaces, counts, dates, CSV and browser measurements", pin)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--sha256", default=RELEASE)
    opts = cli.parse_args()
    verify(opts.base, opts.sha256)
