"""Offline CSV audit of the 1985–2025 treatment history, standard library only.

Read the portable tables without the GIS runtime, TIFFs or NumPy archives.
A successful audit confirms the published classification counts and joins.
It does not independently confirm satellite classification accuracy.
"""
import argparse
from collections import Counter
import csv
import gzip
import hashlib
import json
import math
from pathlib import Path

PIN = "76ef73d4cd1e8f147d25d7e17f27327f97f2ee38c4e164703f0e529ebb751614"
YEARS = range(1985, 2026)
CODES = set(range(17)) | {255}
ZONES = ("footprint", "interior", "unshared", "neighbour")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def table(path):
    with path.open(encoding="utf8", newline="") as f:
        yield from csv.DictReader(f)


def read_cells(root):
    cells, expected = {}, {}
    previous = -1
    with gzip.open(root/"cell-years.csv.gz", "rt", encoding="ascii", newline="") as f:
        reader = csv.reader(f)
        require(next(reader) == ["cell", "footprint_count", "neighbour_count", *map(str, YEARS)], "Years differ")
        for row in reader:
            cid, used, count = map(int, row[:3])
            values = bytes(map(int, row[3:]))
            require(cid > previous and ((used > 0 and count == 0) or (count > 0 and used == 0)), "Membership")
            require(len(values) == len(YEARS) and not set(values)-CODES, "Unknown class")
            cells[cid] = values
            expected[cid] = used or -count
            previous = cid
    return cells, expected


def memberships(root, roster, expected):
    seen = Counter()
    groups = {k: {z: [] for z in ZONES} for k in roster}
    with gzip.open(root/"membership.csv.gz", "rt", encoding="ascii", newline="") as f:
        reader = csv.reader(f)
        require(next(reader) == ["activity_cn", "cell", "zone", "interior_15m"], "Membership columns")
        for key, raw, zone, interior in reader:
            cid = int(raw)
            cells = groups[key]
            require(zone in ("footprint", "neighbour"), "Unknown group")
            require(not cells[zone] or cid > cells[zone][-1], "Duplicate or unordered membership")
            cells[zone].append(cid)
            if zone == "neighbour":
                require(interior == "" and expected[cid] < 0, "Treatment in neighbour set")
                seen[cid] -= 1
            else:
                require(expected[cid] > 0 and interior in ("0", "1"), "Invalid footprint")
                seen[cid] += 1
                if interior == "1":
                    cells["interior"].append(cid)
                if expected[cid] == 1:
                    cells["unshared"].append(cid)
    require(dict(seen) == expected, "Coverage totals disagree")
    return groups


def year_counts(traces):
    """Recalculate a complete annual row from the original class bytes."""
    previous = None
    earlier = set()
    for year, column in zip(YEARS, zip(*traces) if traces else [()]*len(YEARS), strict=True):
        counts = Counter(column)
        n = sum(counts[i] for i in range(1, 16))
        current = {i for i, v in enumerate(column) if v == 9}
        seen = {i for i, v in enumerate(column) if 1 <= v <= 15}
        pairs = len(seen & previous[0]) if previous else None
        row = dict(year=year, centers=len(traces), observed=n,
                   removal=counts[9] if n else None, wildfire=counts[7] if n else None,
                   growth=counts[14] if n else None, stable=counts[15] if n else None,
                   paired_prior=pairs, repeated_previous=len(current & previous[1]) if pairs else None,
                   repeated_any_prior_year=len(current & earlier) if n and previous else None,
                   after_observed_nonremoval=len((current & previous[0])-previous[1]) if pairs else None,
                   removal_pct=round(100*len(current)/n, 8) if n else None)
        yield row
        previous = (seen, current)
        earlier.update(current)


def contrast(traces, year):
    if year not in YEARS or year-5 not in YEARS:
        return None
    window = [t[year-1990:year-1984] for t in traces]
    full = [w for w in window if all(1 <= v <= 15 for v in w)]
    if not full:
        return None
    prev = sum(w[:5].count(9) for w in full)
    during = sum(w[5] == 9 for w in full)
    return (100*during-20*prev)/len(full)


def match(row, name, expected):
    value = row[name]
    if expected is None:
        ok = value == ""
    elif isinstance(expected, float):
        ok = value != "" and math.isclose(float(value), expected, rel_tol=0, abs_tol=6e-9)
    else:
        ok = value == str(expected)
    require(ok, f"{row.get('activity_cn', '')} {row.get('zone', '')} {row.get('year', '')} {name}")


