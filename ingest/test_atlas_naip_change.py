"""Checks of paired dates, spatial exclusion and held-ground arithmetic."""
from datetime import date
from importlib.util import find_spec
import unittest

GIS = all(find_spec(x) for x in ("numpy", "rasterio", "shapely", "pyproj", "scipy"))
if GIS:
    import numpy as np
    import shapely as sh

    from atlas_naip_calendar import Window
    from atlas_naip_change import Sample, compare_days, report
    from atlas_naip_tiles import Photo, delta, photo_packet, ratio, restore, script
    from atlas_naip_zones import (BAND, CORE, DEEP, FAR, INSIDE, SHARED, Flight, choose,
                                  population, probes, regions)


@unittest.skipUnless(GIS, "Requires the GIS runtime")
class Observations(unittest.TestCase):
    def test_calendar_order_and_eligibility(self):
        target = date(2021, 4, 1)
        a, b, c, d = [Flight.from_histogram(str(i), {day: 3})
                      for i, day in enumerate(["2017-07-01", "2019-07-01", "2021-04-01", "2022-10-22"])]
        overlap = Flight.from_histogram("3", {"2021-03-31": 3, "2021-04-02": 99})
        unresolved = Flight.from_histogram("4", {"2021-03-31": 103, "conflict": 1})
        flights = [d, a, c, b, overlap, unresolved]
        self.assertEqual(choose(flights, target), (b, d, "ok"))
        self.assertEqual(choose(flights, target, True), (a, b, "ok"))
        self.assertEqual(choose([a, d], target)[-1], "too_long")
        self.assertEqual(choose([b], target)[-1], "no_after")
        self.assertEqual(choose([b, d], target, True)[-1], "no_prior")
        self.assertEqual(choose([c, d, overlap, unresolved], target)[-1], "no_before")

    def test_dates_at_year_boundary(self):
        valid, lag, gap = compare_days("2020-12-31", "2022-01-02", date(2021, 7, 15), False)
        self.assertEqual((valid, lag, gap), (True, 367, 2))
        self.assertEqual(compare_days("2020-02-29", "2021-03-01", date(2022, 1, 1), True)[-1], 1)
        self.assertFalse(compare_days("2020-12-31", "2022-01-02", date(2022, 1, 2), False)[0])

    def test_metric_buffers_and_overlap(self):
        focal = sh.box(0, 0, 180, 180)
        west = sh.box(-70, 0, -30, 180)
        east = sh.box(120, 0, 200, 180)
        win = Window(-36, 216, 252, 252)
        land = regions(win, focal, [west, east])
        self.assertEqual(land.shape, (84, 84))
        self.assertEqual(land[30, 45], INSIDE|CORE|DEEP)
        self.assertEqual(land[30, 55], INSIDE|CORE|DEEP|SHARED)
        self.assertEqual(land[30, 0], 0)
        self.assertEqual(land[30, 7], BAND)
        self.assertEqual(land[30, 11], 0)
        self.assertEqual(land[0, 33], BAND|FAR)
        self.assertEqual(population(land)["shared"], 1200)
        self.assertGreater(probes(win, land, focal, [west, east]), 75)

    def test_four_bands_preserve_values_and_masks(self):
        rgbn = np.arange(72, dtype="u1").reshape(4, 3, 6)
        rgbn[:, 1, 0] = 255
        days = ["2010-08-10"]
        dates = np.ones((3, 6), dtype="u1")
        valid = np.ones_like(dates, dtype=bool)
        valid[0, 1] = False
        photo = Photo(rgbn, valid, dates, days)
        raw = photo_packet(dict(id="AC012", feed="2010"), photo)
        self.assertTrue(script("AC012", "2010", raw).startswith(b'window.aerialRecord("AC012","2010","'))
        with self.assertRaises(ValueError):
            script("../0", "2010", raw)
        layout = dict(delta=delta(rgbn), valid=np.packbits(valid), dates=dates)
        restored = restore(layout, days)
        self.assertEqual(restored.bands.tobytes(), rgbn.tobytes())
        self.assertEqual(restored.valid.tolist(), valid.tolist())
        layout["valid"][-1] |= 1
        with self.assertRaises(ValueError):
            restore(layout, days)

    def test_ratio_widens_bytes_and_handles_missing(self):
        rgbn = np.array([[250, 0, 255, 0], [4]*4, [23]*4, [10, 0, 255, 255]], dtype="u1")
        x = ratio(rgbn, np.array([True, True, True, False]))
        self.assertAlmostEqual(x[0], -240/260)
        self.assertEqual(x[2], 0)
        self.assertTrue(np.isnan(x[1]) and np.isnan(x[3]))

    def fixture(self, variant, alter=None):
        # First pair has 400 interior and 200 exterior points. Second has
        # 300 interior and 500 exterior. Average changes with weights 200:300.
        n = 1400
        areas = np.repeat([CORE | DEEP, BAND | FAR, CORE, BAND], [400, 200, 300, 500]).astype("u1")
        codes = np.repeat([1, 2], [600, 800]).astype("u1")
        a = Sample(np.zeros(n), codes.copy(), ["2018-09-01", "2018-11-01"])
        b = Sample(np.repeat([-.4, -.1, .2, .1], [400, 200, 300, 500]),
                   codes.copy(), ["2020-09-01", "2020-07-01"])
        if alter:
            alter(areas, a, b)
        pair = dict(before="a", after="b", reason="ok")
        return report(variant, pair, areas, dict(a=a, b=b), date(2019, 1, 2))

    def test_exact_matching_weight_and_season(self):
        row, parts = self.fixture("primary")
        self.assertEqual((row["weight"], row["matched"]), (500, 2))
        self.assertEqual([s["weight"] for s in parts], [200, 300])
        self.assertAlmostEqual(row["change_in"], -.04)
        self.assertAlmostEqual(row["change_out"], .02)
        self.assertAlmostEqual(row["contrast"], -.06)
        for variant in ("deep", "far", "season"):
            r, cells = self.fixture(variant)
            self.assertIsNone(r["contrast"])
            self.assertEqual(r["weight"], 200)
            self.assertEqual(r["reason"], "insufficient_weight")
            if variant == "season":
                self.assertEqual(cells[1]["reason"], "season")

    def test_do_not_match_different_days_or_fill_missing(self):
        def mismatch(zones, a, b):
            a.codes[400:600] = 2
            b.codes[400:600] = 1
            b.codes[600] = 255
            a.values[601] = np.nan

        r, groups = self.fixture("primary", mismatch)
        self.assertEqual((r["interior"], r["measured_in"], r["dated_in"]), (700, 699, 698))
        self.assertEqual((len(groups), r["matched"], r["weight"]), (3, 1, 298))
        self.assertIsNone(r["contrast"])

    def test_overlapping_interiors_are_opt_in(self):
        def overlap(zones, a, b):
            zones[600] |= SHARED

        row, _ = self.fixture("primary", overlap)
        self.assertEqual(row["weight"], 499)
        self.assertIsNone(row["contrast"])
        self.assertAlmostEqual(self.fixture("shared", overlap)[0]["contrast"], -.06)


if __name__ == "__main__":
    unittest.main()
