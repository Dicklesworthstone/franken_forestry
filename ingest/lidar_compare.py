"""Compare local ground planes with USGS elevation and export aligned rasters.

The 1/3 arc-second product can share source surveys with the local estimate.
Differences describe agreement at different support scales. They cannot
replace the withheld-ground check or independent field control.
"""
import argparse
from contextlib import ExitStack, contextmanager
import json
from pathlib import Path

import numpy as np
from pyproj import Transformer
import rasterio
from rasterio.crs import CRS
from rasterio.io import MemoryFile
from rasterio.transform import from_origin
from rasterio.windows import Window

from atlas_capture import DEM_KEYS, digest, verify, path_of
from lidar_footprints import check, HASHES, TABLE
from lidar_points import pack, sha
from lidar_surfaces import centers, inventory, prepare_outputs, read, write
from lidar_tiles import FOOTPRINT_HASH
from treatment_history import compress, contains, ordered, GRID_PIN

NODATA = -9999.
BANDS = ("ground_m", "slope_pct", "ground_bins", "radius_m", "first_count",
         "first_p95_m", "first_over2_pct", "first_over5_pct", "usgs_m",
         "ground_minus_usgs_m", "interior_15m")


def check_tile(key, src):
    t = src.transform
    north, west = int(key[1:3]), -int(key[4:])
    if (src.crs != CRS.from_epsg(4269) or src.dtypes != ("float32",)
            or src.shape != (10812, 10812) or src.nodata != -999999.
            or src.scales != (1.,) or src.offsets != (0.,) or t.b or t.d
            or max(abs(t.a - 1/10800), abs(t.e + 1/10800)) > 1e-11
            or max(abs(t.c + 6*t.a-west), abs(t.f + 6*t.e-north)) > 1e-7):
        raise ValueError(f"Elevations are not on the expected 1/3 arc-second grid for {key}")


@contextmanager
def elevation(base):
    receipts = base/"structure"/"elevation-sources.json"
    sources = json.loads(receipts.read_bytes())
    if set(sources) != set(DEM_KEYS):
        raise ValueError("Incomplete USGS elevation coverage")
    with ExitStack() as stack:
        tiles = {}
        for key in DEM_KEYS:
            if verify(base, key) != sources[key]:
                raise ValueError(f"Elevation receipt differs for {key}")
            src = stack.enter_context(rasterio.open(path_of(base, key)))
            check_tile(key, src)
            tiles[key] = src
        yield tiles, digest(receipts)


def interpolate(src, lon, lat):
    """Bilinear interpolation at pixel centers, with all four neighbors required."""
    t = src.transform
    x, y = (lon-t.c)/t.a-.5, (lat-t.f)/t.e-.5
    i, j = np.floor(x).astype(np.int64), np.floor(y).astype(np.int64)
    if (not (0 <= i.min() <= i.max() < src.width-1 and 0 <= j.min() <= j.max() < src.height-1)
            or t.b or t.d):
        raise ValueError("Outside source grid or rotated axes")
    a, b = int(i.min()), int(j.min())
    win = Window(a, b, int(i.max())-a+2, int(j.max())-b+2)
    block = src.read(1, window=win, masked=True).astype(float).filled(np.nan)
    fx, fy = x-i, y-j
    i -= a
    j -= b
    top = block[j, i]*(1-fx) + block[j, i+1]*fx
    bottom = block[j+1, i]*(1-fx) + block[j+1, i+1]*fx
    return top*(1-fy) + bottom*fy


def reference(tiles, tr, win, cells):
    xy = centers(cells, win["width"])
    lon, lat = tr.transform(win["left"]+xy[:, 0], win["top"]-xy[:, 1], errcheck=True)
    out = np.full(len(cells), np.nan, "<f4")
    touched = []
    covered = np.zeros(len(cells), dtype=np.int8)
    for key, src in tiles.items():
        north, west = int(key[1:3]), -int(key[4:])
        ok = (west <= lon) & (lon < west+1) & (north-1 <= lat) & (lat < north)
        if np.any(ok):
            touched.append(key)
            covered[ok] += 1
            out[ok] = interpolate(src, lon[ok], lat[ok])
    if not np.all(covered == 1):
        raise ValueError("A center has an ambiguous or absent reference tile")
    return out, touched


