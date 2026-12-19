"""Optimize fully shipped batches against remaining gross buyer credit."""

from collections import Counter, defaultdict
from dataclasses import replace

from dispatch import Market, display_plan, read_dispatch
from receivables import balances, display_revisions
from sale import dollars, load_terms


MAX_SOLVES = 4096


class CreditSearch:
    def __init__(self, market, book):
        self.market = market
        self.owners = book["buyer_by_bid"]
        self.accounts = book["buyers"]
        if book["sale"] != market.sale or not market.mills.keys() <= self.owners.keys():
            raise ValueError("buyer coverage required for every participating mill in the sale")
        self.slots = {name: m.slots for name, m in market.mills.items()}
        self.options = {key: frozenset(b for b in market.bids if (load, b) in market.prices)
                        for key, load in market.loads.items()}
        self.costs = {b: sorted(market.prices[load, b]["gross_cents"] for load in market.loads.values()
                                if (load, b) in market.prices) for b in market.bids}
        self.solves = 0
        self.unlimited = self.relaxed({}, self.slots)

    def relaxed(self, excluded, slots):
        """The whole-load solver gives an upper bound before credit restrictions."""
        self.solves += 1
        if self.solves > MAX_SOLVES:
            raise ValueError(f"credit search exceeded {MAX_SOLVES} routing solves, no optimum established")
        if not excluded:
            return self.market.optimize(slots)
        m = self.market
        loads = m.loads.copy()
        for key, banned in excluded.items():
            loads[key] = replace(loads[key], excluded=banned)
        return Market(m.sale, m.units, m.bids, m.mills, loads).optimize(slots)

    def slot_bounds(self, caps):
        # Even if a mill had its buyer's entire credit, it could take at most
        # as many loads as the cheapest tickets that fit. The full buyer
        # constraint still applies across every mill in the resulting plan.
        slots = self.slots.copy()
        for bid, costs in self.costs.items():
            remaining = caps[self.owners[bid]]
            for count, cost in enumerate(costs[:slots[bid]]):
                remaining -= cost
                if remaining < 0:
                    slots[bid] = count
                    break
        return slots

    def charges(self, plan):
        totals = Counter()
        for bid, amounts in plan["by_mill"].items():
            totals[self.owners[bid]] += amounts["gross_cents"]
        return totals

    def needed(self, charges):
        # No new exposure requires no additional payment, even on an
        # already over-limit account. Do not forget the existing excess.
        return {k: max(0, cents + self.accounts[k]["exposure_cents"] - self.accounts[k]["limit_cents"])
                for k, cents in charges.items() if cents > 0}

    def prior(self):
        plan = self.market.current()
        if plan and plan["feasible"]:
            amounts = self.charges(plan)
            blocked = [f"{k} needs {dollars(n)} more credit"
                       for k, n in sorted(self.needed(amounts).items()) if n]
            if blocked:
                return dict(feasible=False, violations=blocked, net_cents=None)
            plan["gross_by_buyer_cents"] = amounts
        return plan

    def branches(self, plan, excluded, buyer, allowed):
        """Every improvement must change at least one route in an over-limit set.

        Branch on the first reduced count of interchangeable loads. Either a
        mill takes fewer from a group, or we can fix its current count in
        place and proceed to the next group without losing an optimum.
        """
        groups = defaultdict(set)
        for row in plan["lines"]:
            key, bid = row["load"], row["bid"]
            if self.owners[bid] == buyer and row["gross_cents"]:
                load = self.market.loads[key]
                groups[row["gross_cents"], load, excluded.get(key, frozenset()), bid].add(key)
        prefix = excluded.copy()
        for (gross, load, old, bid), keys in sorted(groups.items(), key=lambda pair: -pair[0][0]):
            allowed -= gross * len(keys)
            options = self.options[min(keys)]
            if len(options - old) > 1:
                child = prefix.copy()
                # Leave only k-1 identical trucks eligible for this mill. They
                # must also have identical restrictions from prior branches.
                last = max(keys)
                for key in self.market.groups[load]:
                    if (key == last or key not in keys) and prefix.get(key, frozenset()) == old:
                        child[key] = old | {bid}
                yield child
                for key in keys:
                    prefix[key] = options - {bid}
            if allowed < 0:
                return

    def fits(self, excluded, caps):
        """Reject impossible subproblems before building another flow network."""
        required = Counter()
        total = 0
        for key, load in self.market.loads.items():
            cheapest = {}
            for bid in self.options[key] - excluded.get(key, frozenset()):
                owner = self.owners[bid]
                gross = self.market.prices[load, bid]["gross_cents"]
                if self.slots[bid] and gross <= caps[owner]:
                    cheapest[owner] = min(gross, cheapest.get(owner, gross))
            if not cheapest:
                return False
            total += min(cheapest.values())
            if len(cheapest) == 1:
                owner, cost = next(iter(cheapest.items()))
                required[owner] += cost
                if required[owner] > caps[owner]:
                    return False
        return total <= sum(caps.values())

    def solve(self, buyer=None, collection=0):
        if not self.unlimited["feasible"]:
            return self.unlimited
        best, winner = None, None
        caps = {k: max(0, a["limit_cents"] - a["exposure_cents"] + (collection if k == buyer else 0))
                for k, a in self.accounts.items()}
        slots = self.slot_bounds(caps)
        pending = [{}]
        while pending:
            excluded = pending.pop()
            if not self.fits(excluded, caps):
                continue
            plan = self.unlimited if not excluded and slots == self.slots else self.relaxed(excluded, slots)
            if not plan["feasible"]:
                continue
            net = plan["net_cents"]
            moves = len(plan["changed_loads"])
            if best is not None and (net, 0, -moves) <= best:
                continue
            charges = self.charges(plan)
            need = self.needed(charges)
            gaps = {k: n - caps[k] for k, n in charges.items()}
            blocked = [k for k in gaps if gaps[k] > 0]
            if blocked:
                # Tighten one violated buyer at a time. Even after a payment,
                # no positive charge fits if the old balance exceeds the limit.
                key = max(blocked, key=lambda k: (gaps[k], k))
                cap = caps[key]
            else:
                amount = need.get(buyer, 0)
                score = (net, -amount, -moves)
                if best is None or score > best:
                    best = score
                    winner = dict(**plan, gross_by_buyer_cents=charges, collection_cents=amount)
                if amount == 0:
                    continue
                # Other plans at this same maximum profit may need less cash.
                # A tie with equal payment cannot improve this node's move count.
                key, cap = buyer, charges[buyer] - 1
            pending.extend(self.branches(plan, excluded, key, cap))
        if winner is None:
            return dict(feasible=False, net_cents=None, reason="buyer_credit")
        return winner


