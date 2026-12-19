"""Match an original dispatch to accepted scale in one intake window."""

import csv
import json
import sys

from dispatch import Intake, Market, decimal_text
from sale import MAX_PRICE, dollars, iso_day, number, rows, same_sale


MONEY = ("gross", "commission", "logging", "haul", "setup", "purchase", "cost", "net")
IDENTITY = "sale as_of load tract product unit quantity current_bid locked action bid buyer".split()
JOB_FIELDS = ["job_cash_usd", "cash_floor_usd", "budget_usd"]


def read_decision(path, cutoff, *, after=None):
    """Read an issued report, never a conditional option inside it."""
    def unique(pairs):
        result = dict(pairs)
        if len(result) != len(pairs):
            raise ValueError(f"{path.name} has duplicate JSON fields")
        return result

    try:
        with path.open(encoding="utf-8-sig") as stream:
            saved = json.load(stream, object_pairs_hook=unique)
    except RecursionError as error:
        raise ValueError(f"{path.name} nested too deeply") from error
    if (not isinstance(saved, dict) or not isinstance(saved.get("as_of"), str)
            or not isinstance(saved.get("best"), dict) or ("progress" in saved) != (after is not None)):
        raise ValueError(f"{path.name} needs the full funded --next-loads --json decision for this step")
    day = iso_day(saved["as_of"])
    if day >= cutoff or (after is not None and day <= after):
        raise ValueError("use increasing dispatch dates before the new cutoff")
    return day, saved


def saved_number(row, key, limit=MAX_PRICE):
    value = row.get(key) if isinstance(row, dict) else None
    if type(value) is not int or not 0 <= value <= limit:
        raise ValueError(f"invalid saved {key}")
    return value


def verify_decision(saved, replay):
    # These are hypothetical alternatives. Only the actual decision and
    # its contributing inputs are replayed. Compare types as well as values.
    alternatives = {"funding", "collection_steps", "collection_goal", "payout_grace"}
    if not replay["best"]:
        raise ValueError(f"issued dispatch does not replay on {replay['as_of']} with these funds and limits")
    if saved.keys() - alternatives != replay.keys():
        raise ValueError(f"issued dispatch does not replay on {replay['as_of']} with these report fields")
    for key, value in replay.items():
        if json.dumps(saved[key], sort_keys=True) != json.dumps(value, sort_keys=True):
            raise ValueError(f"issued dispatch does not replay on {replay['as_of']}, check {key}")


def dispatch_values(sale, day, line):
    return [sale, day, line["load"], line["tract"], line["product"], line["unit"],
            decimal_text(line["quantity_thousandths"], 3), line["current_bid"], str(int(line["locked"])),
            line["action"], line["bid"] or "", line["buyer"] or "",
            *(decimal_text(line.get(k + "_cents", 0), 2) for k in MONEY)]


def read_original(path, market, cutoff):
    fields = [*IDENTITY, *(k + "_usd" for k in MONEY)]
    with path.open(encoding="utf-8-sig", newline="") as stream:
        header = next(csv.reader(stream, strict=True), [])
    if "covered_receipts_json" in header:
        raise ValueError(f"{path.name} requires the full --json decision to replay receipt return protection")
    if "invoice_references_json" in header:
        raise ValueError(f"{path.name} requires the full --json decision to replay invoice revisions")
    if header not in (fields, fields + JOB_FIELDS):
        raise ValueError(f"{path.name} needs an original --next-loads --dispatch-csv without --finance"
                         " or the full original --json report for a financed plan")
    plan = {}
    for where, row in rows(path, " ".join(header)):
        same_sale(row, market.sale, where)
        key = row["load"]
        if key not in market.loads or key in plan or (row["bid"] and row["bid"] not in market.mills):
            raise ValueError(f"{where} unknown load or mill, or duplicate load")
        plan[key] = row
    if plan.keys() != market.loads.keys():
        raise ValueError(f"{path.name} must cover the original proposal including held loads")
    day = iso_day(next(iter(plan.values()))["as_of"])
    if day >= cutoff:
        raise ValueError("resume after the original dispatch cutoff")
    return day, plan


