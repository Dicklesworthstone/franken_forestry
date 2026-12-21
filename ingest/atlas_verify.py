"""Reconcile the released field tables without the GIS runtime or point database.

The audit checks membership, survey provenance, count conservation, native
pixel time series, sample denominators, source ordinals and file receipts.
It cannot independently establish classification accuracy. Use the separate
GIS replay for the transformation of source bytes into measurements.
"""
import argparse
from collections import Counter
import csv
from datetime import date, datetime
import gzip
import hashlib
from itertools import groupby
import json
from math import isfinite
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_verify_history import PIN, YEARS, memberships, read_cells, require, sha, table

FOOTPRINTS = "f1c937a287b3b1e089f166028ac5b452b00862b8b69ab51a2d49d714a15169ed"
EVENTS = "fdecf837a0e10d663839d43e8189bd280ff1d3aac7bb650d3186e82e912d6254"
PLAN = "e2da9a3980efc877ed26386953da91baf02e98136cfa3a63072971cd021c887c"
COHORTS = (
    ("cohort-2024.json", [2024], "140df7dcfd670094251d8a53f63ec5dead28e1d9b8034def643f206caaddeffc"),
    ("dated.json", [2023, 2024, 2025], "0b071a30f2a49556bd29cf74b33ce4d2f2f213ff271d03de9f37efaaafef08d1"),
)
ELEVATION = "e0ce00cd6bc35e171261a258c15851c5cd63bb72eb8c1a0eb22f1c6a8f57fc40"
MEASUREMENTS = "d5626dc198d84db0376e8eca84f5fdeb49720c90784f34ea74fb6e508ecb1695"
RECEIPTS = "af27d0a6968b29f42e7aefc63120df1ecee14a2c43522c4cfe2199f40c11b854"
ORIGIN = "https://usgs-lidar-public.s3.amazonaws.com/"
WIDTH, HEIGHT = 154180, 97279
FIELD = {"structure.csv", "height-profiles.csv", "surveys.csv", "quality.csv", "native-grid.csv.gz"}
ACQUISITION = {"objects.csv.gz", "projects.csv", "clips.csv.gz"}
DIGEST = re.compile("[a-f0-9]{64}")
ID = re.compile("(?:AC)?[0-9]{1,24}")


def checked(path, expected):
    require(sha(path) == expected, f"Changed {path.name}")
    return json.loads(path.read_bytes())


def products(folder, manifest, expected):
    require(set(manifest["products"]) == expected, "Unexpected table list")
    for name, info in manifest["products"].items():
        path = folder/name
        require(path.stat().st_size == info["bytes"] and sha(path) == info["sha256"], f"Changed {name}")


def grouped(path):
    opener = gzip.open if path.suffix == ".gz" else open
    with opener(path, "rt", encoding="utf8", newline="") as stream:
        yield from csv.DictReader(stream)


def by_activity(path, records):
    """Require the exact ordered roster, once per group. Empty groups fail."""
    groups = groupby(grouped(path), key=lambda r: r["activity_cn"])
    for k, (key, rows) in zip(sorted(records), groups, strict=True):
        require(k == key, f"Unexpected activity {key} in {path.name}")
        yield k, records[k], rows


def index(path, key="activity_cn"):
    out = {}
    for row in table(path):
        require(row[key] and row[key] not in out, f"Missing or repeated key in {path.name}")
        out[row[key]] = row
    return out


def count(row, key):
    value = int(row[key])
    require(value >= 0 and row[key] == str(value), f"Invalid count {key}")
    return value


def equal(row, **checks):
    for key, value in checks.items():
        expected = str(value) if value is not None else ""
        require(row[key] == expected, f"{row.get('activity_cn', '')} {key} {row[key]!r} != {expected!r}")


def number(row, name, observed=True):
    text = row[name]
    require(bool(text) == observed, f"Incorrect support for {name}")
    if observed:
        x = float(text)
        require(isfinite(x), f"Non-finite {name}")
        return x


