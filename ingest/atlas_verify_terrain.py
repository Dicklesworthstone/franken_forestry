"""Audit primary terrain against the original USGS tiles, the fitted planes and held bins.

Read only. This check uses a separate raster sampler, recovers the center
coordinates from the delivered TIFFs and pools the errors by reported slope.
It does not reclassify ground or claim an independent vertical datum.
"""
import argparse
from collections import Counter, defaultdict
from contextlib import ExitStack
import json
from pathlib import Path
import sys

import numpy as np
from pyproj import CRS, Transformer
import rasterio
from scipy.ndimage import map_coordinates

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_verify import (ELEVATION, FIELD, MEASUREMENTS, checked, count, equal, index, products, require, sha,
                          table)
from atlas_verify_sections import ALBERS
from atlas_verify_structure import GRID

STRATA = ("below_5", "5_to_below_15", "15_or_more", "unknown", "all")
TILES = frozenset("n31w093 n31w094 n32w093 n32w094 n32w095 n33w093 n33w094".split())
KIND = ("withheld_1m_bin", "usgs_at_3m_center")


def load_tiles(stack, root):
    catalog = checked(root/"elevation-sources.json", ELEVATION)
    require(catalog.keys() == TILES, "Wrong USGS tile set")
    result = {}
    for name, row in catalog.items():
        raw = root/"raw"/("USGS_13_"+name+".tif")
        require(raw.stat().st_size == row["bytes"] and row["url"].endswith("/"+name+"/"+raw.name)
                and sha(raw) == row["sha256"], "Different DEM "+name)
        ds = stack.enter_context(rasterio.open(raw))
        west, north = -int(name[4:]), int(name[1:3])
        # Overlap is six pixels on each side of the nominal degree.
        check = [ds.transform @ p for p in ((6, 6), (10806, 10806))]
        require(ds.count == 1 and ds.crs.to_epsg() == 4269 and ds.dtypes == ("float32",)
                and ds.shape == (10812, 10812) and ds.nodata == -999999
                and ds.transform.b == ds.transform.d == 0 and ds.scales == (1.,) and ds.offsets == (0.,)
                and np.allclose(check, [(west, north), (west+1, north-1)], rtol=0., atol=1e-7),
                "Unexpected DEM grid")
        result[west, north] = ds
    return result


def sample(ds, lon, lat):
    """Center-indexed linear interpolation. Any missing neighbor invalidates the result."""
    col, row = ~ds.transform @ (lon, lat)
    rc = np.stack((row, col)) - .5
    require(np.isfinite(rc).all(), "Nonfinite source position")
    top, left = np.floor(rc.min(axis=1)).astype(int)
    bottom, right = np.floor(rc.max(axis=1)).astype(int)+2
    require(0 <= left < right <= ds.width and 0 <= top < bottom <= ds.height, "Incomplete DEM halo")
    raw = ds.read(1, window=((top, bottom), (left, right)), masked=True)
    region = raw.astype("f8").filled(np.nan)
    local = rc - np.array([[top], [left]])
    return map_coordinates(region, local, order=1, prefilter=False, mode="constant", cval=np.nan)


def interpolate(tiles, lon, lat):
    # Assign the integer-degree ownership before reading any overlapping margins.
    ix, iy = np.floor(lon), np.floor(lat)+1
    values = np.empty(len(lon), "f8")
    coverage = Counter()
    for (west, north), tile in tiles.items():
        use = (ix == west) & (iy == north)
        if use.any():
            values[use] = sample(tile, lon[use], lat[use])
            coverage[f"n{north:02d}w{-west:03d}"] += int(use.sum())
    require(sum(coverage.values()) == len(lon), "Missing DEM tile for activity")
    return values, coverage


def compare_rounded(actual, estimate, label):
    """One float32 unit allows a last-bit difference between samplers. Count it."""
    require(actual.shape == estimate.shape and not np.isinf(actual).any() and not np.isinf(estimate).any()
            and np.array_equal(np.isnan(actual), np.isnan(estimate)), "Changed mask in "+label)
    valid = np.isfinite(estimate)
    oracle = estimate[valid].astype("f4")
    observed = actual[valid]
    require(np.all((observed >= np.nextafter(oracle, -np.float32(np.inf))) &
                   (observed <= np.nextafter(oracle, np.float32(np.inf)))), "Different rounded values in "+label)
    return int((observed != oracle).sum())


