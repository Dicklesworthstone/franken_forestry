"""Match a sale's accepted scale tickets to gross invoice detail across mills."""

import csv
from itertools import groupby
import sys

from dispatch import decimal_text
from sale import dollars, iso_day, label, rows, same_sale
from settlement import compare_load, ticket_amounts


def delivery_rows(directory, sale):
    seen = set()
    header = "sale bid ticket delivered product unit quantity"
    for where, row in rows(directory / "deliveries.csv", header, allow_empty=True):
        same_sale(row, sale, where)
        key = label(row["bid"]), label(row["ticket"])
        if key in seen:
            raise ValueError(f"{where} duplicate delivery")
        seen.add(key)
        yield where, row, key, iso_day(row["delivered"])


def read_deliveries(directory, sale, units, bids, owners):
    deliveries = {}
    for where, row, key, day in delivery_rows(directory, sale):
        if key[0] not in owners:
            raise ValueError(f"{where} unknown buyer mapping")
        deliveries[key] = day, ticket_amounts(row, where, units, bids[key[0]], False)
    return deliveries


def read_delivery_lines(directory, sale, units, bids, owners, history, cutoff, has_revisions):
    """Validate every statement, retaining only the ticket assignments at close of day."""
    deliveries = read_deliveries(directory, sale, units, bids, owners)
    statements = {(key, v.reference): v for key, versions in history.items() for v in versions}
    detail = {k: {} for k in statements}
    sheets = [("invoice_lines.csv", "sale bid invoice ")]
    if has_revisions:
        sheets.append(("invoice_revision_lines.csv", "sale bid invoice reference "))
    for filename, prefix in sheets:
        header = prefix + "ticket product unit quantity price_usd gross_usd"
        for where, row in rows(directory / filename, header, allow_empty=True):
            same_sale(row, sale, where)
            bid, ticket = row["bid"], label(row["ticket"])
            key = row["invoice"], row.get("reference")
            if key not in statements or statements[key].bid != bid:
                raise ValueError(f"{where} missing invoice, unknown revision or wrong mill")
            if ticket in detail[key]:
                raise ValueError(f"{where} ticket already billed on this statement")
            if (bid, ticket) in deliveries and deliveries[bid, ticket][0] > statements[key].posted:
                raise ValueError(f"{where} invoice precedes delivery")
            detail[key][ticket] = ticket_amounts(row, where, units, bids[bid], True)

    events = sorted((v.posted, key, i) for key, versions in history.items() for i, v in enumerate(versions))
    active, posted, revisions = {}, None, []
    for day, events_today in groupby(events, key=lambda event: event[0]):
        if day > cutoff and posted is None:
            posted = active.copy()
        # Retire all superseded documents first. A ticket can change invoices
        # on one day, but can never appear twice in the resulting statement.
        today = list(events_today)
        for _, key, i in today:
            if i:
                prior = history[key][i - 1]
                for ticket in detail[key, prior.reference]:
                    del active[prior.bid, ticket]
        for _, key, i in today:
            bill = history[key][i]
            lines = detail[key, bill.reference]
            total = sum(line["gross_cents"] for line in lines.values())
            expected = sum(bill.parts.values())
            if total != expected:
                raise ValueError(f"invoice {key} on {day} detail totals {dollars(total)}, expected {dollars(expected)}")
            for ticket, line in lines.items():
                if (bill.bid, ticket) in active:
                    raise ValueError(f"ticket {ticket} already billed at {bill.bid} on {day}")
                active[bill.bid, ticket] = key, line
            if i and day <= cutoff:
                prior = history[key][i - 1]
                revisions.append(dict(invoice=key, bid=bill.bid, reference=bill.reference, posted=day.isoformat(),
                                      amount_cents=total, change_cents=total - sum(prior.parts.values()),
                                      parts_cents=bill.parts, lines=lines,
                                      due={p: d.isoformat() if d else None for p, d in bill.due.items()}))
    return deliveries, active if posted is None else posted, revisions


