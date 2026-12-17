"""Choose whole timber cuts and mills for one jointly funded operating window."""

from collections import Counter
from copy import copy
import csv
from dataclasses import asdict, dataclass
from itertools import groupby, product
from math import prod
from pathlib import Path
import re
import sys

from compare import mean, percent
from dispatch import decimal_text
from finance import CASH, bid_flows, evaluate_flows, last_passing, read_facilities, read_payments
from sale import MAX_PRICE, amount, dollars, label, load, rows, same_sale
from sorting import ProductMarket


MAX_CASE_PLANS = 500_000
MAX_QUOTE_CASES = 2_000_000


def days(value):
    if not re.fullmatch("[0-9]{1,6}", value):
        raise ValueError("expected whole crew days between 0 and 999999")
    return int(value)


@dataclass
class Tract:
    ask: int
    days: int
    cases: dict
    flows: dict
    products: dict
    contracts: dict


@dataclass
class Bundle:
    outlets: dict
    price: int
    crew: int
    flows: dict


def read_tracts(directory):
    book, weights = None, None
    tracts, units = {}, {}
    for where, row in rows(directory / "tracts.csv", "sale tract ask_usd crew_days"):
        if book is None:
            book = label(row["sale"])
        same_sale(row, book, where)
        tract = label(row["tract"])
        if Path(tract).name != tract or tract in tracts:
            raise ValueError(f"{where} expected a unique tract directory name")
        folder = directory / tract
        if folder.resolve().parent != directory.resolve():
            raise ValueError(f"{where} expected a direct tract subdirectory")
        name, products, cases, bids = load(folder)
        if name != tract:
            raise ValueError(f"{where} expected sale {tract!r}, got {name!r}")
        probabilities = {key: case.weight for key, case in cases.items()}
        if weights is not None and probabilities != weights:
            raise ValueError(f"{where} all tracts need the same joint cases and probabilities")
        weights = probabilities
        schedules = read_payments(folder, name, bids)
        flows = {}
        for mill, bid in bids.items():
            if bid.form != "delivered":
                continue
            for grade, unit in products.items():
                if units.setdefault((mill, grade), unit) != unit:
                    raise ValueError(f"{where} inconsistent unit at {mill} for {grade}")
            flows[mill] = bid_flows(bid, cases, schedules[mill])
        crew = days(row["crew_days"])
        if not flows or not crew:
            raise ValueError(f"{where} expected a delivered outlet and positive crew days")
        contracts = {m: (bids[m], schedules[m]) for m in flows}
        tracts[tract] = Tract(amount(row, "ask_usd", where), crew, cases, flows, products, contracts)

    limits = {}
    for where, row in rows(directory / "mill_limits.csv", "sale bid product unit capacity"):
        same_sale(row, book, where)
        key = row["bid"], row["product"]
        if units.get(key) != row["unit"] or key in limits:
            raise ValueError(f"{where} unknown mill/product, repeated limit or wrong unit")
        limits[key] = amount(row, "capacity", where, 3)
    if units.keys() != limits.keys():
        raise ValueError("each delivered mill and product needs an explicit capacity")
    return book, dict(sorted(tracts.items())), weights, units, limits


def destinations(outlet):
    return set(outlet.values()) if isinstance(outlet, dict) else {outlet}


def rank(plan):
    # Minimize this tuple. Keep all financial comparisons in unrounded units.
    outlets = plan["outlets"]
    names = tuple((k, tuple(v.items()) if isinstance(v, dict) else v) for k, v in outlets.items())
    return (-plan["weighted_net_cent_bp"], -plan["worst_net_cents"],
            plan["peak_draw_cents"], plan["crew_days"], len(outlets),
            sum(len(destinations(v)) for v in outlets.values()), names, plan["facility"] != CASH, plan["facility"])


def prefer(current, candidate):
    return candidate if current is None or rank(candidate) < rank(current) else current


