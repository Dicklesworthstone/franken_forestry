"""Compare fixed and pay-as-cut purchases before committing to harvest."""

from collections import Counter
import csv
from itertools import product
from math import prod
import sys

from compare import mean, percent
from dispatch import decimal_text
from finance import CASH, last_passing
from portfolio import (BLOCKERS, MAX_CASE_PLANS, MAX_QUOTE_CASES, constraints, describe, display_backups,
                       limiting_terms, prefer, rank)
from sale import BASIS, MAX_PRICE, amount, dollars, extension, product_key, rows, same_sale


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


def compare_stumpage(book, directory, quotes=False):
    offers = read_offers(directory, book)
    counts = {name: len(t.flows) for name, t in book.tracts.items()}
    if book.split:
        counts = {name: prod(map(len, grades.values())) for name, grades in book.split.choices.items()}
    assignments = prod(1 + count * (2 if name in offers else 1) for name, count in counts.items())
    if (assignments - 1) * len(book.lines) * len(book.weights) > MAX_CASE_PLANS:
        raise ValueError(f"stumpage combinations exceed {MAX_CASE_PLANS} cases, no optimum established")

    best = fixed = None
    rivals = dict.fromkeys(offers) if quotes else {}
    for routes, facility, sellers, totals in choices(book, offers):
        plan = book.select(routes, facility, totals)
        if book.blocker(plan):
            continue
        plan["seller_payments"] = sellers
        if all(p["form"] == "fixed" for p in sellers.values()):
            fixed = prefer(fixed, plan)
        best = prefer(best, plan)
        for name in rivals:
            # The same landowner's fixed ask remains on the table.
            if name not in sellers or sellers[name]["form"] == "fixed":
                rivals[name] = prefer(rivals[name], plan)
    report = dict(sale=book.name, stumpage=offers, cash_cents=book.cash, crew_days=book.crew,
                  max_loss_cents=book.loss, probabilities_bp=book.weights, cover_closures=book.cover_closures,
                  split_products=bool(book.split), assignments=assignments, fixed=fixed, best=best,
                  gain_over_fixed_cent_bp=best["weighted_net_cent_bp"] - fixed["weighted_net_cent_bp"])
    if quotes:
        report["guarantees"] = price_guarantees(book, offers, rivals)
    return report


def seller_minimum(book, name, scaled):
    """The ask itself always suffices. Find the largest acceptable reduction."""
    ask = book.tracts[name].ask

    def matches(discount):
        return sum(book.weights[k] * max(v, ask - discount) for k, v in scaled.items()) >= ask * BASIS

    return ask - last_passing(ask, matches)


def counter_rates(book, name, offer, minimum):
    """Raise just one rate at the original buyer limit. Re-extend each
    product from scratch because rounding the rate change can lose a cent.
    """
    tract = book.tracts[name]
    counters = {}
    for grade in tract.products:
        old = offer["rates_cents"][grade]
        quantities = {k: c.quantities[grade] for k, c in tract.cases.items()}
        rest = {k: v - extension(quantities[k], old) for k, v in offer["scaled_cents"].items()}

        def seller(rate):
            scaled = {k: rest[k] + extension(qty, rate) for k, qty in quantities.items()}
            return payment(book, name, scaled, minimum)

        # A gap means the current rate fails. At a fixed guarantee a higher
        # rate cannot improve any buyer case, so try the first matching cent.
        discount = last_passing(MAX_PRICE - old, lambda d: seller(MAX_PRICE - d)["change_from_ask_cent_bp"] >= 0)
        row = dict(unit=tract.products[grade], old_rate_cents=old, rate_cents=None, plan=None, blockers=Counter())
        if discount is None:
            row["outcome"] = "rate_limit" if any(quantities.values()) else "no_volume"
        else:
            rate = MAX_PRICE - discount
            row.update(outcome="decline", rate_cents=rate, seller=seller(rate),
                       previous_change_cent_bp=seller(rate - 1)["change_from_ask_cent_bp"])
        counters[grade] = row
    return counters


