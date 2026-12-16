"""Replay a second independent Sim cut at each prior collection boundary."""
import json
from pathlib import Path
import subprocess

from stand_cash_fa import require


def openings(buyers):
    # Prior invoices consume credit before EVEN a day-one receipt can release
    # it. A single snapshot after each whole day avoids intra-day assumptions.
    states = {b["debtor"]: b for b in buyers}
    changes = {}
    for buyer in buyers:
        for event in buyer["collections"]:
            changes.setdefault(event["day"], {})[buyer["debtor"]] = event
    for day in [None, *sorted(changes)]:
        states.update(changes.get(day, {}))
        accounts = []
        for b in buyers:
            state = states[b["debtor"]]
            principal = state["prior_cents"] + state["new_cents"]
            held = state["held_cents"]
            require(principal + held + state["room_cents"] == b["limit_cents"], "opening drift")
            accounts.append(dict(debtor=b["debtor"], mills=b["mills"], limit_cents=b["limit_cents"],
                                 principal_cents=principal, held_cents=held, room_cents=state["room_cents"]))
        yield dict(day=1 if day is None else day,
                   phase="after_invoices" if day is None else "after_collections"), accounts


def plan(case):
    if case is None:
        return None
    comparison = case["comparison"]
    return dict(assigned_tonnes={m["mill"]: m["assigned_tonnes"] for m in case["mills"]},
                shipped_tonnes=case["shipped_tonnes"], invoiced_cents=case["invoiced_cents"],
                outcome=comparison["outcome"],
                guarded_difference_cents=comparison["guarded_difference_cents"])


def collections(case):
    if case is None:
        return None
    return {row["debtor"]: row["additional_day0_cents"] for row in case["buyers"]}


def owner_at(prior, funds, when):
    # Ring-fence every first-cut outlay. Neither an older buyer payment nor
    # an anticipated receipt from this cut can pay for the next one.
    first = prior["funding"]["harvest"]
    received = sum(row["received_cents"] for row in prior["calendar"]
                   if row["day"] < when["day"] or
                   (row["day"] == when["day"] and when["phase"] == "after_collections"))
    return dict(collected_cents=received, first_outlays_cents=first["outlays_cents"],
                first_required_cents=first["required_cents"],
                second_opening_cents=funds["opening_cents"] + received - first["outlays_cents"])


def combined_funding(owner, opening, current, audited):
    # The second arm's required opening already includes the shared floor.
    # A later payment cannot repair a shortfall earlier in the first cut.
    result = {}
    for arm in ("harvest", "hold"):
        need = audited[arm]["required_cents"]
        joint = max(owner["first_required_cents"],
                    owner["first_outlays_cents"] - owner["collected_cents"] + need)
        result[arm] = dict(second_required_cents=need, joint_required_cents=joint,
                           shortfall_cents=max(0, joint-opening), funded=joint <= opening)
    choice = current["comparison"]["outcome"]
    result["funded_choice"] = choice if choice in result and result[choice]["funded"] else None
    return result


