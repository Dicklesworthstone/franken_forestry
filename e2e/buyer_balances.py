"""Independent buyer statements for the saved Sim sale. All amounts are USD cents."""

from collections import Counter
import json
import re
import shutil
import subprocess

from stand_cash_fa import ROOT, build, require


def reference(scratch):
    # Reuse the exact temporary FA export already checked by stand_cash_fa.oracle.
    source = scratch / "accounting"
    examples = source / "crates/fa-reference/examples"
    examples.mkdir(exist_ok=True)
    shutil.copyfile(ROOT / "e2e/stand_cash_fa/receivables.rs", examples / "receivables.rs")
    return build(source, scratch / "native", "fa-reference", "receivables")


def number(n, cap=2**64-1):
    require(type(n) is int and 0 <= n <= cap, "invalid buyer amount")
    return n


def roster(inputs):
    buyers = inputs["debtor_limits"]
    names = [b["debtor"] for b in buyers]
    mills = [m for b in buyers for m in b["mills"]]
    require(1 <= len(mills) <= 3 and sorted(mills) == [b["mill"] for b in inputs["bids"]],
            "incomplete or repeated buyer coverage")
    require(names == sorted(set(names)), "repeated or unordered debtor")
    for b in buyers:
        require(re.fullmatch("[A-Za-z0-9]{1,32}", b["debtor"]) and b["mills"]
                and b["mills"] == sorted(b["mills"]), "invalid debtor or mills")
        principal, held = number(b["principal_cents"]), number(b["held_cents"])
        number(principal + held)
        paid = number(b["principal_paid_cents"], principal)
        released = number(b["released_cents"], held)
        day = number(b["collection_day"], 730)
        require(principal + held - (0 if day else paid + released) <= number(b["limit_cents"]),
                "opening exceeds limit")
    return buyers


def preferred(inputs, exact, prices, closed, dated):
    """One shift, unlimited credit. Rank dated prices exactly by raising to power 365."""
    bps = number(inputs["annual_bps"], 10000)
    bids = {b["mill"]: b for b in inputs["bids"]}

    def rank(mill):
        if not dated:
            return (-exact[mill], mill)
        day = bids[mill]["paid_day"]
        cents = prices[mill]
        # Multiply every powered price by the same positive denominator.
        return (-cents**365 * 10000**day * (10000 + bps)**(730-day), -cents, mill)

    free, invoices = min(inputs["capacity_tonnes"], 3200), Counter()
    for mill in sorted(exact, key=rank):
        if mill != closed and exact[mill] >= 0:
            tonnes = min(free, bids[mill]["tonnes"])
            invoices[mill] = tonnes * prices[mill]
            free -= tonnes
    return invoices


def verify_items(model, cap, moves):
    # Each line returned by FA must match the open item, aggregate receivable
    # and cash after the individual movement, not just the closing net.
    request, expected = [], []
    balances, cash = Counter(), 0
    for slot, item, amount in sorted(moves):
        if not amount:
            continue
        balances[item] += amount
        cash += max(0, -amount)
        require(balances[item] >= 0, "overapplied receipt")
        request.append(f"{slot} {item} {amount}\n")
        expected.append(f"{slot} {item} {balances[item]} {sum(balances.values())} {cash}")
    result = subprocess.run([model, str(cap)], input="".join(request), text=True,
                            capture_output=True, timeout=30)
    require(result.returncode == 0, f"FA refused buyer statement {result.stderr.strip()[:160]}")
    require(result.stdout.splitlines() == expected, "FA open item or cash mismatch")
    return {k: v for k, v in balances.items() if v}


