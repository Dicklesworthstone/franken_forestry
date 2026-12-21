"""Verify overlap results using the packed display frames and global ground positions.

The catalog uses only the standard-library table reader. A full replay requires
NumPy. No original GeoTIFF reader, GIS transform or comparison writer is used.
"""
import argparse
from collections import Counter
from datetime import date
from functools import lru_cache
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_audit_packets import packet, raster
from atlas_audit_comparisons import check
from atlas_verify import checked, count, products, require, table
from atlas_verify_aerial import CALENDAR, CAMPAIGNS, Study, WINDOWS, verify_file
from atlas_verify_area import FILES, RELEASE

KINDS = ("same_request", "same_ids_other_window", "different_ids")
RELEASE_PIN = "dc96b41493e47fb8b69c29dc8e3446101df0101038c2ab2dd65336a846fccf78"
COUNTS = ("positions", "positions_3m", "missing_a", "missing_b", "missing_either",
          "unknown_day", "different_day", "compared", "changed", "compared_3m", "changed_3m",
          "sum_abs", "ratios", "changed_ratios",
          *(k+s for k in KINDS for s in ("", "_compared", "_changed")))
SAMPLE = ("east_m", "north_m", "day", "request", "rgbn_a", "rgbn_b")
COLUMNS = {"activity_a", "activity_b", "state", "campaign", "feed", *COUNTS, "max_band", "max_index", *SAMPLE}


def values(row):
    n = Counter({k: count(row, k) for k in COUNTS})
    require(n["positions"] == sum(n[k] for k in KINDS)
            and n["compared"] == sum(n[k+"_compared"] for k in KINDS)
            and n["changed"] == sum(n[k+"_changed"] for k in KINDS)
            and all(n[k+"_changed"] <= n[k+"_compared"] <= n[k] for k in KINDS),
            "Inconsistent request groups")
    require(n["changed_3m"] <= min(n["changed"], n["compared_3m"])
            and n["compared_3m"] <= min(n["positions_3m"], n["compared"])
            and n["changed_ratios"] <= min(n["ratios"], n["changed"])
            and n["ratios"] <= n["compared"] and n["positions_3m"] <= n["positions"]
            and max(n["missing_a"], n["missing_b"]) <= n["missing_either"] <= n["missing_a"]+n["missing_b"],
            "Inconsistent repeated support")
    lost = n["positions"]-n["compared"]
    days = n["unknown_day"]+n["different_day"]
    require(max(days, n["missing_either"], n["positions_3m"]-n["compared_3m"]) <= lost <= days+n["missing_either"],
            "Missing observations")
    require(n["changed"]-n["changed_3m"] <= n["compared"]-n["compared_3m"]
            and bool(n["changed"]) == bool(n["sum_abs"]), "Inconsistent changed counts")
    require(all(bool(row[k]) == bool(n["compared"]) for k in (*SAMPLE, "max_band"))
            and bool(row["max_index"]) == bool(n["ratios"]), "Missing or unsupported observation")
    value = float(row["max_index"]) if n["ratios"] else None
    if value is not None:
        require(0 <= value <= 2 and bool(value) == bool(n["changed_ratios"]), "Index range mismatch")
    if n["compared"]:
        require(all(re.fullmatch("[0-9a-f]{8}", row[k]) for k in ("rgbn_a", "rgbn_b"))
                and row["request"] in KINDS and n[row["request"]+"_compared"], "Bad example")
        a, b = (bytes.fromhex(row[k]) for k in ("rgbn_a", "rgbn_b"))
        changes = [abs(u-v) for u, v in zip(a, b, strict=True)]
        diff = max(changes)
        require(diff == count(row, "max_band") and bool(diff) == bool(n["changed"])
                and (not diff or n[row["request"]+"_changed"])
                and n["changed"]+max(0, sum(changes)-1) <= n["sum_abs"] <= 4*diff*n["changed"],
                "Different band example")
        denom = (a[0]+a[3])*(b[0]+b[3])
        if denom:
            numer = 2*abs(a[0]*b[3]-b[0]*a[3])
            require(value is not None and numer/denom <= value and (not numer or n["changed_ratios"]),
                    "Different example index")
        else:
            require(n["ratios"] < n["compared"], "Unsupported example index")
        require(date.fromisoformat(row["day"]).isoformat() == row["day"], "Noncanonical example date")
    return n


