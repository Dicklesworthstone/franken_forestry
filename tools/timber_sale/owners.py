"""Landowner balances on signed purchases, accepted mill scale and supplied payments."""

import csv
import sys

from dispatch import decimal_text
from reconciliation import delivery_rows
from sale import amount, dollars, extension, iso_day, label, rows, same_sale, stumpage_terms


def purchases(directory):
    sale, contracts = None, {}
    for where, row in rows(directory / "purchases.csv", "sale tract owner signed form fixed_usd"):
        if sale is None:
            sale = label(row["sale"])
        same_sale(row, sale, where)
        name, form = label(row["tract"]), row["form"]
        if name in contracts or form not in ("fixed", "pay_as_cut"):
            raise ValueError(f"{where} duplicate tract or unknown purchase form")
        if (form == "fixed") != bool(row["fixed_usd"]):
            raise ValueError(f"{where} fixed_usd applies only to fixed purchases and is required for them")
        fixed = amount(row, "fixed_usd", where) if form == "fixed" else None
        contracts[name] = dict(owner=label(row["owner"]), signed=iso_day(row["signed"]).isoformat(),
                               form=form, fixed_cents=fixed, minimum_cents=None, products={}, tickets=[], payments=[])
    variable = {k for k, v in contracts.items() if v["form"] == "pay_as_cut"}
    if variable:
        terms = stumpage_terms(directory, sale, variable)
        if terms.keys() != variable:
            raise ValueError(f"stumpage.csv missing terms for {sorted(variable - terms.keys())}")
        for name, entry in terms.items():
            contracts[name]["minimum_cents"] = entry["minimum_cents"]
            for grade, price in entry["rates_cents"].items():
                contracts[name]["products"][grade] = dict(unit=entry["units"][grade], rate_cents=price,
                                                          quantity_thousandths=0)
    return sale, contracts


def accepted_scale(directory, sale, contracts, cutoff):
    origins = {}
    for where, row in rows(directory / "origins.csv", "sale bid ticket tract", allow_empty=True):
        same_sale(row, sale, where)
        key = label(row["bid"]), label(row["ticket"])
        if key in origins or row["tract"] not in contracts:
            raise ValueError(f"{where} duplicate ticket origin or unknown tract")
        origins[key] = row["tract"]

    units = {}
    for where, row, key, day in delivery_rows(directory, sale):
        if key not in origins:
            raise ValueError(f"{where} missing origin for {key}")
        tract = contracts[origins.pop(key)]
        product, unit = label(row["product"]), label(row["unit"])
        quantity = amount(row, "quantity", where, 3)
        if day.isoformat() < tract["signed"] or not quantity:
            raise ValueError(f"{where} expected positive accepted scale on or after signing")
        if units.setdefault(product, unit) != unit:
            raise ValueError(f"{where} inconsistent units for {product}")
        details = tract["products"]
        if tract["form"] == "pay_as_cut" and (product not in details or details[product]["unit"] != unit):
            raise ValueError(f"{where} missing stumpage rate or wrong unit for {key}")
        if day <= cutoff:
            grade = details.setdefault(product, dict(unit=unit, rate_cents=None, quantity_thousandths=0))
            grade["quantity_thousandths"] += quantity
            tract["tickets"].append(dict(bid=key[0], ticket=key[1], delivered=day.isoformat(),
                                         product=product, unit=unit, quantity_thousandths=quantity))
    if origins:
        raise ValueError(f"origins.csv has no accepted delivery for {min(origins)}")


def owner_payments(directory, sale, contracts, cutoff):
    seen = set()
    header = "sale tract owner payment issued cleared returned amount_usd"
    for where, row in rows(directory / "owner_payments.csv", header, allow_empty=True):
        same_sale(row, sale, where)
        tract, ref = contracts.get(row["tract"]), label(row["payment"])
        value = amount(row, "amount_usd", where)
        if not tract or row["owner"] != tract["owner"] or ref in seen or not value:
            raise ValueError(f"{where} wrong tract or owner, duplicate payment or zero amount")
        seen.add(ref)
        issued = iso_day(row["issued"])
        cleared = iso_day(row["cleared"]) if row["cleared"] else None
        returned = iso_day(row["returned"]) if row["returned"] else None
        if (issued.isoformat() < tract["signed"] or (cleared and cleared < issued)
                or (returned and returned < (cleared or issued))):
            raise ValueError(f"{where} invalid payment chronology")
        if issued <= cutoff:
            status = "pending"
            if returned and returned <= cutoff:
                status = "returned"
            elif cleared and cleared <= cutoff:
                status = "cleared"
            tract["payments"].append(dict(payment=ref, issued=issued.isoformat(), amount_cents=value, status=status,
                                          cleared=cleared.isoformat() if cleared and cleared <= cutoff else None,
                                          returned=returned.isoformat() if status == "returned" else None))


