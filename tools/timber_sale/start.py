"""Where a new user begins: the questions this tool answers, and an interview that sets up a sale."""

from __future__ import annotations

import csv
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

from compare import compare, display
from sale import dollars, label, load, number


TOOL = Path(sys.argv[0])  # as the user typed it, so the commands printed below work from the same place
FOLDER = TOOL.parent if TOOL.name == "__main__.py" else TOOL
CUTOFF = "2026-12-15"
MENU = (
    ("Before you sell", (
        ("Which bid leaves me the most?", "example --cash 150000"),
        ("Is it worth borrowing to take a better bid?", "example --cash 125000 --finance"),
        ("What can I pay for standing timber?",
         "example --cash 125000 --buy Ridge --ask 110000 --min-profit 10000 --max-loss 25000"),
        ("Which tracts can I buy together?",
         "portfolio_example --cash 350000 --portfolio --crew-days 80 --max-loss 20000"),
    )),
    ("While you haul", (
        ("Which mill should each truck go to?", "dispatch_example --dispatch"),
        ("Which loads should I cut next with the cash I have?",
         f"dispatch_example --next-loads {CUTOFF} --budget 3000"),
    )),
    ("After delivery", (
        ("Did the mill pay for every load?", "example --audit Ridge"),
        ("What am I still owed?", f"dispatch_example --collections {CUTOFF}"),
        ("Did a contractor bill me twice?", f"dispatch_example --cost-audit {CUTOFF}"),
        ("Did the job make money?", f"dispatch_example --margins {CUTOFF} --purchases"),
        ("What do I still owe the landowners?", f"dispatch_example --settle {CUTOFF}"),
    )),
)
UNIT = "green_short_ton"
PRODUCTS = (("Sawlog", "Sawlogs"), ("ChipNSaw", "Chip-n-saw"), ("Pulpwood", "Pulpwood"))
CASES = (("Low", "25"), ("Likely", "50"), ("High", "25"))
FORMS = {"1": "lump", "2": "pay_as_cut", "3": "delivered"}


def command(*words):
    words = [str(TOOL), *map(str, words)]
    return "py " + subprocess.list2cmdline(words) if os.name == "nt" else "python3 " + shlex.join(words)


def menu():
    print(f"""Compare timber bids, check a mill's statement and plan loads. Works offline.

Try your own sale. It asks a few questions and takes about five minutes.
  {command("--new", "my-sale")}

Or see an answer on the example files, then put your numbers in a copy of them.""")
    for heading, questions in MENU:
        print(f"\n{heading}")
        for question, words in questions:
            folder, *options = words.split()
            print(f"  {question}\n    {command(FOLDER / folder, *options)}")
    print(f"\nEvery option: {command('--help')}")
    return 0


def explain(error):
    """A missing sheet names its columns and an example to copy. Other messages stand as they are."""
    if not isinstance(error, FileNotFoundError) or not str(error.filename or "").endswith(".csv"):
        return str(error)
    path = Path(error.filename)
    if not path.parent.is_dir():
        return f"there is no folder at {path.parent}"
    for folder in ("example", "dispatch_example", "portfolio_example", "reissue_example"):
        sample = Path(__file__).parent / folder / path.name
        if sample.is_file():
            with sample.open(encoding="utf-8") as stream:
                header = stream.readline().strip()
            return (f"{path.parent} has no {path.name}. Add one that starts with this line:\n  {header}\n"
                    f"For a filled-in copy, see {FOLDER / folder / path.name}")
    return f"{path.parent} has no {path.name}"


def figure(text, places=2):
    """A typed amount as the sheets hold it: $1,400.50 becomes 1400.50."""
    text = text.replace("$", "").strip()
    if re.fullmatch(r"[0-9]{1,3}(?:,[0-9]{3})+(?:\.[0-9]+)?", text):
        text = text.replace(",", "")
    try:
        number(text, places)
    except ValueError:
        raise ValueError(f"expected an amount such as 1400 or 32.50, with up to {places} decimals") from None
    return text


def called(text):
    try:
        return label(text)
    except ValueError:
        raise ValueError("expected a name of up to 64 letters, digits, spaces or . _ / -") from None


def percentage(text):
    text = figure(text.replace("%", ""))
    if number(text) >= 10_000:
        raise ValueError("expected less than 100%")
    return text


def quantities(text):
    parts = [part.rstrip(",") for part in text.split()]
    # 1400,2300,2900 must never pass as one enormous volume.
    if any(part.count(",") > 1 for part in parts):
        raise ValueError("expected spaces between the low, likely and high figures")
    values = [figure(part, 3) for part in parts]
    if len(values) == 1:
        values *= 3
    exact = [number(value, 3) for value in values]
    if len(values) != 3 or exact != sorted(exact):
        raise ValueError("expected one amount, or a low, a likely and a high one in that order")
    return values


def form_of(text):
    if text not in FORMS:
        raise ValueError("expected 1, 2 or 3")
    return FORMS[text]


def ask(question, parse, default=None):
    """Repeats the question until the answer parses. Enter takes the default."""
    while True:
        answer = input(f"{question}{'' if default is None else f' [{default}]'}: ").strip()
        try:
            return parse(answer or default or "")
        except ValueError as error:
            print(f"  Try again: {error}")


