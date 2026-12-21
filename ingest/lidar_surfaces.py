"""Construct 3 m ground and first-return layers for the FACTS activity polygons.

The archive uses the LCMS Albers origin. Grid indices refer to *centers*.
Polygons are processed independently, including repeated observations.
"""
import argparse
import io
import json
from pathlib import Path
import time

import numpy as np
from pyproj import Transformer
import shapely as sh

from lidar_capture import Source
from lidar_footprints import activities, check, project, TABLE
from lidar_points import Clips, inverse, margins, pack, sha
from lidar_sections import profile, read_section
from lidar_terrain import (PIXEL, RETURN_CLASSES, cell_quantile, error_summary,
                           estimate, ground_bins, holdout_errors, support_mask)
from lidar_tiles import FOOTPRINT_HASH, PADDING_M, source_name
import treatment_overlap as overlap

HISTORY = "national/results/annual-cells.json"
ALGORITHM = "3m-local-plane-1"
EXTENT = 36


def grid_window(shape, grid):
    """Thirty-metre-aligned window including each polygon's support margin."""
    x, y, u, v = shape.bounds
    a, b, left, d, e, top, g, h, j = grid["transform"]
    if (a, b, d, e, g, h, j) != (30, 0, 0, -30, 0, 0, 1) or not 12 < PADDING_M < EXTENT:
        raise ValueError("Unexpected transform or search margin")
    c0, r0 = np.floor([(x-left-EXTENT)/30, (top-v-EXTENT)/30]).astype(int)
    c1, r1 = np.ceil([(u-left+EXTENT)/30, (top-y+EXTENT)/30]).astype(int)
    if not (0 <= c0 < c1 <= grid["width"] and 0 <= r0 < r1 <= grid["height"]):
        raise ValueError("Polygon outside native grid")
    return dict(left=float(left + c0*30), top=float(top - r0*30),
                col=int(c0), row=int(r0), width=int((c1-c0)*10), height=int((r1-r0)*10))


