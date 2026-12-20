"""Report LCMS classifications by location, treatment and comparison area.

A treatment-year is one reporting unit. A spatial total uses one native
location once. A nearby location can serve different records. No estimator
assumes independent observations, no unrecorded work, or causal effects.
"""
import argparse
from collections import Counter, defaultdict
import csv
import gzip
import io
import json
from pathlib import Path

import numpy as np

from atlas_capture import digest, YEARS
from lidar_footprints import activities, check, HASHES, TABLE
from lidar_points import sha
from lidar_surfaces import inventory, write
from lidar_tiles import FOOTPRINT_HASH, source_name
from treatment_history import (CATEGORIES, CORE_M, GRID_PIN, INNER_M, LOCATION_FILE,
                               OBSERVATION_FILE, OUTER_M, ordered, reconcile, supported)

ZONES = ("footprint", "interior", "unshared", "neighbour")
START, END = YEARS[0], YEARS[-1]


def load_layers(base):
    root = base/"structure"
    path = root/LOCATION_FILE
    with np.load(path, allow_pickle=False) as a:
        loc = dict(a)
    with np.load(root/OBSERVATION_FILE, allow_pickle=False) as a:
        meta = json.loads(a["meta"].tobytes())
        values = a["values"]
    if meta != dict(years=list(YEARS), classes=list(CATEGORIES), locations=digest(path),
                    sources=digest(root/"change-sources.json")):
        raise ValueError("Unexpected change series, sources or geography")
    history, grid = inventory(base)
    if json.loads(loc["meta"].tobytes()) != dict(grid=grid, prior=GRID_PIN, table=HASHES[TABLE],
                                                core_m=CORE_M, inner_excluded_m=INNER_M,
                                                outer_included_m=OUTER_M):
        raise ValueError("Unexpected comparison areas")
    ids, cells = loc["keys"].tolist(), loc["cells"]
    if (ids != sorted(history) or not ordered(cells) or not len(cells)
            or cells[0] < 0 or cells[-1] >= grid["width"]*grid["height"]
            or values.shape != (len(cells), len(YEARS)) or values.dtype != np.uint8
            or np.any((values > 16) & (values != 255))
            or loc["core"].dtype != bool or len(loc["core"]) != len(loc["inside"])
            or len(loc["excluded"]) != len(ids) or np.any(loc["excluded"] < 0)):
        raise ValueError("Invalid location archive")
    counts = []
    for name, span in (("inside", "offsets"), ("ring", "ring_offsets")):
        ix, offsets = loc[name], loc[span]
        if (len(offsets) != len(ids)+1 or offsets[0] != 0 or offsets[-1] != len(ix)
                or np.any(np.diff(offsets) < 0) or np.any(ix < 0) or np.any(ix >= len(cells))):
            raise ValueError("Malformed location index")
        for key, begin, end in zip(ids, offsets[:-1], offsets[1:], strict=True):
            entries = ix[begin:end]
            if (not ordered(entries) or (name == "inside" and not np.array_equal(
                    cells[entries], [r[0] for r in history[key]]))):
                raise ValueError("Invalid or shifted membership")
        counts.append(np.bincount(ix, minlength=len(cells)))
    if not np.all((counts[0] > 0) ^ (counts[1] > 0)):
        raise ValueError("Unused location or treatment in the comparison area")
    reconcile(values, loc, history)
    loc["multiplicity"] = counts[0]
    loc["neighbours"] = counts[1]
    return loc, values


def memberships(loc, i):
    first, last = loc["offsets"][i:i+2]
    start, end = loc["ring_offsets"][i:i+2]
    inside = loc["inside"][first:last]
    core = loc["core"][first:last]
    return (inside, inside[core], inside[loc["multiplicity"][inside] == 1], loc["ring"][start:end])


