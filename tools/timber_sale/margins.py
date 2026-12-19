"""Delivered timber contribution and coverage of job costs by cleared receipts."""

import csv
import sys

from costs import audit_costs
from dispatch import decimal_text
from owners import settle
from receivables import application_bucket, balances, display_revisions
from sale import dollars, iso_day, load_terms
from shift_progress import read_rejections


MONEY = ("accepted", "invoiced", "buyer_gap", "buyer_excess", "buyer_unmatched",
         "commission", "setup", "logging", "haul", "contract_cost", "contribution",
         "service_billed", "service_unbilled", "service_excess", "service_unmatched",
         "cost_reserve", "applied", "review_applied", "restricted_applied", "usable",
         "after_reserve", "follow_up", "after_follow_up")


JOB_MONEY = ("accepted", "commission", "logging", "haul", "purchase", "setup", "contribution",
             "service_excess", "service_unmatched", "owner_excess", "reserve")


def job_margin(owners, deliveries, bids, costs, by_mill, totals, trips):
    """Price wood at the source tract. Leave shared costs at their mill."""
    fields = JOB_MONEY + (("rejection",) if trips else ())
    tracts, sources, mills = {}, {}, {}
    for name, tract in owners["by_tract"].items():
        row = dict.fromkeys((k + "_cents" for k in fields), 0)
        row.update(tickets=len(tract["tickets"]), owner=tract["owner"], purchase_cents=tract["purchase_cents"],
                   owner_excess_cents=tract["excess_cents"])
        tracts[name] = row
        for ticket in tract["tickets"]:
            key = ticket["bid"], ticket["ticket"]
            # The settlement and invoices must use identical accepted scale.
            if key not in deliveries or key in sources:
                raise ValueError(f"purchase and mill ticket sets differ at {key}")
            day, accepted = deliveries[key]
            if (day.isoformat() != ticket["delivered"]
                    or any(ticket[k] != accepted[k] for k in ("product", "unit", "quantity_thousandths"))):
                raise ValueError(f"purchase and mill scale differ at {key}")
            sources[key] = row
            gross = accepted["gross_cents"]
            row["accepted_cents"] += gross
            row["commission_cents"] += bids[key[0]].fee(gross)
    if sources.keys() != deliveries.keys():
        raise ValueError("accepted mill tickets missing from purchases")
    for trip in trips:
        name = trip["tract"]
        if name not in tracts or owners["by_tract"][name]["signed"] > trip["rejected"]:
            raise ValueError(f"rejection {trip['reference']} needs a signed source tract")
        delivery = trip.get("redelivery")
        if delivery and sources[delivery["bid"], delivery["ticket"]] is not tracts[name]:
            raise ValueError(f"redelivery of {trip['load']} differs from its original source tract")
        tracts[name]["rejection_cents"] += trip["extra_cents"]
    for line in costs["lines"]:
        if line["accepted"]:
            row = sources[line["bid"], line["ticket"]]
            row[line["service"] + "_cents"] += line["expected_cents"]
            row["service_excess_cents"] += line["excess_cents"]
    for mill, r in by_mill.items():
        if r["setup_cents"] or r["service_unmatched_cents"]:
            row = dict.fromkeys((k + "_cents" for k in fields), 0)
            row.update(tickets=0, owner="", setup_cents=r["setup_cents"],
                       service_unmatched_cents=r["service_unmatched_cents"])
            mills[mill] = row

    combined = dict.fromkeys((k + "_cents" for k in fields), 0)
    for row in [*tracts.values(), *mills.values()]:
        cost = sum(row[k + "_cents"] for k in ("commission", "logging", "haul", "purchase", "setup"))
        cost += row.get("rejection_cents", 0)
        row["contribution_cents"] = row["accepted_cents"] - cost
        row["reserve_cents"] = (cost + row["service_excess_cents"] + row["service_unmatched_cents"]
                                + row["owner_excess_cents"])
        for k in combined:
            combined[k] += row[k]
    if (combined["contribution_cents"] != totals["contribution_cents"] - owners["totals"]["purchase_cents"]
            or combined["reserve_cents"] != totals["cost_reserve_cents"] + owners["totals"]["reserve_cents"]):
        raise ValueError("purchase breakdown does not reconcile to the mill and owner totals")
    combined["after_reserve_cents"] = totals["usable_cents"] - combined["reserve_cents"]
    combined["after_follow_up_cents"] = combined["after_reserve_cents"] + totals["follow_up_cents"]
    return dict(by_tract=tracts, mill_costs=mills, totals=combined, settlement=owners)


