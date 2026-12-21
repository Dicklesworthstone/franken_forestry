"""Verify imagery, date order, paired samples and equal-activity summaries offline.

Uses Python's standard library. Default checks index packets and tables.
--files checks every image script, its digest and packed bytes. --pixels also
reassembles decoded bands and masks, computes the image means, and repeats
the six 3 m comparisons directly from the display files. A sample explicitly
excludes the complete inventory test and comparison to the TIFF checksums.
--alignment checks the separately recorded three-metre displacement test,
including all five lookups from display data when combined with --pixels.
"""
import argparse
from collections import Counter, defaultdict
from datetime import date
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import atlas_audit_alignment as alignment_test
from atlas_audit_comparisons import VIEWS, check, contrast, pairs, recount, spatial_counts, summaries
from atlas_audit_packets import bands, bits, check_blocks, describe, digest, literal, observations, packet, raster
from atlas_verify import DIGEST, EVENTS, checked, index, require, sha, table


WINDOWS = "2d19ad99b69ab5ab23cea4cf308bd3b6c68945d04ca5801a223df8d27ffdecb6"
CALENDAR = "5c401aa347036ac803bcb82e06199d5457eb467ce0c7fc11a5e91eb40985ce93"
ZONES = "43d471b874fefffe6793fbef9062854f050d1aa6cd46175f4113d5b7bb852eaf"
CAMPAIGNS = {"LA": (2010, 2013, 2015, 2017, 2019, 2021, 2023, 2025),
             "TX": (2010, 2012, 2014, 2016, 2018, 2020, 2022, 2024)}


def verify_file(path, info, *, read=False):
    require(0 < info["bytes"] == path.stat().st_size, f"Changed length {path.name}")
    body = path.read_bytes() if read else None
    require((digest(body) if read else sha(path)) == info["sha256"], f"Changed bytes {path.name}")
    return body


def indexed(rows, field):
    data = defaultdict(dict)
    for row in rows:
        sub = data[row["activity_cn"]]
        require(row[field] not in sub, "Ambiguous record")
        sub[row[field]] = row
    return data


def calendar(record, plan, dates, catalog, event):
    require(event["state"] == plan["state"] and event["completed"] == record["completed"], "Wrong event")
    years = CAMPAIGNS[event["state"]]
    feeds = [str(y) if y < 2024 else "current" for y in years]
    require(set(feeds) == dates.keys() == record["campaigns"].keys() == plan["flights"].keys(), "Bad dates")
    schedule = {}
    for f, y in zip(feeds, years, strict=True):
        day = record["campaigns"][f]
        hist = day["counts"]
        group = catalog[day["item"]]
        require(group["year"] == y and day["item"] == f+"/"+event["state"], "Wrong campaign")
        require(set(hist) <= set(group["dates"]) and sum(hist.values()) == record["pixels"], "Date gap")
        completed = record["completed"]
        position = "before" if max(hist) < completed else "after" if min(hist) > completed else "overlap"
        check(dates[f], campaign=y, relation=position, completed=completed, first=min(hist), last=max(hist),
              centers=record["pixels"], dated=record["pixels"], days=len(hist), undated=0, conflicting=0,
              unmapped=0, dates=";".join(sorted(hist)), centers_by_date=";".join(str(hist[d]) for d in sorted(hist)))
        schedule[f] = hist
    return pairs(schedule, date.fromisoformat(record["completed"]))