def annual(matrix):
    """All denominators are locations, never a sum of classified hectares."""
    valid = supported(matrix)
    cut = matrix == 9
    seen = np.logical_or.accumulate(cut, axis=1)
    paired = valid[:, 1:] & valid[:, :-1]
    again = cut[:, 1:] & cut[:, :-1]
    return dict(observed=valid.sum(0), removal=cut.sum(0), wildfire=(matrix == 7).sum(0),
                growth=(matrix == 14).sum(0), stable=(matrix == 15).sum(0),
                paired_prior=np.r_[-1, paired.sum(0)], repeated_previous=np.r_[-1, again.sum(0)],
                repeated_any_prior_year=np.r_[-1, (cut[:, 1:] & seen[:, :-1]).sum(0)],
                after_observed_nonremoval=np.r_[-1, (cut[:, 1:] & paired & ~cut[:, :-1]).sum(0)])


def fraction(n, d):
    return None if not d else 100*int(n)/int(d)


def period(matrix, first, last):
    """A missing calendar window differs from a measured zero.

    Count locations classified at least once, and require observation in
    every included year so a change in support cannot create a trend.
    """
    if first > last or first < START or last > END:
        return None
    span = matrix[:, first-START:last-START+1]
    return span[supported(span).all(axis=1)]


def window_counts(matrix, first, last, name):
    data = period(matrix, first, last)
    result = {name+"_observed": len(data) if data is not None else None}
    for code, key in ((9, "removal"), (7, "fire"), (14, "growth")):
        result[name+"_"+key] = (None if data is None or not len(data) else
                               int(np.any(data == code, axis=1).sum()))
    return result


def intersurvey(survey, completed, phase):
    """Only complete calendar years strictly between reported dates."""
    if phase == "before":
        return int(survey["end"][:4])+1, completed-1
    if phase == "after":
        return completed+1, int(survey["start"][:4])-1
    return 1, 0


def change_contrast(target, neighbour, year):
    """Mean annual class 9 share on a common 6-year panel in each zone.

    Give each activity one vote at aggregation. Differences are descriptive
    percentage points. No acreage weighting or pooling of duplicate pixels.
    """
    row = {}
    for key, area in (("footprint", target), ("neighbour", neighbour)):
        sample = period(area, year-5, year)
        usable = sample is not None and len(sample)
        row[key+"_six_year_cells"] = None if sample is None else len(sample)
        row[key+"_prior_pct"] = float((sample[:, :-1] == 9).mean()*100) if usable else None
        row[key+"_completion_pct"] = float((sample[:, -1] == 9).mean()*100) if usable else None
        row[key+"_change_pp"] = (row[key+"_completion_pct"]-row[key+"_prior_pct"] if usable else None)
    q = row["neighbour_change_pp"]
    r = row["footprint_change_pp"]
    row["excess_change_pp"] = r-q if r is not None and q is not None else None
    return row


def spatial(group, matrix):
    """Separate persistence, separated reports and gaps in the record."""
    cut = matrix == 9
    valid = supported(matrix)
    fire = matrix == 7
    after = np.logical_or.accumulate(cut, axis=1)
    intervening = np.logical_or.accumulate(after & valid & ~cut, axis=1)
    return dict(zone=group, unique_cells=len(matrix), complete_support=int(valid.all(1).sum()),
                observed_cell_years=int(valid.sum()), removal_cell_years=int(cut.sum()),
                ever_removal=int(cut.any(1).sum()), multiple_removal_years=int((cut.sum(1) > 1).sum()),
                adjacent_removal=int((cut[:, :-1] & cut[:, 1:]).any(1).sum()),
                separated_by_observed_nonremoval=int((intervening & cut).any(1).sum()),
                ever_fire=int(fire.any(1).sum()),
                removal_then_fire=int((after & fire).any(1).sum()),
                removal_then_growth=int((after & (matrix == 14)).any(1).sum()))