def interview(default):
    """Every answer, before anything is written."""
    print("Enter dollars and green short tons. Press Enter to accept a value in [brackets].\n")
    sale = ask("Name of the tract", called, default)
    cash = ask("Cash you can spend before a buyer pays you", figure)

    print("\nHow many tons will be cut? Give one figure, or a low, a likely and a high one such as 1400 2300 2900.")
    tons = {}
    while not tons:
        for product, title in PRODUCTS:
            amounts = ask(f"  {title}", quantities, "0")
            if number(amounts[-1], 3):
                tons[product] = amounts
        if not tons:
            print("  Try again: at least one product needs some tons")

    bids, rates = [], []

    def buyer(text):
        if text or not bids:
            called(text)
        if text in [bid[0] for bid in bids]:
            raise ValueError(f"{text} is already entered")
        return text

    print("\nNow each offer. Press Enter instead of a name once you have entered them all.")
    while bid := ask("\nBuyer", buyer):
        form = ask("  Do they pay (1) one lump sum, (2) by the ton as it's cut, or (3) by the ton at the mill?",
                   form_of)
        lump = ask("  Lump sum", figure) if form == "lump" else ""
        for product, title in PRODUCTS:
            if form == "lump" or product not in tons:
                continue
            price = ask(f"  {title}, price a ton", figure)
            logging = haul = "0"
            if form == "delivered":
                logging = ask(f"  {title}, your logging cost a ton", figure)
                haul = ask(f"  {title}, your haul cost a ton", figure)
            rates.append((sale, bid, product, UNIT, price, logging, haul))
        fixed = ask("  Other costs you pay up front, such as a forester or a survey", figure, "0")
        commission = ask("  Commission, percent of the sale", percentage, "0")
        bids.append((bid, form, lump, fixed, commission))
    return sale, cash, tons, bids, rates


def sheets(sale, tons, bids, rates):
    # One case when every product has a single figure. Three identical cases would only repeat it.
    certain = all(len({number(v, 3) for v in amounts}) == 1 for amounts in tons.values())
    cases = [(1, "Likely", "100")] if certain else [(i, *case) for i, case in enumerate(CASES)]
    return {
        "volumes.csv": ["sale case probability_pct signal product unit quantity".split()] + [
            (sale, case, share, case, product, UNIT, amounts[i])
            for i, case, share in cases for product, amounts in tons.items()],
        "bids.csv": ["sale bid form lump_usd fixed_cost_usd commission_pct".split()] + [(sale, *bid) for bid in bids],
        "rates.csv": ["sale bid product unit price_usd logging_usd haul_usd".split()] + rates,
    }


def advice(report):
    """The comparison in a few sentences."""
    bids, cash = report["bids"], dollars(report["cash_cents"])
    ranked = sorted(bids, key=lambda k: -bids[k]["weighted_net_cent_bp"])
    net = {k: dollars(bids[k]["mean_net_cents"]) for k in ranked}
    upfront = {k: dollars(bids[k]["peak_upfront_cents"]) for k in ranked}
    winners = report["best_funded_bids"]
    if not winners:
        least = min(ranked, key=lambda k: bids[k]["funding_gap_cents"])
        return [f"No bid fits {cash}. {least} comes closest and needs {upfront[least]} before it pays."]
    first = bids[winners[0]]
    if len(winners) > 1:
        lines = [f"{' and '.join(winners)} tie. Each leaves you {net[winners[0]]} on average."]
    else:
        lines = [f"Take {winners[0]}. It leaves you {net[winners[0]]} on average."]
        rivals = [k for k in ranked if k != winners[0] and not bids[k]["funding_gap_cents"]]
        if rivals:
            lead = dollars(first["mean_net_cents"] - bids[rivals[0]]["mean_net_cents"])
            lines.append(f"That is {lead} more than {rivals[0]}, the next bid you can fund.")
    if first["worst_net_cents"] != first["mean_net_cents"]:
        lines.append(f"At worst it leaves {dollars(first['worst_net_cents'])}.")
    for key in ranked:
        if bids[key]["weighted_net_cent_bp"] > first["weighted_net_cent_bp"]:
            lines.append(f"{key} would leave {net[key]}, but you'd need {upfront[key]} before it pays.")
    return lines


def new_sale(folder):
    if folder.exists() and (not folder.is_dir() or any(folder.iterdir())):
        raise ValueError(f"{folder} already exists. Pick a new folder name, or edit the sheets in it")
    try:
        default = label(folder.name)
    except ValueError:
        default = None
    sale, cash, tons, bids, rates = interview(default)
    folder.mkdir(parents=True, exist_ok=True)
    for sheet, lines in sheets(sale, tons, bids, rates).items():
        with (folder / sheet).open("x", encoding="utf-8", newline="") as stream:
            csv.writer(stream, lineterminator="\n").writerows(lines)
    report = compare(*load(folder), number(cash), 0, 0)
    print("\n" + "\n".join(advice(report)) + "\n")
    display(report)
    print(f"\nSaved in {folder}. Edit bids.csv, rates.csv or volumes.csv, then compare again:\n"
          f"  {command(folder, '--cash', cash)}")
    if len(report["cases"]) > 1:
        print("The low, likely and high volumes count 25%, 50% and 25%. Change that in volumes.csv.")
    paid_by_load = [key for key in report["best_funded_bids"] if report["bids"][key]["form"] != "lump"]
    if paid_by_load:
        print(f"Once loads ship, check that {paid_by_load[0]} pays for every one:\n"
              f"  {command(folder, '--audit', paid_by_load[0])}")
    return 0
