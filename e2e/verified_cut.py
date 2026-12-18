"""Reprice an independent Sim assignment at one verified first-sale balance."""
from functools import partial
import hashlib
import json
import re
from pathlib import Path

import early_collection
import mill_cash_fa
import next_cut
from stand_cash_fa import require


def parse(args):
    require(len(args) >= 4 and args[2] in ("invoiced", "conditional", "closing"),
            "expected TRUSTED.json PROOF_DIR STAGE PRIOR.json CHOICE --mills ...")
    path, choice, terms, deadline = next_cut.parse(args[3:])
    require(deadline is None, "select one certified balance without --by-day")
    return path, choice, terms


def owner_balance(prior, funds, when, paid, advances):
    """Subtract the reserve once. An advance cannot cure a gap at or before its receipt."""
    owner = next_cut.owner_at(prior, funds, when)
    if advances:
        # Costs precede receipts. On the original due date the advance is
        # still available before bills, but contributes nothing extra afterward.
        def extra(day):
            return sum(p["payment_cents"] for p in advances["offer"]["payments"]
                       if advances["when"]["day"] < day
                       and (p["scheduled_day"] is None or day <= p["scheduled_day"]))

        needs = [(d, funds["opening_cents"] + funds["floor_cents"] - low - extra(d))
                 for d, low in prior["cash_troughs"]]
        owner["required_through_cents"] = max(n for d, n in needs if d <= when["day"])
        owner["first_required_cents"] = max(n for _, n in needs)
    owner["collected_cents"] = paid
    owner["second_opening_cents"] = funds["opening_cents"] - owner["first_outlays_cents"] + paid
    return owner


def posting_order(example, prior, early):
    """Reconstruct post_mills order independently of each link's journal sequence."""
    items = prior["timber_items"]
    order = [item["invoice"] for item in items]
    # Each group keeps the original assignment order for same-day receipts.
    due = [item for item in items if item["scheduled_day"] is not None]
    due.sort(key=lambda item: item["scheduled_day"])
    if not early:
        return order + [item["invoice"] for item in due]
    when = early["when"]
    cutoff = when["day"] if when["phase"] == "after_collections" else 0
    order.extend(item["invoice"] for item in due if item["scheduled_day"] <= cutoff)
    order.extend(payment["invoice"] for payment in early["offer"]["payments"])
    through = example.get("settlement", {}).get("through_day", when["day"])
    schedule = early_collection.remaining_schedule(prior, early, through)
    if "settlement" in example:
        for event in schedule["events"]:
            order.extend(event["by_invoice_cents"])
    return order


def check_deliveries(example, case):
    """Compare the physical delivery links to the very bytes audited for this assignment."""
    mill_cash_fa.expect(example, shipped_tonnes=case["shipped_tonnes"], stranded_tonnes=case["stranded_tonnes"])
    for link, sale in zip(example["deliveries"], case["comparison"]["sales"], strict=True):
        mill_cash_fa.expect(link, invoice=sale["invoice"], mill=sale["mill"], tonnes=sale["tonnes"],
                            invoiced_cents=sale["invoiced_cents"])
        if not sale["invoiced_cents"]:
            mill_cash_fa.expect(link, payment_day=None, sale=None, receipt=None)
            require(not {"applied_cents", "settled_cents", "settlement"}.intersection(link),
                    "posting on unbilled delivery")


def applications(example, prior, stage, at):
    """Match the selected payment to the original debit and the supplied delivery links."""
    early = example.get("early_payment")
    expected = posting_order(example, prior, early)
    offered = {p["invoice"]: p for p in early["offer"]["payments"]} if early else {}
    links = [link for link in example["deliveries"] if link["invoiced_cents"]]
    require(len(links) == len(prior["timber_items"]), "changed delivery count")
    receipts, entries, certificates, sequences = {}, set(), set(), {}
    closing = example["report"]["closing"]["known_at"]
    if early:
        paid_at = example["report"].get("conditional", example["report"]["closing"])["known_at"]
        before = mill_cash_fa.integer(early["before_at"], example["historical_at"], paid_at - 1)

    def entry(key, row, low, high):
        seq = mill_cash_fa.integer(row["recorded_at"], low, high)
        require(isinstance(row["entry"], str) and re.fullmatch("[0-9a-f]{32}", row["entry"]),
                "invalid journal entry")
        certificate = mill_cash_fa.digest(row["certificate"])
        require(row["entry"] not in entries and seq not in sequences and certificate not in certificates,
                "repeated journal entry")
        entries.add(row["entry"])
        certificates.add(certificate)
        sequences[seq] = key
        return seq

    for link, item in zip(links, prior["timber_items"], strict=True):
        key, gross = item["invoice"], item["open_cents"]
        mill_cash_fa.expect(link, invoice=key, mill=item["mill"], invoiced_cents=gross,
                            payment_day=item["scheduled_day"])
        entry(key, link["sale"], 1, example["historical_at"])
        first = offered[key]["payment_cents"] if key in offered else None
        require(link.get("applied_cents") == first and type(link.get("applied_cents")) is type(first),
                "changed early application")
        if first is not None:
            require(link["receipt"] is not None and before < link["receipt"]["recorded_at"] <= paid_at,
                    "wrong early receipt sequence")
        elif early and link["receipt"] is not None:
            # Scheduled cash included in the advance's opening must already
            # be on the books. A later settlement belongs after its certificate.
            day = item["scheduled_day"]
            when = early["when"]
            scheduled = day is not None and when["phase"] == "after_collections" and day <= when["day"]
            seq = link["receipt"]["recorded_at"]
            require(seq <= before if scheduled else seq > paid_at, "wrong scheduled receipt sequence")
        parts = [(link["receipt"], first or gross)]
        require(("settlement" in link) == ("settled_cents" in link), "incomplete remaining application")
        if "settlement" in link:
            require(first and type(link["settled_cents"]) is int and 0 < link["settled_cents"] == gross - first
                    and link["settlement"]["recorded_at"] > example["report"]["conditional"]["known_at"],
                    "changed remaining application")
            parts.append((link["settlement"], gross - first))
        for record, amount in parts:
            if record is None:
                continue
            seq = entry(key, record, example["historical_at"] + 1, closing)
            if seq <= at:
                receipts[key] = receipts.get(key, 0) + amount
    require([sequences[seq] for seq in sorted(sequences)] == expected, "wrong invoice posting order")
    if stage == "invoiced":
        return {"day": 1, "phase": "after_invoices"}, receipts, None
    if early and (stage == "conditional" or "conditional" not in example["report"]):
        return early["when"], receipts, early
    rows = example["snapshots"]
    when = {"day": rows[-1]["day"], "phase": "after_collections" if len(rows) > 1 else "after_invoices"}
    return when, receipts, early