class Portfolio:
    def __init__(self, directory, cash, crew, loss, cover_closures=False, split_products=False):
        self.name, self.tracts, self.weights, self.units, self.limits = read_tracts(directory)
        self.lines = read_facilities(directory, self.name)
        self.cash, self.crew, self.loss = cash, crew, loss
        self.cover_closures = cover_closures
        self.split = None
        self.assignments = prod(1 + len(t.flows) for t in self.tracts.values())
        if split_products:
            self.whole = copy(self)
            self.units, self.limits = self.units.copy(), self.limits.copy()
            self.split = ProductMarket(directory, self)
            self.assignments = self.split.assignments
        total = (self.assignments - 1) * len(self.lines) * len(self.weights)
        if total > MAX_CASE_PLANS:
            raise ValueError(f"{total} case and plan combinations exceed {MAX_CASE_PLANS}, no optimum established")

    def usage(self, outlets, case):
        usage = Counter()
        for tract, outlet in outlets.items():
            for grade, quantity in self.tracts[tract].cases[case].quantities.items():
                mill = outlet[grade] if self.split else outlet
                usage[mill, grade] += quantity
        return usage

    def routes(self):
        # Keep alternative routes for identical purchases consecutive.
        for flags in product((False, True), repeat=len(self.tracts)):
            bought = [k for k, selected in zip(self.tracts, flags) if selected]
            if self.split:
                yield from self.split.routes(bought)
                continue
            for mills in product(*(self.tracts[k].flows for k in bought)):
                yield dict(zip(bought, mills))

    def contract_flows(self, name, outlet, case):
        tract = self.tracts[name]
        if self.split:
            yield from self.split.flows(name, outlet, tract.cases[case])
        else:
            yield outlet, *tract.flows[outlet][case]

    def bundles(self, rejected):
        """Select outlets before observing any joint volume case."""
        for outlets in self.routes():
            crew = sum(self.tracts[k].days for k in outlets)
            if crew > self.crew:
                rejected["crew_days"] += 1
                continue
            combined = {}
            for case in self.weights:
                if any(q > self.limits[k] for k, q in self.usage(outlets, case).items()):
                    rejected["mill_capacity"] += 1
                    break
                # Costs and commissions belong to each contract. Round each
                # contract's installments before pooling money by date.
                flow = dict(gross_cents=0, commission_cents=0, upfront_cents=0)
                receipts = Counter()
                for tract, outlet in outlets.items():
                    for _, detail, calendar in self.contract_flows(tract, outlet, case):
                        for key in flow:
                            flow[key] += detail[key]
                        receipts.update(calendar)
                combined[case] = flow, receipts
            else:
                yield Bundle(outlets, sum(self.tracts[k].ask for k in outlets), crew, combined)

    def groups(self, rejected):
        bundles = self.bundles(rejected)
        if self.cover_closures:
            for _, routes in groupby(bundles, key=lambda b: tuple(b.outlets)):
                yield tuple(routes)
        else:
            for bundle in bundles:
                yield (bundle,)

    def evaluate(self, bundle, facility, price, reservation=0):
        result = evaluate_flows(bundle.flows, self.weights, self.lines[facility], self.cash, price,
                                reservation=reservation)
        purchase_key = "purchase_by_case_cents" if isinstance(price, dict) else "purchase_cents"
        result[purchase_key] = price
        return dict(**result, outlets=bundle.outlets, crew_days=bundle.crew, facility=facility)

    def blocker(self, plan, benchmark=None):
        if "route_failures" in plan:
            reasons = plan["route_failures"]
            return next(iter(reasons)) if len(reasons) == 1 else "multiple_constraints"
        if not plan["feasible"]:
            return "opening_shortfall" if "opening_shortfall" in plan["failures"].values() else "maturity_shortfall"
        if plan["worst_net_cents"] < -self.loss:
            return "loss_limit"
        if plan.get("uncovered"):
            return "no_backup"
        if benchmark is not None and plan["weighted_net_cent_bp"] < benchmark:
            return "better_alternative"
        return None

    def select(self, routes, facility, price, reservation=0):
        """Fix purchases and facility, then select routes before seeing volumes."""
        if not self.cover_closures:
            return self.evaluate(routes[0], facility, price, reservation)

        # A route is admissible after a closure iff it was admissible before
        # and uses no closed mill. Evaluate each route only once. When a new
        # winner uses a mill the old winner avoided, the old winner is already
        # the best fallback for it. Other closures keep their previous backup.
        best = None
        backups = {}
        failures = Counter()
        using = {}
        for route in routes:
            plan = self.evaluate(route, facility, price, reservation)
            reason = self.blocker(plan)
            mills = set().union(*(destinations(v) for v in route.outlets.values()))
            if reason:
                failures[reason] += 1
                for mill in mills:
                    using.setdefault(mill, Counter())[reason] += 1
                continue
            if prefer(best, plan) is plan:
                backups = {mill: backups.get(mill, best) for mill in sorted(mills)}
                best = plan
            else:
                for mill in backups.keys() - mills:
                    backups[mill] = prefer(backups[mill], plan)

        if best is None:
            failed = dict(feasible=False, facility=facility, tracts=list(routes[0].outlets), route_failures=failures)
            failed["purchase_by_case_cents" if isinstance(price, dict) else "purchase_cents"] = price
            return failed
        uncovered = {}
        for mill, alternate in backups.items():
            if alternate is None:
                reasons = failures - using.get(mill, Counter())
                if not reasons:
                    if self.split:
                        only = any([mill] in self.split.choices[k].values() for k in best["outlets"])
                    else:
                        only = any(len(self.tracts[k].flows) == 1 and m == mill for k, m in best["outlets"].items())
                    reasons["no_outlet" if only else "mill_capacity"] += 1
                uncovered[mill] = reasons
        best.update(fallbacks={m: p for m, p in backups.items() if p}, uncovered=uncovered)
        if not uncovered:
            states = [best, *backups.values()]
            best["covered_worst_net_cents"] = min(p["worst_net_cents"] for p in states)
            best["covered_peak_draw_cents"] = max(p["peak_draw_cents"] for p in states)
        return best

    def compare(self, quotes=False):
        best = single = cash = ordinary = None
        prices = {k: dict(best_without=None, best_at_ask=None, ceiling_cents=None, at_ceiling=None)
                  for k in self.tracts} if quotes else {}
        physical, outcomes = Counter(), Counter()
        for routes in self.groups(physical):
            bundle = routes[0]
            for facility in self.lines if bundle.outlets else [CASH]:
                plan = self.select(routes, facility, bundle.price)
                reason = self.blocker(plan)
                if self.cover_closures and reason in (None, "no_backup"):
                    ordinary = prefer(ordinary, plan)
                if reason:
                    outcomes[reason] += 1
                else:
                    outcomes["eligible"] += 1
                    best = prefer(best, plan)
                    if len(bundle.outlets) <= 1:
                        single = prefer(single, plan)
                    if facility == CASH:
                        cash = prefer(cash, plan)
                    for tract, price in prices.items():
                        field = "best_at_ask" if tract in bundle.outlets else "best_without"
                        price[field] = prefer(price[field], plan)

        usage = {case: self.usage(best["outlets"], case) for case in self.weights}
        capacity = [dict(bid=k[0], product=k[1], unit=self.units[k], capacity_thousandths=self.limits[k],
                         used_thousandths={case: used[k] for case, used in usage.items()})
                    for k in sorted(self.limits)]
        offers = {k: dict(ask_cents=t.ask, crew_days=t.days, outlets=sorted(t.flows))
                  for k, t in self.tracts.items()}
        selected = {}
        for name, outlet in best["outlets"].items():
            selected[name] = {}
            for case in self.weights:
                contracts = {mill: dict(**flow, receipts_cents=payments)
                             for mill, flow, payments in self.contract_flows(name, outlet, case)}
                selected[name][case] = contracts if self.split else contracts[outlet]
        report = dict(sale=self.name, cash_cents=self.cash, crew_days=self.crew, max_loss_cents=self.loss,
                      probabilities_bp=self.weights, facilities={k: asdict(v) for k, v in self.lines.items()},
                      offers=offers, assignments=self.assignments, rejected_assignments=physical,
                      funding_results=outcomes, best=best, best_single=single, best_cash=cash,
                      gain_over_single_cent_bp=best["weighted_net_cent_bp"] - single["weighted_net_cent_bp"],
                      gain_over_cash_cent_bp=best["weighted_net_cent_bp"] - cash["weighted_net_cent_bp"],
                      capacity=capacity, selected_flows=selected)
        if self.split:
            whole = self.whole.compare()["best"]
            for name, choices in self.split.choices.items():
                offers[name]["product_outlets"] = choices
            report.update(split_products=True, best_whole=whole,
                          gain_over_whole_cent_bp=best["weighted_net_cent_bp"] - whole["weighted_net_cent_bp"])
        if self.cover_closures:
            report.update(ordinary=ordinary, cover_closures=True,
                          foregone_cent_bp=ordinary["weighted_net_cent_bp"] - best["weighted_net_cent_bp"])
        if quotes:
            self.price_tracts(prices)
            report["quotes"] = prices
        return report

    def price_tracts(self, prices):
        """Find the maximum over all partner sets, destinations and facilities.

        For each route, raising the price can only increase draw and debt
        service and reduce profit. The set of eligible routes shrinks, so a
        missing fallback cannot reappear even when the best route changes.
        """
        remaining = MAX_QUOTE_CASES

        def evaluate(routes, facility, price):
            nonlocal remaining
            remaining -= len(self.weights) * len(routes)
            if remaining < 0:
                raise ValueError(f"quote search exceeded {MAX_QUOTE_CASES} case evaluations, no prices established")
            return self.select(routes, facility, price)

        for routes in self.groups(Counter()):
            bundle = routes[0]
            cheapest = min(max(flow["upfront_cents"] for flow, _ in r.flows.values()) for r in routes)
            for tract in bundle.outlets:
                quote = prices[tract]
                benchmark = quote["best_without"]["weighted_net_cent_bp"]
                partners = bundle.price - self.tracts[tract].ask
                for name, line in self.lines.items():
                    upper = min(MAX_PRICE, self.cash + line.limit_cents - line.fee_cents - partners - cheapest)
                    lower = quote["ceiling_cents"] or 0
                    if upper < lower:
                        continue

                    def passes(delta):
                        plan = evaluate(routes, name, partners + lower + delta)
                        return self.blocker(plan, benchmark) is None

                    step = last_passing(upper - lower, passes)
                    if step is None:
                        continue
                    value = lower + step
                    plan = evaluate(routes, name, partners + value)
                    if quote["ceiling_cents"] != value:
                        quote["at_ceiling"] = None
                    quote["ceiling_cents"] = value
                    quote["at_ceiling"] = prefer(quote["at_ceiling"], plan)

        for tract, quote in prices.items():
            cap = quote["ceiling_cents"]
            ask = self.tracts[tract].ask
            benchmark = quote["best_without"]["weighted_net_cent_bp"]
            quote.update(ask_cents=ask, headroom_cents=None if cap is None else cap - ask,
                         tested_price_cents=None if cap == MAX_PRICE else (0 if cap is None else cap + 1),
                         blockers=Counter(), next_plan=None)
            if self.cover_closures:
                quote["blocked_closures"] = {}
            for field in ("at_ceiling", "best_at_ask"):
                plan = quote[field]
                quote[field + "_gain_cent_bp"] = None if plan is None else plan["weighted_net_cent_bp"] - benchmark
            gain = quote["best_at_ask_gain_cent_bp"]
            if gain is None:
                quote["at_ask"] = "ineligible"
            elif gain < 0:
                quote["at_ask"] = "better_alternative"
            else:
                quote["at_ask"] = "advantage" if gain else "tie"

        # Independently retry the boundary against every physical option. A
        # one-cent refusal on just the winning loan could miss another lender.
        for routes in self.groups(Counter()):
            bundle = routes[0]
            for tract in bundle.outlets:
                quote = prices[tract]
                test = quote["tested_price_cents"]
                if test is None:
                    continue
                for name in self.lines:
                    plan = evaluate(routes, name, bundle.price - quote["ask_cents"] + test)
                    reason = self.blocker(plan, quote["best_without"]["weighted_net_cent_bp"])
                    if reason is None:
                        raise ValueError(f"competitive price check failed for {tract}")
                    if "route_failures" in plan:
                        quote["blockers"].update(plan["route_failures"])
                    else:
                        quote["blockers"][reason] += 1
                    for mill, failures in plan.get("uncovered", {}).items():
                        quote["blocked_closures"].setdefault(mill, Counter()).update(failures)
                    winner = quote["at_ceiling"]
                    if winner and name == winner["facility"] and any(r.outlets == winner["outlets"] for r in routes):
                        quote["next_plan"] = dict(**plan, blocker=reason)