def test_positions(cell, width, validation):
    """Only the middle four fine cells of a 30 m square contain 1 m test bins."""
    require(np.all(np.diff(cell) > 0), "Unordered fine grid")
    positions = np.searchsorted(cell, validation)
    require((positions < len(cell)).all() and np.array_equal(cell[positions], validation),
            "Residual outside footprint")
    x, y = validation % width % 10, validation // width % 10
    require(np.isin(x, (4, 5)).all() and np.isin(y, (4, 5)).all()
            and np.all(np.bincount(positions) <= 9), "Wrong location or repeated held bin")
    return positions


def band_check(src, data, window, transform, tiles):
    h, w = window["height"], window["width"]
    t = src.transform
    require(src.descriptions == GRID and src.nodata == -9999 and src.dtypes == ("float32",)*11
            and (t.a, t.b, t.d, t.e) == (3, 0, 0, -3) and CRS(src.crs).equals(CRS(ALBERS), ignore_axis_order=True),
            "Different survey projection or bands")
    row0, col0 = (window["top"]-t.f)/3, (t.c-window["left"])/3
    require(row0.is_integer() and col0.is_integer() and 0 <= row0 <= h-src.height and 0 <= col0 <= w-src.width,
            "Different survey registration")
    cell = data["cell"]
    mask = src.read(11, masked=True)
    ij = np.nonzero(~np.ma.getmaskarray(mask))
    require(np.array_equal((ij[0]+int(row0))*w+ij[1]+int(col0), cell)
            and np.array_equal(mask[ij].data, data["core"]), "Missing, displaced or stale center")
    east, north = t @ (ij[1]+.5, ij[0]+.5)
    longitude, latitude = transform.transform(east, north, errcheck=True)
    dem, coverage = interpolate(tiles, longitude, latitude)
    z, dx, dy, neighbors, radius = data["surface"].T
    valid = np.isfinite(z)
    require(np.isfinite(data["surface"]).all(axis=1).sum() == valid.sum()
            and np.isnan(data["surface"][~valid]).all()
            and np.all((neighbors[valid] >= 6) & (neighbors[valid] <= 48) & (neighbors[valid] % 1 == 0))
            and np.all((radius[valid] > 0) & (radius[valid] <= 10)), "Invalid plane support")
    first, p95 = data["first"], data["p95"]
    require(np.array_equal(np.isfinite(p95), (first > 0) & valid), "First-return support differs")
    ratios = np.full((2, len(first)), np.nan)
    np.divide(np.stack((data["over2"], data["over5"])).astype("f8")*100., first,
              out=ratios, where=np.isfinite(p95))
    slopes = 100*np.sqrt(dx.astype("f8")**2 + dy.astype("f8")**2)
    raw = [z, slopes, neighbors, radius, first, p95, *ratios, dem]
    counts = Counter(centers=len(cell), terrain=int(valid.sum()), fewer_than_48=int((neighbors < 48).sum()),
                     farther_than_8m=int((radius > 8).sum()), both=int(np.isfinite(p95).sum()),
                     neither=int((~valid & (first == 0)).sum()), ground_only=int((valid & (first == 0)).sum()),
                     first_only=int((~valid & (first > 0)).sum()))
    for i, expected in enumerate(raw, 1):
        layer = src.read(i, masked=True)
        a = layer[ij].filled(np.nan)
        require(layer.count() == np.isfinite(a).sum(), "Data outside survey footprint")
        if i in (2, 9):
            counts[GRID[i-1]+"_last_bit"] += compare_rounded(a, expected, GRID[i-1])
            if i == 2:
                reported_slopes = a
            else:
                reported_dem = a
        else:
            require(np.array_equal(a, expected.astype("f4"), equal_nan=True), "Changed "+GRID[i-1])
    residual = src.read(10, masked=True)
    require(residual.count() == np.isfinite(z-reported_dem).sum() and
            np.array_equal(residual[ij].filled(np.nan), z-reported_dem, equal_nan=True), "Wrong DEM residual")
    return reported_slopes, z-reported_dem, coverage, counts


def summarize(errors):
    v = errors[np.isfinite(errors)].astype("f8")
    values = dict(candidates=len(errors), count=len(v), beyond_1m=0, beyond_5m=0)
    if not v.size:
        return dict(values, mean_m=None, mae_m=None, rmse_m=None, p95_abs_m=None, max_abs_m=None)
    values["mean_m"] = float(v.sum()/v.size)
    values["rmse_m"] = float(np.sqrt(v.dot(v)/v.size))
    np.abs(v, out=v)
    values.update(mae_m=float(v.sum()/v.size), max_abs_m=float(v.max()),
                  beyond_1m=int((v > 1).sum()), beyond_5m=int((v > 5).sum()))
    k, r = divmod(95*(len(v)-1), 100)
    j = k+int(r > 0)
    v.partition((k, j))
    values["p95_abs_m"] = float((v[k]*(100-r)+v[j]*r)/100)
    return values