def collection_parts(queue, buyer, gap):
    """One way to cover the remaining gap after all pending due splits clear."""
    eligible = (r for r in queue if r["buyer"] == buyer and r["follow_up_cents"])
    parts = []
    for row in sorted(eligible, key=lambda r: (r["due"], r["invoice"], r["part"])):
        if not gap:
            break
        amount = min(gap, row["follow_up_cents"])
        parts.append(dict(invoice=row["invoice"], bid=row["bid"], part=row["part"],
                          due=row["due"], cents=amount))
        gap -= amount
    if gap:
        raise ValueError("collection exceeds eligible open invoice parts")
    return parts


def credit_dispatch(directory, cutoff, *, current_only=False, reconcile=False):
    terms = load_terms(directory)
    market = Market(*read_dispatch(directory, terms))
    book = balances(directory, cutoff, terms, reconcile=reconcile)
    search = CreditSearch(market, book)
    prior = search.prior()
    now = search.solve()
    gain = None
    if prior and prior["feasible"] and now["feasible"]:
        gain = now["net_cents"] - prior["net_cents"]

    contingencies = {}
    # Today's spreadsheet never needs a hypothetical search to complete.
    buyers = set() if current_only else {search.owners[k] for k in market.mills}
    at_ceiling = now["feasible"] and now["net_cents"] == search.unlimited["net_cents"]
    pending = defaultdict(Counter)
    # The same screened queue drives the payment bound and the pending
    # receipt IDs. An invoice under review cannot fund a conditional route.
    due_parts = {(row["invoice"], row["part"]) for row in book["queue"]}
    for key, receipt in book["receipts"].items():
        if receipt["status"] == "pending":
            for split in receipt["splits"]:
                if (split["invoice"], split["part"]) in due_parts:
                    pending[receipt["buyer"]][key] += split["cents"]
    for buyer in sorted(buyers):
        a = search.accounts[buyer]
        available = a["follow_up_cents"] + a["pending_due_cents"]
        if not available:
            continue
        alternative = now if at_ceiling else search.solve(buyer, available)
        change = None
        reroutes = []
        if now["feasible"] and alternative["feasible"]:
            change = alternative["net_cents"] - now["net_cents"]
            destinations = {r["load"]: r["bid"] for r in now["lines"]}
            reroutes = [dict(load=r["load"], from_bid=destinations[r["load"]], to_bid=r["bid"])
                        for r in alternative["lines"] if r["bid"] != destinations[r["load"]]]
        extra = None
        if alternative["feasible"]:
            extra = max(0, alternative["collection_cents"] - a["pending_due_cents"])
        contingencies[buyer] = dict(due_cents=available, pending_due_cents=a["pending_due_cents"],
                                    pending_receipts_cents=pending[buyer], beyond_pending_cents=extra,
                                    gain_cents=change, reroutes=reroutes, plan=alternative)
        if reconcile and alternative["feasible"]:
            case = contingencies[buyer]
            case["collection_parts"] = collection_parts(book["queue"], buyer, extra)
            if a["pending_due_cents"]:
                # If pending alone covers the minimum it attains the same
                # optimum. Otherwise search again with just that clearance.
                cleared = search.solve(buyer, a["pending_due_cents"]) if extra else alternative
                case["pending_only"] = cleared
                case["pending_gain_cents"] = (cleared["net_cents"] - now["net_cents"]
                                              if cleared["feasible"] and now["feasible"] else None)
                case["gain_after_pending_cents"] = (alternative["net_cents"] - cleared["net_cents"]
                                                    if cleared["feasible"] else None)
    result = dict(sale=market.sale, loads=len(market.loads), credit_as_of=book["as_of"],
                  buyer_by_bid=search.owners, buyers=search.accounts,
                  committed={k: v.current for k, v in market.loads.items() if v.locked},
                  intake={k: dict(slots=m.slots, product_slots=m.limits) for k, m in market.mills.items()},
                  current=prior, optimal=now, improvement_cents=gain, collections=contingencies,
                  net_before_credit_cents=search.unlimited["net_cents"])
    if reconcile:
        result["reconciliation"] = book["reconciliation"]
    if "invoice_revisions" in book:
        result["invoice_revisions"] = book["invoice_revisions"]
    return result


