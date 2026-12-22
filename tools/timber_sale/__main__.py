"""Offline comparison of supplied timber sale terms."""

import argparse
import csv
import json
from pathlib import Path
import sys

from compare import compare, display
from costs import audit_costs, display_costs, export_costs
from credit_dispatch import credit_dispatch, display_credit_dispatch
from dispatch import Market, display_dispatch, export_dispatch, read_dispatch
from finance import Sale, compare_credit, display_credit
from load_finance import display_collection_goal, display_financed_loads, display_grace, financed_loads
from margins import display_margins, export_margins, export_tracts, margins
from next_loads import (display_change_goal, display_collections, display_funding, display_next,
                        export_next, export_steps, next_loads)
from owners import display_settlement, export_settlement, settle
from portfolio import Portfolio, days, display_portfolio, display_quotes, export_quotes, export_routes
from purchase import display_purchase, purchase
from quota import display_access, price_quota, price_sorting
from receivables import balances, display_balances, export_queue
from reconciliation import export_corrections
from sale import iso_day, load, number
from settlement import audit, display_audit, export_exceptions
from shift_progress import export_progress
from start import explain, menu, new_sale
from stumpage import compare_stumpage, display_guarantees, display_stumpage, export_guarantees


def main():
    if len(sys.argv) == 1:
        return menu()
    parser = argparse.ArgumentParser(
        description=__doc__, usage="%(prog)s folder [options]   (or no arguments at all for a menu)")
    parser.add_argument("directory", type=Path, help="sale folder or portfolio folder with tracts.csv")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--new", action="store_true",
                      help="answer a few questions to set up and compare your own sale")
    mode.add_argument("--cash", type=number, help="compare volumes.csv with this much USD available")
    mode.add_argument("--audit", metavar="BID", help="check tickets.csv against statement.csv for one bid")
    mode.add_argument("--settle", metavar="YYYY-MM-DD", type=iso_day,
                      help="check signed tract purchases against accepted mill tickets and owner payments")
    mode.add_argument("--cost-audit", metavar="YYYY-MM-DD", type=iso_day,
                      help="check logging and haul bills against accepted deliveries")
    mode.add_argument("--margins", metavar="YYYY-MM-DD", type=iso_day,
                      help="compare contract contribution and cleared receipts after cost reserves by mill")
    mode.add_argument("--dispatch", action="store_true", help="route loads.csv under intake.csv limits")
    mode.add_argument("--next-loads", metavar="YYYY-MM-DD", type=iso_day,
                      help="choose which new loads to harvest after checking purchases and credit")
    parser.add_argument("--resume-from", type=Path, action="append", metavar="ORIGINAL",
                        help="match tickets to the first cash dispatch CSV or full next-load JSON report")
    parser.add_argument("--issued-from", type=Path, action="append", default=[], metavar="REVISION.json",
                        help="count changes from an issued replacement (repeat in date order with --resume-from)")
    parser.add_argument("--max-changes", action="append", metavar="COUNT",
                        help="limit changes to outstanding instructions in the last issued dispatch")
    parser.add_argument("--changes-for", type=number, action="append", metavar="USD",
                        help="fewest changes to reach this shift contribution with current funds")
    spending = parser.add_mutually_exclusive_group()
    spending.add_argument("--budget", type=number, metavar="USD", help="new spending available for --next-loads")
    spending.add_argument("--job-cash", type=number, metavar="USD",
                          help="capital at job start, before earlier receipts and costs, for --next-loads")
    parser.add_argument("--cash-floor", type=number, metavar="USD", help="protect this much cash with --job-cash")
    returns = parser.add_mutually_exclusive_group()
    returns.add_argument("--cover-return", action="append", metavar="RECEIPT",
                         help="protect against any one named cleared receipt returning (repeatable)")
    returns.add_argument("--cover-any-return", action="store_true",
                         help="protect against any one cleared receipt returning at this cutoff")
    parser.add_argument("--cash-by", action="append", nargs=2, metavar=("DAY", "USD"),
                        help="require spendable cash after debt service by this day with --next-loads --finance")
    parser.add_argument("--pay-by", action="append", nargs=2, metavar=("DAY", "USD"), default=[],
                        help="take cash out after debt service on this day (repeat for different days)")
    parser.add_argument("--payout-grace", action="append", type=days, metavar="DAYS",
                        help="compare allowing each --pay-by up to this many extra days (0 to 365)")
    parser.add_argument("--funding-steps", action="store_true",
                        help="price improvements at other budgets for --next-loads")
    parser.add_argument("--collection-steps", action="store_true",
                        help="show due invoice payments that would enable better next loads")
    parser.add_argument("--collect-for", type=number, metavar="USD",
                        help="least collection to earn this much on the next shift after financing")
    parser.add_argument("--collection-cap", action="append", nargs=2, metavar=("BUYER", "USD"), default=[],
                        help="limit new receipts from one buyer for --collection-steps or --collect-for (repeatable)")
    parser.add_argument("--cover-late", action="store_true",
                        help="require repayment with any one mill one day late for --next-loads --finance")
    parser.add_argument("--cover-buyer-late", metavar="DAYS", type=days,
                        help="require repayment if all mills of one buyer pay 1 to DAYS late (1–365)")
    mode.add_argument("--collections", metavar="YYYY-MM-DD", type=iso_day, help="age invoices and reconcile applied cash")
    parser.add_argument("--reconcile", action="store_true", help="match deliveries.csv to invoice_lines.csv")
    parser.add_argument("--purchases", action="store_true", help="include signed purchases in --margins")
    parser.add_argument("--credit-as-of", metavar="YYYY-MM-DD", type=iso_day,
                        help="enforce remaining buyer credit with --dispatch")
    funding = parser.add_mutually_exclusive_group()
    funding.add_argument("--finance", action="store_true",
                         help="compare credit.csv and payments.csv with --cash or --next-loads")
    funding.add_argument("--buy", metavar="BID", help="price standing timber for delivery to this bid")
    funding.add_argument("--portfolio", action="store_true", help="choose competing cuts under one operating budget")
    parser.add_argument("--crew-days", type=days, help="total operating days available to the portfolio")
    parser.add_argument("--stumpage", action="store_true",
                        help="compare fixed asks with per-unit offers in stumpage.csv")
    parser.add_argument("--split-products", action="store_true",
                        help="allow each product to ship separately under the supplied delivered terms")
    parser.add_argument("--sorting-fee", metavar="USD", type=number,
                        help="value one upfront fee for sorting at fixed asks and current quotas")
    parser.add_argument("--cover-closures", action="store_true",
                        help="require a funded reroute after any one mill closes before operations")
    parser.add_argument("--reserve-quota", metavar="USD", type=number,
                        help="value extra_capacity.csv at this one-time cash fee and find the fee limit")
    parser.add_argument("--quotes", action="store_true", help="price fixed asks or --stumpage guarantees individually")
    parser.add_argument("--ask", type=number, help="standing cut price in USD for --buy")
    parser.add_argument("--min-profit", type=number, help="minimum expected USD profit for --buy")
    parser.add_argument("--max-loss", type=number, help="largest permitted USD loss in any purchase case")
    parser.add_argument("--statement", type=Path, help="replacement statement file for --audit")
    parser.add_argument("--target", type=number, help="net USD downside benchmark (default 0)")
    parser.add_argument("--cruise-fee", type=number, help="USD paid from cash before bidding (default 0)")
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--json", action="store_true", help="show all line items and exact comparisons")
    output.add_argument("--exceptions-csv", action="store_true", help="export audit or reconciliation discrepancies")
    output.add_argument("--dispatch-csv", action="store_true", help="export the --dispatch or --next-loads plan")
    output.add_argument("--progress-csv", action="store_true",
                        help="export delivered loads, gross changes and invoice gaps with --resume-from")
    output.add_argument("--changes-csv", action="store_true",
                        help="export only changed instructions for unshipped loads with --resume-from")
    output.add_argument("--steps-csv", action="store_true", help="export funding thresholds for --next-loads")
    output.add_argument("--queue-csv", action="store_true", help="export due invoice parts for --collections")
    output.add_argument("--margins-csv", action="store_true", help="export --margins with one row per mill")
    output.add_argument("--settlement-csv", action="store_true", help="export --settle balances by tract")
    output.add_argument("--tracts-csv", action="store_true", help="export tract and mill costs with --margins --purchases")
    output.add_argument("--quotes-csv", action="store_true", help="export individual portfolio price ceilings")
    output.add_argument("--routes-csv", action="store_true", help="export portfolio routes and contract cash by case")
    scenario = parser.add_mutually_exclusive_group()
    scenario.add_argument("--closed", metavar="BID", help="export the plan with this mill closed")
    scenario.add_argument("--extra-slot", metavar="BID", help="export the plan with one extra shared slot here")
    args = parser.parse_args()
    if args.new:
        others = {key: value for key, value in vars(args).items() if key not in ("directory", "new")}
        if any(value != parser.get_default(key) for key, value in others.items()):
            parser.error("--new takes only a folder name")
        try:
            return new_sale(args.directory)
        except (ValueError, OSError) as error:
            parser.exit(2, f"error: {explain(error)}\n")
        except (EOFError, KeyboardInterrupt):
            print("\nStopped. Nothing was saved.", file=sys.stderr)
            return 130
    checking = args.audit is not None
    buying = args.buy is not None
    hurdles = (args.ask, args.min_profit, args.max_loss)
    if args.stumpage and (not args.portfolio or args.reserve_quota is not None or args.sorting_fee is not None):
        parser.error("--stumpage requires --portfolio without package fees")
    if args.split_products and not args.portfolio:
        parser.error("--split-products requires --portfolio")
    if args.sorting_fee is not None and (not args.split_products or args.reserve_quota is not None
                                         or args.quotes or args.quotes_csv):
        parser.error("--sorting-fee requires --split-products without quotes or --reserve-quota")
    if args.routes_csv and (not args.portfolio or args.quotes):
        parser.error("--routes-csv requires --portfolio without --quotes")
    if args.cover_closures and not args.portfolio:
        parser.error("--cover-closures requires --portfolio")
    if args.reserve_quota is not None and (not args.portfolio or args.quotes or args.quotes_csv):
        parser.error("--reserve-quota compares capacity at fixed asks and requires --portfolio without quotes")
    if not args.portfolio and (args.crew_days is not None or args.quotes or args.quotes_csv):
        parser.error("--crew-days, --quotes and --quotes-csv require --portfolio")
    if args.portfolio:
        if args.cash is None or args.crew_days is None or args.max_loss is None:
            parser.error("--portfolio requires --cash, --crew-days and --max-loss")
        if any(x is not None for x in (args.ask, args.min_profit, args.target, args.cruise_fee)):
            parser.error("--portfolio reads asks from tracts.csv and compares against passing")
    elif buying:
        if args.cash is None or None in hurdles:
            parser.error("--buy requires --cash, --ask, --min-profit and --max-loss")
        if args.target is not None or args.cruise_fee is not None:
            parser.error("--target and --cruise-fee cannot be used with --buy")
    elif any(x is not None for x in hurdles):
        parser.error("--ask, --min-profit and --max-loss require --buy")
    if args.finance and ((args.cash is None and not args.next_loads) or args.cruise_fee is not None):
        parser.error("--finance requires --cash or --next-loads and cannot include --cruise-fee")
    if args.cash is None and (args.target is not None or args.cruise_fee is not None):
        parser.error("--target and --cruise-fee require --cash")
    if args.reconcile and not (args.collections or args.credit_as_of):
        parser.error("--reconcile requires --collections or --dispatch with --credit-as-of")
    if not checking and args.statement:
        parser.error("--statement requires --audit")
    if args.exceptions_csv and not (checking or args.cost_audit or (args.collections and args.reconcile)):
        parser.error("--exceptions-csv requires --audit, --cost-audit or --collections with --reconcile")
    if bool(args.next_loads) != (args.budget is not None or args.job_cash is not None):
        parser.error("supply --next-loads with either --budget or --job-cash")
    if args.resume_from and not args.next_loads:
        parser.error("--resume-from requires --next-loads")
    if args.resume_from:
        if len(args.resume_from) != 1:
            parser.error("give --resume-from once and use --issued-from for later revisions")
        args.resume_from = args.resume_from[0]
    if args.issued_from and not args.resume_from:
        parser.error("--issued-from requires --resume-from")
    if args.progress_csv and not args.resume_from:
        parser.error("--progress-csv requires --resume-from")
    if (args.changes_csv or args.max_changes) and not args.resume_from:
        parser.error("--changes-csv and --max-changes require --resume-from")
    if args.max_changes:
        value = args.max_changes[0]
        if len(args.max_changes) != 1 or not value.isascii() or not value.isdigit() or len(value) > 3:
            parser.error("give --max-changes once as a whole count from 0 to 200")
        args.max_changes = int(value)
    if args.cash_floor is not None and args.job_cash is None:
        parser.error("--cash-floor requires --job-cash")
    if (args.cover_return or args.cover_any_return) and not args.next_loads:
        parser.error("receipt return coverage requires --next-loads")
    if args.cash_by and not (args.next_loads and args.finance):
        parser.error("--cash-by requires --next-loads with --finance")
    if args.pay_by and not (args.next_loads and args.finance):
        parser.error("--pay-by requires --next-loads with --finance")
    steps = args.funding_steps or args.steps_csv
    dispatch_output = args.dispatch_csv or args.changes_csv
    if args.changes_for is not None:
        if len(args.changes_for) != 1 or not args.resume_from or dispatch_output or args.steps_csv or args.progress_csv:
            parser.error("give --changes-for once with --resume-from and text or JSON output")
        args.changes_for = args.changes_for[0]
    if args.payout_grace is not None:
        if not args.pay_by or dispatch_output or args.progress_csv:
            parser.error("--payout-grace requires --pay-by and text or JSON output")
        if len(args.payout_grace) != 1 or args.payout_grace[0] > 365:
            parser.error("give --payout-grace once with 0 to 365 days")
        args.payout_grace = args.payout_grace[0]
    if args.collection_steps and (not args.next_loads or dispatch_output or args.steps_csv or args.finance):
        parser.error("--collection-steps requires --next-loads without finance or CSV export")
    if args.collect_for is not None and (not args.next_loads or not args.finance or dispatch_output):
        parser.error("--collect-for requires --next-loads with --finance and no CSV export")
    if args.collection_cap and not (args.collection_steps or args.collect_for is not None):
        parser.error("--collection-cap requires --collection-steps or --collect-for")
    if args.cover_late and not (args.next_loads and args.finance):
        parser.error("--cover-late requires --next-loads with --finance")
    if args.cover_buyer_late is not None:
        if not (args.next_loads and args.finance):
            parser.error("--cover-buyer-late requires --next-loads with --finance")
        if not 1 <= args.cover_buyer_late <= 365:
            parser.error("--cover-buyer-late requires 1 to 365 days")
    if steps and (not args.next_loads or dispatch_output or args.finance):
        parser.error("funding steps require --next-loads without --dispatch-csv or --finance")
    if args.dispatch_csv and not (args.dispatch or args.next_loads):
        parser.error("--dispatch-csv requires --dispatch or --next-loads")
    if args.queue_csv and not args.collections:
        parser.error("--queue-csv requires --collections")
    if args.margins_csv and not args.margins:
        parser.error("--margins-csv requires --margins")
    if args.settlement_csv and not args.settle:
        parser.error("--settlement-csv requires --settle")
    if args.purchases and (not args.margins or args.margins_csv):
        parser.error("--purchases requires --margins, use --tracts-csv for the purchase breakdown")
    if args.tracts_csv and not args.purchases:
        parser.error("--tracts-csv requires --margins and --purchases")
    if args.credit_as_of and (not args.dispatch or args.closed is not None or args.extra_slot is not None):
        parser.error("--credit-as-of requires --dispatch without --closed or --extra-slot")
    if not (args.dispatch_csv and args.dispatch) and (args.closed is not None or args.extra_slot is not None):
        parser.error("--closed and --extra-slot select a --dispatch-csv scenario")
    try:
        if args.dispatch and any((args.directory / name).exists()
                                 for name in ("load_tickets.csv", "in_transit.csv", "rejections.csv", "intake_changes.csv")):
            parser.error("shift progress present, use --next-loads with --resume-from to avoid repeat dispatch")
        if args.next_loads:
            caps = {}
            for buyer, amount in args.collection_cap:
                if buyer in caps:
                    parser.error(f"duplicate --collection-cap for {buyer}")
                caps[buyer] = number(amount)
            funds = dict(job_cash=args.job_cash, cash_floor=args.cash_floor, collection_caps=caps,
                         cover_returns="any" if args.cover_any_return else args.cover_return,
                         changes_for=args.changes_for,
                         resume_from=args.resume_from, max_changes=args.max_changes, issued_from=args.issued_from)
            if args.finance:
                def dated(option, day, usd):
                    if not (day.isascii() and day.isdecimal() and 1 <= len(day) <= 5):
                        parser.error(f"{option} requires a whole day from 0 through 99999")
                    return int(day), number(usd)

                if args.cash_by and len(args.cash_by) != 1:
                    parser.error("supply only one --cash-by deadline")
                deadline = dated("--cash-by", *args.cash_by[0]) if args.cash_by else None
                payouts = [dated("--pay-by", *pair) for pair in args.pay_by]
                report = financed_loads(args.directory, args.next_loads, args.budget, args.cover_late, args.collect_for,
                                        buyer_days=args.cover_buyer_late or 0, deadline=deadline, payouts=payouts,
                                        grace=args.payout_grace, **funds)
            else:
                report = next_loads(args.directory, args.next_loads, args.budget,
                                    funding=steps, collections=args.collection_steps, **funds)
            if args.steps_csv:
                return export_steps(report)
            if args.progress_csv:
                return export_progress(report)
            if dispatch_output:
                return export_next(report, changes_only=args.changes_csv)
        elif args.credit_as_of:
            report = credit_dispatch(args.directory, args.credit_as_of,
                                     current_only=args.dispatch_csv, reconcile=args.reconcile)
            if args.dispatch_csv:
                return export_dispatch(report, "optimal", None)
        elif args.dispatch:
            report = Market(*read_dispatch(args.directory)).report()
            if args.dispatch_csv:
                if args.closed is not None:
                    return export_dispatch(report, "closed", args.closed)
                if args.extra_slot is not None:
                    return export_dispatch(report, "extra_slot", args.extra_slot)
                return export_dispatch(report, "optimal", None)
        elif args.settle:
            report = settle(args.directory, args.settle)
        elif args.cost_audit:
            report = audit_costs(args.directory, args.cost_audit)
        elif args.margins:
            report = margins(args.directory, args.margins, purchases=args.purchases)
        elif args.collections:
            report = balances(args.directory, args.collections, reconcile=args.reconcile)
        elif checking:
            report = audit(args.directory, args.audit, args.statement or args.directory / "statement.csv")
        elif args.portfolio:
            book = Portfolio(args.directory, args.cash, args.crew_days, args.max_loss,
                             args.cover_closures, args.split_products)
            if args.stumpage:
                report = compare_stumpage(book, args.directory, quotes=args.quotes or args.quotes_csv)
            elif args.sorting_fee is not None:
                report = price_sorting(book, args.sorting_fee)
            elif args.reserve_quota is not None:
                report = price_quota(book, args.directory, args.reserve_quota)
            else:
                report = book.compare(quotes=args.quotes or args.quotes_csv)
            if args.routes_csv:
                return export_routes(book, report)
        elif buying:
            report = purchase(Sale(args.directory, args.cash), args.buy, *hurdles)
        elif args.finance:
            report = compare_credit(Sale(args.directory, args.cash), args.target or 0)
        else:
            report = compare(*load(args.directory), args.cash, args.target or 0, args.cruise_fee or 0)
    except (ValueError, OSError, csv.Error) as error:
        parser.exit(2, f"error: {explain(error)}\n")
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    elif args.next_loads and args.finance:
        display_financed_loads(report)
        if args.collect_for is not None:
            display_collection_goal(report)
        if args.payout_grace is not None:
            display_grace(report["payout_grace"])
    elif args.next_loads:
        display_next(report)
        if steps:
            display_funding(report)
        if args.collection_steps:
            display_collections(report)
    elif args.credit_as_of:
        display_credit_dispatch(report)
    elif args.dispatch:
        display_dispatch(report)
    elif args.queue_csv:
        export_queue(report)
    elif args.settlement_csv:
        export_settlement(report)
    elif args.settle:
        display_settlement(report)
    elif args.tracts_csv:
        export_tracts(report)
    elif args.margins_csv:
        export_margins(report)
    elif args.margins:
        display_margins(report)
    elif args.cost_audit:
        if args.exceptions_csv:
            export_costs(report)
        else:
            display_costs(report)
    elif args.collections and args.exceptions_csv:
        export_corrections(report)
    elif args.collections:
        display_balances(report)
    elif args.exceptions_csv:
        export_exceptions(report)
    elif checking:
        display_audit(report)
    elif args.stumpage and args.quotes_csv:
        export_guarantees(report)
    elif args.stumpage:
        display_stumpage(report)
        if args.quotes:
            display_guarantees(report)
    elif args.quotes_csv:
        export_quotes(report)
    elif args.reserve_quota is not None or args.sorting_fee is not None:
        display_access(report)
    elif args.portfolio:
        display_portfolio(report)
        if args.quotes:
            display_quotes(report)
    elif buying:
        display_purchase(report)
    elif args.finance:
        display_credit(report)
    else:
        display(report)
    if args.dispatch:
        return 0 if report["optimal"]["feasible"] else 1
    if args.next_loads:
        if args.changes_for is not None and not args.json:
            display_change_goal(report["change_goal"])
        return int(report["best"] is None)
    if args.reconcile:
        return int(bool(report["reconciliation"]["exception_count"]))
    if args.finance:
        return 0 if report["best_plans"] else 1
    if buying:
        return 1 if report["highest_ceiling_cents"] is None else 0
    return 1 if (checking or args.cost_audit or args.margins or args.settle) and report["exception_count"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
