"""Joint choice of a timber shift and one dated working capital offer."""

from collections import Counter
from dataclasses import asdict

from finance import CASH, funded_case, installments, read_facilities, read_payments
from next_loads import CollectionSteps, Search, Shift, display_routes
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


class CollectionGoal(CollectionSteps):
    """Smallest collection reaching a net target, even if today's loans cannot fund the locks."""

    def __init__(self, shift, cash, schedules, facilities, cover_late, target):
        super().__init__(shift, cash)
        self.schedules, self.facilities = schedules, facilities
        self.cover_late, self.target = cover_late, target
        first_receipt = min((day for payments in schedules.values() for day in payments), default=None)
        self.loans = {name: f for name, f in facilities.items()
                      if f.limit_cents > f.fee_cents and first_receipt is not None and first_receipt <= f.maturity_day}
        self.capacity = max((f.limit_cents - f.fee_cents for f in self.loans.values()), default=0)
        self.budget += self.capacity
        self.limit = sum(self.eligible.values())
        self.at_limit = target
        self.winners = {}

    def dominated(self, cost, upper):
        if upper < self.target:
            return True
        # Both lower bounds can only increase as more loads are assigned.
        least = max(self.credit_gap(), cost - self.cash - self.capacity)
        return least > self.limit or (least == self.limit and upper < self.at_limit)

    def evaluate(self, plan, line, amount):
        opening = self.cash + amount
        scheduled = service(plan, self.schedules, line, opening)
        if scheduled["status"] != "funded" or scheduled["net_cents"] < self.target:
            return None
        worst = scheduled["net_cents"]
        if self.cover_late and scheduled["draw_cents"]:
            for _, late in delayed_payments(plan, self.schedules, line, opening):
                if late["status"] != "funded" or late["net_cents"] < self.target:
                    return None
                worst = min(worst, late["net_cents"])
        return scheduled, worst

    def record(self, score):
        net, cost = score[0], -score[1]
        credit = self.credit_gap()
        # When cash covers the tickets, a fee and nonnegative interest
        # cannot improve them. Keep searching other routes needing a draw.
        high = min(self.limit, cost - self.cash - 1)
        if credit > high:
            return
        plan = None
        for name, line in self.loans.items():
            if net - line.fee_cents < self.target:
                continue
            low = max(credit, line.fee_cents - self.cash, cost + line.fee_cents - self.cash - line.limit_cents)
            right = min(high, self.limit)
            if low > right or (low == self.limit and net - line.fee_cents < self.at_limit):
                continue
            if plan is None:
                plan = self.shift.price(self.routes, room=self.ceiling)
            # With fixed shipments the receipts never change. More cash
            # reduces the draw. At each event, rounded interest and unpaid
            # principal cannot increase, including in each delayed case.
            result = self.evaluate(plan, line, low)
            if result is None:
                result = self.evaluate(plan, line, right) if right > low else None
                if result is None:
                    continue
                while right - low > 1:
                    mid = (low + right) // 2
                    trial = self.evaluate(plan, line, mid)
                    if trial is None:
                        low = mid
                    else:
                        right, result = mid, trial
                low = right
            scheduled, worst = result
            self.consider(name, low, score, worst, scheduled["net_cents"], scheduled["draw_cents"])

    def consider(self, name, amount, score, worst, net, draw, routes=None):
        # Use the same within-offer tie breaks as the ordinary shift solver.
        rank = (-amount, worst, net, *score[1:])
        if name not in self.winners or rank > self.winners[name][0]:
            self.winners[name] = rank, draw, score, self.routes.copy() if routes is None else routes
            if amount < self.limit:
                self.limit, self.at_limit = amount, worst
            elif amount == self.limit:
                self.at_limit = max(self.at_limit, worst)

    def one_cent_less(self, name, plan, amount, gaps):
        """Explain the shortfall on the same routes. The search also tried different routes."""
        if not amount:
            return None
        if amount == sum(gaps.values()):
            return dict(reason="buyer_credit", gap_cents=1)
        opening = self.cash + amount - 1
        line = self.facilities[name]
        scheduled = service(plan, self.schedules, line, opening)
        if scheduled["status"] == "opening_shortfall":
            reason = "signing_fee" if opening < line.fee_cents else "draw_limit"
            if name == CASH:
                reason = "cash_budget"
            return dict(reason=reason, gap_cents=scheduled["cash_gap_cents"])
        cases = {None: scheduled}
        if self.cover_late and scheduled["draw_cents"]:
            cases.update(delayed_payments(plan, self.schedules, line, opening))
        for mill, case in cases.items():
            if case["maturity_gap_cents"]:
                return dict(reason="maturity", gap_cents=case["maturity_gap_cents"], delayed_mill=mill)
            if case["net_cents"] < self.target:
                return dict(reason="contribution", gap_cents=self.target - case["net_cents"], delayed_mill=mill)
        raise ValueError("a smaller collection still meets the goal")

    def result(self, name):
        rank, draw, score, routes = self.winners[name]
        amount = -rank[0]
        plan, gaps, targets = self.apply_collection(amount, score, routes)
        line = self.facilities[name]
        replay = self.evaluate(plan, line, amount)
        if not replay or (replay[1], replay[0]["net_cents"], replay[0]["draw_cents"]) != (*rank[1:3], draw):
            raise ValueError("collection and debt service disagree")
        scheduled, worst = replay
        delayed = dict(delayed_payments(plan, self.schedules, line, self.cash + amount)) if draw else {}
        return dict(collection_cents=amount, targets=targets, credit_gap_by_buyer_cents=gaps,
                    routes=routes, cost_cents=plan["cost_cents"], facility=name, scheduled=scheduled,
                    decision_net_cents=worst, one_day_delay=delayed,
                    one_cent_less=self.one_cent_less(name, plan, amount, gaps))

    def solve(self, report):
        # Price the cash alternative directly from the existing exact frontier.
        # It can cap the receipt searched for every line. Plans dominated on
        # that frontier can still repay earlier, so retain all dated routes.
        cash = report["offers"].get(CASH)
        base = self.shift.price(cash["routes"]) if cash and cash["status"] == "funded" else None
        if base and base["net_cents"] >= self.target:
            step = base
        else:
            options = CollectionSteps(self.shift, self.cash).compare({"best": base})
            step = next((s for s in options["steps"] if s["net_cents"] >= self.target), None)
        if step:
            net = step["net_cents"]
            self.consider(CASH, step.get("collection_cents", 0), (net, -step["cost_cents"]),
                          net, net, 0, step["routes"])

        name = report["selected"]
        if name and report["offers"][name]["decision_net_cents"] >= self.target:
            offer, plan = report["offers"][name], report["best"]
            self.consider(name, 0, (plan["net_cents"], -plan["cost_cents"]), offer["decision_net_cents"],
                          offer["net_cents"], offer["draw_cents"], plan["routes"])
        elif self.limit and self.capacity:
            self.visit(0, 0, 0, 0)

        # Tie on contribution across facilities goes to the smaller draw,
        # then name order. Cash wins any tie with a loan.
        def rank(name):
            key, draw, _, _ = self.winners[name]
            return key[0], key[1], -draw

        chosen = max(sorted(self.winners), key=rank, default=None)
        minimum = self.result(chosen) if chosen else None
        cash_only = None
        if CASH in self.winners:
            cash_only = minimum if chosen == CASH else self.result(CASH)
        return dict(target_cents=self.target, eligible_by_buyer_cents=self.eligible,
                    unapplied_by_buyer_cents={b: a["unapplied_cents"] for b, a in self.shift.book["buyers"].items()},
                    minimum=minimum, cash_only=cash_only)