def check_event(row, event, target, unit, history):
    k = row["activity_cn"]
    require(ID.fullmatch(k), "Invalid record ID")
    fields = {f: event[f] for f in ("activity_cn", "state", "district", "completed", "activity")}
    t, a, b = (date.fromisoformat(x) for x in (event["completed"], unit["start"], unit["end"]))
    require(a <= b and unit["vertical"] == "5703", f"Survey interval or datum {k}")
    phase = "before" if b < t else "after" if a > t else "overlap"
    gap = max(0, t.year-b.year-1, a.year-t.year-1)
    equal(row, **fields, survey=target["name"], work_unit=target["fid"], phase=phase,
          reported_acres=event["reported_acres"], quality=unit["quality"], publication=unit["published"],
          survey_start=a, survey_end=b, days_from_end=(t-b).days, days_from_start=(t-a).days,
          full_footprint=target["full"], full_gap_years=gap, native_centers=history["footprint_cells"])
    require(phase == target["phase"] and 0 < float(row["survey_fraction"]) <= 1
            and abs(float(row["survey_fraction"])-target["fraction"]) <= 5.01e-9, f"Survey assignment {k}")
    equal(history, **fields, survey=target["name"], survey_phase=phase, whole_years_between=gap,
          survey_start=a, survey_end=b)


def check_support(r):
    value = lambda key: count(r, key)
    k = r["activity_cn"]
    for prefix in ("", "core_"):
        n, g, s, normalized = (value(prefix+col) for col in
                               ("centers", "terrain", "supported", "first_normalized"))
        require(0 <= s <= g <= n and normalized >= s and bool(s) == bool(normalized), f"Support {k}")
        number(r, prefix+"median_slope_pct", g > 0)
        for col in ("mean_cell_p95_m", "median_cell_p95_m"):
            number(r, prefix+col, s > 0)
        above2 = number(r, prefix+"mean_cover_2m", s > 0)
        above5 = number(r, prefix+"mean_cover_5m", s > 0)
        pooled = number(r, prefix+"pooled_cover_2m", s > 0)
        if s:
            require(0 <= above5 <= above2 <= 1 and 0 <= pooled <= 1, f"Cover {k}")
        if n:
            equal(r, **{prefix+"structure_pct": round(100*s/n, 8)})
        else:
            equal(r, **{prefix+"structure_pct": None})
    for col in ("centers", "terrain", "supported", "first_normalized"):
        require(value("core_"+col) <= value(col), f"Core exceeds area {k}")
    equal(r, center_area_m2=9*value("centers"), first_screened=value("first_normalized")+value("first_without_ground"),
          sampled_returns=min(120000, value("normalized_returns")))
    require(value("first_normalized") <= value("normalized_returns")
            and value("sampled_cells") <= min(value("sampled_returns"), value("occupied_cells"))
            and value("normalized_returns")+value("returns_without_ground")+value("rejected")
            <= value("observed_returns") <= value("buffered_points"), f"Return support {k}")
    require(value("predicted_bins") <= value("validation_bins")
            and value("dem_beyond_5m") <= value("dem_beyond_1m") <= value("dem_count") <= value("terrain"),
            f"Terrain support {k}")


def check_profile(record, rows):
    names = ["below_minus1", "minus1_to_2_inclusive"]
    edges = (2, 5, 10, 15, 20, 25, 30, 40, 60)
    names += [f"above_{a}_through_{b}" for a, b in zip(edges, edges[1:])] + ["above_60"]
    all_returns, first = 0, []
    for i, (label, row) in enumerate(zip(names, rows, strict=True)):
        n = sum(count(row, f"class_{c}") for c in range(1, 6))
        equal(row, order=i, normalized_height_m=label, all_returns=n)
        all_returns += n
        first.append(count(row, "first_returns"))
        require(first[-1] <= n, "More first returns than total")
    equal(record, normalized_returns=all_returns, first_normalized=sum(first),
          normalized_above2=sum(first[2:]), normalized_above5=sum(first[3:]),
          below_minus_1m=first[0], above_60m=first[-1],
          pooled_cover_2m=round(sum(first[2:])/sum(first), 8) if sum(first) else None)


def time_fields(trace, start, end, completed):
    """Recompute the previous and next signal, skipping every acquisition year."""
    periods = {"before": 0, "after": 0}
    signals = {9: "removal", 14: "growth", 7: "fire"}
    found = {p+"_"+s: None for p in ("last", "next") for s in signals.values()}
    found["completion_class"] = None
    for y, code in zip(YEARS, trace, strict=True):
        if not 1 <= code <= 15:
            continue
        if y == completed:
            found["completion_class"] = code
        if start <= y <= end:
            continue
        periods["before" if y < start else "after"] += 1
        if code in signals:
            label = ("last_" if y < start else "next_")+signals[code]
            if y < start or found[label] is None:
                found[label] = y
    found.update({"observed_"+p: n for p, n in periods.items()})
    return found


