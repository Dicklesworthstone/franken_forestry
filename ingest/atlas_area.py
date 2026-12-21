"""Account for reported acres and mapped ground across the two FACTS layers.

Verify original layer IDs as well as activity IDs. Keep planned and
accomplished quantities, geometry and comparison-grid support distinct.
No activity is replaced, discarded or corrected on the basis of acreage.
"""
import argparse
from collections import Counter, defaultdict
from datetime import datetime, timezone
import gzip
import csv
import hashlib
from itertools import combinations
import json
import math
from pathlib import Path

from atlas_structure import csv_bytes, write
from atlas_verify import EVENTS, PIN, checked, index, require, sha
from atlas_verify_aerial import CALENDAR, WINDOWS, ZONES

SOURCE = "49d20401943dd45a70d62b399178889f7155527766d62c31ff1915d994223a6e"
ACRE = 4046.8564224
GRIDS = (1, 3, 30)


def day(milliseconds):
    return datetime.fromtimestamp(milliseconds/1000, timezone.utc).date()


def inputs(base):
    folder = base/"us-timberland"/"harvest"
    home = checked(folder/"sources.json", SOURCE)
    roster = base/"national"/"treatments.csv"
    require(sha(roster) == EVENTS, "Different activities")
    original, events = {}, index(roster)
    for level in (0, 11):
        def load(name):
            file = f"{name}-{level}."+("geojson" if name == "events" else "json")
            return checked(folder/file, home["source"][file]["sha256"])

        reference = load("ids")
        records = load("events")["features"]
        field = reference["objectIdFieldName"]
        ids = [r["properties"][field] for r in records]
        require(sorted(ids) == sorted(reference["objectIds"]) and len(ids) == len(set(ids)),
                "Unexpected or repeated source object")
        for r in records:
            p = r["properties"]
            k = p["activity_cn"]
            plan, end = day(p["date_planned"]), day(p["date_completed"])
            e = events[k]
            require(k not in original and p["uom"] == "ACRES" and plan <= end and p["nbr_units_planned"] >= 0
                    and p["nbr_units_accomplished"] > 0 and float(e["reported_acres"]) == p["nbr_units_accomplished"]
                    and p["activity_name"] == e["activity"] and p["admin_district_name"] == e["district"]
                    and e["completed"] == end.isoformat(), f"Different report for {k}")
            original[k] = dict(activity_cn=k, layer=level, objectid=p[field], state=e["state"],
                               forest=p["admin_forest_name"], district=e["district"], facts_id=p["facts_id"],
                               activity_unit_cn=p["activity_unit_cn"], activity_code=p["activity_code"],
                               activity=e["activity"], method=p["method_desc"], planned=plan.isoformat(),
                               completed=e["completed"], fy_planned=p["fy_planned"], fy_completed=p["fy_completed"],
                               planned_ac=p["nbr_units_planned"], reported_ac=p["nbr_units_accomplished"])
    require(original.keys() == events.keys() and len(events) == 1357, "Activity list differs")
    return original


def native_centers(root, keys):
    folder = root/"history"
    meta = checked(folder/"manifest.json", PIN)
    path = folder/"membership.csv.gz"
    require(sha(path) == meta["products"][path.name]["sha256"], "Different native locations")
    locations = defaultdict(set)
    with gzip.open(path, "rt", encoding="ascii", newline="") as f:
        for r in csv.DictReader(f):
            if r["zone"] == "footprint":
                group = locations[int(r["cell"])]
                require(r["activity_cn"] not in group, "Repeated cell")
                group.add(r["activity_cn"])
    by_event, shared, totals, pairs = Counter(), Counter(), Counter(), Counter()
    for group in locations.values():
        totals[len(group)] += 1
        by_event.update(group)
        if len(group) > 1:
            shared.update(group)
            pairs.update(combinations(sorted(group), 2))
    require(by_event.keys() == set(keys), "Missing native observations")
    return {k: (by_event[k], shared[k]) for k in keys}, dict(totals), dict(pairs)


def validate_units(raw):
    names, units = defaultdict(set), defaultdict(list)
    for k, r in raw.items():
        unit = r["activity_unit_cn"]
        require(unit and r["facts_id"], "Missing administrative identifier")
        names[r["facts_id"]].add(unit)
        units[unit].append(k)
    require(all(len(v) == 1 for v in names.values()) and
            all(len({raw[k]["facts_id"] for k in v}) == 1 for v in units.values()), "Ambiguous reporting unit")
    return {k: sorted(v) for k, v in sorted(units.items())}


