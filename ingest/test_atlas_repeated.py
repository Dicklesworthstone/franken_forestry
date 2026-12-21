"""Coincident imagery must agree at a common coordinate, not at an array offset."""
import importlib.util
import unittest

GIS = all(importlib.util.find_spec(name) for name in ("numpy", "shapely", "pyproj", "scipy", "rasterio"))
if GIS:
    import numpy as np
    from atlas_naip_calendar import Window
    from atlas_naip_tiles import Photo
    import atlas_repeated as repeated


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

    def compare(self):
        p = repeated.Shared("101", "202", "TX", *self.offsets())
        return repeated.compare(p, "2017", self.a, self.b, self.first, self.second)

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