def display_credit_dispatch(report):
    print(f"Credit through {report['credit_as_of']}  |  only cleared and applied receipts count")
    display_revisions(report)
    if "reconciliation" in report:
        detail = report["reconciliation"]
        print(f"Reserve for missing and short tickets {dollars(detail['totals']['gross_gap_cents'])}"
              f"  |  invoices excluded from collection scenarios {', '.join(detail['review_invoices']) or 'none'}")
    display_plan(report)
    print("\nShared buyer exposure")
    for key, a in report["buyers"].items():
        row = f"  {key}"
        if "delivery_reserve_cents" in a:
            row += (f"  |  on books {dollars(a['book_exposure_cents'])}"
                    f"  |  ticket reserve {dollars(a['delivery_reserve_cents'])}")
        else:
            row += f"  |  already open {dollars(a['exposure_cents'])}"
        row += f"  |  limit {dollars(a['limit_cents'])}"
        if a["over_limit_cents"]:
            row += f"  |  over limit {dollars(a['over_limit_cents'])}"
        if report["optimal"]["feasible"]:
            new = report["optimal"]["gross_by_buyer_cents"].get(key, 0)
            row += f"  |  new gross {dollars(new)}  |  remaining {dollars(a['headroom_cents'] - new)}"
        print(row)
    print("\nIf due receipts clear before dispatch, one buyer at a time")
    for key, case in report["collections"].items():
        plan = case["plan"]
        print(f"  {key}  |  due {dollars(case['due_cents'])}  |  pending {dollars(case['pending_due_cents'])}")
        for receipt, amount in case["pending_receipts_cents"].items():
            print(f"    Check {receipt}  |  pending against due invoices {dollars(amount)}")
        unapplied = report["buyers"][key]["unapplied_cents"]
        if unapplied:
            print(f"    Check {dollars(unapplied)} in unapplied receipts before requesting payment")
        if "pending_only" in case:
            partial = case["pending_only"]
            if partial["feasible"]:
                print(f"    If only pending due amounts clear  |  net {dollars(partial['net_cents'])}")
                if case["pending_gain_cents"] is not None:
                    print(f"    Gain from pending alone {dollars(case['pending_gain_cents'])}")
            else:
                print("    Pending due amounts alone cannot release a complete plan")
        if not plan["feasible"]:
            print("    Still no complete plan")
        elif case["gain_cents"] == 0:
            print("    No increase in dispatch net")
        else:
            print(f"    Minimum to reach best net {dollars(plan['collection_cents'])}"
                  f"  |  conditional net {dollars(plan['net_cents'])}")
            if case["pending_due_cents"]:
                print(f"    Gap beyond pending amounts on due items {dollars(case['beyond_pending_cents'])}")
            if case.get("collection_parts"):
                print("    One way to cover the gap from issued bills, oldest due first")
                for part in case["collection_parts"]:
                    print(f"      {part['bid']}  {part['invoice']}  {part['part']}  due {part['due']}"
                          f"  |  {dollars(part['cents'])}")
                if case.get("gain_after_pending_cents") is not None:
                    print(f"    Extra net over pending alone {dollars(case['gain_after_pending_cents'])}")
            if case["gain_cents"] is not None:
                label = "Total gain over today's best plan" if "reconciliation" in report else "Additional dispatch net"
                print(f"    {label} {dollars(case['gain_cents'])}")
                for r in case["reroutes"]:
                    print(f"    {r['load']}  {r['from_bid']} -> {r['to_bid']}")
    print("Old payments release credit. Only new delivery margins count as earnings.")