def inventory(base, pin, images):
    folder = base/"structure/aerial"
    areas = base/"structure/area"
    products(areas, checked(areas/"manifest.json", RELEASE), FILES)
    info = checked(folder/"repeated.json", pin)
    require(info["area"] == RELEASE and info["calendar"] == CALENDAR
            and info["windows"] == WINDOWS and info["images"] == images, "Changed source inventories")
    products(folder, info, {"repeated.csv"})
    plan = checked(folder/"windows.json", WINDOWS)["activities"]
    calendar = checked(folder/"calendar.json", CALENDAR)["records"]
    records = {}
    sums = Counter()
    peak = []
    ratios = []
    rows = table(folder/"repeated.csv")
    for pair in table(areas/"overlap.csv"):
        a, b = pair["activity_a"], pair["activity_b"]
        state = plan[a]["state"]
        require(a < b and (a, b) not in records and state == plan[b]["state"], "Different comparison pair")
        records[a, b] = {}
        for year in CAMPAIGNS[state]:
            feed = str(year) if year < 2024 else "current"
            r = next(rows, None)
            require(r is not None and r.keys() == COLUMNS and None not in r.values(), "Missing or malformed pair row")
            check(r, activity_a=a, activity_b=b, state=state, campaign=year, feed=feed,
                  positions=pair["centers_1m"], positions_3m=pair["centers_3m"])
            nums = values(r)
            sums.update(nums)
            sums.update(rows=1, supported=int(bool(nums["compared"])), different=int(bool(nums["changed"])))
            if r["max_band"]:
                for key in (a, b):
                    require(calendar[key]["campaigns"][feed]["counts"].get(r["day"], 0) > 0,
                            "Example date absent from activity")
                    at(plan[key]["window"], r)
                peak.append(int(r["max_band"]))
            if r["max_index"]:
                ratios.append(float(r["max_index"]))
            records[a, b][feed] = r
    require(next(rows, None) is None and len(records) == 752 and sums["rows"] == 6016
            and sums["positions"] == 151223064 and sums["positions_3m"] == 16802840,
            "Missing or excess pair observations")
    require(info["totals"] == dict(**sums, max_band=max(peak), max_index=max(ratios)), "Inconsistent totals")
    return records, plan, sums


def at(window, row):
    x = float(row["east_m"])-window["left"]-.5
    y = window["top"]-float(row["north_m"])-.5
    require(x.is_integer() and y.is_integer() and 0 <= x < 3*window["width"]
            and 0 <= y < 3*window["height"], "Position off grid")
    return [int(x), int(y)]


def view(base, pin, images, keys):
    output = {}
    records, plan, _ = inventory(base, pin, images)
    for (a, b), group in records.items():
        if a not in keys or b not in keys:
            continue
        items = []
        for row in group.values():
            item = {k: int(row[k]) for k in ("campaign", "positions", "positions_3m", "compared", "changed",
                                             "compared_3m", "changed_3m", "ratios", "changed_ratios",
                                             "missing_either", "unknown_day", "different_day")}
            if item["compared"]:
                item.update(a=at(plan[a]["window"], row), b=at(plan[b]["window"], row),
                            east=float(row["east_m"]), north=float(row["north_m"]),
                            day=row["day"], request=row["request"], peak=int(row["max_band"]),
                            left=row["rgbn_a"], right=row["rgbn_b"])
            if item["ratios"]:
                item["index"] = float(row["max_index"])
            items.append(item)
        output[a+"-"+b] = items
    return dict(sha256=pin, pairs=output)


