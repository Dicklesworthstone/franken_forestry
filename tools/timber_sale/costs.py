"""Compare submitted logging and freight bills with work on accepted mill tickets."""

from collections import Counter, defaultdict
import csv
import sys

from dispatch import decimal_text
from reconciliation import read_deliveries
from sale import amount, dollars, extension, iso_day, label, load_terms, product_key, rows, same_sale


SERVICES = ("logging", "haul")


def read_charges(directory, sale, units, bids, cutoff):
    bills, ids, totals = {}, set(), Counter()
    claims = defaultdict(list)
    header = "sale vendor bill issued amount_usd"
    for where, row in rows(directory / "cost_bills.csv", header, allow_empty=True):
        same_sale(row, sale, where)
        key = label(row["vendor"]), label(row["bill"])
        if key in bills:
            raise ValueError(f"{where} repeated vendor bill")
        bills[key] = iso_day(row["issued"]), amount(row, "amount_usd", where)

    header = "sale vendor bill line bid ticket service product unit quantity rate_usd amount_usd"
    for where, row in rows(directory / "cost_lines.csv", header, allow_empty=True):
        same_sale(row, sale, where)
        key = row["vendor"], row["bill"]
        line = label(row["line"])
        bid, ticket, service = row["bid"], label(row["ticket"]), row["service"]
        if key not in bills or (key, line) in ids:
            raise ValueError(f"{where} unknown bill or repeated line ID")
        if bid not in bids or bids[bid].form == "lump" or service not in SERVICES:
            raise ValueError(f"{where} expected a per-unit bid and logging or haul")
        ids.add((key, line))
        issued, _ = bills[key]
        product = product_key(row, units, where)
        quantity = amount(row, "quantity", where, 3)
        rate, charged = amount(row, "rate_usd", where), amount(row, "amount_usd", where)
        totals[key] += charged
        if issued <= cutoff:
            claims[bid, ticket, service].append(dict(vendor=key[0], bill=key[1], line=line,
                issued=issued.isoformat(), product=product, unit=row["unit"],
                quantity_thousandths=quantity, rate_cents=rate, amount_cents=charged))
    for key, (_, total) in bills.items():
        if key not in totals or totals[key] != total:
            raise ValueError(f"bill {key} needs detail totaling {dollars(total)}, got {dollars(totals[key])}")
    return {k: v for k, v in bills.items() if v[0] <= cutoff}, claims


def compare_service(key, delivery, charges, bid):
    mill, ticket, service = key
    issues = set()
    if len(charges) > 1:
        issues.add("duplicate")
    if delivery is None:
        issues.add("unmatched")
        day = accepted = rate = expected = None
    else:
        day, accepted = delivery
        rate = getattr(bid.rates[accepted["product"]], service)
        expected = extension(accepted["quantity_thousandths"], rate)
        if not charges:
            issues.add("missing")
        if bid.form == "pay_as_cut":
            issues.add("buyer_cost")

    for line in charges:
        quantity, price = line["quantity_thousandths"], line["rate_cents"]
        if extension(quantity, price) != line["amount_cents"]:
            issues.add("arithmetic")
        if price != getattr(bid.rates[line["product"]], service):
            issues.add("rate")
        if accepted:
            if accepted["unit"] != line["unit"]:
                raise ValueError(f"{mill} {ticket} changes measurement basis")
            if line["issued"] < day.isoformat():
                issues.add("before_delivery")
            if accepted["quantity_thousandths"] != quantity:
                issues.add("quantity")
            if accepted["product"] != line["product"]:
                issues.add("product")

    billed = sum(r["amount_cents"] for r in charges)
    # One expected charge even if several vendors bill the same service.
    return dict(bid=mill, ticket=ticket, service=service, delivered=day.isoformat() if day else None,
                accepted=accepted, rate_cents=rate, expected_cents=expected, billed_cents=billed,
                excess_cents=max(0, billed - expected) if accepted else 0,
                unmatched_cents=0 if accepted else billed,
                unbilled_cents=max(0, (expected or 0) - billed),
                reserve_cents=max(expected or 0, billed), issues=sorted(issues),
                charges=sorted(charges, key=lambda r: (r["vendor"], r["bill"], r["line"])))