def return_reserve(book, selection):
    """Losses if any one named receipt reverses at this cutoff."""
    receipts = book["receipts"]
    if selection == "any":
        names = [key for key, r in receipts.items() if r["status"] == "cleared"]
    else:
        if (not isinstance(selection, list) or not selection or not all(isinstance(k, str) for k in selection)
                or len(set(selection)) != len(selection)):
            raise ValueError("give each --cover-return receipt once")
        names = selection = sorted(selection)
    review = set(book["reconciliation"]["review_invoices"])
    credit = dict.fromkeys(book["buyers"], 0)
    cash = 0
    cases = {}
    for key in names:
        receipt = receipts.get(key)
        if not receipt or receipt["status"] != "cleared":
            raise ValueError(f"--cover-return needs a cleared receipt at this cutoff, check {key}")
        buyer = receipt["buyer"]
        applied = usable = 0
        for entry in receipt["splits"]:
            invoice = entry["invoice"]
            part = book["invoices"][invoice]["parts"][entry["part"]]
            applied += entry["cents"]
            if application_bucket(invoice, part, review) == "usable_cents":
                usable += entry["cents"]
        # The cash balance is shared. Each buyer has a separate ceiling.
        # A fixed shipment must meet every ceiling under each single return.
        cash = max(cash, usable)
        credit[buyer] = max(credit[buyer], applied)
        cases[key] = dict(buyer=buyer, receipt_cents=receipt["cents"], cash_loss_cents=usable,
                          exposure_increase_cents=applied)
    return dict(selection=selection, cases=cases, cash_reserve_cents=cash, credit_reserve_cents=credit)


