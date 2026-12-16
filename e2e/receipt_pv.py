"""Compare both actual shipment replays to an independent whole-tonne search."""
from datetime import datetime, timezone
from decimal import Decimal, getcontext
from hashlib import sha256
from itertools import product
from math import ceil, floor
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import subprocess
import sys

getcontext().prec = 70
START = int(datetime(2029, 1, 1, tzinfo=timezone.utc).timestamp()) * 1_000_000
DAY = 86_400_000_000


def reference(bids, bps, supply, closed, room):
    caps = [0 if m == closed or net < 0 else cap for m, net, cap, _ in bids]
    prices = [net for _, net, _, _ in bids]
    rate = 1 + Decimal(bps) / 10000
    unit = [net / rate ** (Decimal(day) / 365) for _, net, _, day in bids]
    order = sorted(range(len(bids)), key=lambda i: (-prices[i], bids[i][0]))
    if supply == 3200:
        # Two positive outlets without a debtor cap. A partial load cannot
        # improve either objective. Visit every split of the deliverable cut.
        assert len(bids) == 2 and room is None and min(prices) > 0
        full = min(supply, sum(caps))
        mixes = ((n, full-n) for n in range(max(0, full-caps[1]), min(full, caps[0])+1))
    else:
        mixes = product(*(range(n+1) for n in caps))
    nominal = dated = None
    count = 0
    for mix in mixes:
        if sum(mix) > supply:
            continue
        inv = [p*n for p, n in zip(prices, mix)]
        if room is not None and (sum(inv[:2]) > room or inv[2] > 4500):
            continue
        count += 1
        priority = tuple(mix[i] for i in order)
        value = sum(p*n for p, n in zip(unit, mix))
        if nominal is None or (sum(inv), priority) > nominal[:2]:
            nominal = (sum(inv), priority, mix, value)
        if dated is None or (value, priority) > dated[:2]:
            dated = (value, priority, mix)
    gain = dated[0] - nominal[3]
    return nominal[2], dated[2], dict(lower=floor(gain), upper=ceil(gain)), count


def check_shipments(row, mix, bids, room):
    sales = row["comparison"]["sales"]
    total = 0
    for (mill, net, _, day), n in zip(bids, mix):
        loads = [s for s in sales if s["mill"] == mill]
        assert sum(s["tonnes"] for s in loads) == n
        for s in loads:
            assert s["invoiced_cents"] == s["received_cents"] == net*s["tonnes"]
            assert s["open_cents"] == 0
            assert s["paid_at"] == (START + DAY*day if net else None)
        total += net*n
    assert row["invoiced_cents"] == row["received_cents"] == total
    assert row["shipped_tonnes"] == sum(mix) == 3200 - row["stranded_tonnes"]
    if sum(mix) < 3200:
        assert row["comparison"]["guarded_difference_cents"] is None
        assert row["comparison"]["outcome"] == "value_incomplete"
    if room is not None:
        p, q = row["exposure"]["buyers"]
        group = sum(n*b[1] for b, n in zip(bids[:2], mix[:2]))
        assert p["room_after_delivery_cents"] == room - group >= 0
        assert q["room_after_delivery_cents"] == 4500 - (total-group) >= 0


def check(exe, root):
    cases = [
        ("late", 1000, [(300, 3200, 730), (300, 3200, 61)]),
        ("lower_invoice", 1000, [(340, 3200, 730), (300, 3200, 61)]),
        ("subcent", 1, [(300, 3200, 730), (300, 3200, 1)]),
        ("zero_rate", 0, [(300, 3200, 730), (300, 3200, 1)]),
        ("five", 1000, [(310, 23, 730), (300, 25, 61), (305, 32, 180), (0, 3, 1), (-1, 4, 1)]),
    ]
    shared = [(340, 40, 730), (300, 46, 61), (175, 29, 10)]
    rows = mixes = 0
    for name, bps, items in cases + [("prior", 1000, shared), ("late_release", 1000, shared)]:
        bids = [(chr(65+i), *item) for i, item in enumerate(items)]
        small = len(items) > 2
        base = [exe, "--mills", "1" if small else "43", "10", str(bps), "2"]
        terms = [f"{m}:{net+20}:10:{cap}:{day}" for m, net, cap, day in bids]
        room, limits = None, []
        if items is shared:
            day = 0 if name == "prior" else 1
            room = 15100 if day == 0 else 11700
            limits = ["--debtors", f"P:15100:3000:400:3000:400:{day}:A+B", "Q:4500:0:0:0:0:0:C"]
        raw = subprocess.check_output([*base, *terms, "--receipt-pv", *limits], cwd=root)
        assert raw == subprocess.check_output([*base, *reversed(terms), "--receipt-pv", *limits], cwd=root)
        doc = json.loads(raw)
        dated = doc.pop("receipt_pv")["cases"]
        assert doc == json.loads(subprocess.check_output([*base, *terms, *limits], cwd=root))
        for closed, old, new in zip([None, *(b[0] for b in bids)], doc["cases"], dated, strict=True):
            assert old["closed"] == new["closed"] == closed
            before, after, gain, visited = reference(bids, bps, 75 if small else 3200, closed, room)
            physical = [0 if m == closed else cap for m, _, cap, _ in bids]
            for row in (old, new):
                assert [m["available_tonnes"] for m in row["mills"]] == physical
            if room is not None:
                free = reference(bids, bps, 75, closed, None)
                for row, mix in zip((old, new), free[:2], strict=True):
                    p, q = row["exposure"]["buyers"]
                    for buyer, indices, budget in ((p, [0, 1], room), (q, [2], 4500)):
                        invoice = sum(mix[i]*bids[i][1] for i in indices)
                        assert buyer["original_invoice_cents"] == invoice
                        assert buyer["original_shortfall_cents"] == max(0, invoice-budget)
                        # P can collect all principal, but the 400 held cents
                        # cannot be used until the supplied release date.
                        usable = (15100 if day == 0 else 14700) if buyer is p else 4500
                        assert buyer["shortfall_after_principal_cents"] == max(0, invoice-usable)
                        assert buyer["prior_collection_can_restore"] is (invoice <= usable)
            for row, mix in [(old, before), (new, after)]:
                check_shipments(row, mix, bids, room)
            expected = [list(before), list(after), gain]
            seen = [[m["assigned_tonnes"] for m in row["mills"]] for row in (old, new)]
            seen.append(new["receipt_gain_cents"])
            outcomes = [row["comparison"]["outcome"] for row in (old, new)]
            if name == "late" and closed is None:
                assert outcomes == ["hold", "harvest"]
            print(json.dumps(dict(case=name, closed=closed, visited=visited, outcomes=outcomes,
                                  expected=expected, observed=seen, output_sha256=sha256(raw).hexdigest(),
                                  verdict="pass" if seen == expected else "fail")), flush=True)
            assert seen == expected
            rows += 1
            mixes += visited
    bad = subprocess.run([exe, "--mills", "43", "10", "1000", "2", "A:320:10:1000:open",
                          "--receipt-pv"], capture_output=True, cwd=root)
    assert bad.returncode == 2 and not bad.stdout and b"--receipt-pv" in bad.stderr
    assert (rows, mixes) == (26, 260988) and not list(Path(root).iterdir())
    print(f"RECEIPT PV PASS {rows} comparisons, {mixes} feasible mixes, open refusal and no writes")


if __name__ == "__main__":
    with TemporaryDirectory() as scratch:
        check(str(Path(sys.argv[1]).resolve()), scratch)
