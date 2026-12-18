"""Replay a second independent Sim cut at each prior collection boundary."""
import json
import subprocess
from pathlib import Path

import early_collection
from stand_cash_fa import require


def assignment(selector):
    """A first-sale policy and, optionally, the mill closed on that sale."""
    policy, sep, closed = selector.partition(":")
    require(policy in ("nominal", "receipt_pv"), "expected nominal or receipt_pv with optional :MILL")
    if not sep:
        return policy, None
    # Match episode_value's Bid names. The second cut has its own closure.
    require(closed.isascii() and closed.isalnum() and len(closed) <= 32 and closed != "landing",
            "invalid first-sale mill")
    return policy, closed


def select_sale(rows, selector):
    """Invoice IDs can repeat in other assignments from the same report."""
    policy, closed = assignment(selector)
    matches = [c for c in rows if c["choice"] == policy and c["closed"] == closed]
    require(len(matches) == 1, "missing or repeated prior assignment")
    return matches[0]


def delivery_case(doc, selector):
    policy, closed = assignment(selector)
    section = doc if policy == "nominal" else doc.get(policy, {})
    require(isinstance(section, dict) and isinstance(section.get("cases", []), list)
            and all(isinstance(c, dict) and "closed" in c for c in section.get("cases", [])),
            "invalid prior delivery cases")
    matches = [c for c in section.get("cases", []) if c["closed"] == closed]
    require(len(matches) == 1, "missing or repeated prior delivery case")
    return matches[0]


def openings(buyers, deadline=None):
    # Prior invoices consume credit before EVEN a day-one receipt can release
    # it. A single snapshot after each whole day avoids intra-day assumptions.
    states = {b["debtor"]: b for b in buyers}
    changes = {}
    for buyer in buyers:
        for event in buyer["collections"]:
            changes.setdefault(event["day"], {})[buyer["debtor"]] = event
    if deadline is not None:
        # Also price the requested day when no buyer moved that day.
        changes.setdefault(deadline, {})
    for day in [None, *sorted(changes)]:
        if day is not None and deadline is not None and day > deadline:
            break
        states.update(changes.get(day, {}))
        accounts = []
        for b in buyers:
            state = states[b["debtor"]]
            principal = state["prior_cents"] + state["new_cents"]
            held = state["held_cents"]
            require(principal + held + state["room_cents"] == b["limit_cents"], "opening drift")
            accounts.append({"debtor": b["debtor"], "mills": b["mills"], "limit_cents": b["limit_cents"],
                                 "principal_cents": principal, "held_cents": held, "room_cents": state["room_cents"]})
        yield {"day": 1 if day is None else day,
                   "phase": "after_invoices" if day is None else "after_collections"}, accounts


def plan(case):
    if case is None:
        return None
    comparison = case["comparison"]
    return {"assigned_tonnes": {m["mill"]: m["assigned_tonnes"] for m in case["mills"]},
                "shipped_tonnes": case["shipped_tonnes"], "invoiced_cents": case["invoiced_cents"],
                "outcome": comparison["outcome"],
                "guarded_difference_cents": comparison["guarded_difference_cents"]}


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
    # Bills precede receipts even on the proposed payment date. A future
    # trough can still be avoided by collecting earlier, a past one cannot.
    low = min(value for day, value in prior["cash_troughs"] if day <= when["day"])
    return {"collected_cents": received, "first_outlays_cents": first["outlays_cents"],
                "first_required_cents": first["required_cents"],
                "required_through_cents": funds["opening_cents"] + funds["floor_cents"] - low,
                "second_opening_cents": funds["opening_cents"] + received - first["outlays_cents"]}


def combined_funding(owner, opening, current, audited):
    # The second arm's required opening already includes the shared floor.
    # A later payment cannot repair a shortfall earlier in the first cut.
    result = {}
    for arm in ("harvest", "hold"):
        need = audited[arm]["required_cents"]
        joint = max(owner["first_required_cents"],
                    owner["first_outlays_cents"] - owner["collected_cents"] + need)
        result[arm] = {"second_required_cents": need, "joint_required_cents": joint,
                           "shortfall_cents": max(0, joint-opening), "funded": joint <= opening}
    choice = current["comparison"]["outcome"]
    result["funded_choice"] = choice if choice in result and result[choice]["funded"] else None
    return result


def after_payment(owner, paid):
    return dict(owner, collected_cents=owner["collected_cents"] + paid,
                first_required_cents=owner["required_through_cents"])


def automatic(whole, owner, opening, by_case):
    require(whole["status"] == "feasible_now", "conditional sale still short of credit")
    selected = whole["minimum_collection"]
    actual = plan(selected)
    funding = by_case["minimum_collection", whole["closed"]]
    actual["funding"] = combined_funding(owner, opening, selected, funding)
    return actual


def early_payment(model, balances, items, owner, opening, target, funding, closed, price):
    if target is None:
        return None
    cash = max(0, funding["harvest"]["required_cents"] - owner["second_opening_cents"])
    past = max(0, owner["required_through_cents"] - opening)
    proposal = early_collection.allocate(items, collections(target), cash, past)
    proposal["target"] = plan(target)
    if proposal["status"] != "conditional":
        return proposal

    # The payment covers these fixed tonnes, but a newly affordable higher
    # bid can change both the selected mill and how long we wait for cash.
    adjusted = early_collection.apply(model, balances, items, proposal, target)
    paid = proposal["payment_cents"]
    revised = after_payment(owner, paid)
    require(combined_funding(revised, opening, target, funding)["harvest"]["funded"],
            "conditional sale still short of cash")
    report, checked, by_case = price(adjusted)
    whole = next(c for c in report["full_cut"]["cases"] if c["closed"] == closed)
    actual = automatic(whole, revised, opening, by_case)
    proposal["replay"] = {"terms": checked["terms"], "report_sha256": checked["report_sha256"],
                              "second_opening_cents": owner["second_opening_cents"] + paid,
                              "room_by_buyer_cents": {b["debtor"]: b["room_cents"] for b in adjusted},
                              "changed": actual["assigned_tonnes"] != proposal["target"]["assigned_tonnes"],
                              "selected": actual}
    return proposal


def cheapest_complete(model, balances, items, owner, funds, checked, whole, early, price):
    original = early["complete"]
    if original is None or original["status"] == "past_cash_gap":
        return None
    closed = whole["closed"]
    outlets = checked["outlets"].copy()
    if closed is not None:
        _, rate, day = outlets[closed]
        outlets[closed] = (0, rate, day)
    result = early_collection.minimum_funded(
        original["target"]["shipped_tonnes"], outlets, checked["bills"], balances, items,
        owner["second_opening_cents"] - funds["floor_cents"])
    if result is None:
        require(original["payment_cents"] is None, "lost funded assignment")
        return None
    amount, loads = result
    # Prefer the original highest-value complete sale on a minimum-payment tie.
    if original["payment_cents"] is not None:
        require(amount <= original["payment_cents"], "minimum exceeds known payment")
        if amount == original["payment_cents"]:
            return original
    # Cap the mills at exactly the proposed loads, then ask the real paired
    # scorer and FA reconciler to witness this assignment. The automatic
    # re-selection in early_payment always restores the original capacities.
    report, witness, by_case = price(balances, loads)
    fixed = next(row["minimum_collection"] for row in report["full_cut"]["cases"]
                 if row["closed"] == closed)
    require(fixed and plan(fixed)["assigned_tonnes"] == loads, "different funded assignment")
    proposal = early_payment(model, balances, items, owner, funds["opening_cents"], fixed,
                             by_case["minimum_collection", closed], closed, price)
    require(proposal["payment_cents"] == amount, "native funded threshold differs")
    proposal["fixed_load_report_sha256"] = witness["report_sha256"]
    return proposal


