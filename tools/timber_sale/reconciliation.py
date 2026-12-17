"""Match a sale's accepted scale tickets to gross invoice detail across mills."""

from collections import Counter
import csv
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


def read_delivery_lines(directory, sale, units, bids, owners, invoices):
    deliveries = read_deliveries(directory, sale, units, bids, owners)
    billed, totals = {}, Counter()
    header = "sale bid invoice ticket product unit quantity price_usd gross_usd"
    for where, row in rows(directory / "invoice_lines.csv", header, allow_empty=True):
        same_sale(row, sale, where)
        bid, invoice = row["bid"], row["invoice"]
        key = bid, label(row["ticket"])
        if invoice not in invoices or invoices[invoice].bid != bid:
            raise ValueError(f"{where} missing invoice or wrong mill")
        if key in billed:
            raise ValueError(f"{where} ticket already billed at this mill")
        if key in deliveries and deliveries[key][0] > invoices[invoice].issued:
            raise ValueError(f"{where} invoice precedes delivery")
        line = ticket_amounts(row, where, units, bids[bid], True)
        billed[key] = invoice, line
        totals[invoice] += line["gross_cents"]
    for key, invoice in invoices.items():
        expected = sum(invoice.parts.values())
        if totals[key] != expected:
            raise ValueError(f"invoice {key} detail totals {dollars(totals[key])}, expected {dollars(expected)}")
    return deliveries, billed


def reconcile_deliveries(directory, sale, units, bids, owners, invoices, cutoff):
    deliveries, billed = read_delivery_lines(directory, sale, units, bids, owners, invoices)
    # A later invoice must not hide a delivery that was still unbilled at cutoff.
    delivered = {k: v for k, v in deliveries.items() if v[0] <= cutoff}
    posted = {k: v for k, v in billed.items() if invoices[v[0]].issued <= cutoff}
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