def run(native, audit, exe, args):
    if len(args) < 8 or args[1] not in ("nominal", "receipt_pv") or args[2] != "--mills":
        raise ValueError("expected PRIOR.json nominal|receipt_pv --mills TRUCKS QUEUE BPS FREIGHT BID...")
    path, choice, *terms = args
    require(all(not s.startswith("--") or s == "--roads" for s in terms[1:])
            and terms.count("--roads") <= 1, "supply only bids and optional roads")
    split = terms.index("--roads") if "--roads" in terms else len(terms)
    source = audit(native, Path(path).read_bytes())
    prior = next((c for c in source["cases"] if c["closed"] is None and c["choice"] == choice), None)
    require(prior is not None and prior.get("buyers"), "prior case requires audited buyer limits")
    buyers = prior["buyers"]
    mills = sorted(m for b in buyers for m in b["mills"])
    require(sorted(s.split(":")[0] for s in terms[5:split]) == mills, "changed mill roster")
    first = {m: dict(closed=m, first_complete=None, first_harvest=None) for m in [None, *mills]}
    funds = source.get("funds")
    if funds is not None:
        for row in first.values():
            row.update(first_funded_complete=None, first_funded_harvest=None)
        # Request audited requirements on the same basis for every replay.
        # Each cash verdict below uses the combined outlays, not this baseline.
        terms[1:1] = ["--funds", str(funds["opening_cents"]), str(funds["floor_cents"])]
        split += 3
    snapshots = []
    for when, balances in openings(buyers):
        # These are alternative openings, never cumulative cash. Keep later
        # payments out of this snapshot and never turn a holdback into principal.
        limits = [f"{b['debtor']}:{b['limit_cents']}:{b['principal_cents']}:{b['held_cents']}"
                  f":0:0:0:{'+'.join(b['mills'])}" for b in balances]
        cmd = [exe, *terms[:split], "--full-cut", "--debtors", *limits, *terms[split:]]
        result = subprocess.run(cmd, capture_output=True, timeout=120)
        require(result.returncode == 0, "next-cut bids or route replay refused")
        checked = audit(native, result.stdout)
        report = json.loads(result.stdout)
        owner = owner_at(prior, funds, when) if funds is not None else None
        if owner is not None:
            require(checked["funds"] == funds, "owner terms changed")
            complete = {c["closed"]: c["funding"] for c in checked["cases"]
                        if c["choice"] == "minimum_collection"}
        cases = []
        for whole, dated in zip(report["full_cut"]["cases"], report["receipt_pv"]["cases"], strict=True):
            closed = whole["closed"]
            least, win = whole["minimum_collection"], whole["first_harvest"]
            current = least if whole["status"] == "feasible_now" else None
            sale = plan(current)
            if current is not None:
                if first[closed]["first_complete"] is None:
                    first[closed]["first_complete"] = when
                if current["comparison"]["outcome"] == "harvest" and first[closed]["first_harvest"] is None:
                    first[closed]["first_harvest"] = when
                if owner is not None:
                    cash = combined_funding(owner, funds["opening_cents"], current, complete[closed])
                    sale["funding"] = cash
                    if cash["harvest"]["funded"] and first[closed]["first_funded_complete"] is None:
                        first[closed]["first_funded_complete"] = when
                    if cash["funded_choice"] == "harvest" and first[closed]["first_funded_harvest"] is None:
                        first[closed]["first_funded_harvest"] = when
            cases.append(dict(closed=closed, status=whole["status"],
                              best_dated=plan(dated), best_complete_now=sale,
                              extra_for_complete_cents=least and least["additional_day0_cents"],
                              extra_for_harvest_cents=win and win["additional_day0_cents"],
                              complete_by_buyer_cents=collections(least),
                              harvest_by_buyer_cents=collections(win)))
        snapshots.append(dict(when=when, buyers=balances, cases=cases,
                              terms=checked["terms"], report_sha256=checked["report_sha256"]))
        if owner is not None:
            snapshots[-1]["owner"] = owner
    answer = dict(scope="Sim independent cuts at fixed prices, roads and relative dates. "
                        "No standing inventory carry, waiting costs, dispatch or book changes.",
                  fa_revision=source["fa_revision"], prior_report_sha256=source["report_sha256"],
                  prior_terms=source["terms"], prior_choice=choice, first=list(first.values()),
                  snapshots=snapshots)
    if funds is not None:
        answer["funds"] = funds
        answer["scope"] += (" Reserve all first-cut bills. Only collected new timber receipts "
                            "add owner cash. One shared floor across both cuts.")
    return answer


