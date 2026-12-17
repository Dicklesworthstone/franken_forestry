"""Conditional early payments on first-cut timber invoices only. All values in cents."""
from collections import Counter

from buyer_balances import verify_items
from stand_cash_fa import require


def open_items(prior, when):
    def outstanding(item):
        day = item["scheduled_day"]
        return (day is None or day > when["day"]
                or (day == when["day"] and when["phase"] == "after_invoices"))

    items = [item for item in prior["timber_items"] if outstanding(item)]
    # Reconcile to the dated open-item statement for each debtor independently.
    for buyer in prior["buyers"]:
        state = buyer
        for event in buyer["collections"]:
            if when["phase"] == "after_collections" and event["day"] <= when["day"]:
                state = event
        require(sum(i["open_cents"] for i in items if i["debtor"] == buyer["debtor"])
                == state["new_cents"], "timber items differ from buyer balance")
    return sorted(items, key=lambda i: (i["scheduled_day"] is None, i["scheduled_day"],
                                        i["debtor"], i["mill"], i["invoice"]))


def minimum_funded(cut, outlets, bills, balances, items, spendable):
    """Minimum collection over complete assignments. Spendable excludes the floor.

    With one mill fixed the two remaining tonnages are x and left-x. Each
    invoice is affine in x. Buyer excesses are positive parts of affine
    functions and the owner's shortage is a maximum of dated affine gaps.
    Each component of the ranking is therefore convex. Comparing neighbors
    finds its integer minimum, breaking ties on each flat minimum in turn.
    """
    available = Counter()
    for item in items:
        available[item["debtor"]] += item["open_cents"]
    room = [b["room_cents"] for b in balances]
    owes = [available[b["debtor"]] for b in balances]
    owner = {m: i for i, b in enumerate(balances) for m in b["mills"]}
    names = sorted(outlets)
    require(1 <= len(names) <= 3, "unsupported mill count")
    bids = [(owner[m], *outlets[m]) for m in names]
    # Pad with empty outlets so one search covers every supported roster.
    bids = [(0, 0, 0, 0)] * (3-len(bids)) + bids
    deadlines = []
    cumulative = 0
    for day, bill in bills:
        if bill:
            cumulative += bill
            deadlines.append((cumulative-spendable, [i for i, (_, _, _, paid) in enumerate(bids)
                                                       if paid < day]))

    def rank(loads):
        invoices = [n * bid[2] for n, bid in zip(loads, bids)]
        billed = [0] * len(room)
        for (buyer, _, _, _), value in zip(bids, invoices):
            billed[buyer] += value
        # First minimize violations of each nontransferable ceiling. A zero
        # is mandatory. Then minimize the common amount needed before dispatch.
        credit = [max(0, value-limit) for value, limit in zip(billed, room)]
        excess = sum(max(0, gap-cap) for gap, cap in zip(credit, owes))
        cash = max(gap-sum(invoices[i] for i in earlier) for gap, earlier in deadlines)
        return excess, max(sum(credit), cash), sum(credit), loads

    a, b, c = (bid[1] for bid in bids)
    best = None
    for first in range(max(0, cut-b-c), min(a, cut)+1):
        left = cut-first
        lo, hi = max(0, left-c), min(left, b)
        while lo < hi:
            mid = (lo+hi)//2
            if rank((first, mid, left-mid)) <= rank((first, mid+1, left-mid-1)):
                hi = mid
            else:
                lo = mid+1
        candidate = rank((first, lo, left-lo))
        if best is None or candidate < best:
            best = candidate
    if best is None or best[0] or best[1] > sum(owes):
        return None
    return best[1], dict(zip(names, best[3][-len(names):], strict=True))


