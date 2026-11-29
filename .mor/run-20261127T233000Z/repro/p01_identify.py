"""P01: can ~25-40 years of annual stumpage data distinguish mean reversion from a random walk?
Dickey-Fuller regression with constant: d y_t = a + b y_{t-1} + e; reject unit root if t_b < -2.86 (5%, asymptotic
DF critical value with constant; small-sample values are more negative, so these power figures are optimistic).
Also reports the 90% interval of the implied half-life from the AR(1) estimate. Run: python3 -I p01_identify.py"""
import math
import numpy as np
rng = np.random.default_rng(11)
def sim(T, hl, sigma=0.15, burn=50):
    phi = 1.0 if hl is None else math.exp(-math.log(2) / hl)
    y = np.zeros(T + burn)
    e = rng.standard_normal(T + burn) * sigma
    for t in range(1, T + burn):
        y[t] = phi * y[t - 1] + e[t]
    return y[burn:]
def df(y):
    dy = np.diff(y); x = y[:-1]
    X = np.column_stack([np.ones_like(x), x])
    beta, *_ = np.linalg.lstsq(X, dy, rcond=None)
    res = dy - X @ beta
    s2 = res @ res / (len(dy) - 2)
    se = math.sqrt(s2 * np.linalg.inv(X.T @ X)[1, 1])
    return beta[1] / se, 1 + beta[1]
for T in (25, 40):
    for hl in (None, 10, 4, 2):
        ts, ph = zip(*(df(sim(T, hl)) for _ in range(4000)))
        ts = np.array(ts); ph = np.array(ph)
        hls = np.where((ph > 0) & (ph < 1), -math.log(2) / np.log(np.clip(ph, 1e-9, 1 - 1e-9)), np.inf)
        lo, md, hi = np.percentile(hls, [5, 50, 95])
        print(f"T={T} yrs, true half-life {'RW' if hl is None else hl:>3}: P(reject unit root) = {np.mean(ts < -2.86):.2f}; "
              f"estimated half-life 5/50/95% = {lo:.1f} / {md:.1f} / {'inf' if not np.isfinite(hi) else f'{hi:.1f}'} yrs")