def describe(plan):
    if not plan["outlets"]:
        return "Pass on all tracts"
    routes = []
    for tract, outlet in plan["outlets"].items():
        if isinstance(outlet, dict):
            routes.extend(f"{tract} {grade} -> {mill}" for grade, mill in outlet.items())
        else:
            routes.append(f"{tract} -> {outlet}")
    return f"{', '.join(routes)} via {plan['facility']}"


BLOCKERS = {
    "multiple_constraints": "different routes fail different constraints",
    "no_outlet": "no other offer",
    "mill_capacity": "insufficient remaining mill capacity",
    "no_backup": "no eligible backup",
    "opening_shortfall": "opening cash or credit limit",
    "maturity_shortfall": "loan maturity",
    "loss_limit": "maximum loss",
    "better_alternative": "higher expected profit elsewhere",
}


def constraints(reasons, closures):
    labels = [BLOCKERS[k] for k in sorted(reasons) if k != "no_backup"]
    for mill, failures in sorted(closures.items()):
        labels.append(f"{mill} closed ({', '.join(BLOCKERS[k] for k in sorted(failures))})")
    return ", ".join(labels)


def limiting_terms(quote):
    if quote["tested_price_cents"] is None:
        return "maximum input price"
    if not quote["blockers"]:
        return "crew or mill capacity"
    return constraints(quote["blockers"], quote.get("blocked_closures", {}))


