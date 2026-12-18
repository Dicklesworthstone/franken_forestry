"""Joint choice of a timber shift and one dated working capital offer."""

from collections import Counter
from dataclasses import asdict

from finance import CASH, funded_case, installments, read_facilities, read_payments
from next_loads import Search, Shift, display_routes
from sale import dollars


def service(plan, schedules, line, cash):
    """Reserve all costs at opening, including commission, then collect gross."""
    gross = Counter()
    for row in plan["lines"]:
        if row["bid"]:
            gross[row["bid"]] += row["gross_cents"]
    receipts = Counter()
    for mill, amount in gross.items():
        receipts.update(installments(amount, schedules[mill]))
    flow = dict(gross_cents=plan["gross_cents"], commission_cents=plan["commission_cents"],
                upfront_cents=plan["cost_cents"] - plan["purchase_cents"])
    return funded_case(flow, receipts, line, cash, plan["purchase_cents"])


def delayed_payments(plan, schedules, line, cash):
    """Hold the draw and shipments fixed. Slip all installments from one mill."""
    for mill in sorted(set(plan["routes"].values())):
        late = schedules.copy()
        late[mill] = {day + 1: share for day, share in schedules[mill].items()}
        yield mill, service(plan, late, line, cash)


class DatedSearch(Search):
    """A higher undated margin can miss maturity. Check each candidate's own receipts."""

    def __init__(self, shift, schedules, line, cash, cover_late):
        super().__init__(shift, cash + line.limit_cents - line.fee_cents)
        self.schedules, self.line, self.cash = schedules, line, cash
        self.cover_late = cover_late
        self.shortfall = None
        # A facility is useful only for work outside the cash budget. Even
        # the dearest routes, all setup fees and rounding both scale
        # endpoints may be too cheap to need a draw.
        self.max_spend = [sum(shift.setup.values())] * (len(self.tasks) + 1)
        for i in reversed(range(len(self.tasks))):
            _, load, source, options, _ = self.tasks[i]
            timber = load.quantity * shift.rates.get(source, 0) // 1000 + 1
            self.max_spend[i] = self.max_spend[i + 1] + timber + max((o[2] for o in options), default=0)

    def visit(self, i, cost, net, moves, first=0):
        if cost + self.max_spend[i] > self.cash:
            super().visit(i, cost, net, moves, first)

    def dominated(self, cost, upper):
        # All remaining interest charges are nonnegative.
        return super().dominated(cost, upper - self.line.fee_cents)

    def record(self, score):
        # Cash already compares all these plans without a fee or interest.
        if -score[1] <= self.cash:
            return
        plan = self.reprice(score, self.routes)
        result = service(plan, self.schedules, self.line, self.cash)
        cases = {None: result}
        if self.cover_late:
            cases.update(delayed_payments(plan, self.schedules, self.line, self.cash))
        if any(row["status"] == "opening_shortfall" for row in cases.values()):
            raise ValueError("loan draw exceeds the searched spending limit")
        worst = max(cases, key=lambda k: cases[k]["maturity_gap_cents"])
        gap = cases[worst]["maturity_gap_cents"]
        if gap:
            if self.shortfall is None or gap < self.shortfall["maturity_gap_cents"]:
                self.shortfall = dict(cases[worst], routes=self.routes.copy(), delayed_mill=worst)
            return
        minimum = min(row["net_cents"] for row in cases.values())
        rank = (minimum, result["net_cents"], *score[1:])
        if self.best is None or rank > self.best[0]:
            self.best = rank, dict(result, routes=self.routes.copy(), decision_net_cents=minimum)

    def offer(self, required):
        if self.line.fee_cents > self.cash:
            return dict(status="fee_shortfall", cash_gap_cents=self.line.fee_cents - self.cash)
        if required["cost_cents"] > self.budget:
            return dict(status="opening_shortfall", cash_gap_cents=required["cost_cents"] - self.budget)
        if self.budget <= self.cash:
            return dict(status="no_additional_capacity")
        if all(min(days) > self.line.maturity_day for days in self.schedules.values()):
            return dict(status="no_receipts_by_maturity")
        self.visit(0, 0, 0, 0)
        if self.best:
            return self.best[1]
        return self.shortfall or dict(status="no_additional_load_plan")


