"""The way in: a menu whose commands all run, and an interview that sets up a sale."""

import csv
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
TOOL = ROOT / "tools" / "timber_sale"
# The bundled Pine40 sale, answered at the keyboard.
VOLUMES = ["1,400 2,300 2,900", "800 1200 1500", "1500, 1600, 2100"]
OAK = ["Oak", "1", "$110,000", "1000", "5%"]
CREEK = ["Creek", "2", "32", "19", "8", "1200", "3"]
RIDGE = ["Ridge", "3", "59", "13", "9", "44", "12", "8", "29", "12", "8", "4200", "2"]


def printed(text, indent=4):
    """The commands the tool printed, split the way this system's shell splits them."""
    python = "py" if os.name == "nt" else "python3"
    lines = re.findall(rf"^ {{{indent}}}{python} (.+)$", text, re.MULTILINE)
    if os.name == "nt":
        return [[word.strip('"') for word in shlex.split(line, posix=False)] for line in lines]
    return [shlex.split(line) for line in lines]


def run(*args, answers=(), cwd=ROOT, tool="tools/timber_sale"):
    return subprocess.run([sys.executable, "-BI", str(tool), *map(str, args)], capture_output=True, text=True,
                          cwd=cwd, input="".join(answer + "\n" for answer in answers), timeout=60)


class Menu(unittest.TestCase):
    def test_no_arguments_shows_questions_and_every_command_runs(self):
        shown = run()
        self.assertEqual((shown.returncode, shown.stderr), (0, ""))
        commands = printed(shown.stdout)
        self.assertGreaterEqual(len(commands), 11)
        for tool, *command in commands:
            with self.subTest(command):
                self.assertEqual(Path(tool), Path("tools/timber_sale"))
                result = run(*command)
                # 1 reports a discrepancy the example contains. 2 would be a broken command.
                self.assertIn(result.returncode, (0, 1), result.stderr)
                self.assertFalse(result.stderr)
                self.assertTrue(result.stdout)

    def test_an_unpacked_copy_prints_commands_that_work_where_it_is(self):
        with tempfile.TemporaryDirectory() as tmp:
            downloads = Path(tmp) / "My Downloads"
            shutil.copytree(TOOL, downloads / "timber_sale", ignore=shutil.ignore_patterns("__pycache__"))
            copy = downloads / "timber_sale"
            for tool, cwd in (("timber_sale", downloads), (copy, ROOT), (".", copy)):
                with self.subTest(tool):
                    shown = run(tool=tool, cwd=cwd).stdout
                    best, = printed(re.search(r"Which bid leaves me the most\?\n(.+)", shown)[1])
                    self.assertEqual(best[0], str(tool))
                    result = run(*best[1:], tool=best[0], cwd=cwd)
                    self.assertEqual((result.returncode, result.stderr), (0, ""))
                    self.assertIn("Highest funded mean net  Ridge", result.stdout)


class Readme(unittest.TestCase):
    # Runs the tool and lists the sheets it opened.
    WATCH = """
import runpy, sys
def hook(event, args):
    if event == "open" and str(args[0]).endswith(".csv"):
        print("opened", args[0], file=sys.stderr)
sys.addaudithook(hook)
sys.argv = sys.argv[1:]
runpy.run_path(sys.argv[0], run_name="__main__")
"""

    def test_the_sheet_table_matches_what_each_question_opens(self):
        text = (TOOL / "README.md").read_text(encoding="utf-8")
        sheets = {}
        for question, cell in re.findall(r"^\| (.+\?) \| (.+) \|$", text, re.MULTILINE):
            named = set(re.findall(r"`(\w+\.csv)`", cell))
            if "same three" in cell:
                named |= sheets["Which bid leaves me the most?"]
            if "the last three" in cell:
                named |= set().union(*list(sheets.values())[-3:])
            for other, theirs in sheets.items():
                if other in cell:
                    named |= theirs
            sheets[question] = named
        menu = [(question, printed(line)[0])
                for question, line in re.findall(r"^  (.+\?)\n(    .+)$", run().stdout, re.MULTILINE)]
        self.assertEqual({question for question, _ in menu}, set(sheets))
        for question, command in menu:
            with self.subTest(question):
                watched = subprocess.run([sys.executable, "-B", "-c", self.WATCH, *command],
                                         capture_output=True, text=True, cwd=ROOT, timeout=60)
                opened = {Path(line).name for line in re.findall(r"^opened (.+)$", watched.stderr, re.MULTILINE)}
                self.assertEqual(opened, sheets[question])


