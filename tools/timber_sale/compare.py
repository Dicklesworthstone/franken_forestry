"""Owner cash from alternative bids for the same cut at the same date."""

from sale import BASIS, MAX_PRICE, dollars, rounded


def settle(bid, case):
    lines = {}
    gross = bid.lump or 0
    upfront = bid.fixed
    for product, rate in sorted(bid.rates.items()):
        q = case.quantities[product]
        price, logging, haul = (rounded(q * v, 1000) for v in (rate.price, rate.logging, rate.haul))
        lines[product] = dict(gross_cents=price, logging_cents=logging, haul_cents=haul)
        gross += price
        upfront += logging + haul
    fee = bid.fee(gross)
    return dict(lines=lines, gross_cents=gross, commission_cents=fee, upfront_cents=upfront,
                logging_cents=sum(line["logging_cents"] for line in lines.values()),
                haul_cents=sum(line["haul_cents"] for line in lines.values()),
                net_cents=gross - fee - upfront)


def summarize(bid, cases, cash, target):
    results = {key: settle(bid, case) for key, case in cases.items()}
    costs = {item: sum(cases[k].weight * s[item + "_cents"] for k, s in results.items())
             for item in ("gross", "commission", "logging", "haul")}
    weighted = costs["gross"] - costs["commission"] - costs["logging"] - costs["haul"] - bid.fixed * BASIS
    upfront = max(s["upfront_cents"] for s in results.values())
    worst = min(s["net_cents"] for s in results.values())
    below = sum(cases[k].weight for k, s in results.items() if s["net_cents"] < target)
    return dict(form=bid.form, fixed_cost_cents=bid.fixed, commission_bp=bid.commission,
                lump_cents=bid.lump, rates={p: dict(price_cents=r.price, logging_cents=r.logging,
                                                  haul_cents=r.haul) for p, r in bid.rates.items()},
                by_case=results, breakdown_cent_bp=costs, weighted_net_cent_bp=weighted,
                mean_net_cents=rounded(weighted, BASIS),
                worst_net_cents=worst, below_target_bp=below, peak_upfront_cents=upfront,
                funding_gap_cents=max(0, upfront - cash))


def best(scores):
    if not scores:
        return [], None
    high = max(scores.values())
    return sorted(k for k, v in scores.items() if v == high), high


def first_win(bid, results, cases, product, rival):
    """Recompute line rounding and the whole-bid fee at each candidate penny."""
    def wins(price):
        weighted = 0
        for key, s in results.items():
            case = cases[key]
            gross = price
            if product is not None:
                other = s["gross_cents"] - s["lines"][product]["gross_cents"]
                gross = other + rounded(price * case.quantities[product], 1000)
            weighted += case.weight * (gross - bid.fee(gross) - s["upfront_cents"])
        return weighted > rival

    # Commission is below 100%, so net never decreases as price increases.
    if not wins(MAX_PRICE):
        return None
    low, high = 0, MAX_PRICE
    while low < high:
        mid = (low + high) // 2
        if wins(mid):
            high = mid
        else:
            low = mid + 1
    return low


def negotiate(bids, cases, summaries, funded):
    changes = {}
    for key, bid in bids.items():
        peers, rival = best({k: v for k, v in funded.items() if k != key})
        if key not in funded or not peers:
            continue
        terms = [None] if bid.form == "lump" else sorted(bid.rates)
        prices = []
        for product in terms:
            current = bid.lump if product is None else bid.rates[product].price
            threshold = first_win(bid, summaries[key]["by_case"], cases, product, rival)
            prices.append(dict(product=product, quoted_cents=current, first_win_cents=threshold))
        changes[key] = dict(rivals=peers, margin_cent_bp=funded[key] - rival, prices=prices)
    return changes


def policy(cases, summaries, available, perfect=False):
    """One decision per observable group, feasible even in its most expensive case."""
    groups = {}
    for key, case in cases.items():
        groups.setdefault(key if perfect else case.signal, []).append(key)
    total, choices = 0, {}
    for label, keys in sorted(groups.items()):
        scores = {}
        for bid, entry in summaries.items():
            flows = entry["by_case"]
            if all(flows[k]["upfront_cents"] <= available for k in keys):
                scores[bid] = sum(cases[k].weight * flows[k]["net_cents"] for k in keys)
        winners, value = best(scores)
        if value is None:
            return None
        weight = sum(cases[k].weight for k in keys)
        choices[label] = dict(bids=winners, probability_bp=weight, mean_net_cents=rounded(value, weight))
        total += value
    return dict(choices=choices, weighted_net_cent_bp=total)


