"""Portable controls for the delivered history tables."""
import csv
import gzip
from pathlib import Path
import tempfile
import unittest

import atlas_verify_history as verify


class PortableHistory(unittest.TestCase):
    def test_unknown_gap_cannot_establish_a_separate_episode(self):
        self.assertEqual(verify.chronology(bytes([9, 16, 0, 255, 9]))[5:8], (1, 0, 0))
        self.assertEqual(verify.chronology(bytes([9, 9, 10, 9]))[5:8], (1, 1, 1))
        self.assertEqual(verify.chronology(bytes([7, 14, 9]))[-2:], (0, 0))
        self.assertEqual(verify.chronology(bytes([9, 7, 14]))[-2:], (1, 1))

    def test_signal_following_missing_multiple_or_clear_predecessors(self):
        data = [bytes([9, 255, 9]+[15]*38), bytes([9, 9, 9]+[15]*38), bytes([9, 15, 9]+[15]*38)]
        counts = list(verify.year_counts(data))
        self.assertIsNone(counts[0]["paired_prior"])
        self.assertEqual(counts[2]["paired_prior"], 2)
        self.assertEqual(counts[2]["repeated_previous"], 1)
        self.assertEqual(counts[2]["repeated_any_prior_year"], 3)
        self.assertEqual(counts[2]["after_observed_nonremoval"], 1)
        self.assertTrue(all(row["removal"] is None for row in verify.year_counts([])))

    def test_complete_windows_and_precision(self):
        sites = [bytes([15]*35+[9, 15, 9, 15, 15, 9]), bytes([15]*35+[16, 15, 15, 15, 15, 9])]
        self.assertEqual(verify.contrast(sites, 2025), 60.)
        self.assertIsNone(verify.contrast(sites, 2026))
        self.assertIsNone(verify.contrast(sites[1:], 2025))
        self.assertIsNone(verify.contrast(sites, 1989))
        verify.match({"n": "33.33333333"}, "n", 100/3)
        for bad, expected in [("33.333332", 100/3), ("0", None), ("nan", 0.), ("", 0)]:
            with self.assertRaises(ValueError):
                verify.match({"n": bad}, "n", expected)

    def test_neighbours_cannot_include_treatments(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for zone, core in (("neighbour", ""), ("footprint", "0"), ("footprint", "")):
                with gzip.open(root/"membership.csv.gz", "wt", newline="") as out:
                    writer = csv.writer(out)
                    writer.writerow(["activity_cn", "cell", "zone", "interior_15m"])
                    writer.writerow(["AC123", 7, "footprint", 1])
                    writer.writerow(["AC123", 7, zone, core])
                with self.assertRaises(ValueError):
                    verify.memberships(root, ["AC123"], {7: 1})

    def test_changed_manifest_fails_before_opening_downloads(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory)
            (p/"manifest.json").write_text("{}")
            with self.assertRaisesRegex(ValueError, "documented series"):
                verify.verify(p)


if __name__ == "__main__":
    unittest.main()