def cheapest_harvest(model, balances, items, owner, funds, whole, early, by_case, price):
    win = whole.get("funded_harvest")
    cheapest = early["minimum_funded"]
    known = [p["payment_cents"] for p in early.values()
             if p and p["payment_cents"] is not None and p["target"]["outcome"] == "harvest"]
    if win is None:
        require(not known, "missing known funded harvest")
        return None
    closed = whole["closed"]
    amount = win["payment_cents"]
    require(cheapest and cheapest["payment_cents"] <= amount and all(amount <= n for n in known),
            "funded harvest outside known bounds")
    proposal = early_payment(model, balances, items, owner, funds["opening_cents"], win["plan"],
                             by_case["funded_harvest", closed], closed, price)
    require(proposal["payment_cents"] == amount, "unreconciled harvest payment")
    below = win["one_cent_below"]
    if below is not None:
        # The independent minimum over all deliveries says exactly when
        # the smaller budget must have a feasible (non-winning) witness.
        require((below["plan"] is None) == (amount == cheapest["payment_cents"]),
                "missing or impossible funded boundary")
    proposal["one_cent_below"] = below and {"budget_cents": below["budget_cents"], "plan": plan(below["plan"])}
    return proposal


def dispatch_needs(rows, by_case, owner, balances):
    # Recompute credit on the original openings even for a candidate
    # scored after collection. Its native *remaining* shortage is zero.
    room = {b["debtor"]: b["room_cents"] for b in balances}
    plans = []
    for row in rows:
        target = row["funded_harvest"]["plan"]
        credit = {b["debtor"]: max(0, b["new_invoice_cents"] - room[b["debtor"]]) for b in target["buyers"]}
        funding = by_case["funded_harvest", row["closed"]]
        cash = max(0, funding["harvest"]["required_cents"] - owner["second_opening_cents"])
        plans.append({"closed": row["closed"], "target": plan(target),
                      "credit_by_buyer_cents": credit, "cash_cents": cash})
    return plans


def winning_edge(row, adjusted, audit, spendable, balances, price):
    """Find adjacent losing and winning loads using the native paired scorer.

    Between two survivors the discounted receipts are affine in one load.
    The forest, requirements and bills stay fixed, with one final rounding.
    Thus the strict win is an interval ending at the higher-value outlet.
    """
    closed = row["closed"]
    full = row["funded_harvest"]
    good = plan(full["plan"])
    # Often the native search has already located the boundary.
    if full["one_cent_below"] and full["one_cent_below"]["plan"]:
        bad = plan(full["one_cent_below"]["plan"])
    elif row["one_cent_below"]:
        good = plan(row["first_harvest"])
        bad = plan(row["one_cent_below"]["plan"])
    else:
        # Credit and bills admit this pair, but the zero-extra-payment
        # replay rejected every affordable split. Take one as a witness.
        outlets = audit["outlets"].copy()
        _, rate, day = outlets[closed]
        outlets[closed] = (0, rate, day)
        trial = early_collection.minimum_funded(
            good["shipped_tonnes"], outlets, audit["bills"], adjusted, [], spendable)
        require(trial is not None and trial[0] == 0, "missing feasible losing split")
        bad = fixed_comparison(price, balances, closed, trial[1])
    require(bad["outcome"] in ("hold", "overlap") and good["outcome"] == "harvest",
            "unresolved winning edge")
    a, b = sorted(audit["outlets"].keys() - {closed})
    if good["assigned_tonnes"][a] < bad["assigned_tonnes"][a]:
        a, b = b, a
    lo, hi = bad["assigned_tonnes"][a], good["assigned_tonnes"][a]
    require(lo < hi, "identical winning and losing loads")
    while hi-lo > 1:
        mid = (lo+hi)//2
        loads = {a: mid, b: good["shipped_tonnes"]-mid, closed: 0}
        witness = fixed_comparison(price, balances, closed, loads)
        if witness["outcome"] == "harvest":
            hi, good = mid, witness
        else:
            lo, bad = mid, witness
    return {"closed": closed, "mill": a, "minimum_tonnes": hi,
            "winning_lower_cents": good["guarded_difference_cents"]["lower"],
            "one_tonne_less_lower_cents": bad["guarded_difference_cents"]["lower"]}


def fixed_comparison(price, balances, closed, loads):
    report, _, _ = price(balances, loads)
    row = next(r for r in report["full_cut"]["cases"] if r["closed"] == closed)
    result = plan(row["minimum_collection"])
    require(result and result["assigned_tonnes"] == loads, "changed boundary loads")
    return result


def coordinate(model, balances, items, owner, audit, rows, by_case, plans, offer, bound, price):
    """Tighten the lower bound only when a native replay disproves a split.

    Every rejected surviving pair gives one new permanent load floor.
    A surviving pair also works with all mills open. At most three
    refinements are possible, even when the first two fail together.
    """
    cut = plans[0]["target"]["shipped_tonnes"]
    original = offer["payment_cents"]
    independent_minimum = bound
    spendable = owner["second_opening_cents"] - audit["funds"]["floor_cents"]
    wins, edges, trials = {}, [], []
    while True:
        result = early_collection.minimum_cover(
            cut, audit["outlets"], audit["bills"], balances, items, spendable, wins, bound, original)
        require(result is not None, "lost the funded independent plans")
        bound, credit = result
        if bound == original:
            break

        trial = early_collection.allocate(items, credit, bound, 0)
        adjusted = early_collection.apply(model, balances, items, trial)
        carry = {"prior_outlays_cents": owner["first_outlays_cents"],
                 "prior_receipts_cents": owner["collected_cents"] + bound,
                 "buyers": [{"debtor": b["debtor"], "open_timber_cents": 0} for b in balances]}
        alternative, witness, funding = price(adjusted, carry=carry)
        candidates = alternative["full_cut"]["cases"]
        rejected = [r["closed"] for r in candidates if r["funded_harvest"] is None]
        trials.append({"report_sha256": witness["report_sha256"], "payment_cents": bound,
                       "rejected_closures": rejected})
        if not rejected:
            require(all(r["funded_harvest"]["payment_cents"] == 0 for r in candidates),
                    "second collection required")
            rows, by_case = candidates, funding
            plans = dispatch_needs(rows, by_case, owner, balances)
            offer = early_collection.cover_plans(items, plans)
            require(offer["payment_cents"] == bound, "irreproducible coordinated payment")
            break
        require(any(c is not None for c in rejected), "lost the all-open fallback")
        for row in rows:
            closed = row["closed"]
            if closed is None or closed not in rejected:
                continue
            require(closed not in wins, "native comparison contradicts the winning interval")
            edge = winning_edge(row, adjusted, audit, spendable+bound, balances, price)
            wins[closed] = {edge["mill"]: edge["minimum_tonnes"]}
            edges.append(edge)

    if trials:
        offer["bound_trial"] = trials[0]
        offer["further_trials"] = trials[1:]
    offer["winning_edges"] = edges
    if bound > independent_minimum:
        floors = early_collection.split_floors(cut, audit["outlets"], audit["bills"], spendable+bound-1, wins)
        credit = floors and early_collection.survivor_credit(cut, audit["outlets"], balances, items, floors)
        require(credit is None or sum(credit.values()) >= bound, "smaller payment still feasible")
        offer["one_cent_below"] = {"budget_cents": bound-1, "minimum_credit_by_buyer_cents": credit,
                                   "reason": "no_funded_split" if credit is None else "buyer_credit"}
    return rows, by_case, plans, offer, bound


