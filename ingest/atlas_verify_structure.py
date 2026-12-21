"""Independently recount structural contrasts without the comparison writer.

Default replay reads the published CSVs and checks every reason, threshold,
group and terrain bin. --geotiffs also checks 10 by 10 subcell means and
counts in the cropped 3 m grids with Rasterio and NumPy.
"""
import argparse
from collections import Counter, defaultdict
from datetime import date
import math
from pathlib import Path
from statistics import mean, median, quantiles
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_verify import (FIELD, MEASUREMENTS, PIN, WIDTH, YEARS, by_activity, checked, count, equal, index,
                          memberships, products, read_cells, require, sha, table)
from atlas_verify_history import match


FIELDS = {"height_m": "mean_first_p95_m", "cover_pp": "mean_first_over5_pct",
          "terrain_m": "mean_ground_m", "slope_pp": "mean_slope_pct"}
GRID = ("ground_m", "slope_pct", "ground_bins", "radius_m", "first_count", "first_p95_m",
        "first_over2_pct", "first_over5_pct", "usgs_m", "ground_minus_usgs_m", "interior_15m")
VARIANTS = ("primary", "all_centers", "any_gap", "full_unit", "terrain", "three_years")
OUTPUTS = {"structure-contrasts.csv", "structure-bins.csv", "structure-membership.csv.gz", "structure-groups.csv"}
RELEASE = "93e6d545edfffb17a1008717125743a08c647aa095fde620dd86e2b2b3a6d215"
CATEGORIES = ("outside_series", "same_year", "partial_unit", "edge", "shared", "sparse",
              "missing_gap", "disturbed_gap", "missing_class", "removal", "other")


def verify_grid(path, record, rows):
    import numpy as np
    import rasterio
    require(sha(path) == record["geotiff_sha256"], "Changed grid")
    with rasterio.open(path) as src:
        require(src.descriptions == GRID and src.nodata == -9999 and src.dtypes == ("float32",)*11, "Wrong bands")
        tags = src.tags()
        equal(tags, activity_cn=record["activity_cn"], survey=record["survey"], vertical="NAVD88 m",
              source_sha256=record["surfaces_sha256"], captured_start=record["survey_start"],
              captured_end=record["survey_end"])
        a, b, left, d, e, top, *_ = src.transform
        require((a, b, d, e) == (3, 0, 0, -3) and (left+2361585) % 3 == (3177435-top) % 3 == 0,
                "Shifted 3 m grid")
        y, x = int((3177435-top)/3), int((left+2361585)/3)
        # Pad to multiples of 30 m at the four edges of this cropped file.
        rows0, cols0 = y//10, x//10
        h, w = (y % 10+src.height+9)//10, (x % 10+src.width+9)//10
        canvas = np.full((h*10, w*10), np.nan, dtype="f8")
        cells = {}
        for field in ("ground_m", "first_p95_m", "first_over5_pct", "slope_pct", "interior_15m"):
            image = src.read(GRID.index(field)+1, masked=True)
            canvas[y % 10:y % 10+src.height, x % 10:x % 10+src.width] = image.filled(np.nan)
            blocks = canvas.reshape(h, 10, w, 10)
            n = np.isfinite(blocks).sum(axis=(1, 3))
            totals = np.nansum(blocks, axis=(1, 3))
            value = np.full((h, w), np.nan)
            np.divide(totals, n, out=value, where=n != 0)
            cells[field] = n, value
    nc = cells["interior_15m"][0]
    support = cells["first_p95_m"][0]
    terrain = cells["ground_m"][0]
    require(np.array_equal(support, cells["first_over5_pct"][0])
            and np.array_equal(terrain, cells["slope_pct"][0]), "Inconsistent masked grids")
    require(int(nc.sum()) == sum(count(r, "centers") for r in rows), "Unaccounted fine cells")
    for r in rows:
        row, col = divmod(count(r, "cell_id"), WIDTH)
        y, x = row-rows0, col-cols0
        if not (0 <= y < h and 0 <= x < w):
            equal(r, centers=0, supported=0, terrain=0)
            continue
        equal(r, centers=nc[y, x], supported=support[y, x], terrain=terrain[y, x])
        if nc[y, x]:
            equal(r, core=round(cells["interior_15m"][1][y, x]*nc[y, x]))
        for field in FIELDS.values():
            estimate = cells[field[5:]][1][y, x]
            if math.isnan(estimate):
                match(r, field, None)
            else:
                # Stored inputs and native means are rounded to float32.
                # The CSV then rounds those means to six fractional places.
                require(abs(float(r[field])-estimate) <= 5.01e-7 + 1.3e-7*abs(estimate), "Changed native mean")
    return int(nc.sum())