def check(native, audit, exe, root):
    prior = root / "previous sale.json"
    offers = "--mills 43 10 1000 2 A:370:10:3200:61 B:320:10:3200:730".split()
    args = [str(prior), "nominal", *offers]

    def seed(bids):
        raw = subprocess.check_output([exe, "--mills", "43", "10", "1000", "2", *bids.split()])
        prior.write_bytes(raw)
        return raw

    raw = seed("A:320:10:3200:1 B:320:10:0:61 --debtors P:1120000:160000:0:160000:0:61:A+B")
    answer = run(native, audit, exe, args)
    require(prior.read_bytes() == raw, "changed prior file")
    initial, paid, final = answer["snapshots"]
    require([s["when"] for s in answer["snapshots"]] == [
        dict(day=1, phase="after_invoices"), dict(day=1, phase="after_collections"),
        dict(day=61, phase="after_collections")], "wrong payment order")
    require(answer["first"] == [
        dict(closed=None, first_complete=paid["when"], first_harvest=final["when"]),
        dict(closed="A", first_complete=paid["when"], first_harvest=None),
        dict(closed="B", first_complete=final["when"], first_harvest=final["when"]),
    ], "closure timing")
    for row, room in zip(answer["snapshots"], [0, 960000, 1120000], strict=True):
        require(row["buyers"][0]["room_cents"] == room, "incorrect available credit")
        direct = json.loads(subprocess.check_output(
            [exe, *offers, "--full-cut", "--debtors", f"P:1120000:{1120000-room}:0:0:0:0:A+B"]))
        for case, reference in zip(row["cases"], direct["full_cut"]["cases"], strict=True):
            # Enumerate all complete integer mixes with no credit acceleration.
            closed = case["closed"]
            valid = [a for a in range(3201) if (closed != "A" or a == 0)
                     and (closed != "B" or a == 3200) and 300*3200 + 50*a <= room]
            current = case["best_complete_now"]
            require(bool(valid) == (current is not None), "unexpected complete sale")
            if valid:
                require(current["assigned_tonnes"]["A"] == max(valid)
                        and current == plan(reference["minimum_collection"]), "wrong full assignment")
    require(initial["cases"][0]["extra_for_complete_cents"] == 960000
            and paid["cases"][0]["harvest_by_buyer_cents"] == {"P": 55650}
            and paid["cases"][0]["best_complete_now"]["outcome"] == "hold"
            and final["cases"][0]["best_complete_now"]["outcome"] == "harvest",
            "conditional collection threshold")
    print("NEXT CUT PASS room=0,960000,1120000 complete=day1 harvest=day61 "
          "earlier=55650 closures=2 direct=9 mixes=28809")

    bad = [args[:-1], [str(prior), "receipt_pv", *offers], [*args, "--debtors", "P:1:0:0:0:0:0:A+B"],
           [*args, "--receipt-pv"], [*args, "--full-cut"], [*args[:-1], "C:320:10:3200:61"]]
    doc = json.loads(raw)
    doc["cases"][0]["exposure"]["buyers"][0]["subsequent_collections"][0]["room_cents"] += 1
    altered = root / "wrong balance.json"
    altered.write_text(json.dumps(doc))
    bad.append([str(altered), *args[1:]])
    drift = json.loads(raw)
    drift["inputs"]["annual_bps"] += 1
    stale = root / "stale terms.json"
    stale.write_text(json.dumps(drift))
    bad.append([str(stale), *args[1:]])
    for command in bad:
        try:
            run(native, audit, exe, command)
        except ValueError:
            continue
        raise ValueError("accepted inconsistent prior or next terms")
    print(f"NEXT CUT REFUSED {len(bad)} stale or conflicting inputs")

    # Principal can be accelerated conditionally, a holdback cannot. A known
    # receipt at day 7 frees the last cent. No receipt is inferred when open.
    seed("A:320:10:0:1 --receipt-pv --debtors P:960000:0:1:0:1:7:A")
    single = "--mills 43 10 1000 2 A:320:10:3200:61".split()
    held = run(native, audit, exe, [str(prior), "receipt_pv", *single])
    require(held["first"][0]["first_complete"] == dict(day=7, phase="after_collections")
            and held["snapshots"][0]["cases"][0]["status"] == "buyer_limit", "early release")
    seed("A:320:10:3200:open --debtors P:960000:0:0:0:0:0:A")
    unpaid = run(native, audit, exe, [str(prior), "nominal", *single])
    require(len(unpaid["snapshots"]) == 1 and unpaid["first"][0]["first_complete"] is None
            and unpaid["snapshots"][0]["cases"][0]["extra_for_complete_cents"] == 960000,
            "open invoice was treated as cash")
    print("NEXT CUT BOUNDARY PASS held=1 released=7 unpaid=960000")
    check_owner(native, audit, exe, prior, offers)


