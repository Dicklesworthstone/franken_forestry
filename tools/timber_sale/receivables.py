"""As-of invoice balances and collection priorities for one supplied sale."""

from collections import Counter, defaultdict
import csv
from dataclasses import dataclass
from datetime import date
import sys
from typing import Optional

from dispatch import decimal_text
from reconciliation import display_reconciliation, read_delivery_lines, reconcile_deliveries
from sale import amount, dollars, iso_day, label, load_terms, rows, same_sale


def records(directory, sale, filename, header):
    for where, row in rows(directory / filename, "sale " + header, allow_empty=filename != "buyers.csv"):
        same_sale(row, sale, where)
        yield where, row


def accounts(directory, sale, bids):
    owners, terms = {}, {}
    for where, r in records(directory, sale, "buyers.csv", "bid buyer limit_usd other_open_usd"):
        bid, buyer = r["bid"], label(r["buyer"])
        if bid not in bids or bids[bid].form == "lump" or bid in owners:
            raise ValueError(f"{where} expected a unique per-unit bid")
        owners[bid] = buyer
        limits = (amount(r, "limit_usd", where), amount(r, "other_open_usd", where))
        if terms.setdefault(buyer, limits) != limits:
            raise ValueError(f"{where} inconsistent terms for shared buyer {buyer}")
    return owners, terms


@dataclass(frozen=True)
class Invoice:
    bid: str
    posted: date
    reference: Optional[str]
    parts: dict
    due: dict


def invoice_terms(r, where, issued, posted, reference=None):
    due = iso_day(r["due"])
    total, hold, dispute = (amount(r, k + "_usd", where) for k in ("amount", "holdback", "disputed"))
    if not total or total < hold + dispute or bool(r["holdback_due"]) != bool(hold):
        raise ValueError(f"{where} invalid invoice parts or missing holdback date")
    release = iso_day(r["holdback_due"]) if hold else None
    # A correction can retain the original due dates, including an overdue balance.
    if due < issued or (release and release < issued):
        raise ValueError(f"{where} amount due before issue")
    return Invoice(r["bid"], posted, reference,
                   dict(principal=total - hold - dispute, holdback=hold, disputed=dispute),
                   dict(principal=due, holdback=release, disputed=None))


def read_invoices(directory, sale, owners):
    history = {}
    fields = "due amount_usd holdback_usd holdback_due disputed_usd"
    for where, r in records(directory, sale, "invoices.csv", "bid invoice issued " + fields):
        key, bid = label(r["invoice"]), r["bid"]
        if key in history or bid not in owners:
            raise ValueError(f"{where} duplicate invoice or missing buyer")
        issued = iso_day(r["issued"])
        history[key] = [invoice_terms(r, where, issued, issued)]

    headers = (directory / "invoice_revisions.csv").exists()
    if headers != (directory / "invoice_revision_lines.csv").exists():
        raise ValueError("supply invoice_revisions.csv and invoice_revision_lines.csv together")
    if headers:
        references, dates = set(), set()
        for where, r in records(directory, sale, "invoice_revisions.csv", "bid invoice reference posted " + fields):
            key, ref, posted = r["invoice"], label(r["reference"]), iso_day(r["posted"])
            if key not in history or history[key][0].bid != r["bid"]:
                raise ValueError(f"{where} unknown invoice or wrong mill")
            issued = history[key][0].posted
            if ref in references or (key, posted) in dates or posted <= issued:
                raise ValueError(f"{where} require a unique reference and one revision per day after issue")
            references.add(ref)
            dates.add((key, posted))
            history[key].append(invoice_terms(r, where, issued, posted, ref))
        for versions in history.values():
            versions.sort(key=lambda v: v.posted)
    return history, headers


@dataclass(frozen=True)
class Receipt:
    buyer: str
    received: date
    cleared: Optional[date]
    returned: Optional[date]
    cents: int

    def status(self, cutoff):
        if self.returned and self.returned <= cutoff:
            return "returned"
        if self.cleared and self.cleared <= cutoff:
            return "cleared"
        return "pending"


def read_receipts(directory, sale, terms):
    receipts = {}
    fields = "buyer receipt received cleared returned amount_usd"
    for where, r in records(directory, sale, "receipts.csv", fields):
        key, buyer = label(r["receipt"]), r["buyer"]
        cents = amount(r, "amount_usd", where)
        if not cents or key in receipts or buyer not in terms:
            raise ValueError(f"{where} invalid amount, repeated receipt or unknown buyer")
        received = iso_day(r["received"])
        cleared = iso_day(r["cleared"]) if r["cleared"] else None
        returned = iso_day(r["returned"]) if r["returned"] else None
        if (cleared and cleared < received) or (returned and returned < (cleared or received)):
            raise ValueError(f"{where} invalid receipt chronology")
        receipts[key] = Receipt(buyer, received, cleared, returned, cents)
    return receipts