def verify_original(original, day, plan):
    """Reprice at the old cutoff. Never take costs or available money from a CSV."""
    priced = original.price({k: r["bid"] for k, r in plan.items() if r["bid"]})
    if priced["violations"]:
        raise ValueError("original dispatch exceeds the supplied intake or buyer credit")
    first = next(iter(plan.values()))
    extra = []
    if "job_cash_usd" in first:
        capital, floor = number(first["job_cash_usd"]), number(first["cash_floor_usd"])
        budget, _ = original.spending(None, capital, floor)
        if priced["cost_cents"] > budget:
            raise ValueError("original dispatch exceeds job cash")
        extra = [decimal_text(v, 2) for v in (capital, floor, budget)]
    for line in priced["lines"]:
        expected = dispatch_values(original.market.sale, day.isoformat(), line) + extra
        if list(plan[line["load"]].values()) != expected:
            raise ValueError(f"original dispatch does not match proposal or pricing for {line['load']}")
    return priced


def billing(line, review):
    stated, gap = line["stated"], line["difference_cents"]
    return dict(buyer=line["buyer"], invoice=line["invoice"], issues=line["issues"],
                invoice_review=line["invoice"] in review,
                billed_cents=stated["gross_cents"] if stated else None,
                unbilled_cents=gap if not stated else 0, short_cents=max(gap, 0) if stated else 0,
                excess_cents=max(-gap, 0))


def take_slot(mills, bid, grade, where):
    mill = mills.get(bid)
    if not mill or not mill.slots or not mill.limits.get(grade):
        raise ValueError(f"{where} no remaining intake for {bid} {grade}")
    mill.slots -= 1
    mill.limits[grade] -= 1


def pending_routes(path, sale, mills, loads, snapshot):
    routes = {}
    if snapshot is None:
        entries = rows(path, "sale load bid", allow_empty=True) if path.exists() else ()
    else:
        pending = snapshot.get("in_transit", {})
        lines = pending.get("lines", []) if isinstance(pending, dict) else None
        if not isinstance(lines, list) or any(not isinstance(r, dict) for r in lines):
            raise ValueError("invalid issued transit list")
        entries = (("issued transit", dict(sale=sale, load=r.get("load"), bid=r.get("bid"))) for r in lines)
    for where, row in entries:
        same_sale(row, sale, where)
        key, bid = row["load"], row["bid"]
        if not isinstance(key, str) or not isinstance(bid, str):
            raise ValueError(f"{where} expected load and mill names")
        load = loads.pop(key, None)
        if not load:
            raise ValueError(f"{where} unknown, duplicate or already accepted load {key}")
        if load.locked and bid != load.current:
            raise ValueError(f"{where} destination conflicts with commitment for {key}")
        take_slot(mills, bid, load.product, where)
        routes[key] = bid
    return routes


