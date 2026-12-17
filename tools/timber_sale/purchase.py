"""Buy a standing cut, then deliver its products to one named outlet."""

from compare import mean, percent
from finance import failures, last_passing
from sale import BASIS, MAX_PRICE, dollars


def assess(sale, outlet, line, price, minimum, loss):
    # The same gross mill invoice underlies every purchase price. More purchase
    # expense can never improve liquidity, mean profit or the worst outcome.
    ledger = sale.evaluate(outlet, line, purchase=price)
    reasons = []
    if not ledger["feasible"]:
        reasons = sorted(set(ledger["failures"].values()))
    else:
        if ledger["weighted_net_cent_bp"] < minimum * BASIS:
            reasons.append("expected_profit")
        if ledger["worst_net_cents"] < -loss:
            reasons.append("loss_limit")
    return dict(**ledger, price_cents=price, passes=not reasons, reasons=reasons)


def price_line(sale, outlet, line, ask, minimum, loss):
    def at(price):
        return assess(sale, outlet, line, price, minimum, loss)

    # No more than cash plus the committed line can go to the seller at opening.
    cap = last_passing(min(MAX_PRICE, sale.cash + line.limit_cents), lambda p: at(p)["passes"])
    first_failure = None
    if cap != MAX_PRICE:
        first_failure = at(0 if cap is None else cap + 1)
    return dict(at_ask=at(ask), ceiling_cents=cap, at_ceiling=at(cap) if cap is not None else None,
                headroom_cents=cap - ask if cap is not None else None, first_failure=first_failure)


def purchase(sale, outlet, ask, minimum, loss):
    if outlet not in sale.bids or sale.bids[outlet].form != "delivered":
        raise ValueError("select a delivered bid for the downstream mill")
    options = {name: price_line(sale, outlet, line, ask, minimum, loss)
               for name, line in sale.lines.items()}
    caps = {name: record["ceiling_cents"] for name, record in options.items()
            if record["ceiling_cents"] is not None}
    highest = max(caps.values(), default=None)
    winners = [name for name, cap in caps.items() if cap == highest]
    passing = [name for name, record in options.items() if record["at_ask"]["passes"]]
    return dict(**sale.inputs(), outlet=outlet, ask_cents=ask, min_expected_profit_cents=minimum,
                max_loss_cents=loss, options=options, highest_ceiling_cents=highest,
                highest_ceiling_facilities=winners, qualifying_at_ask=passing)


def reason(result):
    if not result["feasible"]:
        return failures(result)
    labels = {"expected_profit": "expected profit below floor", "loss_limit": "loss exceeds limit"}
    return ", ".join(labels[key] for key in result["reasons"]) or "passes"


def metrics(result):
    if not result["feasible"]:
        return reason(result)
    return (f"mean profit {mean(result['weighted_net_cent_bp'])}"
            f"  |  worst {dollars(result['worst_net_cents'])}"
            f"  |  chance of loss {percent(result['below_target_bp'])}"
            f"  |  peak draw {dollars(result['peak_draw_cents'])}")


def display_purchase(report):
    ask = report["ask_cents"]
    cap = report["highest_ceiling_cents"]
    print(f"Sim standing timber purchase  |  {report['sale']}  |  deliver to {report['outlet']}"
          f"  |  cash {dollars(report['cash_cents'])}")
    print(f"Ask {dollars(ask)}  |  minimum expected profit {dollars(report['min_expected_profit_cents'])}"
          f"  |  maximum loss in any case {dollars(report['max_loss_cents'])}")
    if cap is None:
        print("No qualifying purchase, even at zero price.")
    else:
        winners = " / ".join(report["highest_ceiling_facilities"])
        print(f"Highest qualifying price {dollars(cap)}  |  {winners}")
        if cap < ask:
            print(f"Required price reduction {dollars(ask - cap)}")
        else:
            print(f"Headroom above ask {dollars(cap - ask)}  |  qualifying at ask "
                  + " / ".join(report["qualifying_at_ask"]))
    for name, record in report["options"].items():
        check = record["at_ask"]
        print(f"\n{name}  |  at ask  {metrics(check)}")
        if check["feasible"]:
            print(f"  At ask  {reason(check)}")
        ceiling = record["at_ceiling"]
        if ceiling is not None:
            print(f"  Ceiling {dollars(ceiling['price_cents'])}  |  {metrics(ceiling)}")
        failure = record["first_failure"]
        if failure is not None:
            print(f"  At {dollars(failure['price_cents'])}  {reason(failure)}")
        else:
            print("  Reached the maximum input price.")
        if name in report["highest_ceiling_facilities"]:
            for key, case in ceiling["by_case"].items():
                print(f"    {key} at ceiling  profit {dollars(case['net_cents'])}"
                      f"  |  interest {dollars(case['interest_cents'])}")
    print("Standing cut only. Assumes the supplied volumes, full collection and stated costs. Excludes land and tax.")
