"""GATE-FCST-03: independent check of the registered capped block bet (R3 P2 integration).

Run: python3 -I planning/repro/fcst03_registered_bet_check.py [reps]   (standard library only; default 4000)

Written apart from the review's fcst03_block_power.py. The bet is fs-eproc's BettingEProcess as read from
frankensim/crates/fs-eproc/src/lib.rs (next_lambda, observe): one pseudo-observation at m in the plug-in mean and
second moment, variance floor 1e-4, lambda = clamp((mu - m)/var, 0, 0.5/max(m, 1 - m)), log-wealth += ln(1 +
lambda (x - m)). Race input x = (dbar/s + 1)/2 for a block mean dbar of paired differences d = S(B) - S(F) in
SD[d] units; |d| > s is refused by PairwiseRace (231 in the plan), so a run that meets one stalls.
A. n80 (resolutions) at delta = 0.2, threshold 1/alpha_1 = 40, for m_b sales per update and span s/SD:
   'clip' (the review's model, both tails clipped) and 'refuse' (an out-of-span d ends the run unpowered).
B. Gaussian chance that a constant span is exceeded by some sale over n sales (two-sided, and lower tail only).
C. Null alarm rate when one quarter's updates are multiplied under a lane-wide shock u_q ~ N(0, rho) shared by
   every d in the quarter (marginal null mean 0): 72 sales a quarter, 8 quarters, s/SD = 3, clip at +-s.
C2. The same at 20,000 reps near the admission edge (replay rate 1.5%, which passes the gate's 38/2,000 bar with
   probability 0.94): m_b = 2 crosses it near rho = 0.0068 and m_b = 1 near 0.0017.
D. One-sided 95% upper confidence limit for rho from a K-quarter archive of m = 72 sales a quarter, from the exact
   one-way ANOVA pivot F_obs / (1 + m rho/(1 - rho)) ~ F(K - 1, K(m - 1)); F quantiles by Monte Carlo. Also the
   chance, when the true rho is 0, that the limit is at most RHO_ADMIT_MB2 (two-sale updates admitted).
E. Months from the week-2 registrar and the week-6 GATE-FCST-01 deadline at about 290.7 resolutions a year.
F. One illustrative non-Gaussian d: truth y ~ N(0, 1); the baseline B = N(e, 1) with mean error e ~ N(0, 1); the
   author F = N(0.8 e + eta, 1), eta ~ N(0, k^2), k tuned to delta = 0.2. d = CRPS(B, y) - CRPS(F, y), closed form.
   Compares a constant span c SD[d] (refuse policy) with a per-slot span s_i = |mean_B - mean_F|, which bounds |d|
   for two equal-spread normals (|d| <= W1(F, B)) and is fixed at registration, so x is always in [0, 1].
"""
import math
import random
import sys

RATE = (133 + 10) * 12 / 9 + 100        # BCTS Apr-Dec 2025 scaled to a year + WA DNR (C062): 290.7 a year
M_HALF = 0.5
RHO_ADMIT_MB2 = 0.0068                  # from C2: m_b = 2 replays alarm in 1.5% at this rho


class CappedBet:
    """fs-eproc BettingEProcess at null mean m with its fixed aggressiveness 0.5."""

    __slots__ = ("m", "cap", "n", "sx", "sxx", "logw")

    def __init__(self, m=M_HALF, aggressiveness=0.5):
        self.m, self.cap = m, aggressiveness / max(m, 1.0 - m)
        self.n, self.sx, self.sxx, self.logw = 0, 0.0, 0.0, 0.0

    def observe(self, x):
        n1 = self.n + 1.0
        mu = (self.sx + self.m) / n1
        var = max((self.sxx + self.m * self.m) / n1 - mu * mu, 1e-4)
        lam = min(max((mu - self.m) / var, 0.0), self.cap)
        self.logw += math.log(1.0 + lam * (x - self.m))
        self.n += 1
        self.sx += x
        self.sxx += x * x
        return self.logw