def audit_costs(directory, cutoff, terms=None, deliveries=None):
    sale, units, bids = terms if terms is not None else load_terms(directory)
    if deliveries is None:
        per_unit = {name for name, bid in bids.items() if bid.form != "lump"}
        deliveries = read_deliveries(directory, sale, units, bids, per_unit)
    accepted = {k: v for k, v in deliveries.items() if v[0] <= cutoff}
    bills, claims = read_charges(directory, sale, units, bids, cutoff)
    keys = set(claims)
    for (mill, ticket), (_, row) in accepted.items():
        rate = bids[mill].rates[row["product"]]
        keys.update((mill, ticket, service) for service in SERVICES if getattr(rate, service))
    lines = [compare_service(k, accepted.get(k[:2]), claims.get(k, []), bids[k[0]]) for k in sorted(keys)]
    held = {(r["vendor"], r["bill"]) for item in lines if item["issues"] for r in item["charges"]}
    headers = [dict(vendor=k[0], bill=k[1], issued=day.isoformat(), amount_cents=total, review=k in held)
               for k, (day, total) in sorted(bills.items())]
    fields = ("expected_cents", "billed_cents", "excess_cents", "unmatched_cents", "unbilled_cents", "reserve_cents")
    totals = {k: sum(item[k] or 0 for item in lines) for k in fields}
    return dict(sale=sale, as_of=cutoff.isoformat(), deliveries=len(accepted),
                exception_count=sum(bool(item["issues"]) for item in lines),
                review_bill_cents=sum(bills[k][1] for k in held),
                totals=totals, bills=headers, lines=lines)


def exceptions(report):
    def priority(item):
        return -item["excess_cents"] - item["unmatched_cents"], -item["unbilled_cents"]
    return sorted((item for item in report["lines"] if item["issues"]), key=priority)


def reference(line):
    return f"{line['vendor']} / {line['bill']} line {line['line']}"


def display_costs(report):
    t = report["totals"]
    print(f"Sim contractor bills  |  {report['sale']} through {report['as_of']}  |  {report['deliveries']} tickets")
    print(f"Expected {dollars(t['expected_cents'])}  |  billed {dollars(t['billed_cents'])}"
          f"  |  reserve pending review {dollars(t['reserve_cents'])}")
    print(f"Above terms {dollars(t['excess_cents'])}  |  unmatched {dollars(t['unmatched_cents'])}"
          f"  |  work still unbilled {dollars(t['unbilled_cents'])}")
    print(f"{report['exception_count']} ticket services to check")
    for item in exceptions(report):
        amount_due = item["expected_cents"]
        expected = "unknown" if amount_due is None else dollars(amount_due)
        print(f"  {item['bid']} {item['ticket']} {item['service']}  |  {', '.join(item['issues'])}"
              f"  |  expected {expected}  |  billed {dollars(item['billed_cents'])}")
        for charge in item["charges"]:
            print(f"    {reference(charge)}  |  {dollars(charge['amount_cents'])}")
    print(f"Review these whole bills before payment  |  face value {dollars(report['review_bill_cents'])}")
    for bill in report["bills"]:
        if bill["review"]:
            print(f"  {bill['vendor']} / {bill['bill']}  |  {dollars(bill['amount_cents'])}")
    print("Bill face values include all lines. Verify tickets and terms before acting.")


def export_costs(report):
    writer = csv.writer(sys.stdout, lineterminator="\n")
    fields = ("expected", "billed", "excess", "unmatched", "unbilled", "reserve")
    writer.writerow(["sale", "as_of", "bid", "ticket", "service", "issues", "delivered", "product", "unit",
                     "quantity", "rate_usd", *(k + "_usd" for k in fields), "bill_lines"])
    for item in exceptions(report):
        a = item["accepted"]
        details = [a["product"], a["unit"], decimal_text(a["quantity_thousandths"], 3),
                   decimal_text(item["rate_cents"], 2)] if a else [""] * 4
        amounts = [decimal_text(item[k + "_cents"], 2) if item[k + "_cents"] is not None else "" for k in fields]
        refs = " | ".join(f"{reference(r)} {r['product']} {decimal_text(r['quantity_thousandths'], 3)}"
                          f" {r['unit']} at {dollars(r['rate_cents'])} = {dollars(r['amount_cents'])}"
                          for r in item["charges"])
        writer.writerow([report["sale"], report["as_of"], item["bid"], item["ticket"], item["service"],
                         "|".join(item["issues"]), item["delivered"], *details, *amounts, refs])