def margins(directory, cutoff, *, purchases=False, terms=None, proposal=None):
    if terms is None:
        terms = load_terms(directory)
    _, _, bids = terms
    book = balances(directory, cutoff, terms, reconcile=True)
    detail = book["reconciliation"]
    # Both sides must use exactly the same accepted tickets at the cutoff.
    deliveries = {(r["bid"], r["ticket"]): (iso_day(r["delivered"]), r["accepted"])
                  for r in detail["lines"] if r["accepted"]}
    costs = audit_costs(directory, cutoff, terms, deliveries)
    trips = read_rejections(directory, cutoff, terms, deliveries, proposal)
    fields = MONEY + (("rejection",) if trips else ())
    by_mill = {mill: dict.fromkeys(["tickets", "buyer_exceptions", "cost_exceptions",
                                    *(k + "_cents" for k in fields)], 0)
               for mill in sorted(book["buyer_by_bid"])}
    for trip in trips:
        if trip["bid"] not in by_mill:
            raise ValueError(f"rejection {trip['reference']} needs a buyer mapping")
        by_mill[trip["bid"]]["rejection_cents"] += trip["extra_cents"]
    for line in detail["lines"]:
        bid = bids[line["bid"]]
        result = by_mill[line["bid"]]
        result["buyer_exceptions"] += int(bool(line["issues"]))
        if line["accepted"]:
            gross = line["accepted"]["gross_cents"]
            result["tickets"] += 1
            result["accepted_cents"] += gross
            result["commission_cents"] += bid.fee(gross)
            result["setup_cents"] = bid.fixed
            gap = line["difference_cents"]
            result["buyer_gap_cents"] += max(gap, 0)
            result["buyer_excess_cents"] += max(-gap, 0)
        else:
            result["buyer_unmatched_cents"] += line["stated"]["gross_cents"]

    for line in costs["lines"]:
        if line["bid"] not in by_mill:
            raise ValueError(f"cost claim at {line['bid']} needs a buyer mapping")
        result = by_mill[line["bid"]]
        result["cost_exceptions"] += int(bool(line["issues"]))
        result[line["service"] + "_cents"] += line["expected_cents"] or 0
        for field in ("billed_cents", "unbilled_cents", "excess_cents", "unmatched_cents"):
            result["service_" + field] += line[field]
        result["cost_reserve_cents"] += line["reserve_cents"]

    # Receipts belong to specific invoice parts. No allocation of a buyer's
    # unattached cash across mills, even if they share a credit limit.
    review = set(detail["review_invoices"])
    for key, invoice in book["invoices"].items():
        result = by_mill[invoice["bid"]]
        for part in invoice["parts"].values():
            result["invoiced_cents"] += part["original_cents"]
            result["applied_cents"] += part["applied_cents"]
            result[application_bucket(key, part, review)] += part["applied_cents"]
    for row in book["queue"]:
        by_mill[row["bid"]]["follow_up_cents"] += row["follow_up_cents"]

    for r in by_mill.values():
        charges = r["commission_cents"] + r["setup_cents"] + r.get("rejection_cents", 0)
        r["contract_cost_cents"] = charges + r["logging_cents"] + r["haul_cents"]
        r["contribution_cents"] = r["accepted_cents"] - r["contract_cost_cents"]
        r["cost_reserve_cents"] += charges
        r["after_reserve_cents"] = r["usable_cents"] - r["cost_reserve_cents"]
        r["after_follow_up_cents"] = r["after_reserve_cents"] + r["follow_up_cents"]

    totals = {key: sum(r[key] for r in by_mill.values()) for key in next(iter(by_mill.values()))}
    receipts = {key: sum(r[key] for r in book["buyers"].values())
                for key in ("cleared_cents", "unapplied_cents", "pending_cents", "returned_cents")}
    exceptions = detail["exception_count"] + costs["exception_count"]
    extra = {"rejections": trips} if trips else {}
    coverage = totals
    if purchases:
        owners = settle(directory, cutoff)
        if owners["sale"] != book["sale"]:
            raise ValueError("owner settlement belongs to another sale")
        job = job_margin(owners, deliveries, bids, costs, by_mill, totals, trips)
        extra["job"] = job
        exceptions += owners["exception_count"]
        coverage = job["totals"]
    # If proceeds can be pooled across this sale, collecting the largest
    # eligible amounts first covers the gap with the fewest invoice parts.
    # Only the last part may need a partial collection. Never count it as cash.
    gap = max(0, -coverage["after_reserve_cents"])
    targets = []
    for row in book["queue"]:
        part = min(gap, row["follow_up_cents"])
        if part:
            targets.append(dict(buyer=row["buyer"], bid=row["bid"], invoice=row["invoice"],
                                part=row["part"], follow_up_cents=row["follow_up_cents"], target_cents=part))
            gap -= part
    return dict(sale=book["sale"], as_of=book["as_of"], by_mill=by_mill, totals=totals,
                exception_count=exceptions, **extra,
                collection_targets=targets, uncovered_cents=gap,
                receipts=receipts, collections=book, costs=costs)


def export_margins(report):
    writer = csv.writer(sys.stdout, lineterminator="\n")
    counts = ("tickets", "buyer_exceptions", "cost_exceptions")
    fields = MONEY + (("rejection",) if "rejections" in report else ())
    writer.writerow(["sale", "as_of", "bid", "buyer", *counts, *(k + "_usd" for k in fields)])
    for mill, r in report["by_mill"].items():
        writer.writerow([report["sale"], report["as_of"], mill, report["collections"]["buyer_by_bid"][mill],
                         *(r[k] for k in counts), *(decimal_text(r[k + "_cents"], 2) for k in fields)])