def price_guarantees(book, offers, rivals):
    quotes = {}
    for name, offer in offers.items():
        floor = seller_minimum(book, name, offer["scaled_cents"])
        quotes[name] = dict(alternative=rivals[name], seller_minimum_cents=floor,
                            buyer_limit_cents=None, at_limit=None, at_seller_minimum=None,
                            blockers=Counter(), blocked_closures={}, next_plan=None)
    remaining = MAX_QUOTE_CASES

    def trials():
        for routes, bank, sellers, totals in choices(book, offers):
            for name, p in sellers.items():
                if p["form"] == "pay_as_cut":
                    others = {k: v - p["by_case_cents"][k] for k, v in totals.items()}
                    yield name, routes, bank, sellers, others

    def evaluate(trial, minimum, pay=None):
        nonlocal remaining
        name, routes, bank, sellers, others = trial
        remaining -= len(routes) * len(book.weights)
        if remaining < 0:
            raise ValueError(f"guarantee search exceeded {MAX_QUOTE_CASES} case evaluations, no quotes established")
        if pay is None:
            pay = payment(book, name, offers[name]["scaled_cents"], minimum)
        totals = {k: v + pay["by_case_cents"][k] for k, v in others.items()}
        plan = book.select(routes, bank, totals)
        reason = book.blocker(plan, rivals[name]["weighted_net_cent_bp"])
        plan["seller_payments"] = {**sellers, name: pay}
        return plan, reason

    # Raising the guarantee can only increase case outlays, so routes
    # including backups can leave the feasible set but cannot enter it.
    # Search each combination separately, retaining the global maximum.
    for trial in trials():
        name, routes, bank, _, others = trial
        q = quotes[name]
        lender = book.lines[bank]
        cheapest = min(max(flow["upfront_cents"] + others[k] for k, (flow, _) in r.flows.items()) for r in routes)
        high = min(MAX_PRICE, book.cash + lender.limit_cents - lender.fee_cents - cheapest)
        floor = q["seller_minimum_cents"]
        if floor <= high:
            plan, reason = evaluate(trial, floor)
            if reason is None:
                q["at_seller_minimum"] = prefer(q["at_seller_minimum"], plan)
        low = q["buyer_limit_cents"] or 0
        if high < low:
            continue
        step = last_passing(high - low, lambda delta: evaluate(trial, low + delta)[1] is None)
        if step is None:
            continue
        limit = low + step
        plan, _ = evaluate(trial, limit)
        prior = q["at_limit"] if limit == q["buyer_limit_cents"] else None
        q.update(buyer_limit_cents=limit, at_limit=prefer(prior, plan))

    for name, q in quotes.items():
        limit = q["buyer_limit_cents"]
        floor = q["seller_minimum_cents"]
        q["tested_price_cents"] = None if limit == MAX_PRICE else (0 if limit is None else limit + 1)
        q["outcome"] = "no_bid" if limit is None else ("gap" if limit < floor else "overlap")
        q["gap_cents"] = None if limit is None else max(0, floor - limit)
        if (q["outcome"] == "overlap") != bool(q["at_seller_minimum"]):
            raise ValueError("inconsistent guarantee endpoints")
        if q["outcome"] == "gap":
            q["counteroffers"] = counter_rates(book, name, offers[name], limit)

    # At the next cent, try every eligible partner form and every lender
    # again. If there is no ceiling even a zero minimum must fail.
    for trial in trials():
        name, routes, bank, sellers, _ = trial
        q = quotes[name]
        for row in q.get("counteroffers", {}).values():
            if row["rate_cents"] is None:
                continue
            plan, reason = evaluate(trial, q["buyer_limit_cents"], row["seller"])
            if reason is None:
                row.update(plan=prefer(row["plan"], plan), outcome="competitive")
            else:
                row["blockers"].update(plan.get("route_failures", {reason: 1}))
        if q["tested_price_cents"] is None:
            continue
        plan, reason = evaluate(trial, q["tested_price_cents"])
        if reason is None:
            raise ValueError(f"guarantee limit check failed for {name}")
        q["blockers"].update(plan.get("route_failures", {reason: 1}))
        for mill, failures in plan.get("uncovered", {}).items():
            q["blocked_closures"].setdefault(mill, Counter()).update(failures)
        winner = q["at_limit"]
        if (winner and bank == winner["facility"] and any(r.outlets == winner["outlets"] for r in routes)
                and all(p == winner["seller_payments"].get(k) for k, p in sellers.items() if k != name)):
            q["next_plan"] = dict(**plan, blocker=reason)
    for q in quotes.values():
        if "counteroffers" in q:
            eligible = {}
            for grade, row in q["counteroffers"].items():
                if row["plan"]:
                    eligible[grade] = rank(row["plan"])
                    row["gain_cent_bp"] = row["plan"]["weighted_net_cent_bp"] - q["alternative"]["weighted_net_cent_bp"]
            q["best_counter_product"] = min(eligible, key=eligible.get, default=None)
    return quotes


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


def terms(plan):
    variable = [name for name, p in plan["seller_payments"].items() if p["form"] == "pay_as_cut"]
    return describe(plan) + (f" (pay as cut on {', '.join(variable)})" if variable else "")


def binding(q):
    refused = q["next_plan"]
    if refused is None:
        return limiting_terms(q)
    return constraints(refused.get("route_failures", [refused["blocker"]]), refused.get("uncovered", {}))


