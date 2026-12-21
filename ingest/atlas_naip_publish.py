"""Build replayable image packets, paired changes and equal-record summaries.

An explicit sample goes below the data disk's tmp directory. The production
directory requires all flights and all 1,357 activity keys. Replay verifies
the frames from the retained GeoTIFFs without contacting the services.
"""
import argparse
import base64
from collections import Counter
import json
from pathlib import Path
import time

from atlas_naip import Archive, pack, sha
from atlas_naip_calendar import Window, unpack
from atlas_naip_change import Sample, compare
from atlas_naip_images import read_plan
from atlas_naip_plan import requests_for
from atlas_naip_summary import summarize
from atlas_naip_tiles import describe, observation, photo_packet, script
from atlas_naip_zones import CALENDAR, population, read_calendar, window3
from atlas_payload import encode, decode
from lidar_footprints import activities
from lidar_surfaces import write
from treatment_history_report import tabulate

ZONES = "43d471b874fefffe6793fbef9062854f050d1aa6cd46175f4113d5b7bb852eaf"


def grids(root):
    data = (root/"zones.json").read_bytes()
    if sha(data) != ZONES:
        raise ValueError("Unexpected comparison regions or date-pair selection")
    groups = json.loads(data)
    field = (root/"zones.bin").read_bytes()
    if (groups["calendar"] != CALENDAR or groups["length"] != len(field)
            or groups["sha256"] != sha(field)):
        raise ValueError("Different area grid")
    return groups["entries"], field, sha(data)


def store(dest, data, replay):
    if replay:
        if dest.read_bytes() != data:
            raise ValueError(f"Different file on replay: {dest}")
    else:
        dest.parent.mkdir(parents=True, exist_ok=True)
        write(dest, data)
    return dict(bytes=len(data), sha256=sha(data))


def index_script(key, series, contrast, detail, area):
    metadata = dict(id=key, calendar=CALENDAR, series=series, contrasts=contrast, matches=detail)
    packet = encode(metadata, dict(zones=area))
    header, arrays = decode(packet)
    if (header != metadata or set(arrays) != {"zones"} or arrays["zones"].shape != area.shape
            or arrays["zones"].tobytes() != area.tobytes()):
        raise ValueError("Changed spatial support or flight sequence")
    data = b'window.flightIndex("'+key.encode()+b'","'+base64.b64encode(packet)+b'");\n'
    return data, sha(packet)


def activity(db, ctx, key, out, replay):
    item = ctx.plan["activities"][key]
    rec = ctx.cal["records"][key]
    zone = ctx.entries[key]
    event = ctx.events[key]
    if event["completed"] != rec["completed"] or event["state"] != item["state"]:
        raise ValueError("Different source activity")
    area = unpack(ctx.field, zone["raster"], window3(Window.from_plan(item)))
    if population(area) != zone["counts"]:
        raise ValueError("Updated area counts")
    captured, series, stats = {}, [], []
    for feed in item["flights"]:
        meta, photo, inside = observation(db, key, item, feed, ctx.plan["images"][feed], ctx.inventory,
                                          rec, ctx.cal, ctx.blob)
        packet = photo_packet(meta, photo)
        target = out/"views"/feed/(key+".js")
        asset = store(target, script(key, feed, packet), replay)
        year = ctx.cal["groups"][meta["calendar_item"]]["year"]
        info = describe(meta, photo, inside, year)
        stats.append(dict(info, nominal_m=",".join(map(str, info["nominal_m"]))))
        series.append(dict(info, packet_sha256=sha(packet), file=asset))
        captured[feed] = Sample.from_photo(photo)
        del packet, photo
    contrasts, matches = compare(area, zone["pairs"], captured, rec["completed"])
    raw, pin = index_script(key, series, contrasts, matches, area)
    descriptor = store(out/"views"/(key+".js"), raw, replay)
    row = dict(activity_cn=key, district=event["district"], activity=event["activity"],
               state=event["state"], completed=rec["completed"])
    source = dict(file=descriptor, packet_sha256=pin, campaigns={s["feed"]: s["file"] for s in series})
    return source, stats, [dict(row, **c) for c in contrasts], [dict(activity_cn=key, **m) for m in matches]


