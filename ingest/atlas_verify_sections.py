"""Check the displayed 3DEP samples against the original ordered clip bytes.

This reader does not fit terrain or call the sampling and surface builders.
It uses the archived float32 planes, retaining both sides of the rounding
interval. A midpoint is identified by its exact integer rank in the complete
eligible population. Memory use depends on the 3 m grid and one point batch.
"""
import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import sys
import time

import numpy as np
from pyproj import CRS, Transformer

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_verify import PLAN, checked, require, sha

RAW = np.dtype("i,i,i,B,B,B,B,H").newbyteorder("<")
RAW.names = ("x", "y", "z", "classification", "flags", "return_number", "total", "strip")
MAX_SAMPLE = 120_000
# The LCMS grid shares Albers parameters with EPSG 5070, but its datum
# is WGS84. Even a change below 0.000023 m can cross a 1 cm bin edge.
ALBERS = "+proj=aea +lat_1=29.5 +lat_2=45.5 +lat_0=23 +lon_0=-96 +datum=WGS84 +units=m +type=crs"
# The lower tail is strictly below -1 m. Subsequent bins include the upper edge.
EDGES = np.array([np.nextafter(-1., -np.inf), 2., 5., 10., 15., 20., 25., 30., 40., 60.])


def batches(db, key, meta, size=600_000):
    receipt, buffer = [], bytearray()
    for path, count, pin, raw in db.execute(
            "select path,count,sha,points from clips where id=? order by path", (key,)):
        require(len(raw) == 18*count and sha256(raw).hexdigest() == pin, f"Different clip {key} at {path}")
        receipt.append([path, count, pin])
        buffer.extend(raw)
        if len(buffer) >= 18*size:
            yield np.frombuffer(buffer, dtype=RAW)
            buffer = bytearray()
    if buffer:
        yield np.frombuffer(buffer, dtype=RAW)
    packed = json.dumps(receipt, separators=(",", ":")).encode()
    require(len(receipt) == meta["nodes"] and sha256(packed).hexdigest() == meta["clip_sha256"],
            f"Different ordered clip inventory for {key}")


def selected_slots(address, ordinals, selected, earlier):
    """Count earlier eligible returns in the same cell, independently of a stable sort."""
    # The global clip ordinal breaks every tie. All earlier batches contain
    # smaller ordinals. Sort only this batch, then search for the sampled keys.
    keys = (address.astype(np.int64) << 32) | ordinals
    wanted = keys[selected]
    ordered = np.sort(keys, kind="quicksort")
    base = address[selected]
    first = np.searchsorted(ordered, base.astype(np.int64) << 32)
    return earlier[base] + np.searchsorted(ordered, wanted) - first


def check_ranks(population, slots, cells):
    """Each sample rank must bracket the exact midpoint of its mass interval."""
    n, k = int(population.sum()), len(slots)
    require(k == min(n, MAX_SAMPLE) and n < 2**31, "Incorrect sample denominator")
    rank = (population.cumsum()-population)[cells]+slots
    target = (2*np.arange(k, dtype=np.int64)+1)*n
    require(np.all((rank*2*k <= target) & (target < (rank+1)*2*k)), "Incorrect sampled return rank")


def histogram(height, classes, first):
    h = np.searchsorted(EDGES, height, side="left")
    index = (classes-1)*11+h
    counts = np.bincount(index, minlength=55).reshape(5, 11)
    return np.vstack((counts, np.bincount(h[first], minlength=11))).cumsum(axis=1)


def check_sample(sample, rows, idx, raw, x, y, heights, error):
    for dst, src in (("z_cm", "z"), ("cls", "classification"), ("strip", "strip"),
                     ("ret", "return_number"), ("nret", "total")):
        require(np.array_equal(sample[dst][rows], raw[src][idx]), f"Different sampled {dst}")
    for axis, local in (("x_cm", x), ("y_cm", y)):
        require(np.array_equal(sample[axis][rows], np.floor(local[idx]*100)), f"Different sampled {axis}")
    require(np.all(np.abs(sample["height_mm"][rows]/1000.-heights) <= error+.0005),
            "Different sampled height")