def first_crossing(rng, delta, s, mb, policy, nmax, log_thr):
    """Resolutions consumed when log-wealth first reaches log_thr, or None (never, or stalled)."""
    bet = CappedBet()
    for k in range(1, nmax // mb + 1):
        tot = 0.0
        for _ in range(mb):
            d = rng.gauss(delta, 1.0)
            if d > s or d < -s:
                if policy == "refuse":
                    return None
                d = s if d > s else -s
            tot += d
        if bet.observe((tot / mb / s + 1.0) / 2.0) >= log_thr:
            return k * mb
    return None


def n80(delta, s, mb, policy, reps, seed, nmax=4000, thr=40.0):
    rng = random.Random(seed)
    big = 10 ** 9
    hits = sorted(first_crossing(rng, delta, s, mb, policy, nmax, math.log(thr)) or big for _ in range(reps))
    v = hits[math.ceil(0.8 * reps) - 1]
    return None if v >= big else v


def null_alarm_rate(rho, mb, reps, seed, per_q=72, quarters=8, s=3.0, thr=40.0):
    rng = random.Random(seed)
    log_thr, sd_u, sd_e = math.log(thr), math.sqrt(rho), math.sqrt(1.0 - rho)
    alarms = 0
    for _ in range(reps):
        bet, hit = CappedBet(), False
        for _q in range(quarters):
            u = rng.gauss(0.0, sd_u) if rho > 0 else 0.0
            for _b in range(per_q // mb):
                tot = 0.0
                for _ in range(mb):
                    d = u + rng.gauss(0.0, sd_e)
                    tot += s if d > s else (-s if d < -s else d)
                if bet.observe((tot / mb / s + 1.0) / 2.0) >= log_thr:
                    hit = True
                    break
            if hit:
                break
        alarms += hit
    return alarms / reps


def phi(z):
    return 0.5 * math.erfc(-z / math.sqrt(2.0))


def f_lower_quantile(df1, df2, q, draws, seed):
    rng = random.Random(seed)
    xs = sorted((rng.gammavariate(df1 / 2, 2.0) / df1) / (rng.gammavariate(df2 / 2, 2.0) / df2)
                for _ in range(draws))
    return xs[int(q * draws)]


def rho_upper(f_obs, f_lo, m):
    """Upper confidence limit: the rho at which f_obs is the lower-q point of its pivot distribution."""
    theta = f_obs / f_lo - 1.0            # theta = m rho / (1 - rho)
    return max(theta, 0.0) / (m + max(theta, 0.0))


def month(n, start_week=2):
    return n / RATE * 12 + start_week * 7 / 30.4375


SQRT_PI_INV = 1.0 / math.sqrt(math.pi)


def crps_normal(mu, y):
    """CRPS of N(mu, 1) at y."""
    z = y - mu
    return z * math.erf(z / math.sqrt(2.0)) + 2.0 * math.exp(-z * z / 2.0) / math.sqrt(2.0 * math.pi) - SQRT_PI_INV


def draw_f(rng, k):
    e, y = rng.gauss(0.0, 1.0), rng.gauss(0.0, 1.0)
    mf = 0.8 * e + rng.gauss(0.0, k)
    return crps_normal(e, y) - crps_normal(mf, y), abs(e - mf)


def moments_f(k, n, seed):
    rng = random.Random(seed)
    pairs = [draw_f(rng, k) for _ in range(n)]
    ds = [d for d, _ in pairs]
    rs = [d / s for d, s in pairs if s > 0]
    md, mr = sum(ds) / len(ds), sum(rs) / len(rs)
    sd = math.sqrt(sum((x - md) ** 2 for x in ds) / len(ds))
    sr = math.sqrt(sum((x - mr) ** 2 for x in rs) / len(rs))
    return md, sd, mr, sr


def n80_f(k, sd, policy, c, mb, reps, seed, thr=40.0, nmax=4000):
    rng, log_thr, big, hits = random.Random(seed), math.log(thr), 10 ** 9, []
    for _ in range(reps):
        bet, got = CappedBet(), big
        for blk in range(1, nmax // mb + 1):
            tot, stalled = 0.0, False
            for _ in range(mb):
                d, s = draw_f(rng, k)
                if policy == "slot":
                    tot += d / s if s > 0 else 0.0
                elif abs(d) > c * sd:
                    stalled = True
                    break
                else:
                    tot += d / (c * sd)
            if stalled:
                break
            if bet.observe((tot / mb + 1.0) / 2.0) >= log_thr:
                got = blk * mb
                break
        hits.append(got)
    v = sorted(hits)[math.ceil(0.8 * reps) - 1]
    return None if v >= big else v


def main():
    reps = int(sys.argv[1]) if len(sys.argv) > 1 else 4000
    print(f"lane rate {RATE:.1f} resolutions a year; reps {reps}")

    print("== A. n80 at delta 0.2, threshold 40 (alpha_1 = 0.025) ==")
    for s in (3.0, 4.0, 5.0):
        for mb in (1, 2, 4):
            c = n80(0.2, s, mb, "clip", reps, 7001 + int(10 * s) + mb)
            r = n80(0.2, s, mb, "refuse", reps, 9001 + int(10 * s) + mb)
            cm = f"{month(c):.1f}" if c else "-"
            rm = f"{month(r):.1f}" if r else "-"
            print(f"s/SD {s:.0f} m_b {mb}: clip n80 {c} (month {cm}); refuse n80 {r} (month {rm})")
    for i in (2, 3, 5):
        thr = i * (i + 1) / 0.05
        v = n80(0.2, 3.0, 2, "clip", reps, 8100 + i, nmax=6000, thr=thr)
        print(f"later index i={i} (threshold {thr:.0f}), s/SD 3, m_b 2, clip: n80 {v} (month {month(v):.1f})")

    print("== B. Gaussian chance that a constant span s is exceeded at least once (delta 0.2) ==")
    for s in (3.0, 3.5, 4.0, 5.0):
        p2 = (1 - phi(s - 0.2)) + phi(-s - 0.2)
        p1 = phi(-s - 0.2)
        row = "; ".join(f"n {n}: {1 - (1 - p2) ** n:.3f} (lower tail {1 - (1 - p1) ** n:.3f})" for n in (400, 550))
        print(f"s/SD {s}: per sale {p2:.2e}; {row}")

    print("== C. null alarm rate, a quarter's updates multiplied, lane-wide shock rho, s/SD 3 ==")
    for mb in (1, 2, 4):
        cells = []
        for rho in (0.0, 0.002, 0.005, 0.007, 0.01, 0.02, 0.05):
            cells.append(f"{rho}: {null_alarm_rate(rho, mb, reps, 31_000 + 1000 * mb + int(rho * 1e4)):.4f}")
        print(f"m_b {mb} ({72 // mb} updates a quarter): " + ", ".join(cells))
    print(f"one averaged update a quarter: <= 1.5^8 = {1.5 ** 8:.1f} < 40 in 8 quarters")
    print("== C2. admission edge at 20,000 reps ==")
    for mb, rhos in ((2, (0.005, 0.006, 0.007, 0.008)), (1, (0.0, 0.001, 0.0015, 0.002))):
        cells = [f"{rho}: {null_alarm_rate(rho, mb, 20_000, 77_000 + 100 * mb + int(rho * 1e5)):.4f}" for rho in rhos]
        print(f"m_b {mb}: " + ", ".join(cells))

    print("== D. archive rho one-sided 95% upper confidence limit (m = 72 sales a quarter) ==")
    m = 72
    for k in (20, 40, 50, 60, 80):
        f_lo = f_lower_quantile(k - 1, k * (m - 1), 0.05, 200_000, 500 + k)
        f_med = f_lower_quantile(k - 1, k * (m - 1), 0.50, 200_000, 900 + k)
        se0 = math.sqrt(2 / (m * (m - 1) * (k - 1)))
        rng = random.Random(1300 + k)
        df1, df2 = k - 1, k * (m - 1)
        ok = sum(rho_upper((rng.gammavariate(df1 / 2, 2.0) / df1) / (rng.gammavariate(df2 / 2, 2.0) / df2), f_lo, m)
                 <= RHO_ADMIT_MB2 for _ in range(50_000)) / 50_000
        print(f"K {k}: F_0.05 {f_lo:.4f}; bound at rho_hat 0 (F 1) {rho_upper(1.0, f_lo, m):.4f}; at the "
              f"median F under rho 0 ({f_med:.4f}) {rho_upper(f_med, f_lo, m):.4f}; "
              f"1.645 x SE(rho=0) {1.645 * se0:.4f}; P(bound <= {RHO_ADMIT_MB2} | rho 0) {ok:.2f}")

    print("== E. lane counts ==")
    for wk in (2, 6):
        print(f"start week {wk}: n by month 18 = {(18 - wk * 7 / 30.4375) * RATE / 12:.0f}, "
              f"by month 24 = {(24 - wk * 7 / 30.4375) * RATE / 12:.0f}")

    print("== F. illustrative non-Gaussian d (delta 0.2): constant span against a per-slot span ==")
    lo, hi = 0.0, 3.0
    for _ in range(22):
        k = (lo + hi) / 2
        md, sd, _, _ = moments_f(k, 100_000, 5)
        lo, hi = (k, hi) if md / sd > 0.2 else (lo, k)
    k = (lo + hi) / 2
    md, sd, mr, sr = moments_f(k, 400_000, 6)
    print(f"k {k:.4f}: delta {md / sd:.3f}; per-slot d/s: mean/SD {mr / sr:.3f}, SD {sr:.3f}")
    for c in (3, 4, 5):
        rng = random.Random(10 + c)
        p = sum(abs(draw_f(rng, k)[0]) > c * sd for _ in range(400_000)) / 400_000
        v = n80_f(k, sd, "const", c, 2, reps, 400 + c)
        print(f"constant span {c} SD: per-sale exceedance {p:.2e}, P(any in 400) {1 - (1 - p) ** 400:.3f}; "
              f"m_b 2 n80 {v}" + (f" (month {month(v):.1f})" if v else " (stalls)"))
    for mb in (1, 2, 4):
        v = n80_f(k, sd, "slot", 0, mb, reps, 300 + mb)
        print(f"per-slot span, m_b {mb}: n80 {v} (month {month(v):.1f})")


if __name__ == "__main__":
    main()
