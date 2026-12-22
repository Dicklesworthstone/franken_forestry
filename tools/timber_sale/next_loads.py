"""Choose the next uncut loads using remaining credit and an incremental cost budget."""

from bisect import bisect_left, bisect_right
from collections import Counter
from copy import copy
import csv
from fractions import Fraction
import json
import sys

from dispatch import Market, decimal_text, read_dispatch, ticket
from margins import margins, return_reserve
from receivables import display_revisions
from sale import MAX_PRICE, dollars, extension, load_terms
from shift_progress import (IDENTITY, MONEY, active_routes, changed_instructions, dispatch_values, display_progress,
                            intake_changes, load_sources, read_decision, read_original, remaining_market,
                            saved_number, verify_decision, verify_original, with_progress)


MAX_LOADS = 200
MAX_NODES = 2_000_000
TOLL = 1 << 12  # tolls are in this part of a cent, so the bound is exact integer arithmetic
ROWS = 500  # amounts of credit to keep for each buyer and load


class Shift:
    def __init__(self, directory, cutoff):
        self.cutoff = cutoff
        terms = load_terms(directory)
        market = self.market = Market(*read_dispatch(directory, terms))
        if len(market.loads) > MAX_LOADS:
            raise ValueError(f"at most {MAX_LOADS} proposed loads for subset search")
        self.origins = load_sources(directory, market)
        report = margins(directory, cutoff, purchases=True, terms=terms, proposal=(market, self.origins))
        self.rejections = report.get("rejections", [])
        self.book = report["collections"]
        self.exceptions = report["exception_count"]
        self.earnings = report["job"]["totals"]["contribution_cents"]
        self.projected = self.earnings
        self.transit_cost = 0
        self.issued_routes = {}
        self.max_changes = None
        self.usable = report["totals"]["usable_cents"]
        self.excluded = report["receipts"]["cleared_cents"] - self.usable
        self.work_reserve = report["totals"]["cost_reserve_cents"]
        self.purchase_reserve = report["job"]["settlement"]["totals"]["reserve_cents"]
        self.after_reserve = report["job"]["totals"]["after_reserve_cents"]
        self.buyer = self.book["buyer_by_bid"]
        if not market.mills.keys() <= self.buyer.keys():
            raise ValueError("every intake mill needs a buyer mapping")
        self.credit = {k: v["limit_cents"] - v["exposure_cents"] for k, v in self.book["buyers"].items()}
        self.room = {k: max(0, v) for k, v in self.credit.items()}
        # Setup is charged once per mill and sale, including previous work.
        self.setup = {k: 0 if report["by_mill"][k]["tickets"] else bid.fixed for k, bid in market.bids.items()}
        signed = self.signed = report["job"]["settlement"]["by_tract"]
        self.rates, self.quantities = {}, {}
        self.unused = {name: t["top_up_cents"] for name, t in signed.items()}
        for key, name in self.origins.items():
            if name not in signed:
                raise ValueError(f"load_origins.csv needs a signed tract for {key}")
            tract, grade = signed[name], market.loads[key].product
            if tract["form"] == "pay_as_cut":
                details = tract["products"].get(grade)
                if not details or details["unit"] != market.units[grade]:
                    raise ValueError(f"load_origins.csv expected an agreed stumpage rate and matching unit for {key}")
                self.rates[name, grade] = details["rate_cents"]
                self.quantities[name, grade] = details["quantity_thousandths"]

    def spending(self, budget, job_cash, floor):
        if job_cash is None:
            if budget is None or floor is not None:
                raise ValueError("supply a net budget or job cash with an optional cash floor")
            return budget, {}
        if budget is not None:
            raise ValueError("job cash and net budget are alternatives")
        floor = floor or 0
        # A collection must close any old gap before it can fund a truck
        # or a loan fee. Preserve the sign even when every load can wait.
        cash = job_cash + self.after_reserve - floor
        detail = dict(opening_cents=job_cash, usable_cents=self.usable, excluded_cleared_cents=self.excluded,
                      work_reserve_cents=self.work_reserve, purchase_reserve_cents=self.purchase_reserve,
                      after_reserve_cents=job_cash + self.after_reserve, floor_cents=floor,
                      shortfall_cents=max(0, -cash))
        if self.transit_cost:
            detail["in_transit_reserve_cents"] = self.transit_cost
        if self.rejections:
            detail["rejection_in_work_reserve_cents"] = sum(r["extra_cents"] for r in self.rejections)
        return cash, dict(job_cash=detail)

    def price(self, routes, *, room=None):
        if self.max_changes is not None:
            keys = routes.keys() | self.issued_routes.keys()
            if sum(routes.get(k) != self.issued_routes.get(k) for k in keys) > self.max_changes:
                raise ValueError("repriced plan exceeds the dispatch change limit")
        plan, _, _ = self._price(self.market.loads, routes, self.room if room is None else room)
        return plan

    def commitments(self):
        # A lower bound on costs and slots, not a candidate dispatch. With a
        # change limit the crew may also have to keep some unlocked routes.
        routes = {k: v.current for k, v in self.market.loads.items() if v.locked}
        return self._price(self.market.loads, routes, self.room)[0]

    def reserve_transit(self, routes, intake):
        """Reserve what left the landing without creating scale tickets or receipts."""
        loads = {key: self.market.loads[key] for key in sorted(routes)}
        plan, self.quantities, self.unused = self._price(loads, routes, self.room, intake=intake)
        for line in plan["lines"]:
            line["action"] = "in_transit"
            self.setup[line["bid"]] = 0
        for buyer, gross in plan["gross_by_buyer_cents"].items():
            self.credit[buyer] -= gross
            self.room[buyer] = max(0, self.credit[buyer])
        self.transit_cost = plan["cost_cents"]
        self.after_reserve -= self.transit_cost
        self.projected = plan["projected_job_cents"]
        return plan

    def _price(self, loads, routes, room, *, intake=None):
        """Rebuild costs in load ID order, separately from the search order."""
        mills, lanes, gross = Counter(), Counter(), Counter()
        qty, unused = self.quantities.copy(), self.unused.copy()
        lines, violations = [], []
        for key, load in loads.items():
            mill, name = routes.get(key), self.origins[key]
            row = dict(load=key, tract=name, product=load.product, quantity_thousandths=load.quantity,
                       unit=self.market.units[load.product], locked=load.locked, current_bid=load.current,
                       bid=mill, buyer=self.buyer.get(mill), action="ship" if mill else "hold")
            lines.append(row)
            if load.locked and mill != load.current:
                raise ValueError(f"commitment changed for {key}")
            if not mill:
                continue
            if mill in load.excluded:
                raise ValueError(f"{key} was rejected by {mill}")
            detail = ticket(self.market.bids[mill], load)
            setup = self.setup[mill] if not mills[mill] else 0
            mills[mill] += 1
            lanes[mill, load.product] += 1
            gross[self.buyer[mill]] += detail["gross_cents"]
            source = name, load.product
            purchase = 0
            if source in self.rates:
                rate = self.rates[source]
                before = extension(qty[source], rate)
                qty[source] += load.quantity
                change = extension(qty[source], rate) - before
                purchase = max(0, change - unused[name])
                unused[name] = max(0, unused[name] - change)
            net = detail["before_fixed_cents"] - setup - purchase
            row.update(**detail, setup_cents=setup, purchase_cents=purchase, net_cents=net,
                       cost_cents=detail["gross_cents"] - net)
        for key, mill in (self.market.mills if intake is None else intake).items():
            if mills[key] > mill.slots:
                violations.append(f"{key} short {mills[key] - mill.slots} slots")
            for grade, limit in sorted(mill.limits.items()):
                if lanes[key, grade] > limit:
                    violations.append(f"{key} short {lanes[key, grade] - limit} {grade} slots")
        for buyer, available in room.items():
            if gross[buyer] > available:
                violations.append(f"{buyer} short {dollars(gross[buyer] - available)} credit")
        totals = {k + "_cents": sum(r.get(k + "_cents", 0) for r in lines) for k in MONEY}
        plan = dict(**totals, routes=routes, lines=lines, violations=violations,
                    gross_by_buyer_cents=gross, projected_job_cents=self.projected + totals["net_cents"])
        return plan, qty, unused