def recount(chunks, transform, meta, grid, profile, sample):
    win, summary = meta["window"], meta["summary"]
    width, height = win["width"], win["height"]
    cell = grid["cell"]
    size = len(cell)
    require(size and 0 <= cell[0] and cell[-1] < width*height and np.all(np.diff(cell) > 0),
            "Invalid footprint cells")
    lookup = np.full(width*height, -1, np.int32)
    lookup[cell] = np.arange(size)
    planes = grid["surface"][:, :3].astype(np.float64)
    terrain = np.isfinite(planes[:, 0])
    require(np.array_equal(np.isfinite(planes), np.broadcast_to(terrain[:, None], planes.shape)),
            "Inconsistent plane mask")
    # Coordinates are horizontally within 1.5 m of their centre. Bound
    # each archived float32 coefficient independently, including subtraction.
    eps = np.finfo(np.float32).eps
    tolerance = 1.e-8+eps*(np.abs(planes[:, 0])+1.5*np.abs(planes[:, 1:]).sum(axis=1))
    p95 = grid["p95"].astype(np.float64)
    radius = eps*np.abs(p95)+1.e-8
    order = np.argsort(sample["ordinal"])
    addresses = sample["ordinal"][order].astype(np.int64)
    require(not len(order) or (addresses[0] >= 0 and addresses[-1] < summary["buffered_points"]
                               and np.all(np.diff(addresses) > 0)), "Invalid source ordinals")
    slots, cells = np.full(len(order), -1, np.int64), np.zeros(len(order), np.int32)
    counts = np.zeros((8, size), np.int64)
    population, first, low2, high2, low5, high5, below, at_most = counts
    lower = np.zeros((6, 11), np.int64)
    upper = np.zeros_like(lower)
    begin = rejected = observed = missing = ambiguous = 0
    for raw in chunks:
        end = begin+len(raw)
        x, y = transform.transform(raw["x"]/100., raw["y"]/100., errcheck=True)
        x -= win["left"]
        y = win["top"]-y
        require(np.all((x >= 0) & (x < width*3) & (y >= 0) & (y < height*3)), "Return outside window")
        address = lookup[(y/3).astype(np.int32)*width+(x/3).astype(np.int32)]
        flag, number, cls = raw["flags"], raw["return_number"], raw["classification"]
        require(np.all(flag < 16), "Unknown flag")
        valid = ((flag == 0) | (flag == 2)) & (number > 0) & (number <= raw["total"])
        observed += np.count_nonzero(address >= 0)
        rejected += np.count_nonzero((address >= 0) & ~valid)
        inside = (address >= 0) & valid & (cls >= 1) & (cls <= 5)
        first += np.bincount(address[inside & (number == 1)], minlength=size)
        eligible = np.flatnonzero(inside & terrain[address])
        missing += np.count_nonzero(inside)-len(eligible)
        pos = address[eligible]

        # Evaluate the stored planes at original positions, before the
        # dependent rounding of the local centimetres and millimetres.
        dx = x[eligible]-(cell[pos] % width*3+1.5)
        dy = y[eligible]-(cell[pos] // width*3+1.5)
        h = raw["z"][eligible]/100.-(planes[pos, 0]+planes[pos, 1]*dx+planes[pos, 2]*dy)
        margin = tolerance[pos]
        lo, hi = h-margin, h+margin
        initial = number[eligible] == 1
        low_counts = histogram(hi, cls[eligible], initial)
        high_counts = histogram(lo, cls[eligible], initial)
        lower += low_counts
        upper += high_counts
        ambiguous += int((high_counts[:5]-low_counts[:5]).sum())

        # Certify first-return thresholds and the stored nearest-rank
        # quantile without repeating the producer's quantile algorithm.
        ids = pos[initial]
        left, right = lo[initial], hi[initial]
        for threshold, minimum, maximum in ((2, low2, high2), (5, low5, high5)):
            minimum += np.bincount(ids[left > threshold], minlength=size)
            maximum += np.bincount(ids[right > threshold], minlength=size)
        below += np.bincount(ids[right < (p95-radius)[ids]], minlength=size)
        at_most += np.bincount(ids[left <= (p95+radius)[ids]], minlength=size)

        i, j = np.searchsorted(addresses, [begin, end])
        if i < j:
            rows = order[i:j]
            idx = addresses[i:j]-begin
            selected = np.searchsorted(eligible, idx)
            require(np.all(selected < len(eligible)) and np.array_equal(eligible[selected], idx),
                    "Ineligible sampled return")
            slots[rows] = selected_slots(pos, eligible+begin, selected, population)
            cells[rows] = pos[selected]
            check_sample(sample, rows, idx, raw, x, y, h[selected], margin[selected])
        population += np.bincount(pos, minlength=size)
        begin = end

    require(begin == summary["buffered_points"] and observed == summary["observed_returns"]
            and rejected == summary["rejected"] and missing == profile["without_ground"]
            and population.sum() == profile["eligible"] and len(order) == profile["sampled"]
            and np.count_nonzero(population) == profile["occupied_cells"]
            and len(np.unique(cells)) == profile["covered_cells"] and np.all(slots >= 0),
            "Return accounting differs")
    check_ranks(population, slots, cells)
    require(profile["classes"] == [1, 2, 3, 4, 5] and profile["upper_after_low_m"] == EDGES[1:].tolist(),
            "Different class or height boundaries")
    counts = np.array([*profile["by_class"], profile["first"]])
    require(counts.shape == (6, 11) and counts.dtype.kind in "iu" and np.all(counts >= 0),
            "Invalid histogram")
    cumulative = counts.cumsum(axis=1)
    require(np.all((lower <= cumulative) & (cumulative <= upper)), "Height bins outside rounding bounds")
    require(np.array_equal(first, grid["first"]) and np.array_equal(terrain & (first > 0), np.isfinite(p95)),
            "Different first-return coverage")
    for name, lo, hi in (("over2", low2, high2), ("over5", low5, high5)):
        require(np.all((lo <= grid[name]) & (grid[name] <= hi)), f"Different {name} counts")
    supported = np.isfinite(p95)
    rank = (19*first[supported]+19)//20
    require(np.all((below[supported] < rank) & (rank <= at_most[supported])), "Different P95 rank")
    return dict(buffered=begin, observed=int(observed), rejected=int(rejected), without_ground=int(missing),
                eligible=int(population.sum()), sampled=len(slots), occupied=int(np.count_nonzero(population)),
                p95=int(supported.sum()), first=int(first[supported].sum()), boundary_intervals=ambiguous)


def activity(db, root, key, transform):
    path = root/"surfaces"/(key+".npz")
    section = root/"sections"/path.name
    with np.load(path, allow_pickle=False) as src:
        meta = json.loads(src["meta"].tobytes())
        grid = {name: src[name] for name in ("cell", "first", "over2", "over5", "p95", "surface")}
    with np.load(section, allow_pickle=False) as src:
        info = json.loads(src["meta"].tobytes())
        profile = json.loads(src["profile"].tobytes())
        sample = {k: src[k] for k in src.files if k not in ("meta", "profile")}
    require(key == meta["id"] == info["id"] and info["surface_sha256"] == sha(path)
            and info["clip_sha256"] == meta["clip_sha256"] and profile["method"] == "ordered-3m-midpoints-1",
            "Different surface or clip")
    totals = recount(batches(db, key, meta), transform, meta, grid, profile, sample)
    pins = (key, meta["clip_sha256"], info["surface_sha256"], sha(section))
    return totals, (" ".join(pins)+"\n").encode("ascii")


def verify(base, ids=None):
    root = base/"structure"
    plan = checked(root/"treatments-all.json", PLAN)
    keys = sorted(ids or plan["targets"])
    require(len(plan["targets"]) == 1357 and len(keys) == len(set(keys)) and set(keys) <= plan["targets"].keys(),
            "Unknown or repeated activities")
    locator = checked(root/"locator.json", "5aec94e7c1410893e24726cb8580b42236712929f3cfc21600319d7b38e1469c")
    require(CRS.from_user_input(ALBERS).equals(CRS.from_user_input(locator["grid"]["crs"])),
            "Unexpected LCMS Albers datum or projection")
    transform = Transformer.from_crs(3857, ALBERS, always_xy=True)
    totals = Counter()
    inventory = sha256()
    started = time.monotonic()
    db = sqlite3.connect((root/"returns.sqlite").resolve().as_uri()+"?mode=ro", uri=True, timeout=60)
    try:
        for i, key in enumerate(keys, 1):
            try:
                counts, record = activity(db, root, key, transform)
                totals.update(counts)
                inventory.update(record)
            except Exception as error:
                raise ValueError(f"{key} failed return audit: {error}") from error
            if i <= 3 or i % 25 == 0 or i == len(keys):
                print("checked", i, "of", len(keys), "through", key, "memberships", totals["buffered"],
                      "samples", totals["sampled"], "seconds", round(time.monotonic()-started, 1), flush=True)
    finally:
        db.close()
    print("records", len(keys), "full roster", ids is None, json.dumps(dict(totals), sort_keys=True))
    print("Ordered activity, clip, surface, section SHA-256", inventory.hexdigest())
    print("Exact sample ranks and source fields. Height tests allow archived rounding. No terrain refit.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--ids", nargs="+")
    verify(**vars(cli.parse_args()))
