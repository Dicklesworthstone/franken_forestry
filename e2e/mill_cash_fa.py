"""Reconcile saved episode_value --mills Sim invoices with fa-money and fa-reference.

Run on RCH with python3 -I e2e/mill_cash_fa.py REPORT.json ... or --self-test.
This checks sale arithmetic conditional on supplied bids, distances and loads.
It neither verifies the artifact nor authenticates the source or posts entries.
"""
from collections import Counter
from copy import deepcopy
from datetime import datetime, timezone
from fractions import Fraction
from functools import cache
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

# Resolve the two repo helpers even with Python's isolated import path.
sys.path.insert(0, str(Path(__file__).resolve().parent))
import oracle_haul
import buyer_balances
import next_cut
from stand_cash_fa import PIN, oracle, require

START = int(datetime(2029, 1, 1, tzinfo=timezone.utc).timestamp()) * 1_000_000
DAY = 86_400_000_000
U32 = 2**32 - 1


def integer(value, low=0, high=U32):
    require(type(value) is int and low <= value <= high, "invalid integer or range")
    return value


def digest(value):
    require(isinstance(value, str) and re.fullmatch("[0-9a-f]{64}", value), "invalid digest")
    return value


@cache
def episode():
    return oracle_haul.binary("-p", "fforest-cli", "--example", "episode_value")


def checked_terms(doc, *, exe=None):
    # Only the input object is bound to the terms ID. Preserve the hash of
    # the original file separately, including any harmless formatting.
    terms = digest(doc["terms"])
    material = json.dumps(dict(inputs=doc["inputs"], terms=terms), sort_keys=True,
                          separators=(",", ":"), ensure_ascii=False, allow_nan=False).encode()
    check = subprocess.run([episode() if exe is None else exe, "--check-mill-terms"], input=material,
                           capture_output=True, timeout=30)
    require(check.returncode == 0 and json.loads(check.stdout) == terms,
            "mill terms do not match inputs")
    return terms


def unique(pairs):
    result = dict(pairs)
    require(len(result) == len(pairs), "duplicate JSON field")
    return result


def expect(row, **fields):
    for key, value in fields.items():
        require(type(row[key]) is type(value) and row[key] == value, f"mismatch in {key}")


def native_amounts(native, entries):
    """Submit exact signed rational cents. FA performs rounding and checked additions."""
    data = "".join(f"{at} {v.numerator} {v.denominator}\n" for at, v in entries)
    lines = subprocess.check_output([native, "0"], input=data, text=True, timeout=30).splitlines()
    rounded = [int(line.split()[1]) for line in lines if line.startswith("payment ")]
    dates = [tuple(map(int, line.split()[1:])) for line in lines if line.startswith("date ")]
    require(len(rounded) == len(entries) and lines[-1].startswith("end "), "FA output shape")
    return rounded, dates


def quotes(native, inputs):
    bids = inputs["bids"]
    names = [b["mill"] for b in bids]
    require(1 <= len(names) <= 5 and names == sorted(set(names)), "invalid bid roster")
    freight = integer(inputs["freight_cents_per_tonne_km"], 1)
    roads = inputs.get("roads")
    if "roads" in inputs:
        expect(roads, month=1)
        require([p["mill"] for p in roads["paths"]] == names, "route roster")
    prices, exact = {}, {}
    for i, bid in enumerate(bids):
        name = bid["mill"]
        require(re.fullmatch("[A-Za-z0-9]{1,32}", name) and name != "landing", "invalid mill")
        price = integer(bid["bid_cents_per_tonne"], 1)
        integer(bid["tonnes"])
        if bid["paid_day"] is not None:
            integer(bid["paid_day"], 1, 730)
        if roads is None:
            mm = integer(bid["km"], 1) * 1_000_000
        else:
            expect(bid, km=None)
            path = roads["paths"][i]
            digest(path["route"])
            if "gap" in path:
                require(path["gap"] in ("Unattached", "NoPath", "Closed", "MixedBasis")
                        and "distance_mm" not in path, "bad gap")
                expect(path, eligible=False)
                prices[name] = None
                continue
            mm = int(path["distance_mm"])
            require(str(mm) == path["distance_mm"] and 0 <= mm < 2**64, "bad millimetres")
        exact[name] = price - Fraction(freight * mm, 1_000_000)
        if roads is not None:
            expect(path, eligible=exact[name] >= 0)
    rates, _ = native_amounts(native, [(1, value) for value in exact.values()])
    prices.update(zip(exact, rates))
    return prices, exact