def opening(model, prior, funds, example, verified, stage):
    record = next(r for r in verified["reports"] if r["stage"] == stage)
    amounts = verified["balances"][stage]
    when, receipts, early = applications(example, prior, stage, record["known_at"])
    # Include the selected day even when it fell between buyer events.
    points = next_cut.openings(prior["buyers"], when["day"])
    balances = next((b for t, b in points if t == when), None)
    require(balances is not None, "unknown reporting phase")
    items = early_collection.open_items(prior, when)
    open_ids = {i["invoice"] for i in items}
    ahead = [p for p in early["offer"]["payments"] if p["invoice"] in open_ids] if early else []
    # Only early payments on still-outstanding items add to scheduled cash.
    # All others are already included in the original buyer statement.
    proposal = {"payment_cents": sum(p["payment_cents"] for p in ahead), "payments": ahead}
    balances = early_collection.apply(model, balances, items, proposal)
    prepaid = {p["invoice"]: p["payment_cents"] for p in ahead}
    for item in prior["timber_items"]:
        key = item["invoice"]
        amount = item["open_cents"] - receipts.get(key, 0)
        expected = item["open_cents"] - prepaid.get(key, 0) if key in open_ids else 0
        require(amount == expected, "delivery differs from recorded receipt")
    left = [dict(i, open_cents=i["open_cents"] - prepaid.get(i["invoice"], 0))
            for i in items if i["open_cents"] > prepaid.get(i["invoice"], 0)]
    require(sum(receipts.values()) == amounts["cash_cents"] and
            sum(i["open_cents"] for i in left) == amounts["open_cents"], "wrong verified opening")
    owner = owner_balance(prior, funds, when, amounts["cash_cents"], early)
    proof = {**record, **amounts, "comparison_sha256": verified["comparison_sha256"],
             "verifier_sha256": verified["verifier_sha256"]}
    return {"when": when, "buyers": balances, "owner": owner, "items": left, "proof": proof}


def preflight(args):
    """Pin both supplied documents before a potentially long native build."""
    import fa_scratch

    path, choice, _ = parse(args)
    raw = Path(args[0]).read_bytes()
    example, reports = fa_scratch.inspect_comparison(raw, Path(args[1]))
    require(any(r["stage"] == args[2] for r in reports), "no such certified stage")
    policy, closed = next_cut.assignment(choice)
    checked = example.get("checked_sale")
    require(choice == example.get("choice") and isinstance(checked, dict)
            and checked.get("choice") == policy and "closed" in checked and checked["closed"] == closed,
            "wrong prior sale or assignment")
    prior_bytes = path.read_bytes()
    require(hashlib.sha256(prior_bytes).hexdigest() == example.get("report_sha256"),
            "wrong prior sale or assignment")
    return raw, prior_bytes


def reprice(native, verifier, args, *, exe=None, inputs=None):
    import fa_scratch

    _, choice, terms = parse(args)
    raw, prior_bytes = preflight(args) if inputs is None else inputs
    # Always recheck the proof directory against the original bytes after the build.
    verified = fa_scratch.verify_comparison(raw, Path(args[1]), verifier)
    example = json.loads(raw)["example"]
    stage = args[2]
    require(stage in verified["balances"], "no such certified stage")
    # Use the same episode build to check the old terms and issue the new quote.
    if exe is None:
        exe = mill_cash_fa.episode()
    audit = partial(mill_cash_fa.audit, exe=exe)
    source = audit(native, prior_bytes, carry=choice)
    require(source["report_sha256"] == example.get("report_sha256") and source["terms"] == example["terms"]
            and choice == example["choice"], "wrong prior sale or assignment")
    prior = next_cut.select_sale(source["cases"], choice)
    require(source.get("funds") and prior.get("buyers") and prior.get("timber_items"),
            "expected a funded prior sale with buyer limits")
    # Ordinary journal runs omit the two carry-only fields.
    expected = prior if "early_payment" in example else {
        k: v for k, v in prior.items() if k not in ("timber_items", "cash_troughs")}
    require(json.dumps(expected, sort_keys=True) == json.dumps(example["checked_sale"], sort_keys=True),
            "changed audited prior statement")
    doc = json.loads(prior_bytes)
    check_deliveries(example, next_cut.delivery_case(doc, choice))
    point = opening(native[1], prior, source["funds"], example, verified, stage)
    return next_cut.simulate(native, audit, exe, source, choice, terms, certified=point)