def contingency(model, balances, items, owner, opening, priced, price):
    """Collect once before learning which, if any, mill closes."""
    report, audit, by_case = priced
    rows = report["full_cut"]["cases"]
    blocked = [row["closed"] for row in rows if not row.get("funded_harvest")]
    if blocked:
        past = max(0, owner["required_through_cents"] - opening)
        return {"status": "past_cash_gap" if past else "unavailable", "past_gap_cents": past,
                "blocked_closures": blocked, "payments": [], "payment_cents": None}

    independent = {r["closed"]: r["funded_harvest"]["payment_cents"] for r in rows}
    plans = dispatch_needs(rows, by_case, owner, balances)
    offer = early_collection.cover_plans(items, plans)
    original = offer["payment_cents"]
    bound = max(independent.values())
    # With two mills each closure forces the entire cut to the survivor.
    # Those two loads also bound every open split's buyer and cash needs.
    if len(rows) == 3:
        bound = max(bound, offer["credit_cents"])
    elif len(rows) == 4 and original > bound:
        rows, by_case, plans, offer, bound = coordinate(
            model, balances, items, owner, audit, rows, by_case, plans, offer, bound, price)

    paid = offer["payment_cents"]
    require(paid is not None and paid == bound, "inconsistent closure payment")
    if not paid:
        offer["one_cent_below"] = None
    elif paid == max(independent.values()):
        offer["one_cent_below"] = {"budget_cents": paid-1, "reason": "independent_harvest",
                                   "blocked_closures": [m for m, n in independent.items() if n == paid]}
    elif len(rows) == 3:
        offer["one_cent_below"] = {"budget_cents": paid-1, "reason": "buyer_credit",
                                   "minimum_credit_by_buyer_cents": offer["credit_by_buyer_cents"]}
    offer.update(lower_bound_cents=bound, minimum_proven=paid == bound,
                 fixed_menu_cents=original, saving_cents=original-paid, plans=plans)
    revised = after_payment(owner, paid)
    adjusted = None
    for row, entry in zip(rows, plans, strict=True):
        entry["independent_payment_cents"] = independent[entry["closed"]]
        target = row["funded_harvest"]["plan"]
        checked = early_collection.apply(model, balances, items, offer, target)
        require(adjusted is None or adjusted == checked, "payment depends on closure")
        adjusted = checked
        funding = by_case["funded_harvest", entry["closed"]]
        entry["funding"] = combined_funding(revised, opening, target, funding)
        require(entry["funding"]["funded_choice"] == "harvest", "unfunded fallback")

    # Reopen all bid capacities on the same, once-adjusted buyer balances.
    replay, checked, funding = price(adjusted) if paid else priced
    for row, entry in zip(replay["full_cut"]["cases"], plans, strict=True):
        require(row["closed"] == entry["closed"], "different closure on replay")
        selected = automatic(row, revised, opening, funding)
        entry.update(automatic=selected, changed=selected["assigned_tonnes"] != entry["target"]["assigned_tonnes"])
    offer["replay"] = {
        "terms": checked["terms"], "report_sha256": checked["report_sha256"],
        "second_opening_cents": owner["second_opening_cents"] + paid,
        "room_by_buyer_cents": {b["debtor"]: b["room_cents"] for b in adjusted},
        "automatic_funded": all(p["automatic"]["funding"]["funded_choice"] == "harvest" for p in plans),
    }
    return offer


def by_day(prior, funds, snapshots, deadline):
    """Between buyer events the loads and payment are fixed. A past
    breach is irreversible, including a bill due on the collection day.
    The last snapshot also checks the deadline even without a buyer event.
    """
    missed = min((day for day, cash in prior["cash_troughs"] if cash < funds["floor_cents"]), default=None)
    end = min(deadline, missed-1) if missed is not None else deadline
    events = {e["day"] for buyer in prior["buyers"] for e in buyer["collections"]}
    changes = snapshots if deadline in events else snapshots[:-1]

    def compare(j):
        windows = []
        for i, snapshot in enumerate(changes):
            start = snapshot["when"]
            if start["day"] > end:
                break
            offer = (snapshot["contingency"] if j is None else
                     snapshot["cases"][j]["early_payment"]["minimum_harvest"])
            if offer is None or offer["payment_cents"] is None:
                continue
            until = changes[i+1]["when"]["day"] if i+1 < len(changes) else end+1
            last = (start if until == start["day"] else
                    {"day": min(until-1, end), "phase": "after_collections"})
            window = {"from": start, "through": last, "payment_cents": offer["payment_cents"]}
            if j is None:
                window.update(lower_bound_cents=offer["lower_bound_cents"], minimum_proven=offer["minimum_proven"],
                              saving_cents=offer["saving_cents"])
            else:
                window["assigned_tonnes"] = offer["target"]["assigned_tonnes"]
            windows.append(window)
        cheapest = min(windows, key=lambda w: w["payment_cents"], default=None)
        issue = snapshots[0]["when"]
        now = windows[0]["payment_cents"] if windows and windows[0]["from"] == issue else None
        if cheapest is None:
            status = "unavailable"
        elif cheapest["payment_cents"]:
            status = "conditional"
        else:
            status = "ready" if cheapest["from"] == issue else "wait"
        return {"windows": windows, "least_payment": cheapest, "status": status, "at_issue_cents": now,
                "early_payment_reduction_cents": now-cheapest["payment_cents"] if now is not None else None}

    comparisons = [dict(closed=case["closed"], **compare(j)) for j, case in enumerate(snapshots[0]["cases"])]
    joint = compare(None)
    if joint["windows"]:
        joint["lower_bound_cents"] = min(w["lower_bound_cents"] for w in joint["windows"])
        joint["minimum_proven"] = joint["lower_bound_cents"] == joint["least_payment"]["payment_cents"]
    return {"day": deadline, "first_missed_bill_day": missed if missed is not None and missed <= deadline else None,
            "cases": comparisons, "contingency": joint}


def parse(args):
    deadline = None
    if args[2:3] == ["--by-day"]:
        require(len(args) >= 4 and args[3].isascii() and args[3].isdecimal()
                and 1 <= int(args[3]) <= 730, "invalid dispatch day")
        deadline = int(args[3])
        args = [*args[:2], *args[4:]]
    if len(args) < 8 or args[2] != "--mills":
        raise ValueError("expected PRIOR.json nominal[:MILL]|receipt_pv[:MILL] [--by-day DAY] --mills TRUCKS QUEUE BPS FREIGHT BID...")
    path, choice, *terms = args
    _, closed = assignment(choice)
    require(all(not s.startswith("--") or s == "--roads" for s in terms[1:])
            and terms.count("--roads") <= 1, "supply only bids and optional roads")
    end = terms.index("--roads") if "--roads" in terms else len(terms)
    require(closed is None or any(bid.startswith(closed + ":") for bid in terms[5:end]),
            "first-sale mill missing from bid roster")
    return Path(path), choice, terms, deadline


def run(native, audit, exe, args):
    path, choice, terms, deadline = parse(args)
    source = audit(native, path.read_bytes(), carry=choice)
    return simulate(native, audit, exe, source, choice, terms, deadline)