MONEY = ("scaled", "top_up", "purchase", "cleared", "pending", "returned", "open", "uncommitted",
         "cleared_excess", "excess", "reserve")


def settle(directory, cutoff):
    sale, contracts = purchases(directory)
    accepted_scale(directory, sale, contracts, cutoff)
    owner_payments(directory, sale, contracts, cutoff)
    active = {k: v for k, v in sorted(contracts.items()) if v["signed"] <= cutoff.isoformat()}
    totals = dict.fromkeys([key + "_cents" for key in MONEY], 0)
    for tract in active.values():
        tract["tickets"].sort(key=lambda x: (x["delivered"], x["bid"], x["ticket"]))
        tract["payments"].sort(key=lambda x: (x["issued"], x["payment"]))
        # One extension per product over all accepted tickets and mills,
        # matching the contracted scale basis used when pricing a cut.
        scaled = 0
        for grade in tract["products"].values():
            if grade["rate_cents"] is not None:
                grade["scaled_cents"] = extension(grade["quantity_thousandths"], grade["rate_cents"])
                scaled += grade["scaled_cents"]
        top_up = max(0, (tract["minimum_cents"] or 0) - scaled)
        purchase = tract["fixed_cents"] if tract["form"] == "fixed" else scaled + top_up
        for status in ("cleared", "pending", "returned"):
            tract[status + "_cents"] = sum(p["amount_cents"] for p in tract["payments"] if p["status"] == status)
        cleared = tract["cleared_cents"]
        live = cleared + tract["pending_cents"]
        # Compute these before combining tracts. One owner's excess cannot
        # cover another owner's open balance, even when totals agree.
        tract.update(scaled_cents=scaled, top_up_cents=top_up, purchase_cents=purchase,
                     open_cents=max(0, purchase - cleared), uncommitted_cents=max(0, purchase - live),
                     cleared_excess_cents=max(0, cleared - purchase), excess_cents=max(0, live - purchase),
                     reserve_cents=max(purchase, live))
        for key in totals:
            totals[key] += tract[key]
    return dict(sale=sale, as_of=cutoff.isoformat(), by_tract=active, totals=totals,
                exception_count=sum(t["excess_cents"] > 0 for t in active.values()))


def display_settlement(report):
    print(f"Sim owner settlement  |  {report['sale']} through {report['as_of']}")
    for name, t in report["by_tract"].items():
        print(f"  {name}  |  {t['owner']}  |  {len(t['tickets'])} tickets  |  {t['form']}"
              f"  |  purchase {dollars(t['purchase_cents'])}")
        if t["form"] == "pay_as_cut":
            print(f"    Scale {dollars(t['scaled_cents'])}  |  minimum {dollars(t['minimum_cents'])}"
                  f"  |  top-up {dollars(t['top_up_cents'])}")
        print(f"    Cleared {dollars(t['cleared_cents'])}  |  pending {dollars(t['pending_cents'])}"
              f"  |  returned {dollars(t['returned_cents'])}  |  open {dollars(t['open_cents'])}")
        print(f"    Open beyond pending {dollars(t['uncommitted_cents'])}  |  excess including pending {dollars(t['excess_cents'])}")
        for p in t["payments"]:
            if p["status"] != "cleared" or t["excess_cents"]:
                print(f"      {p['payment']}  {p['status']}  {dollars(p['amount_cents'])}")
    t = report["totals"]
    print(f"Total purchase {dollars(t['purchase_cents'])}  |  open beyond pending {dollars(t['uncommitted_cents'])}"
          f"  |  excess to review {dollars(t['excess_cents'])}  |  reserve {dollars(t['reserve_cents'])}")
    print("Check advances, returns and pending checks before paying. Balances exclude due dates and deductions.")


def export_settlement(report):
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["sale", "as_of", "tract", "owner", "signed", "form", "tickets", "fixed_usd", "minimum_usd",
                     *(key + "_usd" for key in MONEY)])
    for name, t in report["by_tract"].items():
        writer.writerow([report["sale"], report["as_of"], name, t["owner"], t["signed"], t["form"], len(t["tickets"]),
                         *(decimal_text(t[k], 2) if t[k] is not None else "" for k in ("fixed_cents", "minimum_cents")),
                         *(decimal_text(t[key + "_cents"], 2) for key in MONEY)])