def allocate(items, credit, cash, past_gap):
    """Find a minimum payment for fixed loads. Each buyer must clear its own
    excess. Every such cent also counts toward the common operating reserve.
    Once those minimums are met, any remaining unpaid timber cent suffices.
    """
    available = Counter()
    for item in items:
        available[item["debtor"]] += item["open_cents"]
    missing = {b: need - available[b] for b, need in credit.items() if need > available[b]}
    credit_total = sum(credit.values())
    amount = max(credit_total, cash)
    short = max(0, cash - sum(available.values()))
    result = {"credit_cents": credit_total, "cash_cents": cash, "past_gap_cents": past_gap,
                  "missing_by_buyer_cents": missing, "missing_cash_cents": short,
                  "payment_cents": None, "payments": []}
    if past_gap or missing or short:
        return dict(result, status="past_cash_gap" if past_gap else "insufficient_invoices")

    # Reserve each mandatory amount before using spare capacity for cash.
    # Earlier scheduled items come first, undated ones last.
    mandatory = credit.copy()
    extra = amount - credit_total
    for item in items:
        name, value = item["debtor"], item["open_cents"]
        both = min(value, mandatory[name])
        mandatory[name] -= both
        more = min(value - both, extra)
        extra -= more
        paid = both + more
        if paid:
            result["payments"].append(dict(**item, payment_cents=paid, remaining_cents=value-paid))
    require(not any(mandatory.values()) and not extra, "uncovered early payment")
    return dict(result, status="conditional" if amount else "ready", payment_cents=amount)


def cover_plans(items, needs):
    """One payment for mutually exclusive fixed dispatches.

    Each debtor must cover its largest exposure, even if a different
    closure sets each maximum. The owner only pays for one dispatch.
    """
    credit = {b: max(row["credit_by_buyer_cents"][b] for row in needs)
              for b in needs[0]["credit_by_buyer_cents"]}
    cash = max(row["cash_cents"] for row in needs)
    return dict(allocate(items, credit, cash, 0), credit_by_buyer_cents=credit)