def financed_loads(directory, cutoff, cash, cover_late=False):
    shift = Shift(directory, cutoff)
    sale = shift.market.sale
    facilities = read_facilities(directory, sale)
    schedules = read_payments(directory, sale, shift.market.mills)
    locks = {k: v.current for k, v in shift.market.loads.items() if v.locked}
    required = shift.price(locks)
    report = dict(sale=sale, as_of=cutoff.isoformat(), budget_cents=cash, locked=locks,
                  credit_room_cents=shift.room, prior_exceptions=shift.exceptions,
                  job_before_cents=shift.earnings, violations=required["violations"],
                  facilities={k: asdict(v) for k, v in facilities.items()}, offers={},
                  selected=None, best=None, gain_over_cash_cents=None, projected_job_after_finance_cents=None,
                  cover_late=cover_late, one_day_delay={})
    if report["violations"]:
        return report
    offers = report["offers"]
    base = Search(shift, cash).solve()
    if base:
        offers[CASH] = dict(service(base, schedules, facilities[CASH], cash), routes=base["routes"],
                             decision_net_cents=base["net_cents"])
    else:
        offers[CASH] = dict(status="opening_shortfall", cash_gap_cents=required["cost_cents"] - cash)
    for name, line in facilities.items():
        if name != CASH:
            offers[name] = DatedSearch(shift, schedules, line, cash, cover_late).offer(required)
    feasible = [name for name, row in offers.items() if row["status"] == "funded"]
    if feasible:
        # Cash precedes equally profitable loans. Prefer smaller draws and then name order.
        winner = max(feasible, key=lambda k: (offers[k]["decision_net_cents"], -offers[k]["draw_cents"]))
        result = offers[winner]
        best = shift.price(result["routes"])
        net = result["net_cents"]
        if best["violations"] or best["net_cents"] != net + result["fee_cents"] + result["interest_cents"]:
            raise ValueError("funded receipts do not reconcile to shift contribution")
        decision = result["decision_net_cents"]
        report.update(selected=winner, best=best, projected_job_after_finance_cents=shift.earnings + net,
                      gain_over_cash_cents=decision - base["net_cents"] if base else None)
        if winner != CASH:
            report["one_day_delay"] = dict(delayed_payments(best, schedules, facilities[winner], cash))
        if cover_late:
            cases = [result, *report["one_day_delay"].values()]
            if any(r["status"] != "funded" for r in cases) or min(r["net_cents"] for r in cases) != decision:
                raise ValueError("repayment check failed for the selected routes")
            report["worst_projected_job_cents"] = shift.earnings + decision
    return report


def display_financed_loads(report):
    print(f"Sim next loads  |  {report['sale']} after {report['as_of']}  |  cash {dollars(report['budget_cents'])}")
    print(f"Job contribution so far {dollars(report['job_before_cents'])}"
          f"  |  prior exceptions to review {report['prior_exceptions']}")
    if report["cover_late"]:
        print("Rank by worst contribution with any one mill a day late. All cases must repay on time.")
    else:
        print("Compare cash with plans requiring an additional draw. Assume all scheduled payments clear.")
    for name, row in report["offers"].items():
        status = row["status"]
        if status != "funded":
            reason = status.replace("_", " ")
            if status == "maturity_shortfall":
                reason = f"smallest gap at maturity {dollars(row['maturity_gap_cents'])}"
                if row["delayed_mill"]:
                    reason += f" with {row['delayed_mill']} late"
            elif "cash_gap_cents" in row:
                reason += " " + dollars(row["cash_gap_cents"])
            print(f"  {name}  |  {reason}")
            continue
        worst = f"  |  worst {dollars(row['decision_net_cents'])}" if report["cover_late"] else ""
        print(f"  {name}  |  draw {dollars(row['draw_cents'])}  |  fee {dollars(row['fee_cents'])}"
              f"  |  interest {dollars(row['interest_cents'])}  |  after financing {dollars(row['net_cents'])}{worst}")
    if not report["best"]:
        print("No feasible shift  |  " + (", ".join(report["violations"]) or "no funding option covers commitments"))
        return
    name = report["selected"]
    plan = report["best"]
    print(f"Ship {len(plan['routes'])} of {len(plan['lines'])}  |  opening cost {dollars(plan['cost_cents'])}"
          f"  |  gross {dollars(plan['gross_cents'])}  |  before financing {dollars(plan['net_cents'])}")
    print(f"Choose {name}  |  projected job contribution {dollars(report['projected_job_after_finance_cents'])}")
    if report["cover_late"]:
        print(f"Worst projected job contribution {dollars(report['worst_projected_job_cents'])}")
    if report["gain_over_cash_cents"] is not None:
        label = "Worst gain" if report["cover_late"] else "Gain"
        print(f"{label} over cash {dollars(report['gain_over_cash_cents'])}")
    if name != CASH:
        print(f"Repay by day {report['facilities'][name]['maturity_day']}")
        for event in report["offers"][name]["events"]:
            print(f"  Day {event['day']}  |  receipt {dollars(event['receipt_cents'])}"
                  f"  |  interest paid {dollars(event['interest_paid_cents'])}"
                  f"  |  principal left {dollars(event['principal_cents'])}")
        print("If one mill pays a day late on these same routes")
        for mill, case in report["one_day_delay"].items():
            if case["maturity_gap_cents"]:
                print(f"  {mill}  |  short at maturity {dollars(case['maturity_gap_cents'])}")
            else:
                print(f"  {mill}  |  repaid  |  after financing {dollars(case['net_cents'])}")
    display_routes(report)
