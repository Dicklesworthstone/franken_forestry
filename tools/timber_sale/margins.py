"""Delivered timber contribution and coverage of job costs by cleared receipts."""

import csv
import sys

from costs import audit_costs
from dispatch import decimal_text
from receivables import balances
from sale import dollars, iso_day, load_terms


MONEY = ("accepted", "invoiced", "buyer_gap", "buyer_excess", "buyer_unmatched",
         "commission", "setup", "logging", "haul", "contract_cost", "contribution",
         "service_billed", "service_unbilled", "service_excess", "service_unmatched",
         "cost_reserve", "applied", "review_applied", "restricted_applied", "usable",
         "after_reserve", "follow_up", "after_follow_up")


def margins(directory, cutoff):
    terms = load_terms(directory)
    _, _, bids = terms
    book = balances(directory, cutoff, terms, reconcile=True)
    detail = book["reconciliation"]
    # Both sides must use exactly the same accepted tickets at the cutoff.
    deliveries = {(r["bid"], r["ticket"]): (iso_day(r["delivered"]), r["accepted"])
                  for r in detail["lines"] if r["accepted"]}
    costs = audit_costs(directory, cutoff, terms, deliveries)
    by_mill = {mill: dict.fromkeys(["tickets", "buyer_exceptions", "cost_exceptions",
                                    *(k + "_cents" for k in MONEY)], 0)
               for mill in sorted(book["buyer_by_bid"])}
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
            if key in review:
                result["review_applied_cents"] += part["applied_cents"]
            elif part["bucket"] in ("disputed", "held"):
                result["restricted_applied_cents"] += part["applied_cents"]
            else:
                result["usable_cents"] += part["applied_cents"]
    for row in book["queue"]:
        by_mill[row["bid"]]["follow_up_cents"] += row["follow_up_cents"]

    for r in by_mill.values():
        charges = r["commission_cents"] + r["setup_cents"]
        r["contract_cost_cents"] = charges + r["logging_cents"] + r["haul_cents"]
        r["contribution_cents"] = r["accepted_cents"] - r["contract_cost_cents"]
        r["cost_reserve_cents"] += charges
        r["after_reserve_cents"] = r["usable_cents"] - r["cost_reserve_cents"]
        r["after_follow_up_cents"] = r["after_reserve_cents"] + r["follow_up_cents"]

    totals = {key: sum(r[key] for r in by_mill.values()) for key in next(iter(by_mill.values()))}
    receipts = {key: sum(r[key] for r in book["buyers"].values())
                for key in ("cleared_cents", "unapplied_cents", "pending_cents", "returned_cents")}
    # If proceeds can be pooled across this sale, collecting the largest
    # eligible amounts first covers the gap with the fewest invoice parts.
    # Only the last part may need a partial collection. Never count it as cash.
    gap = max(0, -totals["after_reserve_cents"])
    targets = []
    for row in book["queue"]:
        part = min(gap, row["follow_up_cents"])
        if part:
            targets.append(dict(buyer=row["buyer"], bid=row["bid"], invoice=row["invoice"],
                                part=row["part"], follow_up_cents=row["follow_up_cents"], target_cents=part))
            gap -= part
    return dict(sale=book["sale"], as_of=book["as_of"], by_mill=by_mill, totals=totals,
                exception_count=detail["exception_count"] + costs["exception_count"],
                collection_targets=targets, uncovered_cents=gap,
                receipts=receipts, collections=book, costs=costs)


def export_margins(report):
    writer = csv.writer(sys.stdout, lineterminator="\n")
    counts = ("tickets", "buyer_exceptions", "cost_exceptions")
    writer.writerow(["sale", "as_of", "bid", "buyer", *counts, *(k + "_usd" for k in MONEY)])
    for mill, r in report["by_mill"].items():
        writer.writerow([report["sale"], report["as_of"], mill, report["collections"]["buyer_by_bid"][mill],
                         *(r[k] for k in counts), *(decimal_text(r[k + "_cents"], 2) for k in MONEY)])


def display_margins(report):
    t, money = report["totals"], report["receipts"]
    print(f"Sim timber margins  |  {report['sale']} through {report['as_of']}  |  {t['tickets']} tickets")
    print(f"Accepted gross {dollars(t['accepted_cents'])}  |  costs at terms {dollars(t['contract_cost_cents'])}"
          f"  |  contribution {dollars(t['contribution_cents'])}")
    for mill, r in report["by_mill"].items():
        print(f"  {mill}  |  contribution {dollars(r['contribution_cents'])}  |  usable {dollars(r['usable_cents'])}"
              f"  |  reserve {dollars(r['cost_reserve_cents'])}  |  left {dollars(r['after_reserve_cents'])}")
    print(f"Cleared {dollars(money['cleared_cents'])}  |  unapplied {dollars(money['unapplied_cents'])}"
          f"  |  on invoices under review {dollars(t['review_applied_cents'])}"
          f"  |  restricted {dollars(t['restricted_applied_cents'])}")
    print(f"Usable receipts {dollars(t['usable_cents'])}  |  cost reserve {dollars(t['cost_reserve_cents'])}"
          f"  |  left after reserve {dollars(t['after_reserve_cents'])}")
    print(f"Due for follow-up {dollars(t['follow_up_cents'])}"
          f"  |  if all of it clears {dollars(t['after_follow_up_cents'])} after reserve")
    if report["collection_targets"]:
        print("To cover costs across this sale, check unapplied cash first, then verify these collection targets")
        for row in report["collection_targets"]:
            print(f"  {row['buyer']}  {row['invoice']} {row['part']}  |  {dollars(row['target_cents'])}"
                  f" of {dollars(row['follow_up_cents'])}")
    if report["uncovered_cents"]:
        print(f"Still uncovered if those targets clear  |  {dollars(report['uncovered_cents'])}")
    if report["exception_count"]:
        print(f"Review {t['buyer_exceptions']} buyer exceptions and {t['cost_exceptions']} contractor exceptions"
              f"  |  buyer short or missing {dollars(t['buyer_gap_cents'])}"
              f"  |  contractor excess or unmatched {dollars(t['service_excess_cents'] + t['service_unmatched_cents'])}")
    print("Cumulative sale proceeds before timber purchase, financing, overhead and tax. Verify actual bank balances.")
