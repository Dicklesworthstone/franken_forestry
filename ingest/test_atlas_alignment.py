"""Check the fixed 3 m displacements, exact date support and independent counts."""
from datetime import date
import importlib.util
import unittest

from atlas_audit_alignment import read_groups, read_record, recount

GIS = all(importlib.util.find_spec(name) for name in ("numpy", "rasterio", "shapely", "pyproj", "scipy"))
if GIS:
    import numpy as np
    from atlas_naip_alignment import calculate, readings
    from atlas_naip_change import Sample


def csv(row):
    return {k: "" if v is None else str(v) for k, v in row.items()}


def fixture():
    identity = dict(activity_cn="AC00", activity="Stand Clearcut (test)", completed="2021-02-03",
                    district="District", before="2019", after="2023")
    main = csv(dict(identity, reason="ok", weight=500, dated_in=500, dated_out=500, interior=700, exterior=630,
                    matched=1, strata=1, contrast=.1))
    row = csv(dict(identity, primary_reason="ok", primary_weight=500, primary_contrast=.1,
                   reason="ok", dated_in=500, dated_out=500, matched=1, strata=1, weight=500,
                   center=.1, north=.2, east=0., south=-.2, west=.05, max_change=.3, spans_zero=True))
    return main, row


class AlignmentAudit(unittest.TestCase):
    def test_original_and_common_support_are_distinct(self):
        main, row = fixture()
        read_record(row, main)
        for change in [dict(after="2022"), dict(center="0.2"), dict(dated_in="501"),
                       dict(weight="499"), dict(matched="2"), dict(reason="empty_zone"),
                       dict(max_change="0.1"), dict(spans_zero="False"), dict(east="nan")]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                read_record({**row, **change}, main)
        main.update(weight="610", dated_in="690", dated_out="610", contrast="-0.01")
        row.update(primary_weight="610", primary_contrast="-0.01")
        read_record(row, main)

    def test_zero_touched_but_not_crossed(self):
        main, row = fixture()
        row.update(south="0", max_change="0.1", spans_zero="False")
        read_record(row, main)
        with self.assertRaises(ValueError):
            read_record(dict(row, spans_zero="True"), main)

    def test_no_results_without_a_pair(self):
        main, row = fixture()
        main.update(after="", reason="no_after", weight="", contrast="")
        row.update(after="", primary_reason="no_after", primary_weight="", primary_contrast="", reason="no_after")
        with self.assertRaises(ValueError):
            read_record(row, main)
        for name in ("weight", "center", "north", "east", "south", "west", "strata", "matched",
                     "max_change", "spans_zero", "dated_in", "dated_out"):
            row[name] = ""
        read_record(row, main)
        recount(row, b"", 0, {})

    def test_group_preserves_individual_maximum_and_counts(self):
        _, row = fixture()
        entries = {"AC00": row, "AC01": dict(row, activity_cn="AC01", max_change="0.1", spans_zero="False")}
        groups = {k: csv(dict(activities=2, primary=2, supported=2, spans_zero=1,
                              median_change=.2, p95_change=.29, max_change=.3))
                  for k in ("All records", "Stand Clearcut")}
        read_groups(entries, groups)
        groups["Stand Clearcut"]["p95_change"] = "0.3"
        with self.assertRaises(ValueError):
            read_groups(entries, groups)

    def test_scalar_recount_rejects_transposed_axes_and_lost_days(self):
        _, row = fixture()
        width, height = 150, 60
        area = bytearray(width*height)
        earlier, later = [0.]*len(area), [0.]*len(area)
        for i in range(1, height, 3):
            for j in range(1, width, 3):
                k = i*width+j
                area[k] = 5 if j < 75 else 16
                if j < 75:
                    later[k], later[k-width], later[k+1], later[k+width], later[k-1] = .1, .2, 0., -.2, .05
        dates = [date(2023, 1, 1).toordinal()]*len(area)
        sample = {"2019": (earlier, [date(2019, 1, 1).toordinal()]*len(area)), "2023": (later, dates)}
        recount(row, area, width, sample)
        with self.assertRaises(ValueError):
            recount(dict(row, east=row["west"], west=row["east"]), area, width, sample)
        dates[width] += 1
        with self.assertRaises(ValueError):
            recount(row, area, width, sample)


@unittest.skipUnless(GIS, "Requires the GIS runtime")
class ImageOffsets(unittest.TestCase):
    def test_drop_perimeter_changing_day_and_invalid_cells_together(self):
        values = np.arange(49, dtype="f8").reshape(7, 7)
        codes = np.ones((7, 7), dtype="u1")
        flights = Sample(values, codes, ["2023-01-01", "2023-01-03"])
        shifted = dict(readings(flights))
        self.assertEqual([shifted[k].values[2, 2] for k in ("center", "north", "east", "south", "west")],
                         [16, 9, 17, 23, 15])
        for sample in shifted.values():
            self.assertEqual(np.isfinite(sample.values).sum(), 25)
        codes[3, 3] = 2
        values[1, 0] = np.nan
        codes[6, 4] = 255
        for _, sample in readings(flights):
            self.assertEqual(np.isfinite(sample.values).sum(), 18)
            self.assertTrue(np.isnan(sample.values[1, 1]))
            self.assertTrue(np.isnan(sample.values[5, 4]))
            self.assertTrue(np.isnan(sample.values[3, 3]))

    def test_missing_neighbor_reduces_weight_below_threshold(self):
        codes = np.ones((60, 150), dtype="u1")
        zones = np.zeros_like(codes)
        zones[1::3, 1:75:3] = 5
        zones[1::3, 76::3] = 16
        a = Sample(np.zeros_like(zones, dtype="f8"), codes.copy(), ["2019-01-01"])
        b = Sample(a.values.copy(), codes, ["2023-01-01"])
        for dr, dc, val in ((0, 0, .1), (-1, 0, .2), (1, 0, -.2), (0, -1, .05)):
            y, x = np.where(zones == 5)
            b.values[y+dr, x+dc] = val
        pair = dict(before="2019", after="2023", reason="ok")
        args = (zones, pair, {"2019": a, "2023": b}, date(2021, 2, 3))
        passed = calculate(*args)
        self.assertEqual((passed["reason"], passed["weight"], passed["spans_zero"]), ("ok", 500, True))
        self.assertAlmostEqual(passed["max_change"], .3)
        b.values[1, 0] = np.nan
        held = calculate(*args)
        self.assertEqual((held["primary_weight"], held["weight"], held["reason"]), (500, 499, "insufficient_weight"))
        self.assertIsNone(held["spans_zero"])
        self.assertIsNone(held["center"])


if __name__ == "__main__":
    unittest.main()
