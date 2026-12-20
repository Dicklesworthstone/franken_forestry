"""Reconcile measured 3 m structure with native 30 m FACTS histories.

The denominators are activity memberships. They can repeat a physical
location, a point, or a measurement. The separate history/locations.csv
reports unique satellite locations. Dates are acquisition windows, not
individual return timestamps. No missing measurement is replaced by zero.
"""
import argparse
from collections import defaultdict
import csv
from datetime import date
import json
from pathlib import Path

import numpy as np

from atlas_capture import digest, YEARS
from lidar_compare import coarse_grid, discrepancy, layers
from lidar_footprints import check, phase, TABLE, HASHES
from lidar_points import sha, inverse
from lidar_sections import read_section, EDGES
from lidar_surfaces import read, write
from lidar_tiles import FOOTPRINT_HASH, source_name
from treatment_history import GRID_PIN, supported
from treatment_history_report import (heading, load_layers, memberships, tabulate,
                                      intersurvey, fraction)


def indexed(path):
    with path.open("r", encoding="utf8", newline="") as f:
        rows = list(csv.DictReader(f))
    data = {r["activity_cn"]: r for r in rows}
    if not rows or "" in data or len(data) != len(rows):
        raise ValueError("Missing or duplicate activity")
    return data


class Inventory:
    def __init__(self, base):
        self.root = base/"structure"
        root = self.root
        check(base/TABLE, HASHES[TABLE])
        check(root/"footprints-first.json", FOOTPRINT_HASH)
        self.units = json.loads((root/"footprints-first.json").read_bytes())["projects"]
        self.plan = json.loads((root/"treatments-all.json").read_bytes())
        self.counts = {k: len(v) for k, v in inverse(self.plan).items()}
        self.loc, self.values = load_layers(base)
        self.grid = json.loads(self.loc["meta"].tobytes())["grid"]
        self.events = indexed(base/TABLE)
        self.history = indexed(root/"history"/"activities.csv")
        self.dem_hash = digest(root/"elevation-sources.json")
        self.keys = self.loc["keys"].tolist()
        self.index = {k: i for i, k in enumerate(self.keys)}
        if any(item.keys() != self.index.keys() for item in (self.events, self.history, self.counts)):
            raise ValueError("Inconsistent activity lists")

    def paths(self, key):
        if key not in self.index:
            raise ValueError("Unknown activity")
        return {name: self.root/name/(key+(".tif" if name == "geotiff" else ".npz"))
                for name in ("surfaces", "sections", "terrain", "geotiff")}

    def bundle(self, k):
        paths = self.paths(k)
        files = {name+"_sha256": digest(p) for name, p in paths.items()}
        m, arrays = read(paths["surfaces"])
        target = self.plan["targets"][k]
        unit = self.units[str(target["fid"])]
        event = self.events[k]
        history = self.history[k]
        survey = target["name"]
        inside = memberships(self.loc, self.index[k])[0]
        native = self.loc["cells"][inside]
        if (m["target"] != target or m["nodes"] != self.counts[k] or m["grid_sha256"] != GRID_PIN
                or survey != source_name(unit) or unit["vertical"] != "5703"
                or phase(unit["start"], unit["end"], event["completed"]) != target["phase"]
                or history["survey"] != survey or history["survey_phase"] != target["phase"]
                or int(history["footprint_cells"]) != len(native)
                or any(history[f] != event[f] for f in ("completed", "activity", "district", "state"))):
            raise ValueError(f"Activity and survey provenance disagree for {k}")
        with np.load(paths["terrain"], allow_pickle=False) as d:
            meta = json.loads(d["meta"].tobytes())
            dem = d["dem"]
            coarse = {x: d[x] for x in d.files if x not in ("meta", "dem")}
        sources = dict(activity_cn=k, survey=survey, captured_start=unit["start"],
                       captured_end=unit["end"], source_sha256=files["surfaces_sha256"],
                       vertical="NAVD88 m", comparison_sha256=self.dem_hash, algorithm=m["algorithm"])
        if (meta["id"] != k or meta["geotiff_sha256"] != files["geotiff_sha256"]
                or meta["sources"] != sources):
            raise ValueError(f"Elevation source mismatch for {k}")
        values = layers(arrays, dem)
        rebuilt = coarse_grid(arrays["cell"], m["window"], self.grid["width"], native, values)
        if (set(coarse) != set(rebuilt) or not np.array_equal(coarse["cell"][coarse["registered"]], native)
                or any(not np.array_equal(r, coarse[f], equal_nan=True) for f, r in rebuilt.items())
                or discrepancy(values["ground_minus_usgs_m"]) != meta["difference"]):
            raise ValueError(f"Shifted grid or altered elevations for {k}")
        profile, points = read_section(paths["sections"], files["surfaces_sha256"], m["clip_sha256"])
        reconcile(m, arrays, profile, points)
        return dict(key=k, files=files, event=event, survey=unit, history=history, m=m,
                    a=arrays, profile=profile, points=points, dem=meta, coarse=coarse,
                    values=values, inside=inside, matrix=self.values[inside])