def contribution(report):
    if "selected" in report:
        return report["offers"][report["selected"]]["decision_net_cents"]
    return report["best"]["net_cents"]


def plan_with_cover(shift, budget, funds, selection, solve):
    """Solve once on the books, then with one fixed cash and credit reserve."""
    if "invoice_revisions" in shift.book:
        funds = dict(funds, invoice_revisions=shift.book["invoice_revisions"])
    if selection is None:
        report = solve(budget)
        report.update(funds)
        return report

    cover = return_reserve(shift.book, selection)
    ordinary = solve(budget)
    cover.update(budget_before_cents=budget, credit_room_before_cents=shift.room, unprotected=None)
    if ordinary["best"]:
        plan = ordinary["best"]
        facility = ordinary.get("selected")
        offer = ordinary["offers"][facility] if facility else {}
        draw = offer.get("draw_cents", 0)
        cover["unprotected"] = dict(routes=plan["routes"], facility=facility, draw_cents=draw,
                                    contribution_cents=contribution(ordinary))
        # Keep the proposed draw fixed. Signing fees come from cash.
        outlay = offer.get("fee_cents", 0) + max(0, plan["cost_cents"] - draw)
    for case in cover["cases"].values():
        buyer = case["buyer"]
        room = shift.credit[buyer] - case["exposure_increase_cents"]
        case["prior_over_limit_cents"] = max(0, -room)
        if ordinary["best"]:
            gross = plan["gross_by_buyer_cents"].get(buyer, 0)
            case["credit_gap_cents"] = max(0, gross - room) if gross else 0
            case["opening_gap_cents"] = max(0, outlay + case["cash_loss_cents"] - budget)

    # Preserve negative credit for the collection search. Until a buyer
    # clears an overage, none of its mills can take another load.
    shift.credit = {k: v - cover["credit_reserve_cents"][k] for k, v in shift.credit.items()}
    shift.room = {k: max(0, v) for k, v in shift.credit.items()}
    available = budget - cover["cash_reserve_cents"]
    if "job_cash" in funds:
        funds["job_cash"]["after_reserve_cents"] -= cover["cash_reserve_cents"]
        funds["job_cash"].update(return_reserve_cents=cover["cash_reserve_cents"],
                                 shortfall_cents=max(0, -available))
    report = solve(available)
    if report["best"] and ordinary["best"]:
        cover["contribution_cost_cents"] = contribution(ordinary) - contribution(report)
    report.update(return_cover=cover, **funds)
    return report


def replay_decision(directory, day, shift, saved, progress=None):
    cover = saved.get("return_cover")
    if "return_cover" in saved and (not isinstance(cover, dict) or cover.get("selection") is None):
        raise ValueError("invalid issued receipt return coverage")
    selection = cover["selection"] if cover else None
    if "job_cash" in saved:
        if progress and progress.get("prior_obligations"):
            raise ValueError("previous draws or payouts require a fresh net --budget")
        job = saved["job_cash"]
        cash, funds = shift.spending(None, saved_number(job, "opening_cents"), saved_number(job, "floor_cents"))
    else:
        cash = saved_number(cover, "budget_before_cents") if cover else saved_number(saved, "budget_cents")
        funds = {}
    if "selected" in saved:
        # The dated solver itself uses Shift and Search. Only load its
        # replay adapter after these classes have been initialized.
        from load_finance import replay_financing
        report = replay_financing(directory, shift, day, cash, funds, selection, saved)
    else:
        report = plan_with_cover(shift, cash, funds, selection, lambda amount: current_cash(shift, day, amount))
    verify_decision(saved, with_progress(report, progress))
    return report


def use_instructions(shift, progress, latest, obligations, limit):
    """Only the crew baseline moves. Accepted scale stays relative to the first dispatch."""
    issued = latest["as_of"] if latest else progress["original_as_of"]
    returned = {}
    for trip in shift.rejections:
        if trip["rejected"] > issued:
            returned.setdefault(trip["load"], trip["bid"])
    if returned:
        progress["returned_to_landing"] = sorted(returned.keys() & shift.market.loads.keys())
    if latest:
        departed = {r["load"]: r["bid"] for r in progress.get("in_transit", {}).get("lines", [])}
        departed.update((r["load"], r["bid"]) for r in progress["completed"])
        for row in latest["progress"].get("in_transit", {}).get("lines", []):
            key = row["load"]
            if returned.get(key, departed.get(key)) != row["bid"]:
                raise ValueError(f"{key} was in transit and needs the same destination, matching scale or rejection")
        routes = latest["best"]["routes"]
        progress.update(issued_as_of=latest["as_of"],
                        issued_routes={k: routes[k] for k in shift.market.loads if k in routes},
                        issued_projection_cents=latest["progress"]["revised_projection_cents"])
    if obligations:
        progress["prior_obligations"] = obligations.copy()
    shift.issued_routes = active_routes(progress)
    if limit is not None:
        shift.max_changes = progress["max_changes"] = limit


def record_obligations(report, obligations):
    if "selected" in report:
        offer = report["offers"][report["selected"]]
        if offer["draw_cents"] or report.get("payouts"):
            obligations.append(dict(as_of=report["as_of"], facility=report["selected"],
                                    draw_cents=offer["draw_cents"], fee_cents=offer["fee_cents"],
                                    interest_cents=offer["interest_cents"], payouts=report.get("payouts", [])))