def allocations(directory, sale, owners, history, receipts, cutoff):
    """One split per receipt and invoice part. A return cancels the entire receipt."""
    seen, used = set(), Counter()
    changes = defaultdict(Counter)
    splits = defaultdict(list)
    for where, r in records(directory, sale, "applications.csv", "receipt invoice part applied amount_usd"):
        pay, inv, part = r["receipt"], r["invoice"], r["part"]
        key = (pay, inv, part)
        if key in seen or inv not in history or pay not in receipts or part not in history[inv][0].parts:
            raise ValueError(f"{where} duplicate application or unknown receipt, invoice or part")
        seen.add(key)
        money, bill = receipts[pay], history[inv][0]
        applied, cents = iso_day(r["applied"]), amount(r, "amount_usd", where)
        if money.buyer != owners[bill.bid]:
            raise ValueError(f"{where} cannot credit another buyer")
        if applied < max(money.received, bill.posted) or (money.returned and applied >= money.returned):
            raise ValueError(f"{where} application outside the receipt or invoice lifetime")
        used[pay] += cents
        if not cents or used[pay] > money.cents:
            raise ValueError(f"{where} invalid split or receipt over-applied")
        # Include pending allocations so a second remittance cannot claim the
        # same balance. At day granularity a return precedes its replacement.
        changes[inv, part][applied] += cents
        if money.returned:
            changes[inv, part][money.returned] -= cents
        if applied <= cutoff:
            splits[pay].append(dict(invoice=inv, part=part, applied=applied.isoformat(), cents=cents))
    for (inv, part), timeline in changes.items():
        # A reduction can over-allocate an existing split without any new receipt.
        limits = {v.posted: v.parts[part] for v in history[inv]}
        assigned = limit = 0
        for day in sorted(timeline.keys() | limits.keys()):
            limit = limits.get(day, limit)
            assigned += timeline[day]
            if assigned > limit:
                raise ValueError(f"{inv} {part} over-applied on {day}")
    return splits


def application_bucket(invoice, part, review):
    if invoice in review:
        return "review_applied_cents"
    if part["bucket"] in ("disputed", "held"):
        return "restricted_applied_cents"
    return "usable_cents"


def balances(directory, cutoff, sale_terms=None, *, reconcile=False):
    sale, units, bids = sale_terms if sale_terms is not None else load_terms(directory)
    owners, terms = accounts(directory, sale, bids)
    history, has_revisions = read_invoices(directory, sale, owners)
    receipts = read_receipts(directory, sale, terms)
    splits = allocations(directory, sale, owners, history, receipts, cutoff)
    buckets = ("invoiced", "cleared", "applied", "unapplied", "pending", "returned", "open",
               "overdue", "today", "future", "held", "disputed", "pending_due", "follow_up")
    review = set()
    revisions = []
    if reconcile or has_revisions:
        deliveries, posted, revisions = read_delivery_lines(directory, sale, units, bids, owners, history, cutoff,
                                                            has_revisions)
    if reconcile:
        detail = reconcile_deliveries(deliveries, posted, bids, owners, cutoff)
        review = set(detail["review_invoices"])
        buckets += ("review_due",)
    totals = {buyer: dict.fromkeys((k + "_cents" for k in buckets), 0) for buyer in sorted(terms)}
    paid, pending = Counter(), Counter()
    deposits, bills, queue = {}, {}, []
    for key, receipt in sorted(receipts.items()):
        if receipt.received > cutoff:
            continue
        status = receipt.status(cutoff)
        links = sorted(splits[key], key=lambda s: (s["invoice"], s["part"]))
        deposits[key] = dict(buyer=receipt.buyer, status=status, cents=receipt.cents, splits=links)
        account = totals[receipt.buyer]
        account[status + "_cents"] += receipt.cents
        if status == "returned":
            continue
        for entry in links:
            ledger = paid if status == "cleared" else pending
            ledger[entry["invoice"], entry["part"]] += entry["cents"]
        if status == "cleared":
            account["applied_cents"] += sum(entry["cents"] for entry in links)

    for key, versions in sorted(history.items()):
        if versions[0].posted > cutoff:
            continue
        invoice = next(v for v in reversed(versions) if v.posted <= cutoff)
        buyer = owners[invoice.bid]
        account = totals[buyer]
        parts = {}
        for part, original in invoice.parts.items():
            if not original:
                continue
            due = invoice.due[part]
            age = (cutoff - due).days if due else None
            if not due:
                bucket = "disputed"
            elif age >= 0:
                bucket = "overdue" if age else "today"
            else:
                bucket = "held" if part == "holdback" else "future"
            credited = paid[key, part]
            left = original - credited
            waiting = pending[key, part]
            account["invoiced_cents"] += original
            account["open_cents"] += left
            account[bucket + "_cents"] += left
            details = dict(original_cents=original, applied_cents=credited, open_cents=left,
                           pending_cents=waiting, due=due.isoformat() if due else None, bucket=bucket)
            parts[part] = details
            if left and bucket in ("overdue", "today"):
                if key in review:
                    account["review_due_cents"] += left
                    continue
                account["pending_due_cents"] += waiting
                account["follow_up_cents"] += left - waiting
                queue.append(dict(buyer=buyer, bid=invoice.bid, invoice=key, part=part,
                                  days_late=age, follow_up_cents=left - waiting, **details))
        bills[key] = dict(bid=invoice.bid, buyer=buyer, issued=versions[0].posted.isoformat(), parts=parts)
        if invoice.reference:
            bills[key].update(reference=invoice.reference, posted=invoice.posted.isoformat())
    for buyer, account in totals.items():
        limit, other = terms[buyer]
        exposure = other + account["open_cents"]
        if reconcile:
            # A positive difference consumes room once. A replacement bill
            # moves that amount into open invoices, never into receipts.
            reserve = detail["by_buyer"][buyer]["gross_gap_cents"]
            account.update(book_exposure_cents=exposure, delivery_reserve_cents=reserve)
            exposure += reserve
        account.update(limit_cents=limit, other_open_cents=other, exposure_cents=exposure,
                       headroom_cents=max(0, limit - exposure), over_limit_cents=max(0, exposure - limit),
                       unapplied_cents=account["cleared_cents"] - account["applied_cents"])
    queue.sort(key=lambda r: (-r["follow_up_cents"], -r["days_late"], r["invoice"], r["part"]))
    book = dict(sale=sale, as_of=cutoff.isoformat(), buyer_by_bid=owners, buyers=totals,
                invoices=bills, receipts=deposits, queue=queue)
    if reconcile:
        book["reconciliation"] = detail
        for row in revisions:
            key = row["invoice"]
            if row["reference"] == bills[key]["reference"]:
                parts = bills[key]["parts"].values()
                row["balance"] = dict(under_review=key in review,
                                      open_cents=sum(p["open_cents"] for p in parts),
                                      applied_cents=sum(p["applied_cents"] for p in parts),
                                      usable_cents=sum(p["applied_cents"] for p in parts
                                                       if application_bucket(key, p, review) == "usable_cents"))
    if revisions:
        book["invoice_revisions"] = revisions
    return book