def reconcile(meta, a, profile, sample):
    """Independent first-return counts and bounds on display quantization."""
    m, win = meta["summary"], meta["window"]
    cell = a["cell"]
    if (not len(cell) or np.any(np.diff(cell) <= 0) or cell[0] < 0
            or cell[-1] >= win["height"]*win["width"]):
        raise ValueError("Out-of-order 3 m index")
    ok = np.isfinite(a["p95"])
    counts = profile["first"]
    if (int(a["first"][ok].sum()) != m["first_normalized"] or sum(counts) != m["first_normalized"]
            or sum(counts[2:]) != int(a["over2"].sum()) or sum(counts[3:]) != int(a["over5"].sum())
            or counts[0] != m["below_minus_1m"] or counts[-1] != m["above_60m"]
            or m["centers"] != len(cell) or m["supported"] != int(ok.sum())
            or m["first_screened"] != int(a["first"].sum())
            or sum(m["classes"].values()) != m["observed_returns"]
            or profile["eligible"]+profile["without_ground"] > m["observed_returns"]-m["rejected"]
            or m["validation_bins"] != len(a["error"]) or m["predicted_bins"] != np.isfinite(a["error"]).sum()):
        raise ValueError("Profile and surface totals differ")
    indices = np.searchsorted(cell, a["validation_cell"])
    if (len(indices) != len(a["error"]) or np.any(indices >= len(cell))
            or not np.array_equal(cell[indices], a["validation_cell"])):
        raise ValueError("Validation location outside the study area")
    cols = sample["x_cm"]//300
    rows = sample["y_cm"]//300
    sampled = rows.astype(np.int64)*win["width"]+cols
    match = np.searchsorted(cell, sampled)
    if (np.any(sample["ordinal"] >= m["buffered_points"]) or np.any(cols >= win["width"])
            or np.any(np.diff(sampled) < 0) or np.any(match >= len(cell))
            or not np.array_equal(cell[match], sampled)
            or len(np.unique(sampled)) != profile["covered_cells"]):
        raise ValueError("Misplaced sample point")
    z, dx, dy = a["surface"][match, :3].astype(float).T
    # x and y each have ±5 mm display uncertainty. Include rounding of
    # the normalized height and all three rounded float32 plane values.
    u = (sample["x_cm"]%300 - 149.5)/100.
    v = (sample["y_cm"]%300 - 149.5)/100.
    estimated = sample["z_cm"]/100. - (z + u*dx + v*dy)
    limit = .000501 + .005*(np.abs(dx)+np.abs(dy)) + (
        np.abs(z) + 1.5*(np.abs(dx)+np.abs(dy)))*np.finfo(np.float32).eps
    if not np.all(np.abs(estimated - sample["height_mm"]/1000.) <= limit):
        raise ValueError("Return is inconsistent with its recorded ground plane")


def temporal(matrix, start, end, completed):
    """No annual class overlapping the survey enters either time horizon."""
    dates = np.asarray(YEARS)
    valid = supported(matrix)
    if matrix.shape != (len(matrix), len(dates)) or start > end:
        raise ValueError("Invalid observation window")
    before, after = dates < start, dates > end
    result = {}
    for name, mask in (("before", before), ("after", after)):
        result["observed_"+name] = valid[:, mask].sum(1)
        for signal, code in (("removal", 9), ("growth", 14), ("fire", 7)):
            x = (matrix == code) & mask
            years = np.where(x, dates, 0)
            if name == "before":
                result["last_"+signal] = years.max(1)
            else:
                result["next_"+signal] = np.where(x.any(1), np.where(x, dates, 9999).min(1), 0)
    result["completion_class"] = (np.where(valid[:, completed-YEARS[0]], matrix[:, completed-YEARS[0]], 0)
                                  if completed in YEARS else np.zeros(len(matrix), int))
    return result


def native_rows(record, grid_width):
    """The 3 m boundary can differ from the native center-in-polygon rule."""
    unit, c = record["survey"], record["coarse"]
    values = record["matrix"]
    series = temporal(values, int(unit["start"][:4]), int(unit["end"][:4]),
                      int(record["event"]["completed"][:4]))
    means = [field for field in c if field.startswith("mean_")]
    j = 0
    for i, address in enumerate(c["cell"]):
        mapped = bool(c["registered"][i])
        row, col = divmod(int(address), grid_width)
        out = dict(activity_cn=record["key"], cell_id=int(address), native_row=row,
                   native_col=col, native_inside=mapped)
        out.update({field: int(c[field][i]) for field in ("centers", "core", "terrain", "supported")})
        for field in means:
            value = c[field][i]
            out[field] = round(float(value), 6) if np.isfinite(value) else None
        for field, array in series.items():
            v = int(array[j]) if mapped else None
            out[field] = v if v or field.startswith("observed_") else None
        j += int(mapped)
        yield out
    if j != len(values):
        raise ValueError("Annual series and 30 m membership counts differ")


