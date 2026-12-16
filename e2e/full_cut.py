"""Check complete Sim sales independently, including collection timing and actual replays."""
from collections import Counter
from decimal import Decimal, getcontext
from hashlib import sha256
from itertools import product
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import subprocess
import sys

getcontext().prec = 70
CUT = 3200
# Net price, cap, payment day. Each buyer owns a disjoint group of mills.
PAIR = [(350, CUT, 61), (300, CUT, 730)]
SPLIT = [(350, 1600, 61), (300, 1600, 61)]
CASES = [
    ("partial", PAIR, ["P:1120000:160000:0:160000:0:1:A+B"]),
    ("cent", PAIR, ["P:1120000:160001:0:60000:0:61:A+B"]),
    ("paid", PAIR, ["P:1120000:160000:0:160000:0:0:A+B"]),
    ("held", PAIR, ["P:1120000:170000:160001:170000:160001:1:A+B"]),
    ("separate", SPLIT, ["P:560000:1:0:0:0:0:A", "Q:480000:205:0:100:0:1:B"]),
    ("reroute", [(300, 3200, 730), (330, 32, 100), (310, 39, 2)],
     ["P:962000:10000:1500:2250:500:1:A+B", "Q:12090:12000:90:0:0:0:C"]),
    ("tied", [(300, 3200, 61), (300, 20, 61), (300, 20, 61)],
     ["P:960000:3000:0:0:0:0:A", "Q:12000:0:0:0:0:0:B+C"]),
    ("zero", [(-1, 3200, 61), (0, 20, 61), (300, 3190, 61)],
     ["P:960000:6000:0:0:0:0:A+B+C"]),
    ("fleet", PAIR, ["P:1120000:0:0:0:0:0:A+B"]),
]
for paid in [0, 479999, 480000, 480001]:
    CASES.append((f"boundary_{paid}", SPLIT, [f"P:1040001:480001:0:{paid}:0:0:A+B"]))


def opening(row):
    name, *numbers, mills = row.split(":")
    limit, principal, held, paid, released, day = map(int, numbers)
    if not day:
        principal -= paid
        held -= released
        paid = released = 0
    return name, limit, principal, held, paid, released, day, [ord(m)-65 for m in mills.split("+")]


def enumerate_sales(bids, buyers, closed, fleet):
    caps = [cap if net >= 0 and chr(i+65) != closed else 0
            for i, (net, cap, _) in enumerate(bids)]
    if sum(caps) < CUT or fleet < CUT:
        return "physical_shortfall", [None, None], 0
    order = sorted(range(len(bids)), key=lambda i: (-bids[i][0], i))
    pv = [net / Decimal("1.1") ** (Decimal(day)/365) for net, _, day in bids]
    # Exhaust all splits. Derive the largest outlet's volume by subtraction.
    big = caps.index(max(caps))
    others = [i for i in range(len(bids)) if i != big]
    candidates = []
    count = 0
    for amounts in product(*(range(caps[i]+1) for i in others)):
        rest = CUT - sum(amounts)
        if not 0 <= rest <= caps[big]:
            continue
        count += 1
        mix = list(amounts)
        mix.insert(big, rest)
        extra = []
        for _, limit, principal, held, _, _, _, ids in buyers:
            invoice = sum(mix[i]*bids[i][0] for i in ids)
            if invoice + held > limit:
                break
            extra.append(max(0, principal+held+invoice-limit))
        else:
            # Sum equal unit values together so decimal rounding cannot break ties.
            groups = Counter()
            for n, value in zip(mix, pv):
                groups[value] += n
            worth = sum(n*p for p, n in groups.items())
            priority = tuple(mix[i] for i in order)
            candidates.append((sum(extra), worth, priority, mix, extra))
    if not candidates:
        return "buyer_limit", [None, None], count
    least = max(candidates, key=lambda x: (-x[0], x[1], x[2]))
    best = max(candidates, key=lambda x: (x[1], -x[0], x[2]))
    return ("needs_prior_collection" if least[0] else "feasible_now"), [least[3:], best[3:]], count