def simulate(native, audit, exe, source, choice, terms, deadline=None, *, certified=None):
    terms = list(terms)
    split = terms.index("--roads") if "--roads" in terms else len(terms)
    prior = select_sale(source["cases"], choice)
    require(prior.get("buyers"), "prior case requires audited buyer limits")
    buyers = prior["buyers"]
    mills = sorted(m for b in buyers for m in b["mills"])
    require(sorted(s.split(":")[0] for s in terms[5:split]) == mills, "changed mill roster")
    first = {m: {"closed": m, "first_complete": None, "first_harvest": None} for m in [None, *mills]}
    funds = source.get("funds")
    require(deadline is None or funds is not None, "dispatch deadline requires prior owner funding")
    if funds is not None:
        for row in first.values():
            row.update(first_funded_complete=None, first_funded_harvest=None, first_any_funded_harvest=None)
        # Request audited requirements on the same basis for every replay.
        # Each cash verdict below uses the combined outlays, not this baseline.
        terms[1:1] = ["--funds", str(funds["opening_cents"]), str(funds["floor_cents"])]
        split += 3
    # Each native run already covers every closure. Reuse it only for
    # identical debtor openings under these fixed bids and limits.
    priced = {}

    def price(balances, loads=None, carry=None):
        bids = terms[:split]
        if loads is not None:
            for i in range(split-len(mills), split):
                fields = bids[i].split(":")
                fields[-2] = str(loads[fields[0]])
                bids[i] = ":".join(fields)
        extra = []
        if carry is not None:
            extra = ["--collectible", str(carry["prior_outlays_cents"]), str(carry["prior_receipts_cents"]),
                     *(f"{b['debtor']}:{b['open_timber_cents']}" for b in carry["buyers"])]
        key = (tuple(bids), tuple(extra),
               tuple((b["debtor"], b["principal_cents"], b["held_cents"]) for b in balances))
        if key in priced:
            return priced[key]
        limits = [f"{b['debtor']}:{b['limit_cents']}:{b['principal_cents']}:{b['held_cents']}"
                  f":0:0:0:{'+'.join(b['mills'])}" for b in balances]
        cmd = [exe, *bids, "--full-cut", "--debtors", *limits, *extra, *terms[split:]]
        result = subprocess.run(cmd, capture_output=True, timeout=120, check=False)
        require(result.returncode == 0, "next-cut bids or route replay refused")
        checked = audit(native, result.stdout, dispatch=True)
        report = json.loads(result.stdout)
        require(report.get("collectible") == carry, "changed eligible timber or reserved costs")
        by_case = {}
        if funds is not None:
            require(checked["funds"] == funds, "owner terms changed")
            by_case = {(c["choice"], c["closed"]): c["funding"] for c in checked["cases"]}
        priced[key] = report, checked, by_case
        return priced[key]

    snapshots = []
    if certified is None:
        points = openings(buyers, deadline)
    else:
        require(deadline is None and funds is not None, "expected one funded balance")
        points = [(certified["when"], certified["buyers"])]
    for when, balances in points:
        owner = None
        carry = None
        if funds is not None:
            if certified is None:
                owner = owner_at(prior, funds, when)
                items = early_collection.open_items(prior, when)
            else:
                owner, items = certified["owner"], certified["items"]
            if owner["required_through_cents"] <= funds["opening_cents"]:
                carry = {
                    "prior_outlays_cents": owner["first_outlays_cents"],
                    "prior_receipts_cents": owner["collected_cents"],
                    "buyers": [{"debtor": b["debtor"], "open_timber_cents": sum(
                        i["open_cents"] for i in items if i["debtor"] == b["debtor"])} for b in balances],
                }
        priced_snapshot = price(balances, carry=carry)
        report, checked, by_case = priced_snapshot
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
                    cash = combined_funding(owner, funds["opening_cents"], current,
                                            by_case["minimum_collection", closed])
                    sale["funding"] = cash
                    if cash["harvest"]["funded"] and first[closed]["first_funded_complete"] is None:
                        first[closed]["first_funded_complete"] = when
                    if cash["funded_choice"] == "harvest" and first[closed]["first_funded_harvest"] is None:
                        first[closed]["first_funded_harvest"] = when
            cases.append({"closed": closed, "status": whole["status"],
                              "best_dated": plan(dated), "best_complete_now": sale,
                              "extra_for_complete_cents": least and least["additional_day0_cents"],
                              "extra_for_harvest_cents": win and win["additional_day0_cents"],
                              "complete_by_buyer_cents": collections(least),
                              "harvest_by_buyer_cents": collections(win)})
            if owner is not None:
                early = {}
                for name, metric in (("complete", "minimum_collection"), ("harvest", "first_harvest")):
                    if name == "harvest" and win == least:
                        early[name] = early["complete"]
                    else:
                        early[name] = early_payment(native[1], balances, items, owner, funds["opening_cents"],
                                                    whole[metric], by_case.get((metric, closed)), closed, price)
                early["minimum_funded"] = cheapest_complete(
                    native[1], balances, items, owner, funds, checked, whole, early, price)
                winner = cheapest_harvest(native[1], balances, items, owner, funds, whole, early, by_case, price)
                early["minimum_harvest"] = winner
                if winner and winner["status"] == "ready" and first[closed]["first_any_funded_harvest"] is None:
                    first[closed]["first_any_funded_harvest"] = when
                cases[-1]["early_payment"] = early
        snapshots.append({"when": when, "buyers": balances, "cases": cases,
                              "terms": checked["terms"], "report_sha256": checked["report_sha256"]})
        if owner is not None:
            snapshots[-1]["owner"] = owner
            snapshots[-1]["contingency"] = contingency(
                native[1], balances, items, owner, funds["opening_cents"], priced_snapshot, price)
    identity = {"prior_report_sha256": source["report_sha256"], "prior_terms": source["terms"],
                "prior_choice": choice}
    if prior["closed"] is not None:
        identity.update(prior_closed=prior["closed"], prior_invoiced_cents=prior["invoiced_cents"])
    if certified is not None:
        return {"scope": "Sim only at the selected first-sale balance. The proof covers aggregate timber "
                         "cash and receivables. Party allocations and dates use the supplied scenario. "
                         "All first-sale costs reserved. Further collections are separate what-ifs. "
                         "No standing inventory carry, waiting costs, dispatch or book changes.",
                "fa_revision": source["fa_revision"], **identity, "funds": funds,
                "proof": certified["proof"], "open_timber": certified["items"], "snapshot": snapshots[0]}
    answer = {"scope": "Sim independent cuts at fixed prices, roads and relative dates. "
                        "No standing inventory carry, waiting costs, dispatch or book changes.",
                  "fa_revision": source["fa_revision"], **identity, "first": list(first.values()),
                  "snapshots": snapshots}
    if funds is not None:
        answer["funds"] = funds
        answer["first_contingency_ready"] = next(
            (s["when"] for s in snapshots if s["contingency"]["status"] == "ready"), None)
        answer["scope"] += (" Reserve all first-cut bills. Only collected new timber receipts "
                            "add owner cash. One shared floor across both cuts. Early payments "
                            "are separate what-ifs before dispatch. The minimum_funded option minimizes "
                            "payment across full mixes, regardless of harvest preference. "
                            "minimum_harvest requires a strict funded win. first_any_funded_harvest "
                            "uses any winning mix with zero early payment. Replays reselect mills. "
                            "Contingency covers all displayed fallback loads with one collection. "
                            "fixed_menu_cents keeps the independent winners. one_cent_below explains "
                            "the first excluded budget. No payment is assumed or requested.")
    if deadline is not None:
        answer["by_day"] = by_day(prior, funds, snapshots, deadline)
        answer["scope"] += (" Windows include both endpoints. Least payment breaks ties on earliest "
                            "availability. All dates assume the original scheduled collections.")
    return answer


