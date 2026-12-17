"""Price an upfront fee for extra capacity or sorting against the best current purchase."""

from collections import Counter
from copy import copy

from compare import mean
from dispatch import decimal_text
from finance import last_passing
from portfolio import MAX_QUOTE_CASES, constraints, describe, display_backups, prefer
from sale import BASIS, MAX_PRICE, amount, dollars, rows, same_sale


def expanded_book(book, directory):
    expanded = copy(book)
    expanded.limits = book.limits.copy()
    path = directory / "extra_capacity.csv"
    for where, row in rows(path, "sale bid product unit extra_capacity"):
        same_sale(row, book.name, where)
        key = row["bid"], row["product"]
        extra = amount(row, "extra_capacity", where, 3)
        if book.units.get(key) != row["unit"] or expanded.limits[key] != book.limits[key] or not extra:
            raise ValueError(f"{where} expected one positive increase per listed mill and grade in its original unit")
        expanded.limits[key] += extra
    return expanded


def additional_volume(book, expanded, plan):
    """Extra quota needed by this particular set of routes, in mutually exclusive states."""
    peak = Counter()
    for route in (plan, *plan.get("fallbacks", {}).values()):
        for case in book.weights:
            peak |= book.usage(route["outlets"], case)
    return [dict(bid=k[0], product=k[1], unit=book.units[k], original_thousandths=book.limits[k],
                 offered_thousandths=expanded.limits[k] - book.limits[k],
                 needed_thousandths=max(0, peak[k] - book.limits[k]))
            for k in sorted(book.limits) if expanded.limits[k] != book.limits[k]]


def price_quota(book, directory, fee):
    expanded = expanded_book(book, directory)
    report = price_access(book, expanded, fee, "quota")
    for key in ("at_fee", "at_ceiling"):
        plan = report[key]
        report["capacity_" + key] = additional_volume(book, expanded, plan) if plan else None
    return report


def price_sorting(book, fee):
    report = price_access(book.whole, book, fee, "sorting")
    report["sorting"] = True
    return report


