"""Choose whole timber cuts and mills for one jointly funded operating window."""

from collections import Counter
from dataclasses import asdict, dataclass
from itertools import product
from math import prod
from pathlib import Path
import re

from compare import mean, percent
from dispatch import decimal_text
from finance import CASH, bid_flows, evaluate_flows, read_facilities, read_payments
from sale import amount, dollars, label, load, rows, same_sale


MAX_CASE_PLANS = 500_000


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
        tracts[tract] = Tract(amount(row, "ask_usd", where), crew, cases, flows)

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


def rank(plan):
    # Minimize this tuple. Keep all financial comparisons in unrounded units.
    return (-plan["weighted_net_cent_bp"], -plan["worst_net_cents"],
            plan["peak_draw_cents"], plan["crew_days"], len(plan["outlets"]),
            tuple(plan["outlets"].items()), plan["facility"] != CASH, plan["facility"])


def prefer(current, candidate):
    return candidate if current is None or rank(candidate) < rank(current) else current


class Portfolio:
    def __init__(self, directory, cash, crew, loss):
        self.name, self.tracts, self.weights, self.units, self.limits = read_tracts(directory)
        self.lines = read_facilities(directory, self.name)
        self.cash, self.crew, self.loss = cash, crew, loss
        self.assignments = prod(1 + len(t.flows) for t in self.tracts.values())
        total = (self.assignments - 1) * len(self.lines) * len(self.weights)
        if total > MAX_CASE_PLANS:
            raise ValueError(f"{total} case and plan combinations exceed {MAX_CASE_PLANS}, no optimum established")

    def usage(self, outlets, case):
        usage = Counter()
        for tract, mill in outlets.items():
            for grade, quantity in self.tracts[tract].cases[case].quantities.items():
                usage[mill, grade] += quantity
        return usage

    def bundles(self, rejected):
        """Select outlets before observing any joint volume case."""
        choices = [(None, *tract.flows) for tract in self.tracts.values()]
        for assignment in product(*choices):
            outlets = {k: m for k, m in zip(self.tracts, assignment) if m is not None}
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
                for tract, mill in outlets.items():
                    detail, calendar = self.tracts[tract].flows[mill][case]
                    for key in flow:
                        flow[key] += detail[key]
                    receipts.update(calendar)
                combined[case] = flow, receipts
            else:
                yield Bundle(outlets, sum(self.tracts[k].ask for k in outlets), crew, combined)

    def evaluate(self, bundle, facility, price):
        result = evaluate_flows(bundle.flows, self.weights, self.lines[facility], self.cash, price)
        return dict(**result, outlets=bundle.outlets, purchase_cents=price, crew_days=bundle.crew,
                    facility=facility)

    def compare(self):
        best = single = cash = None
        physical, outcomes = Counter(), Counter()
        for bundle in self.bundles(physical):
            for facility in self.lines if bundle.outlets else [CASH]:
                plan = self.evaluate(bundle, facility, bundle.price)
                if not plan["feasible"]:
                    reason = "opening_shortfall" if "opening_shortfall" in plan["failures"].values() else "maturity_shortfall"
                    outcomes[reason] += 1
                elif plan["worst_net_cents"] < -self.loss:
                    outcomes["loss_limit"] += 1
                else:
                    outcomes["eligible"] += 1
                    best = prefer(best, plan)
                    if len(bundle.outlets) <= 1:
                        single = prefer(single, plan)
                    if facility == CASH:
                        cash = prefer(cash, plan)

        usage = {case: self.usage(best["outlets"], case) for case in self.weights}
        capacity = [dict(bid=k[0], product=k[1], unit=self.units[k], capacity_thousandths=self.limits[k],
                         used_thousandths={case: used[k] for case, used in usage.items()})
                    for k in sorted(self.limits)]
        offers = {k: dict(ask_cents=t.ask, crew_days=t.days, outlets=sorted(t.flows))
                  for k, t in self.tracts.items()}
        selected = {k: {case: dict(**flow, receipts_cents=payments)
                        for case, (flow, payments) in self.tracts[k].flows[mill].items()}
                    for k, mill in best["outlets"].items()}
        return dict(sale=self.name, cash_cents=self.cash, crew_days=self.crew, max_loss_cents=self.loss,
                    probabilities_bp=self.weights, facilities={k: asdict(v) for k, v in self.lines.items()},
                    offers=offers, assignments=self.assignments, rejected_assignments=physical,
                    funding_results=outcomes, best=best, best_single=single, best_cash=cash,
                    gain_over_single_cent_bp=best["weighted_net_cent_bp"] - single["weighted_net_cent_bp"],
                    gain_over_cash_cent_bp=best["weighted_net_cent_bp"] - cash["weighted_net_cent_bp"],
                    capacity=capacity, selected_flows=selected)


def describe(plan):
    if not plan["outlets"]:
        return "Pass on all tracts"
    routes = ", ".join(f"{tract} -> {mill}" for tract, mill in plan["outlets"].items())
    return f"{routes} via {plan['facility']}"


def display_portfolio(report):
    plan = report["best"]
    print(f"Sim timber purchases  |  {report['sale']}  |  cash {dollars(report['cash_cents'])}"
          f"  |  worst loss allowed {dollars(report['max_loss_cents'])}")
    print(f"{describe(plan)}  |  purchase {dollars(plan['purchase_cents'])}"
          f"  |  crew {plan['crew_days']}/{report['crew_days']} days")
    print(f"Mean profit {mean(plan['weighted_net_cent_bp'])}  |  worst {dollars(plan['worst_net_cents'])}"
          f"  |  chance of loss {percent(plan['below_target_bp'])}  |  peak draw {dollars(plan['peak_draw_cents'])}")
    for case, row in plan["by_case"].items():
        print(f"  {case} ({percent(report['probabilities_bp'][case])})  |  profit {dollars(row['net_cents'])}"
              f"  |  draw {dollars(row['draw_cents'])}  |  interest {dollars(row['interest_cents'])}")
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