def reconcile(native, inputs, prices, eligible, closed, case):
    expect(case["comparison"], annual_bps=integer(inputs["annual_bps"], 0, 10000))
    bids = {b["mill"]: b for b in inputs["bids"]}
    mills = {m["mill"]: m for m in case["mills"]}
    require(len(case["mills"]) == len(bids) and mills.keys() == bids.keys(), "mill roster")
    for path in inputs.get("roads", {}).get("paths", []):
        expect(mills[path["mill"]], route=path["route"])
    invoices, loads, origins = set(), Counter(), Counter()
    billed, collected = Counter(), Counter()
    entries = []
    # Two ordered slots on day one. Issue all invoices before any payments.
    # The FA running balance here is the receivable, so receipts reduce it.
    for sale in case["comparison"]["sales"]:
        name = sale["mill"]
        require(name != closed and name in eligible, "unavailable delivery")
        invoice = digest(sale["invoice"])
        require(invoice not in invoices, "duplicate invoice")
        # settlement::ship reserves ten fixture IDs per accepted delivery.
        # guarded::replay_deliveries uses the fifth for its invoice. The
        # same slots recur across cuts, so they are local to this assignment.
        require(len(invoices) < 6 and invoice == f"{104 + 10*len(invoices):02x}" * 32,
                "invoice does not match delivery slot")
        invoices.add(invoice)
        tonnes = integer(sale["tonnes"], 1, 1600)
        origins[digest(sale["origin"])] += tonnes
        loads[name] += tonnes
        gross = tonnes * prices[name]
        day = bids[name]["paid_day"] if gross else None
        cash = gross if day else 0
        expect(sale, route=digest(mills[name]["route"]), cents_per_tonne=prices[name],
               issued_at=START + DAY, due_at=START + 61 * DAY,
               paid_at=START + day * DAY if day else None,
               invoiced_cents=gross, received_cents=cash, open_cents=gross - cash)
        billed[name] += gross
        collected[name] += cash
        entries.append((2, gross))
        if cash:
            entries.append((2 * day + 1, -cash))
    require(len(origins) <= 2 and max(origins.values(), default=0) <= 1600, "lot overdraw")
    for name, mill in mills.items():
        available = integer(mill["available_tonnes"])
        require(loads[name] <= available == (0 if name == closed else bids[name]["tonnes"]),
                "mismatched physical mill capacity")
        expect(mill, assigned_tonnes=loads[name], net_cents_per_tonne=prices[name],
               invoiced_cents=billed[name], received_cents=collected[name],
               open_cents=billed[name] - collected[name])
    shipped = sum(loads.values())
    require(shipped <= min(3200, integer(inputs["capacity_tonnes"], 0, U32 * 75)),
            "cut or fleet overdraw")
    _, dates = native_amounts(native, entries)
    timeline = []
    gross = outstanding = 0
    for slot, paid, issued, _, balance in dates:
        if slot == 2:
            require(paid == 0, "receipt before delivery")
            gross = issued
        require(balance >= 0 and (slot == 2 or issued == 0), "bad principal")
        outstanding = balance
        timeline.append(dict(day=slot // 2, invoiced_cents=issued,
                             received_cents=paid, open_cents=balance))
    require(gross == sum(billed.values()) and gross - outstanding == sum(collected.values()),
            "FA receivable roll-forward")
    expect(case, shipped_tonnes=shipped, stranded_tonnes=3200 - shipped,
           invoiced_cents=gross, received_cents=gross - outstanding, open_cents=outstanding)
    if shipped != 3200 or outstanding:
        expect(case["comparison"], outcome="value_incomplete", guarded_difference_cents=None)
    return dict(closed=closed, invoices=len(invoices), invoiced_cents=gross,
                received_cents=gross - outstanding, open_cents=outstanding, calendar=timeline)


