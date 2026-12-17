"""Compare fixed and pay-as-cut purchases before committing to harvest."""

from collections import Counter
from itertools import product
from math import prod

from compare import mean, percent
from finance import CASH
from portfolio import MAX_CASE_PLANS, describe, display_backups, prefer
from sale import BASIS, amount, dollars, extension, product_key, rows, same_sale


def payment(book, name, scaled=None, minimum=None):
    ask = book.tracts[name].ask
    if scaled is None:
        paid = dict.fromkeys(book.weights, ask)
    else:
        paid = {case: max(minimum, value) for case, value in scaled.items()}
    expected = sum(book.weights[k] * v for k, v in paid.items())
    return dict(form="fixed" if scaled is None else "pay_as_cut", ask_cents=ask,
                minimum_cents=minimum, by_case_cents=paid, expected_cent_bp=expected,
                change_from_ask_cent_bp=expected - ask * BASIS)


def read_offers(directory, book):
    rates, minimums = {}, {}
    header = "sale tract product unit rate_usd minimum_usd"
    for where, row in rows(directory / "stumpage.csv", header):
        same_sale(row, book.name, where)
        name = row["tract"]
        if name not in book.tracts:
            raise ValueError(f"{where} unknown tract")
        grade = product_key(row, book.tracts[name].products, where)
        prices = rates.setdefault(name, {})
        minimum = amount(row, "minimum_usd", where)
        if minimums.setdefault(name, minimum) != minimum or grade in prices:
            raise ValueError(f"{where} repeated product or inconsistent tract minimum")
        prices[grade] = amount(row, "rate_usd", where)

    offers = {}
    for name, prices in sorted(rates.items()):
        tract = book.tracts[name]
        if prices.keys() != tract.products.keys():
            raise ValueError(f"stumpage.csv needs a rate for every product on {name}")
        scaled = {k: sum(extension(q, prices[g]) for g, q in c.quantities.items())
                  for k, c in tract.cases.items()}
        offers[name] = dict(rates_cents=prices, units=tract.products, scaled_cents=scaled,
                            proposed=payment(book, name, scaled, minimums[name]))
    return offers


def choices(book, offers):
    # One purchase form per tract, even if products ship to separate mills.
    # All alternate routes in a closure group have the same purchased tracts.
    fixed = {name: payment(book, name) for name in book.tracts}
    for routes in book.groups(Counter()):
        names = routes[0].outlets
        options = [(fixed[k], offers[k]["proposed"]) if k in offers else (fixed[k],) for k in names]
        for selected in product(*options):
            sellers = dict(zip(names, selected))
            totals = {k: sum(p["by_case_cents"][k] for p in selected) for k in book.weights}
            for facility in book.lines if names else [CASH]:
                yield routes, facility, sellers, totals


def compare_stumpage(book, directory):
    offers = read_offers(directory, book)
    counts = {name: len(t.flows) for name, t in book.tracts.items()}
    if book.split:
        counts = {name: prod(map(len, grades.values())) for name, grades in book.split.choices.items()}
    assignments = prod(1 + count * (2 if name in offers else 1) for name, count in counts.items())
    if (assignments - 1) * len(book.lines) * len(book.weights) > MAX_CASE_PLANS:
        raise ValueError(f"stumpage combinations exceed {MAX_CASE_PLANS} cases, no optimum established")

    best = fixed = None
    for routes, facility, sellers, totals in choices(book, offers):
        plan = book.select(routes, facility, totals)
        if book.blocker(plan):
            continue
        plan["seller_payments"] = sellers
        if all(p["form"] == "fixed" for p in sellers.values()):
            fixed = prefer(fixed, plan)
        best = prefer(best, plan)
    return dict(sale=book.name, stumpage=offers, cash_cents=book.cash, crew_days=book.crew,
                max_loss_cents=book.loss, probabilities_bp=book.weights, cover_closures=book.cover_closures,
                split_products=bool(book.split), assignments=assignments, fixed=fixed, best=best,
                gain_over_fixed_cent_bp=best["weighted_net_cent_bp"] - fixed["weighted_net_cent_bp"])


def display_stumpage(report):
    print(f"Sim timber purchases  |  {report['sale']}  |  cash {dollars(report['cash_cents'])}"
          f"  |  worst loss allowed {dollars(report['max_loss_cents'])}")
    fixed, plan = report["fixed"], report["best"]
    worst = "covered_worst_net_cents" if report["cover_closures"] else "worst_net_cents"
    peak = "covered_peak_draw_cents" if report["cover_closures"] else "peak_draw_cents"
    if report["cover_closures"]:
        print("Means assume open mills. Worst profit and peak draw include any single closure.")
    print(f"Fixed asks only  |  {describe(fixed)}  |  mean {mean(fixed['weighted_net_cent_bp'])}"
          f"  |  worst {dollars(fixed[worst])}")
    print(f"Selected  |  {describe(plan)}  |  crew {plan['crew_days']}/{report['crew_days']} days")
    print(f"Mean profit {mean(plan['weighted_net_cent_bp'])}  |  gain over fixed {mean(report['gain_over_fixed_cent_bp'])}"
          f"  |  worst {dollars(plan[worst])}  |  peak draw {dollars(plan[peak])}")
    for name, seller in plan["seller_payments"].items():
        if seller["form"] == "fixed":
            print(f"  {name} fixed purchase {dollars(seller['ask_cents'])}")
    for name, offer in report["stumpage"].items():
        p = offer["proposed"]
        selected = "selected" if plan["seller_payments"].get(name) == p else "unused"
        print(f"  {name} pay as cut ({selected})  |  minimum {dollars(p['minimum_cents'])}"
              f"  |  seller mean {mean(p['expected_cent_bp'])} vs fixed {dollars(p['ask_cents'])}"
              f"  |  change {mean(p['change_from_ask_cent_bp'])}")
        print("    " + "  |  ".join(f"{k} {dollars(v)}" for k, v in p["by_case_cents"].items()))
    for case, row in plan["by_case"].items():
        print(f"  {case} ({percent(report['probabilities_bp'][case])})  |  total purchase {dollars(row['purchase_cents'])}"
              f"  |  profit {dollars(row['net_cents'])}  |  draw {dollars(row['draw_cents'])}")
    if report["cover_closures"]:
        display_backups(plan)
    print("Full purchase funded before receipts. Confirm seller terms and scale. Before tax.")