def display_quotes(report):
    print("\nWalk-away prices  |  vary one ask at a time, never combine these ceilings")
    if report.get("cover_closures"):
        print("All prices and alternatives require single-mill cover")
    for tract, q in report["quotes"].items():
        rival = q["best_without"]
        print(f"\n{tract}  |  asking {dollars(q['ask_cents'])}")
        print(f"  Without this tract  {describe(rival)}  |  mean {mean(rival['weighted_net_cent_bp'])}")
        gain = q["best_at_ask_gain_cent_bp"]
        if gain is None:
            print("  No eligible plan includes this tract at the ask")
        else:
            print(f"  Best plan including it at the ask  |  change in mean profit {mean(gain)}")
        cap = q["ceiling_cents"]
        if cap is None:
            print(f"  No competitive price even at zero  |  {limiting_terms(q)}")
            continue
        room = q["headroom_cents"]
        action = "required discount" if room < 0 else "headroom"
        margin = q["at_ceiling_gain_cent_bp"]
        result = "tie on mean profit" if margin == 0 else f"advantage {mean(margin)}"
        print(f"  Ceiling {dollars(cap)}  |  {action} {dollars(abs(room))}  |  {result}")
        print(f"  At ceiling  {describe(q['at_ceiling'])}")
        print(f"  Worst profit {dollars(q['at_ceiling']['worst_net_cents'])}"
              f"  |  peak draw {dollars(q['at_ceiling']['peak_draw_cents'])}")
        if report.get("cover_closures"):
            display_backups(q["at_ceiling"])
        if q["next_plan"]:
            refused = q["next_plan"]
            reasons = refused.get("route_failures", [refused["blocker"]])
            print(f"  One cent more on this plan fails  |  {constraints(reasons, refused.get('uncovered', {}))}")
        else:
            print("  Reached maximum input price")