def funded_plans(doc, row):
    if "collectible" not in doc:
        require("funded_harvest" not in row, "missing collectible terms")
        return
    terms = doc["collectible"]
    funds = doc["funds"]
    outlays, receipts = (buyer_balances.number(terms[k]) for k in
                         ("prior_outlays_cents", "prior_receipts_cents"))
    opening = funds["opening_cents"] + receipts - outlays
    eligible = {}
    for item, buyer in zip(terms["buyers"], doc["inputs"]["debtor_limits"], strict=True):
        expect(buyer, principal_paid_cents=0, released_cents=0, collection_day=0)
        expect(item, debtor=buyer["debtor"])
        eligible[item["debtor"]] = buyer_balances.number(item["open_timber_cents"], buyer["principal_cents"])
    win = row["funded_harvest"]
    if win is None:
        return
    paid = integer(win["payment_cents"], 0, sum(eligible.values()))
    require(row["first_harvest"] is not None and paid >= row["first_harvest"]["additional_day0_cents"],
            "funded harvest below credit threshold")
    below = win["one_cent_below"]
    require((below is None) == (paid == 0), "missing funded boundary")
    trials = [("funded_harvest", paid, win["plan"])]
    if below is not None:
        expect(below, budget_cents=paid-1)
        if below["plan"] is not None:
            trials.append(("funded_below", paid-1, below["plan"]))
    for name, budget, case in trials:
        expect(case, shipped_tonnes=3200, open_cents=0)
        require(all(b["additional_day0_cents"] <= eligible[b["debtor"]] for b in case["buyers"]),
                "accelerated unrelated principal")
        # Both amounts are reconciled independently against FA by audit().
        comparison = case["comparison"]
        cash = int(comparison["funding"]["harvest"]["required_cents"]) - opening
        need = max(cash, case["additional_day0_cents"])
        if name == "funded_harvest":
            require(need == budget and comparison["outcome"] == "harvest", "incorrect funded win")
        else:
            require(need <= budget and comparison["outcome"] != "harvest", "incorrect funded boundary")
        yield name, row["closed"], case


def plans(doc, names):
    if "collectible" in doc:
        require("funds" in doc and "full_cut" in doc, "collectible terms without funded comparison")
    for section in ["nominal", "receipt_pv", "full_cut"]:
        if section != "nominal" and section not in doc:
            continue
        rows = (doc if section == "nominal" else doc[section])["cases"]
        require([r["closed"] for r in rows] == [None, *names], "missing or repeated closure")
        for row in rows:
            if section != "full_cut":
                yield section, row["closed"], row
                continue
            require("receipt_pv" in doc and "debtor_limits" in doc["inputs"], "missing credit inputs")
            require(row["status"] in ("feasible_now", "needs_prior_collection",
                                      "physical_shortfall", "buyer_limit"), "unknown sale status")
            feasible = row["status"] in ("feasible_now", "needs_prior_collection")
            if feasible:
                least = row["minimum_collection"]["additional_day0_cents"]
                require((least == 0) == (row["status"] == "feasible_now"), "sale status")
                first, below = row["first_harvest"], row["one_cent_below"]
                require((first is not None) ==
                        (row["highest_pv"]["comparison"]["outcome"] == "harvest"),
                        "missing or unexpected harvest threshold")
                if first is not None:
                    required = first["additional_day0_cents"]
                    require(first["comparison"]["outcome"] == "harvest" and required >= least,
                            "harvest threshold")
                    require((below is not None) == (required > least), "missing boundary plan")
                    if below is not None:
                        expect(below, budget_cents=required - 1)
                        require(below["plan"]["additional_day0_cents"] < required and
                                below["plan"]["comparison"]["outcome"] != "harvest", "lower plan")
                else:
                    require(below is None, "unexplained boundary plan")
            for metric in ("minimum_collection", "highest_pv", "first_harvest", "one_cent_below"):
                case = row[metric]
                if metric in ("minimum_collection", "highest_pv"):
                    require((case is not None) == feasible, "incomplete sale alternatives")
                if case is not None:
                    require(feasible, "unexpected conditional sale")
                    if metric == "one_cent_below":
                        case = case["plan"]
                    expect(case, shipped_tonnes=3200, open_cents=0)
                    yield metric, row["closed"], case
            yield from funded_plans(doc, row)


