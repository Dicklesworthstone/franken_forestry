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
        cases = []
        for whole, dated in zip(report["full_cut"]["cases"], report["receipt_pv"]["cases"], strict=True):
            closed = whole["closed"]
            least, win = whole["minimum_collection"], whole["first_harvest"]
            current = least if whole["status"] == "feasible_now" else None
            if current is not None:
                if first[closed]["first_complete"] is None:
                    first[closed]["first_complete"] = when
                if current["comparison"]["outcome"] == "harvest" and first[closed]["first_harvest"] is None:
                    first[closed]["first_harvest"] = when
            cases.append(dict(closed=closed, status=whole["status"],
                              best_dated=plan(dated), best_complete_now=plan(current),
                              extra_for_complete_cents=least and least["additional_day0_cents"],
                              extra_for_harvest_cents=win and win["additional_day0_cents"],
                              complete_by_buyer_cents=collections(least),
                              harvest_by_buyer_cents=collections(win)))
        snapshots.append(dict(when=when, buyers=balances, cases=cases,
                              terms=checked["terms"], report_sha256=checked["report_sha256"]))
    return dict(scope="Sim independent cuts at fixed prices, roads and relative dates. "
                      "No standing inventory carry, waiting costs, dispatch or book changes.",
                fa_revision=source["fa_revision"], prior_report_sha256=source["report_sha256"],
                prior_terms=source["terms"], prior_choice=choice, first=list(first.values()),
                snapshots=snapshots)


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