class Spreadsheets(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        shutil.copytree(TOOL, self.root / "timber_sale", ignore=shutil.ignore_patterns("__pycache__"))

    def run_copy(self, command):
        return subprocess.run([sys.executable, "-BI", *command], capture_output=True, text=True, cwd=self.root,
                              timeout=60)

    @staticmethod
    def excel(value):
        day = re.fullmatch(r"([0-9]{4})-([0-9]{2})-([0-9]{2})", value)
        return f"{int(day[2])}/{int(day[3])}/{day[1]}" if day else value

    def test_every_question_reads_sheets_that_excel_saved(self):
        commands = printed(self.run_copy(["timber_sale"]).stdout)
        before = [self.run_copy(c) for c in commands]
        dates = 0
        for path in (self.root / "timber_sale").rglob("*.csv"):
            with path.open(encoding="utf-8", newline="") as stream:
                sheet = list(csv.reader(stream))
            saved = [[self.excel(v) for v in row] for row in sheet]
            dates += saved != sheet
            blank = [""] * len(sheet[0])
            path.write_bytes(("\ufeff" + "".join(",".join([*r, ""]) + "\r\n" for r in [*saved, blank, blank])).encode())
        self.assertGreater(dates, 5)
        self.assertEqual(len(commands), 11)
        for command, old in zip(commands, before):
            with self.subTest(command):
                new = self.run_copy(command)
                self.assertTrue(old.stdout)
                self.assertEqual((new.returncode, new.stdout, new.stderr), (old.returncode, old.stdout, ""))

    def test_a_sheet_that_is_really_wrong_is_still_refused(self):
        example = self.root / "timber_sale" / "dispatch_example"
        for sheet, old, new, message in [
                ("invoices.csv", "2026-10-01", "13/1/2026", "a date as YYYY-MM-DD or month/day/year, got '13/1/2026'"),
                ("invoices.csv", "2026-10-01", "2/30/2026", "got '2/30/2026'"),
                ("invoices.csv", "2026-10-01", "10/1/99", "got '10/1/99'"),
                ("bids.csv", "\n", ",7\n", "bids.csv needs header sale,bid,form"),
                ("buyers.csv", "\n", "\nJob7,Mill\n", "buyers.csv line 2 has 2 columns, expected 5"),
                ("buyers.csv", ",0\n", ",0,\n", "columns, expected 5")]:
            with self.subTest(new):
                path = example / sheet
                original = path.read_text()
                self.assertIn(old, original)
                path.write_text(original.replace(old, new, 1))
                r = self.run_copy(["timber_sale", "timber_sale/dispatch_example", "--collections", "2026-10-15"])
                path.write_text(original)
                self.assertEqual(r.returncode, 2, r.stdout)
                self.assertIn(message, r.stderr)


class Mistakes(unittest.TestCase):
    def test_a_wrong_option_shows_the_mistake_and_not_every_flag(self):
        for args, message in ((["--audit", "Ridge", "--jsn"], "error: unrecognized arguments: --jsn"),
                              (["--buy", "Ridge"], "error: one of the arguments --new --cash"),
                              (["--cash", "150000", "--portfolio"], "error: --portfolio requires --cash, --crew-days")):
            with self.subTest(args):
                result = run("tools/timber_sale/example", *args)
                self.assertEqual((result.returncode, result.stdout), (2, ""))
                usage, error = result.stderr.splitlines()
                self.assertIn("no arguments at all for a menu", usage)
                self.assertIn(message, error)
        shown = run("--help").stdout
        for flag in ("--new", "--audit", "--next-loads", "--quotes-csv"):
            self.assertIn(f"\n  {flag}", shown)


class Interview(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.folder = Path(tmp.name) / "Pine40"

    def new(self, *answers):
        return run("--new", self.folder, answers=answers)

    def report(self, folder, cash):
        result = run(folder, "--cash", cash, "--json")
        self.assertEqual(result.returncode, 0, result.stderr)
        return json.loads(result.stdout)

    def test_answers_reproduce_the_example_sale(self):
        result = self.new("", "$150,000", *VOLUMES, *OAK, *CREEK, *RIDGE, "")
        self.assertEqual((result.returncode, result.stderr), (0, ""))
        self.assertIn("Take Ridge. It leaves you $116,979.50 on average.\n"
                      "That is $13,479.50 more than Oak, the next bid you can fund.\n"
                      "At worst it leaves $77,074.00.\n", result.stdout)
        for cash in ("150000", "125000"):
            ours, example = self.report(self.folder, cash), self.report(TOOL / "example", cash)
            # The example calls the middle case Base, and its cruise can't tell Base from High.
            del ours["cruise"], example["cruise"]
            for report in (ours, example):
                for case in report["cases"].values():
                    del case["signal"]
            self.assertEqual(json.loads(json.dumps(ours).replace('"Likely"', '"Base"')), example)

    def test_a_better_bid_you_cannot_fund_is_named(self):
        result = self.new("", "125000", *VOLUMES, *OAK, *RIDGE, "")
        self.assertIn("Take Oak. It leaves you $103,500.00 on average.\n"
                      "Ridge would leave $116,979.50, but you'd need $140,000.00 before it pays.\n", result.stdout)
        none = run("--new", self.folder.with_name("tight"), answers=["", "500", *VOLUMES, *OAK, *RIDGE, ""])
        self.assertEqual(none.returncode, 0)
        self.assertIn("No bid fits $500.00. Oak comes closest and needs $1,000.00 before it pays.", none.stdout)

    def advice(self, cash, tons, *bids):
        """What the interview says above the full table, for one product."""
        folder = self.folder.with_name(f"Tract{len(list(self.folder.parent.iterdir()))}")
        result = run("--new", folder, answers=["", cash, tons, "0", "0", *(a for bid in bids for a in bid), ""])
        self.assertEqual((result.returncode, result.stderr), (0, ""))
        return result.stdout.split("\nBuyer: \n")[1].split("\n\nSim timber sale")[0].splitlines(), result.stdout

    def test_a_bid_that_makes_no_money_is_never_recommended(self):
        mill, oak = ["Mill", "3", "20", "15", "9", "0", "0"], ["Oak", "1", "100", "500", "0"]
        good = ["Ridge", "3", "60", "15", "9", "0", "0"]
        no = "No bid you can fund makes money. "
        for cash, bids, expected in (
            ("50000", [mill], [no + "Mill loses $4,000.00 on average."]),
            ("50000", [mill, oak], [no + "Oak loses the least, $400.00 on average."]),
            ("50000", [["Mill", "3", "24", "15", "9", "0", "0"]], [no + "Mill breaks even on average."]),
            ("50000", [oak, ["Elm", *oak[1:]]], [no + "Elm and Oak each lose $400.00 on average."]),
            ("50000", [["Oak", "1", "5", "5", "0"], ["Elm", "1", "5", "5", "0"]],
             [no + "Elm and Oak each break even on average."]),
            ("600", [oak, good], [no + "Oak loses $400.00 on average.",
                                  "Ridge would leave $36,000.00, but you'd need $24,000.00 before it pays."]),
            ("5", [mill], ["No bid fits $5.00. Mill comes closest and needs $24,000.00 before it pays.",
                           "It loses $4,000.00 on average."]),
        ):
            with self.subTest(expected):
                lines, shown = self.advice(cash, "1000", *bids)
                self.assertEqual(lines, expected)
                self.assertNotIn("Once loads ship", shown)

    def test_a_lead_or_a_net_under_a_cent_is_not_called_zero(self):
        # Pays $10.00, $10.00 and $10.01. The last case counts a quarter, so the lead is a quarter of a cent.
        cut = ["Cut", "2", "10", "0", "0"]
        lines, _ = self.advice("500", "1 1 1.001", ["Flat", "1", "10", "0", "0"], cut)
        self.assertEqual(lines, ["Take Cut. It leaves you $10.00 on average.",
                                 "That is less than a cent more than Flat, the next bid you can fund.",
                                 "At worst it leaves $10.00."])
        lines, _ = self.advice("500", "1 1 1.001", ["Cut", "2", "10", "10", "0"])
        self.assertEqual(lines, ["Take Cut. It leaves you less than a cent on average.", "At worst it breaks even."])

    def test_tied_bids_each_show_their_worst_case(self):
        flat, cut = ["Flat", "1", "20000", "0", "0"], ["Cut", "2", "20", "0", "0"]
        lines, _ = self.advice("500", "500 1000 1500", flat, cut)
        self.assertEqual(lines, ["Cut and Flat tie. Each leaves you $20,000.00 on average.",
                                 "At worst Cut leaves $10,000.00 and Flat leaves $20,000.00."])
        lines, _ = self.advice("500", "500 1000 1500", cut, ["Elm", *cut[1:]], ["Ash", *cut[1:]])
        self.assertEqual(lines, ["Ash, Cut and Elm tie. Each leaves you $20,000.00 on average.",
                                 "At worst each leaves $10,000.00."])
        lines, _ = self.advice("50000", "500 1000 1500", ["Cut", "2", "20", "15000", "0"])
        self.assertEqual(lines, ["Take Cut. It leaves you $5,000.00 on average.", "At worst it loses $5,000.00."])

    def test_a_sign_inside_a_number_is_asked_again(self):
        result = self.new("", "1$50000", "$$5", "5$", "$ 50,000", "$1000", "10%00", "1000", "0", "0",
                          "Oak", "1", "9$0000", "90000", "5%", "0", "$5", "5%%", "%5", "5 %", "")
        self.assertEqual((result.returncode, result.stderr), (0, ""))
        self.assertEqual(result.stdout.count("Try again"), 10)
        self.assertIn("Take Oak. It leaves you $85,500.00 on average.", result.stdout)

    def test_bad_answers_are_asked_again(self):
        result = self.new("bad,name", "Hill Tract", "lots", "150000",
                          "1400,2300,2900", "2900 1400", "2900 2300 1400", "1000", "0", "0",
                          "", "Oak", "4", "1", "1,10", "90000", "", "100", "5",
                          "Oak", "Elm", "2", "95", "", "", "")
        self.assertEqual((result.returncode, result.stderr), (0, ""))
        self.assertEqual(result.stdout.count("Try again"), 10)
        report = self.report(self.folder, "150000")
        self.assertEqual(report["sale"], "Hill Tract")
        # One figure for each product is one certain case.
        self.assertEqual(list(report["cases"].values()),
                         [{"probability_bp": 10000, "quantity_thousandths": {"Sawlog": 1000000}, "signal": "Likely"}])
        self.assertEqual({k: v["mean_net_cents"] for k, v in report["bids"].items()}, {"Oak": 8550000, "Elm": 9500000})

    def test_stopping_writes_nothing(self):
        result = self.new("", "150000", *VOLUMES, *OAK, "Creek", "2")
        self.assertEqual(result.returncode, 130)
        self.assertIn("Nothing was saved", result.stderr)
        self.assertFalse(self.folder.exists())

    def test_an_existing_folder_is_left_alone(self):
        self.folder.mkdir()
        (self.folder / "bids.csv").write_text("mine\n")
        result = self.new("")
        self.assertEqual(result.returncode, 2)
        self.assertIn("already exists", result.stderr)
        self.assertEqual([p.name for p in self.folder.iterdir()], ["bids.csv"])
        self.assertEqual((self.folder / "bids.csv").read_text(), "mine\n")

    def test_the_next_step_says_which_sheet_it_needs(self):
        self.folder = self.folder.with_name("Hill Tract")
        shown = self.new("", "150000", *VOLUMES, *OAK, *RIDGE, "").stdout
        again, audit = (command[1:] for command in printed(shown, indent=2))
        self.assertEqual(run(*again).returncode, 0)
        self.assertEqual(audit, [str(self.folder), "--audit", "Ridge"])
        for sheet, line in (("tickets.csv", "Hill Tract,Ridge,S-101,Sawlog,green_short_ton,25\n"),
                            ("statement.csv", "Hill Tract,Ridge,S-101,Sawlog,green_short_ton,24,59,1416\n")):
            missing = run(*audit)
            self.assertEqual((missing.returncode, missing.stdout), (2, ""))
            self.assertNotIn("usage:", missing.stderr)
            self.assertIn(f"has no {sheet}. Add one that starts with this line:", missing.stderr)
            self.assertTrue((ROOT / re.search(r"see (.+)$", missing.stderr)[1]).is_file())
            # Following the message is enough to get past it.
            header = missing.stderr.splitlines()[1].strip()
            (self.folder / sheet).write_text(header + "\n" + line)
        checked = run(*audit)
        self.assertEqual((checked.returncode, checked.stderr), (1, ""))
        self.assertIn("S-101  $59.00  |  quantity $59.00", checked.stdout)

    def test_a_missing_folder_is_named(self):
        result = run(self.folder, "--cash", "5")
        self.assertEqual((result.returncode, result.stderr), (2, f"error: there is no folder at {self.folder}\n"))

    def test_other_options_are_refused(self):
        for extra in (["--json"], ["--target", "100"], ["--finance"]):
            with self.subTest(extra):
                result = run("--new", self.folder, *extra)
                self.assertEqual(result.returncode, 2)
                self.assertFalse(self.folder.exists())


if __name__ == "__main__":
    unittest.main()
