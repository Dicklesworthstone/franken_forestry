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
    result = dict(credit_cents=credit_total, cash_cents=cash, past_gap_cents=past_gap,
                  missing_by_buyer_cents=missing, missing_cash_cents=short,
                  payment_cents=None, payments=[])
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


def apply(model, balances, items, proposal, target):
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
        bills = [s for s in target["comparison"]["sales"] if s["mill"] in buyer["mills"]]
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