def polygons(record):
    """One row for a polygon, including denominators for each measurement."""
    k, event, unit, m, p = (record[f] for f in ("key", "event", "survey", "m", "profile"))
    target, stats, data = m["target"], m["summary"], record["a"]
    c = record["coarse"]
    outside = ~c["registered"]
    completed = date.fromisoformat(event["completed"])
    since = (completed - date.fromisoformat(unit["end"])).days
    until = (completed - date.fromisoformat(unit["start"])).days
    gap_from, gap_to = intersurvey(unit, completed.year, target["phase"])
    row = dict(activity_cn=k, state=event["state"], district=event["district"],
               activity=event["activity"], completed=event["completed"],
               reported_acres=event["reported_acres"], survey=target["name"],
               work_unit=target["fid"], quality=unit["quality"], survey_start=unit["start"],
               survey_end=unit["end"], publication=unit["published"],
               phase=target["phase"], survey_fraction=target["fraction"],
               full_footprint=target["full"], days_from_end=since, days_from_start=until,
               full_gap_years=max(0, gap_to-gap_from+1),
               native_centers=int(c["registered"].sum()),
               native_without_fine=int(np.count_nonzero(~outside & (c["centers"] == 0))),
               native_without_structure=int(np.count_nonzero(~outside & (c["supported"] == 0))),
               extra_boundary_pixels=int(outside.sum()),
               fine_outside_native=int(c["centers"][outside].sum()),
               tile_memberships=m["nodes"])
    # Keep the public flags. A return can have more than one flag.
    row.update({k: v for k, v in stats.items() if k not in ("classes", "core")})
    row.update({"core_"+k: v for k, v in stats["core"].items()})
    row.update(ground_pct=fraction(stats["terrain"], stats["centers"]),
               structure_pct=fraction(stats["supported"], stats["centers"]),
               core_structure_pct=fraction(stats["core"]["supported"], stats["core"]["centers"]),
               normalized_returns=p["eligible"], returns_without_ground=p["without_ground"],
               sampled_returns=p["sampled"], occupied_cells=p["occupied_cells"],
               sampled_cells=p["covered_cells"], normalized_above2=int(data["over2"].sum()),
               normalized_above5=int(data["over5"].sum()))
    for label, array in (("cell_p95_m", data["p95"]), ("ground_m", data["surface"][:, 0]),
                         ("slope_pct", record["values"]["slope_pct"])):
        support = array[np.isfinite(array)]
        for q in (5, 25, 75, 95):
            row[label+"_q"+str(q)] = float(np.percentile(support, q)) if len(support) else None
    row.update({"dem_"+k: v for k, v in record["dem"]["difference"].items()})
    row["dem_tiles"] = " ".join(record["dem"]["tiles"])
    row.update(clip_sha256=m["clip_sha256"], **record["files"])
    if row["full_gap_years"] != int(record["history"]["whole_years_between"]):
        raise ValueError(f"Acquisition gap mismatch for {k}")
    return heading(row)


def bins(record):
    p = record["profile"]
    names = ["below_minus1", "minus1_to_2_inclusive"] + [
        f"above_{lo:g}_through_{hi:g}" for lo, hi in zip(EDGES, EDGES[1:])] + ["above_60"]
    for idx, label in enumerate(names):
        row = dict(activity_cn=record["key"], order=idx, normalized_height_m=label)
        by_class = [h[idx] for h in p["by_class"]]
        row.update(all_returns=sum(by_class), first_returns=p["first"][idx])
        row.update({"class_"+str(i): n for i, n in zip(p["classes"], by_class, strict=True)})
        yield row


def slope_stratum(slope):
    # Full-data slope is a diagnostic stratum. The held-out estimate
    # itself never uses the removed bins.
    return np.where(np.isfinite(slope), (slope >= 5).astype(np.uint8) +
                    (slope >= 15).astype(np.uint8), 3).astype(np.uint8)


