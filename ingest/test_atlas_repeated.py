"""Coincident imagery must agree at a common coordinate, not at an array offset."""
import importlib.util
import io
from contextlib import redirect_stdout
from datetime import date
import unittest
import atlas_verify_repeated as audit

GIS = all(importlib.util.find_spec(name) for name in ("numpy", "shapely", "pyproj", "scipy", "rasterio"))
if GIS:
    import numpy as np
    from atlas_naip_calendar import Window
    from atlas_naip_tiles import Photo
    import atlas_repeated as repeated


class OverlapTable(unittest.TestCase):
    def setUp(self):
        self.row = dict.fromkeys(audit.COUNTS, "0")
        self.row.update(positions="4", positions_3m="2", compared="3", compared_3m="2", ratios="3",
                        different_ids="4", different_ids_compared="3", missing_a="1", missing_either="1",
                        day="2022-01-08", request="different_ids", east_m="2.5", north_m="1.5",
                        rgbn_a="01020304", rgbn_b="01020304", max_band="0", max_index="0.0")

    def test_zero_difference_and_no_observation_are_distinct(self):
        self.assertEqual(audit.values(self.row)["compared"], 3)
        none = dict.fromkeys(audit.COUNTS, "0")
        none.update(dict.fromkeys((*audit.SAMPLE, "max_band", "max_index"), ""))
        self.assertEqual(audit.values(none)["compared"], 0)
        for edit in (dict(max_band="0"), dict(sum_abs="1"), dict(day="2019-04-03"), dict(max_index="0.0")):
            with self.subTest(edit=edit), self.assertRaises(ValueError):
                audit.values(dict(none, **edit))

    def test_inconsistent_support_dates_ratios_and_peaks(self):
        # Two changed points cannot both be outside the two nested samples
        # when only three points were compared.
        changed = dict(changed="2", different_ids_changed="2", rgbn_b="02020304", max_band="1",
                       max_index="0.4", changed_ratios="1", sum_abs="2")
        altered = dict(self.row, **changed, changed_3m="1")
        self.assertEqual(audit.values(altered)["changed"], 2)
        for edit in (dict(changed_3m="0"), dict(sum_abs="1"), dict(max_band="2"),
                     dict(different_ids_changed="1"), dict(missing_either="0"), dict(positions_3m="4"),
                     dict(day="2021-02-29"), dict(day="20220108"), dict(max_index="NaN"),
                     dict(max_index="0.1"), dict(unknown_day="2"), dict(request="same_request"),
                     dict(rgbn_b="0102030"), dict(ratios="03"), dict(compared_3m="1", positions_3m="3")):
            with self.subTest(edit=edit), self.assertRaises(ValueError):
                audit.values(dict(altered, **edit))

    def test_undefined_index_and_integer_grid_alignment(self):
        dark = dict(self.row, rgbn_a="00010400", rgbn_b="00010400", max_index="", ratios="0")
        self.assertEqual(audit.values(dark)["ratios"], 0)
        with self.assertRaises(ValueError):
            audit.values(dict(dark, max_index="0.0", ratios="3"))
        w = dict(left=0, top=3, height=1, width=1)
        self.assertEqual(audit.at(w, self.row), [2, 1])
        for edit in (dict(east_m="3.5"), dict(east_m="1"), dict(north_m="3.5"), dict(north_m="nan")):
            with self.subTest(edit=edit), self.assertRaises(ValueError):
                audit.at(w, dict(self.row, **edit))