def aggregate(keys, raw, areas, pieces, grids):
    units = validate_units(raw)
    by_order, by_record, unit_areas, pairs = Counter(), defaultdict(Counter), defaultdict(Counter), Counter()
    for row in pieces:
        ids, size = row["members"].split("|"), row["mapped_ac"]
        n = len(ids)
        require(ids == sorted(set(ids)) and row["multiplicity"] == n, "Ambiguous intersections")
        by_order[n] += size
        for key in ids:
            when = raw[key]["completed"]
            part = by_record[key]
            part["exclusive" if n == 1 else "shared"] += size
            for sign, attr in ((-1, "earlier"), (0, "same_day"), (1, "later")):
                if any((raw[j]["completed"] > when)-(raw[j]["completed"] < when) == sign
                       for j in ids if j != key):
                    part[attr] += size
        for pair in combinations(ids, 2):
            pairs[pair] += size
        for unit, members in Counter(raw[key]["activity_unit_cn"] for key in ids).items():
            unit_areas[unit]["distinct"] += size
            if members > 1:
                unit_areas[unit]["shared_within_unit"] += size
    linked = Counter(k for pair in pairs for k in pair)
    ledger = []
    for k in keys:
        data, area, total = by_record[k], areas[k], raw[k]["reported_ac"]
        mapped = area["mapped_ac"]
        ratio = mapped/total
        require(math.isclose(mapped, data["exclusive"]+data["shared"], abs_tol=1.e-8), "Lost area")
        unit = units[raw[k]["activity_unit_cn"]]
        row = dict(raw[k], **area, unit_records=len(unit), mapped_minus_reported_ac=mapped-total,
                   mapped_over_reported=ratio, differs_over_10pct=abs(ratio-1) > .1,
                   differs_over_25pct=abs(ratio-1) > .25, differs_over_twofold=ratio < .5 or ratio > 2,
                   overlap_records=linked[k], exclusive_ac=data["exclusive"], shared_ac=data["shared"],
                   shared_earlier_ac=data["earlier"], shared_same_day_ac=data["same_day"], shared_later_ac=data["later"])
        for scale in GRIDS:
            n, overlap = grids[scale][0][k]
            row[f"centers_{scale}m"] = n
            row[f"shared_centers_{scale}m"] = overlap
            row[f"grid_{scale}m_ac"] = n*scale**2/ACRE
        ledger.append(row)
    links = []
    for a, b in sorted(set(pairs).union(*(grids[q][2] for q in GRIDS))):
        area = pairs[a, b]
        row = dict(activity_a=a, activity_b=b, completed_a=raw[a]["completed"], completed_b=raw[b]["completed"],
                   same_unit=raw[a]["activity_unit_cn"] == raw[b]["activity_unit_cn"], overlap_ac=area,
                   pct_a=100*area/areas[a]["mapped_ac"], pct_b=100*area/areas[b]["mapped_ac"])
        for scale in GRIDS:
            row[f"centers_{scale}m"] = grids[scale][2].get((a, b), 0)
        links.append(row)
    orders = []
    for m in range(1, max(max(by_order), *(max(grids[q][1]) for q in GRIDS))+1):
        row = dict(multiplicity=m, distinct_ac=by_order[m], membership_ac=m*by_order[m])
        for scale in GRIDS:
            row[f"centers_{scale}m"] = grids[scale][1].get(m, 0)
        orders.append(row)
    groups = []
    for unit, group in units.items():
        dates = [raw[k]["completed"] for k in group]
        groups.append(dict(activity_unit_cn=unit, facts_id=raw[group[0]]["facts_id"], activities=len(group),
                           first=min(dates), last=max(dates), completion_days=len(set(dates)),
                           planned_ac=math.fsum(raw[k]["planned_ac"] for k in group),
                           reported_ac=math.fsum(raw[k]["reported_ac"] for k in group),
                           membership_ac=math.fsum(areas[k]["mapped_ac"] for k in group),
                           distinct_ac=unit_areas[unit]["distinct"],
                           shared_within_unit_ac=unit_areas[unit]["shared_within_unit"]))
    return ledger, links, orders, groups


def run(base, *, replay=False):
    from atlas_area_geometry import fine_centers, measure
    from lidar_footprints import activities
    root = base/"structure"
    raw = inputs(base)
    _, original = activities(base)
    keys = sorted(raw)
    areas, pieces = measure(keys, original)
    grids = {q: fine_centers(root, keys, q) for q in (1, 3)}
    grids[30] = native_centers(root, keys)
    rows, links, cover, groups = aggregate(keys, raw, areas, pieces, grids)
    outputs = {"activities.csv": csv_bytes(rows), "overlap.csv": csv_bytes(links),
               "multiplicity.csv": csv_bytes(cover), "reporting-units.csv": csv_bytes(groups),
               "regions.csv.gz": csv_bytes(pieces, compressed=True)}
    manifest = dict(source=SOURCE, table=EVENTS, history=PIN, calendar=CALENDAR, windows=WINDOWS, zones=ZONES,
                    products={k: dict(bytes=len(v), sha256=hashlib.sha256(v).hexdigest()) for k, v in outputs.items()})
    outputs["manifest.json"] = (json.dumps(manifest, indent=2, sort_keys=True)+"\n").encode()
    write(root/"area", outputs, replay)
    print("Activities", len(rows), "units", len(groups), "intersections", len(links),
          "plan differs", sum(r["planned_ac"] != r["reported_ac"] for r in rows))
    for k in ("parts", "holes", "planned_ac", "reported_ac", "mapped_ac", "ellipsoid_ac", "differs_over_10pct",
              "differs_over_25pct", "differs_over_twofold"):
        print(k, math.fsum(r[k] for r in rows))
    for row in cover:
        print(row)
    print("Mapped distinct acres", math.fsum(r["distinct_ac"] for r in cover))
    print("Overlapping records and grid center counts. No inferred corrections or acreage certification.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--replay", action="store_true")
    opts = cli.parse_args()
    run(opts.base, replay=opts.replay)
