"""Joint choice of a timber shift and one dated working capital offer."""

from collections import Counter
from copy import copy
from dataclasses import asdict, dataclass
from itertools import chain
from typing import Optional

from finance import CASH, funded_case, installments, read_facilities, read_payments
from next_loads import (CollectionSteps, Search, change_goal, display_caps, display_context, display_routes,
                        plan_with_cover, prepare_shift)
from sale import BASIS, dollars, rounded
from shift_progress import saved_number, with_progress


@dataclass(frozen=True)
class CashDate:
    day: int
    payout: int
    paid: int  # cumulative, including today
    free: Optional[int]  # a balance test, never a second withdrawal

    @property
    def required(self):
        return self.paid + (self.free or 0)


def cash_calendar(deadline, payouts):
    """Only released cash may leave. Each withdrawal still counts at all later dates."""
    due = {}
    for day, amount in payouts:
        if day in due or amount <= 0:
            raise ValueError("give one positive --pay-by amount per day")
        due[day] = amount
    check, free = deadline if deadline else (None, None)
    if check is not None:
        due.setdefault(check, 0)
    dates = []
    paid = 0
    for day, amount in sorted(due.items()):
        paid += amount
        dates.append(CashDate(day, amount, paid, free if day == check else None))
    return dates


class Payments:
    """One fixed shift. Round each mill's installments before pooling by date."""

    def __init__(self, plan, schedules):
        gross = Counter()
        buyers = {}
        for row in plan["lines"]:
            if row["bid"]:
                gross[row["bid"]] += row["gross_cents"]
                buyers.setdefault(row["buyer"], set()).add(row["bid"])
        self.by_buyer = {buyer: sorted(mills) for buyer, mills in sorted(buyers.items())}
        self.by_mill = {m: installments(gross[m], schedules[m]) for m in sorted(gross)}
        self.receipts = Counter()
        for payments in self.by_mill.values():
            self.receipts.update(payments)
        self.purchase = plan["purchase_cents"]
        self.flow = dict(gross_cents=plan["gross_cents"], commission_cents=plan["commission_cents"],
                         upfront_cents=plan["cost_cents"] - self.purchase)

    def scheduled(self, line, cash):
        return funded_case(self.flow, self.receipts, line, cash, self.purchase)

    def delays(self, line, cash, cover_late, buyer_days, *, deadline=None):
        """Shift one mill or one buyer at a time. Recombine before accruing interest."""
        def pay(mills, days):
            receipts = self.receipts.copy()
            for mill in mills:
                for due, amount in self.by_mill[mill].items():
                    receipts[due] -= amount
                    receipts[due + days] += amount
            return funded_case(self.flow, receipts, line, cash, self.purchase)

        if cover_late:
            for mill in self.by_mill:
                yield dict(delayed_mill=mill), pay([mill], 1)
        if not buyer_days:
            return
        for buyer, mills in self.by_buyer.items():
            # Due dates can merge or cross. Interest rounds on each payment
            # date, so testing only the last day can miss a worse result.
            # Once every installment is past maturity, further slips leave
            # both repayment and total gross unchanged.
            first = min(min(self.by_mill[m]) for m in mills)
            last = min(buyer_days, max(1, line.maturity_day - first + 1))
            for days in range(1, last + 1):
                yield dict(delayed_buyer=buyer, delayed_mills=mills, delay_days=days), pay(mills, days)
            # Later receipts cannot change debt service once they all miss
            # maturity. They can still cross a later cash deadline. The
            # largest slip gives the lowest balance in that remaining range.
            if deadline is not None and last < buyer_days and deadline >= first + last:
                yield dict(delayed_buyer=buyer, delayed_mills=mills, delay_days=buyer_days), pay(mills, buyer_days)

    @staticmethod
    def opening(cash, scheduled):
        return (cash + scheduled["draw_cents"] - scheduled["fee_cents"]
                - scheduled["operating_cents"] - scheduled["purchase_cents"])

    def earliest(self, line, cash, cover_late, buyer_days, payouts, deadline, grace, decision_net):
        """Earliest ordered transfers that work on these routes in every covered case."""
        scheduled = self.scheduled(line, cash)
        if scheduled["status"] != "funded":
            raise ValueError("payout comparison failed to replay the selected funding")
        opening = self.opening(cash, scheduled)
        days = [day for day, _ in payouts]
        last = max(days[-1] + grace, deadline[0] if deadline else 0)
        late = self.delays(line, cash, cover_late, buyer_days, deadline=last)
        worst = scheduled["net_cents"]
        for _, case in chain([(None, scheduled)], late):
            if case["status"] != "funded":
                raise ValueError("payout comparison missed a debt payment")
            worst = min(worst, case["net_cents"])
            events = case["events"]
            if deadline:
                check, free = deadline
                available = next((e["cash_cents"] for e in reversed(events) if e["day"] <= check), opening)
            # Debt service consumes only incoming receipts. Released cash
            # therefore never decreases before these external transfers.
            paid = pos = 0
            for i, (_, amount) in enumerate(payouts):
                paid += amount
                if paid > opening:
                    while pos < len(events) and events[pos]["cash_cents"] < paid:
                        pos += 1
                    if pos == len(events):
                        raise ValueError("winning shift cannot release the promised cash")
                    days[i] = max(days[i], events[pos]["day"])
                # A balance check on a payment day comes after the payment.
                if deadline and paid + free > available:
                    days[i] = max(days[i], check + 1)

        # Distinct obligations may first be affordable on the same day.
        # Combine them so the resulting --pay-by arguments replay directly.
        grouped = Counter()
        requests = {}
        needed = 0
        for (requested, amount), day in zip(payouts, days):
            grouped[day] += amount
            requests.setdefault(day, []).append(requested)
            needed = max(needed, day - requested)
        if needed > grace or worst != decision_net:
            raise ValueError("payout timing disagrees with the selected plan")
        calendar = cash_calendar(deadline, grouped.items())
        if self.check_cash(line, cash, scheduled, cover_late, buyer_days, calendar):
            raise ValueError("earliest payout dates failed the cash replay")
        for row in scheduled["payouts"]:
            row["requested_days"] = requests[row["day"]]
        return dict(needed_days=needed, decision_net_cents=worst, **scheduled)

    def check_cash(self, line, cash, scheduled, cover_late, buyer_days, calendar):
        """Attach the funded calendar or return the first missed obligation."""
        if not calendar:
            return None
        opening = self.opening(cash, scheduled)

        def balances(row):
            # Loan service only consumes new receipts. Once released, money
            # can leave without changing any later interest or principal.
            events = iter(row["events"])
            event = next(events, None)
            value = opening
            for point in calendar:
                while event and event["day"] <= point.day:
                    value = event["cash_cents"]
                    event = next(events, None)
                yield value - point.paid

        base = list(balances(scheduled))
        lowest = base.copy()
        causes = [{} for _ in calendar]
        for delay, case in self.delays(line, cash, cover_late, buyer_days, deadline=calendar[-1].day):
            if case["status"] != "funded":
                raise ValueError("unfunded schedule in cash checkpoint")
            for i, value in enumerate(balances(case)):
                if value < lowest[i]:
                    lowest[i], causes[i] = value, delay
        for point, normal, minimum, cause in zip(calendar, base, lowest, causes):
            if point.payout:
                row = dict(day=point.day, amount_cents=point.payout, cumulative_cents=point.paid,
                           scheduled_remaining_cents=normal, minimum_remaining_cents=minimum, **cause)
                if minimum < 0:
                    return dict(reason="payout", gap_cents=-minimum, **row)
                scheduled.setdefault("payouts", []).append(row)
            if point.free is not None:
                row = dict(day=point.day, required_cents=point.free, scheduled_cents=normal,
                           minimum_cents=minimum, gap_cents=max(0, point.free - minimum), **cause)
                if row["gap_cents"]:
                    return dict(reason="cash_by", **row)
                scheduled["cash_by"] = row
        return None

    def report(self, line, cash, buyer_days):
        """Keep the existing mill sensitivity and the worst dated replay per buyer."""
        result = {"one_day_delay": {}}
        if buyer_days:
            result.update(buyer_delay_days=buyer_days, buyer_delays={})
        if line is None:
            return result
        for delay, row in self.delays(line, cash, True, buyer_days):
            if "delayed_mill" in delay:
                result["one_day_delay"][delay["delayed_mill"]] = row
            else:
                buyer = delay["delayed_buyer"]
                prior = result["buyer_delays"].get(buyer)
                # Only funded plans reach this replay. Keep the first tie.
                if row["status"] != "funded":
                    raise ValueError("selected buyer delay fails repayment")
                if prior is None or row["net_cents"] < prior["net_cents"]:
                    result["buyer_delays"][buyer] = dict(row, **delay)
        return result