def follow(group, matrix):
    """Time after first observed class, excluding right-censored windows."""
    for signal, code in (("removal", 9), ("wildfire", 7)):
        match = matrix == code
        rows = np.flatnonzero(match.any(axis=1))
        index = np.argmax(match[rows], axis=1)
        for years in (1, 2, 3, 5, 10, 15, 20):
            eligible = index+years < matrix.shape[1]
            later = matrix[rows[eligible, None], index[eligible, None] + np.arange(1, years+1)]
            keep = later[supported(later).all(axis=1)]
            yield dict(zone=group, first_observed=signal, through_year=years, identified=len(rows),
                       censored=int((~eligible).sum()), incomplete=len(later)-len(keep),
                       observed=len(keep), any_growth=int((keep == 14).any(1).sum()),
                       any_removal=int((keep == 9).any(1).sum()),
                       any_fire=int((keep == 7).any(1).sum()),
                       stable_final=int((keep[:, -1] == 15).sum()))


def groups(row):
    keys = ("activity", "district", "completed_year", "survey_phase")
    yield "all", "All records"
    for key in keys:
        yield key, str(row[key])
    if "Clearcut" in row["activity"]:
        yield "type", "Both clearcut variants"
    yield "district_activity", row["district"]+" / "+row["activity"]
    yield "completion_activity", str(row["completed_year"])+" / "+row["activity"]


def series(samples):
    """Fixed subjects AND fixed pixel denominators for the entire profile."""
    for (kind, name, horizon), items in sorted(samples.items()):
        selected = [it for it in items if it is not None]
        for offset in range(-5, horizon+1):
            paired = np.array([it[:, offset+5] for it in selected])
            yield dict(grouping=kind, group=name, final_offset=horizon, years_from_completion=offset,
                       records=len(items), matched=len(selected),
                       mean_footprint_pct=float(paired[:, 0].mean()) if selected else None,
                       mean_neighbour_pct=float(paired[:, 1].mean()) if selected else None,
                       mean_gap_pp=float((paired[:, 0]-paired[:, 1]).mean()) if selected else None)


def controls(row, target, neighbour, samples):
    y = row["completed_year"]
    for after in (0, 2, 5):
        pair = [period(data, y-5, y+after) for data in (target, neighbour)]
        item = None
        if all(group is not None and len(group) for group in pair):
            item = np.stack([(group == 9).mean(0)*100 for group in pair])
        for kind, name in groups(row):
            samples[kind, name, after].append(item)


def heading(raw):
    return {k: (round(float(v), 8) if isinstance(v, (float, np.floating)) else v)
            for k, v in raw.items()}


def tabulate(rows, *, compressed=False):
    first = True
    stream = io.BytesIO()
    buffer = gzip.GzipFile(fileobj=stream, mode="wb", mtime=0, compresslevel=5) if compressed else stream
    text = io.TextIOWrapper(buffer, encoding="utf8", newline="")
    writer = csv.writer(text, lineterminator="\n")
    for row in rows:
        if first:
            fields = tuple(row)
            writer.writerow(fields)
            first = False
        if tuple(row) != fields:
            raise ValueError("Inconsistent CSV schema")
        writer.writerow(row.values())
    if first:
        raise ValueError("Unexpected empty CSV")
    text.flush()
    text.detach()
    if compressed:
        buffer.close()
    return stream.getvalue()