def display_counters(q, cover):
    print(f"  Try one rate change at {dollars(q['buyer_limit_cents'])} guaranteed. Keep all other rates fixed.")
    for grade, row in q["counteroffers"].items():
        if row["rate_cents"] is None:
            reason = "zero volume" if row["outcome"] == "no_volume" else "rate exceeds input limit"
            print(f"    {grade} cannot close the gap  |  {reason}")
            continue
        change = f"{grade} {dollars(row['old_rate_cents'])} to {dollars(row['rate_cents'])} per {row['unit']}"
        plan = row["plan"]
        if plan is None:
            print(f"    Decline {change}  |  {', '.join(BLOCKERS[k] for k in sorted(row['blockers']))}")
            continue
        label = "Best buyer offer" if grade == q["best_counter_product"] else "Alternative"
        worst = plan["covered_worst_net_cents" if cover else "worst_net_cents"]
        print(f"    {label}  |  {change}  |  {terms(plan)}")
        print(f"      Buyer mean {mean(plan['weighted_net_cent_bp'])}  |  gain {mean(row['gain_cent_bp'])}"
              f"  |  worst {dollars(worst)}  |  seller mean {mean(row['seller']['expected_cent_bp'])}")
    if cover and q["best_counter_product"]:
        display_backups(q["counteroffers"][q["best_counter_product"]]["plan"])


def display_guarantees(report):
    print("\nGuaranteed minimums  |  vary one tract at a time with rates fixed. Ties qualify.")
    for name, q in report["guarantees"].items():
        rival, winner = q["alternative"], q["at_limit"]
        floor, limit = q["seller_minimum_cents"], q["buyer_limit_cents"]
        print(f"\n{name}  |  minimum to match seller's fixed ask in expectation {dollars(floor)}")
        print(f"  Buyer alternative  |  {terms(rival)}  |  mean {mean(rival['weighted_net_cent_bp'])}")
        if winner is None:
            print(f"  No competitive offer even with a zero minimum  |  {limiting_terms(q)}")
            continue
        if q["outcome"] == "overlap":
            start = q["at_seller_minimum"]
            print(f"  Range {dollars(floor)} to {dollars(limit)} inclusive")
            print(f"  At seller minimum  |  {terms(start)}  |  buyer mean {mean(start['weighted_net_cent_bp'])}")
        else:
            print(f"  No overlap  |  gap {dollars(q['gap_cents'])}")
        seller = winner["seller_payments"][name]
        print(f"  Buyer limit {dollars(limit)}  |  {terms(winner)}")
        print(f"  At limit  |  buyer mean {mean(winner['weighted_net_cent_bp'])}"
              f"  |  seller mean {mean(seller['expected_cent_bp'])}")
        if report["cover_closures"]:
            display_backups(winner)
        if q["tested_price_cents"] is not None:
            print(f"  One cent more on this purchase fails  |  {binding(q)}")
        else:
            print("  Reached maximum input price")
        if "counteroffers" in q:
            display_counters(q, report["cover_closures"])


def export_guarantees(report):
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["sale", "tract", "fixed_ask_usd", "proposed_minimum_usd", "proposed_seller_mean_usd",
                     "seller_minimum_usd", "buyer_limit_usd", "outcome", "gap_usd", "alternative",
                     "alternative_mean_usd", "buyer_mean_at_seller_minimum_usd", "plan_at_limit",
                     "buyer_mean_at_limit_usd", "seller_mean_at_limit_usd", "required_cover",
                     "worst_at_limit_usd", "peak_draw_at_limit_usd", "tested_minimum_usd", "blocking_constraints",
                     "all_constraints", "counter_status", "counter_product", "unit", "counter_rate_usd",
                     "counter_minimum_usd", "counter_seller_mean_usd", "counter_buyer_mean_usd",
                     "counter_buyer_gain_usd", "counter_worst_usd", "counter_plan"])

    def money(value, places=2):
        return "" if value is None else decimal_text(value, places)

    cover = report["cover_closures"]
    worst = "covered_worst_net_cents" if cover else "worst_net_cents"
    draw = "covered_peak_draw_cents" if cover else "peak_draw_cents"
    for name, q in report["guarantees"].items():
        p = report["stumpage"][name]["proposed"]
        rival, start, win = q["alternative"], q["at_seller_minimum"], q["at_limit"]
        grade = q.get("best_counter_product")
        counter = ["none_competitive" if "counteroffers" in q else "not_tested"] + [""] * 9
        if grade:
            row = q["counteroffers"][grade]
            plan = row["plan"]
            counter = ["competitive", grade, row["unit"], money(row["rate_cents"]), money(q["buyer_limit_cents"]),
                       money(row["seller"]["expected_cent_bp"], 6), money(plan["weighted_net_cent_bp"], 6),
                       money(row["gain_cent_bp"], 6), money(plan[worst]), terms(plan)]
        writer.writerow([report["sale"], name, money(p["ask_cents"]), money(p["minimum_cents"]),
                         money(p["expected_cent_bp"], 6), money(q["seller_minimum_cents"]),
                         money(q["buyer_limit_cents"]), q["outcome"], money(q["gap_cents"]), terms(rival),
                         money(rival["weighted_net_cent_bp"], 6), money(start["weighted_net_cent_bp"], 6) if start else "",
                         terms(win) if win else "", money(win["weighted_net_cent_bp"], 6) if win else "",
                         money(win["seller_payments"][name]["expected_cent_bp"], 6) if win else "",
                         "any_one_mill" if cover else "none", money(win[worst]) if win else "",
                         money(win[draw]) if win else "", money(q["tested_price_cents"]), binding(q), limiting_terms(q),
                         *counter])
