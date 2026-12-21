"""Three-metre image displacement sensitivity on common flight-day support.

Read the original cached GeoTIFFs. Keep the date pairs and all six original
comparisons unchanged. No resampling, re-registration or network requests.
"""
import argparse
from collections import defaultdict
import csv
from datetime import date
import io
import json
from pathlib import Path
from statistics import median

import numpy as np

from atlas_naip import Archive, pack, sha
from atlas_naip_calendar import Window, unpack
from atlas_naip_change import Sample, report
from atlas_naip_publish import Study, store
from atlas_naip_summary import category, percentile
from atlas_naip_tiles import observation
from atlas_naip_zones import window3
from treatment_history_report import tabulate

# Positive row increments go south. These are lookup offsets, not an
# estimated displacement vector or a change to the survey geometry.
LOOKUPS = {"center": (0, 0), "north": (-1, 0), "east": (0, 1), "south": (1, 0), "west": (0, -1)}
TOTALS = ("dated_in", "dated_out", "strata", "matched", "weight")


def readings(later):
    z, days = later.values, later.codes
    if z.ndim != 2 or z.shape != days.shape or not z.size:
        raise ValueError("Inconsistent flight grid")
    h, w = z.shape
    pixels = np.pad(z, 1, constant_values=np.nan)
    codes = np.pad(days, 1, constant_values=0)
    ok = (days > 0) & (days <= len(later.days))
    offsets = {}
    for name, (dr, dc) in LOOKUPS.items():
        row, col = slice(1+dr, 1+dr+h), slice(1+dc, 1+dc+w)
        offsets[name] = pixels[row, col]
        ok &= np.isfinite(offsets[name]) & (codes[row, col] == days)
    for name, values in offsets.items():
        yield name, Sample(np.where(ok, values, np.nan), days, later.days)


def calculate(zones, pair, samples, completed):
    primary, _ = report("primary", pair, zones, samples, completed)
    record = dict(before=pair["before"], after=pair["after"], primary_reason=primary["reason"],
                  primary_weight=primary["weight"], primary_contrast=primary["contrast"])
    if pair["reason"] != "ok":
        return dict(record, reason=pair["reason"], **dict.fromkeys(TOTALS), **dict.fromkeys(LOOKUPS),
                    max_change=None, spans_zero=None)
    results, common = {}, None
    for name, shifted in readings(samples[pair["after"]]):
        moved = {pair["before"]: samples[pair["before"]], pair["after"]: shifted}
        result, _ = report("primary", pair, zones, moved, completed)
        support = {k: result[k] for k in ("reason", *TOTALS)}
        if common is not None and support != common:
            raise ValueError("Displacement changed the date match")
        common = support
        results[name] = result["contrast"]
    if common["weight"] > primary["weight"]:
        raise ValueError("Common support exceeds the original match")
    maximum = crosses = None
    if common["reason"] == "ok":
        maximum = max(abs(v-results["center"]) for v in results.values())
        crosses = min(results.values()) < 0 < max(results.values())
    return dict(record, **common, **results, max_change=maximum, spans_zero=crosses)


def summarize(rows):
    groups = defaultdict(list)
    for row in rows:
        groups["All records"].append(row)
        groups[category(row["activity"])].append(row)
    for group, records in sorted(groups.items()):
        valid = [r for r in records if r["reason"] == "ok"]
        changes = sorted(r["max_change"] for r in valid)
        yield dict(activity_group=group, activities=len(records),
                   primary=sum(r["primary_reason"] == "ok" for r in records),
                   supported=len(valid), spans_zero=sum(r["spans_zero"] for r in valid),
                   median_change=median(changes) if valid else None,
                   p95_change=percentile(changes, .95) if valid else None,
                   max_change=max(changes, default=None))


def activity(db, ctx, key):
    item, rec = ctx.plan["activities"][key], ctx.cal["records"][key]
    zone = ctx.entries[key]
    pair, obs = zone["pairs"]["event"], {}
    area = unpack(ctx.field, zone["raster"], window3(Window.from_plan(item)))
    if pair["reason"] == "ok":
        for feed in (pair["before"], pair["after"]):
            _, photo, _ = observation(db, key, item, feed, ctx.plan["images"][feed], ctx.inventory,
                                      rec, ctx.cal, ctx.blob)
            obs[feed] = Sample.from_photo(photo)
    event = ctx.events[key]
    return dict(activity_cn=key, activity=event["activity"], district=event["district"],
                completed=rec["completed"], **calculate(area, pair, obs, date.fromisoformat(rec["completed"])))


def run(base, sample=None, replay=False):
    root = base/"structure"/"aerial"
    if sample is not None and sample.resolve().parent != (base/"tmp").resolve():
        raise ValueError("Samples belong directly under the data volume tmp directory")
    dest = sample/"aerial" if sample else root
    data = (dest/"views.json").read_bytes()
    views = json.loads(data)
    reference = (dest/"aerial-contrasts.csv").read_bytes()
    if sha(reference) != views["outputs"]["aerial-contrasts.csv"]["sha256"]:
        raise ValueError("Different aerial comparison table")
    prior = [r for r in csv.DictReader(io.StringIO(reference.decode())) if r["variant"] == "primary"]
    records = []
    with Archive(root/"photos.sqlite") as db:
        ctx = Study(base, db, sample is not None)
        keys = views["records"].keys()
        if (views["sample"] != (sample is not None) or views["zones"] != ctx.zone_pin
                or views["images"] != ctx.images or [r["activity_cn"] for r in prior] != sorted(keys)
                or not keys or not keys <= ctx.events.keys() or (not sample and keys != ctx.events.keys())):
            raise ValueError("Different activity inventory, zones or acquisition")
        for i, row in enumerate(prior, 1):
            result = activity(db, ctx, row["activity_cn"])
            for k in ("activity", "district", "completed", "before", "after", "reason", "weight", "contrast"):
                value = result["primary_"+k if k in ("reason", "weight", "contrast") else k]
                if row[k] != ("" if value is None else str(value)):
                    raise ValueError(f"Primary comparison changed at {result['activity_cn']} {k}")
            records.append(result)
            if i % 100 == 0 or i == len(prior):
                print("checked", i, "of", len(prior), flush=True)
    groups = list(summarize(records))
    products = {name: store(dest/name, tabulate(rows), replay) for name, rows in
                (("alignment.csv", records), ("alignment-summary.csv", groups))}
    manifest = pack(dict(method="fixed-cardinal-3m-v1", views=sha(data), products=products))
    store(dest/"alignment.json", manifest, replay)
    print("alignment", sha(manifest), "replay", replay, "sample", sample is not None)
    for g in groups:
        if g["activity_group"] in ("All records", "Stand Clearcut", "Commercial Thin"):
            print(g)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("--sample", type=Path)
    parser.add_argument("--replay", action="store_true")
    args = parser.parse_args()
    run(args.base, args.sample, args.replay)
