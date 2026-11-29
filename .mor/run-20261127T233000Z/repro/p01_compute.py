"""P01 compute micro-benchmark (run 20261127T233000Z). Order-of-magnitude only: numpy on a heavily loaded shared host
(MOR_CASE E008), standing in for a compiled Rust kernel. Stylized FVS-like distance-independent update and a
distance-dependent neighbour query. Run: python3 -I p01_compute.py
"""
import time
import numpy as np
from scipy.spatial import cKDTree

rng = np.random.default_rng(7)


def di_update(dbh, ht, cr, stand, n_stands, si, alive_rng):
    """One annual distance-independent individual-tree step (stylized; per-tree work ~ FVS-class models)."""
    ba_tree = 0.005454 * dbh ** 2  # ft^2 per tree (dbh inches)
    ba_stand = np.bincount(stand, weights=ba_tree, minlength=n_stands)
    # basal area in larger trees: sort by (stand, -dbh), cumulative sum within stand
    order = np.lexsort((-dbh, stand))
    cs = np.cumsum(ba_tree[order])
    first = np.searchsorted(stand[order], np.arange(n_stands))
    start = np.where(first > 0, cs[np.maximum(first - 1, 0)], 0.0)
    bal = np.empty_like(dbh)
    bal[order] = cs - start[stand[order]] - ba_tree[order]
    BA = ba_stand[stand]
    ddg = np.exp(-1.2 + 0.45 * np.log(dbh) + 0.9 * cr - 0.004 * BA - 0.01 * bal + 0.01 * si[stand])
    dbh = dbh + 0.1 * ddg
    ht = ht + 0.6 * np.exp(-0.02 * ht) * (si[stand] / 70.0)
    cr = np.clip(cr - 0.002 * (BA / 100.0) + 0.001, 0.1, 0.9)
    p_mort = 1.0 / (1.0 + np.exp(4.0 + 1.5 * dbh * cr - 0.02 * bal))
    alive = alive_rng.random(dbh.shape[0]) > p_mort
    return dbh, ht, cr, alive


def bench_di(n_trees, n_stands, years=3):
    stand = np.sort(rng.integers(0, n_stands, n_trees))
    dbh = rng.uniform(1.0, 14.0, n_trees)
    ht = rng.uniform(10.0, 90.0, n_trees)
    cr = rng.uniform(0.2, 0.6, n_trees)
    si = rng.uniform(55.0, 90.0, n_stands)
    t0 = time.perf_counter()
    for _ in range(years):
        dbh, ht, cr, alive = di_update(dbh, ht, cr, stand, n_stands, si, rng)
    dt = time.perf_counter() - t0
    return dt / (n_trees * years) * 1e9


def bench_dd(n_trees, k=12):
    # ~741 trees/ha (300 TPA) -> area such that density holds
    area_ha = n_trees / 741.0
    side = (area_ha * 1e4) ** 0.5
    xy = rng.uniform(0, side, (n_trees, 2))
    t0 = time.perf_counter()
    tree = cKDTree(xy)
    d, idx = tree.query(xy, k=k + 1, workers=1)
    dbh = rng.uniform(1.0, 14.0, n_trees)
    # Hegyi-type competition index
    ci = (dbh[idx[:, 1:]] / dbh[:, None] / np.maximum(d[:, 1:], 0.3)).sum(axis=1)
    dt = time.perf_counter() - t0
    return dt / n_trees * 1e9, float(ci.mean())


if __name__ == "__main__":
    for n, s in ((200_000, 2_000), (1_000_000, 10_000), (2_000_000, 20_000)):
        print(f"distance-independent: {n:>9,d} trees, {s:>6,d} stands -> {bench_di(n, s):7.1f} ns/tree-year")
    for n in (200_000, 1_000_000):
        ns, ci = bench_dd(n)
        print(f"distance-dependent neighbour CI (k=12, single thread): {n:>9,d} trees -> {ns:7.1f} ns/tree-year (+DI update)")