def remaining_market(path, shift, day, original, priced, *, snapshot=None):
    market = shift.market
    planned = {r["load"]: r for r in priced["lines"]}
    # Accepted scale controls completion, even before an invoice is issued.
    tracts = {(t["bid"], t["ticket"]): name for name, tract in shift.signed.items() for t in tract["tickets"]}
    book = shift.book["reconciliation"]
    review = set(book["review_invoices"])
    start = day.isoformat()
    accepted = {(t["bid"], t["ticket"]): t for t in book["lines"]
                if t["accepted"] and t["delivered"] > start}
    mills = {k: Intake(v.slots, v.limits.copy()) for k, v in market.mills.items()}
    loads, completed = market.loads.copy(), []
    for where, row in rows(path, "sale load bid ticket", allow_empty=True):
        same_sale(row, market.sale, where)
        key, bid, ticket = row["load"], row["bid"], row["ticket"]
        # The complete link file has already been checked at the current
        # cutoff. Later arrivals were still outstanding at this revision.
        if snapshot is not None and (bid, ticket) not in accepted:
            continue
        load = loads.pop(key, None)
        line = accepted.pop((bid, ticket), None)
        if not load or not line:
            raise ValueError(f"{where} expected a unique load and unique new accepted ticket")
        if tracts.get((bid, ticket)) != shift.origins[key]:
            raise ValueError(f"{where} ticket tract differs from the source of {key}")
        if load.locked and bid != load.current:
            raise ValueError(f"{where} delivery conflicts with commitment for {key}")
        actual = line["accepted"]
        grade = actual["product"]
        take_slot(mills, bid, grade, where)
        prior = planned[key]
        changes = []
        if not prior["bid"]:
            changes.append("originally held")
        elif prior["bid"] != bid:
            changes.append("rerouted")
        if grade != load.product:
            changes.append("product changed")
        if actual["unit"] != prior["unit"] or actual["quantity_thousandths"] != load.quantity:
            changes.append("scale changed")
        expected = prior.get("gross_cents", 0)
        completed.append(dict(load=key, tract=shift.origins[key], planned_bid=prior["bid"],
                              planned_product=load.product, planned_unit=prior["unit"],
                              planned_quantity_thousandths=load.quantity, changes=changes,
                              planned_gross_cents=expected, gross_change_cents=actual["gross_cents"] - expected,
                              bid=bid, ticket=ticket, delivered=line["delivered"], **actual, **billing(line, review)))
    if accepted:
        bid, ticket = min(accepted)
        raise ValueError(f"{path.name} missing new accepted ticket {bid} {ticket}")
    transit = pending_routes(path.with_name("in_transit.csv"), market.sale, mills, loads, snapshot)
    fields = ("planned_gross", "gross", "billed", "unbilled", "short", "excess")
    totals = {k + "_cents": sum(r[k + "_cents"] or 0 for r in completed) for k in fields}
    totals["scheduled_change_cents"] = sum(r["gross_change_cents"] for r in completed if r["planned_bid"])
    totals["additional_gross_cents"] = sum(r["gross_cents"] for r in completed if not r["planned_bid"])
    progress = dict(original_as_of=start, remaining=len(loads), totals=totals,
                    original_routes={k: planned[k]["bid"] for k in loads if planned[k]["bid"]},
                    original_projection_cents=priced["projected_job_cents"],
                    job_change_cents=shift.earnings - original.earnings,
                    completed=sorted(completed, key=lambda r: r["load"]),
                    intake={k: dict(slots=v.slots, product_slots=v.limits) for k, v in mills.items()})
    if transit:
        reserved = progress["in_transit"] = shift.reserve_transit(transit)
        for r in reserved["lines"]:
            r["planned_bid"] = planned[r["load"]]["bid"]
    return Market(market.sale, market.units, market.bids, mills, loads), progress


def with_progress(report, progress):
    if progress is not None:
        report["progress"] = progress
        if report["best"]:
            changes = progress["changes"] = []
            instructions = progress.get("issued_routes", progress["original_routes"])
            for r in report["best"]["lines"]:
                prior = instructions.get(r["load"])
                if prior != r["bid"]:
                    action = "start" if not prior else "reroute" if r["bid"] else "hold"
                    changes.append(dict(load=r["load"], previous_bid=prior, bid=r["bid"], change=action))
            projection = report.get("projected_job_after_finance_cents", report["best"]["projected_job_cents"])
            baseline = progress["original_projection_cents"]
            progress["revised_projection_cents"] = projection
            progress["projection_change_cents"] = projection - baseline
            if "issued_as_of" in progress:
                progress["change_since_issue_cents"] = projection - progress["issued_projection_cents"]
            if "worst_projected_job_cents" in report:
                progress["worst_change_cents"] = report["worst_projected_job_cents"] - baseline
    return report


