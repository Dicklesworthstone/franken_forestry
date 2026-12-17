"""Single-cut working capital with dated collections and a single cost draw."""

from dataclasses import asdict, dataclass, replace
import re

from compare import first_win, mean, percent, settle
from sale import BASIS, amount, dollars, label, load, rounded, rows, same_sale


CASH = "Cash"


@dataclass(frozen=True)
class Facility:
    limit_cents: int
    annual_bp: int
    fee_cents: int
    maturity_day: int


def day(row, key, where):
    if not re.fullmatch("[0-9]{1,5}", row[key]):
        raise ValueError(f"{where} expected whole nonnegative {key}")
    return int(row[key])


def read_facilities(directory, sale):
    lines = {CASH: Facility(0, 0, 0, 0)}
    header = "sale facility limit_usd annual_pct fee_usd maturity_day"
    for where, row in rows(directory / "credit.csv", header, allow_empty=True):
        same_sale(row, sale, where)
        name = label(row["facility"])
        if name in lines or name.casefold() == CASH.casefold():
            raise ValueError(f"{where} duplicate or reserved facility")
        limit = amount(row, "limit_usd", where)
        if not limit:
            raise ValueError(f"{where} facility must have positive principal capacity")
        lines[name] = Facility(limit, amount(row, "annual_pct", where), amount(row, "fee_usd", where),
                               day(row, "maturity_day", where))

    return dict(sorted(lines.items()))


def read_payments(directory, sale, bids):
    payments = {name: {} for name in bids}
    for where, row in rows(directory / "payments.csv", "sale bid day share_pct"):
        same_sale(row, sale, where)
        name = row["bid"]
        due, share = day(row, "day", where), amount(row, "share_pct", where)
        if name not in payments or due in payments[name] or not share:
            raise ValueError(f"{where} unknown bid, duplicate receipt day or zero share")
        payments[name][due] = share
    for name, schedule in payments.items():
        if sum(schedule.values()) != BASIS:
            raise ValueError(f"payment shares for {name} must total 100%")
    return payments


def installments(total, schedule):
    """Round cumulative entitlement so even the last cent is paid exactly once."""
    paid = share = 0
    result = {}
    for due, part in sorted(schedule.items()):
        share += part
        through_day = rounded(total * share, BASIS)
        result[due] = through_day - paid
        paid = through_day
    return result


def funded_case(flow, receipts, line, cash, purchase, reservation=0):
    # Both fees must come from cash. The line funds only the remaining bill.
    outlay = flow["upfront_cents"] + purchase
    fee = line.fee_cents + reservation
    need = max(0, outlay + fee - cash)
    gap = max(0, fee - cash, need - line.limit_cents)
    opening = dict(gross_cents=flow["gross_cents"], commission_cents=flow["commission_cents"],
                   operating_cents=flow["upfront_cents"], purchase_cents=purchase, fee_cents=line.fee_cents,
                   cash_gap_cents=gap, required_draw_cents=need)
    if reservation:
        opening["reservation_cents"] = reservation
    if gap:
        return dict(**opening, status="opening_shortfall", net_cents=None, events=[])

    principal = need
    balance = cash + need - outlay - fee
    last = unpaid = interest = 0
    events = []
    # Even if the first payment comes later, test the exact due date first.
    days = set(receipts)
    if principal:
        days.add(line.maturity_day)
    for due in sorted(days):
        payment = receipts.get(due, 0)
        if not payment and (not principal or due != line.maturity_day):
            continue
        charge = rounded(principal * line.annual_bp * (due - last), BASIS * 365)
        last = due
        interest += charge
        unpaid += charge
        service = min(payment, unpaid)
        unpaid -= service
        repaid = min(payment - service, principal)
        principal -= repaid
        released = payment - service - repaid
        balance += released
        events.append(dict(day=due, receipt_cents=payment, accrued_cents=charge,
                           interest_paid_cents=service, principal_paid_cents=repaid,
                           released_cents=released, principal_cents=principal,
                           unpaid_interest_cents=unpaid, cash_cents=balance))
        if due == line.maturity_day and principal + unpaid:
            return dict(**opening, status="maturity_shortfall", net_cents=None, draw_cents=need,
                        interest_cents=interest, maturity_gap_cents=principal + unpaid, events=events)
    return dict(**opening, status="funded", draw_cents=need, interest_cents=interest,
                maturity_gap_cents=0, net_cents=balance - cash, events=events)