def interval(r, method):
    work = date.fromisoformat(r["completed"]).year
    observation = {work-1, work, work+1} if method == "three_years" else {work}
    survey = list(range(int(r["survey_start"][:4]), int(r["survey_end"][:4])+1))
    phase = "overlap" if observation.intersection(survey) else "before" if max(survey) < work else "after"
    gap = set(range(min(min(observation), min(survey)), max(max(observation), max(survey))+1))
    gap -= observation.union(survey)
    why = None
    if not observation.issubset(YEARS):
        why = "outside_series"
    elif phase == "overlap":
        why = "same_year"
    elif method == "full_unit" and r["full_footprint"] != "True":
        why = "partial_unit"
    return observation, phase, gap, why


def label(method, group, pixel, history, time):
    years, _, gaps, skipped = time
    key = int(pixel["cell_id"])
    if skipped:
        return skipped
    if method != "all_centers" and key not in group["interior"]:
        return "edge"
    if method != "all_centers" and key not in group["unshared"]:
        return "shared"
    if count(pixel, "supported") <= 79:
        return "sparse"
    if method != "any_gap":
        if any(history[g] not in range(1, 16) for g in gaps):
            return "missing_gap"
        if any(history[g] in (7, 9) for g in gaps):
            return "disturbed_gap"
    if any(history[y] not in range(1, 16) for y in years):
        return "missing_class"
    return "removal" if any(history[y] == 9 for y in years) else "other"


def terrain_values(pixels, bins, key):
    strata = defaultdict(lambda: {"removal": [], "other": []})
    for side, group in pixels.items():
        for r in group:
            cell = tuple(math.floor(float(r[k])/5)*5 for k in ("mean_ground_m", "mean_slope_pct"))
            strata[cell][side].append(r)
    components, sizes = defaultdict(list), []
    for ((z, slope), obs), row in zip(sorted(strata.items()), bins, strict=True):
        n, m = len(obs["removal"]), len(obs["other"])
        w = min(n, m)
        equal(row, activity_cn=key, elevation_lower_m=z, slope_lower_pct=slope, removal=n, other=m, weight=w)
        if w:
            sizes.append(w)
        for side, records in obs.items():
            for axis, source in FIELDS.items():
                part = side+"_"+axis
                value = mean(float(r[source]) for r in records) if records else None
                match(row, part, value)
                if w:
                    components[part].append(w*value)
    values = {k: sum(entries)/sum(sizes) for k, entries in components.items()}
    return sum(sizes), len(sizes), values


def verify_case(row, record, groups, pixels, cells, decisions, bins):
    method = row["method"]
    time = interval(record, method)
    years, phase, gaps, skipped = time
    equal(row, **{k: record[k] for k in ("activity_cn", "state", "district", "activity", "completed",
                                        "survey", "survey_start", "survey_end", "full_footprint")})
    equal(row, survey_position=phase, start_year=min(years), end_year=max(years), gap_years=len(gaps),
          centers=len(pixels))
    kept = {"removal": [], "other": []}
    tally = Counter()
    for p, d in zip(pixels, decisions, strict=True):
        tag = label(method, groups, p, cells[int(p["cell_id"])], time)
        equal(d, **{method: tag})
        tally[tag] += 1
        if tag in kept:
            kept[tag].append(p)
    equal(row, **{k: tally[k] for k in CATEGORIES})
    lesser = min(len(obs) for obs in kept.values())
    if method == "terrain":
        w, shared, values = terrain_values(kept, bins, record["activity_cn"])
        equal(row, terrain_bins=len(bins), common_bins=shared)
    else:
        equal(row, terrain_bins=None, common_bins=None)
        w = lesser
        values = {}
        if w:
            for side, group in kept.items():
                for field, original in FIELDS.items():
                    values[side+"_"+field] = mean(float(p[original]) for p in group)
    reason = skipped or ("limited_pixels" if lesser < 5 else "limited_pairs" if w < 5 else "ok")
    equal(row, reason=reason, lesser_count=w)
    for field in FIELDS:
        a = values.get("removal_"+field)
        b = values.get("other_"+field)
        match(row, "removal_"+field, a)
        match(row, "other_"+field, b)
        match(row, "difference_"+field, a-b if reason == "ok" else None)