def check(native, audit, exe, root):
    check_payments()
    check_mixes()
    check_survivors()
    check_joint_budget()
    prior = root / "previous sale.json"
    offers = ["--mills", "43", "10", "1000", "2", "A:370:10:3200:61", "B:320:10:3200:730"]
    args = [str(prior), "nominal", *offers]

    def seed(bids):
        raw = subprocess.check_output([exe, "--mills", "43", "10", "1000", "2", *bids.split()])
        prior.write_bytes(raw)
        return raw

    raw = seed("A:320:10:3200:1 B:320:10:0:61 --debtors P:1120000:160000:0:160000:0:61:A+B")
    answer = run(native, audit, exe, args)
    require(prior.read_bytes() == raw, "changed prior file")
    initial, paid, final = answer["snapshots"]
    require("early_payment" not in initial["cases"][0], "invented owner budget")
    require([s["when"] for s in answer["snapshots"]] == [
        {"day": 1, "phase": "after_invoices"}, {"day": 1, "phase": "after_collections"},
        {"day": 61, "phase": "after_collections"}], "wrong payment order")
    require(answer["first"] == [
        {"closed": None, "first_complete": paid["when"], "first_harvest": final["when"]},
        {"closed": "A", "first_complete": paid["when"], "first_harvest": None},
        {"closed": "B", "first_complete": final["when"], "first_harvest": final["when"]},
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
           [str(prior), "nominal", "--by-day", "60", *offers],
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
    single = ["--mills", "43", "10", "1000", "2", "A:320:10:3200:61"]
    held = run(native, audit, exe, [str(prior), "receipt_pv", *single])
    require(held["first"][0]["first_complete"] == {"day": 7, "phase": "after_collections"}
            and held["snapshots"][0]["cases"][0]["status"] == "buyer_limit", "early release")
    seed("A:320:10:3200:open --debtors P:960000:0:0:0:0:0:A")
    unpaid = run(native, audit, exe, [str(prior), "nominal", *single])
    require(len(unpaid["snapshots"]) == 1 and unpaid["first"][0]["first_complete"] is None
            and unpaid["snapshots"][0]["cases"][0]["extra_for_complete_cents"] == 960000,
            "open invoice was treated as cash")
    print("NEXT CUT BOUNDARY PASS held=1 released=7 unpaid=960000")
    check_owner(native, audit, exe, prior, offers)


def check_payments():
    # Enumerate every possible payment on three small invoices. Two mills
    # share P and an earlier Q receipt may cover cash but never P's debt.
    from itertools import product
    count = 0
    for a, b, c in product(range(3), repeat=3):
        items = [{"invoice": i, "debtor": d, "open_cents": n}
                 for i, (d, n) in enumerate(zip("QPP", (a, b, c))) if n]
        trials = list(product(range(a+1), range(b+1), range(c+1)))
        for p, q, cash in product(range(6), range(4), range(8)):
            minimum = min((x+y+z for x, y, z in trials
                           if y+z >= p and x >= q and x+y+z >= cash), default=None)
            answer = early_collection.allocate(items, {"P": p, "Q": q}, cash, 0)
            payments = answer["payments"]
            require(answer["payment_cents"] == minimum, "wrong joint minimum")
            if minimum is None:
                require(not payments and answer["status"] == "insufficient_invoices",
                        "offered an infeasible payment")
            else:
                by_id = {i["invoice"]: i["payment_cents"] for i in payments}
                x, y, z = (by_id.get(i, 0) for i in range(3))
                require(len(by_id) == len(payments) and (x, y, z) in trials and y+z >= p
                        and x >= q and x+y+z == minimum, "invalid invoice split")
            count += 1
    for cents in (479999, 480000, 480001):
        case = early_collection.allocate([{"open_cents": cents, "debtor": "P"}],
                                         {"P": 1040000-560000}, 480000, 0)
        require(case["payment_cents"] == (None if cents < 480000 else 480000), "principal cap")
    print(f"EARLY MINIMUM PASS enumerated={count} available=479999,480000,480001")

    # Enumerate both invoice amounts, including insufficient principal.
    # Each candidate must work before we know which alternative will run.
    count = 0
    items = [{"invoice": name, "debtor": name, "open_cents": 2} for name in "PQ"]
    for p, q, r, s, a, b in product(range(4), range(4), range(4), range(4), range(6), range(6)):
        needs = [{"credit_by_buyer_cents": {"P": p, "Q": q}, "cash_cents": a},
                 {"credit_by_buyer_cents": {"P": r, "Q": s}, "cash_cents": b}]
        valid = [(x+y, x, y) for x, y in product(range(3), repeat=2)
                 if x >= p and y >= q and x+y >= a and x >= r and y >= s and x+y >= b]
        offer = early_collection.cover_plans(items, needs)
        applied = {i["debtor"]: i["payment_cents"] for i in offer["payments"]}
        if valid:
            require((offer["payment_cents"], applied.get("P", 0), applied.get("Q", 0)) in valid
                    and offer["payment_cents"] == min(valid)[0], "nonminimal contingency")
        else:
            require(offer["payment_cents"] is None and not applied, "infeasible contingency")
        count += 1
    print(f"CONTINGENCY MINIMUM PASS menus={count} payments_per_menu=9")


def check_survivors():
    from itertools import combinations, product
    from random import Random

    rng = Random(704)
    tested = feasible = 0
    for buyers in ("PPP", "PPQ", "PQR"):
        for _ in range(400):
            cut = rng.randrange(1, 9)
            outlets = {m: (rng.randrange(cut+2), rng.randrange(4), 61) for m in "ABC"}
            names = sorted(set(buyers))
            room = {b: rng.randrange(9) for b in names}
            balances = [{"debtor": b, "room_cents": room[b],
                             "mills": [m for m, d in zip("ABC", buyers) if b == d]} for b in names]
            amounts = [rng.randrange(5) for _ in names]
            items = [{"debtor": b, "open_cents": n} for b, n in zip(names, amounts) if n]
            # For each payment try every physical split for each pair.
            # Charge both invoices together if they share a debtor.
            pairs = []
            for a, b in combinations("ABC", 2):
                invoices = []
                for n in range(cut+1):
                    if n <= outlets[a][0] and cut-n <= outlets[b][0]:
                        invoices.append([sum(load*outlets[m][1] for m, load in ((a, n), (b, cut-n))
                                             if m in buyer["mills"]) for buyer in balances])
                pairs.append(invoices)
            valid = []
            for paid in product(*(range(n+1) for n in amounts)):
                limits = [room[b]+n for b, n in zip(names, paid)]
                if all(any(all(value <= cap for value, cap in zip(row, limits)) for row in pair)
                       for pair in pairs):
                    valid.append(paid)
            need = early_collection.survivor_credit(cut, outlets, balances, items)
            if valid:
                feasible += 1
                require(need is not None and tuple(need[b] for b in names) in valid
                        and sum(need.values()) == min(map(sum, valid)), "wrong survivor credit")
            else:
                require(need is None, "infeasible survivor credit")
            tested += 1
    print(f"CONTINGENCY CREDIT PASS trials={tested} feasible={feasible} debtor_counts=1,2,3")


def check_joint_budget():
    """Direct enumeration of individual cent payments and actual invoice dates."""
    from itertools import product
    from random import Random

    rng = Random(705)
    tested = feasible = 0
    for owners in ("PPP", "PQQ", "PQR"):
        for _ in range(500):
            cut = rng.randrange(1, 9)
            outlets = {m: (rng.randrange(cut//2, cut+2), rng.randrange(5), rng.randrange(1, 5))
                       for m in "ABC"}
            buyers = sorted(set(owners))
            rooms = {b: rng.randrange(12) for b in buyers}
            balances = [{"debtor": b, "room_cents": rooms[b],
                         "mills": [m for m, d in zip("ABC", owners) if d == b]} for b in buyers]
            amounts = [rng.randrange(5) for _ in buyers]
            items = [{"debtor": b, "open_cents": n} for b, n in zip(buyers, amounts) if n]
            spendable = rng.randrange(-2, 10)
            bills = [(0, rng.randrange(5)), (2, rng.randrange(6)), (4, rng.randrange(6))]
            wins, pairs = {}, []
            for closed in "ABC":
                a, b = sorted(outlets.keys() - {closed})
                favored = rng.choice((a, b))
                wins[closed] = {favored: rng.randrange(cut+1)}
                splits = []
                for n in range(cut+1):
                    tonnes = {a: n, b: cut-n}
                    if tonnes[favored] < wins[closed][favored] or any(
                            tonnes[m] > outlets[m][0] for m in tonnes):
                        continue
                    sale = {m: tonnes[m]*outlets[m][1] for m in tonnes}
                    gross = [sum(sale.get(m, 0) for m in buyer["mills"]) for buyer in balances]
                    cash = spendable
                    low = cash
                    for d in range(5):
                        cash -= sum(cost for day, cost in bills if day == d)
                        low = min(low, cash)
                        cash += sum(sale[m] for m in sale if outlets[m][2] == d)
                    splits.append((gross, low))
                pairs.append(splits)
            valid = []
            for paid in product(*(range(n+1) for n in amounts)):
                limits = [rooms[b]+n for b, n in zip(buyers, paid)]
                if all(any(low+sum(paid) >= 0 and all(v <= cap for v, cap in zip(gross, limits))
                           for gross, low in pair) for pair in pairs):
                    valid.append(paid)
            inputs = cut, outlets, bills, balances, items, spendable, wins, 0
            result = early_collection.minimum_cover(*inputs, sum(amounts))
            if not valid:
                require(result is None, "joint payment cannot cover all closures")
            else:
                feasible += 1
                amount, credit = result
                proposal = early_collection.allocate(items, credit, amount, 0)
                applied = {p["debtor"]: p["payment_cents"] for p in proposal["payments"]}
                require(tuple(applied.get(b, 0) for b in buyers) in valid
                        and amount == min(map(sum, valid))
                        and early_collection.minimum_cover(*inputs, amount-1) is None,
                        "wrong joint cash and credit boundary")
            tested += 1
    print(f"JOINT BUDGET PASS trials={tested} feasible={feasible} debtor_counts=1,2,3")


def check_mixes():
    from itertools import product
    from random import Random

    # Brute force tiny assignments AND actual per-buyer payments, without
    # using the shortage formula or any of the search bounds.
    rng = Random(743)
    feasible = 0
    for trial in range(600):
        cut = rng.randrange(1, 8)
        mills = "ABC"[:1 + trial % 3]
        groups = rng.choice([[mills], list(mills), [mills[:2], mills[2:]]]) if len(mills) == 3 else [mills]
        offers = {m: (rng.randrange(9), rng.randrange(4), rng.choice([1, 2, 3, 4])) for m in mills}
        funds = rng.randrange(-2, 10)
        bills = [(0, 3), (2, 2), (4, 4)]
        buyers = [{"debtor": g, "mills": list(g), "room_cents": rng.randrange(10)} for g in groups]
        items = [{"debtor": g, "open_cents": rng.randrange(5)} for g in groups]
        expected = None
        for loads in product(*(range(offers[m][0]+1) for m in mills)):
            if sum(loads) != cut:
                continue
            sales = {m: n*offers[m][1] for m, n in zip(mills, loads)}
            for paid in product(*(range(i["open_cents"]+1) for i in items)):
                if any(sum(sales[m] for m in b["mills"]) > b["room_cents"]+p
                       for b, p in zip(buyers, paid)):
                    continue
                cash = funds+sum(paid)
                for day in range(5):
                    cash -= dict(bills).get(day, 0)
                    if cash < 0:
                        break
                    cash += sum(sales[m] for m in mills if offers[m][2] == day)
                else:
                    if expected is None or sum(paid) < expected:
                        expected = sum(paid)
        found = early_collection.minimum_funded(cut, offers, bills, buyers, items, funds)
        require((found[0] if found else None) == expected, f"funded mix disagreement {trial}")
        feasible += found is not None

    # Independently check every actual two-mill assignment in the worked
    # example at the proposed amount and at a budget one cent smaller.
    for paid, valid in [(804999, []), (805000, [100])]:
        splits = [a for a in range(3201) if 350*a+300*(3200-a) <= 160000+paid
                  and paid >= 770000 and paid+350*a >= 840000]
        require(splits == valid, "unexpected complete sale at funding boundary")
    print(f"FUNDED MIX PASS exhaustive=600 feasible={feasible} splits=3201 "
          "below=804999 minimum=805000 tonnes=100+3100")


def check_owner(native, audit, exe, prior, offers):
    def replay(opening, bids, choice="nominal", next_bids=offers, deadline=None):
        raw = subprocess.check_output([exe, "--mills", "--funds", str(opening), "100",
                                       "43", "10", "1000", "2", *bids.split()], timeout=120)
        prior.write_bytes(raw)
        horizon = [] if deadline is None else ["--by-day", str(deadline)]
        result = run(native, audit, exe, [str(prior), choice, *horizon, *next_bids])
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
        early = snapshot["cases"][0]["early_payment"]
        win = early["harvest"]
        require(win == early["complete"] and win["credit_cents"] == 0
                and win["payment_cents"] == deficit, "wrong cash-only payment")
        if deficit:
            rerun = win["replay"]
            payments = win["payments"]
            require(payments[-1]["mill"] == "B" and payments[-1]["payment_cents"] == 1
                    and payments[-1]["scheduled_day"] == 61
                    and sum(p["payment_cents"] for p in payments if p["mill"] == "A") == deficit-1
                    and rerun["second_opening_cents"] == 700100 and not rerun["changed"]
                    and rerun["selected"]["funding"]["funded_choice"] == "harvest",
                    "reused paid item or failed to fund harvest")
        else:
            require(win["status"] == "ready" and not win["payments"] and "replay" not in win,
                    "requested money after settlement")
        require(snapshot["cases"][1]["early_payment"]["harvest"] is None, "invented harvest win")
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
    undated = unpaid["snapshots"][-1]["cases"][0]["early_payment"]["harvest"]
    require(last["cases"][0]["early_payment"]["harvest"]["status"] == "past_cash_gap"
            and last["contingency"]["status"] == "past_cash_gap"
            and last["contingency"]["past_gap_cents"] == 1 and not last["contingency"]["payments"]
            and last["cases"][0]["early_payment"]["minimum_harvest"] is None
            and undated["payments"][0]["scheduled_day"] is None, "historical or undated payment")
    print("EARLY DATES PASS payments=420001,1,1,0 past_gap=1 undated=conditional")

    shared = "A:320:10:3200:61 B:320:10:0:61 --debtors P:1120000:0:0:0:0:0:A+B"
    first, final = replay(700100, shared)["snapshots"]
    entry = first["cases"][0]
    complete, win = (entry["early_payment"][name] for name in ("complete", "harvest"))
    require(entry["best_complete_now"] is None and entry["status"] == "needs_prior_collection"
            and complete["credit_cents"] == 800000 and complete["cash_cents"] == 840000
            and complete["payment_cents"] == 840000 and complete["target"]["assigned_tonnes"]["A"] == 0
            and complete["replay"]["changed"]
            and complete["replay"]["selected"]["assigned_tonnes"]["A"] == 800,
            "lost cash-driven reroute")
    require(win["credit_cents"] == win["payment_cents"] == 855650 and win["cash_cents"] == 770000
            and sum(p["remaining_cents"] for p in win["payments"]) == 104350
            and win["replay"]["room_by_buyer_cents"] == {"P": 1015650}
            and win["replay"]["selected"]["assigned_tonnes"] == {"A": 1113, "B": 2087}
            and win["replay"]["selected"]["funding"]["funded_choice"] == "harvest"
            and final["owner"]["collected_cents"] == 960000, "counted an early payment twice")
    print("EARLY REPLAY PASS cash=770000 credit=855650 paid=855650 remaining=104350 "
          "harvest=1113+2087 complete=840000 rerouted=800")
    cheapest = entry["early_payment"]["minimum_funded"]
    winner = entry["early_payment"]["minimum_harvest"]
    require(winner["target"] == win["target"] and winner["payment_cents"] == 855650
            and winner["one_cent_below"]["budget_cents"] == 855649
            and winner["one_cent_below"]["plan"]["outcome"] == "overlap"
            and winner["one_cent_below"]["plan"]["assigned_tonnes"]["A"] == 1112,
            "accepted a funded but unresolved comparison")
    require(cheapest["target"]["assigned_tonnes"] == {"A": 100, "B": 3100}
            and cheapest["cash_cents"] == cheapest["credit_cents"] == cheapest["payment_cents"] == 805000
            and cheapest["target"]["outcome"] == "hold" and not cheapest["replay"]["changed"]
            and cheapest["replay"]["selected"]["funding"]["harvest"]["funded"]
            and first["cases"][1]["early_payment"]["minimum_funded"]["payment_cents"] == 840000
            and first["cases"][2]["early_payment"]["minimum_funded"]["payment_cents"] == 960000,
            "missed a cheaper funded sale or ignored a closure")
    # The highest PV sale can pay too late. Restoring all outlet capacities
    # must expose that shortfall even if the fixed mix itself is funded.
    wide = shared.replace("P:1120000", "P:3000000")
    slow = ["--mills", "43", "10", "1000", "2", "A:420:10:3200:730", "B:320:10:3200:61"]
    scenario = replay(700100, wide, next_bids=slow)["snapshots"][0]
    cover = scenario["contingency"]
    require(cover["payment_cents"] == cover["cash_cents"] == 840000 and cover["credit_cents"] == 0
            and cover["plans"][0]["changed"] and cover["replay"]["automatic_funded"]
            and cover["plans"][0]["automatic"]["assigned_tonnes"]["A"] == 3200,
            "lost cash for late-paying survivor")
    choices = scenario["cases"][0]["early_payment"]
    winning = choices["minimum_harvest"]
    require(choices["harvest"]["payment_cents"] == 840000 and winning["payment_cents"] == 770000
            and winning["target"]["assigned_tonnes"] == {"A": 2966, "B": 234}
            and winning["target"]["outcome"] == "harvest" and winning["replay"]["changed"]
            and winning["one_cent_below"] == {"budget_cents": 769999, "plan": None}
            and winning["replay"]["selected"]["funding"]["harvest"]["shortfall_cents"] == 70000,
            "missed cheaper winning mix or silently substituted another assignment")
    # With enough opening cash to avoid an early payment, only the mixed
    # sale can proceed immediately. The automatic choice waits until day 61.
    ready = replay(1470100, wide, next_bids=slow)
    issue, settled = ready["snapshots"]
    now = issue["cases"][0]["early_payment"]["minimum_harvest"]
    require(now["status"] == "ready" and now["payment_cents"] == 0 and not now["payments"]
            and now["one_cent_below"] is None and now["target"] == winning["target"]
            and ready["first"][0]["first_any_funded_harvest"] == issue["when"]
            and ready["first"][0]["first_funded_harvest"] == settled["when"]
            and settled["when"]["day"] == 61, "lost earlier zero-payment harvest")
    print("FUNDED WIN PASS payment=770000 tonnes=2966+234 automatic_gap=70000 "
          "overlap=855649 win=855650 ready_day=1 automatic_day=61")
    # A pays more in present value, so the best affordable plan minimizes
    # tonnes to B. One cent less forces another whole tonne to B. Neither
    # the cheapest delivery nor the all-A optimum gives this threshold.
    tight = [*slow[:-2], "A:369:10:3200:730", "B:220:10:3200:61"]
    tight_snapshot = replay(700100, wide, next_bids=tight)["snapshots"][0]
    blocked = tight_snapshot["contingency"]
    require(blocked["blocked_closures"] == ["A"] and blocked["status"] == "unavailable"
            and blocked["payment_cents"] is None and not blocked["payments"],
            "offered a fallback that loses to holding")
    between = tight_snapshot["cases"][0]["early_payment"]
    conditional = between["minimum_harvest"]
    require(between["minimum_funded"]["payment_cents"] == 770000
            and between["minimum_funded"]["target"]["outcome"] != "harvest"
            and between["harvest"]["payment_cents"] == 840000
            and conditional["payment_cents"] == 791800
            and conditional["one_cent_below"]["budget_cents"] == 791799,
            "lost interior funded threshold")
    for budget, target, lower in [(791800, conditional["target"], 75),
                                  (791799, conditional["one_cent_below"]["plan"], -17)]:
        best_b = min(b for b in range(3201) if budget >= 770000 and budget+200*b >= 840000)
        require(target["assigned_tonnes"] == {"A": 3200-best_b, "B": best_b}
                and target["guarded_difference_cents"]["lower"] == lower,
                "wrong volume or value at the cash boundary")
    print("FUNDED WIN INTERIOR PASS splits=3201 budgets=2 lower=-17,75 threshold=791800")
    low = scenario["cases"][0]["early_payment"]["minimum_funded"]
    require(low["payment_cents"] == 770000 and low["replay"]["changed"]
            and low["replay"]["selected"]["assigned_tonnes"]["A"] == 3200
            and low["replay"]["selected"]["funding"]["harvest"]["shortfall_cents"] == 70000,
            "attributed the fixed sale to a different mill mix")
    print("FUNDED MIX REPLAY PASS original=840000 minimum=805000 saving=35000 "
          "closures=840000,960000 automatic_gap=70000")
    third = shared.replace("--debtors", "C:320:10:0:61 --debtors").replace("A+B", "A+B+C")
    three = replay(700100, third, next_bids=[*offers, "C:320:10:3200:730"])
    alternatives = [c["early_payment"]["minimum_funded"] for c in three["snapshots"][0]["cases"]]
    require([p["payment_cents"] for p in alternatives] == [805000, 840000, 805000, 805000]
            and alternatives[0]["target"]["assigned_tonnes"]["A"] == 100,
            "three-mill choice disagrees with equivalent physical loads")
    print("FUNDED MIX THREE PASS all=805000 closed_A=840000 closed_B=805000 closed_C=805000")

    older = "A:320:10:3200:1 B:320:10:0:61 --debtors P:1120000:160000:0:160000:0:61:A+B"
    _, paid, _ = replay(1050100, older)["snapshots"]
    win = paid["cases"][0]["early_payment"]["harvest"]
    require(paid["cases"][0]["early_payment"]["minimum_harvest"] is None
            and win["missing_by_buyer_cents"] == {"P": 55650} and win["payment_cents"] is None
            and not win["payments"], "borrowed unrelated principal")
    delayed = "A:320:10:3200:730 B:320:10:0:61 --debtors P:1120000:1:0:1:0:365:A+B"
    before, at_bill, _ = replay(700100, delayed)["snapshots"]
    require(before["cases"][0]["early_payment"]["harvest"]["status"] == "conditional"
            and at_bill["cases"][0]["early_payment"]["harvest"]["past_gap_cents"] == 35000
            and at_bill["cases"][0]["early_payment"]["minimum_harvest"] is None
            and at_bill["cases"][0]["early_payment"]["harvest"]["payment_cents"] is None,
            "future gap treated as past or paid after same-day bill")
    print("EARLY REFUSAL PASS older=55650 same_day_past_gap=35000")
    # Issue and collection on the same day are distinct decision points.
    same = replay(1050099, bids, deadline=1)["by_day"]["cases"]
    first, later = same[0]["windows"]
    require(first["from"] == first["through"] == start["when"] and first["payment_cents"] == 420001
            and later["from"] == later["through"] == {"day": 1, "phase": "after_collections"}
            and later["payment_cents"] == 1 and same[0]["least_payment"] == later
            and same[0]["status"] == "conditional" and same[0]["early_payment_reduction_cents"] == 420000
            and same[1]["status"] == "unavailable" and same[1]["at_issue_cents"] is None
            and not same[1]["windows"] and same[1]["least_payment"] is None, "same-day windows")
    before = replay(700100, shared, deadline=60)
    after = replay(700100, shared, deadline=61)
    available = before["by_day"]["cases"][0]["least_payment"]
    wait = after["by_day"]["cases"][0]["least_payment"]
    require(available["payment_cents"] == 855650 and available["through"]["day"] == 60
            and before["snapshots"][-1]["owner"]["collected_cents"] == 0
            and before["first"][0]["first_any_funded_harvest"] is None
            and wait["payment_cents"] == 0 and wait["from"]["day"] == 61
            and after["snapshots"][-1]["owner"]["collected_cents"] == 960000, "looked past deadline")
    # There is no buyer event at day 365. The first bill still expires
    # the earlier offer, including on the day of a later full collection.
    unpaid_until_end = wide.replace("3200:61", "3200:730")
    for deadline in (364, 365, 730):
        answer = replay(700100, unpaid_until_end, deadline=deadline)
        dates = answer["by_day"]
        last = answer["snapshots"][-1]
        require(dates["first_missed_bill_day"] == (None if deadline == 364 else 365)
                and dates["cases"][0]["least_payment"]["through"]["day"] == 364
                and last["when"]["day"] == deadline
                and (last["cases"][0]["early_payment"]["minimum_harvest"] is None) == (deadline >= 365),
                "deadline skipped a bill or repaired a historical breach")
    for invalid in ("0", "731", "-1", "1.0", "1e1", "٠١"):
        try:
            parse([str(prior), "nominal", "--by-day", invalid, *offers])
        except ValueError:
            continue
        raise ValueError("accepted invalid dispatch day")
    print("FUNDED DEADLINE PASS days=1,60,61,364,365,730 same_day=420001,1 wait=855650,0 expired=365 refused=6")
    check_contingency(replay)


def check_contingency(replay):
    bids = "A:320:10:1600:61 B:320:10:1600:61 --debtors "
    separate = bids + "P:1200000:0:0:0:0:0:A Q:1200000:0:0:0:0:0:B"
    both = ["--mills", "43", "10", "1000", "2", "A:320:10:3200:61", "B:320:10:3200:61"]
    result = replay(1470100, separate, next_bids=both, deadline=61)
    first, last = result["snapshots"]
    joint = first["contingency"]
    require(joint["credit_by_buyer_cents"] == {"P": 240000, "Q": 240000}
            and joint["payment_cents"] == joint["lower_bound_cents"] == 480000
            and joint["minimum_proven"] and joint["replay"]["automatic_funded"]
            and [p["independent_payment_cents"] for p in joint["plans"]] == [0, 240000, 240000]
            and [p["payment_cents"] for p in joint["payments"]] == [240000, 240000]
            and joint["replay"]["room_by_buyer_cents"] == {"P": 960000, "Q": 960000},
            "one buyer cannot cover another buyer's closure")
    for p, c in zip(joint["plans"], first["cases"], strict=True):
        require(p["closed"] == c["closed"] and p["target"] == c["early_payment"]["minimum_harvest"]["target"]
                and p["funding"]["funded_choice"] == "harvest", "different fallback loads")
    dates = result["by_day"]["contingency"]
    require(dates["windows"][0]["through"]["day"] == 60 and dates["minimum_proven"]
            and dates["least_payment"]["payment_cents"] == 0 and dates["least_payment"]["from"]["day"] == 61
            and result["first_contingency_ready"] == last["when"] and not last["contingency"]["payments"]
            and dates["status"] == "wait" and dates["early_payment_reduction_cents"] == 480000
            and result["by_day"]["cases"][0]["status"] == "ready"
            and last["owner"]["collected_cents"] == 960000, "accelerated the same receipt twice")
    shared = replay(1470100, bids + "P:1680000:0:0:0:0:0:A+B", next_bids=both)["snapshots"][0]
    require(shared["contingency"]["payment_cents"] == 240000, "counted shared credit twice")
    cash = replay(870100, separate, next_bids=both, deadline=60)
    offer = cash["snapshots"][-1]["contingency"]
    require(offer["credit_cents"] == 480000 and offer["cash_cents"] == offer["payment_cents"] == 600000
            and [p["payment_cents"] for p in offer["payments"]] == [360000, 240000]
            and cash["first_contingency_ready"] is None
            and cash["by_day"]["contingency"]["least_payment"]["from"]["phase"] == "after_invoices",
            "counted buyer credit alongside operating cash")
    print("CONTINGENCY PASS independent=0,240000,240000 joint=480000 shared=240000 "
          "cash=600000 slow=840000 blocked=A paid_day=61")

    # Three identical mills on separate lines. The independent winners
    # favor the first available mill. A balanced dispatch saves $1,200.
    triple = ("A:320:10:1000:61 B:320:10:1000:61 C:320:10:1200:61 --debtors "
              "P:660000:0:0:0:0:0:A Q:660000:0:0:0:0:0:B R:720000:0:0:0:0:0:C")
    three = replay(1470100, triple, next_bids=[*both, "C:320:10:3200:61"], deadline=1)
    cover = three["snapshots"][0]["contingency"]
    require(len(cover["plans"]) == 4 and cover["fixed_menu_cents"] == 480000
            and cover["lower_bound_cents"] == cover["payment_cents"] == 360000 and cover["minimum_proven"]
            and cover["credit_by_buyer_cents"] == {"P": 120000, "Q": 120000, "R": 120000}
            and three["by_day"]["contingency"]["least_payment"]["saving_cents"] == 120000
            and three["by_day"]["contingency"]["minimum_proven"]
            and all(sorted(p["target"]["assigned_tonnes"].values()) == [0, 1600, 1600]
                    for p in cover["plans"]), "lost a cheaper coordinated dispatch")
    # A and B now need a higher share when paired with late-paying C.
    # Even an affordable complete split can lose the harvest comparison.
    delayed = ("A:320:10:1200:61 B:320:10:1200:61 C:320:10:800:61 --debtors "
               "P:720000:0:0:0:0:0:A Q:720000:0:0:0:0:0:B R:600000:0:0:0:0:0:C")
    slow = replay(1470100, delayed, next_bids=[*both, "C:320:10:3200:730"], deadline=1)
    held = slow["snapshots"][0]["contingency"]
    require(held["bound_trial"]["rejected_closures"] == ["A", "B"]
            and held["payment_cents"] == held["fixed_menu_cents"] == held["lower_bound_cents"]
            and held["minimum_proven"] and slow["by_day"]["contingency"]["minimum_proven"]
            and all(e["winning_lower_cents"] > 0 >= e["one_tonne_less_lower_cents"]
                    for e in held["winning_edges"]), "failed to prove the fixed quote necessary")
    print("CONTINGENCY THREE PASS independent=240000 fixed=480000 coordinated=360000 rejected=A,B")
    # Day 475 sits between the two extremes. Each early mill must
    # support 1,746 tonnes when paired with C, leaving 1,454 for C.
    middle = replay(1470100, triple, next_bids=[*both, "C:320:10:3200:475"], deadline=60)
    joint = middle["snapshots"][-1]["contingency"]
    require(joint["bound_trial"]["payment_cents"] == 360000
            and joint["bound_trial"]["rejected_closures"] == ["A", "B"]
            and joint["fixed_menu_cents"] == 480000 and joint["saving_cents"] == 76200
            and joint["payment_cents"] == joint["lower_bound_cents"] == 403800
            and joint["credit_by_buyer_cents"] == {"P": 163800, "Q": 163800, "R": 76200}
            and joint["one_cent_below"]["budget_cents"] == 403799
            and joint["one_cent_below"]["minimum_credit_by_buyer_cents"] == joint["credit_by_buyer_cents"]
            and len(joint["winning_edges"]) == 2
            and all(e["minimum_tonnes"] == 1746 and e["winning_lower_cents"] > 0 >= e["one_tonne_less_lower_cents"]
                    for e in joint["winning_edges"])
            and middle["by_day"]["contingency"]["least_payment"]["payment_cents"] == 403800,
            "missed an interior payment after the credit-only trial lost")
    print("JOINT BOUNDARY PASS lower=360000 fixed=480000 minimum=403800 below=403799 loads=1746+1454")
