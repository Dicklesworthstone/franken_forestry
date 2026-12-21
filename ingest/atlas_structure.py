"""Within-activity comparisons of a dated survey and annual satellite classes.

The pre-specified rules are in docs/timberland/README.md. Only standard
Python and the published tables are needed. Each center gets exactly one
disposition per comparison. A comparison can fail even if both groups exist.
A row in a second activity counts again as an activity membership.
"""
import argparse
from collections import Counter, defaultdict
import csv
from datetime import date
import gzip
import hashlib
import io
import json
import math
from pathlib import Path
from statistics import median, fmean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_verify import (EVENTS, FIELD, PIN, PLAN, YEARS, by_activity, checked,
                          index, memberships, native, products, read_cells, require, sha)


METHODS = ("primary", "all_centers", "any_gap", "full_unit", "terrain", "three_years")
MEASURES = dict(height_m="mean_first_p95_m", cover_pp="mean_first_over5_pct",
                terrain_m="mean_ground_m", slope_pp="mean_slope_pct")
FLAGS = ("outside_series", "same_year", "partial_unit", "edge", "shared", "sparse",
         "missing_gap", "disturbed_gap", "missing_class", "removal", "other")
OBSERVED = frozenset(range(1, 16))


def timing(record, method):
    start, end, work = (date.fromisoformat(record[f]).year for f in ("survey_start", "survey_end", "completed"))
    radius = int(method == "three_years")
    first, last = work-radius, work+radius
    require(start <= end and start in YEARS and end in YEARS, "Survey date range")
    if end < first:
        return "before", first, last, range(end+1, first)
    if start > last:
        return "after", first, last, range(last+1, start)
    return "overlap", first, last, range(0)


def disposition(pixel, trace, core, unique, method, gap, first, last):
    if method != "all_centers":
        if not core:
            return "edge"
        if not unique:
            return "shared"
    if int(pixel["supported"]) < 80:
        return "sparse"
    if method != "any_gap":
        intervening = set(trace[y-YEARS.start] for y in gap)
        if not intervening <= OBSERVED:
            return "missing_gap"
        if intervening.intersection((7, 9)):
            return "disturbed_gap"
    observed = trace[first-YEARS.start:last-YEARS.start+1]
    if not set(observed) <= OBSERVED:
        return "missing_class"
    return "removal" if 9 in observed else "other"


def means(rows):
    return {name: fmean(float(r[measure]) for r in rows) if rows else None
            for name, measure in MEASURES.items()}


def compare_bin(key, pair, low=None, slope=None):
    a, b = pair["removal"], pair["other"]
    out = dict(activity_cn=key, elevation_lower_m=low, slope_lower_pct=slope, removal=len(a),
               other=len(b), weight=min(len(a), len(b)))
    for group, rows in (("removal", a), ("other", b)):
        out.update({group+"_"+k: v for k, v in means(rows).items()})
    return out


def terrain(key, pair):
    bins = defaultdict(lambda: {"removal": [], "other": []})
    for group, rows in pair.items():
        for r in rows:
            block = tuple(5*math.floor(float(r[f])/5) for f in ("mean_ground_m", "mean_slope_pct"))
            bins[block][group].append(r)
    return [compare_bin(key, bins[block], *block) for block in sorted(bins)]