class Study:
    def __init__(self, base, db, sample):
        self.root = base/"structure"/"aerial"
        self.cal, self.blob = read_calendar(self.root)
        self.events, _ = activities(base)
        self.entries, self.field, self.zone_pin = grids(self.root)
        self.plan = read_plan(self.root)
        self.inventory = db.inventory()
        if any(keys.keys() != self.events.keys() for keys in
               (self.plan["activities"], self.cal["records"], self.entries)):
            raise ValueError("Inconsistent activity universe")
        self.images = None
        if not sample:
            manifest = (self.root/"images.json").read_bytes()
            captures = json.loads(manifest)["captures"]
            self.images = sha(manifest)
            requests = {key: (url, box) for key, url, box in requests_for(self.plan)}
            if (len(captures) != 11208 or captures.keys() != self.inventory.keys()
                    or requests.keys() != captures.keys()):
                raise ValueError("Image inventory mismatch")
            for k, shot in self.inventory.items():
                if (any(captures[k][f] != v for f, v in shot.items())
                        or requests[k] != (shot["url"], captures[k]["box"])):
                    raise ValueError(f"Retained photo changed at {k}")


def run(base, *, sample=None, ids=None, replay=False):
    if sample is not None:
        if (sample.resolve().parent != (base/"tmp").resolve() or not ids
                or len(ids) != len(set(ids)) or len(ids) >= 1357):
            raise ValueError("A sample needs unique keys and a separate test directory")
        out = sample/"aerial"
    elif ids:
        raise ValueError("A published atlas must include all activities")
    else:
        out = base/"structure"/"aerial"
    started = time.monotonic()
    stats, contrasts, strata, index = [], [], [], {}
    size = 0
    with Archive(base/"structure"/"aerial"/"photos.sqlite") as db:
        ctx = Study(base, db, sample is not None)
        for i, key in enumerate(sorted(ids or ctx.events), 1):
            if key not in ctx.events:
                raise ValueError("Unrecognized activity")
            desc, times, effects, detail = activity(db, ctx, key, out, replay)
            index[key] = desc
            stats.extend(times)
            contrasts.extend(effects)
            strata.extend(detail)
            size += desc["file"]["bytes"]+sum(f["bytes"] for f in desc["campaigns"].values())
            if i % 25 == 0 or i <= 3 or i == len(ctx.events):
                print("activity", i, key, "frames", len(stats), "bytes", size, "seconds",
                      round(time.monotonic()-started, 1), flush=True)
    if not sample and (len(index), len(stats), len(contrasts)) != (1357, 10856, 8142):
        raise ValueError("Incomplete aerial products")
    expected = {f"{key}.js" for key in index}
    expected.update(f"{feed}/{key}.js" for key, desc in index.items() for feed in desc["campaigns"])
    views = out/"views"
    if {p.relative_to(views).as_posix() for p in views.rglob("*.js") if not p.name.startswith("._")} != expected:
        raise ValueError("Missing or obsolete image packets")
    summary = summarize(contrasts)
    outputs = {}
    for filename, rows in (("photos.csv", stats), ("aerial-contrasts.csv", contrasts),
                           ("date-matches.csv", strata), ("aerial-summary.csv", summary)):
        if not rows and filename == "date-matches.csv" and sample:
            continue
        outputs[filename] = store(out/filename, tabulate(rows), replay)
        print(filename, len(rows), outputs[filename])
    home = pack(dict(calendar=CALENDAR, images=ctx.images, zones=ctx.zone_pin, records=index,
                     sample=sample is not None, outputs=outputs, frame_bytes=size))
    store(out/"views.json", home, replay)
    print("manifest", sha(home), "primary", dict(Counter(
        r["reason"] for r in contrasts if r["variant"] == "primary")))
    for row in summary:
        if row["activity_group"] in ("Commercial Thin", "Stand Clearcut", "All records") and row["contrast"] in (
                "primary", "prior", "primary_minus_prior"):
            print(row)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--sample", type=Path)
    cli.add_argument("--ids", nargs="+")
    cli.add_argument("--replay", action="store_true")
    opts = cli.parse_args()
    run(opts.base, ids=opts.ids, sample=opts.sample, replay=opts.replay)
