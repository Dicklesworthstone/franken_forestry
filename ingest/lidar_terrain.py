"""Ground-normalized LiDAR on a 3 m subdivision of the native LCMS grid.

No vegetation labels are inferred. Canopy measures are proxies from first
returns. Ground is class 2 and the withheld-patch check tests interpolation,
not external accuracy. All arrays use local easting and *southward* metres.
"""
import numpy as np
from scipy.spatial import cKDTree

PIXEL = 3
RADIUS = 10.
NEIGHBORS = 48
MIN_GROUND = 6
HOLD_FROM = 12
HOLD_TO = 18
# Class 1 includes unclassified objects. Classes 7 and 18 are noise.
RETURN_CLASSES = (1, 2, 3, 4, 5)


def ground_bins(x, y, z, width):
    """Average within occupied 1 m cells so a dense strip cannot dominate."""
    if not len(x):
        return np.empty((0, 3))
    if (np.any(x < 0) or np.any(y < 0) or np.any(x >= width)
            or not all(np.isfinite(v).all() for v in (x, y, z))):
        raise ValueError("Invalid ground support")
    bins = y.astype(np.int64)*width + x.astype(np.int64)
    if bins.max() > 12_000_000:  # only occupied cells on multipart footprints
        _, bins = np.unique(bins, return_inverse=True)
    n = np.bincount(bins)
    used = n > 0
    return np.column_stack([np.bincount(bins, weights=v)[used]/n[used] for v in (x, y, z)])


def weighted_plane(x, y, z, weights):
    """Centered two-variable regression in a local coordinate system."""
    total = weights.sum(axis=1)
    def mean(a):
        return (weights*a).sum(axis=1) / np.maximum(total, 1e-20)
    mx, my, mz = map(mean, (x, y, z))
    u, v, w = x-mx[:, None], y-my[:, None], z-mz[:, None]
    a, b, c, d, e = map(mean, (u*u, u*v, v*v, u*w, v*w))
    det = a*c - b*b
    # A line of returns cannot identify the cross-track slope.
    good = (det > 1.e-5 * (a+c)**2) & (det > 1.e-9)
    den = np.where(good, det, 1.)
    dx, dy = (c*d - b*e)/den, (a*e - b*d)/den
    intercept = mz - dx*mx - dy*my
    return intercept, dx, dy, good


def brackets(x, y, used):
    """A gap of a half-turn leaves the target on or beyond the hull."""
    phi = np.sort(np.where(used, np.arctan2(y, x), np.inf), axis=1)
    n = used.sum(axis=1)
    start = phi[:, 0]
    last = phi[np.arange(len(phi)), np.maximum(n-1, 0)]
    paired = np.isfinite(phi[:, 1:])
    diff = np.zeros_like(phi[:, 1:])
    np.subtract(phi[:, 1:], phi[:, :-1], where=paired, out=diff)
    width = np.zeros_like(start)
    np.subtract(last, start, where=n > 0, out=width)
    return (n >= MIN_GROUND) & (width > np.pi) & (diff.max(axis=1) < np.pi)


def estimate(bins, centers):
    """Return elevation, gradients, ground support count and furthest radius.

    The first fit uses a 3 m distance scale. Refit after suppressing large
    residuals relative to the local median, with a 20 cm floor. Do not fill
    holes from a long extrapolation or the wrong side of a road cut.
    """
    out = np.full((len(centers), 5), np.nan)
    if len(bins) < MIN_GROUND or not len(centers):
        return out
    tree = cKDTree(bins[:, :2])
    for i in range(0, len(centers), 4096):
        xy = centers[i:i+4096]
        dist, idx = tree.query(xy, k=NEIGHBORS, distance_upper_bound=RADIUS)
        use = idx < len(bins)
        which = np.nonzero(use.sum(axis=1) >= MIN_GROUND)[0]
        if not len(which):
            continue
        dist, idx, use = dist[which], idx[which], use[which]
        near = bins[np.where(use, idx, 0)]
        x, y = (near[:, :, :2]-xy[which, None, :]).transpose(2, 0, 1)
        z = near[:, :, 2]
        weights = 1. / (1. + (dist / 3.)**2)
        a, dx, dy, first = weighted_plane(x, y, z, weights)
        error = np.where(use, z - a[:, None] - x*dx[:, None] - y*dy[:, None], np.nan)
        centered = np.abs(error - np.nanmedian(error, axis=1)[:, None])
        keep = use & (centered <= np.maximum(.20, 4.5*np.nanmedian(centered, axis=1))[:, None])
        a, dx, dy, second = weighted_plane(x, y, z, weights*keep)
        ok = first & second & brackets(x, y, keep)
        radius = np.where(keep, dist, 0.).max(axis=1)
        out[i+which[ok]] = np.column_stack([a, dx, dy, keep.sum(axis=1), radius])[ok]
    return out


def held_out(bins):
    """Remove an entire 6 x 6 m center patch per 30 x 30 m LCMS cell."""
    local = bins[:, :2] % 30
    return ((local >= HOLD_FROM) & (local < HOLD_TO)).all(axis=1)


def evaluate(points, surfaces, centers, indices):
    """Evaluate each fitted plane at the original observation location."""
    z = surfaces[indices, 0].copy()
    for axis in range(2):
        delta = points[:, axis] - centers[indices, axis]
        z += delta * surfaces[indices, 1 + axis]
    return z


def holdout_errors(bins, inside, width):
    """Predict withheld ground bins with the same center fits as canopy."""
    skip = held_out(bins)
    ids = (bins[:, 1]//PIXEL).astype(np.int64)*width + (bins[:, 0]//PIXEL).astype(np.int64)
    test = skip & inside[ids]
    cells, idx = np.unique(ids[test], return_inverse=True)
    xy = PIXEL * (np.column_stack([cells % width, cells // width]) + .5)
    fits = estimate(bins[~skip], xy)
    return cells, idx, evaluate(bins[test], fits, xy, idx) - bins[test, 2]


def support_mask(points):
    """Synthetic, withheld and overlap flags use bits 0, 2 and 3."""
    flags = points["flags"]
    if np.any(flags & 0xf0):
        raise ValueError("Unknown classification flags")
    valid = ((flags & 5) == 0) & (points["ret"] > 0) & (points["ret"] <= points["nret"])
    return valid & ((flags & 8) == 0)


def cell_quantile(ids, values, fraction, size):
    """Empirical nearest rank for each supported cell. Unmeasured stays NaN."""
    answer = np.full(size, np.nan)
    if not len(ids):
        return answer
    order = np.lexsort((values, ids))
    counts = np.bincount(ids, minlength=size)
    ends = counts.cumsum()
    ranks = ends - counts + np.ceil(counts*fraction).astype(np.int64) - 1
    used = counts != 0
    answer[used] = values[order[ranks[used]]]
    return answer


def error_summary(err):
    """Residuals are predicted minus measured ground, in metres."""
    finite = err[np.isfinite(err)]
    def metric(f):
        return float(f(finite)) if finite.size else None
    return dict(validation_bins=len(err), predicted_bins=len(finite), bias_m=metric(np.mean),
                mae_m=metric(lambda e: np.mean(np.abs(e))),
                rmse_m=metric(lambda e: np.sqrt(np.mean(e**2))),
                p95_absolute_m=metric(lambda e: np.percentile(np.abs(e), 95)))
