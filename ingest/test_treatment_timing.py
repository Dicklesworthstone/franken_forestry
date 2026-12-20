"""Keep paired LCMS timing comparisons on the same dated activity records."""
import csv
from hashlib import sha256
import io
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import treatment_timing as tt


COLUMNS = ["activity_cn", "activity", "completed"]
for year in (2023, 2024, 2025):
    COLUMNS.extend([f"{year}_pixels", f"{year}_removal_pixels"])
ROW = ["0003", "Commercial Thin", "2024-02-29", 4, 0, 6, 3, 3, 1]


def table(*rows, header=COLUMNS):
    buf = io.StringIO()
    writer = csv.writer(buf)
    writer.writerows([header, *rows])
    return buf.getvalue().encode()


def activity(key, *removals, year=2024):
    row = [key, ROW[1], f"{year}-10-02"]
    for k in removals:
        row.extend(["", ""] if k is None else [10, k])
    return row


class TimingTests(unittest.TestCase):
    def test_support_and_exact_half_use_each_years_count(self):
        event, = tt.read(table(ROW))
        detail, = tt.details([event])
        self.assertEqual(detail["activity_cn"], "0003")
        self.assertEqual([detail[k + "_half"] for k in tt.WINDOW], [0, 1, 0])
        row, = tt.summary([event])
        self.assertEqual([row[k + "_any"] for k in tt.WINDOW], [0, 1, 1])
        self.assertEqual(row["half_in_1_years"], 1)

    def test_missing_columns_and_unsupported_are_not_detections_or_absences(self):
        empty = ["AC0123", *ROW[1:3], 0, "", "", "", 0, 0]
        unknown, = tt.summary(tt.read(table(empty)))
        for label in tt.WINDOW:
            self.assertEqual(unknown[label + "_supported"], 0)
            self.assertIsNone(unknown[label + "_any"])
            self.assertIsNone(unknown[label + "_half"])
        for edge in ["before", "after"]:
            self.assertEqual(unknown[edge + "_pairs"], 0)
            self.assertIsNone(unknown[edge + "_neither"])
        self.assertEqual(unknown["three_year_support"], 0)
        self.assertIsNone(unknown["half_in_0_years"])
        with self.assertRaises(ValueError):
            tt.read(table(ROW[:5] + ROW[7:], header=COLUMNS[:5] + COLUMNS[7:]))

    def test_completion_at_edges_and_pooled_denominators(self):
        data = table(activity("1", 8, 9, 9, year=2023), activity("2", 9, 2, 0, year=2025),
                     activity("3", 0, None, 8), activity("4", 0, 5, None),
                     activity("5", 9, 9, 9, year=2026))
        events = tt.read(data)
        self.assertEqual(len(events), 4)
        first, mid, last = tt.summary(events)
        self.assertIsNone(first["before_half"])
        self.assertIsNone(last["after_half"])
        self.assertEqual(mid["after_half"], 1)
        self.assertEqual(mid["after_pairs"], 0)
        pool, = tt.summary(events, pooled=True)
        self.assertEqual(pool["before_pairs"], 2)
        self.assertEqual(pool["after_pairs"], 1)
        self.assertEqual(pool["after_both"], 1)
        self.assertEqual(pool["after_adjacent_only"], 0)
        self.assertEqual(pool["three_year_support"], 0)

    def test_repeated_records_and_new_hits_partition_the_pairs(self):
        events = tt.read(table(*(activity(str(i), *[5 if i & m else 4 for m in (4, 2, 1)])
                                 for i in range(8))))
        row, = tt.summary(events)
        self.assertEqual(row["three_year_support"], 8)
        self.assertEqual([row[f"half_in_{i}_years"] for i in range(4)], [1, 3, 3, 1])
        for label in ["before", "after"]:
            for result in ["completion_only", "adjacent_only", "both", "neither"]:
                self.assertEqual(row[f"{label}_{result}"], 2)

    def test_clearcut_labels_exact_and_order_independent(self):
        rows = [[k, name, *ROW[2:]] for k, name in
                zip(("AC007", "0007", "0008"), [*sorted(tt.CLEARCUTS), "Nonclearcut"])]
        a, b = tt.read(table(*rows)), tt.read(table(*reversed(rows)))
        self.assertEqual(a, b)
        self.assertEqual([(r["activity_group"], r["records"]) for r in tt.summary(a)],
                         [("Nonclearcut", 1), ("Stand clearcut", 2)])
        self.assertEqual([r["activity_cn"] for r in tt.details(a)], ["0007", "0008", "AC007"])

    def test_bad_inputs_fail_even_outside_window(self):
        for i, bad in [(0, ""), (0, "A1"), (0, "=1"), (1, " =A1"), (2, "2023-02-29"),
                       (2, "20240503"), (3, ""), (4, "1.5"), (5, 0), (5, "nan"),
                       (6, ""), (6, 7), (7, -1)]:
            row = ROW.copy()
            row[i] = bad
            with self.subTest(index=i, bad=bad), self.assertRaises(ValueError):
                tt.read(table(row))
        for data in [table(ROW, ROW), table(ROW[:-1]), table(ROW, ROW + [1]),
                     table(ROW[:-1], header=COLUMNS[:-1]), table(ROW, header=COLUMNS[:-1] + ["activity"]),
                     table(ROW, activity("8", 25, 0, 0, year=2012)), table()]:
            with self.subTest(data=data), self.assertRaises(ValueError):
                tt.read(data)

    def test_cli_validates_before_emitting(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory) / "input.csv"
            p.write_bytes(table(ROW))
            argv = [sys.executable, "-BI", tt.__file__, str(p), "--records", "--sha256",
                    sha256(p.read_bytes()).hexdigest()]
            output = subprocess.check_output(argv, text=True)
            self.assertIn("0003,Commercial Thin,2024-02-29,4,0,0,6,3,1,3,1,0", output)
            p.write_bytes(table(ROW, activity("4", 1, 1, 1)))
            failed = subprocess.run(argv, capture_output=True)
            self.assertEqual(failed.returncode, 2)
            self.assertEqual(failed.stdout, b"")
            self.assertIn(b"SHA-256 mismatch", failed.stderr)


if __name__ == "__main__":
    unittest.main()