def verify_summary(rows, summaries):
    groups, primary = defaultdict(list), {}
    for r in rows:
        if r["method"] == "primary":
            primary[r["activity_cn"]] = r
        for name in ("All records", "Stand Clearcut" if r["activity"].startswith("Stand Clearcut") else r["activity"]):
            for measure in FIELDS:
                groups[name, r["survey_position"], r["method"], measure].append(r)
    for r in summaries:
        key = r["activity_group"], r["survey_position"], r["method"], r["measure"]
        require(key in groups, "Unknown structure summary")
        records = groups.pop(key)
        counts = Counter(ob["reason"] for ob in records)
        kept = [p for p in records if p["reason"] == "ok"]
        areas = {p["district"] for p in kept}
        field = "difference_"+r["measure"]
        data = [float(p[field]) for p in kept]
        n, positive = len(data), sum(x > 0 for x in data)
        quartiles = quantiles(data, method="inclusive") if n > 1 else data
        omitted = [mean(float(p[field]) for p in kept if p["district"] != d)
                   for d in areas] if len(areas) > 1 else []
        paired = [(float(primary[p["activity_cn"]][field]), float(p[field]))
                  for p in kept if primary[p["activity_cn"]]["reason"] == "ok"]
        equal(r, activities=len(records), supported=n, positive=positive, districts=len(areas),
              common_primary=len(paired), **{k: counts[k] for k in ("outside_series", "same_year",
                                                                   "partial_unit", "limited_pixels", "limited_pairs")})
        checks = dict(positive_pct=100*positive/n if n else None, median=median(data) if n else None,
                      mean=mean(data) if n else None, q25=quartiles[0] if n else None, q75=quartiles[-1] if n else None,
                      min_drop_district=min(omitted, default=None), max_drop_district=max(omitted, default=None),
                      primary_mean=mean(x for x, _ in paired) if paired else None,
                      variant_mean=mean(y for _, y in paired) if paired else None,
                      change_from_primary=mean(y-x for x, y in paired) if paired else None)
        for f, value in checks.items():
            match(r, f, value)
    require(not groups, "Incomplete structure summary")


def comparison_inventory(root):
    spec = checked(root/"structure-comparison.json", RELEASE)
    require(spec["history"] == PIN and spec["measurements"] == MEASUREMENTS, "Different study population")
    products(root, spec, OUTPUTS)
    return spec


def verify(base, *, geotiffs=False):
    source = base/"structure"
    root, history = source/"field", source/"history"
    spec = comparison_inventory(root)
    data = checked(root/"measurements.json", spec["measurements"])
    products(root, data, FIELD)
    prior = checked(history/"manifest.json", PIN)
    for path in ("membership.csv.gz", "cell-years.csv.gz"):
        require(sha(history/path) == prior["products"][path]["sha256"], "Changed membership")
    records = index(root/"structure.csv")
    require(len(records) == spec["activities"] == 1357, "Different roster")
    cells, expected = read_cells(history)
    groups = memberships(history, records, expected)
    inventory = defaultdict(list)
    for row in table(root/"structure-bins.csv"):
        inventory[row["activity_cn"]].append(row)
    inputs = by_activity(root/"native-grid.csv.gz", records)
    decisions = by_activity(root/"structure-membership.csv.gz", records)
    results = by_activity(root/"structure-contrasts.csv", records)
    comparisons, labels, fine = [], 0, 0
    for a, b, c in zip(inputs, decisions, results, strict=True):
        (key, record, frames), (_, _, flags), (_, _, tests) = a, b, c
        require(key == b[0] == c[0], "Record mismatch")
        rows = list(frames)
        if geotiffs:
            fine += verify_grid(source/"geotiff"/(key+".tif"), record, rows)
        selected = [r for r in rows if r["native_inside"] == "True"]
        flags = list(flags)
        support = groups[key]
        ids = support["footprint"]
        require(ids == [int(d["cell_id"]) for d in flags] == [int(p["cell_id"]) for p in selected],
                "Different registered locations")
        series = {k: dict(zip(YEARS, cells[k], strict=True)) for k in ids}
        region = {k: set(v) for k, v in support.items()}
        bins = inventory.pop(key, [])
        for method, row in zip(VARIANTS, tests, strict=True):
            equal(row, method=method)
            verify_case(row, record, region, selected, series, flags, bins)
            comparisons.append(row)
        labels += len(ids)
        if len(comparisons) % 600 == 0:
            print("checked", len(comparisons)//len(VARIANTS), "memberships", labels, flush=True)
    require(not inventory and labels == spec["memberships"] == 418508, "Unmatched table")
    verify_summary(comparisons, table(root/"structure-groups.csv"))
    print("checked contrasts", len(comparisons), "memberships", labels, "flags", labels*len(VARIANTS))
    if geotiffs:
        print("GeoTIFFs", len(records), "fine centers", fine)
    print("verified", sha(root/"structure-comparison.json"))
    print("Single selected survey per footprint. No ground validation or treatment attribution.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--geotiffs", action="store_true")
    opts = cli.parse_args()
    verify(opts.base, geotiffs=opts.geotiffs)