def centers(cell, width):
    return (np.column_stack([cell % width, cell // width]) + .5) * PIXEL


def intersect(geometry, window, xy):
    return sh.intersects_xy(geometry, window["left"]+xy[:, 0], window["top"]-xy[:, 1])


def geometry_masks(geometry, window, grid, records):
    """Reconcile independent vector point-in-polygon with grid_history.py rasterization."""
    sh.prepare(geometry)
    w, h = window["width"], window["height"]
    y, x = np.indices((h//10, w//10))
    xy = 30 * (np.column_stack([x.ravel(), y.ravel()]) + .5)
    ok = intersect(geometry, window, xy)
    ids = (y.ravel()[ok]+window["row"])*grid["width"] + x.ravel()[ok]+window["col"]
    if not np.array_equal(ids, [r[0] for r in records]):
        raise ValueError("Vector-derived LCMS locations differ from the captured history")
    xy = centers(np.arange(w*h), w)
    inside = intersect(geometry, window, xy)
    return inside, xy[inside], intersect(geometry.buffer(-15.), window, xy[inside])


def first_stats(ids, heights, n):
    """Observed zeros remain distinct from unsupported locations."""
    observed = np.isfinite(heights)
    ids, h = ids[observed], heights[observed]
    return dict(p95=cell_quantile(ids, h, .95, n).astype("<f4"),
                over2=np.bincount(ids[h > 2], minlength=n).astype("<i4"),
                over5=np.bincount(ids[h > 5], minlength=n).astype("<i4"))


def summarize(cell, is_core, surface, first, p95, over2, over5, raw_count):
    use = np.isfinite(p95)
    valid = np.isfinite(surface[:, 0])
    total = int(first[use].sum())
    if not (np.array_equal(use, valid & (first > 0))
            and np.all((over5 <= over2) & (over2 <= first))):
        raise ValueError("Support masks disagree")

    def stats(keep):
        selected = use & keep
        n = int(selected.sum())
        m = int(first[selected].sum())
        slopes = np.hypot(surface[:, 1], surface[:, 2])[valid & keep] * 100
        return dict(centers=int(keep.sum()), terrain=int((valid & keep).sum()),
                    supported=n, first_normalized=m,
                    median_slope_pct=float(np.median(slopes)) if slopes.size else None,
                    median_cell_p95_m=float(np.median(p95[selected])) if n else None,
                    mean_cell_p95_m=float(np.mean(p95[selected], dtype=float)) if n else None,
                    mean_cover_2m=float(np.mean(over2[selected]/first[selected])) if n else None,
                    mean_cover_5m=float(np.mean(over5[selected]/first[selected])) if n else None,
                    pooled_cover_2m=float(over2[selected].sum()/m) if m else None)

    metrics = stats(np.ones(len(cell), bool))
    metrics["core"] = stats(is_core)
    metrics.update(first_screened=int(first.sum()), first_without_ground=int(first.sum())-total,
                   center_area_m2=len(first)*9, observed_returns=raw_count,
                   observed_returns_m2=raw_count/(9*len(first)) if len(first) else None,
                   screened_first_m2=int(first.sum())/(9*len(first)) if len(first) else None)
    return metrics


def transform_all(p, transform, win):
    """Use only bounded transformation chunks on large polygons."""
    u = np.empty(len(p))
    v = np.empty(len(p))
    for i in range(0, len(p), 500_000):
        part = p[i:i+500_000]
        x, y = transform.transform(part["x"]/100., part["y"]/100., errcheck=True)
        u[i:i+len(x)] = x-win["left"]
        v[i:i+len(x)] = win["top"]-y
    if (np.any(u < 0) or np.any(u >= win["width"]*PIXEL)
            or np.any(v < 0) or np.any(v >= win["height"]*PIXEL)):
        raise ValueError("Return outside buffered analysis window")
    return u, v


def reconstruct(p, shape, grid, history, transform, section=None):
    win = grid_window(shape, grid)
    w = win["width"]
    inside, xy, core = geometry_masks(shape, win, grid, history)
    cell = np.flatnonzero(inside)
    x, y = transform_all(p, transform, win)
    address = (y.astype(np.int32)//PIXEL)*w + x.astype(np.int32)//PIXEL
    local = inside[address]
    keep = support_mask(p)
    ground = keep & (p["cls"] == 2)
    bins = ground_bins(x[ground], y[ground], p["z"][ground]/100., PIXEL*w)
    test_ids, test_row, err = holdout_errors(bins, inside, w)
    fit = estimate(bins, xy)
    ids = np.full(len(inside), -1, np.int32)
    ids[cell] = np.arange(len(cell))
    ok = local & keep & (p["ret"] == 1) & np.isin(p["cls"], RETURN_CLASSES)
    ix = ids[address[ok]]
    first = np.bincount(ix, minlength=len(cell)).astype("<i4")
    z = p["z"][ok]/100.
    # Evaluate each 3 m plane at the actual return, accounting for the slope.
    z -= fit[ix, 0]
    z -= (x[ok] - xy[ix, 0])*fit[ix, 1]
    z -= (y[ok] - xy[ix, 1])*fit[ix, 2]
    stats = first_stats(ix, z, len(cell))
    if section is not None:
        i = np.flatnonzero(local & keep & np.isin(p["cls"], RETURN_CLASSES))
        section.update(profile(p, i, ids[address[i]], x, y, xy, fit, first,
                               stats["over2"], stats["over5"]))
        del i
    summary = summarize(cell, core, fit, first, **stats, raw_count=int(local.sum()))
    summary.update(error_summary(err))
    values, counts = np.unique(p["cls"][local], return_counts=True)
    summary.update(buffered_points=len(p), area_m2=float(shape.area),
                   retained_ground=int((local & ground).sum()), buffered_1m_ground_bins=len(bins),
                   overlap=int((local & ((p["flags"] & 8) != 0)).sum()),
                   withheld=int((local & ((p["flags"] & 4) != 0)).sum()),
                   rejected=int((local & ~keep).sum()),
                   strips=len(np.unique(p["strip"][local])),
                   classes={str(v): int(n) for v, n in zip(values, counts)},
                   below_minus_1m=int((z < -1).sum()), above_60m=int((z > 60).sum()))
    if len(err) and not np.all(inside[test_ids[test_row]]):
        raise ValueError("Holdout outside footprint")
    # Missing surface values are IEEE NaNs in the arrays and JSON nulls
    # in summaries. Save paired validation errors including unsupported bins.
    layers = dict(cell=cell.astype("<i4"), core=core, surface=fit.astype("<f4"), first=first,
                  validation_cell=test_ids[test_row].astype("<i4"), error=err.astype("<f4"), **stats)
    return win, summary, layers


def prepare_outputs(available, ids, targets, *, ready, replay):
    """Check the whole requested roster before the first expensive reconstruction."""
    if ready and replay:
        raise ValueError("Replay cannot skip incomplete activities")
    keys = sorted(available if ids is None else ids)
    if not keys or len(set(keys)) != len(keys) or any(k not in available for k in keys):
        raise ValueError("Empty selection, duplicate or unknown activity")
    for folder, suffix in targets:
        if replay:
            for key in keys:
                path = folder/(key+suffix)
                if not path.is_file():
                    raise FileNotFoundError(f"Missing archived result {path}")
        else:
            folder.mkdir(exist_ok=True)
    return keys


def write(path, data, *, replay=False):
    # A file can disappear during a multi-hour run. Replay must still only read.
    if replay or path.exists():
        if path.read_bytes() != data:
            raise ValueError(f"Divergent archived result {path}")
    else:
        with path.open("xb") as stream:
            stream.write(data)


def archive(meta, layers):
    buf = io.BytesIO()
    np.savez_compressed(buf, meta=np.frombuffer(pack(meta), dtype=np.uint8), **layers)
    return buf.getvalue()


def read(path):
    with np.load(path, allow_pickle=False) as data:
        meta = json.loads(data["meta"].tobytes())
        if meta["algorithm"] != ALGORITHM or meta["id"] != path.stem:
            raise ValueError("Inconsistent activity file")
        return meta, {k: data[k] for k in data.files if k != "meta"}


def inventory(base):
    history_path = base / HISTORY
    check(history_path, overlap.GRID_PIN)
    raw = history_path.read_bytes()
    history, _ = overlap.load(raw, (base/TABLE).read_bytes())
    return history, json.loads(raw)["grid"]


def process(base, bundle_path, output, ids=None, replay=False, ready=False, sections=None):
    # The plans are replayed against the source hierarchy by lidar_points.
    root = bundle_path.parent
    check(root/"footprints-first.json", FOOTPRINT_HASH)
    feet = json.loads((root/"footprints-first.json").read_bytes())
    rows, geoms = activities(base)
    history, grid = inventory(base)
    transform = Transformer.from_crs(3857, grid["crs"], always_xy=True)
    bundle = json.loads(bundle_path.read_bytes())
    if bundle["padding_m"] != PADDING_M:
        raise ValueError("Unexpected search margin")
    paths = inverse(bundle)
    targets = [(output, ".npz")]
    if sections is not None:
        if output.resolve() == sections.resolve():
            raise ValueError("Provide separate section and surface directories")
        targets.append((sections, ".npz"))
    keys = prepare_outputs(paths, ids, targets, ready=ready, replay=replay)
    _, hashes = margins(geoms, keys, PADDING_M)
    with Clips(root) as clips, Source(root) as source:
        for k in keys:
            started = time.monotonic()
            target = bundle["targets"][k]
            data = feet["projects"][str(target["fid"])]
            survey = source_name(data)
            if survey != target["name"] or k != rows[k]["activity_cn"]:
                raise ValueError("Survey or activity mismatch")
            if ready:
                n, = clips.db.execute("select count(*) from clips where id=?", (k,)).fetchone()
                if n < len(paths[k]):
                    continue
            path = output / (k + ".npz")
            section_path = sections/path.name if sections is not None else None
            if path.exists() and not replay and (section_path is None or section_path.exists()):
                m, _ = read(path)
                if m["target"] != target or m["nodes"] != len(paths[k]):
                    raise ValueError("Earlier observation belongs to another survey")
                if section_path is not None:
                    read_section(section_path, sha(path.read_bytes()), m["clip_sha256"])
                continue
            pts, fingerprint = clips.read(k, paths[k], hashes[k])
            geom = project(geoms[k], 4326, grid["crs"])
            selection = {} if section_path is not None else None
            win, summary, arrays = reconstruct(pts, geom, grid, history[k], transform, selection)
            meta = dict(id=k, algorithm=ALGORITHM, grid_sha256=overlap.GRID_PIN,
                        target=target, nodes=len(paths[k]), clip_sha256=fingerprint,
                        window=win, summary=summary,
                        survey_sha256=sha(source.read(survey+"/ept.json")))
            raw = archive(meta, arrays)
            write(path, raw, replay=replay)
            detail = []
            if section_path is not None:
                section = archive(dict(id=k, surface_sha256=sha(raw), clip_sha256=fingerprint),
                                  selection)
                write(section_path, section, replay=replay)
                sample, _ = read_section(section_path, sha(raw), fingerprint)
                detail = ["section", sample["sampled"], "/", sample["eligible"], sha(section)]
                del selection, section
            print(k, "centers", summary["centers"], "supported", summary["supported"],
                  "validation", summary["predicted_bins"], "/", summary["validation_bins"],
                  "p95 height", summary["median_cell_p95_m"], "mae m", summary["mae_m"],
                  "sha256", sha(raw), *detail, "seconds", round(time.monotonic()-started, 2), flush=True)
            del pts, arrays, raw


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("plan", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--ids", nargs="+")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--replay", action="store_true", help="Compare every requested archive without writing")
    mode.add_argument("--ready", action="store_true", help="Skip incomplete tile sets during capture")
    parser.add_argument("--sections", type=Path, help="Retain measured profiles and display samples")
    args = parser.parse_args()
    process(args.base, args.plan, args.output, args.ids, args.replay, args.ready, args.sections)