def evaluate(record, method, pixels, cells, core, unique):
    phase, first, last, gap = timing(record, method)
    early = None
    if first not in YEARS or last not in YEARS:
        early = "outside_series"
    elif phase == "overlap":
        early = "same_year"
    elif method == "full_unit" and record["full_footprint"] == "False":
        early = "partial_unit"
    flags = {}
    pair = {"removal": [], "other": []}
    for cid, p in pixels.items():
        flag = early or disposition(p, cells[cid], cid in core, cid in unique, method, gap, first, last)
        flags[cid] = flag
        if flag in pair:
            pair[flag].append(p)
    totals = Counter(flags.values())
    key = record["activity_cn"]
    bins = terrain(key, pair) if method == "terrain" else [compare_bin(key, pair)]
    common = [row for row in bins if row["weight"]]
    weight = sum(r["weight"] for r in common)
    reason = early or ("ok" if weight >= 5 else "limited_pixels" if min(map(len, pair.values())) < 5
                       else "limited_pairs")
    info = {k: record[k] for k in ("activity_cn", "activity", "completed", "district", "state", "survey",
                                    "survey_start", "survey_end", "full_footprint")}
    info.update(method=method, survey_position=phase, start_year=first, end_year=last,
                gap_years=len(gap), reason=reason, centers=len(pixels))
    info.update({f: totals[f] for f in FLAGS})
    info.update(terrain_bins=len(bins) if method == "terrain" else None,
                common_bins=len(common) if method == "terrain" else None,
                lesser_count=weight)
    for col in MEASURES:
        for group in ("removal", "other"):
            k = group+"_"+col
            # The ordinary estimate weights every center inside its own
            # group equally. Terrain matching uses common bin weights.
            info[k] = (math.fsum(r["weight"]*r[k] for r in common)/weight if weight else None)
        info["difference_"+col] = (info["removal_"+col]-info["other_"+col] if reason == "ok" else None)
    return info, flags, bins if method == "terrain" else []


def activity(record, rows, cells, groups):
    """Keep IDs in native row-major order including unobserved and censored locations."""
    rows = list(rows)
    native(record, rows, cells, groups["footprint"])
    require(record["full_footprint"] in ("True", "False"), "Survey completeness")
    pixels = {int(r["cell_id"]): r for r in rows if r["native_inside"] == "True"}
    core, unique = set(groups["interior"]), set(groups["unshared"])
    decisions, estimates, strata = {}, [], []
    for method in METHODS:
        info, flags, bins = evaluate(record, method, pixels, cells, core, unique)
        decisions[method] = flags
        estimates.append(info)
        strata.extend(bins)
    labels = (dict(activity_cn=record["activity_cn"], cell_id=cid,
                   **{v: decisions[v][cid] for v in METHODS}) for cid in pixels)
    return estimates, labels, strata


def quartile(xs, numerator):
    i, r = divmod((len(xs)-1)*numerator, 4)
    return xs[i] if not r else ((4-r)*xs[i]+r*xs[i+1])/4


def describe(data):
    xs = sorted(x for _, x in data)
    areas = {a for a, _ in data}
    omissions = []
    if len(areas) > 1:
        for removed in sorted(areas):
            omissions.append(fmean(x for area, x in data if area != removed))
    return dict(supported=len(data), districts=len(areas), positive=sum(x > 0 for x in xs),
                positive_pct=100*sum(x > 0 for x in xs)/len(xs) if xs else None,
                mean=fmean(xs) if xs else None, q25=quartile(xs, 1) if xs else None,
                median=median(xs) if xs else None, q75=quartile(xs, 3) if xs else None,
                min_drop_district=min(omissions, default=None), max_drop_district=max(omissions, default=None))


def summary(estimates):
    groups, primary = defaultdict(list), {}
    for r in estimates:
        if r["method"] == "primary":
            primary[r["activity_cn"]] = r
        label = "Stand Clearcut" if r["activity"].startswith("Stand Clearcut") else r["activity"]
        for grouping in ("All records", label):
            groups[grouping, r["survey_position"], r["method"]].append(r)
    for (label, phase, variant), rows in sorted(groups.items()):
        failures = Counter(r["reason"] for r in rows)
        common = [r for r in rows if r["reason"] == "ok" and primary[r["activity_cn"]]["reason"] == "ok"]
        for col in MEASURES:
            field = "difference_"+col
            details = describe([(r["district"], r[field]) for r in rows if r["reason"] == "ok"])
            # Show changes for the very same activities. Do not let a
            # changing set of eligible IDs explain a difference of means.
            aligned = [primary[r["activity_cn"]][field] for r in common]
            revised = [r[field] for r in common]
            yield dict(activity_group=label, survey_position=phase, method=variant, measure=col,
                       activities=len(rows), outside_series=failures["outside_series"],
                       same_year=failures["same_year"], partial_unit=failures["partial_unit"],
                       limited_pixels=failures["limited_pixels"], limited_pairs=failures["limited_pairs"],
                       **details, common_primary=len(common), primary_mean=fmean(aligned) if common else None,
                       variant_mean=fmean(revised) if common else None,
                       change_from_primary=fmean(b-a for a, b in zip(aligned, revised, strict=True))
                       if common else None)