def discrepancy(errors):
    z = errors[np.isfinite(errors)].astype(float)
    absolute = np.abs(z)
    return dict(count=len(z), mean_m=float(z.mean()) if len(z) else None,
                mae_m=float(absolute.mean()) if len(z) else None,
                rmse_m=float(np.sqrt(np.mean(z*z))) if len(z) else None,
                p95_abs_m=float(np.quantile(absolute, .95)) if len(z) else None,
                max_abs_m=float(absolute.max()) if len(z) else None,
                beyond_1m=int((absolute > 1.).sum()), beyond_5m=int((absolute > 5.).sum()))


def layers(a, dem):
    z, dx, dy, bins, radius = a["surface"].T
    p95, first = a["p95"], a["first"]
    if (not np.array_equal(np.isfinite(p95), (first > 0) & np.isfinite(z))
            or not np.all((a["over2"] <= first) & (a["over5"] <= a["over2"]) & (a["over5"] >= 0))
            or not np.all(np.isfinite(a["surface"]) == np.isfinite(z[:, None]))
            or np.any(bins[np.isfinite(bins)] <= 0) or np.any(np.isinf(dem))):
        raise ValueError("Inconsistent support for terrain or first returns")
    denom = np.where(np.isfinite(p95), first.astype(float), np.nan)
    return dict(zip(BANDS, (z, np.hypot(dx, dy)*100, bins, radius, first, p95,
                            100*a["over2"]/denom, 100*a["over5"]/denom,
                            dem, z-dem, a["core"]), strict=True))


def geotiff(cell, values, win, grid, tags):
    """Lossless 3 m grid including true zeroes and a separate nodata code."""
    rows, cols = divmod(cell, win["width"])
    if (not len(cell) or not ordered(cell) or cell[0] < 0
            or cell[-1] >= win["width"]*win["height"] or tuple(values) != BANDS):
        raise ValueError("Invalid fine grid")
    top, left = int(rows.min()), int(cols.min())
    rows, cols = rows-top, cols-left
    h, w = int(rows.max())+1, int(cols.max())+1
    aff = from_origin(win["left"]+3*left, win["top"]-3*top, 3., 3.)
    crs = CRS.from_wkt(grid["crs"])
    with MemoryFile() as f:
        with f.open(driver="GTiff", crs=crs, width=w, height=h, count=len(values),
                    dtype="float32", transform=aff, tiled=True, blockxsize=128, blockysize=128,
                    compress="deflate", predictor=3, interleave="band", nodata=NODATA) as out:
            out.update_tags(**tags)
            for i, (key, v) in enumerate(values.items(), 1):
                if np.any(v == NODATA) or np.any(np.isinf(v)) or len(v) != len(cell):
                    raise ValueError(f"Invalid {key} grid")
                matrix = np.full((h, w), NODATA, "<f4")
                matrix[rows, cols] = np.where(np.isfinite(v), v, NODATA)
                out.write(matrix, i)
                out.set_band_description(i, key)
        data = f.read()
    with MemoryFile(data) as f, f.open() as src:
        if (src.transform != aff or src.crs != crs or src.descriptions != BANDS
                or src.nodata != NODATA or not tags.items() <= src.tags().items()):
            raise ValueError("GeoTIFF registration changed")
        for i, v in enumerate(values.values(), 1):
            band = src.read(i, masked=True)
            if (band.count() != np.isfinite(v).sum()
                    or not np.array_equal(band[rows, cols].filled(np.nan), v.astype("<f4"), equal_nan=True)):
                raise ValueError("GeoTIFF values or masks changed")
    return data