def native(record, rows, cells, inside):
    dates = [int(record[f][:4]) for f in ("survey_start", "survey_end", "completed")]
    previous = -1
    registered = []
    outside = dict.fromkeys(time_fields(bytes(len(YEARS)), *dates))
    totals = Counter()
    for r in rows:
        cid = int(r["cell_id"])
        require(previous < cid < HEIGHT*WIDTH, "Duplicate or unordered pixel")
        previous = cid
        y, x = divmod(cid, WIDTH)
        equal(r, native_col=x, native_row=y)
        n, core, ground, canopy = (count(r, k) for k in ("centers", "core", "terrain", "supported"))
        require(core <= n <= 100 and canopy <= ground <= n, "Invalid fine support")
        for col in ("mean_ground_m", "mean_slope_pct"):
            number(r, col, ground > 0)
        number(r, "mean_first_p95_m", canopy > 0)
        c2 = number(r, "mean_first_over2_pct", canopy > 0)
        c5 = number(r, "mean_first_over5_pct", canopy > 0)
        if canopy:
            require(0 <= c5 <= c2 <= 100, "Incorrect cover percentage")
        totals.update(dict(centers=n, core_centers=core, terrain=ground, supported=canopy))
        if r["native_inside"] == "True":
            registered.append(cid)
            equal(r, **time_fields(cells[cid], *dates))
            totals["native_without_fine"] += int(n == 0)
            totals["native_without_structure"] += int(canopy == 0)
        else:
            require(r["native_inside"] == "False" and n > 0, "Extra row without a fine cell")
            totals["fine_outside_native"] += n
            totals["extra_boundary_pixels"] += 1
            equal(r, **outside)
    require(registered == inside, "Mismatched footprint locations")
    equal(record, native_centers=len(registered), **{k: totals[k] for k in (
        "centers", "core_centers", "terrain", "supported", "extra_boundary_pixels",
        "fine_outside_native", "native_without_fine", "native_without_structure")})


def summarize(records, groups, quality):
    surveys = {r["survey"] for r in records.values()}
    require({"all", *surveys} == groups.keys(), "Missing survey group")
    strata = ("below_5", "5_to_below_15", "15_or_more", "unknown")
    kinds = {"withheld_1m_bin": ("validation_bins", "predicted_bins", "mae_m", "rmse_m"),
             "usgs_at_3m_center": ("centers", "dem_count", "dem_mae_m", "dem_rmse_m")}
    bins = {}
    for row in quality:
        key = row["survey"], row["comparison"], row["terrain_slope_pct"]
        require(key not in bins, "Duplicate quality stratum")
        bins[key] = row
        n = count(row, "count")
        require(count(row, "beyond_5m") <= count(row, "beyond_1m") <= n <= count(row, "candidates"),
                "Quality strata counts")
        mean, mae, rmse, q, top = (number(row, x, n > 0) for x in
                                  ("mean_m", "mae_m", "rmse_m", "p95_abs_m", "max_abs_m"))
        if n:
            require(abs(mean) <= mae+1e-8 and mae <= rmse+1e-8 and max(q, rmse) <= top+1e-8,
                    "Inconsistent error magnitudes")
    require(len(bins) == len(groups)*len(kinds)*5, "Missing quality strata")
    for survey, group in groups.items():
        subset = [r for r in records.values() if survey == "all" or r["survey"] == survey]
        counts = Counter(r["phase"] for r in subset)
        derived = {p: counts[p] for p in ("before", "after", "overlap", "unknown")}
        derived.update(activities=len(subset), survey=survey,
                       full_footprint=sum(r["full_footprint"] == "True" for r in subset),
                       supported_records=sum(int(r["supported"]) > 0 for r in subset),
                       complete_structure=sum(r["centers"] == r["supported"] for r in subset),
                       below_half_structure=sum(2*int(r["supported"]) < int(r["centers"]) for r in subset),
                       valid_core_records=sum(int(r["core_supported"]) > 0 for r in subset))
        equal(group, **derived)
        for k in group.keys()-derived.keys():
            equal(group, **{k: sum(count(r, k) for r in subset)})
        for kind, (den, obs, mae, rmse) in kinds.items():
            overall = bins[survey, kind, "all"]
            n = int(group[obs])
            equal(overall, candidates=group[den], count=n)
            for col in ("candidates", "count", "beyond_1m", "beyond_5m"):
                equal(overall, **{col: sum(count(bins[survey, kind, x], col) for x in strata)})
            # Compare pooled residuals with counts times rounded individual
            # means. Allow float32 reduction error on withheld elevations.
            for field, metric, power in ((mae, "mae_m", 1), (rmse, "rmse_m", 2)):
                weighted = 0.
                for r in subset:
                    m = count(r, obs)
                    v = number(r, field, m > 0)
                    if m:
                        weighted += m*v**power
                if n:
                    pooled = (weighted/n)**(1/power)
                    require(abs(pooled-float(overall[metric])) < 1e-6*max(1, pooled),
                            f"Pooled {metric} {survey} {kind}")
    return groups["all"]


