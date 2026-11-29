"""Round-4 P2 derivations. Run with python3 -I (standard library only).

The auction calculations use first crossing of the capped bet on Gaussian score
differences in SD units. Clipping is a sensitivity model. Live span breaches
disqualify the study. Null simulations share a normal intercept within each
72-sale quarter; they cannot establish a live conditional null.
"""

from bisect import bisect_left
from concurrent.futures import ProcessPoolExecutor
from fractions import Fraction
from math import ceil, erfc, exp, fsum, lcm, lgamma, log, log1p, sqrt
from random import Random
import sys
from struct import pack, unpack

drift = []


def check(label, got, expected, tolerance=0):
    print(f"{label}: {got} (reference {expected}; tolerance {tolerance})", flush=True)
    if abs(got - expected) > tolerance:
        drift.append(label)


class Bet:
    def __init__(self, null):
        self.null = null
        self.limit = 0.5 / max(null, 1 - null)
        self.count = 1
        self.total = null
        self.squares = null * null
        self.wealth = 1.0

    def add(self, x):
        mean = self.total / self.count
        variance = max(self.squares / self.count - mean * mean, 0.0001)
        stake = min(self.limit, max(0.0, (mean - self.null) / variance))
        self.wealth *= 1 + stake * (x - self.null)
        self.total += x
        self.squares += x * x
        self.count += 1


def trial(spec):
    label, seed, runs, delta, rho, block, span, refuse, sales, thresholds = spec
    rng = Random(seed)
    quarter_sd, sale_sd = sqrt(rho), sqrt(1 - rho)
    funding = 0.5 / (block * span)
    hit_times = [[] for _ in thresholds]
    for _ in range(runs):
        # At m=1/2 the cap is 1, and the pseudo-observation is (1/2, 1/4).
        total, squares, wealth = 0.5, 0.25, 1.0
        level = 0
        for sold in range(0, sales, block):
            if sold % 72 == 0:
                center = delta + quarter_sd * rng.gauss(0, 1) if rho else delta
            differences = [rng.gauss(center, sale_sd) for _ in range(block)]
            if refuse and any(abs(d) > span for d in differences):
                break
            x = 0.5 + funding * sum(max(-span, min(span, d)) for d in differences)
            count = sold // block + 1
            mean = total / count
            variance = max(squares / count - mean * mean, 0.0001)
            wealth *= 1 + min(1, max(0, (mean - 0.5) / variance)) * (x - 0.5)
            total += x
            squares += x * x
            while level < len(thresholds) and wealth >= thresholds[level]:
                hit_times[level].append(sold + block)
                level += 1
            if level == len(thresholds):
                break
    return label, runs, [sorted(hits) for hits in hit_times]


def binom(n, p, lo, hi):
    # Direct PMF on the log scale keeps small tails usable at n=2000.
    normalizer = lgamma(n + 1)
    return fsum(
        exp(normalizer - lgamma(k + 1) - lgamma(n - k + 1) + k * log(p) + (n - k) * log1p(-p))
        for k in range(lo, hi + 1)
    )


def cp_upper(n, hits):
    low, high = 0.001, 0.999
    for _ in range(48):
        p = (low + high) / 2
        if binom(n, p, 0, hits) > 0.05:
            low = p
        else:
            high = p
    return (low + high) / 2


def archive_bound(quarters, sales_per_quarter, draws=100_000):
    """F-pivot upper bound at observed F = 1 on the balanced archive."""
    rng = Random(30810 + quarters)
    df_between = quarters - 1
    df_within = quarters * (sales_per_quarter - 1)
    # Gamma shapes are half the degrees of freedom. The shared scale cancels.
    pivot = sorted((rng.gammavariate(df_between / 2, 1) / df_between) /
                   (rng.gammavariate(df_within / 2, 1) / df_within) for _ in range(draws))
    excess = 1 / pivot[ceil(0.05 * draws) - 1] - 1
    return excess / (sales_per_quarter + excess)