def financed_loads(directory, cutoff, cash, cover_late=False, collect_for=None):
    shift = Shift(directory, cutoff)
    sale = shift.market.sale
    facilities = read_facilities(directory, sale)
    schedules = read_payments(directory, sale, shift.market.mills)
    report = current_financing(shift, schedules, facilities, cash, cover_late, cutoff)
    if collect_for is not None:
        goal = CollectionGoal(shift, cash, schedules, facilities, cover_late, collect_for)
        report["collection_goal"] = goal.solve(report)
    return report


def current_financing(shift, schedules, facilities, cash, cover_late, cutoff):
    locks = {k: v.current for k, v in shift.market.loads.items() if v.locked}
    required = shift.price(locks)
    report = dict(sale=shift.market.sale, as_of=cutoff.isoformat(), budget_cents=cash, locked=locks,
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


def display_collection_goal(report):
    goal = report["collection_goal"]
    result, cash = goal["minimum"], goal["cash_only"]
    print(f"Collection needed for {dollars(goal['target_cents'])} in shift contribution after charges")
    for buyer, amount in goal["unapplied_by_buyer_cents"].items():
        if amount:
            print(f"  Check unapplied cash at {buyer}  |  {dollars(amount)}")
    if result is None:
        eligible = sum(goal["eligible_by_buyer_cents"].values())
        print(f"Even collecting all {dollars(eligible)} of eligible invoices cannot reach this target.")
        return
    if not result["collection_cents"]:
        print("Today's plan already meets the target.")
    else:
        print(f"  If {dollars(result['collection_cents'])} clears before opening")
        for part in result["targets"]:
            print(f"  {part['buyer']}  |  {part['invoice']} {part['part']}  |  {dollars(part['target_cents'])}")
    if result["facility"] != CASH:
        due = report["facilities"][result["facility"]]["maturity_day"]
        line = result["scheduled"]
        print(f"  {result['facility']}  |  draw {dollars(line['draw_cents'])}  |  fee {dollars(line['fee_cents'])}"
              f"  |  scheduled interest {dollars(line['interest_cents'])}  |  repay by day {due}")
        if not report["cover_late"]:
            for mill, late in result["one_day_delay"].items():
                if late["maturity_gap_cents"]:
                    print(f"  {mill} a day late  |  short {dollars(late['maturity_gap_cents'])} at maturity")
                elif late["net_cents"] < goal["target_cents"]:
                    print(f"  {mill} a day late  |  misses target by {dollars(goal['target_cents'] - late['net_cents'])}")
    label = "worst" if report["cover_late"] else "scheduled"
    print(f"  {result['facility']}  |  {label} contribution {dollars(result['decision_net_cents'])}")
    print("  Cash alone  |  " + (dollars(cash["collection_cents"]) + " to collect" if cash else "target out of reach"))
    if result["collection_cents"]:
        why = result["one_cent_less"]
        late = f" with {why['delayed_mill']} late" if why.get("delayed_mill") else ""
        gap = dollars(why["gap_cents"])
        if why["reason"] == "maturity":
            print(f"  One cent less leaves {gap} unpaid at maturity{late}.")
        else:
            print(f"  One cent less leaves a {gap} shortfall in {why['reason'].replace('_', ' ')}{late}.")
        print("  Conditional routes  |  " + ", ".join(f"{k} to {v}" for k, v in sorted(result["routes"].items())))
        print("Update cleared receipts and available cash before issuing a dispatch.")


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
