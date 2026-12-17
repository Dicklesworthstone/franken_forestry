"""Reconcile saved Sim sale amounts to the stock balances recomputed by fa-verify."""
import json

import early_collection
from mill_cash_fa import digest, integer
from stand_cash_fa import require


def cents(value):
    require(isinstance(value, str) and value.isascii() and value.isdecimal()
            and str(int(value)) == value, "noncanonical FA amount")
    return int(value)


def stock(checks, report):
    """Only the three-account Sim chart, USD@v0 (unit 0, scale 2)."""
    rows, headers = {}, {}
    for check in checks:
        name, detail = check["check"], check["detail"]
        scope = "signature" if name == "production_receipt" else "recomputation"
        require(check["result"] == "pass" and check["scope"] == scope, "unverified FA check")
        if name == "trial_balance_row":
            code = detail["code"]
            require(code in ("1000", "1200", "4000") and code not in rows
                    and integer(detail["unit"]) == 0, "unexpected account or unit")
            require(detail["debits_pending"] == detail["credits_pending"] == "0", "pending FA amount")
            rows[code] = (cents(detail["debits"]), cents(detail["credits"]))
        else:
            require(name in ("report_bundle", "canonical_report", "production_receipt")
                    and name not in headers, "unexpected report check")
            headers[name] = detail
    require(len(headers) == 3, "incomplete FA report")
    bundle = headers["report_bundle"]
    require(bundle["report_mode"] == "stock" and integer(bundle["rows"]) == len(rows)
            and digest(bundle["certificate_digest"]) == report["certificate"]
            and integer(bundle["known_at"]) == report["known_at"]
            and digest(bundle["output_digest"]) == headers["canonical_report"]["output_digest"],
            "FA report identity or sequence differs")
    # The account can be absent before the first payment. Do not allow
    # offsetting debits and credits to conceal additional cash or sales.
    cash, returned = rows.get("1000", (0, 0))
    billed, applied = rows["1200"]
    reversed_sales, sold = rows["4000"]
    require(returned == reversed_sales == 0 and billed == sold > 0 and cash == applied <= billed,
            "unreconciled FA timber accounts")
    return billed, cash


def calendar(example):
    """Identify the snapshot at each certificate without counting future receipts."""
    sale = example["checked_sale"]
    gross = integer(sale["invoiced_cents"], 1)
    rows = sale["calendar"]
    issue = {"day": 1, "invoiced_cents": gross, "received_cents": 0, "open_cents": gross}
    require(isinstance(rows, list) and rows and rows[0] == issue, "incorrect invoice snapshot")
    early = example.get("early_payment")
    paid = None
    if early is not None:
        when = early["when"]
        day = integer(when["day"], 1, 730)
        require(when["phase"] == "after_collections" or (day == 1 and when["phase"] == "after_invoices"),
                "invalid conditional phase")
        cutoff = day if when["phase"] == "after_collections" else 0
        rows = [rows[0], *(r for r in rows[1:] if r["day"] <= cutoff)]
        before = integer(early["collected_cents"])
        amount = integer(early["offer"]["payment_cents"], 1)
        require(before == gross - rows[-1]["open_cents"] and before + amount <= gross,
                "incorrect early payment opening")
        paid = before + amount
        rows.append({"day": day, "invoiced_cents": 0, "received_cents": amount,
                     "open_cents": gross - paid, "conditional": True})
    if "settlement" in example:
        require(early is not None, "missing early payment")
        saved = example["settlement"]
        projected = early_collection.remaining_schedule(sale, early, saved["through_day"])
        later = [e for e in projected["events"] if e["received_cents"]]
        projected["payment_balance"] = "conditional" if later else "closing"
        require(json.dumps(projected, sort_keys=True) == json.dumps(saved, sort_keys=True),
                "incorrect remaining settlement")
        rows.extend({"day": e["day"], "invoiced_cents": 0, "received_cents": e["received_cents"],
                         "open_cents": e["open_cents"], "conditional": True} for e in later)
    require(json.dumps(rows, sort_keys=True) == json.dumps(example["snapshots"], sort_keys=True),
            "incorrect timber snapshots")
    total = 0
    for i, row in enumerate(rows):
        total += integer(row["received_cents"])
        require(integer(row["invoiced_cents"]) == (0 if i else gross)
                and integer(row["open_cents"]) == gross - total, "timber cash does not reconcile")
    return gross, paid, total


def reconcile(example, checks):
    if "checked_sale" in example:
        gross, paid, total = calendar(example)
    else:
        # The fixed one-cent fixture has no mill calendar.
        gross, total = integer(example["invoice_cents"], 1), integer(example["paid_cents"])
        require(integer(example["remaining_cents"]) == gross - total, "wrong fixed balance")
        paid = None
    expected = {"invoiced": 0, "conditional": paid, "closing": total}
    balances = {}
    previous = 0
    for stage, evidence in checks.items():
        billed, cash = stock(evidence, example["report"][stage])
        require(billed == gross and cash == expected[stage] and cash >= previous,
                f"FA differs from {stage} timber balance")
        balances[stage] = {"invoiced_cents": billed, "cash_cents": cash,
                           "new_cash_cents": cash - previous, "open_cents": billed - cash}
        previous = cash
    return balances
