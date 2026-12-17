"""Check invoice aging and released credit through public commands on private copies."""

import csv
from decimal import Decimal
from io import StringIO
from itertools import product
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


TOOL = Path(__file__).resolve().parents[1] / "tools" / "timber_sale"
DAY = "2026-12-15"


class Books(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name) / "one sale"
        self.reset()

    def reset(self):
        shutil.copytree(TOOL / "dispatch_example", self.folder, dirs_exist_ok=True)

    def edit(self, sheet, old, new):
        path = self.folder / (sheet + ".csv")
        text = path.read_text()
        self.assertIn(old, text)
        path.write_text(text.replace(old, new))

    def append(self, sheet, row):
        with (self.folder / (sheet + ".csv")).open("a") as out:
            out.write(row + "\n")

    def reverse(self, *sheets):
        for sheet in sheets:
            path = self.folder / (sheet + ".csv")
            header, *rows = path.read_text().splitlines()
            path.write_text("\n".join([header, *reversed(rows)]) + "\n")

    def cli(self, *args, status=0):
        result = subprocess.run([sys.executable, "-BI", str(TOOL), str(self.folder), *args],
                                capture_output=True, text=True, cwd=self.folder)
        self.assertEqual(result.returncode, status, result.stderr + result.stdout[:450])
        self.assertNotIn("Traceback", result.stderr)
        if status == 2 or (status and "--dispatch-csv" in args):
            self.assertFalse(result.stdout)
            return result.stderr
        self.assertFalse(result.stderr)
        return result.stdout

    def report(self, day=DAY):
        return json.loads(self.cli("--collections", day, "--json"))