def export_tracts(report):
    job = report["job"]
    writer = csv.writer(sys.stdout, lineterminator="\n")
    fields = JOB_MONEY + (("rejection",) if "rejections" in report else ())
    writer.writerow(["sale", "as_of", "scope", "tract", "mill", "owner", "tickets",
                     *(k + "_usd" for k in fields)])
    for scope, rows in [("tract", job["by_tract"]), ("mill_cost", job["mill_costs"])]:
        for name, r in rows.items():
            identifiers = [name, ""] if scope == "tract" else ["", name]
            writer.writerow([report["sale"], report["as_of"], scope, *identifiers, r["owner"], r["tickets"],
                             *(decimal_text(r[k + "_cents"], 2) for k in fields)])


def display_margins(report):
    t, money = report["totals"], report["receipts"]
    print(f"Sim timber margins  |  {report['sale']} through {report['as_of']}  |  {t['tickets']} tickets")
    display_revisions(report["collections"])
    if "rejections" in report:
        print(f"Rejected trips {len(report['rejections'])}  |  included extra cost {dollars(t['rejection_cents'])}")
    if "job" in report:
        result = report["job"]["totals"]
        print(f"Job contribution after purchases {dollars(result['contribution_cents'])}"
              f"  |  receipts less all reserves {dollars(result['after_reserve_cents'])}")
        print("Mill results before timber purchase")
    print(f"Accepted gross {dollars(t['accepted_cents'])}  |  costs at terms {dollars(t['contract_cost_cents'])}"
          f"  |  contribution {dollars(t['contribution_cents'])}")
    for mill, r in report["by_mill"].items():
        print(f"  {mill}  |  contribution {dollars(r['contribution_cents'])}  |  usable {dollars(r['usable_cents'])}"
              f"  |  reserve {dollars(r['cost_reserve_cents'])}  |  left {dollars(r['after_reserve_cents'])}")
    print(f"Cleared {dollars(money['cleared_cents'])}  |  unapplied {dollars(money['unapplied_cents'])}"
          f"  |  on invoices under review {dollars(t['review_applied_cents'])}"
          f"  |  restricted {dollars(t['restricted_applied_cents'])}")
    coverage, reserve = t, t["cost_reserve_cents"]
    if "job" in report:
        job = report["job"]
        coverage = job["totals"]
        reserve = coverage["reserve_cents"]
        print("Tract contribution after timber purchase, before mill setup")
        for name, row in job["by_tract"].items():
            print(f"  {name}  |  {row['owner']}  |  purchase {dollars(row['purchase_cents'])}"
                  f"  |  contribution {dollars(row['contribution_cents'])}")
        print(f"Timber purchases {dollars(coverage['purchase_cents'])}  |  mill setup {dollars(coverage['setup_cents'])}"
              f"  |  owner excess reserved {dollars(coverage['owner_excess_cents'])}")
    print(f"Usable receipts {dollars(t['usable_cents'])}  |  cost reserve {dollars(reserve)}"
          f"  |  left after reserve {dollars(coverage['after_reserve_cents'])}")
    print(f"Due for follow-up {dollars(t['follow_up_cents'])}"
          f"  |  if all of it clears {dollars(coverage['after_follow_up_cents'])} after reserve")
    if report["collection_targets"]:
        print("To cover costs across this sale, check unapplied cash first, then verify these collection targets")
        for row in report["collection_targets"]:
            print(f"  {row['buyer']}  {row['invoice']} {row['part']}  |  {dollars(row['target_cents'])}"
                  f" of {dollars(row['follow_up_cents'])}")
    if report["uncovered_cents"]:
        print(f"Still uncovered if those targets clear  |  {dollars(report['uncovered_cents'])}")
    if t["buyer_exceptions"] or t["cost_exceptions"]:
        print(f"Review {t['buyer_exceptions']} buyer exceptions and {t['cost_exceptions']} contractor exceptions"
              f"  |  buyer short or missing {dollars(t['buyer_gap_cents'])}"
              f"  |  contractor excess or unmatched {dollars(t['service_excess_cents'] + t['service_unmatched_cents'])}")
    if "job" in report:
        if job["settlement"]["exception_count"]:
            print("Check excess owner payments with --settle before issuing further checks.")
        print("Cumulative job results before financing, overhead and tax. Verify actual bank balances.")
    else:
        print("Cumulative sale proceeds before timber purchase, financing, overhead and tax. Verify actual bank balances.")