def verify_sale(sale, bids, buyers, mix, extra, base, root):
    assert sale["shipped_tonnes"] == CUT and sale["stranded_tonnes"] == sale["open_cents"] == 0
    assert sale["additional_day0_cents"] == sum(extra)
    assert sale["received_cents"] == sale["invoiced_cents"] == sum(n*b[0] for n, b in zip(mix, bids))
    assert sale["comparison"]["guarded_difference_cents"] is not None
    for row, buyer, early in zip(sale["buyers"], buyers, extra, strict=True):
        name, limit, principal, held, paid, released, day, ids = buyer
        added = sum(mix[i]*bids[i][0] for i in ids)
        assert row["debtor"] == name and row["new_invoice_cents"] == added
        assert row["moved_from_later_cents"] == min(paid, early)
        balance = principal + held - early
        assert row["room_before_delivery_cents"] == limit-balance
        balance += added
        assert row["room_after_delivery_cents"] == limit-balance >= 0
        receipts = Counter()
        receipts[day] += max(0, paid-early) + released
        for i in ids:
            receipts[bids[i][2]] += bids[i][0]*mix[i]
        expected = []
        for d, cents in sorted(receipts.items()):
            if cents:
                balance -= cents
                expected.append(dict(day=d, collection_cents=cents, open_cents=balance, room_cents=limit-balance))
        assert row["subsequent_collections"] == expected
        assert balance == principal-max(early, paid)+held-released
    # A fresh process with only the exact reserved loads and no existing
    # debts must value this cut identically, including operating expenses.
    fixed = [f"{chr(65+i)}:{net+20}:10:{mix[i]}:{day}" for i, (net, _, day) in enumerate(bids)]
    direct = json.loads(subprocess.check_output([*base, *fixed], cwd=root))["cases"][0]
    for field in ["operating_difference_cents", "guarded_difference_cents", "outcome"]:
        assert sale["comparison"][field] == direct["comparison"][field]


def check(exe, root):
    rows = count = replays = 0
    for name, bids, limits in CASES:
        trucks = 42 if name == "fleet" else 43
        base = [exe, "--mills", str(trucks), "10", "1000", "2"]
        terms = [f"{chr(i+65)}:{net+20}:10:{cap}:{day}" for i, (net, cap, day) in enumerate(bids)]
        args = [*base, *terms, "--full-cut", "--debtors", *limits]
        raw = subprocess.check_output(args, cwd=root)
        reverse = [*base, *reversed(terms), "--full-cut", "--debtors", *reversed(limits)]
        assert raw == subprocess.check_output(reverse, cwd=root)
        doc = json.loads(raw)
        complete = doc.pop("full_cut")["cases"]
        prior = [*base, *terms, "--receipt-pv", "--debtors", *limits]
        assert doc == json.loads(subprocess.check_output(prior, cwd=root))
        buyers = list(map(opening, limits))
        for row, closed in zip(complete, [None] + list("ABC"[:len(terms)]), strict=True):
            status, expected, visited = enumerate_sales(bids, buyers, closed, trucks*75)
            assert row["closed"] == closed and row["status"] == status
            observed = []
            for key, plan in zip(["minimum_collection", "highest_pv"], expected, strict=True):
                sale = row[key]
                if plan is None:
                    assert sale is None
                    observed.append(None)
                else:
                    seen = ([m["assigned_tonnes"] for m in sale["mills"]],
                            [b["additional_day0_cents"] for b in sale["buyers"]])
                    assert seen == plan, (name, key, plan, seen)
                    verify_sale(sale, bids, buyers, *plan, base, root)
                    replays += 1
                    observed.append(seen)
            print(json.dumps(dict(case=name, closed=closed, status=status, visited=visited,
                                  expected=expected, observed=observed, output_sha256=sha256(raw).hexdigest(),
                                  verdict="pass")), flush=True)
            rows += 1
            count += visited
    for args in [["--full-cut"], ["--full-cut", "--debtors", "P:960000:1:0:0:0:0:A"]]:
        bad = subprocess.run([exe, "--mills", "43", "10", "0", "2", "A:320:10:3200:open", *args],
                             capture_output=True, cwd=root)
        assert bad.returncode == 2 and not bad.stdout and b"--full-cut" in bad.stderr
    assert (rows, count, replays) == (42, 14715, 44)
    assert not list(Path(root).iterdir())
    print(f"FULL CUT PASS {rows} cases, {count} complete mixes, {replays} direct replays, refusals and no writes")


if __name__ == "__main__":
    with TemporaryDirectory() as scratch:
        check(str(Path(sys.argv[1]).resolve()), scratch)