def reconcile_deliveries(deliveries, posted, bids, owners, cutoff):
    # A later invoice must not hide a delivery that was still unbilled at cutoff.
    delivered = {k: v for k, v in deliveries.items() if v[0] <= cutoff}
    fields = ("expected_cents", "billed_cents", "unbilled_cents", "short_cents",
              "excess_cents", "unmatched_cents", "gross_gap_cents")
    by_buyer = {b: dict.fromkeys(fields, 0) for b in sorted(set(owners.values()))}
    review, lines = set(), []
    for key in sorted(delivered.keys() | posted.keys()):
        bid, ticket = key
        buyer = owners[bid]
        day, accepted = delivered.get(key, (None, None))
        invoice, stated = posted.get(key, (None, None))
        line = compare_load(ticket, accepted, stated, bids[bid])
        if line["issues"] and invoice:
            # Cash is allocated at invoice level. A ticket discrepancy holds
            # this whole invoice, without blocking other bills for this buyer.
            review.add(invoice)
        line.update(bid=bid, buyer=buyer, invoice=invoice,
                    delivered=day.isoformat() if day else None,
                    days_since_delivery=(cutoff - day).days if day else None)
        lines.append(line)
        account = by_buyer[buyer]
        if accepted:
            account["expected_cents"] += accepted["gross_cents"]
        if stated:
            account["billed_cents"] += stated["gross_cents"]
        if not accepted:
            account["unmatched_cents"] += stated["gross_cents"]
        elif not stated:
            account["unbilled_cents"] += accepted["gross_cents"]
        else:
            delta = line["difference_cents"]
            account["short_cents"] += max(delta, 0)
            account["excess_cents"] += max(-delta, 0)
    for account in by_buyer.values():
        account["gross_gap_cents"] = account["unbilled_cents"] + account["short_cents"]
    totals = {k: sum(a[k] for a in by_buyer.values()) for k in fields}
    return dict(deliveries=len(delivered), billed_lines=len(posted),
                exception_count=sum(bool(line["issues"]) for line in lines),
                review_invoices=sorted(review), totals=totals, by_buyer=by_buyer, lines=lines)


def corrections(report):
    def priority(line):
        gap = line["difference_cents"]
        if gap is None:
            return 1, -line["stated"]["gross_cents"]
        return (0, -gap) if gap > 0 else (1, gap)

    return sorted((r for r in report["lines"] if r["issues"]), key=priority)


def display_reconciliation(report):
    t = report["totals"]
    print(f"\n{report['deliveries']} accepted tickets {dollars(t['expected_cents'])}"
          f"  |  {report['billed_lines']} billed lines {dollars(t['billed_cents'])}")
    print(f"Gross to investigate {dollars(t['gross_gap_cents'])}  |  unbilled {dollars(t['unbilled_cents'])}"
          f"  |  billed short {dollars(t['short_cents'])}")
    print(f"Excess {dollars(t['excess_cents'])}  |  unmatched credits {dollars(t['unmatched_cents'])}")
    print(f"Hold for review before following up  |  {', '.join(report['review_invoices']) or 'none'}")
    for line in corrections(report):
        gap = line["difference_cents"]
        value = dollars(gap) if gap is not None else dollars(line["stated"]["gross_cents"]) + " credit"
        age = f"  |  delivered {line['delivered']}" if line["delivered"] else ""
        print(f"  {line['buyer']}  {line['bid']}  ticket {line['ticket']}  {line['invoice'] or 'unbilled'}"
              f"  |  {', '.join(line['issues'])}  {value}{age}")
    print("Review against source tickets. Only verified corrections should change the invoice book.")


def export_corrections(book):
    writer = csv.writer(sys.stdout, lineterminator="\n")
    fields = ("buyer", "bid", "ticket", "delivered", "days_since_delivery", "invoice")
    details = ("product", "unit", "quantity", "price_usd", "gross_usd")
    causes = ("missing", "quantity", "product", "rate", "arithmetic")
    writer.writerow(["sale", "as_of", *fields, "issues", "difference_usd"]
                    + [side + "_" + k for side in ("accepted", "billed") for k in details]
                    + [k + "_difference_usd" for k in causes])
    for line in corrections(book["reconciliation"]):
        gap = line["difference_cents"]
        row = [book["sale"], book["as_of"], *(line[k] for k in fields), "|".join(line["issues"]),
               decimal_text(gap, 2) if gap is not None else ""]
        for part in (line["accepted"], line["stated"]):
            if part:
                row.extend([part["product"], part["unit"], decimal_text(part["quantity_thousandths"], 3),
                            decimal_text(part["price_cents"], 2), decimal_text(part["gross_cents"], 2)])
            else:
                row.extend([""] * len(details))
        writer.writerow(row + [decimal_text(line["causes_cents"].get(k, 0), 2) for k in causes])