def selected(plan, projects):
    """Rebuild every expected path and the exact set of recipients per tile."""
    expected = {}
    clips = {k: set() for k in plan["targets"]}
    require(projects.keys() == plan["projects"].keys(), "Survey inventory differs")
    for name, project in plan["projects"].items():
        row = projects[name]
        pages, tiles = project["hierarchies"], project["tiles"]
        expected[name+"/ept.json"] = expected[name+"/ept-sources/manifest.json"] = None
        for node in pages:
            expected[f"{name}/ept-hierarchy/{node}.json"] = None
        total = 0
        for node, (points, hits) in tiles.items():
            require(points > 0 and hits and hits == sorted(set(hits)), "Invalid tile selection")
            path = f"{name}/ept-data/{node}.laz"
            expected[path] = points
            total += points
            for activity in hits:
                require(plan["targets"][activity]["name"] == name, "Wrong survey in clip")
                clips[activity].add(path)
        equal(row, selected_pages=len(pages), selected_tiles=len(tiles), selected_points=total,
              wesm_vertical=5703, ept_horizontal=3857)
        require(count(row, "project_points") >= total and
                count(row, "marked_uninserted") <= count(row, "source_files"), "Project support")
    return expected, clips


def cohort_counts(plan, records, cohort, years):
    """Restrict the verified full selection to completion years, preserving shared tiles."""
    keys = {k for k, r in records.items() if date.fromisoformat(r["completed"]).year in years}
    targets = {k: plan["targets"][k] for k in keys}
    projects = {t["name"] for t in targets.values()}
    require(keys and cohort["years"] == years and cohort["padding_m"] == plan["padding_m"]
            and cohort["targets"] == targets and cohort["projects"].keys() == projects,
            "Different dated activity or survey selection")
    tiles = points = clips = 0
    for name, subset in cohort["projects"].items():
        full = plan["projects"][name]
        require(set(subset["hierarchies"]) <= set(full["hierarchies"]), "Unknown hierarchy page")
        selected_tiles = 0
        for node, (n, recipients) in full["tiles"].items():
            hits = [k for k in recipients if k in keys]
            if not hits:
                continue
            require(subset["tiles"].get(node) == [n, hits], f"Different cohort tile {name}/{node}")
            selected_tiles += 1
            points += n
            clips += len(hits)
        require(selected_tiles == len(subset["tiles"]), f"Extra cohort tiles in {name}")
        tiles += selected_tiles
    require(clips == sum(count(records[k], "tile_memberships") for k in keys), "Different cohort clip count")
    return dict(activities=len(keys), surveys=len(projects), tiles=tiles, uncut_points=points, clips=clips,
                buffered_memberships=sum(count(records[k], "buffered_points") for k in keys))


def verify_sources(root, records, plan, source):
    expected, wanted = selected(plan, index(root/"projects.csv", "survey"))
    previous, size, uncut = "", 0, 0
    objects = 0
    for r in grouped(root/"objects.csv.gz"):
        k = r["key"]
        require(previous < k and k in expected, f"Out of order or unplanned object {k}")
        equal(r, url=ORIGIN+k, uncut_points=expected[k])
        n = count(r, "bytes")
        require(n > 0 and DIGEST.fullmatch(r["sha256"]) and datetime.fromisoformat(r["retrieved"]).tzinfo,
                f"Incomplete receipt {k}")
        size += n
        uncut += expected[k] or 0
        previous, objects = k, objects+1
    require(objects == len(expected) == source["objects"] and size == source["bytes"]
            and uncut == source["uncut_points"], "Source totals differ")
    clips, points = 0, 0
    for k, record, rows in by_activity(root/"clips.csv.gz", records):
        members = wanted[k]
        area = None
        items, start = [], 0
        for path, r in zip(sorted(members), rows, strict=True):
            n = count(r, "points")
            if area is None:
                area = r["area_sha256"]
            equal(r, key=path, first_ordinal=start, end_exclusive=start+n, area_sha256=area)
            require(DIGEST.fullmatch(area) and DIGEST.fullmatch(r["sha256"]) and n <= expected[path],
                    "Invalid clip")
            if not n:
                equal(r, sha256=hashlib.sha256(b"").hexdigest())
            start += n
            items.append([path, n, r["sha256"]])
        data = json.dumps(items, separators=(",", ":")).encode()
        equal(record, tile_memberships=len(items), clip_sha256=hashlib.sha256(data).hexdigest(),
              buffered_points=start)
        clips += len(items)
        points += start
    require(clips == source["clips"] and points == source["buffered_memberships"], "Clip totals differ")
    print("Public receipts", objects, "bytes", size, "uncut points", uncut)
    print("Clips", clips, "buffered memberships", points, "including repeated locations")