def display_revisions(report):
    for row in report.get("invoice_revisions", ()):
        balance = row.get("balance")
        cash = ""
        if balance:
            cash = (f"  |  open {dollars(balance['open_cents'])}  |  applied {dollars(balance['applied_cents'])}"
                    f"  |  usable {dollars(balance['usable_cents'])}")
            if balance["under_review"]:
                cash += "  |  under review"
        print(f"  {row['posted']}  |  {row['bid']}  {row['invoice']}  |  {row['reference']}"
              f"  |  revised bill {dollars(row['amount_cents'])}  |  change {dollars(row['change_cents'])}{cash}")


def display_balances(report):
    print(f"Sim timber collections  |  {report['sale']}  |  through {report['as_of']}")
    display_revisions(report)
    if "reconciliation" in report:
        display_reconciliation(report["reconciliation"])
    for name, a in report["buyers"].items():
        print(f"\n{name}  |  open {dollars(a['open_cents'])}  |  overdue {dollars(a['overdue_cents'])}"
              f"  |  due today {dollars(a['today_cents'])}  |  follow up {dollars(a['follow_up_cents'])}")
        print(f"  Cleared {dollars(a['cleared_cents'])}  |  applied {dollars(a['applied_cents'])}"
              f"  |  unapplied {dollars(a['unapplied_cents'])}  |  pending {dollars(a['pending_cents'])}"
              f"  |  returned {dollars(a['returned_cents'])}")
        print(f"  Later {dollars(a['future_cents'])}  |  held {dollars(a['held_cents'])}"
              f"  |  disputed {dollars(a['disputed_cents'])}  |  other exposure {dollars(a['other_open_cents'])}")
        if "review_due_cents" in a:
            print(f"  Due held for invoice review {dollars(a['review_due_cents'])}"
                  f"  |  credit reserved for ticket gaps {dollars(a['delivery_reserve_cents'])}")
        print(f"  Credit remaining {dollars(a['headroom_cents'])}  |  over limit {dollars(a['over_limit_cents'])}")
    print("\nDue invoice parts  |  check unapplied deposits before requesting payment")
    for line in report["queue"]:
        print(f"  {line['buyer']}  {line['invoice']}  {line['part']}  {line['days_late']} days late"
              f"  |  due {dollars(line['open_cents'])}  |  pending {dollars(line['pending_cents'])}"
              f"  |  follow up {dollars(line['follow_up_cents'])}")


def export_queue(report):
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["sale", "as_of", "buyer", "bid", "invoice", "part", "due", "days_late",
                     "open_usd", "pending_usd", "follow_up_usd", "buyer_unapplied_usd"])
    for line in report["queue"]:
        buyer = line["buyer"]
        writer.writerow([report["sale"], report["as_of"], buyer, line["bid"], line["invoice"],
                         line["part"], line["due"], line["days_late"],
                         decimal_text(line["open_cents"], 2), decimal_text(line["pending_cents"], 2),
                         decimal_text(line["follow_up_cents"], 2),
                         decimal_text(report["buyers"][buyer]["unapplied_cents"], 2)])
