"""Offline comparison of supplied timber sale terms."""

import argparse
import csv
import json
from pathlib import Path

from compare import compare, display
from sale import load, number


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="folder with bids.csv, volumes.csv and rates.csv")
    parser.add_argument("--cash", required=True, type=number, help="USD available before payment")
    parser.add_argument("--target", type=number, default=0, help="net USD downside benchmark (default 0)")
    parser.add_argument("--cruise-fee", type=number, default=0, help="USD paid from cash before bidding")
    parser.add_argument("--json", action="store_true", help="show all line items and unrounded comparisons")
    args = parser.parse_args()
    try:
        report = compare(*load(args.directory), args.cash, args.target, args.cruise_fee)
    except (ValueError, OSError, csv.Error) as error:
        parser.error(str(error))
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        display(report)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