def display_progress(progress):
    print(f"Since {progress['original_as_of']}  |  {len(progress['completed'])} delivered"
          f"  |  {progress['remaining']} remaining")
    for line in progress["completed"]:
        note = ", ".join(line["changes"]) or "as planned"
        bill = f"{line['invoice']} {dollars(line['billed_cents'])}" if line["invoice"] else "unbilled"
        if line["invoice_review"]:
            bill += " (review invoice)"
        print(f"  {line['load']}  |  {line['planned_bid'] or 'hold'} to {line['bid']} ticket {line['ticket']}"
              f"  |  {line['product']} {decimal_text(line['quantity_thousandths'], 3)} {line['unit']}  |  {note}"
              f"  |  gross {dollars(line['gross_cents'])}  |  {bill}")
    t = progress["totals"]
    print(f"Delivered loads  |  planned gross {dollars(t['planned_gross_cents'])}"
          f"  |  scheduled load change {dollars(t['scheduled_change_cents'])}"
          f"  |  extra loads {dollars(t['additional_gross_cents'])}  |  accepted {dollars(t['gross_cents'])}")
    print(f"Billed {dollars(t['billed_cents'])}  |  unbilled {dollars(t['unbilled_cents'])}"
          f"  |  short {dollars(t['short_cents'])}  |  excess {dollars(t['excess_cents'])}")
    if "in_transit" in progress:
        pending = progress["in_transit"]
        print(f"On the road {len(pending['lines'])}  |  reserve {dollars(pending['cost_cents'])}"
              f"  |  estimated contribution {dollars(pending['net_cents'])}  |  no receipts counted")
        for r in pending["lines"]:
            print(f"  {r['load']} to {r['bid']}  |  originally {r['planned_bid'] or 'hold'}"
                  f"  |  {r['buyer']} credit used {dollars(r['gross_cents'])}")
        for warning in pending["violations"]:
            print(f"  Review in-transit exposure  |  {warning}")
    print(f"Job contribution change so far {dollars(progress['job_change_cents'])}"
          f"  |  original projection {dollars(progress['original_projection_cents'])}")
    if "issued_as_of" in progress:
        print(f"Instructions as of {progress['issued_as_of']}"
              f"  |  then projected {dollars(progress['issued_projection_cents'])}")
        if "change_since_issue_cents" in progress:
            print(f"Change since those instructions {dollars(progress['change_since_issue_cents'])}")
    if progress.get("prior_obligations"):
        print("Use a net budget after reserving earlier debt and payouts. Prior loan charges are outside the new projection.")
    if "projection_change_cents" in progress:
        print(f"Revised projection {dollars(progress['revised_projection_cents'])}"
              f"  |  change {dollars(progress['projection_change_cents'])}")
        if "worst_change_cents" in progress:
            print(f"Change under worst covered delay {dollars(progress['worst_change_cents'])}")
    if "max_changes" in progress:
        print(f"Limit on changed instructions {progress['max_changes']}")
    if "changes" in progress:
        print(f"Changed instructions {len(progress['changes'])}")
        for r in progress["changes"]:
            print(f"  {r['load']}  |  {r['previous_bid'] or 'hold'} to {r['bid'] or 'hold'}")


def export_progress(report):
    progress = report["progress"]
    writer = csv.writer(sys.stdout, lineterminator="\n")
    fields = ("load", "tract", "planned_bid", "planned_product", "planned_unit")
    actual = ("bid", "buyer", "ticket", "delivered", "product", "unit")
    writer.writerow(["sale", "original_as_of", "as_of", *fields, "planned_quantity", "planned_gross_usd",
                     *actual, "quantity", "gross_usd", "gross_change_usd", "changes", "invoice", "billed_usd",
                     "unbilled_usd", "short_usd", "excess_usd", "issues", "invoice_review"])
    for r in progress["completed"]:
        writer.writerow([report["sale"], progress["original_as_of"], report["as_of"], *(r[k] for k in fields),
                         decimal_text(r["planned_quantity_thousandths"], 3), decimal_text(r["planned_gross_cents"], 2),
                         *(r[k] for k in actual), decimal_text(r["quantity_thousandths"], 3),
                         decimal_text(r["gross_cents"], 2), decimal_text(r["gross_change_cents"], 2),
                         "|".join(r["changes"]), r["invoice"],
                         decimal_text(r["billed_cents"], 2) if r["billed_cents"] is not None else "",
                         *(decimal_text(r[k + "_cents"], 2) for k in ("unbilled", "short", "excess")),
                         "|".join(r["issues"]), int(r["invoice_review"])])
    return int(report["best"] is None)