def coarse_grid(cell, win, cols, registered, values):
    """Keep 30 m positions with an included center or any sampled subcell.

    An included 3 m center can fall in a 30 m pixel whose center is outside.
    That pixel is in the crosswalk only, never a treatment observation.
    """
    row, col = divmod(cell.astype(np.int64), win["width"])
    addresses = (win["row"]+row//10)*cols + win["col"]+col//10
    ids = np.union1d(registered, addresses)
    groups = np.searchsorted(ids, addresses)
    n = len(ids)

    def count(ok):
        return np.bincount(groups[ok], minlength=n).astype("<i4")

    inside = count(np.ones(len(cell), bool))
    if inside.sum() != len(cell) or np.any(inside > 100) or not ordered(registered):
        raise ValueError("Inconsistent 30 m pixel membership")
    fields = dict(cell=ids, registered=contains(registered, ids), centers=inside,
                  core=count(values["interior_15m"]), terrain=count(np.isfinite(values["ground_m"])),
                  supported=count(np.isfinite(values["first_p95_m"])))
    for name in ("ground_m", "slope_pct", "first_p95_m", "first_over2_pct", "first_over5_pct"):
        val = values[name]
        ok = np.isfinite(val)
        numer = np.bincount(groups[ok], weights=val[ok], minlength=n)
        denom = count(ok)
        avg = np.full(n, np.nan)
        np.divide(numer, denom, out=avg, where=denom > 0)
        fields["mean_"+name] = avg.astype("<f4")
    return fields


def compare(base, keys, *, ready=False, replay=False):
    root = base/"structure"
    check(base/TABLE, HASHES[TABLE])
    check(root/"footprints-first.json", FOOTPRINT_HASH)
    projects = json.loads((root/"footprints-first.json").read_bytes())["projects"]
    history, grid = inventory(base)
    tr = Transformer.from_crs(grid["crs"], 4269, always_xy=True)
    targets = [(root/"terrain", ".npz"), (root/"geotiff", ".tif")]
    keys = prepare_outputs(history, keys, targets, ready=ready, replay=replay)
    with elevation(base) as (tiles, receipt):
        for k in keys:
            src = root/"surfaces"/(k+".npz")
            if ready and not src.exists():
                continue
            dst, tif = root/"terrain"/(k+".npz"), root/"geotiff"/(k+".tif")
            if not replay and dst.exists() and tif.exists():
                continue
            m, a = read(src)
            survey = projects[str(m["target"]["fid"])]
            if m["grid_sha256"] != GRID_PIN or survey["vertical"] != "5703":
                raise ValueError("Unexpected grid or vertical datum")
            win = m["window"]
            dem, used = reference(tiles, tr, win, a["cell"])
            values = layers(a, dem)
            stats = discrepancy(values["ground_minus_usgs_m"])
            ref = np.asarray(history[k], dtype=np.int64)[:, 0]
            coarse = coarse_grid(a["cell"], win, grid["width"], ref, values)
            tags = dict(activity_cn=k, survey=m["target"]["name"], captured_start=survey["start"],
                        captured_end=survey["end"], source_sha256=digest(src), vertical="NAVD88 m",
                        comparison_sha256=receipt, algorithm=m["algorithm"])
            raw = geotiff(a["cell"], values, win, grid, tags)
            meta = dict(id=k, sources=tags, geotiff_sha256=sha(raw), tiles=used, difference=stats)
            data = compress(meta=np.frombuffer(pack(meta), dtype=np.uint8), dem=dem, **coarse)
            write(tif, raw, replay=replay)
            write(dst, data, replay=replay)
            print(k, "paired", stats["count"], "mae", stats["mae_m"], "p95", stats["p95_abs_m"],
                  "coarse", len(ref), len(coarse["cell"]), "sha256", sha(data), sha(raw), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("--ids", nargs="+")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--ready", action="store_true")
    mode.add_argument("--replay", action="store_true", help="Compare all requested terrain files without writing")
    args = parser.parse_args()
    compare(args.base, args.ids, ready=args.ready, replay=args.replay)