class Quality:
    """Pool signed errors only among measurements of the same kind."""
    def __init__(self):
        self.groups = defaultdict(list)

    def add(self, record):
        a, values = record["a"], record["values"]
        proj = record["m"]["target"]["name"]
        slopes = slope_stratum(values["slope_pct"])
        ix = np.searchsorted(a["cell"], a["validation_cell"])
        self.groups["withheld_1m_bin", proj].append((a["error"], slopes[ix]))
        self.groups["usgs_at_3m_center", proj].append((values["ground_minus_usgs_m"], slopes))

    def rows(self):
        for kind in sorted({k for k, _ in self.groups}):
            projects = sorted(proj for k, proj in self.groups if k == kind)
            for name in ["all", *projects]:
                pairs = [row for proj in (projects if name == "all" else [name])
                         for row in self.groups[kind, proj]]
                errors, strata = (np.concatenate(x) for x in zip(*pairs, strict=True))
                for i, label in enumerate(("below_5", "5_to_below_15", "15_or_more", "unknown", "all")):
                    z = errors if label == "all" else errors[strata == i]
                    yield heading(dict(comparison=kind, survey=name, terrain_slope_pct=label,
                                       candidates=len(z), **discrepancy(z)))


def summarize(rows):
    for name in ["all", *sorted({r["survey"] for r in rows})]:
        selected = rows if name == "all" else [r for r in rows if r["survey"] == name]
        summary = dict(survey=name, activities=len(selected))
        for value in ("before", "after", "overlap", "unknown"):
            summary[value] = sum(r["phase"] == value for r in selected)
        for key in ("full_footprint", "native_centers", "native_without_fine",
                    "native_without_structure", "extra_boundary_pixels", "fine_outside_native",
                    "centers", "terrain", "supported", "core_centers", "core_supported",
                    "tile_memberships", "buffered_points", "observed_returns", "rejected",
                    "normalized_returns", "sampled_returns", "first_normalized", "normalized_above2",
                    "normalized_above5", "below_minus_1m", "above_60m", "validation_bins",
                    "predicted_bins", "dem_count", "dem_beyond_1m", "dem_beyond_5m"):
            summary[key] = sum(r[key] for r in selected)
        summary.update(supported_records=sum(r["supported"] > 0 for r in selected),
                       complete_structure=sum(r["supported"] == r["centers"] for r in selected),
                       below_half_structure=sum(2*r["supported"] < r["centers"] for r in selected),
                       valid_core_records=sum(r["core_supported"] > 0 for r in selected))
        yield summary


def report(base, *, plan=None, ids=None):
    """Only a full, checked inventory is eligible for publication."""
    inv = Inventory(base)
    keys, publish = inv.keys, ids is None and plan is None
    if plan is not None:
        sub = json.loads(plan.read_bytes())["targets"]
        if any(inv.plan["targets"].get(k) != v for k, v in sub.items()):
            raise ValueError("Subgroup and full survey assignment differ")
        keys = sorted(sub)
    elif ids is not None:
        if len(set(ids)) != len(ids):
            raise ValueError("Repeated activity")
        keys = sorted(ids)
    rows, profiles = [], []
    quality = Quality()
    products = {}

    def pixels():
        for i, k in enumerate(keys):
            data = inv.bundle(k)
            rows.append(polygons(data))
            quality.add(data)
            profiles.extend(bins(data))
            yield from native_rows(data, inv.grid["width"])
            if (i+1) % 100 == 0 or i == len(keys)-1:
                print("verified", i+1, "of", len(keys), "through", k, flush=True)

    products["native-grid.csv.gz"] = tabulate(pixels(), compressed=True)
    surveys = list(summarize(rows))
    metrics = list(quality.rows())
    products.update({"structure.csv": tabulate(rows), "height-profiles.csv": tabulate(profiles),
                     "surveys.csv": tabulate(surveys), "quality.csv": tabulate(metrics)})
    print("memberships", json.dumps(surveys[0], sort_keys=True))
    for row in metrics:
        if row["survey"] == "all" and row["terrain_slope_pct"] == "all":
            print("comparison", json.dumps(row, sort_keys=True))
    manifest = dict(measurement="activity memberships", activities=len(rows),
                    plan=digest(inv.root/"treatments-all.json"),
                    elevation=inv.dem_hash, history=digest(inv.root/"history"/"activities.csv"),
                    change=digest(inv.root/"change.npz"), table=HASHES[TABLE],
                    products={name: dict(bytes=len(data), sha256=sha(data))
                              for name, data in products.items()})
    products["measurements.json"] = (json.dumps(manifest, indent=2, sort_keys=True)+"\n").encode()
    if publish:
        out = inv.root/"field"
        out.mkdir(exist_ok=True)
        for name, data in products.items():
            if (out/name).exists() and digest(out/name) != sha(data):
                raise ValueError(f"Older or altered output at {out/name}")
        for name, data in products.items():
            write(out/name, data)
    for name, data in products.items():
        print("verified" if publish else "subset only", name, len(data), sha(data), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    check_only = parser.add_mutually_exclusive_group()
    check_only.add_argument("--plan", type=Path, help="Test a subplan without publishing")
    check_only.add_argument("--ids", nargs="+", help="Check selected activities without publishing")
    args = parser.parse_args()
    report(args.base, plan=args.plan, ids=args.ids)