@unittest.skipUnless(GIS, "requires the spatial runtime")
class SameGround(unittest.TestCase):
    def setUp(self):
        self.a = dict(window=dict(left=0, top=12, height=1, width=2),
                      boxes=[[0, 9, 6, 12]], flights={"2017": [[1, 2]]})
        self.b = dict(window=dict(left=3, top=12, height=1, width=1),
                      boxes=[[3, 9, 6, 12]], flights={"2017": [[1, 2]]})
        self.left, self.right = Window.from_plan(self.a), Window.from_plan(self.b)
        self.mask = np.ones((3, 3), dtype="u1")
        self.first = Photo(np.ones((4, 3, 6), dtype="u1"),
                           np.ones((3, 6), dtype=bool), np.ones((3, 6), dtype="u1"), ["2017-01-01", "2017-01-05"])
        self.second = Photo(np.ones((4, 3, 3), dtype="u1"), self.mask.astype(bool), self.mask.copy(), self.first.days)

    def offsets(self):
        return repeated.intersect((self.left, np.ones((3, 6), dtype="u1")), (self.right, self.mask))

    def decoded(self, plan, photo):
        days = np.zeros(256, dtype="i4")
        for n, day in enumerate(photo.days, 1):
            days[n] = date.fromisoformat(day).toordinal()
        return (photo.bands.transpose(1, 2, 0), photo.valid.copy(), days[photo.dates],
                [dict(box=b, ids=ids) for b, ids in zip(plan["boxes"], plan["flights"]["2017"], strict=True)])

    def compare(self):
        p = repeated.Shared("101", "202", "TX", *self.offsets())
        data = repeated.compare(p, "2017", self.a, self.b, self.first, self.second)
        row = {k: str(v) if v is not None else "" for k, v in data.items()}
        audit.values(row)
        positions = audit.match_positions((self.a["window"], np.ones((3, 6), dtype="u1")),
                                          (self.b["window"], self.mask))
        inputs = (positions, self.decoded(self.a, self.first), self.decoded(self.b, self.second))
        measured = audit.verify_observations(row, *inputs)
        self.assertEqual(measured, {k: data[k] for k in ("positions", "positions_3m", "compared", "compared_3m")})
        for col in ("changed", "sum_abs", "ratios", "rgbn_a", "north_m", "request", "different_day"):
            with self.subTest(column=col), self.assertRaises(ValueError):
                audit.verify_observations(dict(row, **{col: "900000000"}), *inputs)
        return data

    def test_progress_counts_locations_for_each_campaign_including_missing_pixels(self):
        masks = {"101": (self.a["window"], np.ones((3, 6), dtype="u1")), "202": (self.b["window"], self.mask)}
        left = self.decoded(self.a, self.first)
        right = self.decoded(self.b, self.second)
        complete = self.compare()
        self.second.valid[1, 1] = False
        partial = self.compare()
        images = {"101": [left, left], "202": [right, self.decoded(self.b, self.second)]}
        with redirect_stdout(io.StringIO()) as report:
            totals = audit.verify_pairs({("101", "202"): {0: complete, 1: partial}},
                                        masks.__getitem__, lambda key, feed: images[key][feed])
        self.assertEqual(totals, dict(rows=2, positions=18, compared=17, positions_3m=2, compared_3m=1))
        self.assertIn("rows 2 positions 18 compared 17 positions_3m 2 compared_3m 1", report.getvalue())

    def test_dual_reader_checks_varied_masks_day_codes_and_coordinates(self):
        rng = np.random.default_rng(3918)
        for _ in range(40):
            self.mask[:] = rng.integers(0, 2, size=self.mask.shape)
            for photo in (self.first, self.second):
                photo.bands[:] = rng.integers(0, 256, size=photo.bands.shape)
                photo.valid[:] = rng.uniform(size=photo.valid.shape) > .15
                photo.dates[:] = rng.choice([0, 1, 1, 1, 1, 2, 254, 255], size=photo.dates.shape)
            sample = self.compare()
            if sample["compared"]:
                self.assertEqual(audit.at(self.a["window"], sample)[0]-3, audit.at(self.b["window"], sample)[0])

    def test_displaced_windows_and_nested_positions(self):
        i, j, inner = self.offsets()
        self.assertEqual(i.tolist(), [3, 4, 5, 9, 10, 11, 15, 16, 17])
        self.assertEqual(j.tolist(), list(range(9)))
        self.assertEqual(np.flatnonzero(inner).tolist(), [4])
        self.first.bands[:, :, :3] = 205
        result = self.compare()
        self.assertEqual(result["same_ids_other_window"], 9)
        self.assertEqual(result["compared"], 9)
        self.assertEqual(result["compared_3m"], 1)
        self.assertEqual(result["changed"], 0)
        self.assertEqual(result["max_band"], 0)
        self.assertEqual((result["east_m"], result["north_m"]), (3.5, 11.5))
        with self.assertRaisesRegex(ValueError, "Misaligned"):
            repeated.intersect((self.left, self.mask), (Window(1, 12, 3, 3), self.mask))

    def test_changed_order_is_a_different_request_even_at_the_same_position(self):
        x, y = np.arange(.5, 6, 1), np.full(6, 9.5)
        self.assertEqual(repeated.requests(self.a, self.a, "2017", x, y).tolist(), [0]*6)
        b = dict(boxes=[[0, 9, 3, 12], [3, 9, 6, 12]], flights={"2017": [[1, 2], [2, 1]]})
        self.assertEqual(repeated.requests(self.a, b, "2017", x, y).tolist(), [1, 1, 1, 2, 2, 2])
        with self.assertRaisesRegex(ValueError, "outside"):
            repeated.box_numbers(self.b["boxes"], x, y)
        with self.assertRaisesRegex(ValueError, "Overlapping"):
            repeated.box_numbers(self.a["boxes"]*2, x, y)

    def test_unsigned_bytes_rational_equality_and_row_major_ties(self):
        self.first.bands[:, 1, 4] = [254, 0, 20, 254]
        self.second.bands[:, 1, 1] = [1, 255, 0, 1]
        self.first.bands[:, 0, 5] = [255, 78, 5, 0]
        self.second.bands[:, 0, 2] = [0, 78, 5, 255]
        r = self.compare()
        self.assertEqual((r["changed"], r["changed_3m"], r["changed_ratios"]), (2, 1, 1))
        self.assertEqual((r["max_index"], r["max_band"]), (2, 255))
        self.assertEqual(r["sum_abs"], 2*253+3*255+20)
        self.assertEqual((r["east_m"], r["north_m"]), (5.5, 11.5))
        self.assertEqual((r["rgbn_a"], r["rgbn_b"]), ("ff4e0500", "004e05ff"))

    def test_mask_day_and_ratio_support_are_distinct(self):
        self.first.valid[0, 3] = False
        self.second.valid[0, :2] = False
        self.first.dates[1, 3:] = [2, 254, 255]
        self.second.dates[2, 0] = 0
        self.first.bands[[0, 3], 2, 5] = 0
        result = self.compare()
        self.assertEqual([result[k] for k in ("missing_a", "missing_b", "missing_either")], [1, 2, 2])
        self.assertEqual([result[k] for k in ("unknown_day", "different_day", "compared", "ratios")], [3, 1, 3, 2])
        self.assertEqual(result["changed"], 1)
        self.assertEqual(result["max_index"], 0)
        self.assertEqual(result["compared_3m"], 0)

    def test_zero_centers_and_entirely_invalid_are_not_agreement(self):
        self.second.valid[:] = False
        for n in [9, 0]:
            r = self.compare()
            self.assertEqual((r["positions"], r["missing_either"], r["compared"]), (n, n, 0))
            for k in ("max_band", "max_index", "rgbn_a", "day", "request", "east_m"):
                self.assertIsNone(r[k])
            self.mask[:] = 0