def inventories(root):
    acquisition = checked(root/"acquisition.json", RECEIPTS)
    products(root, acquisition, ACQUISITION)
    data = checked(root/"measurements.json", MEASUREMENTS)
    products(root, data, FIELD)
    require(acquisition["selection"] == data["plan"] == PLAN and acquisition["footprints"] == FOOTPRINTS
            and acquisition["measurements"] == MEASUREMENTS and data["elevation"] == ELEVATION
            and data["table"] == EVENTS, "Wrong input releases")
    return acquisition, data


def verify(base, *, files=False, cohorts=False):
    source = base/"structure"
    root, history = source/"field", source/"history"
    checked(history/"manifest.json", PIN)
    plan = checked(source/"treatments-all.json", PLAN)
    units = checked(source/"footprints-first.json", FOOTPRINTS)["projects"]
    require(sha(base/"national/treatments.csv") == EVENTS
            and sha(source/"elevation-sources.json") == ELEVATION, "Original survey inputs changed")
    acquisition, data = inventories(root)
    history_manifest = json.loads((history/"manifest.json").read_bytes())
    for name in ("activities.csv", "cell-years.csv.gz", "membership.csv.gz"):
        require(sha(history/name) == history_manifest["products"][name]["sha256"], f"Changed {name}")
    require(sha(history/"activities.csv") == data["history"], "Wrong activity history")
    records = index(root/"structure.csv")
    events = index(base/"national/treatments.csv")
    prior = index(history/"activities.csv")
    require(len(records) == data["activities"] == 1357 and
            records.keys() == events.keys() == prior.keys() == plan["targets"].keys(), "Changed activity list")
    for k, r in records.items():
        target = plan["targets"][k]
        check_event(r, events[k], target, units[str(target["fid"])], prior[k])
        check_support(r)
        for name in ("surfaces", "sections", "terrain", "geotiff"):
            digest = r[name+"_sha256"]
            require(DIGEST.fullmatch(digest), f"Missing {name} hash for {k}")
            if files:
                suffix = ".tif" if name == "geotiff" else ".npz"
                require(sha(source/name/(k+suffix)) == digest, f"Changed {name}/{k}")
    for _, r, rows in by_activity(root/"height-profiles.csv", records):
        check_profile(r, rows)
    survey = summarize(records, index(root/"surveys.csv", "survey"), table(root/"quality.csv"))
    print("Activities", len(records), "surveys", len(plan["projects"]), "supported 3 m cells",
          survey["supported"], "of", survey["centers"])
    print("Normalized return memberships", survey["normalized_returns"], "sampled", survey["sampled_returns"])
    verify_sources(root, records, plan, acquisition)
    if cohorts:
        for name, years, pin in COHORTS:
            counts = cohort_counts(plan, records, checked(source/name, pin), years)
            print("Completion cohort", name, json.dumps(counts, sort_keys=True))
    del plan
    cells, expected = read_cells(history)
    groups = memberships(history, records, expected)
    for k, r, rows in by_activity(root/"native-grid.csv.gz", records):
        native(r, rows, cells, groups[k]["footprint"])
    print("Registered native pixels", survey["native_centers"], "boundary-only pixels",
          survey["extra_boundary_pixels"], "full temporal and support checks passed")
    if files:
        require(sha(source/"change.npz") == data["change"], "Different annual array")
        print("Rehashed", 4*len(records), "activity files and annual array")
    print("Acquisition SHA-256", sha(root/"acquisition.json"))
    print("Verified tables and receipts. Source bytes and geospatial transforms require the GIS replay.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("--files", action="store_true", help="Also rehash the activity files and annual array")
    parser.add_argument("--cohorts", action="store_true", help="Check the 2024 and 2023–25 selections against the full plan")
    args = parser.parse_args()
    verify(args.base, files=args.files, cohorts=args.cohorts)
