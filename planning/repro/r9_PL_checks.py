"""R9 PL numbers: program D's 7 coalitions and 5 coalition structures for 3 owners; the lognormal law of §40.8
(median p50, 90th percentile p90) reproduces both quantiles for the example lead_time_days = [30, 120].
Run: python3 -I r9_PL_checks.py   (prints drift=0; exit 8 on drift)"""
import itertools, math, statistics, sys
drift = 0
def chk(name, got, want):
    global drift
    ok = got == want if not isinstance(want, float) else abs(got - want) < 1e-6
    print(f"{name}: {got} (want {want})" + ("" if ok else "  DRIFT")); drift += not ok
players = (1, 2, 3)
coalitions = [c for r in range(1, 4) for c in itertools.combinations(players, r)]
chk("non-empty coalitions of 3 owners", len(coalitions), 7)
def partitions(s):
    if not s: yield []; return
    first, rest = s[0], s[1:]
    for p in partitions(rest):
        for i in range(len(p)):
            yield p[:i] + [[first] + p[i]] + p[i + 1:]
        yield [[first]] + p
chk("coalition structures (partitions) of 3 owners", sum(1 for _ in partitions(list(players))), 5)
nd = statistics.NormalDist()
p50, p90 = 30.0, 120.0
mu, sigma = math.log(p50), math.log(p90 / p50) / nd.inv_cdf(0.9)
chk("lognormal median", round(math.exp(mu + sigma * nd.inv_cdf(0.5)), 6), 30.0)
chk("lognormal p90", round(math.exp(mu + sigma * nd.inv_cdf(0.9)), 6), 120.0)
# late rule: remaining duration conditional on D > elapsed (elapsed = p90 at the late boundary) exceeds 0 surely
u_lo = nd.cdf((math.log(p90) - mu) / sigma)
chk("P(D <= p90) at the late boundary", round(u_lo, 6), 0.9)
print(f"drift={drift}")
sys.exit(8 if drift else 0)