def price_access(book, expanded, fee, kind):
    current = book.compare()["best"]
    benchmark = current["weighted_net_cent_bp"]
    remaining = MAX_QUOTE_CASES

    def choices():
        for routes in expanded.groups(Counter()):
            if routes[0].outlets:
                for lender in book.lines:
                    yield routes, lender

    def evaluate(routes, lender, cost):
        nonlocal remaining
        remaining -= len(routes) * len(book.weights)
        if remaining < 0:
            raise ValueError(f"{kind} search exceeded {MAX_QUOTE_CASES} case evaluations, no fee established")
        return expanded.select(routes, lender, routes[0].price, reservation=cost)

    free = offered = ceiling = winner = None
    for routes, lender in choices():
        zero = evaluate(routes, lender, 0)
        if book.blocker(zero):
            continue
        free = prefer(free, zero)
        at_fee = evaluate(routes, lender, fee) if fee else zero
        if not book.blocker(at_fee):
            offered = prefer(offered, at_fee)

        # The package costs at least its fee in every case. Interest can
        # only rise, and routes can only drop out. Require a strict gain.
        lower = ceiling or 0
        upper = min(book.cash - book.lines[lender].fee_cents, MAX_PRICE,
                    (zero["weighted_net_cent_bp"] - benchmark - 1) // BASIS)
        if upper < lower:
            continue

        def improves(delta):
            return book.blocker(evaluate(routes, lender, lower + delta), benchmark + 1) is None

        step = last_passing(upper - lower, improves)
        if step is not None:
            value = lower + step
            plan = evaluate(routes, lender, value)
            winner = prefer(winner if ceiling == value else None, plan)
            ceiling = value

    # Retry *every* purchase and facility at the first refused fee. Also
    # identify what breaks on the winning purchases and their original line.
    test = None if ceiling == MAX_PRICE else (0 if ceiling is None else ceiling + 1)
    blockers = Counter()
    refusal = None
    if test is not None:
        for routes, lender in choices():
            plan = evaluate(routes, lender, test)
            reason = book.blocker(plan)
            if reason is None:
                if plan["weighted_net_cent_bp"] > benchmark:
                    raise ValueError(f"{kind} boundary check failed")
                reason = "no_gain"
            blockers[reason] += 1
            if winner and lender == winner["facility"] and any(r.outlets == winner["outlets"] for r in routes):
                refusal = dict(plan, blocker=reason)

    def gain(plan):
        return None if plan is None else plan["weighted_net_cent_bp"] - benchmark

    reserve = offered is not None and gain(offered) > 0
    if reserve != (ceiling is not None and fee <= ceiling):
        raise ValueError(f"quoted fee and {kind} limit disagree")
    return dict(sale=book.name, cash_cents=book.cash, crew_days=book.crew, max_loss_cents=book.loss,
                cover_closures=book.cover_closures, probabilities_bp=book.weights,
                current=current, at_zero=free, free_gain_cent_bp=gain(free),
                fee_cents=fee, at_fee=offered, offered_gain_cent_bp=gain(offered),
                decision="reserve" if reserve else "decline",
                ceiling_cents=ceiling, at_ceiling=winner, ceiling_gain_cent_bp=gain(winner),
                tested_fee_cents=test, blockers=blockers, next_plan=refusal)


def display_access(report):
    fee, cap = report["fee_cents"], report["ceiling_cents"]
    base = report["current"]
    sorting = report.get("sorting")
    title = "product sorting" if sorting else "mill capacity"
    baseline = "One mill per tract" if sorting else "Current quotas"
    policy = "single-mill cover" if report["cover_closures"] else "normal operation only"
    print(f"Sim {title}  |  {report['sale']}  |  {policy}  |  cash {dollars(report['cash_cents'])}"
          f"  |  worst loss allowed {dollars(report['max_loss_cents'])}")
    print(f"{baseline}  |  {describe(base)}  |  mean {mean(base['weighted_net_cent_bp'])}")
    if report["at_zero"]:
        print(f"Change in mean profit if the package is free  |  {mean(report['free_gain_cent_bp'])}")
    print(f"{report['decision'].capitalize()} the package at {dollars(fee)} upfront")
    offered = report["at_fee"]
    if offered:
        print(f"  If paid  |  {describe(offered)}  |  mean {mean(offered['weighted_net_cent_bp'])}"
              f"  |  change {mean(report['offered_gain_cent_bp'])}  |  worst {dollars(offered['worst_net_cents'])}"
              f"  |  peak draw {dollars(offered['peak_draw_cents'])}")
        if report["cover_closures"]:
            display_backups(offered)
    else:
        print("  No eligible purchase after paying the fee")
    if cap is None:
        print("No improvement even with free sorting." if sorting else "No improvement even with free capacity.")
        return
    print(f"Highest fee that improves mean profit  |  {dollars(cap)}  |  {describe(report['at_ceiling'])}")
    refused = report["next_plan"]
    if refused:
        if refused["blocker"] == "no_gain":
            term = "no improvement over whole-tract sales" if sorting else "no improvement over current quotas"
        else:
            reasons = refused.get("route_failures", [refused["blocker"]])
            term = constraints(reasons, refused.get("uncovered", {}))
        print(f"  At {dollars(report['tested_fee_cents'])} these purchases and terms fail  |  {term}")
    else:
        print("  Reached maximum input fee")
    if not sorting:
        paid = report["decision"] == "reserve"
        rows_needed = report["capacity_at_fee"] if paid else report["capacity_at_ceiling"]
        print("Extra capacity needed at the quoted fee" if paid else "Extra capacity needed at the fee ceiling")
        for row in rows_needed:
            print(f"  {row['bid']}  {row['product']}  |  {decimal_text(row['needed_thousandths'], 3)}"
                  f" / {decimal_text(row['offered_thousandths'], 3)} {row['unit']}")
    print("One cash fee for the entire package. Assumes payment on schedule. Before tax.")