def statement(model, b, row, sales, original):
    name, cap, day = b["debtor"], b["limit_cents"], b["collection_day"]
    p, h = b["principal_cents"], b["held_cents"]
    paid, released = b["principal_paid_cents"], b["released_cents"]
    moves = [(0, "prior", p), (0, "held", h)]
    invoices = sum(s["invoiced_cents"] for s in sales)
    early_p, early_h = (0, 0) if day else (paid, released)
    room = cap - (p - early_p) - (h - early_h)
    extra = 0
    if original is not None:
        short = max(0, sum(original[m] for m in b["mills"]) - room)
        residual = max(0, short - (p - early_p))
        require(number(row["original_invoice_cents"]) == sum(original[m] for m in b["mills"])
                and number(row["original_shortfall_cents"]) == short
                and number(row["shortfall_after_principal_cents"]) == residual
                and row["prior_collection_can_restore"] is (residual == 0),
                "unconstrained buyer comparison")
    else:
        extra = max(0, invoices - room)
        require(number(row["additional_day0_cents"]) == extra
                and number(row["moved_from_later_cents"]) == (min(paid, extra) if day else 0),
                "conditional principal")
    early_p += extra
    p -= early_p
    h -= early_h
    require(p >= 0 and cap - p - h >= invoices, "delivery exceeds buyer credit")
    moves.extend([(1, "prior", -early_p), (1, "held", -early_h)])
    require(row["debtor"] == name and number(row["room_before_delivery_cents"]) == cap - p - h
            and number(row["new_invoice_cents"]) == invoices
            and number(row["room_after_delivery_cents"]) == cap - p - h - invoices,
            "buyer at dispatch")
    receipts = Counter()
    for sale in sales:
        key = sale["invoice"]
        moves.append((2, key, sale["invoiced_cents"]))
        if sale["received_cents"]:
            at = sale["day"]
            receipts[at] += sale["received_cents"]
            moves.append((2*at+1, key, -sale["received_cents"]))
    later = max(0, paid - extra) if day else 0
    if day and (later or released):
        moves.extend([(2*day+1, "prior", -later), (2*day+1, "held", -released)])
        receipts[day] += 0
    outstanding = verify_items(model, cap, moves)
    credit = dict(debtor=name, mills=b["mills"], limit_cents=cap,
                  day0_principal_cents=early_p, day0_release_cents=early_h,
                  additional_day0_cents=extra, prior_cents=p, held_cents=h,
                  new_cents=invoices, room_cents=cap-p-h-invoices, collections=[])
    expected = []
    for at in sorted(receipts):
        prior, release = (later, released) if at == day else (0, 0)
        p -= prior
        h -= release
        invoices -= receipts[at]
        unpaid = p + h + invoices
        expected.append(dict(day=at, collection_cents=prior+release+receipts[at],
                             open_cents=unpaid, room_cents=cap-unpaid))
        credit["collections"].append(dict(day=at, prior_paid_cents=prior, released_cents=release,
                                          new_paid_cents=receipts[at], prior_cents=p, held_cents=h,
                                          new_cents=invoices, room_cents=cap-unpaid))
    require(json.dumps(row["subsequent_collections"], sort_keys=True)
            == json.dumps(expected, sort_keys=True), "dated buyer statement")
    require(outstanding.pop("prior", 0) == p and outstanding.pop("held", 0) == h
            and sum(outstanding.values()) == invoices, "closing open items")
    credit["unpaid_invoices"] = outstanding
    return credit


def reconcile(model, buyers, inputs, exact, prices, closed, choice, case):
    ordinary = choice in ("nominal", "receipt_pv")
    original = preferred(inputs, exact, prices, closed, choice == "receipt_pv") if ordinary else None
    rows = case["exposure"]["buyers"] if ordinary else case["buyers"]
    require(len(rows) == len(buyers), "missing or extra debtor")
    days = {b["mill"]: b["paid_day"] for b in inputs["bids"]}
    checked = []
    for b, row in zip(buyers, rows):
        sales = [dict(s, day=days[s["mill"]]) for s in case["comparison"]["sales"]
                 if s["mill"] in b["mills"]]
        checked.append(statement(model, b, row, sales, original))
    if not ordinary:
        total = sum(b["additional_day0_cents"] for b in checked)
        require(number(case["additional_day0_cents"], 3*(2**64-1)) == total, "day-zero total")
    return checked