def prepare_shift(directory, cutoff, resume_from, max_changes, issued_from=(), job_cash=None):
    links = directory / "load_tickets.csv"
    if max_changes is not None:
        if resume_from is None or type(max_changes) is not int or not 0 <= max_changes <= MAX_LOADS:
            raise ValueError(f"--max-changes needs --resume-from and a whole count from 0 to {MAX_LOADS}")
    if resume_from is None:
        if issued_from:
            raise ValueError("--issued-from requires --resume-from")
        for path in (links, directory / "in_transit.csv", directory / "rejections.csv", directory / "intake_changes.csv"):
            if path.exists():
                raise ValueError(f"{path.name} requires --resume-from with the original dispatch")
    shift = Shift(directory, cutoff)
    if resume_from is None:
        return shift, None
    obligations = []
    with resume_from.open(encoding="utf-8-sig") as stream:
        is_json = next((line.lstrip().startswith("{") for line in stream if line.strip()), False)
    if is_json:
        day, saved = read_decision(resume_from, cutoff)
        original = Shift(directory, day)
        first = replay_decision(directory, day, original, saved)
        priced = first["best"]
        if "selected" in first:
            priced = dict(priced, projected_job_cents=first["projected_job_after_finance_cents"])
        record_obligations(first, obligations)
    else:
        day, plan = read_original(resume_from, shift.market, cutoff)
        original = Shift(directory, day)
        if "invoice_revisions" in original.book:
            raise ValueError("use the full --json decision to verify the posted invoice revisions")
        priced = verify_original(original, day, plan)
    # The current job already includes these tickets in setup, stumpage,
    # credit and reserves. Only the physical proposal still needs adjusting.
    notices = intake_changes(directory / "intake_changes.csv", shift.market, day)
    shift.market, progress = remaining_market(links, shift, day, original, priced, notices)
    previous, latest = day, None
    for path in issued_from:
        previous, saved = read_decision(path, cutoff, after=previous)
        snapshot = saved["progress"]
        if not isinstance(snapshot, dict):
            raise ValueError("invalid issued progress")
        prior = Shift(directory, previous)
        prior.market, past = remaining_market(links, prior, day, original, priced, notices, snapshot=snapshot)
        limit = saved_number(snapshot, "max_changes", MAX_LOADS) if "max_changes" in snapshot else None
        use_instructions(prior, past, latest, obligations, limit)
        latest = replay_decision(directory, previous, prior, saved, past)
        record_obligations(latest, obligations)
    if obligations and job_cash is not None:
        raise ValueError("previous draws or payouts require a fresh net --budget after reserving prior obligations")
    use_instructions(shift, progress, latest, obligations, max_changes)
    return shift, progress


