"""Independent checks of displacement tables, using only the display arrays.

Each shift changes the later lookup. Only earlier locations with five
same-day, valid later observations enter any of the five results.
"""
from collections import defaultdict
from datetime import date
import json
from math import isfinite
from statistics import median, quantiles

from atlas_audit_comparisons import check
from atlas_verify import count, index, number, products, require, sha

DIRECTIONS = ("center", "north", "east", "south", "west")
COUNTS = ("dated_in", "dated_out", "strata", "matched", "weight")
VALUES = (*DIRECTIONS, "max_change", "spans_zero")


def read_record(row, primary):
    check(row, **{k: primary[k] for k in ("activity_cn", "activity", "district", "completed", "before", "after")},
          primary_reason=primary["reason"], primary_weight=primary["weight"], primary_contrast=primary["contrast"])
    if not primary["weight"]:
        check(row, reason=primary["reason"], **dict.fromkeys(COUNTS+VALUES))
        return
    i, j, strata, matched, weight = [count(row, k) for k in COUNTS]
    require(i <= int(primary["dated_in"]) and j <= int(primary["dated_out"]) and
            100*matched <= weight <= min(int(primary["weight"]), i, j) and
            matched <= min(strata, int(primary["matched"])) and strata <= int(primary["strata"]) and
            bool(weight) == bool(matched) and bool(strata) == bool(i+j), "Impossible common support")
    reason = "ok"
    if weight < 500:
        reason = ("empty_zone" if min(int(primary["interior"]), int(primary["exterior"])) == 0 else
                  "no_dated_sample" if min(i, j) == 0 else "insufficient_weight")
    check(row, reason=reason)
    if reason != "ok":
        check(row, **dict.fromkeys(VALUES))
        return
    values = [number(row, k) for k in DIRECTIONS]
    require(all(abs(v) <= 4.000000000001 for v in values), "Impossible difference of changes")
    check(row, max_change=max(abs(x-values[0]) for x in values), spans_zero=min(values) < 0 < max(values))
    if (i, j) == (int(primary["dated_in"]), int(primary["dated_out"])):
        check(row, center=float(primary["contrast"]), weight=primary["weight"])


def read_groups(records, summary):
    groups = defaultdict(list)
    for row in records.values():
        label = row["activity"]
        groups["All records"].append(row)
        groups["Stand Clearcut" if label.startswith("Stand Clearcut") else label].append(row)
    require(groups.keys() == summary.keys(), "Inconsistent displacement categories")
    for label, rows in groups.items():
        values = [float(r["max_change"]) for r in rows if r["reason"] == "ok"]
        q = quantiles(values, n=20, method="inclusive")[-1] if len(values) > 1 else next(iter(values), None)
        check(summary[label], activities=len(rows), primary=sum(r["primary_reason"] == "ok" for r in rows),
              supported=len(values), spans_zero=sum(r["spans_zero"] == "True" for r in rows),
              median_change=median(values) if values else None, p95_change=q, max_change=max(values, default=None))


def load(study):
    path = study.dest/"alignment.json"
    manifest = json.loads(path.read_bytes())
    require(manifest["method"] == "fixed-cardinal-3m-v1" and manifest["views"] == study.pin,
            "Displacement results belong to a different image release")
    products(study.dest, manifest, {"alignment.csv", "alignment-summary.csv"})
    records = index(study.dest/"alignment.csv")
    require(records.keys() == study.results.keys(), "Incomplete displacement rows")
    for key, row in records.items():
        read_record(row, study.results[key]["primary"])
    read_groups(records, index(study.dest/"alignment-summary.csv", "activity_group"))
    return records, sha(path)


def recount(row, zones, width, samples):
    """Accumulate the five differences at once without array shifts or wrapping."""
    if not row["weight"]:
        return
    (a, first), (b, last) = [samples[row[k]] for k in ("before", "after")]
    require(width > 0 and not len(zones) % width and
            all(len(s) == len(zones) for s in (a, b, first, last)), "Misaligned 3 m grid")
    pairs = defaultdict(lambda: [[0]+[0.]*5, [0]+[0.]*5])
    totals = [0, 0]
    for i in range(width, len(zones)-width):
        if zones[i] not in (5, 13, 16, 48) or i % width in (0, width-1):
            continue
        if not first[i] or not last[i] or not isfinite(a[i]):
            continue
        at = (i, i-width, i+1, i+width, i-1)
        if any(last[j] != last[i] or not isfinite(b[j]) for j in at):
            continue
        which = int(zones[i] in (16, 48))
        totals[which] += 1
        group = pairs[first[i], last[i]][which]
        group[0] += 1
        for k, j in enumerate(at, 1):
            group[k] += b[j]-a[i]
    check(row, strata=len(pairs), dated_in=totals[0], dated_out=totals[1])
    completion = date.fromisoformat(row["completed"]).toordinal()
    weight = matched = 0
    sums = [0.]*5
    for (first_day, last_day), (inside, outside) in sorted(pairs.items()):
        size = min(inside[0], outside[0])
        if size < 100 or not (0 < completion-first_day <= 1096 and 0 < last_day-completion <= 1096):
            continue
        weight += size
        matched += 1
        for k in range(5):
            sums[k] += size * (inside[k+1]/inside[0]-outside[k+1]/outside[0])
    check(row, weight=weight, matched=matched)
    if weight >= 500:
        check(row, **{k: v/weight for k, v in zip(DIRECTIONS, sums, strict=True)})