def owner_arm(money, funds, reported, harvest, sales):
    """Rebuild the fixed episode's bills independently of the DCF cash set."""
    opening, floor = (integer(funds[k], 0, 2**64 - 1) for k in ("opening_cents", "floor_cents"))
    # The fixture records a zero-cost Retain alongside harvest and planting.
    # Both policies pay annual carry.
    lines = [(START + day * DAY, -35000) for day in (365, 730)]
    if harvest:
        lines.extend([(START, 0), (START, -500000), (START, -200000)])
        lines.extend((s["paid_at"], s["received_cents"]) for s in sales if s["received_cents"])
    _, dates = native_amounts(money, lines)
    expect(reported, opening_cents=str(opening), floor_cents=str(floor), units_per_cent="1",
           fa_unit="USD@v0", fa_revision=PIN, timing="costs before receipts on each date")
    settlements = reported["settlements"]
    require(len(settlements) == len(dates), "wrong number of operating dates")
    first, gap = (START, floor-opening) if opening < floor else (None, 0)
    tight = [START] if not harvest and opening == floor else []
    low = net_low = 0
    for (at, costs, paid, trough, closing), row in zip(dates, settlements, strict=True):
        expect(row, at=at, before_receipts_cents=str(opening + trough),
               before_receipts_units=str(opening + trough), closing_cents=str(opening + closing),
               closing_units=str(opening + closing))
        amounts = [str(amount) for when, amount in lines if when == at]
        sources = [s["signed_units"] for s in row["sources"]]
        require(sorted(sources) == sorted(amounts)
                and all(set(s) == {"signed_units"} for s in row["sources"]),
                "different operating bills or receipts")
        require(sum(int(s) for s in sources if int(s) > 0) == paid
                and sum(-int(s) for s in sources if int(s) < 0) == costs, "operating totals")
        if opening + trough < floor and first is None:
            first, gap = at, floor-opening-trough
        if opening + trough == floor:
            tight.append(at)
        low, net_low = min(low, trough), min(net_low, closing)
    need = floor - low
    headroom = opening - need
    worst = max(0, -headroom)
    end = opening + dates[-1][-1]
    expect(reported, required_cents=str(need), required_if_netted_cents=str(floor-net_low),
           funded=headroom >= 0, first_gap_at=first, binding_dates=tight,
           minimum_headroom_cents=str(headroom), minimum_headroom_units=str(headroom),
           first_gap_cents=str(gap), first_gap_units=str(gap),
           worst_gap_cents=str(worst), worst_gap_units=str(worst),
           ending_cents=str(end), ending_units=str(end))
    return dict(required_cents=need, funded=headroom >= 0, first_gap_at=first,
                outlays_cents=sum(costs for _, costs, _, _, _ in dates),
                worst_gap_cents=worst, ending_cents=end)


def owner_funding(money, funds, comparison):
    report = comparison["funding"]
    arms = {name: owner_arm(money, funds, report[name], name == "harvest", comparison["sales"])
            for name in ("harvest", "hold")}
    bounds = comparison["guarded_difference_cents"]
    choice = None
    if bounds is not None:
        lower, upper = bounds["lower"], bounds["upper"]
        require(type(lower) is type(upper) is int and lower <= upper, "invalid guarded interval")
        outcome = "harvest" if lower > 0 else "hold" if upper < 0 else "overlap"
        expect(comparison, outcome=outcome)
        if outcome in arms and arms[outcome]["funded"]:
            choice = outcome
    else:
        require(comparison["outcome"] in ("value_incomplete", "requirements_unresolved"),
                "unsupported decision without value")
    expect(report, funded_choice=choice)
    return dict(**arms, funded_choice=choice)