class Tolls:
    """Prices on mill slots, lanes, buyer credit and cash, so a bound cannot give every load the best mill.

    For any tolls of zero or more, no plan earns more than every load's best choice after tolls, plus the tolls on all that
    is open. Good tolls only make that total small. Poor ones cost time and never change the answer.
    """

    def __init__(self, search, budget):
        self.room, self.budget = search.room, max(0, budget)
        self.open = {("credit", b): n for b, n in search.room.items()} | {("lane", *k): n for k, n in search.lanes.items()}
        self.open |= {("slot", m): n for m, n in search.slots.items()}
        self.open = {k: max(0, n) for k, n in self.open.items()}
        cash = {("cash",): self.budget}
        shift, self.loads = search.shift, []
        for _, load, source, options, _ in search.tasks:
            timber = max(0, (load.quantity * shift.rates.get(source, 0) - 1) // 1000 - shift.unused[source[0]])
            self.loads.append([((gross - direct - timber) * TOLL,
                                {("slot", mill): 1, ("lane", mill, load.product): 1,
                                 ("credit", shift.buyer[mill]): gross, ("cash",): direct + timber})
                               for mill, gross, direct, _ in options])
        # A toll set early takes on what a later one may charge better. Credit is the lumpiest, so it goes before the
        # mills. Cash works best first in some shifts and last in others.
        orders = self.open | cash, cash | self.open
        self.open |= cash
        self.each = min(map(self.raise_tolls, orders), key=self.total)
        self.left = sum(toll * self.open[k] for k, toll in self.each.items())
        self.after = [0] * (len(self.loads) + 1)
        for i in reversed(range(len(self.loads))):
            self.after[i] = self.after[i + 1] + self.choose(self.loads[i], self.each)[0]
        self.tables = {b: self.whole_loads(b) for b in self.room if self.each["credit", b]}

    @staticmethod
    def choose(options, tolls):
        """A load's best value after tolls, and what that choice uses. Holding the load earns nothing."""
        best = 0, {}
        for value, uses in options:
            value -= sum(tolls[k] * n for k, n in uses.items())
            if value > best[0]:
                best = value, uses
        return best

    def total(self, tolls):
        return sum(tolls[k] * n for k, n in self.open.items()) + sum(self.choose(o, tolls)[0] for o in self.loads)

    def spends(self):
        """Cash for every load's best choice after tolls."""
        return sum(self.choose(o, self.each)[1].get(("cash",), 0) for o in self.loads)

    def raise_tolls(self, order):
        """Set each toll in turn just high enough that the loads still wanting that thing fit."""
        tolls = dict.fromkeys(self.open, 0)

        def fits(toll):
            used = 0
            for options in worth:
                best, amount = 0, 0
                for value, uses in options:
                    value -= toll * uses
                    if value > best:
                        best, amount = value, uses
                used += amount
            return used <= self.open[key]

        for _ in range(8):
            before = tolls.copy()
            for key in order:
                tolls[key] = 0
                # Each choice's value after the other tolls, and how much of this thing it uses.
                worth = [[(value - sum(tolls[k] * n for k, n in uses.items()), uses.get(key, 0)) for value, uses in options]
                         for options in self.loads]
                if fits(0):
                    continue
                low, high = 0, 1
                while not fits(high):
                    low, high = high, high * 8
                while high - low > max(1, high >> 6):
                    middle = (low + high) // 2
                    low, high = (low, middle) if fits(middle) else (middle, high)
                tolls[key] = high
            if tolls == before:
                break
        return tolls

    def whole_loads(self, buyer):
        """The most that loads from each one on can add within any amount of this buyer's credit.

        A toll lets part of a load use the last of the credit. Often only two or three loads fit, so that part is worth
        more than all the differences between plans. Each row holds amounts of credit, the most that whole loads can add
        with each over their next best use, and that next best use for all of them.
        """
        key = "credit", buyer
        tolls = self.each | {key: 0}
        rows = [([0], [0], 0)]
        for options in reversed(self.loads):
            amounts, gains, base = rows[-1]
            other = self.choose([o for o in options if key not in o[1]], tolls)[0]
            points = list(zip(amounts, gains))
            for option in options:
                extra = self.choose([option], tolls)[0] - other
                if key in option[1] and extra > 0:
                    points += [(a + option[1][key], g + extra) for a, g in zip(amounts, gains)
                               if a + option[1][key] <= self.open[key]]
            points.sort(key=lambda p: (p[0], -p[1]))
            amounts, gains = [], []
            for amount, gain in points:
                if not gains or gain > gains[-1]:
                    amounts.append(amount)
                    gains.append(gain)
            while len(amounts) > ROWS:
                # Join pairs. The smaller amount with the larger gain can only raise the bound.
                amounts, gains = amounts[::2], gains[1::2] + gains[-1:] * (len(gains) % 2)
            rows.append((amounts, gains, base + other))
        return rows[::-1]

    def paid(self, mill, grade, buyer, gross, cost):
        each = self.each
        return each["slot", mill] + each["lane", mill, grade] + each["credit", buyer] * gross + each["cash",] * cost

    def at_most(self, i):
        """The most that loads from the i-th on can earn within the budget and what is open now, in parts of a cent."""
        most = self.after[i] + self.left
        for buyer, rows in self.tables.items():
            amounts, gains, base = rows[i]
            room = self.room[buyer]
            most = min(most, base + gains[bisect_right(amounts, room) - 1] + self.left - self.each["credit", buyer] * room)
        return most


class Search:
    """Branch over whole-load choices, bounding with ticket values after tolls on whatever is scarce."""

    def __init__(self, shift, budget, keep=False):
        market = shift.market
        self.shift, self.budget = shift, budget
        self.room = shift.room.copy()
        self.slots = {m: v.slots for m, v in market.mills.items()}
        self.lanes = {(m, g): n for m, v in market.mills.items() for g, n in v.limits.items()}
        self.qty, self.unused = shift.quantities.copy(), shift.unused.copy()
        self.routes = {}
        self.changes_left = shift.max_changes
        if self.changes_left is not None and self.changes_left >= len(market.loads):
            self.changes_left = None
        self.nodes = 0
        self.best = None
        self.tasks = []
        for key, load in market.loads.items():
            options = []
            for mill in market.mills:
                price = market.prices.get((load, mill))
                if price is None or (keep and mill != load.current):
                    continue
                gross, net = price["gross_cents"], price["before_fixed_cents"]
                options.append((mill, gross, gross - net, int(bool(load.current) and mill != load.current)))
            options.sort(key=lambda o: (o[2] - o[1], o[3], o[0]))
            tract = shift.origins[key]
            source = tract, load.product
            # Even after rounding both endpoints the extension changes by
            # at least ceil(quantity * rate / 1000) - 1 cents. Give every
            # remaining load the entire unused floor for an optimistic bound.
            minimum = max(0, (load.quantity * shift.rates.get(source, 0) - 1) // 1000 - shift.unused[tract])
            upper = max([0] + [gross - cost - minimum for _, gross, cost, _ in options])
            self.tasks.append((key, load, source, options, upper))
        self.tasks.sort(key=lambda t: (not t[1].locked, -t[4], t[2], t[1].quantity, t[1].current, t[0]))
        self.bound = [0] * (len(self.tasks) + 1)
        for i in reversed(range(len(self.tasks))):
            self.bound[i] = self.bound[i + 1] + self.tasks[i][4]
        self.tolls = None

    def budgets(self):
        """Smaller budgets that need tolls of their own."""
        return []

    def hopeless(self, i, cost, net):
        return self.dominated(cost, net + min(self.bound[i], self.tolls[0].at_most(i) // TOLL))

    def dominated(self, cost, upper):
        return self.best is not None and self.best[0][0] > upper

    def record(self, score):
        if self.best is None or score > self.best[0]:
            self.best = score, self.routes.copy()

    def visit(self, i, cost, net, moves, first=0):
        self.nodes += 1
        if self.nodes > MAX_NODES:
            raise ValueError(f"next-load search exceeded {MAX_NODES} nodes, no optimum established")
        if self.tolls is None:
            self.tolls = [Tolls(self, self.budget)]
            self.tolls += [Tolls(self, budget) for budget in self.budgets()]
        if self.hopeless(i, cost, net):
            return
        if i == len(self.tasks):
            self.record((net, -cost, -moves, -len(self.routes)))
            return

        key, load, source, options, _ = self.tasks[i]
        tract, grade = source
        rate = self.shift.rates.get(source, 0)
        before, unused = self.qty.get(source, 0), self.unused[tract]
        after = before + load.quantity
        delta = extension(after, rate) - extension(before, rate)
        purchase = max(0, delta - unused)
        # With a revision cap, identical loads with different instructions
        # are no longer interchangeable. Otherwise order destinations, hold last.
        repeated = i + 1 < len(self.tasks) and self.tasks[i + 1][1:3] == (load, source)
        limit = self.changes_left
        original = self.shift.issued_routes.get(key) if limit is not None else None
        if repeated and limit is not None and self.shift.issued_routes.get(self.tasks[i + 1][0]) != original:
            repeated = False
        for index in range(first, len(options)):
            mill, gross, direct, move = options[index]
            if limit == 0 and original != mill:
                continue
            buyer = self.shift.buyer[mill]
            if not self.slots[mill] or not self.lanes[mill, grade] or gross > self.room[buyer]:
                continue
            setup = self.shift.setup[mill] if self.slots[mill] == self.shift.market.mills[mill].slots else 0
            extra = direct + setup + purchase
            if cost + extra > self.budget:
                continue
            self.slots[mill] -= 1
            self.lanes[mill, grade] -= 1
            self.room[buyer] -= gross
            self.routes[key] = mill
            self.qty[source], self.unused[tract] = after, max(0, unused - delta)
            if limit is not None:
                self.changes_left = limit - (original != mill)
            paid = [tolls.paid(mill, grade, buyer, gross, extra) for tolls in self.tolls]
            for tolls, toll in zip(self.tolls, paid):
                tolls.left -= toll
            self.visit(i + 1, cost + extra, net + gross - extra, moves + move, index if repeated else 0)
            for tolls, toll in zip(self.tolls, paid):
                tolls.left += toll
            self.changes_left = limit
            self.qty[source], self.unused[tract] = before, unused
            del self.routes[key]
            self.room[buyer] += gross
            self.lanes[mill, grade] += 1
            self.slots[mill] += 1
        if not load.locked and (limit != 0 or original is None):
            if limit is not None:
                self.changes_left = limit - (original is not None)
            self.visit(i + 1, cost, net, moves, len(options) if repeated else 0)
            self.changes_left = limit

    def solve(self):
        self.visit(0, 0, 0, 0)
        return self.reprice(*self.best) if self.best else None

    def reprice(self, score, routes):
        plan = self.shift.price(routes)
        if plan["violations"] or score[:2] != (plan["net_cents"], -plan["cost_cents"]):
            raise ValueError("next-load plan failed repricing")
        return plan


class Funding(Search):
    """Keep the cheapest plan for each strict improvement in contribution."""

    def __init__(self, shift, budget=MAX_PRICE):
        super().__init__(shift, max(MAX_PRICE, budget))
        self.costs = []
        self.points = []

    def threshold(self, cost):
        return cost

    def dominated(self, cost, upper):
        # Direct costs, setup and additional stumpage are nonnegative.
        # Only a plan affordable *already* can dominate every continuation.
        i = bisect_right(self.costs, self.threshold(cost)) - 1
        return i >= 0 and self.points[i][0][:2] > (upper, -cost)

    def budgets(self):
        most = self.tolls[0].spends()
        return [most * part // 8 for part in (1, 2, 4, 6)]

    def hopeless(self, i, cost, net):
        """Whether every plan from here loses to one that costs no more, however much it goes on to spend."""
        most = net + min(self.bound[i], self.tolls[0].at_most(i) // TOLL)
        if self.dominated(cost, most):
            return True
        at = bisect_right(self.costs, cost) - 1
        if at < 0 or len(self.tolls) == 1:
            return False
        # Tolls set for one budget bound every other one too. A cent more to spend adds no more than the toll on a cent.
        lines = [(tolls.at_most(i) - tolls.each["cash",] * tolls.budget, tolls.each["cash",]) for tolls in self.tolls[1:]]
        for (score, _), limit in zip(self.points[at:], self.costs[at + 1:]):
            if score[0] <= min(most, net + min(a + toll * (limit - 1) for a, toll in lines) // TOLL):
                return False
        return self.points[-1][0][0] > most

    def record(self, score):
        net, cost = score[0], self.threshold(-score[1])
        i = bisect_left(self.costs, cost)
        if i and self.points[i - 1][0][0] >= net:
            return
        if i < len(self.costs) and self.costs[i] == cost and self.points[i][0] >= score:
            return
        # Both cost and net increase strictly. Replace equal-cost ties and
        # displace all dearer plans returning no more than this one.
        end = i
        while end < len(self.points) and self.points[end][0][0] <= net:
            end += 1
        self.costs[i:end] = [cost]
        self.points[i:end] = [(score, self.routes.copy())]

    def compare(self, report):
        self.visit(0, 0, 0, 0)
        best, budget = report["best"], report["budget_cents"]
        steps = []
        for score, routes in self.points:
            plan = self.reprice(score, routes)
            cost, net = plan["cost_cents"], plan["net_cents"]
            gain = net - best["net_cents"] if best else None
            improves = gain is not None and gain > 0
            steps.append(dict(cost_cents=cost, net_cents=net, projected_job_cents=plan["projected_job_cents"],
                              routes=routes, additional_cash_cents=max(0, cost - budget), gain_cents=gain,
                              max_fee_cents=gain - 1 if improves else None, tie_fee_cents=gain if improves else None))
        i = bisect_right(self.costs, budget)
        if bool(i) != bool(best) or (i and steps[i - 1]["routes"] != best["routes"]):
            raise ValueError("funding steps disagree with current budget")
        later = steps[i:] if best else []
        efficient = max(later, key=lambda s: Fraction(s["gain_cents"], s["additional_cash_cents"]), default=None)
        return dict(steps=steps, minimum=steps[0] if steps else None, peak=steps[-1] if steps else None,
                    break_even=next((s for s in steps if s["projected_job_cents"] >= 0), None),
                    next=later[0] if later else None, best_per_dollar=efficient)


class CollectionSteps(Funding):
    """Minimum new receipts for each improvement, including buyer-specific credit gaps."""

    def __init__(self, shift, cash, caps=None):
        super().__init__(shift)
        self.cash = cash
        accounts = shift.book["buyers"]
        self.eligible = {b: a["follow_up_cents"] for b, a in accounts.items()}
        self.caps = dict(caps or {})
        self.available = self.eligible.copy()
        for buyer, limit in self.caps.items():
            if buyer not in accounts:
                raise ValueError(f"unknown buyer for --collection-cap: {buyer}")
            if type(limit) is not int or limit < 0:
                raise ValueError(f"invalid collection cap for {buyer}")
            self.available[buyer] = min(limit, self.eligible[buyer])
        # Headroom clips at zero. A buyer over its limit must first cover
        # that excess before another cent of gross can go to any of its mills.
        self.credit = shift.credit
        self.ceiling = {b: max(0, room + self.available[b]) for b, room in self.credit.items()}
        self.room = self.ceiling.copy()
        self.budget = cash + sum(self.available.values())
        self.queue = sorted((r for r in shift.book["queue"] if r["follow_up_cents"]),
                            key=lambda r: (r["due"], r["invoice"], r["part"]))

    def collection_terms(self):
        terms = dict(eligible_by_buyer_cents=self.eligible,
                     unapplied_by_buyer_cents={b: a["unapplied_cents"] for b, a in self.shift.book["buyers"].items()})
        if self.caps:
            terms.update(collection_caps_cents=self.caps, available_by_buyer_cents=self.available)
        return terms

    def credit_gap(self):
        return sum(max(0, cap - self.room[b] - self.credit[b])
                   for b, cap in self.ceiling.items() if self.room[b] < cap)

    def budgets(self):
        return []  # these steps count receipts, so what a plan can still spend says nothing about them

    def threshold(self, cost):
        # Both lower bounds are monotone as trucks are added. Each required
        # buyer payment also funds the shift, so only the larger bound binds.
        return max(self.credit_gap(), cost - self.cash)

    def allocate(self, amount, needed):
        # Reserve each buyer's minimum first. Allocate the rest to the oldest
        # eligible parts across the sale, using only their unreserved cents.
        left = amount - sum(needed.values())
        if left < 0:
            raise ValueError("collection below required buyer payments")
        spare = {b: limit - needed[b] for b, limit in self.available.items()}
        if min(spare.values(), default=0) < 0:
            raise ValueError("required buyer payments exceed available collections")
        targets = []
        for row in self.queue:
            buyer = row["buyer"]
            required = min(row["follow_up_cents"], needed[buyer])
            needed[buyer] -= required
            extra = min(row["follow_up_cents"] - required, spare[buyer], left)
            spare[buyer] -= extra
            left -= extra
            if required + extra:
                targets.append(dict(buyer=buyer, bid=row["bid"], invoice=row["invoice"], part=row["part"],
                                    due=row["due"], eligible_cents=row["follow_up_cents"],
                                    target_cents=required + extra))
        if left or any(needed.values()):
            raise ValueError("insufficient eligible invoice parts")
        return targets

    def apply_collection(self, amount, score, routes):
        """Rebuild credit needs from tickets, then reprice with exactly those payments."""
        plan = self.shift.price(routes, room=self.ceiling)
        gross = plan["gross_by_buyer_cents"]
        needed = {b: max(0, gross[b] - room) if gross[b] else 0 for b, room in self.credit.items()}
        targets = self.allocate(amount, needed.copy())
        paid = Counter()
        for t in targets:
            paid[t["buyer"]] += t["target_cents"]
        room = {b: max(0, c + paid[b]) for b, c in self.credit.items()}
        check = self.shift.price(routes, room=room)
        if (sum(paid.values()) != amount or any(paid[b] > cap for b, cap in self.available.items())
                or check["violations"]
                or score[:2] != (check["net_cents"], -check["cost_cents"])):
            raise ValueError("conditional shift failed repricing")
        return check, needed, targets

    def compare(self, report):
        # Holding every truck still costs zero. That can exceed the
        # remaining cash even after every eligible payment has cleared.
        if self.budget >= 0:
            self.visit(0, 0, 0, 0)
        best = report["best"]
        steps = []
        for amount, (score, routes) in zip(self.costs, self.points, strict=True):
            check, needed, targets = self.apply_collection(amount, score, routes)
            gap = max(0, check["cost_cents"] - self.cash)
            if amount != max(gap, sum(needed.values())):
                raise ValueError("collection threshold disagrees with ticket totals")
            if not amount:
                if check != best:
                    raise ValueError("zero collection changed the current shift")
                continue
            steps.append(dict(collection_cents=amount, cash_gap_cents=gap, credit_gap_by_buyer_cents=needed,
                              targets=targets, routes=routes, cost_cents=check["cost_cents"],
                              net_cents=check["net_cents"], projected_job_cents=check["projected_job_cents"],
                              gain_cents=check["net_cents"] - best["net_cents"] if best else None))
        if bool(best) != bool(self.costs and self.costs[0] == 0):
            raise ValueError("collection search disagrees with current feasibility")
        return dict(steps=steps, **self.collection_terms())


def current_cash(shift, cutoff, budget):
    loads = shift.market.loads
    required = shift.commitments()
    violations = list(required["violations"])
    if budget < 0:
        violations.append(f"prior reserves and cash floor short {dollars(-budget)}")
    if required["cost_cents"] > max(0, budget):
        violations.append(f"locked work short {dollars(required['cost_cents'] - max(0, budget))} cash")
    report = dict(sale=shift.market.sale, as_of=cutoff.isoformat(), budget_cents=budget, locked=required["routes"],
                  job_before_cents=shift.earnings, prior_exceptions=shift.exceptions,
                  credit_room_cents=shift.room, violations=violations, best=None,
                  keep_destinations=None, rerouting_gain_cents=None)
    if not violations:
        best = Search(shift, budget).solve()
        report["best"] = best
        if best is None:
            violations.append("no affordable plan within the dispatch change limit")
        elif all(v.current for v in loads.values()):
            keep = Search(shift, budget, keep=True).solve()
            if keep is not None:
                report.update(keep_destinations=keep, rerouting_gain_cents=best["net_cents"] - keep["net_cents"])
    return report


def change_goal(shift, current, target, solve):
    """Find both thresholds with the existing optimizer and the same reserved cash and credit."""
    count = len(shift.market.loads)
    actual = count if shift.max_changes is None else min(count, shift.max_changes)
    cache = {}

    def at(limit):
        if limit in cache:
            return cache[limit]
        if limit == actual:
            result = current
        else:
            trial = copy(shift)
            trial.max_changes = limit
            result = solve(trial)
        plan = result["best"]
        point = cache[limit] = dict(max_changes=limit, feasible=plan is not None)
        if plan is not None:
            changes = changed_instructions(shift.issued_routes, plan["routes"])
            if len(changes) > limit:
                raise ValueError("crew comparison exceeded the instruction limit")
            net = contribution(result)
            point.update(routes=plan["routes"], changes=changes, cost_cents=plan["cost_cents"],
                         decision_net_cents=net, projected_job_cents=shift.projected + net)
            if "selected" in result:
                name = result["selected"]
                offer = result["offers"][name]
                point.update(facility=name, draw_cents=offer["draw_cents"], fee_cents=offer["fee_cents"],
                             scheduled_interest_cents=offer["interest_cents"], scheduled_net_cents=offer["net_cents"])
                for field in ("cash_by", "payouts"):
                    if field in offer:
                        point[field] = offer[field]
        return point

    def reaches(point, goal):
        return point["feasible"] and (goal is None or point["decision_net_cents"] >= goal)

    def first(goal, low):
        # Increasing a cap only admits more routes. An unchanged feasible
        # route keeps its receipts, financing terms and protected earnings.
        if not reaches(at(count), goal):
            return None, None
        high = count
        while low < high:
            mid = (low + high) // 2
            if reaches(at(mid), goal):
                high = mid
            else:
                low = mid + 1
        winner = at(low)
        previous = at(low - 1) if low else None
        if len(winner["changes"]) != low or (previous and reaches(previous, goal)):
            raise ValueError("minimum crew changes failed replay")
        return winner, previous

    feasible, before = first(None, 0)
    minimum, previous = first(target, feasible["max_changes"] if feasible else 0)
    return dict(target_cents=target, first_feasible=feasible, before_first=before,
                minimum=minimum, one_fewer=previous, unrestricted=at(count))


def display_change_goal(goal):
    target = dollars(goal["target_cents"])
    print(f"Crew comparison only  |  current funds  |  shift target {target}")
    first = goal["first_feasible"]
    if not first:
        print("  No change limit allows a funded shift.")
        return
    print(f"  Fewest changes for a funded shift {first['max_changes']}"
          f"  |  contribution {dollars(first['decision_net_cents'])}")
    best = goal["minimum"]
    if not best:
        print(f"  Target out of reach  |  best contribution {dollars(goal['unrestricted']['decision_net_cents'])}")
        return
    loan = f"  |  {best['facility']} draw {dollars(best['draw_cents'])}" if best.get("draw_cents") else ""
    print(f"  Fewest changes for {target}  |  {best['max_changes']}"
          f"  |  contribution {dollars(best['decision_net_cents'])}{loan}")
    prior = goal["one_fewer"]
    if prior:
        print("  One fewer change  |  " + (dollars(prior["decision_net_cents"]) if prior["feasible"] else "infeasible"))
    for row in best["changes"]:
        print(f"    {row['load']}  |  {row['previous_bid'] or 'hold'} to {row['bid'] or 'hold'}")


def next_loads(directory, cutoff, budget, *, funding=False, collections=False, collection_caps=None,
               job_cash=None, cash_floor=None, resume_from=None, max_changes=None, issued_from=(), cover_returns=None,
               changes_for=None):
    if collection_caps and not collections:
        raise ValueError("collection limits require collection steps")
    shift, progress = prepare_shift(directory, cutoff, resume_from, max_changes, issued_from, job_cash)
    budget, funds = shift.spending(budget, job_cash, cash_floor)
    report = plan_with_cover(shift, budget, funds, cover_returns, lambda amount: current_cash(shift, cutoff, amount))
    budget = report["budget_cents"]
    if funding:
        report["funding"] = Funding(shift, budget).compare(report)
    if collections:
        report["collection_steps"] = CollectionSteps(shift, budget, collection_caps).compare(report)
    if changes_for is not None:
        report["change_goal"] = change_goal(shift, report, changes_for, lambda trial: current_cash(trial, cutoff, budget))
    return with_progress(report, progress)


def display_caps(options):
    for buyer, limit in sorted(options.get("collection_caps_cents", {}).items()):
        available = options["available_by_buyer_cents"][buyer]
        print(f"  {buyer}  |  collection cap {dollars(limit)}  |  can count up to {dollars(available)}")


def display_collections(report):
    options = report["collection_steps"]
    print("If additional receipts clear and can fund new work")
    for buyer, due in options["eligible_by_buyer_cents"].items():
        unapplied = options["unapplied_by_buyer_cents"][buyer]
        print(f"  {buyer}  |  eligible {dollars(due)}  |  check unapplied cash {dollars(unapplied)}")
    display_caps(options)
    steps = options["steps"]
    if not steps:
        if "collection_caps_cents" in options:
            print("No improvement within those limits." if report["best"] else
                  "Collections within those limits cannot cover commitments.")
        else:
            print("No improvement from eligible collections." if report["best"] else
                  "Even full collection cannot cover commitments.")
    for step in (steps if len(steps) <= 2 else [steps[0], steps[-1]]):
        gain = step["gain_cents"]
        change = f"gain {dollars(gain)}" if gain is not None else "covers commitments"
        print(f"  If {dollars(step['collection_cents'])} clears  |  {change}"
              f"  |  shift contribution {dollars(step['net_cents'])}")
        print(f"    Cost {dollars(step['cost_cents'])}  |  extra cash {dollars(step['cash_gap_cents'])}"
              f"  |  buyer credit gap {dollars(sum(step['credit_gap_by_buyer_cents'].values()))}")
        for t in step["targets"]:
            print(f"    {t['buyer']}  |  {t['invoice']} {t['part']}  |  {dollars(t['target_cents'])}")
        routes = ", ".join(f"{k} to {v}" for k, v in sorted(step["routes"].items()))
        print("    Ship " + routes if routes else "    Hold all loads")
    print("Check unapplied cash first. Rerun with cleared receipts before dispatch.")
    if "job_cash" in report:
        print("Update receipts and applications. Keep the opening job cash unchanged.")


def display_funding(report):
    funding = report["funding"]
    print("Funding alternatives  |  assume full collection, before any financing charge")
    if not funding["steps"]:
        print("No permitted cash budget can cover the commitments under these limits.")
        return
    first = funding["minimum"]
    print(f"Minimum feasible spend {dollars(first['cost_cents'])}"
          f"  |  additional cash needed {dollars(first['additional_cash_cents'])}")
    recovery = funding["break_even"]
    if recovery:
        print(f"Job breaks even or better at {dollars(recovery['cost_cents'])}"
              f"  |  projected contribution {dollars(recovery['projected_job_cents'])}")
    else:
        print("Even the best feasible plan leaves a job loss.")
    if not report["best"]:
        print("No feasible plan at today's budget for a fee comparison.")
    elif not funding["next"]:
        print("More cash would not improve contribution.")
    labels = {}
    for label, key in (("Next improvement", "next"), ("Best gain per extra dollar", "best_per_dollar"),
                       ("Peak", "peak")):
        if funding[key]:
            labels.setdefault(funding[key]["cost_cents"], []).append(label)
    for step in funding["steps"]:
        if step["cost_cents"] not in labels:
            continue
        label = " / ".join(labels[step["cost_cents"]])
        print(f"{label}  |  spend {dollars(step['cost_cents'])}  |  extra cash {dollars(step['additional_cash_cents'])}"
              f"  |  incremental contribution {dollars(step['net_cents'])}")
        if step["max_fee_cents"] is not None:
            print(f"  Gain over current plan {dollars(step['gain_cents'])}"
                  f"  |  maximum fee after collection {dollars(step['max_fee_cents'])}"
                  f"  |  tie at {dollars(step['tie_fee_cents'])}")


def cash_columns(report):
    if "job_cash" not in report:
        return {}
    detail = report["job_cash"]
    return dict(job_cash_usd=decimal_text(detail["opening_cents"], 2),
                cash_floor_usd=decimal_text(detail["floor_cents"], 2))


def decision_columns(report):
    columns = {}
    notices = report.get("progress", {}).get("intake_changes")
    if notices:
        refs = {n["bid"]: n["reference"] for n in notices}
        columns["intake_references_json"] = json.dumps(refs, sort_keys=True, separators=(",", ":"))
    if "invoice_revisions" in report:
        refs = {r["invoice"]: r["reference"] for r in report["invoice_revisions"]}
        columns["invoice_references_json"] = json.dumps(refs, sort_keys=True, separators=(",", ":"))
    if "return_cover" in report:
        cover = report["return_cover"]
        columns.update(covered_receipts_json=json.dumps(sorted(cover["cases"]), separators=(",", ":")),
                       return_reserve_usd=decimal_text(cover["cash_reserve_cents"], 2))
    return columns


def export_steps(report):
    steps = report["funding"]["steps"]
    if not steps:
        print("No feasible spending level under these limits.", file=sys.stderr)
        return 1
    fields = ("cost", "additional_cash", "net", "projected_job", "gain", "max_fee", "tie_fee")
    writer = csv.writer(sys.stdout, lineterminator="\n")
    cash = {**cash_columns(report), **decision_columns(report)}
    writer.writerow(["sale", "as_of", "budget_usd", "within_budget", *(k + "_usd" for k in fields), "routes_json", *cash])
    for row in steps:
        amounts = [row[k + "_cents"] for k in fields]
        writer.writerow([report["sale"], report["as_of"], decimal_text(report["budget_cents"], 2),
                         int(not row["additional_cash_cents"]),
                         *(decimal_text(v, 2) if v is not None else "" for v in amounts),
                         json.dumps(row["routes"], sort_keys=True, separators=(",", ":")), *cash.values()])
    return int(report["best"] is None)


def display_context(report):
    display_revisions(report)
    if "progress" in report:
        display_progress(report["progress"])
    if "job_cash" in report:
        detail = report["job_cash"]
        print(f"Opening job cash {dollars(detail['opening_cents'])}  |  usable receipts {dollars(detail['usable_cents'])}"
              f"  |  cleared but excluded {dollars(detail['excluded_cleared_cents'])}")
        print(f"Work reserve {dollars(detail['work_reserve_cents'])}"
              f"  |  purchase reserve {dollars(detail['purchase_reserve_cents'])}"
              f"  |  protected cash {dollars(detail['floor_cents'])}")
    if "return_cover" in report:
        cover = report["return_cover"]
        print(f"Protect against one return  |  before reserve {dollars(cover['budget_before_cents'])}"
              f"  |  reserve {dollars(cover['cash_reserve_cents'])}")
        for name, case in cover["cases"].items():
            gaps = ""
            if case.get("opening_gap_cents"):
                gaps += f"  |  original opening short {dollars(case['opening_gap_cents'])}"
            if case.get("credit_gap_cents"):
                gaps += f"  |  original credit short {dollars(case['credit_gap_cents'])}"
            if case["prior_over_limit_cents"]:
                gaps += f"  |  prior exposure over limit by {dollars(case['prior_over_limit_cents'])}"
            print(f"  {name}  |  {case['buyer']}  |  cash loss {dollars(case['cash_loss_cents'])}"
                  f"  |  exposure rises {dollars(case['exposure_increase_cents'])}{gaps}")
        if cover["unprotected"]:
            trade = ""
            if "contribution_cost_cents" in cover:
                trade = f"  |  contribution given up {dollars(cover['contribution_cost_cents'])}"
            print(f"Unprotected contribution {dollars(cover['unprotected']['contribution_cents'])}{trade}")


def display_next(report):
    print(f"Sim next loads  |  {report['sale']} after {report['as_of']}  |  budget {dollars(report['budget_cents'])}")
    display_context(report)
    print(f"Job contribution so far {dollars(report['job_before_cents'])}"
          f"  |  prior exceptions to review {report['prior_exceptions']}")
    best = report["best"]
    if best is None:
        print("No feasible shift  |  " + ", ".join(report["violations"]))
        return
    if report["keep_destinations"]:
        current = report["keep_destinations"]
        print(f"Best subset keeping proposed destinations {dollars(current['net_cents'])}"
              f"  |  rerouting gain {dollars(report['rerouting_gain_cents'])}")
    print(f"Ship {len(best['routes'])} of {len(best['lines'])}  |  added cost {dollars(best['cost_cents'])}"
          f"  |  new gross {dollars(best['gross_cents'])}  |  additional timber {dollars(best['purchase_cents'])}")
    print(f"Incremental contribution {dollars(best['net_cents'])}"
          f"  |  projected job contribution {dollars(best['projected_job_cents'])}")
    display_routes(report)


def display_routes(report):
    best = report["best"]
    for line in best["lines"]:
        action = f"to {line['bid']}" if line["bid"] else "hold"
        print(f"  {line['load']}  {line['tract']}  {line['product']}  |  {action}")
    for buyer, room in report["credit_room_cents"].items():
        used = best["gross_by_buyer_cents"][buyer]
        print(f"  {buyer}  |  new gross {dollars(used)}  |  credit left {dollars(room - used)}")
    if "job_cash" in report:
        print("Earlier costs reserved. Contribution assumes full collection on new loads.")
    else:
        print("Future work only. Assumes full collection and separate funding for earlier obligations.")


def export_next(report, *, changes_only=False):
    plan = report["best"]
    if plan is None:
        if report["budget_cents"] < 0 and "return_cover" in report:
            print("Return reserve would leave a shortfall. No dispatch exported.", file=sys.stderr)
        elif report["budget_cents"] < 0:
            print("Prior reserves and cash floor are not covered. No dispatch exported.", file=sys.stderr)
        elif "max_changes" in report.get("progress", {}):
            print("No shift within the change limit meets all requirements. No dispatch exported.", file=sys.stderr)
        elif "cash_by" in report or "payouts" in report:
            print("No shift meets all cash and repayment requirements. No dispatch exported.", file=sys.stderr)
        else:
            print("Committed loads cannot ship within limits. No dispatch exported.", file=sys.stderr)
        return 1
    writer = csv.writer(sys.stdout, lineterminator="\n")
    financed = "selected" in report
    fields = [("before_finance" if financed and k == "net" else k) + "_usd" for k in MONEY]
    extra = [report["selected"], int(report["cover_late"])] if financed else []
    if "job_cash" in report:
        cash = cash_columns(report)
        fields.extend([*cash, "budget_usd"])
        extra = [*cash.values(), decimal_text(report["budget_cents"], 2), *extra]
    if financed:
        fields.extend(["facility", "cover_late"])
        if "buyer_delay_days" in report:
            fields.append("buyer_delay_days")
            extra.append(report["buyer_delay_days"])
        if "cash_by" in report:
            point = report["offers"][report["selected"]]["cash_by"]
            fields.extend(["cash_day", "required_cash_usd", "minimum_cash_usd"])
            extra.extend([point["day"], decimal_text(point["required_cents"], 2),
                          decimal_text(point["minimum_cents"], 2)])
        for row in report["offers"][report["selected"]].get("payouts", ()):
            day = row["day"]
            fields.extend([f"day_{day}_payout_usd", f"day_{day}_minimum_remaining_usd"])
            extra.extend([decimal_text(row["amount_cents"], 2), decimal_text(row["minimum_remaining_cents"], 2)])
    context = decision_columns(report)
    fields.extend(context)
    extra.extend(context.values())
    rejected = {}
    for trip in report.get("progress", {}).get("rejections", ()):
        rejected.setdefault(trip["load"], []).append(trip["bid"])
    if rejected:
        fields.append("rejected_mills_json")
    if changes_only:
        progress = report["progress"]
        changes = {r["load"]: r for r in progress["changes"]}
        fields.extend(["original_as_of", "previous_bid", "change"])
        if "issued_as_of" in progress:
            fields.append("issued_as_of")
    writer.writerow([*IDENTITY, *fields])
    for r in plan["lines"]:
        revision = []
        if changes_only:
            if r["load"] not in changes:
                continue
            change = changes[r["load"]]
            revision = [progress["original_as_of"], change["previous_bid"], change["change"]]
            if "issued_as_of" in progress:
                revision.append(progress["issued_as_of"])
        exclusions = [json.dumps(rejected.get(r["load"], []), separators=(",", ":"))] if rejected else []
        writer.writerow([*dispatch_values(report["sale"], report["as_of"], r), *extra, *exclusions, *revision])
    return 0