def match_positions(a, b):
    """Project the individual centers in A into B and look them up in its mask."""
    import numpy as np
    w, m = a
    v, n = b
    rows, cols = np.nonzero(m)
    east = int(w["left"])+cols
    north = int(w["top"])-1-rows
    rb, cb = int(v["top"])-1-north, east-int(v["left"])
    k = np.where((rb >= 0) & (rb < n.shape[0]) & (cb >= 0) & (cb < n.shape[1]))[0]
    k = k[n[rb[k], cb[k]] != 0]
    i = (rows[k], cols[k])
    j = (rb[k], cb[k])
    inside = lambda r, c: (r % 3 == 1) & (c % 3 == 1)
    small = inside(*j)
    require(np.array_equal(small, inside(*i)), "Different 3 m registration")
    return i, j, east[k], north[k], small


def frame(study, key, feed, pin):
    import numpy as np
    source = study.plan["activities"][key]
    win = source["window"]
    h, w = 3*win["height"], 3*win["width"]
    file = study.registry["records"][key]["campaigns"][feed]
    data = verify_file(study.dest/"views"/feed/(key+".js"), file, read=True)
    meta, fields = packet(data, pin, key, dict(delta=[4, h, w], valid=[(h*w+7)//8], dates=[h, w]), feed)
    dates = study.cal["records"][key]["campaigns"][feed]
    require(meta["window"] == win and meta["calendar"] == CALENDAR
            and meta["dates"] == study.cal["groups"][dates["item"]]["dates"]
            and fields["dates"] == raster(study.days, dates["raster"], h*w)
            and [box["box"] for box in meta["boxes"]] == source["boxes"]
            and [box["ids"] for box in meta["boxes"]] == source["flights"][feed], "Unexpected boxes")
    raw = np.frombuffer(fields["delta"], dtype="u1").reshape(4, h, w)
    colors = np.add.accumulate(raw, axis=2, dtype="u2").astype("u1").transpose(1, 2, 0)
    valid = np.unpackbits(np.frombuffer(fields["valid"], dtype="u1"))
    require(not np.any(valid[w*h:]), "Mask padding")
    days = np.zeros(256, dtype="i4")
    for k, d in enumerate(meta["dates"], 1):
        days[k] = date.fromisoformat(d).toordinal()
    grid = days[np.frombuffer(fields["dates"], dtype="u1").reshape(h, w)]
    return colors, valid[:w*h].reshape(h, w), grid, meta["boxes"]


def verify_observations(row, locations, a, b):
    """Use different support, request grouping and ratio calculations from the writer."""
    import numpy as np
    i, j, x, y, small = locations
    va, vb = a[1][i], b[1][j]
    first, last = a[2][i], b[2][j]
    known = np.minimum(first, last) != 0
    supported = (va != 0) & (vb != 0) & known & (first == last)
    right = np.flatnonzero(supported)
    u = a[0][i][right].astype("i8")
    v = b[0][j][right].astype("i8")
    peak = np.maximum(u, v)-np.minimum(u, v)
    totals = peak.sum(axis=1)
    changed = totals > 0
    ratio = (u[:, 0]+u[:, 3] > 0) & (v[:, 0]+v[:, 3] > 0)
    ratio_delta = None
    if np.any(ratio):
        def index(arr):
            return (arr[:, 3]-arr[:, 0])/(arr[:, 0]+arr[:, 3])
        ratio_delta = float(np.abs(index(u[ratio])-index(v[ratio])).max())
    unique = (v[:, 0]*u[:, 3] != u[:, 0]*v[:, 3]) & ratio
    support = dict(positions=len(x), positions_3m=int(small.sum()),
                   compared=len(right), compared_3m=int((small & supported).sum()))
    check(row, **support, missing_a=(va == 0).sum(), missing_b=(vb == 0).sum(),
          missing_either=(np.minimum(va, vb) == 0).sum(), unknown_day=(~known).sum(),
          different_day=((first != last) & known).sum(), changed=changed.sum(), changed_3m=small[right[changed]].sum(),
          sum_abs=totals.sum(), ratios=ratio.sum(), changed_ratios=unique.sum(), max_index=ratio_delta)
    labels = np.zeros(len(x), dtype="u1")
    for box_a in a[3]:
        for box_b in b[3]:
            a0, a1, a2, a3 = box_a["box"]
            b0, b1, b2, b3 = box_b["box"]
            keep = ((x >= max(a0, b0)) & (y >= max(a1, b1)) & (x < min(a2, b2)) & (y < min(a3, b3)))
            require(not np.any(labels[keep]), "Multiple requests for one center")
            labels[keep] = 3 if box_a["ids"] != box_b["ids"] else 2 if box_a["box"] != box_b["box"] else 1
    require(np.all(labels), "Unassigned request")
    for n, label in enumerate(KINDS, 1):
        hit = labels == n
        check(row, **{label: hit.sum(), label+"_compared": hit[right].sum(),
                      label+"_changed": hit[right[changed]].sum()})
    if not len(right):
        check(row, max_band=None, **dict.fromkeys(SAMPLE))
        return support
    k = int(peak.argmax())//4
    picked = right[k]
    check(row, east_m=x[picked].item()+.5, north_m=y[picked].item()+.5, max_band=peak.max(),
          request=KINDS[int(labels[picked])-1], day=date.fromordinal(int(first[picked])).isoformat(),
          rgbn_a=bytes(u[k].tolist()).hex(), rgbn_b=bytes(v[k].tolist()).hex())
    return support


def verify_pairs(records, read, image):
    """Accumulate measured support per pair and campaign, including empty intersections."""
    totals = Counter()
    for n, ((a, b), group) in enumerate(records.items(), 1):
        locations = match_positions(read(a), read(b))
        for feed, row in group.items():
            measured = verify_observations(row, locations, image(a, feed), image(b, feed))
            totals.update(rows=1, **measured)
        if n % 50 == 0 or n == len(records):
            print("Overlaps", n, "of", len(records), "rows", totals["rows"],
                  "positions", totals["positions"], "compared", totals["compared"],
                  "positions_3m", totals["positions_3m"], "compared_3m", totals["compared_3m"], flush=True)
    return totals


def audit(base, pin, views):
    import numpy as np
    study = Study(base, None)
    require(study.pin == views, "Different image packet inventory")
    records, plan, sums = inventory(base, pin, study.registry["images"])
    keys = {k for pair in records for k in pair}
    pins = {}
    for key in sorted(keys):
        desc = study.registry["records"][key]
        win = plan[key]["window"]
        data = verify_file(study.dest/"views"/(key+".js"), desc["file"], read=True)
        meta, _ = packet(data, desc["packet_sha256"], key, dict(zones=[win["height"], win["width"]]))
        pins[key] = {r["feed"]: r["packet_sha256"] for r in meta["series"]}
        require(pins[key].keys() == desc["campaigns"].keys(), "Changed frame roster")

    @lru_cache(maxsize=12)
    def read(k):
        win = plan[k]["window"]
        mask = raster(study.days, study.cal["records"][k]["inside"], 9*win["height"]*win["width"])
        return win, np.frombuffer(mask, dtype="u1").reshape(3*win["height"], -1)

    @lru_cache(maxsize=16)
    def image(k, f):
        return frame(study, k, f, pins[k][f])

    observed = verify_pairs(records, read, image)
    require(observed == {k: sums[k] for k in ("rows", "positions", "compared", "positions_3m", "compared_3m")},
            "Packed observations do not cover the full overlap table")
    print("Repeated observations verified", pin, "from", views)
    print("Reproduces same-day image measurements only. No ground reference or independent accuracy check.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--pin", required=True, help="SHA-256 of repeated.json")
    cli.add_argument("--views", required=True, help="SHA-256 of views.json")
    audit(**vars(cli.parse_args()))
