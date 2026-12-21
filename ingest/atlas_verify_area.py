"""Offline consistency checks of all activity acreage denominators.

Reconstruct shared, earlier, later and distinct acres from the membership
regions and compare with the source attributes and grid counts. Geometric
reprocessing is a separate replay through atlas_area.py.
"""
import argparse
from collections import Counter, defaultdict
from itertools import combinations
import math
from pathlib import Path
from statistics import median, quantiles
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_area import ACRE, GRIDS, inputs
from atlas_verify import checked, count, equal, grouped, index, products, require, table
from atlas_verify_history import match
from atlas_verify_grids import inventory as grid_inventory, totals as grid_totals

RELEASE = "c98bfbbcc58e386169d54d0e78a64bf196700915e980f9f91a6367958a8b1b05"
FILES = {"activities.csv", "overlap.csv", "multiplicity.csv", "regions.csv.gz", "reporting-units.csv"}


def regions(data, rows):
    """Every polygon and reporting unit can be recovered from the shared regions."""
    labels = Counter()
    by_area, pairs, groups = defaultdict(Counter), Counter(), defaultdict(Counter)
    seen = set()
    for region in data:
        keys = region["members"].split("|")
        size = float(region["mapped_ac"])
        require(keys == sorted(set(keys)) and set(keys) <= rows.keys() and tuple(keys) not in seen
                and len(keys) == count(region, "multiplicity") and count(region, "regions")
                and math.isfinite(size) and size > 0, "Invalid membership region")
        seen.add(tuple(keys))
        labels[len(keys)] += size
        days = [rows[k]["completed"] for k in keys]
        units = Counter(rows[k]["activity_unit_cn"] for k in keys)
        for unit, n in units.items():
            groups[unit]["distinct_ac"] += size
            if n > 1:
                groups[unit]["shared_within_unit_ac"] += size
        for k in keys:
            day = rows[k]["completed"]
            result = by_area[k]
            result["mapped_ac"] += size
            result["exclusive_ac" if len(keys) == 1 else "shared_ac"] += size
            if min(days) < day:
                result["shared_earlier_ac"] += size
            if max(days) > day:
                result["shared_later_ac"] += size
            if days.count(day) > 1:
                result["shared_same_day_ac"] += size
        for pair in combinations(keys, 2):
            pairs[pair] += size
    require(by_area.keys() == rows.keys(), "Missing activity region")
    return labels, by_area, pairs, groups


def verify_event(row, raw, totals, calendar, zones, history, field, registration=None):
    equal(row, **raw)
    for key in ("mapped_ac", "exclusive_ac", "shared_ac", "shared_earlier_ac", "shared_same_day_ac", "shared_later_ac"):
        match(row, key, totals[key])
    mapped = float(row["mapped_ac"])
    reported = float(row["reported_ac"])
    require(min(mapped, reported, float(row["ellipsoid_ac"])) > 0 and count(row, "parts") > 0, "Empty area")
    match(row, "difference_m2", (mapped-float(row["ellipsoid_ac"]))*ACRE)
    match(row, "mapped_minus_reported_ac", mapped-reported)
    match(row, "mapped_over_reported", mapped/reported)
    equal(row, differs_over_10pct=abs(mapped-reported) > .1*reported,
          differs_over_25pct=abs(mapped-reported) > .25*reported,
          differs_over_twofold=max(mapped, reported) > 2*min(mapped, reported))
    equal(row, centers_1m=calendar["pixels"], centers_3m=zones["inside"], shared_centers_3m=zones["shared"],
          centers_30m=history["footprint_cells"], shared_centers_30m=history["shared_cells"])
    if field is not None:
        require(registration is not None, "Missing survey and aerial crosswalk")
        grid_totals(registration, count(field, "centers"), count(field, "core_centers"),
                    count(row, "centers_3m"), field["surfaces_sha256"])
        equal(row, centers_30m=field["native_centers"])
    for q in GRIDS:
        n = count(row, f"centers_{q}m")
        require(count(row, f"shared_centers_{q}m") <= n, "Too many shared centers")
        match(row, f"grid_{q}m_ac", n*q*q/ACRE)