def activity_rows(base, loc, values, samples, profiles):
    root = base/"structure"
    rows, _ = activities(base)
    check(root/"footprints-first.json", FOOTPRINT_HASH)
    feet = json.loads((root/"footprints-first.json").read_bytes())
    targets = json.loads((root/"treatments-all.json").read_bytes())["targets"]
    if rows.keys() != targets.keys():
        raise ValueError("Incomplete survey roster")
    for i, key in enumerate(loc["keys"].tolist()):
        raw = rows[key]
        when = raw["completed"]
        year = int(when[:4])
        chosen = targets[key]
        survey = feet["projects"][str(chosen["fid"])]
        if (source_name(survey) != chosen["name"]
                or {k: v for k, v in chosen.items() if k != "name"} not in feet["activities"][key]["workunits"]):
            raise ValueError("Unknown acquisition")
        start, end = intersurvey(survey, year, chosen["phase"])
        row = dict(activity_cn=key, state=raw["state"], district=raw["district"], activity=raw["activity"],
                   completed=when, completed_year=year, survey=chosen["name"],
                   survey_start=survey["start"], survey_end=survey["end"], survey_phase=chosen["phase"],
                   full_survey_footprint=chosen["full"], completion_in_series=START <= year <= END,
                   neighbour_candidates_excluded=int(loc["excluded"][i]))
        groups_ix = memberships(loc, i)
        target, interior, unshared, reference = (values[g] for g in groups_ix)
        for label, area in zip(ZONES, (target, interior, unshared, reference), strict=True):
            row[label+"_cells"] = len(area)
            row.update(window_counts(area, year, year, label+"_completed"))
            row.update(window_counts(area, year-1, year+1, label+"_three_year"))
        row.update(change_contrast(target, reference, year))
        row["shared_cells"] = len(target)-len(unshared)
        row["whole_years_between"] = max(0, end-start+1)
        row["gap_from"] = start if start <= end else None
        row["gap_to"] = end if start <= end else None
        row.update(window_counts(target, start, end, "gap"))
        row.update(window_counts(target, year-5, year-1, "prior_five"))
        row.update(window_counts(target, year+1, year+5, "following_five"))
        controls(row, target, reference, samples)
        profiles.append(heading(row))
        yield key, groups_ix


def annual_rows(base, loc, values, samples, profiles):
    for k, indexes in activity_rows(base, loc, values, samples, profiles):
        for label, ix in zip(ZONES, indexes, strict=True):
            counts = annual(values[ix])
            for t, year in enumerate(YEARS):
                record = dict(activity_cn=k, zone=label, year=year, centers=len(ix))
                for name, series_of_counts in counts.items():
                    n = int(series_of_counts[t])
                    record[name] = n if n >= 0 else None
                record["removal_pct"] = fraction(record["removal"], record["observed"])
                if not record["observed"]:
                    for name in counts:
                        if name not in ("observed", "paired_prior"):
                            record[name] = None
                if not record["paired_prior"]:
                    record["repeated_previous"] = record["after_observed_nonremoval"] = None
                yield heading(record)


def stratified(rows):
    """Sensitivity on each polygon, including a fixed matched subset."""
    strata = defaultdict(list)
    for row in rows:
        for key in groups(row):
            strata[key].append(row)
    for (kind, group), records in sorted(strata.items()):
        eligible = [r for r in records if r["completion_in_series"]]
        common = [r for r in eligible if all(r[z+"_completed_observed"] for z in ZONES)]
        for panel, items in (("available", eligible), ("all_zones", common)):
            for z in ZONES:
                for window in ("completed", "three_year"):
                    field = z+"_"+window
                    measured = [r for r in items if r[field+"_observed"]]
                    pairs = [(r[field+"_removal"], r[field+"_observed"]) for r in measured]
                    paired = z == "footprint" and window == "completed"
                    changes = [r["excess_change_pp"] for r in measured
                               if paired and r["excess_change_pp"] is not None]
                    yield heading(dict(grouping=kind, group=group, panel=panel, zone=z, window=window,
                                       records=len(records), completion_in_series=len(eligible),
                                       included=len(items), supported=len(pairs),
                                       any_removal=sum(n > 0 for n, _ in pairs) if pairs else None,
                                       at_least_half=sum(2*n >= d for n, d in pairs) if pairs else None,
                                       mean_removal_pct=np.mean([fraction(n, d) for n, d in pairs]) if pairs else None,
                                       compared_to_neighbour=len(changes) if paired else None,
                                       mean_excess_change_pp=np.mean(changes) if changes else None))


