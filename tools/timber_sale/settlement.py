"""Check a batch of accepted scale tickets against the gross statement for one bid."""

import csv
import sys

from sale import amount, dollars, extension, label, load_terms, product_key, rows, same_sale


def ticket_amounts(row, where, units, bid, statement):
    product = product_key(row, units, where)
    quantity = amount(row, "quantity", where, 3)
    if not statement and quantity == 0:
        raise ValueError(f"{where} accepted quantity must be positive")
    price = amount(row, "price_usd", where) if statement else bid.rates[product].price
    gross = amount(row, "gross_usd", where) if statement else extension(quantity, price)
    return dict(product=product, unit=units[product], quantity_thousandths=quantity,
                price_cents=price, gross_cents=gross)


def read_loads(path, sale, name, units, bid, statement=False):
    header = "sale bid ticket product unit quantity"
    if statement:
        header += " price_usd gross_usd"
    loads = {}
    for where, row in rows(path, header, allow_empty=statement):
        same_sale(row, sale, where)
        if row["bid"] != name:
            raise ValueError(f"{where} wrong bid, expected {name!r}")
        ticket = label(row["ticket"])
        if ticket in loads:
            raise ValueError(f"{where} duplicate ticket {ticket!r}")
        loads[ticket] = ticket_amounts(row, where, units, bid, statement)
    return loads


def compare_load(ticket, accepted, stated, bid):
    if accepted is None:
        return dict(ticket=ticket, accepted=None, stated=stated, issues=["unmatched"],
                    difference_cents=None, causes_cents={})
    gross = accepted["gross_cents"]
    if stated is None:
        return dict(ticket=ticket, accepted=accepted, stated=None, issues=["missing"],
                    difference_cents=gross, causes_cents={"missing": gross})
    if accepted["unit"] != stated["unit"]:
        raise ValueError(f"ticket {ticket!r} changes measurement basis")
    # Reprice one change at a time. Differences telescope even for fractional loads.
    qty = stated["quantity_thousandths"]
    changed_quantity = extension(qty, accepted["price_cents"])
    agreed_price = bid.rates[stated["product"]].price
    changed_product = extension(qty, agreed_price)
    changed_rate = extension(qty, stated["price_cents"])
    causes = dict(quantity=gross - changed_quantity, product=changed_quantity - changed_product,
                  rate=changed_product - changed_rate, arithmetic=changed_rate - stated["gross_cents"])
    # Even an offsetting or sub-cent change belongs on the exceptions list.
    issues = []
    if qty != accepted["quantity_thousandths"]:
        issues.append("quantity")
    if accepted["product"] != stated["product"]:
        issues.append("product")
    if stated["price_cents"] != agreed_price:
        issues.append("rate")
    if causes["arithmetic"]:
        issues.append("arithmetic")
    return dict(ticket=ticket, accepted=accepted, stated=stated, issues=issues,
                difference_cents=gross - stated["gross_cents"], causes_cents=causes)


def audit(directory, name, statement):
    sale, units, bids = load_terms(directory)
    if name not in bids or bids[name].form == "lump":
        raise ValueError("select a pay_as_cut or delivered bid from bids.csv")
    bid = bids[name]
    tickets = read_loads(directory / "tickets.csv", sale, name, units, bid)
    stated = read_loads(statement, sale, name, units, bid, statement=True)
    lines = [compare_load(k, tickets.get(k), stated.get(k), bid) for k in sorted(tickets.keys() | stated.keys())]
    expected = sum(x["gross_cents"] for x in tickets.values())
    reported = sum(x["gross_cents"] for x in stated.values())
    unknown = sum(stated[k]["gross_cents"] for k in stated.keys() - tickets.keys())
    missing = sum(tickets[k]["gross_cents"] for k in tickets.keys() - stated.keys())
    matched = [line["difference_cents"] for line in lines if line["accepted"] and line["stated"]]
    short = sum(d for d in matched if d > 0)
    excess = -sum(d for d in matched if d < 0)
    return dict(sale=sale, bid=name, form=bid.form, tickets=len(tickets), statement_rows=len(stated),
                exception_count=sum(bool(line["issues"]) for line in lines),
                expected_cents=expected, stated_cents=reported, difference_cents=expected - reported,
                missing_cents=missing, matched_short_cents=short, gross_short_cents=missing + short,
                matched_excess_cents=excess, unmatched_cents=unknown, lines=lines)


def exceptions(report):
    def exposure(line):
        if line["accepted"] is None:
            return line["stated"]["gross_cents"]
        return abs(line["difference_cents"])

    return sorted((line for line in report["lines"] if line["issues"]), key=exposure, reverse=True)


def display_audit(report):
    print(f"Sim gross statement  |  {report['sale']}  |  {report['bid']}  |  "
          f"{report['tickets']} tickets  |  {report['statement_rows']} statement rows")
    print(f"Expected {dollars(report['expected_cents'])}  |  stated {dollars(report['stated_cents'])}"
          f"  |  net difference {dollars(report['difference_cents'])}")
    print(f"Gross short {dollars(report['gross_short_cents'])}  "
          f"(missing {dollars(report['missing_cents'])}, matched short {dollars(report['matched_short_cents'])})")
    print(f"Matched excess {dollars(report['matched_excess_cents'])}"
          f"  |  unmatched statement {dollars(report['unmatched_cents'])}")
    print(f"\n{report['exception_count']} tickets to review  |  positive amounts are shortages")

    def describe(load):
        if not load:
            return "absent"
        q = load["quantity_thousandths"]
        return (f"{load['product']} {q//1000}.{q%1000:03} {load['unit']} "
                f"at {dollars(load['price_cents'])}  |  gross {dollars(load['gross_cents'])}")

    for line in exceptions(report):
        causes = [f"{k} {dollars(line['causes_cents'][k])}" if k in line["causes_cents"] else k
                  for k in line["issues"]]
        total = "" if line["difference_cents"] is None else f"  {dollars(line['difference_cents'])}"
        print(f"  {line['ticket']}{total}  |  " + "  |  ".join(causes))
        print("    expected  " + describe(line["accepted"]))
        print("    stated    " + describe(line["stated"]))
    print("Gross comparison only. Verify the underlying tickets and terms before treating any amount as due.")


def export_exceptions(report):
    writer = csv.writer(sys.stdout, lineterminator="\n")
    fields = ["product", "unit", "quantity_thousandths", "price_cents", "gross_cents"]
    causes = ["missing", "quantity", "product", "rate", "arithmetic"]
    writer.writerow(["sale", "bid", "ticket", "issues", "difference_cents"]
                    + [f"{side}_{key}" for side in ("accepted", "stated") for key in fields]
                    + [key + "_cents" for key in causes])
    for line in exceptions(report):
        writer.writerow([report["sale"], report["bid"], line["ticket"],
                         "|".join(line["issues"]), line["difference_cents"]]
                        + [(line[side] or {}).get(key) for side in ("accepted", "stated") for key in fields]
                        + [line["causes_cents"].get(key) for key in causes])
