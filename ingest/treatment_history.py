"""Sample every LCMS annual classification at fixed native 30 m locations.

A single field location has a single row in the archive, even when several
operations or comparison zones include it. Keep the source bytes for 0,
non-processing (16) and no data (255). Only classes 1..15 are observations.
"""
import argparse
from contextlib import contextmanager
import io
import json
from pathlib import Path
import xml.etree.ElementTree as ET
import zipfile

import numpy as np
from pyproj import Transformer
from rasterio.io import MemoryFile
from rasterio.windows import Window
import shapely as sh

from atlas_capture import YEARS, digest, path_of, verify
from lidar_footprints import activities, check, HASHES, TABLE
from lidar_points import pack, sha
from lidar_surfaces import inventory, write
from treatment_overlap import GRID_PIN

CATEGORIES = (
    "", "Wind", "Hurricane", "Snow or Ice Transition", "Desiccation", "Inundation",
    "Prescribed Fire", "Wildfire", "Mechanical Land Transformation", "Tree Removal",
    "Defoliation", "Southern Pine Beetle", "Insect, Disease, or Drought Stress",
    "Other Loss", "Vegetation Successional Growth", "Stable", "Non-Processing Area Mask",
)
CORE_M = 15
INNER_M = 90
OUTER_M = 300
LOCATION_FILE = "locations.npz"
OBSERVATION_FILE = "change.npz"


def ordered(items):
    return len(items) < 2 or np.all(items[1:] > items[:-1])


def supported(values):
    return (values >= 1) & (values <= 15)


def positions(cell, grid):
    col = cell % grid["width"]
    row = cell // grid["width"]
    return grid["transform"][2]+30*col+15, grid["transform"][5]-30*row-15


def contains(values, keys):
    """Exact membership, including empty inputs and either out-of-range end."""
    if not len(values):
        return np.zeros(len(keys), dtype=bool)
    ix = np.minimum(np.searchsorted(values, keys), len(values)-1)
    return values[ix] == keys


def zones(geom, grid, ids, occupied):
    """Interior support and external annulus, measured center to polygon.

    Only exclude a comparison pixel when its center lies in *any* recorded
    footprint. A boundary pixel can still mix land uses. Interior cells use
    the same 15 m inward offset as the LiDAR analysis.
    """
    if geom.is_empty or not geom.is_valid or not ordered(ids):
        raise ValueError("Invalid polygon or unordered reference cells")
    t = grid["transform"]
    left, bottom, right, top = geom.bounds
    c0, r0 = np.floor([(left-t[2]-OUTER_M)/30, (t[5]-top-OUTER_M)/30]).astype(int)
    c1, r1 = np.ceil([(right-t[2]+OUTER_M)/30, (t[5]-bottom+OUTER_M)/30]).astype(int)
    if not (0 <= c0 < c1 <= grid["width"] and 0 <= r0 < r1 <= grid["height"]
            and (r1-r0)*(c1-c0) <= 25_000_000):
        raise ValueError("Invalid activity window")
    cells = (np.arange(r0, r1, dtype=np.int64)[:, None]*grid["width"] + np.arange(c0, c1)).ravel()
    x, y = positions(cells, grid)
    sh.prepare(geom)
    inside = sh.intersects_xy(geom, x, y)
    if not np.array_equal(cells[inside], ids):
        raise ValueError("Reprojected footprint and recorded cell keys differ")
    core = sh.intersects_xy(geom.buffer(-CORE_M), x[inside], y[inside])
    points = sh.points(x[~inside], y[~inside])
    near = sh.dwithin(geom, points, OUTER_M) & ~sh.dwithin(geom, points, INNER_M)
    candidates = cells[~inside][near]
    exclude = contains(occupied, candidates)
    return core, candidates[~exclude], int(exclude.sum())


def compress(**arrays):
    buf = io.BytesIO()
    np.savez_compressed(buf, **arrays)
    return buf.getvalue()


def offsets(rows):
    return np.cumsum([0] + [len(r) for r in rows], dtype="<i8")


def locations(base, history, grid):
    rows, shapes = activities(base)
    # Legacy identifiers such as AC1418524010602 are literal text.
    if rows.keys() != history.keys() or not all(k.isascii() and k.isalnum() for k in rows):
        raise ValueError("Roster mismatch")
    keys = sorted(rows)
    ids = [np.asarray(history[k], dtype="<i8")[:, 0] for k in keys]
    used = np.unique(np.concatenate(ids))
    core, ring, excluded = [], [], []
    tr = Transformer.from_crs(4326, grid["crs"], always_xy=True)
    for k, cells in zip(keys, ids):
        geom = sh.transform(shapes[k], tr.transform, interleaved=False)
        if not geom.is_valid:
            geom = sh.make_valid(geom, method="structure", keep_collapsed=False)
        interior, refs, dropped = zones(geom, grid, cells, used)
        core.append(interior)
        ring.append(refs)
        excluded.append(dropped)
    rings = np.concatenate(ring)
    cells = np.union1d(used, rings)
    if len(cells) >= 2**31 or np.any(contains(used, rings)):
        raise ValueError("Overflow or contamination of comparison pixels")
    ix = np.searchsorted(cells, np.concatenate(ids)).astype("<i4")
    ref = np.searchsorted(cells, rings).astype("<i4")
    meta = dict(grid=grid, prior=GRID_PIN, table=HASHES[TABLE], core_m=CORE_M,
                inner_excluded_m=INNER_M, outer_included_m=OUTER_M)
    data = compress(meta=np.frombuffer(pack(meta), dtype=np.uint8), keys=np.array(keys),
                    cells=cells, inside=ix, core=np.concatenate(core), offsets=offsets(ids),
                    ring=ref, ring_offsets=offsets(ring), excluded=np.array(excluded))
    print("locations", len(keys), "records", len(used), "distinct footprint",
          len(ix), "memberships", sum(map(np.count_nonzero, core)), "interior",
          len(cells)-len(used), "distinct outside", len(rings), "outside memberships",
          sum(excluded), "excluded", sum(len(r) == 0 for r in ring), "empty reference zones",
          "sha256", sha(data), flush=True)
    return data