def bid_flows(bid, cases, schedule):
    flows = {}
    for key, case in cases.items():
        flow = settle(bid, case)
        receipts = installments(flow["gross_cents"] - flow["commission_cents"], schedule)
        flows[key] = (flow, receipts)
    return flows


def evaluate_flows(flows, weights, line, cash, purchase, target=0, *, reservation=0):
    # A per-unit purchase commits to the same rates across cases, but the
    # amount to fund changes with the wood cut. Never finance the mean.
    results = {k: funded_case(flow, receipts, line, cash,
                              purchase[k] if isinstance(purchase, dict) else purchase, reservation)
               for k, (flow, receipts) in flows.items()}
    failures = {k: s["status"] for k, s in results.items() if s["status"] != "funded"}
    if failures:
        return dict(feasible=False, failures=failures, by_case=results, weighted_net_cent_bp=None)

    def weighted(field):
        return sum(weights[k] * v[field] for k, v in results.items())

    below = sum(weights[k] for k, v in results.items() if v["net_cents"] < target)
    return dict(feasible=True, by_case=results, weighted_net_cent_bp=weighted("net_cents"),
                mean_net_cents=rounded(weighted("net_cents"), BASIS), below_target_bp=below,
                worst_net_cents=min(s["net_cents"] for s in results.values()),
                peak_draw_cents=max(s["draw_cents"] for s in results.values()),
                weighted_interest_cent_bp=weighted("interest_cents"))


class Sale:
    """Same physical cases and invoice schedule for all candidate facilities."""

    def __init__(self, directory, cash):
        self.name, _, self.cases, self.bids = load(directory)
        self.cash = cash
        self.lines = read_facilities(directory, self.name)
        self.schedules = read_payments(directory, self.name, self.bids)
        self.weights = {k: v.weight for k, v in self.cases.items()}
        self.flows = {name: bid_flows(bid, self.cases, self.schedules[name])
                      for name, bid in self.bids.items()}

    def inputs(self):
        return dict(sale=self.name, cash_cents=self.cash,
                    probabilities_bp={k: v.weight for k, v in self.cases.items()},
                    facilities={k: asdict(v) for k, v in self.lines.items()},
                    payment_shares_bp=self.schedules)

    def evaluate(self, bid, line, purchase=0, target=0):
        return evaluate_flows(self.flows[bid], self.weights, line, self.cash, purchase, target)


def last_passing(high, passes):
    """For a monotone cost increase, locate the last eligible whole cent."""
    if not passes(0):
        return None
    low = 0
    while low < high:
        mid = (low + high + 1) // 2
        if passes(mid):
            low = mid
        else:
            high = mid - 1
    return low


def maximum_fee(sale, name, line, baseline):
    # Every extra fee cent reduces cash and can only increase the required
    # principal, interest and unpaid balance under the same payment schedule.
    def passes(fee):
        result = sale.evaluate(name, replace(line, fee_cents=fee))
        return result["feasible"] and result["weighted_net_cent_bp"] >= baseline

    return last_passing(sale.cash, passes)