def information(cases, summaries, cash, fee, baseline):
    if baseline is None:
        return None
    free = policy(cases, summaries, cash)
    perfect = policy(cases, summaries, cash, perfect=True)
    paid = policy(cases, summaries, cash - fee)
    gain = None if paid is None else paid["weighted_net_cent_bp"] - baseline - fee * BASIS
    # A fee can disqualify a bid before it exhausts the expected value of information.
    free_gain = free["weighted_net_cent_bp"] - baseline
    low, high = 0, min(cash, free_gain // BASIS)
    while low < high:
        mid = (low + high + 1) // 2
        possible = policy(cases, summaries, cash - mid)
        if possible and possible["weighted_net_cent_bp"] >= baseline + mid * BASIS:
            low = mid
        else:
            high = mid - 1
    return dict(free_gain_cent_bp=free_gain, perfect_gain_cent_bp=perfect["weighted_net_cent_bp"] - baseline,
                max_break_even_fee_cents=low, fee_cents=fee, paid_gain_cent_bp=gain,
                paid_choices=None if paid is None else paid["choices"])


def compare(sale, units, cases, bids, cash, target, fee):
    summaries = {k: summarize(bid, cases, cash, target) for k, bid in bids.items()}
    funded = {k: v["weighted_net_cent_bp"] for k, v in summaries.items() if not v["funding_gap_cents"]}
    winners, baseline = best(funded)
    return dict(sale=sale, cash_cents=cash, target_cents=target, units=units,
                cases={k: dict(probability_bp=c.weight, signal=c.signal,
                               quantity_thousandths=c.quantities) for k, c in cases.items()},
                bids=summaries, best_funded_bids=winners,
                counteroffers=negotiate(bids, cases, summaries, funded),
                cruise=information(cases, summaries, cash, fee, baseline))


def percent(bp):
    return f"{bp // 100}.{bp % 100:02}%"


def mean(amount):
    if amount and abs(amount) * 2 <= BASIS:
        return ("+" if amount > 0 else "-") + "<$0.01"
    return dollars(rounded(amount, BASIS))


def display(report):
    print(f"Sim timber sale  |  {report['sale']}  |  cash {dollars(report['cash_cents'])}"
          f"  |  target net {dollars(report['target_cents'])}")
    order = sorted(report["bids"], key=lambda k: -report["bids"][k]["weighted_net_cent_bp"])
    width = max(5, max(map(len, order)))
    print(f"{'Bid':<{width}} {'Form':<11} {'Mean net':>14} {'Worst net':>14} {'Below':>8}"
          f" {'Peak outlay':>14} {'Cash gap':>14}")
    for key in order:
        s = report["bids"][key]
        print(f"{key:<{width}} {s['form']:<11} {dollars(s['mean_net_cents']):>14}"
              f" {dollars(s['worst_net_cents']):>14} {percent(s['below_target_bp']):>8}"
              f" {dollars(s['peak_upfront_cents']):>14} {dollars(s['funding_gap_cents']):>14}")
    winners = report["best_funded_bids"]
    print("\nExpected gross and seller costs")
    for key in order:
        bid = report["bids"][key]
        breakdown = "  |  ".join(f"{k} {mean(v)}" for k, v in bid["breakdown_cent_bp"].items())
        print(f"  {key:<{width}}  {breakdown}  |  fixed {dollars(bid['fixed_cost_cents'])}")
    print()
    if not winners:
        print("No bid fits the cash limit in every case.")
        return
    print("Highest funded mean net  " + " / ".join(winners))
    print("\nOwner net by volume case (* exceeds cash)")
    for name, case in report["cases"].items():
        amounts = []
        for key in order:
            flow = report["bids"][key]["by_case"][name]
            flag = "*" if flow["upfront_cents"] > report["cash_cents"] else ""
            amounts.append(f"{key} {dollars(flow['net_cents'])}{flag}")
        print(f"  {name} ({percent(case['probability_bp'])})  " + "  |  ".join(amounts))

    if report["counteroffers"]:
        print("\nLowest price to beat the best funded rival, moving one term at a time")
        for key, offer in report["counteroffers"].items():
            print(f"  {key} vs {' / '.join(offer['rivals'])}  |  current margin {mean(offer['margin_cent_bp'])}")
            for price in offer["prices"]:
                product = price["product"]
                term = f"{product} / {report['units'][product]}" if product else "lump sum"
                threshold = price["first_win_cents"]
                win = dollars(threshold) if threshold is not None else "no winning price in range"
                print(f"    {term}  {win}  (quoted {dollars(price['quoted_cents'])})")

    info = report["cruise"]
    print(f"\nVolume check  |  free signal worth {mean(info['free_gain_cent_bp'])}"
          f"  |  perfect information ceiling {mean(info['perfect_gain_cent_bp'])}")
    print(f"  Highest fee without loss after funding  {dollars(info['max_break_even_fee_cents'])}")
    if info["paid_choices"] is None:
        print(f"  At {dollars(info['fee_cents'])} at least one signal leaves no funded bid.")
    else:
        print(f"  At {dollars(info['fee_cents'])}  |  net change {mean(info['paid_gain_cent_bp'])}")
        for signal, choice in info["paid_choices"].items():
            print(f"    {signal} ({percent(choice['probability_bp'])})  {' / '.join(choice['bids'])}")
    print("Same cut, full payment, one horizon. Excludes taxes, financing and the value of waiting.")
