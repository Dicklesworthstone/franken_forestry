"""Spatially balanced samples of measured 3DEP returns for offline transects.

The archive retains full-population histograms, actual return identifiers
within each ordered clip and centimeter coordinates in the local grid.
It does not infer tree stems, density, or an understory census.
"""
import json

import numpy as np

from lidar_terrain import RETURN_CLASSES, PIXEL

LIMIT = 120_000
EDGES = (2., 5., 10., 15., 20., 25., 30., 40., 60.)
METHOD = "ordered-3m-midpoints-1"


def rank_indices(group, limit=LIMIT):
    """One midpoint per equal-mass interval of the ordered population.

    The group index is a 3 m cell in row-major order. Within a cell keep
    the original clip order. When the population fits, keep every return.
    """
    if (group.ndim != 1 or group.dtype.kind not in "iu" or type(limit) is not int
            or not 1 <= limit <= LIMIT or len(group) > np.iinfo(np.int32).max):
        raise ValueError("Invalid point sampling request")
    n = len(group)
    if not n:
        return np.empty(0, dtype=np.int32)
    keep = min(n, limit)
    positions = ((2*np.arange(keep, dtype=np.int64)+1)*n)//(2*keep)
    return np.argsort(group, kind="stable")[positions].astype("<i4")


def heights(z):
    """First bin below −1, second −1 through 2, then right-closed bins."""
    if not np.isfinite(z).all():
        raise ValueError("Unknown normalized height")
    return np.where(z < -1, 0, 1+np.searchsorted(EDGES, z, side="left"))


def profile(points, i, address, x, y, centers, surface, first, over2, over5):
    """Use the original double precision local fit before raster rounding.

    i holds indices of in-footprint screened returns in classes 1–5.
    address maps those observations into the compact 3 m support array.
    All statistics are calculated before sampling and display rounding.
    """
    if (len(i) != len(address) or len(points) > np.iinfo(np.int32).max
            or np.any(address < 0) or np.any(address >= len(surface))
            or np.any(i < 0) or np.any(i >= len(points)) or np.any(i[1:] <= i[:-1])):
        raise ValueError("Unordered or out-of-range clip")
    ground = np.isfinite(surface[address, 0])
    skipped = len(i)-int(ground.sum())
    i, cells = i[ground], address[ground]
    h = points["z"][i]/100.
    h -= surface[cells, 0]
    h -= (x[i]-centers[cells, 0])*surface[cells, 1]
    h -= (y[i]-centers[cells, 1])*surface[cells, 2]
    initial = points["ret"][i] == 1
    expected = (np.where(np.isfinite(surface[:, 0]), first, 0), over2, over5)
    for retained, target in zip((initial, initial & (h > 2), initial & (h > 5)), expected, strict=True):
        if not np.array_equal(np.bincount(cells[retained], minlength=len(first)), target):
            raise ValueError("First-return counts differ from the 3 m layers")
    cls = points["cls"][i]
    if not np.isin(cls, RETURN_CLASSES).all():
        raise ValueError("Unexpected return class")
    bands = heights(h)
    n = len(EDGES)+2
    by_class = np.bincount(cls*n+bands, minlength=6*n).reshape(6, n)[1:]
    by_first = np.bincount(bands[initial], minlength=n)
    take = rank_indices(cells)
    chosen = i[take]
    if np.any(np.abs(h[take]) > 2_000_000):
        raise ValueError("Height exceeds encodable range")
    # Store centimeter-bin origins to keep points on the correct side of
    # the projected cell edge. The viewer plots their bin centers.
    xx, yy = np.floor(100*x[chosen]), np.floor(100*y[chosen])
    if (not np.isfinite(xx).all() or not np.isfinite(yy).all() or np.any(xx < 0) or np.any(yy < 0)
            or np.any(xx > np.iinfo(np.int32).max) or np.any(yy > np.iinfo(np.int32).max)):
        raise ValueError("Invalid coordinate in section sample")
    expected_xy = centers[cells[take]]//PIXEL
    if not np.array_equal(np.column_stack([xx, yy])//(PIXEL*100), expected_xy):
        raise ValueError("Display rounding changed a cell")
    summary = dict(method=METHOD, eligible=len(i), without_ground=skipped,
                   sampled=len(take), covered_cells=len(np.unique(cells[take])),
                   occupied_cells=int(np.count_nonzero(np.bincount(cells))),
                   classes=list(RETURN_CLASSES), upper_after_low_m=list(EDGES),
                   by_class=by_class.tolist(), first=by_first.tolist())
    return dict(profile=np.frombuffer(json.dumps(summary, sort_keys=True, separators=(",", ":")).encode(),
                                      dtype=np.uint8),
                ordinal=chosen.astype("<i4"), x_cm=xx.astype("<i4"), y_cm=yy.astype("<i4"),
                z_cm=points["z"][chosen], height_mm=np.rint(h[take]*1000.).astype("<i4"),
                cls=cls[take], ret=points["ret"][chosen], nret=points["nret"][chosen],
                strip=points["strip"][chosen])


def read_section(path, surface_hash, clip_hash):
    with np.load(path, allow_pickle=False) as data:
        m = json.loads(data["meta"].tobytes())
        p = json.loads(data["profile"].tobytes())
        values = {key: data[key] for key in data.files if key not in {"meta", "profile"}}
    n = p["sampled"]
    expected = dict(ordinal="<i4", x_cm="<i4", y_cm="<i4", z_cm="<i4", height_mm="<i4",
                    cls="u1", ret="u1", nret="u1", strip="<u2")
    histograms = [p["first"], *p["by_class"]]
    if (m["surface_sha256"] != surface_hash or m["clip_sha256"] != clip_hash
            or m["id"] != path.stem or p["method"] != METHOD
            or tuple(p["classes"]) != RETURN_CLASSES or len(histograms) != 6
            or any(len(counts) != len(EDGES)+2 or any(type(v) is not int or v < 0 for v in counts)
                   for counts in histograms)
            or any(first > sum(total) for first, *total in zip(*histograms, strict=True))
            or n != min(LIMIT, p["eligible"]) or sum(map(sum, p["by_class"])) != p["eligible"]
            or not 0 <= p["covered_cells"] <= min(n, p["occupied_cells"])
            or not 0 <= p["occupied_cells"] <= p["eligible"] or p["without_ground"] < 0
            or tuple(p["upper_after_low_m"]) != EDGES or values.keys() != expected.keys()
            or any(values[k].shape != (n,) or values[k].dtype != np.dtype(t)
                   for k, t in expected.items())
            or len(np.unique(values["ordinal"])) != n
            or any(np.any(values[k] < 0) for k in ("x_cm", "y_cm", "ordinal"))
            or np.any(values["ret"] == 0) or np.any(values["nret"] < values["ret"])
            or not np.isin(values["cls"], RETURN_CLASSES).all()):
        raise ValueError("Changed sample or surface binding")
    return p, values