def cell_csv(loc, values):
    stream = io.BytesIO()
    with gzip.GzipFile(fileobj=stream, mode="wb", mtime=0, compresslevel=5) as f:
        f.write(("cell,footprint_count,neighbour_count,"+",".join(map(str, YEARS))+"\n").encode())
        for start in range(0, len(values), 8192):
            sl = slice(start, start+8192)
            matrix = np.column_stack([loc["cells"][sl], loc["multiplicity"][sl],
                                      loc["neighbours"][sl], values[sl]])
            np.savetxt(f, matrix, fmt="%d", delimiter=",")
    return stream.getvalue()


def membership_csv(loc):
    for i, key in enumerate(loc["keys"].tolist()):
        a, b = loc["offsets"][i:i+2]
        t, _, _, n = memberships(loc, i)
        for cell, core in zip(loc["cells"][t], loc["core"][a:b], strict=True):
            yield dict(activity_cn=key, cell=cell, zone="footprint", interior_15m=int(core))
        for cell in loc["cells"][n]:
            yield dict(activity_cn=key, cell=cell, zone="neighbour", interior_15m=None)


def summarize(base):
    root = base/"structure"
    loc, values = load_layers(base)
    out = root/"history"
    out.mkdir(exist_ok=True)
    products = {}

    def save(name, data):
        write(out/name, data)
        products[name] = dict(bytes=len(data), sha256=sha(data))
        print(name, len(data), sha(data), flush=True)

    samples, profiles = defaultdict(list), []
    save("annual.csv", tabulate(annual_rows(base, loc, values, samples, profiles)))
    save("activities.csv", tabulate(profiles))
    save("profiles.csv", tabulate(map(heading, series(samples))))
    groups_out = list(stratified(profiles))
    save("cohorts.csv", tabulate(groups_out))
    groups_geo = {"footprint": loc["multiplicity"] > 0, "neighbour": loc["neighbours"] > 0,
                  "multiple_activities": loc["multiplicity"] > 1}
    geo = [spatial(group, values[mask]) for group, mask in groups_geo.items()]
    save("locations.csv", tabulate(geo))
    save("subsequent.csv", tabulate(row for group, mask in groups_geo.items()
                                   for row in follow(group, values[mask])))
    save("cell-years.csv.gz", cell_csv(loc, values))
    save("membership.csv.gz", tabulate(membership_csv(loc), compressed=True))
    observed = [r for r in profiles if r["footprint_completed_observed"]]
    for label, expected in (("", (288, 210, 93)), ("Clearcut", (63, 51, 47)), ("Commercial Thin", (186, 136, 34))):
        recent = [r for r in observed if label in r["activity"] and 2023 <= r["completed_year"] <= 2025]
        tally = (len(recent), sum(r["footprint_completed_removal"] > 0 for r in recent),
                 sum(2*r["footprint_completed_removal"] >= r["footprint_completed_observed"] for r in recent))
        if tally != expected:
            raise ValueError(f"Recent completion cohort differs for {label}")
        print("Reproduced 2023–25", label or "all records", *tally, flush=True)
    print("completion years", dict(sorted(Counter(r["completed_year"] for r in profiles).items())))
    print("records", len(profiles), "observed", len(observed),
          "paired", sum(r["excess_change_pp"] is not None for r in profiles))
    for row in groups_out:
        if (row["group"] in ("All records", "Both clearcut variants", "Commercial Thin")
                and row["panel"] == "available" and row["zone"] == "footprint" and row["window"] == "completed"):
            print(row)
    print(geo[0])
    sources = {p: digest(root/p) for p in (LOCATION_FILE, OBSERVATION_FILE, "footprints-first.json",
                                           "treatments-all.json", "change-sources.json")}
    manifest = dict(upstream=sources, three_year_history=GRID_PIN, table=HASHES[TABLE], products=products.copy())
    save("manifest.json", json.dumps(manifest, sort_keys=True, indent=2).encode()+b"\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    args = parser.parse_args()
    summarize(args.base)
