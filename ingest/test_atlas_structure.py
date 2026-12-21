"""Small spatial and temporal boundary cases for the prespecified comparisons."""
import csv
from io import StringIO
from pathlib import Path
import tempfile
import unittest

import atlas_structure as s
import atlas_verify_structure as verifier


def record(work=2021, start=2017, end=2018, **changes):
    row = dict(activity_cn="1", activity="Commercial Thin", district="A", state="LA", survey="survey",
               full_footprint="True", completed=f"{work}-05-21", survey_start=f"{start}-12-01",
               survey_end=f"{end}-01-20")
    row.update(changes)
    return row


def trace(entries):
    return bytes(entries.get(year, 15) for year in s.YEARS)


def measurement(x, elevation=3, slope=2):
    return dict(supported=80, mean_first_p95_m=x, mean_first_over5_pct=2*x,
                mean_ground_m=elevation, mean_slope_pct=slope)


class Pixels(unittest.TestCase):
    def test_verifier_checks_the_fixed_release_before_trusting_its_product_hashes(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            folder = base/"structure/field"
            folder.mkdir(parents=True)
            (folder/"structure-comparison.json").write_bytes(b'{"activities":1357,"products":{}}')
            with self.assertRaisesRegex(ValueError, "Changed structure-comparison"):
                verifier.verify(base)

    def test_altered_summary_weights_and_membership(self):
        def as_csv(rows):
            return list(csv.DictReader(StringIO(s.csv_bytes(rows).decode())))

        case, flags, bins = self.compare("terrain")
        event = record()
        group = dict(interior=set(flags), unshared=set(flags))
        rows = [dict(cell_id=str(i), **measurement(1 if i < 5 else 10, 2)) for i in flags]
        history = {i: dict(zip(s.YEARS, trace({2021: 9} if i < 5 else {}), strict=True)) for i in flags}
        marks = [dict(terrain=v) for v in flags.values()]
        args = (as_csv([case])[0], event, group, as_csv(rows), history, marks, as_csv(bins))
        verifier.verify_case(*args)
        with self.assertRaises(ValueError):
            verifier.verify_case(*args[:-1], [dict(args[-1][0], weight="6")])
        marks[5]["terrain"] = "removal"
        with self.assertRaises(ValueError):
            verifier.verify_case(*args)
        tests = [self.compare("primary")[0], case]
        data = as_csv(tests)
        summary = as_csv(s.summary(tests))
        verifier.verify_summary(data, summary)
        summary[0]["mean"] = "0"
        with self.assertRaises(ValueError):
            verifier.verify_summary(data, summary)

    def compare(self, method, r=None, n=5, *, levels=False):
        rows = {i: measurement(1 if i < n else 10, 6 if levels and i < n else 2)
                for i in range(n+8)}
        cells = {i: trace({2021: 9} if i < n else {}) for i in rows}
        return s.evaluate(r or record(), method, rows, cells, rows.keys(), rows.keys())

    def test_five_on_each_side_and_no_gap(self):
        r, flags, _ = self.compare("primary", record(end=2020))
        self.assertEqual(r["gap_years"], 0)
        self.assertEqual((r["reason"], r["difference_height_m"], r["difference_cover_pp"]), ("ok", -9., -18.))
        self.assertEqual((r["removal"], r["other"]), (5, 8))
        self.assertEqual(set(flags.values()), {"removal", "other"})
        r, _, _ = self.compare("primary", n=4)
        self.assertEqual(r["reason"], "limited_pixels")
        self.assertIsNone(r["difference_height_m"])

    def test_survey_dates_and_censoring(self):
        cases = [(record(), "before", 2, "ok"), (record(start=2023, end=2024), "after", 1, "ok"),
                 (record(start=2021, end=2022), "overlap", 0, "same_year"),
                 (record(end=2021), "overlap", 0, "same_year"),
                 (record(work=2026), "before", 7, "outside_series")]
        for item, position, years, why in cases:
            result, _, _ = self.compare("primary", item)
            self.assertEqual((result["survey_position"], result["gap_years"], result["reason"]),
                             (position, years, why))
        self.assertEqual(self.compare("three_years", record(end=2020))[0]["reason"], "same_year")
        self.assertEqual(self.compare("three_years", record(work=2025))[0]["reason"], "outside_series")
        partial = record(full_footprint="False")
        self.assertEqual(self.compare("primary", partial)[0]["reason"], "ok")
        self.assertEqual(self.compare("full_unit", partial)[0]["reason"], "partial_unit")

    def test_one_rule_at_a_time_exclusions(self):
        def code(method="primary", core=True, unique=True, supported=80, **years):
            gap = range(2019, 2021) if method != "three_years" else range(2019, 2020)
            lo, hi = (2020, 2022) if method == "three_years" else (2021, 2021)
            return s.disposition(dict(supported=supported), trace({int(k): v for k, v in years.items()}),
                                 core, unique, method, gap, lo, hi)
        self.assertEqual(code(core=False, unique=False, supported=79), "edge")
        self.assertEqual(code(unique=False), "shared")
        self.assertEqual(code("all_centers", False, False), "other")
        self.assertEqual(code(supported=79), "sparse")
        self.assertEqual(code(**{"2020": 7}), "disturbed_gap")
        self.assertEqual(code(**{"2019": 16, "2020": 9}), "missing_gap")
        self.assertEqual(code("any_gap", **{"2019": 16, "2020": 9, "2021": 9}), "removal")
        self.assertEqual(code("any_gap", **{"2021": 255}), "missing_class")
        self.assertEqual(code("three_years", **{"2020": 9}), "removal")
        self.assertEqual(code("three_years", **{"2020": 9, "2022": 0}), "missing_class")
        self.assertEqual(code(**{"2018": 9, "2021": 7}), "other")

    def test_terrain_overlap_and_block_weights(self):
        info, _, bins = self.compare("terrain", levels=True)
        self.assertEqual((info["reason"], len(bins), info["lesser_count"]), ("limited_pairs", 2, 0))
        rows = {i: measurement(*data) for i, data in enumerate(
            [(5, -1)]*4+[(1, 5)]*3+[(4, -2)]*2+[(2, 6)]*5)}
        cells = {i: trace({2021: 9 if i < 7 else 15}) for i in rows}
        output, _, bins = s.evaluate(record(), "terrain", rows, cells, rows, rows)
        self.assertEqual([(r["elevation_lower_m"], r["weight"]) for r in bins], [(-5, 2), (5, 3)])
        self.assertEqual(output["lesser_count"], 5)
        self.assertAlmostEqual(output["difference_height_m"], (2*1+3*(-1))/5)

    def test_equal_record_summaries_and_common_support(self):
        results = []
        for key, district, n in [("1", "X", 5), ("2", "Y", 8), ("3", "X", 4)]:
            r = record(activity_cn=key, district=district)
            results.extend((self.compare("primary", r, n)[0], self.compare("any_gap", r, 8)[0]))
        summary = [r for r in s.summary(results) if r["measure"] == "height_m"
                   and r["method"] == "any_gap" and r["activity_group"] == "All records"]
        item, = summary
        self.assertEqual((item["supported"], item["common_primary"], item["change_from_primary"]), (3, 2, 0))
        self.assertEqual(item["min_drop_district"], -9)
        self.assertIsNone(s.describe([("A", 0)])["min_drop_district"])
        self.assertIsNone(s.describe([])["positive_pct"])
        self.assertEqual(s.describe([("A", 0), ("B", 1)])["q25"], .25)

    def test_preflight_checks_all_existing_files_before_any_write(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            (folder/"b").write_bytes(b"old")
            with self.assertRaises(ValueError):
                s.write(folder, {"a": b"one", "b": b"two"}, False)
            self.assertFalse((folder/"a").exists())
            self.assertEqual((folder/"b").read_bytes(), b"old")


if __name__ == "__main__":
    unittest.main()