def check_owner(native, audit, exe, prior, offers):
    def replay(opening, bids, choice="nominal"):
        raw = subprocess.check_output([exe, "--mills", "--funds", str(opening), "100",
                                       "43", "10", "1000", "2", *bids.split()], timeout=120)
        prior.write_bytes(raw)
        result = run(native, audit, exe, [str(prior), choice, *offers])
        require(prior.read_bytes() == raw, "mutated owner inputs")
        return result

    bids = ("A:370:10:1200:1 B:320:10:3200:61 --debtors "
            "P:2000000:110000:0:110000:0:1:A Q:2000000:0:1:0:1:7:B")
    answer = replay(1050099, bids)
    start, paid, held, end = answer["snapshots"]
    require([s["owner"]["collected_cents"] for s in answer["snapshots"]] == [0, 420000, 420000, 1020000]
            and [s["owner"]["second_opening_cents"] for s in answer["snapshots"]]
            == [280099, 700099, 700099, 1300099], "spent old cash, holdback or future sale")
    require(paid["buyers"][0]["room_cents"] == 2000000
            and held["buyers"][1]["room_cents"] == paid["buyers"][1]["room_cents"] + 1,
            "buyer credit did not recover")
    for snapshot, deficit in zip(answer["snapshots"], [420001, 1, 1, 0], strict=True):
        cash = snapshot["cases"][0]["best_complete_now"]["funding"]
        require(cash["harvest"]["shortfall_cents"] == deficit
                and cash["funded_choice"] == (None if deficit else "harvest"), "wrong joint funding")
    all_open, no_a, no_b = answer["first"]
    require(all_open["first_harvest"] == start["when"] and no_a["first_funded_harvest"] is None
            and all_open["first_funded_harvest"] == no_b["first_funded_harvest"] == end["when"]
            and no_a["first_funded_complete"] == end["when"], "wrong funded closure dates")
    exact = replay(1050100, bids)
    require(exact["first"][0]["first_funded_harvest"] == paid["when"], "lost exact cent")
    print("OWNER NEXT PASS collected=0,420000,420000,1020000 gaps=420001,1,1,0 "
          "credit_day=1 funded_day=61 plus_one_cent_day=1 closures=2")

    tied = ("A:320:10:3200:730 B:400:50:3200:61 --receipt-pv "
            "--debtors P:2400000:0:0:0:0:0:A+B")
    historical = replay(700099, tied, "receipt_pv")
    last = historical["snapshots"][-1]
    require(last["when"]["day"] == 61 and last["owner"]["second_opening_cents"] == 890099
            and last["cases"][0]["best_complete_now"]["funding"]["harvest"]["shortfall_cents"] == 1
            and historical["first"][0]["first_funded_complete"] is None,
            "later cash repaired a historical breach")
    unpaid = replay(1050099, bids.replace("3200:61", "3200:open"))
    require(unpaid["first"][0]["first_funded_harvest"] is None
            and unpaid["snapshots"][-1]["owner"]["collected_cents"] == 420000,
            "spent an uncollected invoice")
    print("OWNER NEXT PASS dated=61 historical_gap=1 unpaid=600000")