def csv_bytes(rows, *, compressed=False):
    stream = io.StringIO(newline="")
    writer = None
    for r in rows:
        if writer is None:
            writer = csv.DictWriter(stream, fieldnames=list(r), lineterminator="\n")
            writer.writeheader()
        require(r.keys() == set(writer.fieldnames), "Variable CSV schema")
        writer.writerow(r)
    require(writer is not None, "Empty output")
    raw = stream.getvalue().encode()
    if not compressed:
        return raw
    dest = io.BytesIO()
    with gzip.GzipFile(fileobj=dest, mode="wb", mtime=0, compresslevel=5) as sink:
        sink.write(raw)
    return dest.getvalue()


def write(folder, data, replay):
    for name, body in data.items():
        p = folder/name
        if replay or p.exists():
            require(p.read_bytes() == body, f"Different file {name}")
    if not replay:
        folder.mkdir(exist_ok=True)
        for name, body in data.items():
            dest = folder/name
            if not dest.exists():
                with dest.open("xb") as f:
                    f.write(body)
    for name, body in data.items():
        require((folder/name).read_bytes() == body, "Incomplete write")
        print(name, len(body), hashlib.sha256(body).hexdigest(), flush=True)


def field_inputs(base):
    source = base/"structure"
    folder, history = source/"field", source/"history"
    specification = checked(history/"manifest.json", PIN)
    for f in ("membership.csv.gz", "cell-years.csv.gz", "activities.csv"):
        require(sha(history/f) == specification["products"][f]["sha256"], f"Changed history {f}")
    measured = json.loads((folder/"measurements.json").read_bytes())
    products(folder, measured, FIELD)
    require(measured["plan"] == PLAN and measured["table"] == EVENTS and
            measured["history"] == sha(history/"activities.csv"), "Incompatible field collection")
    roster = index(folder/"structure.csv")
    prior = index(history/"activities.csv")
    require(len(roster) == 1357 and roster.keys() == prior.keys(), "Wrong roster")
    for key, r in roster.items():
        require(all(r[k] == prior[key][k] for k in ("activity", "district", "state", "completed",
                                                     "survey", "survey_start", "survey_end")), "Stale dates")
    cells, counts = read_cells(history)
    groups = memberships(history, roster, counts)
    return folder, roster, cells, groups


def run(base, *, replay=False):
    folder, roster, cells, groups = field_inputs(base)
    estimates, strata = [], []

    def ids():
        for key, r, group in by_activity(folder/"native-grid.csv.gz", roster):
            rows, labels, bins = activity(r, group, cells, groups[key])
            estimates.extend(rows)
            strata.extend(bins)
            yield from labels

    raw = csv_bytes(ids(), compressed=True)
    require(len(estimates) == 1357*len(METHODS), "Lost an activity")
    counts = sum(e["centers"] for e in estimates if e["method"] == "primary")
    require(counts == 418508, "Lost an activity pixel")
    aggregates = list(summary(estimates))
    data = {"structure-membership.csv.gz": raw, "structure-contrasts.csv": csv_bytes(estimates),
            "structure-bins.csv": csv_bytes(strata), "structure-groups.csv": csv_bytes(aggregates)}
    manifest = dict(history=PIN, measurements=sha(folder/"measurements.json"), memberships=counts,
                    activities=len(roster), products={k: dict(bytes=len(v), sha256=hashlib.sha256(v).hexdigest())
                                                     for k, v in data.items()})
    data["structure-comparison.json"] = (json.dumps(manifest, indent=2, sort_keys=True)+"\n").encode()
    write(folder, data, replay)
    print("Activity comparisons", len(estimates), "memberships", counts, "bins", len(strata))
    for row in aggregates:
        if (row["activity_group"] in ("All records", "Stand Clearcut", "Commercial Thin")
                and row["method"] == "primary" and row["measure"] == "height_m"):
            print(row)
    print("Within one recorded footprint and one selected survey. No causal or volume interpretation.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--replay", action="store_true")
    opts = cli.parse_args()
    run(opts.base, replay=opts.replay)