def export_quotes(report):
    writer = csv.writer(sys.stdout, lineterminator="\n")
    cover = report.get("cover_closures")
    extra = ["required_cover", "backup_routes_at_ceiling", "covered_worst_usd", "covered_peak_draw_usd"] if cover else []
    writer.writerow(["sale", "tract", "ask_usd", "at_ask", "individual_ceiling_usd", "headroom_usd", "at_ceiling",
                     "best_without", "mean_without_usd", "change_at_ask_usd", "plan_at_ceiling",
                     "change_at_ceiling_usd", "worst_at_ceiling_usd", "peak_draw_at_ceiling_usd",
                     "tested_price_usd", "blocking_constraints", *extra])

    def money(value, places=2):
        return "" if value is None else decimal_text(value, places)

    for tract, q in report["quotes"].items():
        win, rival = q["at_ceiling"], q["best_without"]
        outcome = "no_bid" if not win else ("tie" if not q["at_ceiling_gain_cent_bp"] else "advantage")
        values = []
        if cover:
            backups = " | ".join(f"{m} closed -> {describe(p)}" for m, p in win["fallbacks"].items()) if win else ""
            values = ["any_one_mill", backups, money(win["covered_worst_net_cents"]) if win else "",
                      money(win["covered_peak_draw_cents"]) if win else ""]
        writer.writerow([report["sale"], tract, money(q["ask_cents"]), q["at_ask"], money(q["ceiling_cents"]),
                         money(q["headroom_cents"]), outcome, describe(rival), money(rival["weighted_net_cent_bp"], 6),
                         money(q["best_at_ask_gain_cent_bp"], 6), describe(win) if win else "",
                         money(q["at_ceiling_gain_cent_bp"], 6), money(win["worst_net_cents"]) if win else "",
                         money(win["peak_draw_cents"]) if win else "", money(q["tested_price_cents"]),
                         limiting_terms(q), *values])