def flight(key, f, path, info, study, row, footprint):
    """Check each source image, its location and day codes before measuring it."""
    item = study.plan["activities"][key]
    win = item["window"]
    h, w = 3*win["height"], 3*win["width"]
    data = verify_file(path, info["file"], read=True)
    meta, cells = packet(data, info["packet_sha256"], key, dict(
        delta=[4, h, w], valid=[(h*w+7)//8], dates=[h, w]), f)
    label = study.cal["records"][key]["campaigns"][f]
    days = study.cal["groups"][label["item"]]["dates"]
    require(meta["calendar"] == CALENDAR and meta["state"] == item["state"] and meta["window"] == win
            and meta["feature_ids"] == label["ids"] and meta["calendar_item"] == label["item"]
            and meta["dates"] == days, "Changed campaign metadata")
    office = {}
    for block, box, ids in zip(meta["boxes"], item["boxes"], item["flights"][f], strict=True):
        require(block["box"] == box and block["ids"] == ids and DIGEST.fullmatch(block["sha256"]),
                "Different source objects")
        for i in ids:
            office[str(i)] = study.plan["images"][f][str(i)]
    require(meta["objects"] == office, "Incorrect image descriptors")
    require(cells["dates"] == raster(study.days, label["raster"], h*w), "Wrong day mask")
    channels = list(bands(cells["delta"], w))
    mask = bits(cells["valid"], h*w)
    if study.captures:
        check_blocks(meta, channels, mask, study.captures)
    check(row, **describe(footprint, cells["dates"], days, mask, channels))
    return observations(channels[0], channels[3], mask, cells["dates"], days, w)


def check_photos(study, key, meta, descriptor, win, *, files, pixels):
    item, rec = study.plan["activities"][key], study.cal["records"][key]
    series = indexed(meta["series"], "feed")
    require(series.keys() == {key} and series[key].keys() == item["flights"].keys()
            == study.photos[key].keys() == descriptor["campaigns"].keys(), "Photo set changed")
    require([r["campaign"] for r in meta["series"]] == list(CAMPAIGNS[item["state"]]), "Photo sequence")
    n = 9*win["width"]*win["height"]
    footprint = raster(study.days, rec["inside"], n) if pixels else None
    samples = {}
    for f, info in series[key].items():
        require(info["file"] == descriptor["campaigns"][f] and DIGEST.fullmatch(info["packet_sha256"]),
                "Different image receipt")
        row = study.photos[key][f]
        fields = {k: v for k, v in info.items() if k not in ("file", "packet_sha256")}
        fields["nominal_m"] = ",".join(map(str, fields["nominal_m"]))
        require(row.keys() == fields.keys(), "Different photo fields")
        check(row, **fields)
        known = rec["campaigns"][f]["counts"]
        count = int(row["valid"])
        require(0 <= int(row["ratio_points"]) <= count <= rec["pixels"], "Invalid image support")
        check(row, centers=rec["pixels"], dated=count, undated=0, conflicting=0, unmapped=0,
              campaign=study.dates[key][f]["campaign"])
        if count:
            require(row["first"] in known and row["last"] in known and row["first"] <= row["last"]
                    and 0 < int(row["days"]) <= len(known), "Bad observed dates")
        if count == rec["pixels"]:
            check(row, first=min(known), last=max(known), days=len(known))
        path = study.dest/"views"/f/(key+".js")
        if pixels:
            samples[f] = flight(key, f, path, info, study, row, footprint)
        elif files:
            literal(verify_file(path, info["file"], read=True), info["packet_sha256"], key, f)
    return samples


def check_activity(study, key, *, files, pixels):
    plan, rec, zone = study.plan["activities"][key], study.cal["records"][key], study.zones["entries"][key]
    event = study.events[key]
    comparisons = calendar(rec, plan, study.dates[key], study.cal["groups"], event)
    require(comparisons == zone["pairs"], "Changed temporal endpoints")
    desc = study.registry["records"][key]
    dest = study.dest/"views"/(key+".js")
    data = verify_file(dest, desc["file"], read=True)
    win = plan["window"]
    meta, grid = packet(data, desc["packet_sha256"], key, dict(zones=[win["height"], win["width"]]))
    areas = raster(study.field, zone["raster"], win["height"]*win["width"])
    require(meta["calendar"] == CALENDAR and areas == grid["zones"], "Changed region mask")
    counts = spatial_counts(areas)
    require(zone["counts"] == {k: v for k, v in counts.items() if k != "inclusive"}, "Wrong region totals")
    samples = check_photos(study, key, meta, desc, win, files=files, pixels=pixels)
    cases, strata = study.results[key], study.strata[key]
    require(set(VIEWS) == cases.keys() and [c["variant"] for c in meta["contrasts"]] == list(VIEWS),
            "Different comparison set")
    for row in meta["contrasts"]:
        v = row["variant"]
        case = cases[v]
        check(case, **row, **{k: event[k] for k in ("state", "district", "activity", "completed")})
        contrast(case, counts, comparisons["prior" if v == "prior" else "event"], strata[v])
    for match, row in zip(meta["matches"], (r for v in VIEWS for r in strata[v]), strict=True):
        check(row, **match)
    if pixels:
        for study_period in ("event", "prior"):
            variants = {k: r for k, r in cases.items() if (k == "prior") == (study_period == "prior")}
            recount(areas, samples, comparisons[study_period], variants, strata)
        if study.alignment:
            alignment_test.recount(study.alignment[key], areas, win["width"], samples)



def read_grid(root, name, expected):
    info = checked(root/(name+".json"), expected)
    data = (root/(name+".bin")).read_bytes()
    require(len(data) == info["length"] and digest(data) == info["sha256"], "Wrong grid data")
    return info, data


class Study:
    def __init__(self, base, sample, *, alignment=False):
        root = base/"structure"/"aerial"
        self.dest = root if sample is None else sample/"aerial"
        treatments = base/"national"/"treatments.csv"
        require(sha(treatments) == EVENTS, "Different treatment table")
        self.events = index(treatments)
        self.plan = checked(root/"windows.json", WINDOWS)
        self.cal, self.days = read_grid(root, "calendar", CALENDAR)
        self.zones, self.field = read_grid(root, "zones", ZONES)
        self.dates = indexed(table(root/"flight-calendar.csv"), "feed")
        keys = self.events.keys()
        require(len(keys) == 1357 and keys == self.plan["activities"].keys() == self.cal["records"].keys()
                == self.zones["entries"].keys() == self.dates.keys(), "Inconsistent source activities")
        registry_bytes = (self.dest/"views.json").read_bytes()
        self.pin = digest(registry_bytes)
        self.registry = json.loads(registry_bytes)
        entries = self.registry["records"]
        require(self.registry["sample"] is (sample is not None) and self.registry["calendar"] == CALENDAR
                and self.registry["zones"] == ZONES, "Inconsistent view manifest")
        self.captures = None
        if sample is not None:
            require(entries and entries.keys() < keys and self.registry["images"] is None, "Not a sample")
        else:
            require(entries.keys() == keys, "Incomplete roster")
            captured = checked(root/"images.json", self.registry["images"])
            self.captures = captured["captures"]
            jobs = {f"{f}/{k}/{i}": box for k, item in self.plan["activities"].items()
                    for f in item["flights"] for i, box in enumerate(item["boxes"])}
            require(captured["windows"] == WINDOWS and len(jobs) == 11208
                    and jobs.keys() == self.captures.keys(), "Different photo addresses")
            for name, box in jobs.items():
                r = self.captures[name]
                require(name == r["key"] and box == r["box"] and DIGEST.fullmatch(r["sha256"])
                        and 0 < r["measured"] <= r["pixels"] == (box[2]-box[0])*(box[3]-box[1]),
                        "Wrong acquisition receipt")
        outputs = self.registry["outputs"]
        expected = {"photos.csv", "aerial-contrasts.csv", "aerial-summary.csv", "date-matches.csv"}
        if sample and "date-matches.csv" not in outputs:
            expected.remove("date-matches.csv")
        require(expected == outputs.keys(), "Missing or unknown table")
        for name, descriptor in outputs.items():
            verify_file(self.dest/name, descriptor)
        self.photos = indexed(table(self.dest/"photos.csv"), "feed")
        self.results = indexed(table(self.dest/"aerial-contrasts.csv"), "variant")
        require(entries.keys() == self.photos.keys() == self.results.keys(), "Different output activities")
        self.strata = defaultdict(lambda: defaultdict(list))
        if "date-matches.csv" in outputs:
            for r in table(self.dest/"date-matches.csv"):
                require(r["activity_cn"] in entries and r["variant"] in VIEWS, "Unknown match")
                self.strata[r["activity_cn"]][r["variant"]].append(r)
        self.alignment, self.alignment_pin = alignment_test.load(self) if alignment else ({}, None)


def audit(study, *, files=False, pixels=False, verbose=False):
    """Check the same inventory used by the browser and the command-line audit."""
    entries = study.registry["records"]
    expected = set()
    size = 0
    for n, (k, row) in enumerate(sorted(entries.items()), 1):
        check_activity(study, k, files=files, pixels=pixels)
        expected.add(k+".js")
        expected.update(f"{feed}/{k}.js" for feed in row["campaigns"])
        size += row["file"]["bytes"]+sum(x["bytes"] for x in row["campaigns"].values())
        if verbose and (n % 25 == 0 or n == len(entries)):
            print("activities", n, "photographs", n*8, "bytes listed", size, flush=True)
    require(study.registry["frame_bytes"] == size, "Different byte total")
    if files or pixels:
        folder = study.dest/"views"
        found = {p.relative_to(folder).as_posix() for p in folder.rglob("*.js") if not p.name.startswith("._")}
        require(found == expected, "Missing or leftover views")
    summaries(study.results, table(study.dest/"aerial-summary.csv"))


def run(base, *, sample=None, files=False, pixels=False, alignment=False):
    study = Study(base, sample, alignment=alignment)
    audit(study, files=files, pixels=pixels, verbose=True)
    print("primary", dict(Counter(v["primary"]["reason"] for v in study.results.values())))
    print("dates, region counts, pair selection, weights and summaries passed", study.pin)
    if alignment:
        print("alignment", study.alignment_pin, "support", dict(Counter(
            r["reason"] for r in study.alignment.values())), "lookups recomputed", pixels)
    print("sample", sample is not None, "image files", bool(files or pixels), "decoded pixels", pixels,
          "TIFF comparison", pixels and study.captures is not None)
    print("Digital numbers only. No reflectance calibration, independent dating or treatment attribution.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--sample", type=Path)
    cli.add_argument("--files", action="store_true")
    cli.add_argument("--pixels", action="store_true")
    cli.add_argument("--alignment", action="store_true")
    opts = cli.parse_args()
    run(opts.base, sample=opts.sample, files=opts.files, pixels=opts.pixels, alignment=opts.alignment)