def missed_deadline(schedules, buyers, line, buyer_days):
    """Can a required case put every possible receipt after maturity?"""
    early = {m: min(days) for m, days in schedules.items() if min(days) <= line.maturity_day}
    if not early:
        return dict(status="no_receipts_by_maturity")
    payers = {buyers[m] for m in early}
    if buyer_days and len(payers) == 1:
        days = line.maturity_day + 1 - min(early.values())
        if days <= buyer_days:
            return dict(status="no_receipts_by_maturity", delayed_buyer=next(iter(payers)),
                        delayed_mills=sorted(early), delay_days=days)
    return None


class CashBound:
    """Optimistic balances for loans and exact cash-only constraints."""

    def __init__(self, search, schedules, cover_late, buyer_days, calendar):
        self.cases = []
        self.required = max((point.required for point in calendar), default=0)
        if not self.required:
            return
        self.gross = {(key, mill): gross for key, _, _, options, _ in search.tasks
                      for mill, gross, _, _ in options}
        profiles = [(set(), 0)]
        if cover_late:
            profiles.extend(({mill}, 1) for mill in schedules)
        if buyer_days:
            buyers = {}
            for mill in schedules:
                buyers.setdefault(search.shift.buyer[mill], set()).add(mill)
            profiles.extend((mills, buyer_days) for mills in buyers.values())
        # Dates with the same cumulative payment shares constrain the
        # same receipts. Keep the strongest total cash need for each.
        thresholds = {}
        for point in calendar:
            if point.required:
                for delayed, days in profiles:
                    key = tuple(sum(v for d, v in schedule.items()
                                    if d + (days if m in delayed else 0) <= point.day)
                                for m, schedule in schedules.items())
                    thresholds[key] = max(thresholds.get(key, 0), point.required)
        for key, required in thresholds.items():
            shares = dict(zip(schedules, key))
            # Ceiling per truck bounds the rounded cumulative installment
            # on the entire mill. Ignore future setup, timber and slot limits.
            tail = [0] * (len(search.tasks) + 1)
            for i in reversed(range(len(search.tasks))):
                options = search.tasks[i][3]
                best = 0
                for mill, gross, direct, _ in options:
                    early = (gross * shares[mill] + BASIS - 1) // BASIS
                    best = max(best, early - direct)
                tail[i] = tail[i + 1] + best
            self.cases.append((tail, shares, required))
        self.cases.sort(key=lambda case: case[0][0] - case[2])

    def possible(self, routes, i, cost, cash):
        # Positive free cash on a draw requires all principal to have
        # cleared. A zero requirement imposes no such condition.
        for tail, shares, required in self.cases:
            early = sum((self.gross[k, m] * shares[m] + BASIS - 1) // BASIS for k, m in routes.items())
            if cash + tail[i] + early < cost + required:
                return False
        return True

    def required_after_costs(self, routes):
        # Installments round cumulative entitlement once per mill. With
        # no loan, the largest permitted slip minimizes receipts to date.
        if not self.cases:
            return 0
        gross = Counter()
        for key, mill in routes.items():
            gross[mill] += self.gross[key, mill]
        return max(required - sum(rounded(total * shares[m], BASIS) for m, total in gross.items())
                   for _, shares, required in self.cases)


class CashBySearch(CollectionSteps):
    """Optimize cash routes, optionally minimizing collections for a contribution target."""

    def __init__(self, shift, cash, schedules, cover_late, buyer_days, calendar, *, target=None, caps=None):
        # For today's comparison, no new payments may restore cash or credit.
        super().__init__(shift, cash, {b: 0 for b in shift.room} if target is None else caps)
        if target is None:
            # The capped fallback also compares a shift with payments
            # already applied. Its available credit is in shift.room.
            self.credit = self.ceiling = shift.room
            self.room = shift.room.copy()
        self.target = target
        self.limit = sum(self.available.values())
        self.boundary = CashBound(self, schedules, cover_late, buyer_days, calendar)

    def visit(self, i, cost, net, moves, first=0):
        if self.boundary.possible(self.routes, i, cost, self.cash + self.limit):
            super().visit(i, cost, net, moves, first)

    def dominated(self, cost, upper):
        if self.target is not None and upper < self.target:
            return True
        least = max(self.threshold(cost), self.boundary.required - self.cash - upper)
        return least > self.limit or (least == self.limit and self.best is not None and upper < self.best[0][0])

    def record(self, score):
        cost = -score[1]
        amount = max(self.threshold(cost), self.boundary.required_after_costs(self.routes) + cost - self.cash)
        if amount <= self.limit and (not self.best or amount < self.limit or score > self.best[0]):
            self.limit = amount
            self.best = score, self.routes.copy()

    def minimum(self):
        if self.budget >= 0:
            self.visit(0, 0, 0, 0)
        if self.best:
            plan, _, _ = self.apply_collection(self.limit, *self.best)
            return dict(plan, collection_cents=self.limit)


class DatedSearch(Search):
    """A higher undated margin can miss maturity. Check each candidate's own receipts."""

    def __init__(self, shift, schedules, line, cash, cover_late, buyer_days, calendar):
        super().__init__(shift, cash + line.limit_cents - line.fee_cents)
        self.schedules, self.line, self.cash = schedules, line, cash
        self.cover_late, self.buyer_days = cover_late, buyer_days
        self.calendar = calendar
        self.boundary = CashBound(self, schedules, cover_late, buyer_days, calendar)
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
        if (cost + self.max_spend[i] > self.cash
                and self.boundary.possible(self.routes, i, cost, self.cash - self.line.fee_cents)):
            super().visit(i, cost, net, moves, first)

    def dominated(self, cost, upper):
        # All remaining interest charges are nonnegative.
        if self.calendar and self.cash + upper - self.line.fee_cents < self.boundary.required:
            return True
        return super().dominated(cost, upper - self.line.fee_cents)

    def record(self, score):
        # Cash already compares all these plans without a fee or interest.
        if -score[1] <= self.cash:
            return
        plan = self.reprice(score, self.routes)
        payments = Payments(plan, self.schedules)
        result = payments.scheduled(self.line, self.cash)
        if result["status"] == "opening_shortfall":
            raise ValueError("loan draw exceeds the searched spending limit")
        cause, worst = dict(delayed_mill=None), result
        minimum = result["net_cents"]
        for delay, row in payments.delays(self.line, self.cash, self.cover_late, self.buyer_days):
            if row["maturity_gap_cents"] > worst["maturity_gap_cents"]:
                cause, worst = delay, row
            if not worst["maturity_gap_cents"]:
                minimum = min(minimum, row["net_cents"])
        gap = worst["maturity_gap_cents"]
        if gap:
            if self.shortfall is None or gap < self.shortfall["maturity_gap_cents"]:
                self.shortfall = dict(worst, routes=self.routes.copy(), **cause)
            return
        rank = (minimum, result["net_cents"], *score[1:])
        if self.best is None or rank > self.best[0]:
            if payments.check_cash(self.line, self.cash, result, self.cover_late, self.buyer_days, self.calendar):
                return
            self.best = rank, dict(result, routes=self.routes.copy(), decision_net_cents=minimum)

    def offer(self, required):
        if self.line.fee_cents > self.cash:
            return dict(status="fee_shortfall", cash_gap_cents=self.line.fee_cents - self.cash)
        if required["cost_cents"] > self.budget:
            return dict(status="opening_shortfall", cash_gap_cents=required["cost_cents"] - self.budget)
        if self.budget <= self.cash:
            return dict(status="no_additional_capacity")
        missed = missed_deadline(self.schedules, self.shift.buyer, self.line, self.buyer_days)
        if missed:
            return missed
        self.visit(0, 0, 0, 0)
        if self.best:
            return self.best[1]
        if self.calendar:
            return dict(status="no_draw_meets_all_requirements")
        return self.shortfall or dict(status="no_additional_load_plan")


class CollectionGoal(CollectionSteps):
    """Smallest collection reaching a net target, even if today's loans cannot fund the locks."""

    def __init__(self, shift, cash, schedules, facilities, cover_late, target, buyer_days, caps, calendar):
        super().__init__(shift, cash, caps)
        self.schedules, self.facilities = schedules, facilities
        self.cover_late, self.target, self.buyer_days = cover_late, target, buyer_days
        self.calendar = calendar
        # A draw covers new work only. Even the cheapest line requires
        # cleared cash for its fee *after* covering any earlier shortfall.
        self.loans = {name: f for name, f in facilities.items()
                      if f.limit_cents > f.fee_cents and f.fee_cents <= self.budget
                      and not missed_deadline(schedules, shift.buyer, f, buyer_days)}
        self.min_fee = min((f.fee_cents for f in self.loans.values()), default=0)
        self.capacity = max((f.limit_cents - f.fee_cents for f in self.loans.values()), default=0)
        self.budget += self.capacity
        self.limit = sum(self.available.values())
        self.at_limit = target
        self.winners = {}
        self.boundary = CashBound(self, schedules, cover_late, buyer_days, calendar)

    def visit(self, i, cost, net, moves, first=0):
        if self.boundary.possible(self.routes, i, cost, self.cash + self.limit - self.min_fee):
            super().visit(i, cost, net, moves, first)

    def dominated(self, cost, upper):
        # No continuation can reduce the credit gap or the opening cash needed. Bound each loan by its
        # own fee and limit: pooling the lowest fee with the highest limit describes a loan nobody offers.
        credit = self.credit_gap()
        for line in self.loans.values():
            most = upper - line.fee_cents
            if most < self.target:
                continue
            least = max(credit, line.fee_cents - self.cash, cost + line.fee_cents - self.cash - line.limit_cents)
            if self.calendar:
                least = max(least, self.boundary.required - self.cash - most)
            if least < self.limit or (least == self.limit and most >= self.at_limit):
                return False
        return True

    def evaluate(self, payments, line, amount):
        opening = self.cash + amount
        scheduled = payments.scheduled(line, opening)
        if scheduled["status"] != "funded" or scheduled["net_cents"] < self.target:
            return None
        worst = scheduled["net_cents"]
        if scheduled["draw_cents"]:
            for _, late in payments.delays(line, opening, self.cover_late, self.buyer_days):
                if late["status"] != "funded" or late["net_cents"] < self.target:
                    return None
                worst = min(worst, late["net_cents"])
        if payments.check_cash(line, opening, scheduled, self.cover_late, self.buyer_days, self.calendar):
            return None
        return scheduled, worst

    def record(self, score):
        net, cost = score[0], -score[1]
        credit = self.credit_gap()
        # When cash covers the tickets, a fee and nonnegative interest
        # cannot improve them. Keep searching other routes needing a draw.
        high = min(self.limit, cost - self.cash - 1)
        if credit > high:
            return
        payments = None
        for name, line in self.loans.items():
            if net - line.fee_cents < self.target:
                continue
            low = max(credit, line.fee_cents - self.cash, cost + line.fee_cents - self.cash - line.limit_cents)
            right = min(high, self.limit)
            if low > right or (low == self.limit and net - line.fee_cents < self.at_limit):
                continue
            if payments is None:
                payments = Payments(self.shift.price(self.routes, room=self.ceiling), self.schedules)
            # With fixed shipments the receipts never change. More cash
            # reduces the draw. At each event, rounded interest and unpaid
            # principal cannot increase, including in each delayed case.
            result = self.evaluate(payments, line, low)
            if result is None:
                result = self.evaluate(payments, line, right) if right > low else None
                if result is None:
                    continue
                while right - low > 1:
                    mid = (low + right) // 2
                    trial = self.evaluate(payments, line, mid)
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

    def one_cent_less(self, name, payments, amount, gaps):
        """Explain the shortfall on the same routes. The search also tried different routes."""
        if not amount:
            return None
        if amount == sum(gaps.values()):
            return dict(reason="buyer_credit", gap_cents=1)
        opening = self.cash + amount - 1
        if opening < 0:
            return dict(reason="prior_reserves_and_cash_floor", gap_cents=-opening)
        line = self.facilities[name]
        scheduled = payments.scheduled(line, opening)
        if scheduled["status"] == "opening_shortfall":
            reason = "signing_fee" if opening < line.fee_cents else "draw_limit"
            if name == CASH:
                reason = "cash_budget"
            return dict(reason=reason, gap_cents=scheduled["cash_gap_cents"])
        late = payments.delays(line, opening, self.cover_late, self.buyer_days)
        for delay, case in chain([(dict(delayed_mill=None), scheduled)], late):
            if case["maturity_gap_cents"]:
                return dict(reason="maturity", gap_cents=case["maturity_gap_cents"], **delay)
            if case["net_cents"] < self.target:
                return dict(reason="contribution", gap_cents=self.target - case["net_cents"], **delay)
        missed = payments.check_cash(line, opening, scheduled, self.cover_late, self.buyer_days, self.calendar)
        if missed:
            return missed
        raise ValueError("a smaller collection still meets the goal")

    def result(self, name):
        rank, draw, score, routes = self.winners[name]
        amount = -rank[0]
        plan, gaps, targets = self.apply_collection(amount, score, routes)
        line = self.facilities[name]
        payments = Payments(plan, self.schedules)
        replay = self.evaluate(payments, line, amount)
        if not replay or (replay[1], replay[0]["net_cents"], replay[0]["draw_cents"]) != (*rank[1:3], draw):
            raise ValueError("collection and debt service disagree")
        scheduled, worst = replay
        delayed = payments.report(line if draw else None, self.cash + amount, self.buyer_days)
        return dict(collection_cents=amount, targets=targets, credit_gap_by_buyer_cents=gaps,
                    routes=routes, cost_cents=plan["cost_cents"], facility=name, scheduled=scheduled,
                    decision_net_cents=worst, **delayed,
                    one_cent_less=self.one_cent_less(name, payments, amount, gaps))

    def solve(self, report):
        # Price the cash alternative directly from the existing exact frontier.
        # It can cap the receipt searched for every line. Plans dominated on
        # that frontier can still repay earlier, so retain all dated routes.
        cash = report["offers"].get(CASH)
        base = self.shift.price(cash["routes"]) if cash and cash["status"] == "funded" else None
        if base and base["net_cents"] >= self.target:
            step = base
        elif self.calendar:
            step = CashBySearch(self.shift, self.cash, self.schedules, self.cover_late, self.buyer_days,
                                self.calendar, target=self.target, caps=self.caps).minimum()
        else:
            options = CollectionSteps(self.shift, self.cash, self.caps).compare({"best": base})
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
        return dict(target_cents=self.target, minimum=minimum, cash_only=cash_only, **self.collection_terms())

    def best_within_caps(self, report, cutoff):
        # More cleared cash only reduces draw and interest on the same
        # routes. A buyer's payment can only increase its credit room.
        # Solve at the ceiling, then find the least payment earning that much.
        funded = report
        total = sum(self.available.values())
        if total:
            shift = copy(self.shift)
            shift.room = self.ceiling
            funded = current_financing(shift, self.schedules, self.facilities, self.cash + total,
                                       self.cover_late, cutoff, self.buyer_days, self.calendar)
        if not funded["selected"]:
            return None
        best = funded["offers"][funded["selected"]]["decision_net_cents"]
        if best >= self.target:
            raise ValueError("full collection meets a supposedly unreachable target")
        goal = CollectionGoal(self.shift, self.cash, self.schedules, self.facilities, self.cover_late,
                              best, self.buyer_days, self.caps, self.calendar)
        result = goal.solve(report)["minimum"]
        if not result or result["decision_net_cents"] != best:
            raise ValueError("capped contribution failed collection replay")
        return result


def payout_windows(limit, solve, original, replay):
    """Solve at the latest dates, then jump back to the first day a winner stops fitting."""
    windows = []
    end = limit
    target = original.get("collection_goal", {}).get("target_cents")
    while end >= 0:
        report = solve(end) if end else original
        name = report["selected"]
        current = replay(name, report["offers"][name], end) if name else None
        first = current["needed_days"] if current else 0
        row = dict(last_days=end, current=current)
        if target is not None:
            goal = report["collection_goal"]["minimum"]
            conditional = replay(goal["facility"], goal, end) if goal else None
            row["for_target"] = conditional
            if conditional:
                first = max(first, conditional["needed_days"])
        # Earlier deadlines can only rule plans out. Each surviving winner
        # still attains the same objective, and infeasibility also persists.
        windows.append(dict(first_days=first, **row))
        end = first - 1
    windows.reverse()
    result = dict(max_days=limit, windows=windows,
                  first_funded_days=next((w["first_days"] for w in windows if w["current"]), None))
    if target is not None:
        feasible = [w for w in windows if w["for_target"]]
        result["target_cents"] = target
        result["first_target_days"] = feasible[0]["first_days"] if feasible else None
        result["first_without_collection_days"] = next(
            (w["first_days"] for w in feasible if not w["for_target"]["collection_cents"]), None)
    return result


def financed_loads(directory, cutoff, cash, cover_late=False, collect_for=None, *, buyer_days=0, collection_caps=None,
                   job_cash=None, cash_floor=None, deadline=None, payouts=(), grace=None, resume_from=None,
                   max_changes=None, issued_from=(), cover_returns=None, changes_for=None):
    if collection_caps and collect_for is None:
        raise ValueError("collection limits require a target")
    if type(buyer_days) is not int or not 0 <= buyer_days <= 365:
        raise ValueError("buyer delay must be a whole number of days from 0 through 365")
    payouts = sorted(payouts)
    if grace is not None and (type(grace) is not int or not 0 <= grace <= 365 or not payouts
                              or payouts[-1][0] + grace > 99999):
        raise ValueError("expected payouts and 0 to 365 extra days ending by day 99999")
    original = cash_calendar(deadline, payouts)
    shift, progress = prepare_shift(directory, cutoff, resume_from, max_changes, issued_from, job_cash)
    cash, funds = shift.spending(cash, job_cash, cash_floor)
    sale = shift.market.sale
    facilities = read_facilities(directory, sale)
    schedules = read_payments(directory, sale, shift.market.mills)

    def choose(amount, calendar=original):
        return current_financing(shift, schedules, facilities, amount, cover_late, cutoff, buyer_days, calendar)

    base = plan_with_cover(shift, cash, funds, cover_returns, choose)
    cash = base["budget_cents"]

    def solve(extra):
        calendar = cash_calendar(deadline, ((day + extra, value) for day, value in payouts)) if extra else original
        decision = choose(cash, calendar) if extra else base
        if collect_for is not None:
            goal = CollectionGoal(shift, cash, schedules, facilities, cover_late, collect_for, buyer_days,
                                  collection_caps, calendar)
            comparison = goal.solve(decision)
            if not extra and collection_caps and comparison["minimum"] is None:
                comparison["best_within_caps"] = goal.best_within_caps(decision, cutoff)
            decision["collection_goal"] = comparison
        return decision

    def replay(name, choice, extra):
        paid = Counter()
        for part in choice.get("targets", ()):
            paid[part["buyer"]] += part["target_cents"]
        amount = sum(paid.values())
        room = {buyer: max(0, credit + paid[buyer]) for buyer, credit in shift.credit.items()}
        plan = shift.price(choice["routes"], room=room)
        if plan["violations"] or amount != choice.get("collection_cents", 0):
            raise ValueError("payout comparison failed buyer credit or collection replay")
        dates = Payments(plan, schedules).earliest(facilities[name], cash + amount, cover_late, buyer_days,
                                                   payouts, deadline, extra, choice["decision_net_cents"])
        if "targets" in choice:
            dates.update(collection_cents=amount, targets=choice["targets"])
        return dict(facility=name, routes=choice["routes"], **dates)

    report = solve(0)
    if grace is not None:
        report["payout_grace"] = payout_windows(grace, solve, report, replay)
    if changes_for is not None:
        def replan(trial):
            return current_financing(trial, schedules, facilities, cash, cover_late, cutoff, buyer_days, original)

        report["change_goal"] = change_goal(shift, report, changes_for, replan)
    return with_progress(report, progress)


def replay_financing(directory, shift, day, cash, funds, selection, saved):
    """Recompute old offers using only the requested terms, never saved draws or receipts."""
    late = saved.get("cover_late")
    transfers = saved.get("payouts", [])
    if type(late) is not bool or not isinstance(transfers, list):
        raise ValueError("invalid issued financing terms")
    days = saved_number(saved, "buyer_delay_days", 365) if "buyer_delay_days" in saved else 0
    deadline = None
    if "cash_by" in saved:
        point = saved["cash_by"]
        deadline = saved_number(point, "day", 99999), saved_number(point, "required_cents")
    payouts = [(saved_number(p, "day", 99999), saved_number(p, "amount_cents")) for p in transfers]
    sale = shift.market.sale
    schedules = read_payments(directory, sale, shift.market.mills)
    facilities = read_facilities(directory, sale)
    calendar = cash_calendar(deadline, payouts)

    def choose(amount):
        return current_financing(shift, schedules, facilities, amount, late, day, days, calendar)

    return plan_with_cover(shift, cash, funds, selection, choose)


def current_financing(shift, schedules, facilities, cash, cover_late, cutoff, buyer_days, calendar):
    required = shift.commitments()
    report = dict(sale=shift.market.sale, as_of=cutoff.isoformat(), budget_cents=cash, locked=required["routes"],
                  credit_room_cents=shift.room, prior_exceptions=shift.exceptions,
                  job_before_cents=shift.earnings, violations=required["violations"],
                  facilities={k: asdict(v) for k, v in facilities.items()}, offers={},
                  selected=None, best=None, gain_over_cash_cents=None, projected_job_after_finance_cents=None,
                  cover_late=cover_late, one_day_delay={})
    if buyer_days:
        report.update(buyer_delay_days=buyer_days, buyer_delays={})
    for point in calendar:
        if point.payout:
            report.setdefault("payouts", []).append(dict(day=point.day, amount_cents=point.payout))
        if point.free is not None:
            report["cash_by"] = dict(day=point.day, required_cents=point.free)
    if cash < 0:
        report["violations"].append(f"prior reserves and cash floor short {dollars(-cash)}")
    if report["violations"]:
        return report
    offers = report["offers"]
    base = (CashBySearch(shift, cash, schedules, cover_late, buyer_days, calendar).minimum()
            if calendar else Search(shift, cash).solve())
    if base:
        payments = Payments(base, schedules)
        offers[CASH] = dict(payments.scheduled(facilities[CASH], cash), routes=base["routes"],
                            decision_net_cents=base["net_cents"])
        if payments.check_cash(facilities[CASH], cash, offers[CASH], cover_late, buyer_days, calendar):
            raise ValueError("cash route missed the deadline on replay")
    elif shift.max_changes is not None and required["cost_cents"] <= cash:
        offers[CASH] = dict(status="no_cash_plan_within_change_limit_and_requirements")
    elif calendar and required["cost_cents"] <= cash:
        offers[CASH] = dict(status="cash_deadline_unreachable")
    else:
        offers[CASH] = dict(status="opening_shortfall", cash_gap_cents=required["cost_cents"] - cash)
    for name, line in facilities.items():
        if name != CASH:
            offers[name] = DatedSearch(shift, schedules, line, cash, cover_late, buyer_days, calendar).offer(required)
    feasible = [name for name, row in offers.items() if row["status"] == "funded"]
    if not feasible and shift.max_changes is not None:
        report["violations"].append("no funded plan meets the change limit and repayment requirements")
    if feasible:
        # Cash precedes equally profitable loans. Prefer smaller draws and then name order.
        winner = max(feasible, key=lambda k: (offers[k]["decision_net_cents"], -offers[k]["draw_cents"]))
        result = offers[winner]
        best = shift.price(result["routes"])
        net = result["net_cents"]
        if best["violations"] or best["net_cents"] != net + result["fee_cents"] + result["interest_cents"]:
            raise ValueError("funded receipts do not reconcile to shift contribution")
        decision = result["decision_net_cents"]
        report.update(selected=winner, best=best, projected_job_after_finance_cents=shift.projected + net,
                      gain_over_cash_cents=decision - base["net_cents"] if base else None)
        if winner != CASH:
            report.update(Payments(best, schedules).report(facilities[winner], cash, buyer_days))
        if cover_late or buyer_days:
            cases = [result, *report.get("buyer_delays", {}).values()]
            if cover_late:
                cases.extend(report["one_day_delay"].values())
            if any(r["status"] != "funded" for r in cases) or min(r["net_cents"] for r in cases) != decision:
                raise ValueError("repayment check failed for the selected routes")
            report["worst_projected_job_cents"] = shift.projected + decision
    return report


def delay_description(row):
    if row.get("delayed_buyer"):
        days = row["delay_days"]
        mills = ", ".join(row["delayed_mills"])
        return f"{row['delayed_buyer']} {days} day{'s' if days != 1 else ''} late ({mills})"
    return f"{row['delayed_mill']} late" if row.get("delayed_mill") else ""


def display_grace(study):
    print("Possible payout extensions  |  original dates still control dispatch")
    if "target_cents" in study:
        print(f"  Invoice collections to reach {dollars(study['target_cents'])} in shift contribution")
    for window in study["windows"]:
        print(f"  Extra days {window['first_days']} to {window['last_days']}")
        for key, label in (("current", "Current funds"), ("for_target", "Target")):
            if key not in window:
                continue
            plan = window[key]
            if not plan:
                print(f"    {label}  |  infeasible")
                continue
            if key == "for_target":
                label += f" with {dollars(plan['collection_cents'])} collected"
            print(f"    {label}  |  {plan['facility']}  |  {len(plan['routes'])} loads"
                  f"  |  contribution {dollars(plan['decision_net_cents'])}")
            for part in plan.get("targets", ()):
                print(f"      {part['buyer']}  |  {part['invoice']} {part['part']}  |  {dollars(part['target_cents'])}")
            for row in plan["payouts"]:
                print(f"      Pay {dollars(row['amount_cents'])} on day {row['day']}"
                      f"  |  at least {dollars(row['minimum_remaining_cents'])} left")
    print("Confirm any new dates and cleared receipts before rerunning for dispatch.")


def display_checkpoint(result):
    for row in result.get("payouts", ()):
        cause = delay_description(row)
        print(f"    Day {row['day']} after paying {dollars(row['amount_cents'])}"
              f"  |  scheduled {dollars(row['scheduled_remaining_cents'])}"
              f"  |  minimum {dollars(row['minimum_remaining_cents'])}" + (f" with {cause}" if cause else ""))
    if "cash_by" in result:
        point = result["cash_by"]
        cause = delay_description(point)
        print(f"    Day {point['day']} free cash after debt service  |  scheduled {dollars(point['scheduled_cents'])}"
              f"  |  minimum {dollars(point['minimum_cents'])}" + (f" with {cause}" if cause else ""))


def display_buyer_delays(report):
    if report.get("buyer_delays"):
        print("Lowest contribution for each buyer delay on these routes")
        for row in report["buyer_delays"].values():
            payoff = next(e["day"] for e in row["events"] if not e["principal_cents"])
            print(f"  {delay_description(row)}  |  repaid day {payoff}  |  after financing {dollars(row['net_cents'])}")


def display_collection_goal(report):
    goal = report["collection_goal"]
    result, cash = goal["minimum"], goal["cash_only"]
    print(f"Collection needed for {dollars(goal['target_cents'])} in shift contribution after charges")
    display_caps(goal)
    for buyer, amount in goal["unapplied_by_buyer_cents"].items():
        if amount:
            print(f"  Check unapplied cash at {buyer}  |  {dollars(amount)}")
    target = goal["target_cents"]
    fallback = "best_within_caps" in goal
    if fallback:
        result = goal["best_within_caps"]
        if result is None:
            print("Even with all available receipts, the commitments cannot be funded within those limits.")
            return
        target = result["decision_net_cents"]
        print(f"Best within limits {dollars(target)}  |  short of target by {dollars(goal['target_cents'] - target)}")
    elif result is None:
        eligible = sum(goal["eligible_by_buyer_cents"].values())
        print(f"Even collecting all {dollars(eligible)} of eligible invoices cannot reach this target.")
        return
    if not result["collection_cents"]:
        print("Today's plan is already the best within those limits." if fallback else
              "Today's plan already meets the target.")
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
                elif late["net_cents"] < target:
                    loss = "below that contribution" if fallback else "misses target"
                    print(f"  {mill} a day late  |  {loss} by {dollars(target - late['net_cents'])}")
        display_buyer_delays(result)
    label = "worst" if report["cover_late"] or report.get("buyer_delay_days") else "scheduled"
    print(f"  {result['facility']}  |  {label} contribution {dollars(result['decision_net_cents'])}")
    display_checkpoint(result["scheduled"])
    if not fallback:
        print("  Cash alone  |  " + (dollars(cash["collection_cents"]) + " to collect" if cash else "target out of reach"))
    if result["collection_cents"]:
        why = result["one_cent_less"]
        delay = delay_description(why)
        late = f" with {delay}" if delay else ""
        gap = dollars(why["gap_cents"])
        if why["reason"] == "maturity":
            print(f"  One cent less leaves {gap} unpaid at maturity{late}.")
        elif why["reason"] == "cash_by":
            print(f"  One cent less leaves day {why['day']} cash short by {gap}{late}.")
        elif why["reason"] == "payout":
            print(f"  One cent less leaves the day {why['day']} payout short by {gap}{late}.")
        else:
            print(f"  One cent less leaves a {gap} shortfall in {why['reason'].replace('_', ' ')}{late}.")
        print("  Conditional routes  |  " + ", ".join(f"{k} to {v}" for k, v in sorted(result["routes"].items())))
        if "job_cash" in report:
            print("Update receipts and applications, then rerun with the same opening job cash.")
        else:
            print("Update cleared receipts and available cash before issuing a dispatch.")


def display_financed_loads(report):
    print(f"Sim next loads  |  {report['sale']} after {report['as_of']}  |  cash {dollars(report['budget_cents'])}")
    display_context(report)
    if "payouts" in report:
        print("Pay after debt service  |  " + "  |  ".join(
            f"day {row['day']} {dollars(row['amount_cents'])}" for row in report["payouts"]))
    if "cash_by" in report:
        point = report["cash_by"]
        extra = " and payouts" if "payouts" in report else ""
        print(f"Require {dollars(point['required_cents'])} free at the end of day {point['day']} after debt service{extra}.")
    print(f"Job contribution so far {dollars(report['job_before_cents'])}"
          f"  |  prior exceptions to review {report['prior_exceptions']}")
    days = report.get("buyer_delay_days")
    covered = report["cover_late"] or days
    if days:
        duration = "one day" if days == 1 else f"up to {days} days"
        extra = " Also test one mill a day late separately." if report["cover_late"] else ""
        print(f"Require repayment with all mills of any one buyer {duration} late.{extra}")
    elif report["cover_late"]:
        print("Rank by worst contribution with any one mill a day late. All cases must repay on time.")
    else:
        print("Compare cash with plans requiring an additional draw. Assume all scheduled payments clear.")
    for name, row in report["offers"].items():
        status = row["status"]
        if status != "funded":
            reason = status.replace("_", " ")
            if status == "maturity_shortfall":
                reason = f"smallest gap at maturity {dollars(row['maturity_gap_cents'])}"
            elif "cash_gap_cents" in row:
                reason += " " + dollars(row["cash_gap_cents"])
            delay = delay_description(row)
            if delay:
                reason += f" with {delay}"
            print(f"  {name}  |  {reason}")
            continue
        worst = f"  |  worst {dollars(row['decision_net_cents'])}" if covered else ""
        print(f"  {name}  |  draw {dollars(row['draw_cents'])}  |  fee {dollars(row['fee_cents'])}"
              f"  |  interest {dollars(row['interest_cents'])}  |  after financing {dollars(row['net_cents'])}{worst}")
        display_checkpoint(row)
    if not report["best"]:
        reason = ("no plan meets all cash and repayment requirements" if "cash_by" in report or "payouts" in report
                  else "no funding option covers commitments")
        print("No feasible shift  |  " + (", ".join(report["violations"]) or reason))
        return
    name = report["selected"]
    plan = report["best"]
    print(f"Ship {len(plan['routes'])} of {len(plan['lines'])}  |  opening cost {dollars(plan['cost_cents'])}"
          f"  |  gross {dollars(plan['gross_cents'])}  |  before financing {dollars(plan['net_cents'])}")
    print(f"Choose {name}  |  projected job contribution {dollars(report['projected_job_after_finance_cents'])}")
    if covered:
        print(f"Worst projected job contribution {dollars(report['worst_projected_job_cents'])}")
    if report["gain_over_cash_cents"] is not None:
        label = "Worst gain" if covered else "Gain"
        print(f"{label} over cash {dollars(report['gain_over_cash_cents'])}")
    if name != CASH:
        print(f"Repay by day {report['facilities'][name]['maturity_day']}")
        for event in report["offers"][name]["events"]:
            print(f"  Day {event['day']}  |  receipt {dollars(event['receipt_cents'])}"
                  f"  |  interest paid {dollars(event['interest_paid_cents'])}"
                  f"  |  principal left {dollars(event['principal_cents'])}")
        display_buyer_delays(report)
        print("If one mill pays a day late on these same routes")
        for mill, case in report["one_day_delay"].items():
            if case["maturity_gap_cents"]:
                print(f"  {mill}  |  short at maturity {dollars(case['maturity_gap_cents'])}")
            else:
                print(f"  {mill}  |  repaid  |  after financing {dollars(case['net_cents'])}")
    display_routes(report)