def cal(r, foil):
    lower = (3 * r + 3) // 4
    upper = 17 * r // 20
    stack = binom(r, 0.8, lower, upper)
    weak = binom(r, 0.7, lower, upper)
    foil_pass = binom(r, foil, 0, (7 * r - 1) // 10)
    return stack, weak, foil_pass, (stack * foil_pass) ** 3


def exact_checks():
    stack, weak, foil, whole = cal(500, 0.65)
    check("CAL-01 stack nominal", round(stack, 3), 0.996)
    check("CAL-01 stack undercoverage", round(weak, 4), 0.0077)
    check("CAL-01 independent six legs", round(whole, 3), 0.957)
    check("CAL-01 arbitrary dependence lower bound", round(1 - 3 * (2 - stack - foil), 3), 0.956)
    for p, expected in [(0.62, 0.987), (0.66, 0.896), (0.70, 0.108)]:
        check(f"CAL-01 foil {p}", round(cal(500, p)[3], 3), expected)
    check("CAL-01 370 worlds", round(cal(370, 0.65)[3], 3), 0.886)
    # Enumerate the integer-cutoff sawtooth through the adopted design.
    passing_stack, passing_whole = [], []
    for r in range(1, 501):
        a, b, _, joint = cal(r, 0.65)
        if a ** 3 >= 0.95 and b <= 0.05:
            passing_stack.append(r)
        if joint >= 0.95:
            passing_whole.append(r)
    for label, passing, first, floor in [
        ("stack", passing_stack, 352, 368), ("whole", passing_whole, 466, 488)
    ]:
        check(f"CAL-01 {label} first in sweep", min(passing), first)
        check(f"CAL-01 {label} stable through 500", 1 + max(set(range(1, 501)) - set(passing)), floor)
    check("CAL compute core-hours", round((3 * 500 + 2000) * 10 * 4.30 / 3600, 1), 41.8)
    for hits, expected in [(38, 0.02483), (39, 0.02539), (83, 0.04960), (84, 0.05014)]:
        check(f"one-sided CP {hits}/2000", round(cp_upper(2000, hits), 5), expected)
    check("FCST-03 null screen pass", round(binom(2000, 0.015, 0, 38), 3), 0.937)
    for p, expected in [(0.03, 0.998), (0.035, 0.947), (0.05, 0.042)]:
        check(f"CAL-02 pass at {p}", round(binom(2000, p, 0, 83), 3), expected)
    check("quarter-only wealth after 8", round(1.5 ** (8 - 1), 1), 17.1)
    check("quarter-only first possible crossing", next(q for q in range(1, 20) if 1.5 ** (q - 1) >= 40), 11)
    tail = (erfc((3 - 0.2) / sqrt(2)) + erfc((3 + 0.2) / sqrt(2))) / 2
    check("Gaussian constant 3 SD breach by 400", round(1 - (1 - tail) ** 400, 3), 0.727)
    rate = Fraction(143 * 12, 9) + 100
    for n, week, expected in [(394, 2, 16.7), (394, 6, 17.6), (546, 2, 23.0), (546, 6, 23.9), (624, 2, 26.2)]:
        check(f"{n} raw sales at week {week}, month", round(n * 12 / float(rate) + week * 7 / 30.4375, 1), expected)
    for week, expected in [(2, 425), (6, 403)]:
        check(f"month 18 volume from week {week}", round((18 - week * 7 / 30.4375) * float(rate) / 12), expected)

    coverage = Bet(0.2)
    for step in range(1, 33):
        coverage.add(0.5)
        if step in (24, 32):
            check(f"BlockPair coverage at {step}", round((1 + coverage.wealth) / 2, 1), {24: 26.5, 32: 103.4}[step])
    training = range(100)
    u = (bisect_left(training, 100) + 0.5) / (len(training) + 1)
    up = Bet(min(0.5 + max(1 / sqrt(len(training)), 0.02), 0.9))
    for step in range(1, 30):
        up.add(u)
        wealth = (1 + up.wealth) / 2
        if wealth >= 100:
            check("DriftMonitor first crossing", step, 20)
            check("DriftMonitor first crossing wealth", round(wealth, 2), 111.99)
            break
    else:
        drift.append("DriftMonitor never crossed")
    check("Race missing-slot mean", (Fraction(2, 10) + Fraction(1, 10) - Fraction(1, 10) - 1) / 4, Fraction(-1, 5))
    check("Race missing-slot x", (1 - Fraction(1, 5)) / 2, Fraction(2, 5))
    check("Case debit default", Fraction(3, 20) - (Fraction(3, 20) - Fraction(1, 20)) / 2, Fraction(1, 10))
    check("Case debit custom floor", Fraction(3, 20) - (Fraction(3, 20) - Fraction(2, 20)) / 2, Fraction(1, 8))
    check("Case excessive debit refused", int(Fraction(1, 10) - Fraction(6, 100) < Fraction(1, 20)), 1)
    check("TTPT stale days", 61 + 72, 133)
    check("LDAF stale days", 92 + 150, 242)
    minimum_residuals = next(n for n in range(1, 30) if ceil(Fraction(19, 20) * (n + 1)) <= n)
    check("Coverage finite 95% residual count", minimum_residuals, 19)
    first_mean, second_mean = (1 - 1) / 2, 1
    check("Campaign first mean", first_mean, 0)
    check("Campaign first x", (1 + first_mean) / 2, 0.5)
    check("Campaign second mean", second_mean, 1)
    check("Campaign second x", (1 + second_mean) / 2, 1)
    check("Absence posterior", Fraction(3, 10) * Fraction(1, 5) / Fraction(76, 100), Fraction(3, 38))
    check("Green ton at 50% wet basis", 1 * (1 - 0.5), 0.5)
    check("Market mismatch seventh factor product", round(float(Fraction(19, 10) ** 7), 1), 89.4)
    check("Market mismatch eighth factor product", round(float(Fraction(19, 10) ** 8), 1), 169.8)
    check("Month 24 at 570 from week 2", round(570 * 12 / float(rate) + 14 / 30.4375, 1), 24.0)
    check("§8.5 common denominator", lcm(360, 365, 366) * 86_400_000_000, 138_506_112_000_000_000)


def simulated_checks():
    for quarters, reference in [(40, 0.0072), (50, 0.0062)]:
        check(f"F-pivot ρ upper at {quarters} quarters", archive_bound(quarters, 72), reference, 0.00015)
    specs = []
    for block in (1, 2, 4):
        specs.append((f"clip {block}x3", 27500 + block, 6000, 0.2, 0, block, 3, False, 1200, (40,)))
    for rho in (0, 0.0068):
        for span, refuse in ((3, False), (4, True), (5, False), (5, True)):
            if rho == 0 and span == 3:
                continue
            label = f"{'refuse' if refuse else 'clip'} 2x{span} rho={rho}"
            specs.append((label, 60210 + span * 3 + refuse, 6000, 0.2, rho, 2, span, refuse, 1200, (40,)))
    for block, rhos in [(1, (0.0017, 0.003)), (2, (0.005, 0.0064, 0.0068, 0.009))]:
        for rho in rhos:
            specs.append((f"null {block} rho={rho}", 70101 + block, 16000, 0, rho, block, 3, False, 576, (40,)))
    targets = {"clip 1x3": (329, 12), "clip 2x3": (394, 14), "clip 4x3": (624, 24),
               "refuse 2x5 rho=0": (546, 16), "clip 2x5 rho=0": (540, 16),
               "refuse 2x4 rho=0": (482, 16), "clip 2x3 rho=0.0068": (422, 16),
               "refuse 2x5 rho=0.0068": (570, 18)}
    with ProcessPoolExecutor(max_workers=4) as pool:
        for label, runs, (hits,) in pool.map(trial, specs):
            if label.startswith("null"):
                rate = len(hits) / runs
                print(f"{label}: {len(hits)}/{runs} = {rate:.5f}; six quarters {bisect_left(hits, 433) / runs:.5f}",
                      flush=True)
                edge = {"null 1 rho=0.0017": 0.015, "null 2 rho=0.0064": 0.015,
                        "null 2 rho=0.0068": 0.015}.get(label)
                if edge is not None:
                    check(f"{label}, approximate historic edge", rate, edge, 0.0035)
                elif label.endswith(("0.003", "0.009")):
                    check(f"{label}, above admission", int(rate > 0.015), 1)
                elif label.endswith("0.005"):
                    check(f"{label}, below admission", int(rate < 0.015), 1)
            else:
                n80 = hits[(4 * runs - 1) // 5] if len(hits) >= 4 * runs // 5 else None
                if label in targets:
                    if n80 is None:
                        drift.append(label)
                    else:
                        check(f"{label}, n80", n80, *targets[label])
                else:
                    print(f"{label}: {n80}", flush=True)


# Minimal BLAKE3-256 for the wire goldens. Raw BLAKE3 chunks (1 KiB) are
# internal to BLAKE3 and independent of the FMT-CAS-1 payload chunks.
IV = (0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
      0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19)
PERMUTATION = (2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8)
MASK32 = (1 << 32) - 1
CHUNK_START, CHUNK_END, PARENT, ROOT = 1, 2, 4, 8
DERIVE_CONTEXT, DERIVE_MATERIAL = 32, 64
CAS_CHUNK = 4 * 1024 * 1024


def mix(state, a, b, c, d, x, y):
    def rotate(word, places):
        return (word >> places) | ((word << (32 - places)) & MASK32)

    state[a] = (state[a] + state[b] + x) & MASK32
    state[d] = rotate(state[d] ^ state[a], 16)
    state[c] = (state[c] + state[d]) & MASK32
    state[b] = rotate(state[b] ^ state[c], 12)
    state[a] = (state[a] + state[b] + y) & MASK32
    state[d] = rotate(state[d] ^ state[a], 8)
    state[c] = (state[c] + state[d]) & MASK32
    state[b] = rotate(state[b] ^ state[c], 7)


def compress(cv, block, counter, length, flags):
    state = list(cv) + list(IV[:4]) + [counter & MASK32, counter >> 32, length, flags]
    for _ in range(7):
        for i in range(4):
            mix(state, i, i + 4, i + 8, i + 12, block[i * 2], block[i * 2 + 1])
        for i in range(4):
            mix(state, i, 4 + (i + 1) % 4, 8 + (i + 2) % 4, 12 + (i + 3) % 4,
                block[8 + i * 2], block[9 + i * 2])
        block = tuple(block[i] for i in PERMUTATION)
    return tuple(a ^ b for a, b in zip(state[:8], state[8:]))


def chaining_value(output):
    return compress(*output)


def blake3(data, key=IV, mode=0):
    def parent(left, right):
        return key, left + right, 0, 64, mode | PARENT

    outputs = []
    last = max(0, (len(data) - 1) // 1024)
    for index in range(last + 1):
        chunk = data[index * 1024:(index + 1) * 1024]
        cv = key
        tail_at = max(0, (len(chunk) - 1) // 64 * 64)
        for offset in range(0, tail_at, 64):
            start = CHUNK_START if offset == 0 else 0
            cv = compress(cv, unpack("<16I", chunk[offset:offset + 64]), index, 64, mode | start)
        tail = chunk[tail_at:]
        flags = mode | CHUNK_END | (CHUNK_START if tail_at == 0 else 0)
        output = cv, unpack("<16I", tail.ljust(64, b"\0")), index, len(tail), flags
        if index == last:
            break
        complete = index + 1
        while complete % 2 == 0:
            output = parent(outputs.pop(), chaining_value(output))
            complete //= 2
        outputs.append(chaining_value(output))
    for left in reversed(outputs):
        output = parent(left, chaining_value(output))
    cv, block, _, length, flags = output
    return pack("<8I", *compress(cv, block, 0, length, flags | ROOT))


def derive(context, data):
    key = unpack("<8I", blake3(context.encode("utf-8"), mode=DERIVE_CONTEXT))
    return blake3(data, key, DERIVE_MATERIAL)


def node(level, children):
    total = sum(length for length, _ in children)
    body = pack("<BQ", level, total) + b"".join(digest for _, digest in children)
    return body, (total, derive("FMT-CAS-1/node", body))


def cas_root(data):
    children = [(len(chunk), derive("FMT-CAS-1/leaf", chunk))
                for offset in range(0, len(data), CAS_CHUNK)
                if (chunk := data[offset:offset + CAS_CHUNK])]
    return cas_tree(children)


def cas_tree(children):
    if not children:
        return node(0, [])[1][1]
    level = 1
    while len(children) > 16:
        children = [node(level, children[i:i + 16])[1] for i in range(0, len(children), 16)]
        level += 1
    return node(level, children)[1][1]


def format_checks(full):
    # Cross-check the unframed hash before testing application framing.
    check("BLAKE3 empty", int(blake3(b"").hex(), 16),
          int("af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262", 16))
    check("BLAKE3 abc", int(blake3(b"abc").hex(), 16),
          int("6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85", 16))
    cases = [(0, "299109d14365c27f34dcef9501631fdc3f6c8a9cfc06b62e67ca789468bda43d"),
             (1, "a6f97302a5c93efe4df75f1988b951537022c17b3cd8b7685023f53e5467570b")]
    for size, expected in cases:
        got = cas_root(bytes(size)).hex()
        print(f"CAS {size} bytes: {got}", flush=True)
        if got != expected:
            drift.append(f"CAS {size} bytes")
    empty, _ = node(0, [])
    leaf = derive("FMT-CAS-1/leaf", b"\0")
    if full:
        zero_chunk = (CAS_CHUNK, derive("FMT-CAS-1/leaf", bytes(CAS_CHUNK)))
        large_cases = [
            ([zero_chunk], "b54eedea1b9f54ac167f710017b0f12c6704fe928e491753bfd76293867fd097"),
            ([zero_chunk, (1, leaf)], "0f4eb5848b4648240006754cc9203d52abf4df3c95a0c54e46affa5a2759fc5b"),
            ([zero_chunk] * 25, "d37aa69ac31ed3512003c7b9a385e43f2303095020ef2d96aca246e5928c9e7f"),
        ]
        for chunks, expected in large_cases:
            size = sum(length for length, _ in chunks)
            got = cas_tree(chunks).hex()
            print(f"CAS {size} bytes: {got}", flush=True)
            if got != expected:
                drift.append(f"CAS {size} bytes")
    one, _ = node(1, [(1, leaf)])
    print(f"CAS empty body={empty.hex()}; one-byte leaf={leaf.hex()}; one-byte root body={one.hex()}")
    leaves = [(CAS_CHUNK, bytes([i]) * 32) for i in range(17)]
    left, first = node(1, leaves[:16])
    right, last = node(1, leaves[16:])
    root, _ = node(2, [first, last])
    check("CAS fanout 17 left node length", len(left), 9 + 16 * 32)
    check("CAS fanout 17 right node length", len(right), 9 + 32)
    check("CAS fanout 17 root payload length", int.from_bytes(root[1:9], "little"), CAS_CHUNK * 17)
    assert root[9:] == first[1] + last[1]

    # Independent bit-at-a-time CRC32C, reflected Castagnoli polynomial.
    crc = 0xFFFFFFFF
    for octet in b"123456789":
        crc ^= octet
        for _ in range(8):
            crc = (crc >> 1) ^ (0x82F63B78 if crc & 1 else 0)
    check("CRC32C 123456789", crc ^ 0xFFFFFFFF, 0xE3069283)


if __name__ == "__main__":
    format_checks("--exact" not in sys.argv)
    exact_checks()
    if "--exact" not in sys.argv:
        simulated_checks()
    print(f"drift={len(drift)}" + (f" ({', '.join(drift)})" if drift else ""), flush=True)
    sys.exit(bool(drift))
