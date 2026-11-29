"""GATE-FCST-03 check (R3 P2 review): power and validity of ADR-FCST-04's registered block betting e-process.

Run: python3 -I fcst03_block_power.py [reps]        (standard library only; default reps 4000)

Model. Rows d_i = SD * (delta + z_i), z_i standard normal, SD = 1, clipped to the registered loss span [-s, s].
One update per block of m_b rows uses x_b = (mean_b d + s) / (2 s) and H0: E[x_b | past] <= 1/2, with the lifted
fs-eproc BettingEProcess: plug-in mean and variance with one pseudo-observation at m, variance floor 1e-4,
lambda = clip((mu - m) / var, 0, c / max(m, 1 - m)); c = 0.5 is the lifted crate's fixed cap.
A. n80 in resolutions (blocks x m_b) to cross 1/alpha_1 = 40 (alpha_1 = 0.025, i = 1) at delta = 0.2.
C. Null false-alarm rate when updates that close in one quarter are multiplied in close order and a lane-wide
   quarter shock u_q ~ N(0, rho) enters every d of that quarter (marginal mean 0); about 72 sales a quarter
   (290 a year), 8 quarters, s/SD = 3, threshold 40. Averaging one quarter's factors under one bet is valid at
   any rho, but 8 updates reach at most 1.5^8 = 25.6 < 40.
D. n80 at later alpha-spending indices (threshold 1/alpha_i, alpha_i = 0.05 / [i (i + 1)]).
E. Large-sample standard error of an archive ICC estimate at rho = 0: sqrt(2 / (m (m - 1) (K - 1))).
F. Lane counts by month from the week-2 registrar and from GATE-FCST-01's week-6 deadline.
"""
import math
import random
import sys

RATE = (133 + 10) * 12 / 9 + 100          # BCTS 143 in Apr-Dec 2025 scaled to 12 months + WA DNR ~100 (C062)


class Bet:
    def __init__(self, m, c=0.5):
        self.m, self.c, self.n, self.s, self.ss = m, c, 0, 0.0, 0.0

    def lam(self):
        mu = (self.s + self.m) / (self.n + 1)
        var = max((self.ss + self.m * self.m) / (self.n + 1) - mu * mu, 1e-4)
        return min(max((mu - self.m) / var, 0.0), self.c / max(self.m, 1 - self.m))

    def push(self, x):
        self.n, self.s, self.ss = self.n + 1, self.s + x, self.ss + x * x


def run_power(rng, delta, r, mb, c, nmax_rows, thr=math.log(40)):
    b, lw, W = Bet(0.5, c), 0.0, r
    for k in range(1, nmax_rows // mb + 1):
        s = 0.0
        for _ in range(mb):
            s += max(-W, min(W, delta + rng.gauss(0, 1)))
        x = (s / mb + W) / (2 * W)
        lam = b.lam()
        lw += math.log1p(lam * (x - 0.5))
        b.push(x)
        if lw >= thr:
            return k * mb
    return None


def n80(delta, r, mb, c, reps, seed, nmax=6000, thr=math.log(40)):
    rng = random.Random(seed)
    hits = sorted((run_power(rng, delta, r, mb, c, nmax, thr) or 10 ** 9) for _ in range(reps))
    v = hits[math.ceil(0.8 * reps) - 1]
    return v if v < 10 ** 9 else None


def null_alarm(rng, rho, mb, c, per_q=72, quarters=8, W=3.0, thr=math.log(40)):
    b, lw = Bet(0.5, c), 0.0
    for _ in range(quarters):
        u = rng.gauss(0, 1) * math.sqrt(rho)
        for _ in range(per_q // mb):
            s = sum(max(-W, min(W, u + rng.gauss(0, 1) * math.sqrt(1 - rho))) for _ in range(mb))
            x = (s / mb + W) / (2 * W)
            lam = b.lam()
            lw += math.log1p(lam * (x - 0.5))
            b.push(x)
            if lw >= thr:
                return True
    return False


def month(n, start_week=2):
    return n / RATE * 12 + start_week * 7 / 30.4375


def main():
    reps = int(sys.argv[1]) if len(sys.argv) > 1 else 4000
    print(f"lane rate {RATE:.0f} resolutions a year; reps {reps}")
    print("== A. n80 (resolutions) at delta 0.2, threshold 40 ==")
    print("s/SD  m_b   c=0.5 (seeds 11, 47)   c=0.9 (seeds 29, 53)")
    for r in (3, 5, 8):
        for mb in (1, 2, 4):
            a = [n80(0.2, r, mb, 0.5, reps, sd) for sd in (11, 47)]
            b = [n80(0.2, r, mb, 0.9, reps, sd) for sd in (29, 53)]
            print(f"{r:>4} {mb:>4}   {a!s:>20}   {b!s:>20}   month (c=0.5, week 2) {month(max(a)):.1f}")
    print("== C. null false alarms, updates within a quarter multiplied, s/SD 3, threshold 40 ==")
    for c, mbs in ((0.5, (1, 2, 4)), (0.9, (4,))):
        for mb in mbs:
            for rho in (0.0, 0.002, 0.005, 0.01, 0.02, 0.03, 0.05):
                rng = random.Random(100_000 * mb + int(rho * 10_000) + (7 if c == 0.9 else 0))
                fa = sum(null_alarm(rng, rho, mb, c) for _ in range(reps))
                print(f"c={c} m_b={mb} ({72 // mb} updates a quarter) rho={rho:<5} false alarms {fa}/{reps} = "
                      f"{fa / reps:.4f}")
    print(f"one averaged update a quarter: at most 8 updates by month 24, max wealth 1.5^8 = {1.5 ** 8:.1f} < 40")
    print("== D. n80 at later alpha-spending indices, s/SD 3, c 0.5 ==")
    for i in (1, 2, 3, 5):
        thr = i * (i + 1) / 0.05
        row = []
        for mb in (1, 2):
            v = n80(0.2, 3, mb, 0.5, reps, 1000 + 10 * i + mb, nmax=8000, thr=math.log(thr))
            row.append(f"m_b={mb}: n80 {v} (month {month(v):.1f})" if v else f"m_b={mb}: > 8000")
        print(f"i={i} threshold {thr:.0f}: " + "; ".join(row))
    print("== E. archive ICC standard error at rho = 0 (row level, m sales a quarter) ==")
    for K in (20, 40):
        se = math.sqrt(2 / (72 * 71 * (K - 1)))
        print(f"K = {K} quarters, m = 72: SE {se:.5f}; one-sided 95% bound {1.645 * se:.4f}")
    print("== F. lane counts ==")
    for wk in (2, 6):
        print(f"start week {wk}: n by month 18 = {(18 - wk * 7 / 30.4375) * RATE / 12:.0f}, "
              f"by month 24 = {(24 - wk * 7 / 30.4375) * RATE / 12:.0f}")


if __name__ == "__main__":
    main()