def check_rows(root, cells, groups):
    annual = iter(table(root/"annual.csv"))
    n = paired = measured = rows = 0
    for key, activity in zip(groups, table(root/"activities.csv"), strict=True):
        require(key == activity["activity_cn"], "Activity order changed")
        year = int(activity["completed"][:4])
        changes = {}
        for zone in ZONES:
            traces = [cells[i] for i in groups[key][zone]]
            match(activity, zone+"_cells", len(traces))
            completion = None
            for counts in year_counts(traces):
                record = next(annual)
                require((key, zone) == (record["activity_cn"], record["zone"]), "Wrong spatial join")
                for name, val in counts.items():
                    match(record, name, val)
                if counts["year"] == year:
                    completion = counts
                rows += 1
            for col in ("observed", "removal", "fire", "growth"):
                value = None if completion is None else completion["wildfire" if col == "fire" else col]
                match(activity, f"{zone}_completed_{col}", value)
            if zone in ("footprint", "neighbour"):
                changes[zone] = contrast(traces, year)
                match(activity, zone+"_change_pp", changes[zone])
        excess = None
        if None not in changes.values():
            excess = changes["footprint"]-changes["neighbour"]
            paired += 1
        match(activity, "excess_change_pp", excess)
        measured += bool(activity["footprint_completed_observed"])
        n += 1
    require(next(annual, None) is None, "Extra annual result")
    return n, rows, measured, paired


def chronology(trace):
    n = trace.count(9)
    start = trace.find(b"\t")
    tail = trace[start+1:] if start >= 0 else b""
    valid = len(trace)-trace.count(0)-trace.count(16)-trace.count(255)
    between = trace[start+1:trace.rfind(b"\t")] if n > 1 else b""
    return (1, int(valid == len(trace)), valid, n, int(n > 0), int(n > 1),
            int(b"\t\t" in trace), int(any(1 <= v <= 15 and v != 9 for v in between)),
            int(7 in trace), int(7 in tail), int(14 in tail))


def check_spatial(root, cells, multiplicity):
    fields = ("unique_cells", "complete_support", "observed_cell_years", "removal_cell_years",
              "ever_removal", "multiple_removal_years", "adjacent_removal",
              "separated_by_observed_nonremoval", "ever_fire", "removal_then_fire", "removal_then_growth")
    for row in table(root/"locations.csv"):
        zone = row["zone"]
        keep = {"footprint": lambda n: n > 0, "neighbour": lambda n: n < 0,
                "multiple_activities": lambda n: n > 1}[zone]
        counts = [0]*len(fields)
        for cid, n in multiplicity.items():
            if keep(n):
                for i, value in enumerate(chronology(cells[cid])):
                    counts[i] += value
        for field, value in zip(fields, counts, strict=True):
            match(row, field, value)
        print(zone, "distinct", counts[0], "ever removal", counts[4],
              "repeat", counts[5], "adjacent", counts[6], "separated", counts[7])


def sensitivity(root):
    rows = list(table(root/"activities.csv"))
    earlier = [r for r in rows if r["survey_phase"] == "before"]
    gap = [r for r in earlier if int(r["gap_observed"] or 0)]
    print("Earlier acquisition", len(earlier), "whole years between", len(gap),
          "any removal", sum(int(r["gap_removal"]) > 0 for r in gap),
          "at least half", sum(2*int(r["gap_removal"]) >= int(r["gap_observed"]) for r in gap),
          "any wildfire", sum(int(r["gap_fire"]) > 0 for r in gap))

    def half(group, key):
        return sum(2*int(r[key+"_removal"]) >= int(r[key+"_observed"]) for r in group)

    for label in ("Clearcut", "Commercial Thin"):
        current = [r for r in rows if label in r["activity"] and int(r["footprint_completed_observed"] or 0)]
        common = [r for r in current if all(int(r[z+"_completed_observed"] or 0) for z in ZONES)]
        window = [r for r in common if all(int(r[z+"_three_year_observed"] or 0) for z in ZONES)]
        require(all(r["footprint_completed_observed"] == r["footprint_three_year_observed"]
                    for r in window), "Three-year footprint changed support")
        print(label, "half at completion", half(current, "footprint_completed"), "/", len(current),
              "four zones", len(common), [half(common, z+"_completed") for z in ZONES],
              "common three-year", len(window), "same year", half(window, "footprint_completed"),
              "union", half(window, "footprint_three_year"))


def verify(root):
    require(sha(root/"manifest.json") == PIN, "Not the documented series")
    manifest = json.loads((root/"manifest.json").read_bytes())
    for name, record in manifest["products"].items():
        p = root/name
        require(p.stat().st_size == record["bytes"] and sha(p) == record["sha256"], f"Changed {name}")
    cells, expected = read_cells(root)
    ids = [r["activity_cn"] for r in table(root/"activities.csv")]
    require(len(ids) == len(set(ids)) == 1357, "Incomplete roster")
    groups = memberships(root, ids, expected)
    inside = sum(n > 0 for n in expected.values())
    print("Manifest", PIN, len(manifest["products"]), "tables")
    print("Locations", len(cells), "footprint", inside, "neighbour", len(cells)-inside)
    print("Memberships", sum(abs(n) for n in expected.values()), "shared treatment",
          sum(n > 1 for n in expected.values()))
    n, rows, measured, paired = check_rows(root, cells, groups)
    print("Audited", n, "activities", rows, "zone-years", measured, "observed completion years",
          paired, "six-year matched comparisons")
    require((n, rows, measured, paired) == (1357, 222548, 1284, 1273), "Published counts changed")
    check_spatial(root, cells, expected)
    sensitivity(root)
    print("Portable tables only. Nearby pixels can include unrecorded work. No field validation.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("history", type=Path)
    verify(cli.parse_args().history)
