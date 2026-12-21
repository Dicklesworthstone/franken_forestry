"""Do two overlapping activities return the same image values on the same ground?

Use the independent export windows that the atlas already retained. Never issue
a new request, seek a better match or change an observation. A center shared by
k activities accounts for k*(k-1)/2 unordered pairs in each campaign.
"""
import argparse
from collections import Counter
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_naip import Archive, pack, sha
from atlas_naip_calendar import Window, unpack
from atlas_naip_images import read_plan, WINDOWS
from atlas_naip_publish import Study, store
from atlas_naip_tiles import observation
from atlas_naip_zones import read_calendar, CALENDAR
from atlas_verify import checked, products, require, table
from atlas_verify_area import FILES, RELEASE
from treatment_history_report import tabulate

KINDS = ("same_request", "same_ids_other_window", "different_ids")


@dataclass(frozen=True)
class Shared:
    a: str
    b: str
    state: str
    i: np.ndarray
    j: np.ndarray
    nested: np.ndarray


def intersect(left, right):
    """Row-major paired offsets in two north-up 1 m grids with integral corners."""
    wa, a = left
    wb, b = right
    x, y = max(wa.x, wb.x), min(wa.y, wb.y)
    w = min(wa.x+wa.columns, wb.x+wb.columns)-x
    h = y-max(wa.y-wa.rows, wb.y-wb.rows)
    require((wa.x-wb.x) % 3 == (wa.y-wb.y) % 3 == 0, "Misaligned 3 m centers")
    if min(h, w) <= 0:
        return np.array([], dtype="i4"), np.array([], dtype="i4"), np.array([], dtype=bool)

    def clip(win, mask):
        return mask[win.y-y:win.y-y+h, x-win.x:x-win.x+w]

    r, c = np.nonzero(clip(wa, a) & clip(wb, b))

    def offsets(win):
        return ((win.y-y+r)*win.columns+x-win.x+c).astype("i4")
    nested = ((r+wa.y-y) % 3 == 1) & ((c+x-wa.x) % 3 == 1)
    return offsets(wa), offsets(wb), nested


def locations(folder, plan, cal, blob):
    products(folder, checked(folder/"manifest.json", RELEASE), FILES)
    rows = []
    seen = set()

    @lru_cache(maxsize=10)
    def inside(k):
        w = Window.from_plan(plan[k])
        mask = unpack(blob, cal["records"][k]["inside"], w)
        require(mask.max() <= 1 and np.count_nonzero(mask) == cal["records"][k]["pixels"],
                "Unexpected inside mask")
        return w, mask

    for pair in table(folder/"overlap.csv"):
        a, b = pair["activity_a"], pair["activity_b"]
        state = plan[a]["state"]
        require(a < b and (a, b) not in seen and state == plan[b]["state"]
                and len(plan[a]["flights"]) == 8 and plan[a]["flights"].keys() == plan[b]["flights"].keys(),
                "Noncanonical pair or different campaigns")
        seen.add((a, b))
        i, j, nested = intersect(inside(a), inside(b))
        require(int(pair["centers_1m"]) == len(i) and int(pair["centers_3m"]) == np.count_nonzero(nested),
                f"Shared support differs for {a} {b}")
        rows.append(Shared(a, b, state, i, j, nested))
    sizes = (len(rows), sum(len(p.i) for p in rows), sum(int(p.nested.sum()) for p in rows))
    require(sizes == (752, 18902883, 2100355), "Different shared inventory")
    print("Pairs, 1 m and 3 m positions", *sizes, "without centers", sum(not len(p.i) for p in rows),
          sum(not p.nested.any() for p in rows), flush=True)
    return rows


def box_numbers(boxes, x, y):
    """The coordinates are cell centers, never on an edge."""
    index = np.full(len(x), -1, dtype="i4")
    for i, (left, bottom, right, top) in enumerate(boxes):
        match = (x >= left) & (x < right) & (y >= bottom) & (y < top)
        require(np.all(index[match] == -1), "Overlapping request boxes")
        index[match] = i
    require(np.all(index >= 0), "Point outside request")
    return index


def requests(a, b, f, x, y):
    groups = np.array([[2 if aa != bb else int(a["boxes"][i] != b["boxes"][j])
                        for j, bb in enumerate(b["flights"][f])] for i, aa in enumerate(a["flights"][f])],
                      dtype="u1")
    return groups[box_numbers(a["boxes"], x, y), box_numbers(b["boxes"], x, y)]