def verify_quality(groups, rows):
    bins = {}
    for row in rows:
        k = (row["comparison"], row["survey"], row["terrain_slope_pct"])
        require(k not in bins, "Repeated quality row")
        bins[k] = row
    for kind in KIND:
        units = {unit for typ, unit in groups if typ == kind}
        for unit in sorted(units | {"all"}):
            chunks = [a for u in sorted(units) if unit in ("all", u) for a in groups[kind, u]]
            residuals, strata = (np.concatenate(v) for v in zip(*chunks, strict=True))
            for i, label in enumerate(STRATA):
                key = (kind, unit, label)
                row = bins.pop(key, None)
                require(row is not None, "Missing quality row")
                findings = summarize(residuals if label == "all" else residuals[strata == i])
                for field, v in findings.items():
                    if type(v) is int or v is None:
                        equal(row, **{field: v})
                    else:
                        require(abs(float(row[field])-v) <= 5.001e-9, f"Wrong {field} for {key}")
                if unit == "all":
                    print(kind, label, findings["count"], "/", findings["candidates"],
                          "MAE m", findings["mae_m"], "95th abs m", findings["p95_abs_m"], flush=True)
    require(not bins, "Unaccounted quality strata")


def activity(root, key, row, tiles, tr, groups):
    path = root/"surfaces"/(key+".npz")
    tif = root/"geotiff"/(key+".tif")
    require(sha(path) == row["surfaces_sha256"] and sha(tif) == row["geotiff_sha256"], "Different files at "+key)
    with np.load(path, allow_pickle=False) as data, rasterio.open(tif) as src:
        m = json.loads(data["meta"].tobytes())
        require(m["id"] == key and m["target"]["name"] == row["survey"], "Different work unit")
        equal(src.tags(), activity_cn=key, comparison_sha256=ELEVATION, source_sha256=row["surfaces_sha256"])
        slope, errors, touched, counts = band_check(src, data, m["window"], tr, tiles)
        require(counts["centers"] == count(row, "centers") and counts["terrain"] == count(row, "terrain")
                and counts["both"] == count(row, "supported") and counts["centers"] ==
                sum(counts[k] for k in ("both", "first_only", "ground_only", "neither"))
                and np.isfinite(errors).sum() == count(row, "dem_count"), "Wrong center or terrain count")
        held = data["error"]
        pos = test_positions(data["cell"], m["window"]["width"], data["validation_cell"])
        require(len(held) == len(pos) == count(row, "validation_bins") and not np.isinf(held).any()
                and np.isfinite(held).sum() == count(row, "predicted_bins"), "Missing residuals")
        counts.update(held_bins=len(held), predicted=int(np.isfinite(held).sum()))
        category = np.searchsorted(np.array([5., 15., np.inf]), slope, side="right").astype("u1")
        groups[KIND[0], row["survey"]].append((held, category[pos]))
        groups[KIND[1], row["survey"]].append((errors, category))
        return touched, counts


def verify(base, *, ids=None):
    root = base/"structure"
    release = checked(root/"field/measurements.json", MEASUREMENTS)
    require(release["elevation"] == ELEVATION, "Different DEM receipts")
    products(root/"field", release, FIELD)
    records = index(root/"field/structure.csv")
    keys = sorted(records if ids is None else ids)
    require(len(records) == 1357 and keys and len(keys) == len(set(keys)) and set(keys) <= records.keys(),
            "Unknown or duplicate activity")
    groups, total, coverage = defaultdict(list), Counter(), Counter()
    tr = Transformer.from_crs(ALBERS, 4269, always_xy=True)
    with ExitStack() as stack:
        tiles = load_tiles(stack, root)
        for n, key in enumerate(keys, 1):
            counts, metrics = activity(root, key, records[key], tiles, tr, groups)
            total.update(metrics)
            coverage.update(counts)
            if n % 100 == 0 or n == len(keys):
                print("Checked", n, "of", len(keys), key, "centers", total["centers"], flush=True)
    print("DEM center memberships", dict(sorted(coverage.items())))
    print("Primary terrain", dict(sorted(total.items())))
    if ids is None:
        require(coverage.keys() == TILES and sum(coverage.values()) == total["centers"], "Missing tile coverage")
        quality = list(table(root/"field/quality.csv"))
        verify_quality(groups, quality)
        print("Matched", len(quality), "slope and survey summaries", MEASUREMENTS)
    else:
        print("Subset only, no pooled quality check")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--ids", nargs="+")
    verify(**vars(cli.parse_args()))