def route_rows(book, report):
    """Allocate each contract, tract and window charge once per possible outcome."""
    package = decision = ""
    if "decision" in report:
        decision = report["decision"]
        package = "sorting" if report.get("sorting") else "quota"
        plan = report["at_fee"] if decision == "reserve" else report["current"]
        if package == "sorting" and decision == "decline":
            book = book.whole
    else:
        plan = report["best"]
    cover = "any_one_mill" if book.cover_closures else "none"
    quote = decimal_text(report["fee_cents"], 2) if package else ""

    for closed, route in [("", plan), *plan.get("fallbacks", {}).items()]:
        for case, ledger in route["by_case"].items():
            remaining = ledger["net_cents"]
            line_fee, interest = ledger["fee_cents"], ledger["interest_cents"]
            draw, package_fee = ledger["draw_cents"], ledger.get("reservation_cents", 0)
            for name, outlet in route["outlets"].items():
                tract = book.tracts[name]
                purchase, crew = tract.ask, tract.days
                extra = []
                if "seller_payments" in plan:
                    seller = plan["seller_payments"][name]
                    purchase = seller["by_case_cents"][case]
                    extra = [seller["form"]]
                for mill, flow, receipts in book.contract_flows(name, outlet, case):
                    terms = book.split.terms[name] if book.split else tract.contracts
                    bid, _ = terms[mill]
                    setup, commission = bid.fixed, flow["commission_cents"]
                    payments = " | ".join(f"{day}={decimal_text(value, 2)}" for day, value in sorted(receipts.items()))
                    for grade, row in flow["lines"].items():
                        qty = tract.cases[case].quantities[grade]
                        gross, logging, haul = row["gross_cents"], row["logging_cents"], row["haul_cents"]
                        net = gross - logging - haul - setup - commission - purchase - line_fee - package_fee - interest
                        remaining -= net
                        amounts = (bid.rates[grade].price, gross, logging, haul, setup, commission, purchase,
                                   line_fee, package_fee, draw, interest, net)
                        yield [book.name, package, quote, decision, cover, closed, case, decimal_text(book.weights[case], 2),
                               route["facility"], name, grade, mill, tract.products[grade], decimal_text(qty, 3),
                               *(decimal_text(v, 2) for v in amounts), crew, payments, *extra]
                        setup = commission = purchase = crew = line_fee = package_fee = draw = interest = 0
                        payments = ""
            if remaining:
                raise ValueError("product export does not reconcile to the funded case")