def compare_credit(sale, target):
    plans = {bid: {k: sale.evaluate(bid, line, target=target) for k, line in sale.lines.items()}
             for bid in sale.bids}
    scores = {(bid, k): plan["weighted_net_cent_bp"] for bid, alternatives in plans.items()
              for k, plan in alternatives.items() if plan["feasible"]}
    baseline = max((v for (_, k), v in scores.items() if k == CASH), default=None)
    best = max(scores.values(), default=None)
    winners = [dict(bid=bid, facility=k) for (bid, k), score in scores.items() if score == best]
    cash_bids = [bid for (bid, k), score in scores.items() if k == CASH and score == baseline]
    for bid, alternatives in plans.items():
        for k, plan in alternatives.items():
            if baseline is not None and k != CASH:
                plan["max_fee_to_match_cash_cents"] = maximum_fee(sale, bid, sale.lines[k], baseline)
    gain = best - baseline if baseline is not None else None
    # A competing fixed cash offer has no draw or rate exposure. Reuse the
    # original sale's strict whole-cent decision rule, now against funded net.
    counteroffers = {}
    for name, bid in sale.bids.items():
        cash_score = scores.get((name, CASH))
        if bid.form == "lump" and cash_score is not None and cash_score < best:
            flows = {k: flow for k, (flow, _) in sale.flows[name].items()}
            counteroffers[name] = first_win(bid, flows, sale.cases, None, best)
    return dict(**sale.inputs(), target_cents=target, plans=plans, cash_bids=cash_bids,
                cash_net_cent_bp=baseline, best_plans=winners, gain_over_cash_cent_bp=gain,
                first_winning_cash_lump_cents=counteroffers)


def failures(plan):
    causes = []
    for key, status in plan["failures"].items():
        result = plan["by_case"][key]
        if status == "opening_shortfall":
            causes.append(f"{key} short {dollars(result['cash_gap_cents'])} upfront")
        else:
            causes.append(f"{key} short {dollars(result['maturity_gap_cents'])} on day {result['events'][-1]['day']}")
    return ", ".join(causes)


def display_credit(report):
    print(f"Sim working capital  |  {report['sale']}  |  available {dollars(report['cash_cents'])}"
          f"  |  target net {dollars(report['target_cents'])}")
    if report["cash_bids"]:
        print(f"Best without credit  {' / '.join(report['cash_bids'])}  {mean(report['cash_net_cent_bp'])}")
    else:
        print("No cash-only bid covers every case.")
    if not report["best_plans"]:
        print("No funded sale covers every case.")
    for choice in report["best_plans"]:
        bid, facility = choice["bid"], choice["facility"]
        plan = report["plans"][bid][facility]
        print(f"Highest mean  {bid} via {facility}  {mean(plan['weighted_net_cent_bp'])}")
        for key, case in plan["by_case"].items():
            delta = ""
            if len(report["cash_bids"]) == 1:
                other = report["cash_bids"][0]
                prior = report["plans"][other][CASH]["by_case"][key]["net_cents"]
                delta = f"  |  change from {other} cash {dollars(case['net_cents'] - prior)}"
            print(f"  {key} ({percent(report['probabilities_bp'][key])})  net {dollars(case['net_cents'])}"
                  f"  |  draw {dollars(case['draw_cents'])}  |  interest {dollars(case['interest_cents'])}{delta}")
    if report["gain_over_cash_cent_bp"] is not None:
        print(f"Gain over cash only  {mean(report['gain_over_cash_cent_bp'])}")
    for bid, price in report["first_winning_cash_lump_cents"].items():
        threshold = dollars(price) if price is not None else "no winning price in range"
        print(f"First cash lump sum to beat this mean  {bid}  {threshold}")
    for bid, alternatives in report["plans"].items():
        print(f"\n{bid}")
        for name, plan in alternatives.items():
            fee = report["facilities"][name]["fee_cents"]
            if name != CASH and fee and plan["feasible"] and plan["peak_draw_cents"] == 0:
                continue  # strictly worse than Cash, retained in JSON
            detail = f"  {name}  |  fee {dollars(fee)}"
            if plan["feasible"]:
                detail += (f"  |  peak draw {dollars(plan['peak_draw_cents'])}"
                           f"  |  mean interest {mean(plan['weighted_interest_cent_bp'])}"
                           f"  |  mean net {mean(plan['weighted_net_cent_bp'])}"
                           f"  |  worst {dollars(plan['worst_net_cents'])}"
                           f"  |  below target {percent(plan['below_target_bp'])}")
            else:
                detail += "  |  " + failures(plan)
            if plan.get("max_fee_to_match_cash_cents") is not None:
                detail += f"  |  fee ceiling vs cash {dollars(plan['max_fee_to_match_cash_cents'])}"
            print(detail)
    print("Fee paid at signing. Interest on actual draws. Collections repay debt first. Nominal USD before tax.")