@contextmanager
def open_raster(base, year, grid):
    path = path_of(base, year)
    tif = f"LCMS_CONUS_v2025-11_Change_{year}.tif"
    with zipfile.ZipFile(path) as z:
        aux = tif+".aux.xml"
        if (z.namelist().count(aux) != 1 or z.namelist().count(tif) != 1
                or z.getinfo(aux).file_size > 64_000 or z.getinfo(tif).file_size > 1_200_000_000):
            raise ValueError("Unexpected annual raster members")
        classes = ET.fromstring(z.read(aux)).findall("./PAMRasterBand/CategoryNames/Category")
        if tuple(entry.text or "" for entry in classes) != CATEGORIES:
            raise ValueError(f"Class labels changed in {year}")
        with MemoryFile(z.read(tif)) as memory, memory.open() as src:
            props = dict(width=src.width, height=src.height,
                         transform=list(src.transform), crs=src.crs.to_wkt())
            if (props != grid or src.count != 1 or src.dtypes != ("uint8",)
                    or src.nodata != 255 or src.offsets != (0.,) or src.scales != (1.,)):
                raise ValueError(f"Annual registration or data type changed in {year}")
            yield src


def windows(cells, grid, size=1024):
    """Group sorted locations by bounded reads, retaining the original order."""
    if (not len(cells) or not ordered(cells) or cells[0] < 0
            or cells[-1] >= grid["width"]*grid["height"] or size <= 0):
        raise ValueError("Invalid raster addresses")
    y, x = divmod(cells, grid["width"])
    block = (y//size)*((grid["width"]+size-1)//size) + x//size
    order = np.argsort(block, kind="stable")
    chunks = np.split(order, np.flatnonzero(np.diff(block[order]))+1)
    for indices in chunks:
        r, c = y[indices], x[indices]
        top, left = int(r.min()), int(c.min())
        window = Window(left, top, int(c.max())-left+1, int(r.max())-top+1)
        yield window, indices, r-top, c-left


def sample(src, chunks, n):
    out = np.full(n, 254, np.uint8)
    for window, indices, r, c in chunks:
        out[indices] = src.read(1, window=window)[r, c]
    if np.any((out > 16) & (out != 255)):
        raise ValueError("Unsupported source class or unfilled location")
    return out


def reconcile(values, loc, history):
    observed = values[loc["inside"], -3:]
    prior = np.concatenate([np.asarray(history[k])[:, 1:] for k in loc["keys"]])
    if not np.array_equal(np.where(supported(observed), observed, 0), prior):
        raise ValueError("Native location or annual class differs from the 2023–25 archive")
    print("reconciled", len(history)*3, "record-years", prior.size,
          "cell-year memberships", np.count_nonzero(prior == 9), "tree removal", flush=True)


def build(base, only_locations=False):
    root = base / "structure"
    check(base / TABLE, HASHES[TABLE])
    history, grid = inventory(base)
    data = locations(base, history, grid)
    write(root/LOCATION_FILE, data)
    if only_locations:
        return
    with np.load(io.BytesIO(data), allow_pickle=False) as archive:
        loc = dict(archive)
    source = root/"change-sources.json"
    references = json.loads(source.read_bytes())
    if sorted(map(int, references)) != list(YEARS):
        raise ValueError("Incomplete annual series")
    chunks = list(windows(loc["cells"], grid))
    values = np.empty((len(loc["cells"]), len(YEARS)), np.uint8)
    for i, year in enumerate(YEARS):
        if verify(base, year) != references[str(year)]:
            raise ValueError(f"Annual receipt changed for {year}")
        with open_raster(base, year, grid) as src:
            col = sample(src, chunks, len(values))
        values[:, i] = col
        print(year, int(supported(col).sum()), "observed", int((col == 9).sum()), "removal",
              "sha256", sha(col.tobytes()), flush=True)
    reconcile(values, loc, history)
    meta = dict(years=list(YEARS), classes=CATEGORIES, locations=sha(data), sources=digest(source))
    obs = compress(meta=np.frombuffer(pack(meta), dtype=np.uint8), values=values)
    write(root/OBSERVATION_FILE, obs)
    print(OBSERVATION_FILE, *values.shape, len(obs), "bytes sha256", sha(obs))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("--locations-only", action="store_true")
    args = parser.parse_args()
    build(args.base, args.locations_only)