def export_routes(book, report):
    # Verify every state before writing even the header.
    data = list(route_rows(book, report))
    writer = csv.writer(sys.stdout, lineterminator="\n")
    extra = ["purchase_form"] if "stumpage" in report else []
    writer.writerow(["sale", "package", "quoted_fee_usd", "decision", "required_cover", "closed_mill", "case",
                     "probability_pct", "facility",
                     "tract", "product", "mill", "unit", "quantity", "rate_usd", "gross_usd", "logging_usd",
                     "haul_usd", "setup_usd", "commission_usd", "purchase_usd", "bank_fee_usd", "package_fee_usd",
                     "draw_usd", "interest_usd", "net_usd", "crew_days", "contract_receipts_day_usd", *extra])
    writer.writerows(data)
    return 0


def display_portfolio(report):
    plan = report["best"]
    print(f"Sim timber purchases  |  {report['sale']}  |  cash {dollars(report['cash_cents'])}"
          f"  |  worst loss allowed {dollars(report['max_loss_cents'])}")
    if report.get("split_products"):
        whole = report["best_whole"]
        print(f"One mill per tract  |  {describe(whole)}  |  mean {mean(whole['weighted_net_cent_bp'])}")
        print(f"Gain from sorting before any extra sorting charge  |  {mean(report['gain_over_whole_cent_bp'])}")
    if report.get("cover_closures"):
        ordinary = report["ordinary"]
        print(f"Without requiring cover  |  {describe(ordinary)}  |  mean {mean(ordinary['weighted_net_cent_bp'])}")
        for mill, reasons in ordinary["uncovered"].items():
            print(f"  If {mill} closes this purchase fails  |  {', '.join(BLOCKERS[r] for r in sorted(reasons))}")
        print(f"With single-mill cover  |  mean profit given up in normal operation {mean(report['foregone_cent_bp'])}")
    print(f"{describe(plan)}  |  purchase {dollars(plan['purchase_cents'])}"
          f"  |  crew {plan['crew_days']}/{report['crew_days']} days")
    print(f"Mean profit {mean(plan['weighted_net_cent_bp'])}  |  worst {dollars(plan['worst_net_cents'])}"
          f"  |  chance of loss {percent(plan['below_target_bp'])}  |  peak draw {dollars(plan['peak_draw_cents'])}")
    for case, row in plan["by_case"].items():
        print(f"  {case} ({percent(report['probabilities_bp'][case])})  |  profit {dollars(row['net_cents'])}"
              f"  |  draw {dollars(row['draw_cents'])}  |  interest {dollars(row['interest_cents'])}")
    if report.get("cover_closures"):
        display_backups(plan)
    for key, title in (("single", "At most one tract"), ("cash", "Without borrowing")):
        other = report["best_" + key]
        print(f"{title}  |  {describe(other)}  |  mean {mean(other['weighted_net_cent_bp'])}"
              f"  |  gain over this alternative {mean(report['gain_over_' + key + '_cent_bp'])}")
    for row in report["capacity"]:
        peak = max(row["used_thousandths"].values())
        if peak:
            print(f"  {row['bid']}  {row['product']}  |  peak {decimal_text(peak, 3)}"
                  f" / {decimal_text(row['capacity_thousandths'], 3)} {row['unit']}")
    print("One purchase decision across all supplied cases. Assumes full payment on schedule. Before tax.")


def display_backups(plan):
    for mill, backup in plan["fallbacks"].items():
        print(f"  If {mill} closes  |  {describe(backup)}  |  mean {mean(backup['weighted_net_cent_bp'])}"
              f"  |  worst {dollars(backup['worst_net_cents'])}  |  peak draw {dollars(backup['peak_draw_cents'])}")
    print(f"  Across normal operation and any one closure  |  worst profit {dollars(plan['covered_worst_net_cents'])}"
          f"  |  peak draw {dollars(plan['covered_peak_draw_cents'])}")
