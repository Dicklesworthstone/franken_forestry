"""Checks for LCMS location histories, repeated observations and support."""
import csv
from hashlib import sha256
import io
import itertools
import json
import unittest

import treatment_overlap as overlap


def inputs(records, marginal=None):
    header = ["activity_cn", "completed", "activity"]
    for year in overlap.YEARS:
        header.extend([f"{year}_pixels", f"{year}_removal_pixels"])
    out = io.StringIO()
    writer = csv.writer(out)
    writer.writerow(header)
    for key, rows in (marginal or records).items():
        counts = []
        for i in (1, 2, 3):
            values = [r[i] for r in rows if r[i]]
            counts.extend([len(values), values.count(9)])
        writer.writerow([key, "2024-05-09", "Commercial Thin", *counts])
    payload = dict(grid=dict(height=2, width=6), years=list(overlap.YEARS), records=records)
    return payload, out.getvalue().encode()


def replay(payload, table):
    raw = json.dumps(payload).encode()
    return overlap.load(raw, table, sha256(raw).hexdigest(), sha256(table).hexdigest())


class OverlapTests(unittest.TestCase):
    def test_eight_patterns_and_both_unions(self):
        rows = [[i, *h] for i, h in enumerate(itertools.product([7, 9], repeat=3))]
        records, dated = replay(*inputs({"0001": rows}))
        all_rows = list(overlap.report(records, dated))
        self.assertEqual(len(all_rows), 5)
        self.assertEqual(all_rows[-1]["records"], 1)
        row, = overlap.report(records, dated, by_record=True)
        self.assertEqual(row["activity_cn"], "0001")
        self.assertEqual([row[f"cells_{i:03b}"] for i in range(8)], [1] * 8)
        for pair in ("2023_2024", "2024_2025"):
            self.assertEqual(row[pair + "_both"], 2)
            self.assertEqual(row[pair + "_first_only"], 2)
            self.assertEqual(row[pair + "_second_only"], 2)
            self.assertEqual(row[pair + "_either"], 6)

    def test_disjoint_halves_are_distinct_pixels(self):
        grid, dated = replay(*inputs({"1": [[0, 8, 9, 1], [1, 4, 1, 9]]}))
        repeated = list(overlap.report(grid, dated))[-1]
        self.assertIn("half in completion and following", repeated["cohort"])
        self.assertEqual(repeated["2024_2025_both"], 0)
        self.assertEqual(repeated["2024_2025_either"], 2)

    def test_one_location_in_three_records_counted_once(self):
        raw = {str(i): [[0, 9, 9, 9], [i, 15, 15, 15]] for i in (1, 2, 3)}
        grid, dated = replay(*inputs(raw))
        row = next(overlap.report(grid, dated))
        self.assertEqual((row["observations"], row["distinct"], row["shared"]), (6, 4, 1))
        self.assertEqual((row["cells_111"], row["cells_000"]), (1, 3))
        self.assertEqual(row["2023_2024_both"], 1)

    def test_intersection_is_specific_to_each_pair(self):
        rows = [[0, 0, 9, 9], [1, 9, 1, 0], [2, 9, 0, 9]]
        grid, dated = replay(*inputs({"1": rows}))
        row = next(overlap.report(grid, dated))
        self.assertEqual(row["all_year_support"], 0)
        self.assertIsNone(row["cells_000"])
        self.assertEqual(row["2023_2024_first_only"], 1)
        self.assertEqual(row["2024_2025_both"], 1)
        self.assertEqual(row["2024_2025_support"], 1)
        none = overlap.counts({"1": [[0, 0, 0, 0]]}, ["1"])
        self.assertIsNone(none["2024_2025_both"])

    def test_wrong_grid_location_class_and_conflict(self):
        good = {"1": [[0, 1, 7, 9]]}
        payload, table = inputs(good)
        for key, value in (("years", [2025, 2024, 2023]), ("records", {}), ("grid", {"width": -1})):
            with self.subTest(key=key), self.assertRaises(ValueError):
                replay({**payload, key: value}, table)
        for rows in ([], [[0, 1, 7]], [[0, 1, None, 9]], [[True, 1, 7, 9]],
                     [[12, 1, 7, 9]], [[-1, 1, 7, 9]], [[1, 1, 16, 9]], [[0, 1, 7, -1]],
                     [[0, 1, 7, 9]] * 2, [[1, 1, 7, 9], [0, 1, 7, 9]]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                replay(*inputs({"1": rows}, good))
        with self.assertRaisesRegex(ValueError, "Conflicting"):
            replay(*inputs({**good, "2": [[0, 2, 7, 9]]}))
        with self.assertRaisesRegex(ValueError, "marginal"):
            replay(*inputs({"1": [[0, 1, 7, 8]]}, good))

    def test_both_snapshot_digests_and_unique_ids(self):
        payload, table = inputs({"AC1": [[0, 1, 7, 9]]})
        raw = json.dumps(payload).encode()
        with self.assertRaisesRegex(ValueError, "grid digest"):
            overlap.load(raw, table)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            overlap.load(raw, table, sha256(raw).hexdigest())
        duplicate = b'{"records": {}, "records": {}}'
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            overlap.load(duplicate, table, sha256(duplicate).hexdigest(), sha256(table).hexdigest())


if __name__ == "__main__":
    unittest.main()