def audit(native, raw, *, carry=None, dispatch=False, exe=None):
    selected = next_cut.assignment(carry) if carry is not None else None
    doc = json.loads(raw, object_pairs_hook=unique)
    inputs = doc["inputs"]
    expect(inputs, cut_tonnes=3200)
    money, model = native
    prices, exact = quotes(money, inputs)
    eligible = {name for name, value in exact.items() if value >= 0}
    buyers = buyer_balances.roster(inputs) if "debtor_limits" in inputs else []
    if "receipt_pv" in doc:
        require(all(b["paid_day"] for b in inputs["bids"]), "missing payment day")
    summary = []
    names = [bid["mill"] for bid in inputs["bids"]]
    baseline = {}
    for choice, closed, case in plans(doc, names):
        totals = reconcile(money, inputs, prices, eligible, closed, case)
        require(("funds" in doc) == ("funding" in case["comparison"]), "missing owner funds or cash report")
        if "funds" in doc:
            totals["funding"] = owner_funding(money, doc["funds"], case["comparison"])
        if buyers:
            if choice in ("nominal", "receipt_pv"):
                expect(case["exposure"], status="Sim, not booked",
                       timing="day 1 invoices before same-day collections")
                digest(case["exposure"]["unconstrained_allocation"])
            totals["buyers"] = buyer_balances.reconcile(
                model, buyers, inputs, exact, prices, closed, choice, case)
            if (choice, closed) == selected and "funds" in doc:
                # Keep the exact items and pre-receipt troughs from the audited
                # first sale. A later file read could describe another sale.
                debtors = {m: b["debtor"] for b in buyers for m in b["mills"]}
                comparison = case["comparison"]
                totals["timber_items"] = [
                    dict(invoice=s["invoice"], mill=s["mill"], debtor=debtors[s["mill"]],
                         open_cents=s["invoiced_cents"],
                         scheduled_day=(s["paid_at"] - START) // DAY if s["paid_at"] else None)
                    for s in comparison["sales"] if s["invoiced_cents"]]
                totals["cash_troughs"] = [
                    ((r["at"] - START) // DAY, int(r["before_receipts_cents"]))
                    for r in comparison["funding"]["harvest"]["settlements"]]
        else:
            require("exposure" not in case and "buyers" not in case, "missing buyer inputs")
        if choice in ("nominal", "receipt_pv"):
            received = totals["received_cents"]
            expect(case, lost_receipts_cents=baseline.setdefault(choice, received) - received)
        summary.append(dict(choice=choice, **totals))
    if carry is not None:
        next_cut.select_sale(summary, carry)
    result = dict(scope="Sim sales and supplied buyer balances, conditional on loads and route data",
                  fa_revision=PIN, unit="USD@v0", report_sha256=hashlib.sha256(raw).hexdigest(),
                  terms=checked_terms(doc, exe=exe), cases=summary)
    if "funds" in doc:
        result["funds"] = doc["funds"]
        if dispatch:
            # The same checked bills apply to every full sale. Only positive
            # receipts depend on the split. Preserve exact route eligibility
            # even for a negative margin that rounds to zero.
            costs = doc["cases"][0]["comparison"]["funding"]["harvest"]["settlements"]
            result["bills"] = [((r["at"] - START) // DAY, -sum(
                min(0, int(s["signed_units"])) for s in r["sources"])) for r in costs]
            result["outlets"] = {b["mill"]: (b["tonnes"] if b["mill"] in eligible else 0,
                                             prices[b["mill"]] or 0, b["paid_day"])
                                 for b in inputs["bids"]}
    return result


def check_files(native, paths):
    # Produce one result only after every file and every case has reconciled.
    return [audit(native, Path(p).read_bytes()) for p in paths]


def check_funding(native, exe):
    def sale(args):
        return subprocess.check_output([exe, "--mills", "--funds", *args.split()], timeout=120)

    whole = sale("700099 100 43 10 1000 2 A:370:10:3200:61 B:320:10:3200:730 "
                 "--full-cut --debtors P:1120000:160000:0:160000:0:1:A+B")
    reports = [audit(native, raw) for raw in [
        whole, sale("735099 100 43 10 1000 2 A:320:10:3200:365"),
        sale("10 100 43 10 1000 2 A:320:10:3200:open"),
        sale("100 100 0 10 1000 2 A:320:10:3200:1"),
        sale("700100 100 43 10 1000 2 A:370:10:1000:1 B:400:50:3200:61"),
    ]]
    first = next(c for c in reports[0]["cases"] if c["choice"] == "first_harvest" and c["closed"] is None)
    require(first["funding"]["harvest"]["worst_gap_cents"] == 1
            and first["funding"]["funded_choice"] is None, "prior receipt leaked into funding")
    require(reports[1]["cases"][0]["funding"]["harvest"]["first_gap_at"] == START + 365 * DAY,
            "lost same-day cash gap")
    require(reports[-1]["cases"][0]["funding"]["funded_choice"] == "harvest", "funded win withheld")
    mutations = [
        (("funds", "floor_cents"), 99), (("funds", "opening_cents"), True),
        (("cases", 0, "comparison", "funding", "hold", "ending_cents"), "0"),
        (("cases", 1, "comparison", "funding", "harvest", "funded"), True),
        (("receipt_pv", "cases", 0, "comparison", "funding", "harvest", "first_gap_at"), None),
        (("full_cut", "cases", 0, "first_harvest", "comparison", "funding", "funded_choice"), "harvest"),
        (("full_cut", "cases", 0, "highest_pv", "comparison", "funding", "harvest",
          "settlements", 0, "sources", 0, "signed_units"), "-1"),
        (("cases", 0, "comparison", "funding", "harvest", "settlements", 1, "at"), START),
        (("cases", 0, "comparison", "funding", "harvest", "required_if_netted_cents"), "0"),
        (("cases", 0, "comparison", "funding", "harvest", "fa_revision"), "0"*40),
        (("funds",), ...), (("cases", 0, "comparison", "funding"), ...),
    ]
    bills = json.loads(whole)["cases"][0]["comparison"]["funding"]["harvest"]["settlements"][0]["sources"]
    without_retention = [s for s in bills if s["signed_units"] != "0"]
    require(len(bills) == len(without_retention) + 1, "missing explicit retention cost")
    mutations.append((("cases", 0, "comparison", "funding", "harvest",
                       "settlements", 0, "sources"), without_retention))
    for path, value in mutations:
        doc = json.loads(whole)
        row = doc
        for key in path[:-1]:
            row = row[key]
        if value is ...:
            del row[path[-1]]
        else:
            row[path[-1]] = value
        try:
            audit(native, json.dumps(doc).encode())
        except ValueError:
            continue
        raise ValueError(f"accepted altered owner funding at {path}")
    print(f"OWNER FA PASS reports={len(reports)} cases={sum(len(r['cases']) for r in reports)} "
          f"first_short_by=1 carry_gap=365 refused={len(mutations)}")


def check_collectible(native, exe):
    from decimal import Decimal

    # P operates A and C. Q's old balance cannot be applied to B.
    # A pays on the second bill date and C on the first. Only B can
    # cover the first bill. Enumerate every physical assignment.
    command = [exe, "--mills", "--funds", "700100", "100", "43", "10", "1000", "2",
               "A:420:10:3200:730", "B:320:10:125:61", "C:350:10:200:365", "--full-cut",
               "--debtors", "P:1410000:960000:0:0:0:0:A+C", "Q:136000:100000:0:0:0:0:B",
               "--collectible", "770000", "0", "Q:0", "P:900000"]
    raw = subprocess.check_output(command, timeout=120)
    audit(native, raw)
    report = json.loads(raw)
    cases = report["full_cut"]["cases"]
    win = cases[0]["funded_harvest"]
    rate = Decimal("1.1")
    unit = (400/rate**2, 300/rate**(Decimal(61)/365), 330/rate)
    tested = 0
    for budget in (769999, 770000):
        scores = []
        for b in range(126):
            for c in range(201):
                tested += 1
                a = 3200-b-c
                if 400*a + 330*c > 450000+budget or 300*b > 36000:
                    continue
                cash = 700100+budget-770000-700000
                if min(cash, cash+300*b-35000, cash+300*b+330*c-70000) >= 100:
                    scores.append((a*unit[0]+b*unit[1]+c*unit[2], [a,b,c]))
        if budget == 769999:
            require(not scores and win["one_cent_below"]["plan"] is None, "fundable below minimum")
        else:
            scores.sort(reverse=True)
            require(scores[0][0]-scores[1][0] > 1 and scores[0][1] == [2908, 120, 172]
                    and scores[0][1] == [m["assigned_tonnes"] for m in win["plan"]["mills"]]
                    and win["payment_cents"] == budget, "missed best three-mill split")
    require(cases[1]["funded_harvest"] is None and cases[2]["funded_harvest"]["payment_cents"] > 770000
            and cases[3]["funded_harvest"]["payment_cents"] > 770000, "ignored closure")
    path = ("full_cut", "cases", 0, "funded_harvest")
    faults = [
        (("collectible", "buyers", 0, "open_timber_cents"), 0),
        (("collectible", "buyers", 1, "debtor"), "P"),
        (("collectible", "prior_outlays_cents"), 770001),
        (path + ("payment_cents",), 770001),
        (path + ("one_cent_below", "budget_cents"), 770000),
        (path + ("one_cent_below", "plan"), win["plan"]),
        (path + ("plan", "comparison", "sales", 0, "paid_at"), START + DAY),
        (path + ("plan", "comparison", "outcome"), "overlap"),
    ]
    for keys, value in faults:
        damaged = deepcopy(report)
        row = damaged
        for key in keys[:-1]:
            row = row[key]
        row[keys[-1]] = value
        try:
            audit(native, json.dumps(damaged).encode())
        except ValueError:
            continue
        raise ValueError(f"accepted damaged funded sale at {keys}")
    print(f"FUNDED WIN THREE PASS assignments={tested//2} budgets=2 tonnes=2908+120+172 refused={len(faults)}")


def self_test(native):
    for movements, code in [
        ("0 prior 1\n1 prior -2\n", "FA-REF-072"),
        ("0 held 1\n2 inv 100\n", "FA-REF-091"),
    ]:
        result = subprocess.run([native[1], "100"], input=movements, text=True,
                                capture_output=True, timeout=30)
        require(result.returncode == 2 and result.stderr.strip() == code,
                f"expected {code}, got {result.stderr}")
    print("BUYER FA NATIVE PASS overapplication=072 limit=091")
    mapped = oracle_haul.main()
    exe = episode()
    args = ["--mills", "43", "10", "0", "2", "A:370:10:1000:1", "B:400:50:3200:61"]
    synthetic = subprocess.check_output([exe, *args], timeout=60)
    raw = [synthetic, *(json.dumps(doc).encode() for doc in mapped)]
    extra = [
        "A:320:10:3200:1 --full-cut --debtors P:960000:600:1:600:1:1:A",
        "A:320:10:3200:open B:370:10:1200:1 --debtors P:1200000:30000:400:15000:100:1:A+B",
        "A:360:10:3200:730 B:320:10:3200:61 --receipt-pv --debtors "
        "P:1088000:0:0:0:0:0:A Q:300000:0:0:0:0:0:B",
        "A:320:10:3200:730 --full-cut --debtors P:960000:960001:400:600:400:0:A",
    ]
    for terms in extra:
        raw.append(subprocess.check_output(
            [exe, "--mills", "43", "10", "1000", "2", *terms.split()], timeout=60))
    reports = [audit(native, data) for data in raw]

    pretty = json.dumps(json.loads(synthetic), indent=2).encode()
    formatted = audit(native, pretty)
    require(formatted["terms"] == reports[0]["terms"] and formatted["cases"] == reports[0]["cases"]
            and formatted["report_sha256"] != reports[0]["report_sha256"], "formatting drift")
    for key, replacement in [("terms", "0" * 64), ("annual_bps", 1)]:
        changed = json.loads(synthetic)
        target = changed if key == "terms" else changed["inputs"]
        target[key] = replacement
        if key == "annual_bps":
            for case in changed["cases"]:
                case["comparison"]["annual_bps"] = replacement
        try:
            audit(native, json.dumps(changed).encode())
        except ValueError as err:
            require("mill terms do not match inputs" in str(err), "wrong terms refusal")
        else:
            raise ValueError(f"accepted changed {key}")
    print("MILL TERMS PASS formatted=1 wrong_digest=1 changed_rate=1")

    def buyer(index, choice):
        return next(c for c in reports[index]["cases"]
                    if c["choice"] == choice and c["closed"] is None)["buyers"][0]

    first = buyer(4, "first_harvest")
    require(first["additional_day0_cents"] == 55650 and
            first["collections"][0]["prior_paid_cents"] == 104350, "shifted principal")
    held = buyer(-4, "nominal")
    require(held["room_cents"] == 299 and held["collections"][0]["room_cents"] == 960000,
            "held cent and same-day receipts")
    unpaid = buyer(-3, "nominal")
    require(sum(unpaid["unpaid_invoices"].values()) == 600000 and
            unpaid["collections"] == [dict(day=1, prior_paid_cents=15000, released_cents=100,
                new_paid_cents=420000, prior_cents=15000, held_cents=300,
                new_cents=600000, room_cents=584700)], "partial receipts and holdbacks")
    require(buyer(-1, "minimum_collection")["additional_day0_cents"] == 959401, "day-zero cure")
    calendar = reports[0]["cases"][0]["calendar"]
    require(calendar == [
        dict(day=1, invoiced_cents=1010000, received_cents=0, open_cents=1010000),
        dict(day=1, invoiced_cents=0, received_cents=350000, open_cents=660000),
        dict(day=61, invoiced_cents=0, received_cents=660000, open_cents=0),
    ], "same-day settlement")
    require(reports[2]["cases"][0]["open_cents"] == 345000, "open sale")
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "saved sale.json"
        path.write_bytes(synthetic)
        require(check_files(native, [path]) == reports[:1], "saved report differs")
        require(path.read_bytes() == synthetic, "modified report")
        duplicate = Path(tmp) / "duplicate.json"
        duplicate.write_bytes(b'{"terms":"other",' + synthetic[1:])
        try:
            check_files(native, [path, duplicate])
        except ValueError as error:
            require("duplicate JSON field" in str(error), "wrong file refusal")
        else:
            raise ValueError("returned a partial batch")

    bad = []
    doc = json.loads(synthetic)
    doc["cases"][0]["comparison"]["annual_bps"] += 1
    bad.append(doc)
    for key, value in [("paid_at", START + 61 * DAY), ("due_at", START + DAY),
                       ("route", "0" * 64), ("cents_per_tonne", 349),
                       ("tonnes", 999), ("invoiced_cents", 349999)]:
        doc = json.loads(synthetic)
        doc["cases"][0]["comparison"]["sales"][0][key] = value
        bad.append(doc)
    doc = json.loads(synthetic)
    sales = doc["cases"][0]["comparison"]["sales"]
    sales[1]["invoice"] = sales[0]["invoice"]
    bad.append(doc)
    for replacement in ("0" * 64, None):
        doc = json.loads(synthetic)
        sales = doc["cases"][0]["comparison"]["sales"]
        if replacement is None:
            sales[0]["invoice"], sales[1]["invoice"] = sales[1]["invoice"], sales[0]["invoice"]
        else:
            sales[0]["invoice"] = replacement
        bad.append(doc)
    for index, keys, value in [
        (0, ("inputs", "roads", "paths", 1, "distance_mm"), "11500000"),
        (0, ("inputs", "roads", "paths", 2, "eligible"), True),
        (0, ("cases", 0, "received_cents"), 0),
        (1, ("cases", 0, "mills", 0, "open_cents"), 0),
        (2, ("receipt_pv", "cases", 0, "closed"), "M2"),
        (3, ("full_cut", "cases", 0, "highest_pv", "invoiced_cents"), 0),
    ]:
        doc = deepcopy(mapped[index])
        row = doc
        for key in keys[:-1]:
            row = row[key]
        row[keys[-1]] = value
        bad.append(doc)
    for i, doc in enumerate(bad):
        try:
            audit(native, json.dumps(doc).encode())
        except ValueError:
            continue
        raise ValueError(f"accepted changed sale {i}")
    tampered = []
    for path, value in [
        (("inputs", "debtor_limits", 0, "mills"), ["M1", "M2"]),
        (("inputs", "debtor_limits", 0, "principal_cents"), 160001),
        (("cases", 0, "exposure", "buyers"), []),
        (("cases", 0, "exposure", "status"), "booked"),
        (("cases", 0, "exposure", "timing"), "cash before delivery"),
        (("cases", 0, "exposure", "buyers", 0, "room_after_delivery_cents"), 12),
        (("cases", 0, "exposure", "buyers", 0, "original_invoice_cents"), 0),
        (("cases", 0, "exposure", "buyers", 0, "prior_collection_can_restore"), False),
        (("cases", 0, "exposure", "buyers", 0, "subsequent_collections", 0, "day"), 2),
        (("cases", 0, "exposure", "buyers", 0, "subsequent_collections", 0, "open_cents"), 0),
        (("full_cut", "cases", 0, "highest_pv", "buyers", 0, "moved_from_later_cents"), 0),
        (("full_cut", "cases", 0, "first_harvest", "additional_day0_cents"), 0),
        (("full_cut", "cases", 0, "one_cent_below", "budget_cents"), 55650),
    ]:
        doc = deepcopy(mapped[3])
        row = doc
        for key in path[:-1]:
            row = row[key]
        row[path[-1]] = value
        tampered.append(doc)
    doc = deepcopy(mapped[3])
    dates = doc["cases"][0]["exposure"]["buyers"][0]["subsequent_collections"]
    dates.append(dates[-1])
    tampered.append(doc)
    for i, doc in enumerate(tampered):
        try:
            audit(native, json.dumps(doc).encode())
        except ValueError:
            continue
        raise ValueError(f"accepted changed buyer statement {i}")
    cases = [c for report in reports for c in report["cases"]]
    print(f"BUYER FA PASS statements={sum(len(c.get('buyers', [])) for c in cases)} "
          f"refused={len(tampered)} prior=104350 early=55650 unpaid=600000")
    print(f"MILL FA PASS {PIN} reports={len(reports)} cases={len(cases)} "
          f"invoices={sum(c['invoices'] for c in cases)} refused={len(bad)} batch_refusal=1")
    check_funding(native, exe)
    check_collectible(native, exe)
    with TemporaryDirectory() as tmp:
        next_cut.check(native, audit, exe, Path(tmp))


if __name__ == "__main__":
    if not sys.argv[1:]:
        raise SystemExit("usage: mill_cash_fa.py REPORT.json ... | --self-test | "
                         "--next-cut PRIOR.json nominal[:MILL]|receipt_pv[:MILL] [--by-day DAY] --mills ...")
    if sys.argv[1] == "--next-cut":
        try:
            next_cut.parse(sys.argv[2:])
        except ValueError as error:
            raise SystemExit(f"mill sale check failed: {error}") from error
    with TemporaryDirectory(prefix="mill-fa-") as scratch:
        native = oracle(Path(scratch)), buyer_balances.reference(Path(scratch))
        if sys.argv[1:] == ["--self-test"]:
            self_test(native)
        else:
            try:
                if sys.argv[1] == "--next-cut":
                    exe = episode()
                    result = next_cut.run(native, audit, exe, sys.argv[2:])
                else:
                    result = check_files(native, sys.argv[1:])
            except (ValueError, TypeError, KeyError, OSError, IndexError, subprocess.SubprocessError) as error:
                raise SystemExit(f"mill sale check failed: {error}") from error
            print(json.dumps(result, sort_keys=True, separators=(",", ":")))