def verify(base, *, field=False):
    from atlas_verify_aerial import CALENDAR, ZONES
    raw = inputs(base)
    source = base/"structure"
    folder = source/"area"
    manifest = checked(folder/"manifest.json", RELEASE)
    products(folder, manifest, FILES)
    rows = index(folder/"activities.csv")
    require(rows.keys() == raw.keys(), "Unrecognized activity")
    labels, totals, pairs, groups = regions(grouped(folder/"regions.csv.gz"), rows)
    cal = checked(source/"aerial"/"calendar.json", CALENDAR)["records"]
    zones = checked(source/"aerial"/"zones.json", ZONES)["entries"]
    history = index(source/"history"/"activities.csv")
    measured = index(source/"field"/"structure.csv") if field else None
    inventory = grid_inventory(source) if field else None
    grids = inventory["activities"] if field else None
    if field:
        require(measured.keys() == grids.keys() == rows.keys(), "Different field and area rosters")
    units = defaultdict(list)
    for k, r in rows.items():
        verify_event(r, raw[k], totals[k], cal[k], zones[k]["counts"], history[k],
                     measured[k] if field else None, grids[k] if field else None)
        units[r["activity_unit_cn"]].append(r)
    summaries = index(folder/"reporting-units.csv", "activity_unit_cn")
    require(units.keys() == summaries.keys() == groups.keys(), "Unknown unit")
    for k, r in summaries.items():
        sample = units[k]
        dates = sorted(p["completed"] for p in sample)
        equal(r, activities=len(sample), first=dates[0], last=dates[-1], completion_days=len(set(dates)))
        for p in sample:
            equal(p, facts_id=r["facts_id"], unit_records=len(sample))
        for col in ("distinct_ac", "shared_within_unit_ac"):
            match(r, col, groups[k][col])
        for dest, col in (("planned_ac", "planned_ac"), ("reported_ac", "reported_ac"), ("membership_ac", "mapped_ac")):
            match(r, dest, math.fsum(float(p[col]) for p in sample))
    edges, linked, centers = set(), Counter(), Counter()
    for link in table(folder/"overlap.csv"):
        a, b = link["activity_a"], link["activity_b"]
        require(a < b and (a, b) not in edges, "Repeated or unordered intersection")
        edges.add((a, b))
        equal(link, completed_a=rows[a]["completed"], completed_b=rows[b]["completed"],
              same_unit=rows[a]["activity_unit_cn"] == rows[b]["activity_unit_cn"])
        area = pairs.pop((a, b))
        linked.update((a, b))
        match(link, "overlap_ac", area)
        for label, k in (("a", a), ("b", b)):
            match(link, "pct_"+label, 100*area/float(rows[k]["mapped_ac"]))
        for q in GRIDS:
            centers[q] += count(link, f"centers_{q}m")
    require(not pairs, "Missing pair")
    for k, r in rows.items():
        equal(r, overlap_records=linked[k])
    orders = {int(k): v for k, v in index(folder/"multiplicity.csv", "multiplicity").items()}
    require(orders.keys() == labels.keys(), "Unknown multiplicity")
    for n, r in orders.items():
        match(r, "distinct_ac", labels[n])
        match(r, "membership_ac", labels[n]*n)
    print("Activity IDs", len(rows), "administrative units", len(units), "overlap pairs", len(edges))
    for q in GRIDS:
        totals = {n: count(r, f"centers_{q}m") for n, r in orders.items()}
        require(sum(math.comb(n, 2)*v for n, v in totals.items()) == centers[q], "Pairwise grid mismatch")
        for prefix, least in (("centers", 1), ("shared_centers", 2)):
            require(sum(v*n for n, v in totals.items() if n >= least) ==
                    sum(count(r, f"{prefix}_{q}m") for r in rows.values()), "Grid mismatch")
        errors = [100*abs(float(r[f"grid_{q}m_ac"])/float(r["mapped_ac"])-1) for r in rows.values()]
        print(q, "m distinct centers", sum(totals.values()), "absolute % difference from polygon median p95 max",
              median(errors), quantiles(errors, n=20, method="inclusive")[-1], max(errors))
        if field and q == 3:
            require(sum(totals.values()) == inventory["totals"]["aerial_distinct"]
                    and sum(v for n, v in totals.items() if n > 1) == inventory["totals"]["aerial_shared"],
                    "Different image grid in the area and boundary studies")
            survey = [100*abs(count(measured[k], "centers")*9/ACRE/float(r["mapped_ac"])-1)
                      for k, r in rows.items()]
            print("3 m survey distinct centers", inventory["totals"]["survey_distinct"],
                  "absolute % difference from polygon median p95 max",
                  median(survey), quantiles(survey, n=20, method="inclusive")[-1], max(survey))
    print("Distinct mapped acres", math.fsum(labels.values()), "shared", math.fsum(v for n, v in labels.items() if n > 1))
    print("Field crosswalk", field, "area manifest", RELEASE)
    print("Agreement with retained reporting fields and area accounting only. Extent treated remains unverified.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--field", action="store_true")
    opts = cli.parse_args()
    verify(opts.base, field=opts.field)
