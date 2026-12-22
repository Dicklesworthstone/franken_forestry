"""The way in: a menu whose commands all run, and an interview that sets up a sale."""

import json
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


def run(*args, answers=(), cwd=ROOT, tool="tools/timber_sale"):
    return subprocess.run([sys.executable, "-BI", str(tool), *map(str, args)], capture_output=True, text=True,
                          cwd=cwd, input="".join(answer + "\n" for answer in answers), timeout=60)


class Menu(unittest.TestCase):
    def test_no_arguments_shows_questions_and_every_command_runs(self):
        shown = run()
        self.assertEqual((shown.returncode, shown.stderr), (0, ""))
        commands = re.findall(r"^    python3 tools/timber_sale (.+)$", shown.stdout, re.MULTILINE)
        self.assertGreaterEqual(len(commands), 11)
        for command in commands:
            with self.subTest(command):
                result = run(*command.split())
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
                    best = shlex.split(re.search(r"Which bid leaves me the most\?\n    (.+)", shown)[1])
                    self.assertEqual(best[:2], ["python3", str(tool)])
                    result = run(*best[2:], tool=best[1], cwd=cwd)
                    self.assertEqual((result.returncode, result.stderr), (0, ""))
                    self.assertIn("Highest funded mean net  Ridge", result.stdout)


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
        again, audit = (shlex.split(line)[2:] for line in re.findall(r"^  python3 .+$", shown, re.MULTILINE))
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
