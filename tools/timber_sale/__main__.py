"""Offline comparison of supplied timber sale terms."""

import argparse
import csv
import json
from pathlib import Path

from compare import compare, display
from dispatch import Market, display_dispatch, export_dispatch, read_dispatch
from finance import Sale, compare_credit, display_credit
from sale import load, number
from settlement import audit, display_audit, export_exceptions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="sale folder with bids.csv and rates.csv")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--cash", type=number, help="compare volumes.csv with this much USD available")
    mode.add_argument("--audit", metavar="BID", help="check tickets.csv against statement.csv for one bid")
    mode.add_argument("--dispatch", action="store_true", help="route loads.csv under intake.csv limits")
    parser.add_argument("--finance", action="store_true", help="compare credit.csv and payments.csv with --cash")
    parser.add_argument("--statement", type=Path, help="replacement statement file for --audit")
    parser.add_argument("--target", type=number, help="net USD downside benchmark (default 0)")
    parser.add_argument("--cruise-fee", type=number, help="USD paid from cash before bidding (default 0)")
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--json", action="store_true", help="show all line items and exact comparisons")
    output.add_argument("--exceptions-csv", action="store_true", help="export only discrepancies for --audit")
    output.add_argument("--dispatch-csv", action="store_true", help="export the optimized whole-load plan")
    scenario = parser.add_mutually_exclusive_group()
    scenario.add_argument("--closed", metavar="BID", help="export the plan with this mill closed")
    scenario.add_argument("--extra-slot", metavar="BID", help="export the plan with one extra shared slot here")
    args = parser.parse_args()
    checking = args.audit is not None
    if args.finance and (args.cash is None or args.cruise_fee is not None):
        parser.error("--finance requires --cash and cannot include --cruise-fee")
    if args.cash is None and (args.target is not None or args.cruise_fee is not None):
        parser.error("--target and --cruise-fee require --cash")
    if not checking and (args.statement or args.exceptions_csv):
        parser.error("--statement and --exceptions-csv require --audit")
    if args.dispatch_csv and not args.dispatch:
        parser.error("--dispatch-csv requires --dispatch")
    if not args.dispatch_csv and (args.closed is not None or args.extra_slot is not None):
        parser.error("--closed and --extra-slot select a --dispatch-csv scenario")
    try:
        if args.dispatch:
            report = Market(*read_dispatch(args.directory)).report()
            if args.dispatch_csv:
                if args.closed is not None:
                    return export_dispatch(report, "closed", args.closed)
                if args.extra_slot is not None:
                    return export_dispatch(report, "extra_slot", args.extra_slot)
                return export_dispatch(report, "optimal", None)
        elif checking:
            report = audit(args.directory, args.audit, args.statement or args.directory / "statement.csv")
        elif args.finance:
            report = compare_credit(Sale(args.directory, args.cash), args.target or 0)
        else:
            report = compare(*load(args.directory), args.cash, args.target or 0, args.cruise_fee or 0)
    except (ValueError, OSError, csv.Error) as error:
        parser.error(str(error))
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    elif args.dispatch:
        display_dispatch(report)
    elif args.exceptions_csv:
        export_exceptions(report)
    elif checking:
        display_audit(report)
    elif args.finance:
        display_credit(report)
    else:
        display(report)
    if args.dispatch:
        return 0 if report["optimal"]["feasible"] else 1
    if args.finance:
        return 0 if report["best_plans"] else 1
    return 1 if checking and report["exception_count"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