def split_floors(cut, outlets, bills, spendable, wins):
    """Minimum tonnes at each survivor. The other gets the remainder.

    Each dated cash constraint is affine in one load. Charge bills
    before same-day receipts and round the necessary tonnes upward.
    """
    floors = {}
    for closed in outlets:
        a, b = sorted(outlets.keys() - {closed})
        required = {a: max(0, cut-outlets[b][0]), b: max(0, cut-outlets[a][0])}
        for mill, n in wins.get(closed, {}).items():
            required[mill] = max(required[mill], n)
        gap = -spendable
        for day, bill in bills:
            gap += bill
            x, y = (outlets[m][1] if outlets[m][2] < day else 0 for m in (a, b))
            if gap > cut * max(x, y):
                return None
            if x != y:
                mill = a if x > y else b
                needed = -((cut * min(x, y) - gap) // abs(x-y))
                required[mill] = max(required[mill], needed)
        if sum(required.values()) > cut:
            return None
        floors[closed] = required
    return floors


def survivor_credit(cut, outlets, balances, items, floors=None):
    """Least credit relief allowing any two survivors to deliver a full cut.

    Given the permitted splits for each pair, order the individual affordable
    capacities. If the smallest is x, both others must support cut-x. It
    suffices to try x through floor(cut/2), including for odd cuts. Where
    two mills share a buyer, also require their cheapest combined invoice.
    """
    require(len(outlets) == 3, "expected three outlets")
    if floors is None:
        floors = split_floors(cut, outlets, [], 0, {})
        if floors is None:
            return None
    names = sorted(outlets)
    owner = {m: b["debtor"] for b in balances for m in b["mills"]}
    room = {b["debtor"]: b["room_cents"] for b in balances}
    available = Counter()
    for item in items:
        available[item["debtor"]] += item["open_cents"]
    base = dict.fromkeys(room, 0)
    for required in floors.values():
        a, b = required
        for m, n in required.items():
            buyer = owner[m]
            base[buyer] = max(base[buyer], n*outlets[m][1]-room[buyer])
        buyer = owner[a]
        if buyer == owner[b]:
            cheap, dear = sorted((a, b), key=lambda m: outlets[m][1])
            n = cut - required[dear]
            invoice = n * outlets[cheap][1] + (cut-n) * outlets[dear][1]
            base[buyer] = max(base[buyer], invoice-room[buyer])

    if any(base[b] > available[b] for b in base):
        return None
    cap = {}
    for m, (limit, rate, _) in outlets.items():
        b = owner[m]
        cap[m] = min(limit, (room[b]+available[b])//rate) if rate else limit

    def relief(smallest, x):
        need = base.copy()
        for m in names:
            buyer = owner[m]
            billed = (x if m == smallest else cut-x) * outlets[m][1]
            need[buyer] = max(need[buyer], billed-room[buyer])
        return need

    # Each buyer's need is the maximum of affine functions. Their sum
    # is convex, so neighboring values locate the first integer minimum.
    best = None
    for smallest in names:
        lo = max(0, cut - min(cap[m] for m in names if m != smallest))
        hi = min(cut//2, cap[smallest])
        if lo > hi:
            continue
        while lo < hi:
            mid = (lo+hi)//2
            if sum(relief(smallest, mid).values()) <= sum(relief(smallest, mid+1).values()):
                hi = mid
            else:
                lo = mid+1
        need = relief(smallest, lo)
        if best is None or sum(need.values()) < sum(best.values()):
            best = need
    return best


def minimum_cover(cut, outlets, bills, balances, items, spendable, wins, lower, upper):
    """Return the least payment satisfying all known bounds, or None."""
    def feasible(amount):
        floors = split_floors(cut, outlets, bills, spendable+amount, wins)
        if floors is None:
            return None
        need = survivor_credit(cut, outlets, balances, items, floors)
        return need if need is not None and sum(need.values()) <= amount else None

    upper = min(upper, sum(i["open_cents"] for i in items))
    if lower > upper:
        return None
    need = feasible(upper)
    if need is None:
        return None
    while lower < upper:
        mid = (lower+upper)//2
        trial = feasible(mid)
        if trial is None:
            lower = mid+1
        else:
            upper, need = mid, trial
    return upper, need


def apply(model, balances, items, proposal, target=None):
    """Check each first invoice, partial application and new delivery with FA.
    Keep the two sales in separate namespaces even on identical Sim inputs.
    """
    adjusted = []
    total = 0
    for buyer in balances:
        name = buyer["debtor"]
        opened = {i["invoice"]: i["open_cents"] for i in items if i["debtor"] == name}
        older = buyer["principal_cents"] - sum(opened.values())
        require(older >= 0, "timber invoices exceed principal")
        moves = [(0, "older", older), (0, "held", buyer["held_cents"])]
        moves.extend((0, "first_" + key, cents) for key, cents in opened.items())
        paid = 0
        for payment in proposal["payments"]:
            if payment["debtor"] == name:
                key, cents = payment["invoice"], payment["payment_cents"]
                require(opened[key] == payment["open_cents"] and 0 < cents <= opened[key],
                        "invalid invoice application")
                moves.append((1, "first_" + key, -cents))
                opened[key] -= cents
                require(opened[key] == payment["remaining_cents"], "payment remainder drift")
                paid += cents
        bills = [] if target is None else [s for s in target["comparison"]["sales"] if s["mill"] in buyer["mills"]]
        moves.extend((2, "next_" + s["invoice"], s["invoiced_cents"]) for s in bills)
        remaining = verify_items(model, buyer["limit_cents"], moves)
        room = buyer["room_cents"] + paid
        require(buyer["limit_cents"] - sum(remaining.values())
                == room - sum(s["invoiced_cents"] for s in bills) >= 0,
                "FA room after conditional second delivery")
        adjusted.append(dict(buyer, principal_cents=buyer["principal_cents"] - paid, room_cents=room))
        total += paid
    require(total == proposal["payment_cents"], "unreconciled early cash")
    return adjusted


def remaining_schedule(prior, early, through):
    """Compare the original and conditional first sale after the selected receipt.

    Only the portion still ahead of schedule increases the original buyer
    room. An undated item never catches up merely because time has passed.
    """
    when, offer = early["when"], early["offer"]
    start = when["day"]
    require(type(through) is int and start <= through <= 730, "settlement before payment or past day 730")
    items = open_items(prior, when)
    indexed = {i["invoice"]: i for i in items}
    require(len(indexed) == len(items), "duplicate outstanding invoice")
    prepaid = {}
    for p in offer["payments"]:
        key, amount = p["invoice"], p["payment_cents"]
        item = indexed.get(key)
        require(item and key not in prepaid and all(p[k] == v for k, v in item.items())
                and type(amount) is int and 0 < amount <= item["open_cents"]
                and p["remaining_cents"] == item["open_cents"] - amount,
                "invalid conditional invoice")
        prepaid[key] = amount
    paid = sum(prepaid.values())
    require(0 < paid == offer["payment_cents"], "incorrect payment total")
    first = start if when["phase"] == "after_invoices" else start + 1
    states = {b["debtor"]: b for b in prior["buyers"]}
    changes = {}
    for b in prior["buyers"]:
        for event in b["collections"]:
            if event["day"] < first:
                states[b["debtor"]] = event
            elif event["day"] <= through:
                changes.setdefault(event["day"], {})[b["debtor"]] = event

    room = offer["replay"]["room_by_buyer_cents"].copy()
    for name, state in states.items():
        extra = sum(prepaid.get(i["invoice"], 0) for i in items if i["debtor"] == name)
        require(room[name] == state["room_cents"] + extra, "incorrect opening buyer credit")
    ahead = paid
    outstanding = {k: i["open_cents"] - prepaid.get(k, 0) for k, i in indexed.items()}
    require(sum(outstanding.values()) + paid + early["collected_cents"] == prior["invoiced_cents"],
            "incorrect opening receivable")
    rows = []
    cent_days, previous = 0, start
    for day in sorted(changes):
        cent_days += (day - previous) * ahead
        previous = day
        due = [i for i in items if i["scheduled_day"] == day]
        amounts = {i["invoice"]: outstanding.pop(i["invoice"]) for i in due}
        for name, event in changes[day].items():
            owing = [i for i in due if i["debtor"] == name]
            require(sum(i["open_cents"] for i in owing) == event["new_paid_cents"],
                    "incorrect scheduled buyer collection")
            # Older principal and released holds free room, never timber cash.
            room[name] += (event["prior_paid_cents"] + event["released_cents"]
                           + sum(amounts[i["invoice"]] for i in owing))
            extra = sum(prepaid.get(k, 0) for k in outstanding if indexed[k]["debtor"] == name)
            require(room[name] == event["room_cents"] + extra, "buyer credit drift")
        scheduled = sum(i["open_cents"] for i in due)
        received = sum(amounts.values())
        ahead -= scheduled - received
        rows.append({"day": day, "original_receipt_cents": scheduled, "received_cents": received,
                     "by_invoice_cents": {k: v for k, v in amounts.items() if v},
                     "open_cents": sum(outstanding.values()), "cash_ahead_cents": ahead,
                     "room_by_buyer_cents": room.copy()})
    cent_days += (through - previous) * ahead
    require(all(indexed[k]["scheduled_day"] is None or indexed[k]["scheduled_day"] > through
                for k in outstanding), "missing scheduled collection")
    return {"through_day": through, "events": rows, "cash_ahead_cents": ahead,
            "cash_ahead_cent_days": cent_days, "room_by_buyer_cents": room,
            "open_cents": sum(outstanding.values()),
            "open_by_invoice_cents": {k: v for k, v in outstanding.items() if v}}


def verify_schedule(model, prior, early, schedule):
    """Replay each buyer from issue through the requested date in fa-reference."""
    when = early["when"]
    for b in prior["buyers"]:
        name = b["debtor"]
        items = {i["invoice"]: i["open_cents"] for i in prior["timber_items"] if i["debtor"] == name}
        moves = [(0, "prior", b["prior_cents"]), (0, "held", b["held_cents"])]
        moves.extend((2, k, amount) for k, amount in items.items())
        for event in b["collections"]:
            day = event["day"]
            if day > schedule["through_day"]:
                break
            slot = 2 * day + 1
            moves.extend([(slot, "prior", -event["prior_paid_cents"]), (slot, "held", -event["released_cents"])])
            if day < when["day"] or (day == when["day"] and when["phase"] == "after_collections"):
                moves.extend((slot, i["invoice"], -i["open_cents"]) for i in prior["timber_items"]
                             if i["invoice"] in items and i["scheduled_day"] == day)
        moves.extend((2 * when["day"] + 1, p["invoice"], -p["payment_cents"])
                     for p in early["offer"]["payments"] if p["debtor"] == name)
        moves.extend((2 * row["day"] + 1, k, -amount) for row in schedule["events"]
                     for k, amount in row["by_invoice_cents"].items() if k in items)
        remaining = verify_items(model, b["limit_cents"], moves)
        require(b["limit_cents"] - sum(remaining.values()) == schedule["room_by_buyer_cents"][name]
                and all(remaining.get(k, 0) == schedule["open_by_invoice_cents"].get(k, 0) for k in items),
                "FA differs from remaining timber schedule")