def compare(p, f, a, b, first, second):
    """On common support pick the first maximum in north-to-south, then west-to-east order."""
    w = Window.from_plan(a)
    r, c = np.divmod(p.i, w.columns)
    x, y = w.x+c+.5, w.y-r-.5
    request = requests(a, b, f, x, y)
    va, vb = first.valid.ravel()[p.i], second.valid.ravel()[p.j]
    da, db = first.dates.ravel()[p.i], second.dates.ravel()[p.j]
    require(first.days == second.days and len(first.days) <= 253, "Different day dictionaries")
    dated = (da > 0) & (da <= len(first.days)) & (db > 0) & (db <= len(first.days))
    agree = (da == db) & dated
    ok = va & vb & agree
    ia = first.bands.reshape(4, -1)[:, p.i[ok]].astype("i4")
    ib = second.bands.reshape(4, -1)[:, p.j[ok]].astype("i4")
    delta = np.abs(ia-ib)
    largest = delta.max(axis=0)
    changed = largest > 0
    # Products of byte values, including the factor of two, fit in 32 bits.
    denom = (ia[0]+ia[3])*(ib[0]+ib[3])
    numer = 2*np.abs(ia[3]*ib[0]-ib[3]*ia[0])
    ratios = denom > 0
    row = dict(positions=len(p.i), positions_3m=int(p.nested.sum()),
               missing_a=int((~va).sum()), missing_b=int((~vb).sum()), missing_either=int((~(va & vb)).sum()),
               unknown_day=int((~dated).sum()), different_day=int((dated & ~agree).sum()),
               compared=len(largest), changed=int(changed.sum()),
               compared_3m=int(p.nested[ok].sum()), changed_3m=int((p.nested[ok] & changed).sum()),
               sum_abs=int(delta.sum()), max_band=int(largest.max()) if largest.size else None,
               ratios=int(ratios.sum()), changed_ratios=int(np.count_nonzero(numer[ratios])),
               max_index=float((numer[ratios]/denom[ratios]).max()) if ratios.any() else None)
    for m, label in enumerate(KINDS):
        row[label] = int((request == m).sum())
        row[label+"_compared"] = int((request[ok] == m).sum())
        row[label+"_changed"] = int(((request[ok] == m) & changed).sum())
    example = dict.fromkeys(("east_m", "north_m", "day", "request", "rgbn_a", "rgbn_b"))
    if largest.size:
        k = int(largest.argmax())
        cell = np.flatnonzero(ok)[k]
        example.update(east_m=float(x[cell]), north_m=float(y[cell]), day=first.days[da[cell]-1],
                       request=KINDS[request[cell]], rgbn_a=ia[:, k].astype("u1").tobytes().hex(), rgbn_b=ib[:, k].astype("u1").tobytes().hex())
    return dict(row, **example)


def output(db, ctx, cases):
    """Group nearby requests and bound the number of live frames."""
    def read(key, f):
        item = ctx.plan["activities"][key]
        return observation(db, key, item, f, ctx.plan["images"][f], ctx.inventory,
                           ctx.cal["records"][key], ctx.cal, ctx.blob)[1]

    rows = []
    for state in sorted({p.state for p in cases}):
        group = [p for p in cases if p.state == state]
        plan = ctx.plan["activities"]
        for f in plan[group[0].a]["flights"]:
            load = lru_cache(maxsize=8)(read)
            year = ctx.cal["groups"][f+"/"+state]["year"]
            for p in group:
                a, b = plan[p.a], plan[p.b]
                result = compare(p, f, a, b, load(p.a, f), load(p.b, f))
                rows.append(dict(activity_a=p.a, activity_b=p.b, state=state, campaign=year, feed=f, **result))
            print("Verified source windows", state, year, "through", len(rows), "pair campaigns", flush=True)
            load.cache_clear()
    return sorted(rows, key=lambda r: (r["activity_a"], r["activity_b"], r["campaign"]))


def summarize(rows):
    counts = Counter()
    for r in rows:
        counts["rows"] += 1
        counts["supported"] += int(r["compared"] > 0)
        counts["different"] += int(r["changed"] > 0)
        for name, n in r.items():
            if type(n) is int and name not in ("campaign", "max_band"):
                counts[name] += n
    return dict(**counts, max_band=max(r["max_band"] for r in rows if r["compared"]),
                max_index=max(r["max_index"] for r in rows if r["ratios"]))


def run(base, *, geometry=False, images=None, replay=False):
    out = base/"structure/aerial"
    cal, blob = read_calendar(out)
    plan = read_plan(out)["activities"]
    cases = locations(base/"structure/area", plan, cal, blob)
    if geometry:
        require(not replay and not images, "Geometry check does not compare imagery")
        return
    checked(out/"images.json", images)
    with Archive(out/"photos.sqlite", False) as db:
        ctx = Study(base, db, False)
        require(ctx.images == images, "Different export manifest")
        rows = output(db, ctx, cases)
    require(len(rows) == 6016, "Missing comparisons")
    result = summarize(rows)
    print("Comparison totals", result)
    name = "repeated.csv"
    info = dict(area=RELEASE, calendar=CALENDAR, windows=WINDOWS, images=images,
                products={name: store(out/name, tabulate(rows), replay)}, totals=result)
    pin = store(out/"repeated.json", pack(info), replay)["sha256"]
    print("Same-ground comparison", pin, "replay", replay)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    mode = cli.add_mutually_exclusive_group(required=True)
    mode.add_argument("--geometry", action="store_true")
    mode.add_argument("--images", help="Expected SHA-256 of the complete image inventory")
    cli.add_argument("--replay", action="store_true")
    run(**vars(cli.parse_args()))