class Collections(Books):
    def test_clearance_and_return_replay_at_close_of_day(self):
        for day, pending, credited, returned, follow in [
            ("2026-12-14", 136921, 300000, 0, 38080),
            (DAY, 136921, 300000, 0, 178080),
            ("2026-12-16", 0, 436921, 0, 178080),
            ("2026-12-17", 0, 436921, 0, 178080),
            ("2026-12-18", 0, 300000, 136921, 315001),
            ("2026-12-20", 0, 300000, 136921, 365001),
        ]:
            with self.subTest(day=day):
                report = self.report(day)
                pine = report["buyers"]["PineCo"]
                self.assertEqual(pine["pending_cents"], pending)
                self.assertEqual(pine["applied_cents"], credited)
                self.assertEqual(pine["returned_cents"], returned)
                self.assertEqual(pine["disputed_cents"], 35000)
                self.assertEqual(pine["headroom_cents"], 1000000 - 700001 + credited)
                self.assertEqual(pine["follow_up_cents"], follow)
                for a in report["buyers"].values():
                    self.assertEqual(a["invoiced_cents"], a["open_cents"] + a["applied_cents"])
                    self.assertEqual(a["cleared_cents"], a["applied_cents"] + a["unapplied_cents"])
                    self.assertEqual(a["open_cents"], sum(a[k + "_cents"] for k in
                                                         ("overdue", "today", "future", "held", "disputed")))
                    self.assertEqual(a["follow_up_cents"] + a["pending_due_cents"],
                                     a["overdue_cents"] + a["today_cents"])

    def test_shared_credit_unapplied_and_postdated_allocation(self):
        self.edit("applications", "V-1,principal,2026-12-02", "V-1,principal,2026-12-16")
        late = self.report()["buyers"]["Union"]
        self.assertEqual(late["invoiced_cents"], 650000)
        self.assertEqual(late["unapplied_cents"], 30000)
        self.assertEqual(late["headroom_cents"], 1500000)
        posted = self.report("2026-12-16")["buyers"]["Union"]
        self.assertEqual(posted["unapplied_cents"], 10000)
        self.assertEqual(posted["headroom_cents"], 1520000)
        self.assertEqual(posted["applied_cents"], 295000)
        self.assertEqual(posted["held_cents"], 0)
        self.assertEqual(posted["overdue_cents"], 25000)
        self.edit("buyers", "20000,1250", "4500,1250")
        over = self.report()["buyers"]["Union"]
        self.assertEqual(over["headroom_cents"], 0)
        self.assertEqual(over["over_limit_cents"], 50000)

    def test_excludes_future_activity_and_ages_principal_and_holdbacks(self):
        before = self.report("2026-09-30")
        self.assertFalse(before["invoices"])
        self.assertFalse(before["receipts"])
        self.assertFalse(before["queue"])
        mid = self.report("2026-11-01")
        self.assertEqual(set(mid["invoices"]), {"R-1", "F-1"})
        self.assertEqual(mid["buyers"]["PineCo"]["today_cents"], 425001)
        self.assertEqual(mid["buyers"]["Union"]["held_cents"], 50000)
        self.assertEqual(len(mid["queue"]), 1)
        self.assertEqual(mid["queue"][0]["days_late"], 0)
        self.assertEqual(self.report()["queue"][1]["days_late"], 44)

    def test_order_and_queue_export(self):
        initial = self.cli("--collections", DAY, "--json")
        queue = self.cli("--collections", DAY, "--queue-csv")
        records = list(csv.DictReader(StringIO(queue)))
        self.assertEqual([r["invoice"] for r in records], ["R-2", "R-1", "F-1"])
        self.assertEqual(sum(Decimal(r["follow_up_usd"]) for r in records), Decimal("2030.80"))
        self.assertEqual(records[1]["pending_usd"], "1369.21")
        self.assertEqual(records[2]["part"], "holdback")
        self.reverse("buyers", "invoices", "receipts", "applications")
        self.assertEqual(self.cli("--collections", DAY, "--json"), initial)
        self.assertEqual(self.cli("--collections", DAY, "--queue-csv"), queue)

    def test_replacement_requires_the_original_to_return_first(self):
        self.append("receipts", "South80,PineCo,B-4,2026-12-17,2026-12-18,,1750.01")
        self.append("applications", "South80,B-4,R-1,principal,2026-12-17,1750.01")
        self.assertIn("over-applied", self.cli("--collections", "2026-12-20", status=2))
        self.edit("applications", "2026-12-17,1750.01", "2026-12-18,1750.01")
        after = self.report("2026-12-18")
        self.assertEqual(after["buyers"]["PineCo"]["applied_cents"], 475001)
        self.assertEqual(after["buyers"]["PineCo"]["follow_up_cents"], 140000)

    def test_ambiguous_data_never_releases_credit(self):
        for sheet, old, new in [
            ("buyers", "Valley,Union,20000", "Valley,Union,19999"),
            ("buyers", "Valley,Union", "Fork,Union"),
            ("buyers", "Ridge,PineCo", "Unknown,PineCo"),
            ("invoices", "R-2", "R-1"),
            ("invoices", "5000.01", "749.99"),
            ("invoices", "500,2026-12-20", "500,"),
            ("invoices", "2026-11-01", "2026-09-30"),
            ("invoices", "2026-11-10", "2026-02-30"),
            ("invoices", "3500", "3500.001"),
            ("receipts", "B-3", "B-1"),
            ("receipts", "2026-11-24", "2026-11-21"),
            ("receipts", "2026-12-18", "2026-12-15"),
            ("receipts", "3050", "2949.99"),
            ("applications", "B-1,R-1", "B-3,R-1"),
            ("applications", "B-1,R-2", "B-1,R-1"),
            ("applications", "B-1,R-2", "B-1,R-20"),
            ("applications", "B-1,R-2", "Unknown,R-2"),
            ("applications", "2026-11-23", "2026-11-22"),
            ("applications", "principal", "unconfirmed"),
            ("applications", "1369.21", "-1369.21"),
            ("applications", "South80", "South800"),
        ]:
            with self.subTest(sheet=sheet, new=new):
                self.reset()
                self.edit(sheet, old, new)
                self.cli("--collections", DAY, status=2)
        self.reset()
        for day in ["2026-02-30", "20261215", "2026-12-15T12:30"]:
            self.cli("--collections", day, status=2)
        self.cli("--dispatch", "--queue-csv", status=2)


if __name__ == "__main__":
    unittest.main()
