"""Checks for repeat signals, shared cells, fixed panels and right censoring."""
import csv
import gzip
import importlib.util
import io
import unittest

GIS = all(importlib.util.find_spec(x) for x in ("numpy", "shapely", "pyproj", "rasterio", "scipy"))


@unittest.skipUnless(GIS, "Use the field guide GIS environment")
class HistoryReportTests(unittest.TestCase):
    def test_repeat_after_gap_and_adjacent_are_distinct(self):
        import numpy as np
        import treatment_history_report as th
        v = np.array([[9, 16, 9, 7], [9, 15, 9, 9], [0, 0, 14, 14], [9, 9, 14, 15]])
        d = th.spatial("test", v)
        self.assertEqual((d["ever_removal"], d["multiple_removal_years"]), (3, 3))
        self.assertEqual((d["adjacent_removal"], d["separated_by_observed_nonremoval"]), (2, 1))
        self.assertEqual((d["removal_then_fire"], d["removal_then_growth"]), (1, 1))
        counts = th.annual(v)
        np.testing.assert_equal(counts["paired_prior"], [-1, 2, 2, 4])
        np.testing.assert_equal(counts["repeated_previous"], [-1, 1, 0, 1])
        np.testing.assert_equal(counts["repeated_any_prior_year"], [-1, 1, 2, 1])
        np.testing.assert_equal(counts["after_observed_nonremoval"], [-1, 0, 1, 0])
        empty = th.annual(np.empty((0, 41)))
        self.assertFalse(empty["observed"].any())

    def test_lag_censors_and_unsupported_values(self):
        import numpy as np
        import treatment_history_report as th
        m = np.array([[9, 16, 14], [7, 9, 14], [14, 7, 9], [9, 14, 9]])
        data = list(th.follow("all", m))
        for row in data:
            self.assertEqual(row["identified"], row["censored"]+row["incomplete"]+row["observed"])
        self.assertEqual((data[0]["observed"], data[0]["any_growth"], data[0]["incomplete"]), (2, 2, 1))
        self.assertEqual((data[1]["observed"], data[1]["any_removal"]), (1, 1))
        self.assertEqual(data[-1]["observed"], 0)
        self.assertEqual(list(th.follow("none", np.full((20, 5), 15)))[0]["identified"], 0)

    def test_completion_panel_freezes_the_denominator(self):
        import numpy as np
        import treatment_history_report as th
        v = np.full((3, 41), 15)
        v[0, -6] = 16
        v[:2, -1] = 9
        other = np.array([[15]*35+[9, 9, 15, 15, 15, 15]])
        result = th.change_contrast(v, other, 2025)
        self.assertEqual((result["footprint_six_year_cells"], result["neighbour_six_year_cells"]), (2, 1))
        self.assertEqual(result["excess_change_pp"], 90.)
        self.assertIsNone(th.change_contrast(v, other, 2026)["excess_change_pp"])
        self.assertIsNone(th.change_contrast(v, other[:0], 2024)["excess_change_pp"])
        self.assertEqual(th.window_counts(v, 2025, 2025, "x")["x_removal"], 2)
        self.assertIsNone(th.window_counts(v, 2024, 2026, "x")["x_removal"])
        self.assertIsNone(th.window_counts(v, 2023, 2022, "x")["x_observed"])
        self.assertEqual(th.window_counts(v[:0], 2024, 2025, "x")["x_observed"], 0)
        self.assertIsNone(th.window_counts(v[:0], 2024, 2025, "x")["x_removal"])

    def test_survey_endpoints_are_excluded(self):
        import treatment_history_report as th
        survey = {"start": "2016-01-01", "end": "2017-12-31"}
        self.assertEqual(th.intersurvey(survey, 2019, "before"), (2018, 2018))
        self.assertEqual(th.intersurvey(survey, 2012, "after"), (2013, 2015))
        for kind in ("overlap", "unknown"):
            a, b = th.intersurvey(survey, 2016, kind)
            self.assertGreater(a, b)

    def test_exports_keep_long_ids_and_literal_missingness(self):
        import numpy as np
        import treatment_history_report as th
        k = "AC1418524010602"
        loc = dict(keys=np.array([k]), offsets=np.array([0, 2]), ring_offsets=np.array([0, 1]),
                   cells=np.array([2**34, 2**34+1, 2**34+2]), inside=np.array([0, 1]),
                   core=np.array([False, True]), ring=np.array([2]),
                   neighbours=np.array([0, 0, 1]), multiplicity=np.array([1, 1, 0]))
        binary = th.tabulate(th.membership_csv(loc), compressed=True)
        self.assertEqual(binary, th.tabulate(th.membership_csv(loc), compressed=True))
        rows = list(csv.DictReader(io.StringIO(gzip.decompress(binary).decode())))
        self.assertEqual([x["interior_15m"] for x in rows], ["0", "1", ""])
        self.assertEqual(rows[-1]["activity_cn"], k)
        self.assertEqual(rows[0]["cell"], str(2**34))
        v = np.full((3, 41), 15, np.uint8)
        v[0, -1] = 255
        raw = th.cell_csv(loc, v)
        table = list(csv.DictReader(io.StringIO(gzip.decompress(raw).decode())))
        self.assertEqual(table[0]["2025"], "255")
        self.assertEqual(table[-1]["neighbour_count"], "1")
        with self.assertRaises(ValueError):
            th.tabulate([{"a": 1}, {"b": 2}])


if __name__ == "__main__":
    unittest.main()
