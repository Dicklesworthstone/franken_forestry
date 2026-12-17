"""Offline comparison of supplied timber sale terms."""

import argparse
import csv
import json
from pathlib import Path

from compare import compare, display
from sale import load, number
from settlement import audit, display_audit, export_exceptions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="sale folder with bids.csv and rates.csv")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--cash", type=number, help="compare volumes.csv with this much USD available")
    mode.add_argument("--audit", metavar="BID", help="check tickets.csv against statement.csv for one bid")
    parser.add_argument("--statement", type=Path, help="replacement statement file for --audit")
    parser.add_argument("--target", type=number, help="net USD downside benchmark (default 0)")
    parser.add_argument("--cruise-fee", type=number, help="USD paid from cash before bidding (default 0)")
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--json", action="store_true", help="show all line items and exact comparisons")
    output.add_argument("--exceptions-csv", action="store_true", help="export only discrepancies for --audit")
    args = parser.parse_args()
    checking = args.audit is not None
    if checking and (args.target is not None or args.cruise_fee is not None):
        parser.error("--target and --cruise-fee require --cash")
    if not checking and (args.statement or args.exceptions_csv):
        parser.error("--statement and --exceptions-csv require --audit")
    try:
        if checking:
            report = audit(args.directory, args.audit, args.statement or args.directory / "statement.csv")
        else:
            report = compare(*load(args.directory), args.cash, args.target or 0, args.cruise_fee or 0)
    except (ValueError, OSError, csv.Error) as error:
        parser.error(str(error))
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    elif args.exceptions_csv:
        export_exceptions(report)
    elif checking:
        display_audit(report)
    else:
        display(report)
    return 1 if checking and report["exception_count"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
