"""Exact geometry and counting tests for overlapping acreage."""
from importlib.util import find_spec
import unittest

from atlas_area import aggregate, GRIDS
from atlas_verify_area import regions

GIS = all(find_spec(x) for x in ("numpy", "shapely", "pyproj"))
if GIS:
    import numpy as np
    import shapely as sh
    from atlas_area_geometry import overlay, count_raster


class Accounting(unittest.TestCase):
    def test_nested_earlier_and_simultaneous(self):
        keys = ["1", "2", "AC3"]
        raw = {k: dict(activity_cn=k, facts_id="F", activity_unit_cn="U",
                       planned_ac=5, reported_ac=5, completed="2016-07-01" if k == "1" else "2017-07-01")
               for k in keys}
        groups = [{"members": k, "mapped_ac": size, "regions": 1, "multiplicity": k.count("|")+1}
                  for k, size in (("1|2|AC3", 2), ("1|2", 1), ("2", 7))]
        shapes = {k: dict(mapped_ac=v) for k, v in zip(keys, [3, 10, 2], strict=True)}
        grids = {q: (dict(zip(keys, [(3, 3), (10, 3), (2, 2)], strict=True)),
                     {1: 7, 2: 1, 3: 2}, {("1", "2"): 3, ("1", "AC3"): 2, ("2", "AC3"): 2}) for q in GRIDS}
        ledger, edges, orders, units = aggregate(keys, raw, shapes, groups, grids)
        self.assertEqual(sum(r["distinct_ac"] for r in orders), 10)
        self.assertEqual(sum(r["membership_ac"] for r in orders), 15)
        self.assertEqual(sum(r["overlap_ac"] for r in edges), 7)
        self.assertEqual(units[0]["shared_within_unit_ac"], 3)
        self.assertEqual(ledger[0]["shared_later_ac"], 3)
        self.assertEqual(ledger[1]["shared_earlier_ac"], 3)
        self.assertEqual(ledger[1]["shared_same_day_ac"], 2)
        self.assertEqual(ledger[1]["exclusive_ac"], 7)
        self.assertFalse(ledger[1]["differs_over_twofold"])
        self.assertTrue(ledger[2]["differs_over_twofold"])
        data = [{k: str(v) for k, v in r.items()} for r in groups]
        area, totals, pairs, units = regions(data, raw)
        self.assertEqual(dict(area), {1: 7, 2: 1, 3: 2})
        self.assertEqual(units["U"]["distinct_ac"], 10)
        self.assertEqual(pairs["1", "2"], 3)
        self.assertEqual(totals["2"]["shared_ac"], 3)
        for invalid in (data+data[:1], [dict(data[0], multiplicity="2")]+data[1:],
                        [dict(data[0], members="1|2|2")]+data[1:]):
            with self.assertRaises(ValueError):
                regions(invalid, raw)

    @unittest.skipUnless(GIS, "GEOS and projected raster runtime required")
    def test_hole_adjacent_and_identical(self):
        ring = sh.box(0, 0, 10, 10).difference(sh.box(1, 1, 4, 4))
        areas, _ = overlay(np.array([ring, ring, sh.box(0, 0, 5, 5), sh.box(10, 0, 11, 1)]))
        self.assertEqual(areas, {(0, 1): 75, (0, 1, 2): 16, (2,): 9, (3,): 1})

    @unittest.skipUnless(GIS, "GEOS and projected raster runtime required")
    def test_north_to_south_masks_with_shifted_origins(self):
        windows = [dict(left=0, top=6, height=2, width=2), dict(left=3, top=3, height=2, width=2),
                   dict(left=3, top=6, height=2, width=2)]
        masks = [np.array([[1, 1], [0, 1]], dtype=np.uint8), np.ones((2, 2), dtype=np.uint8),
                 np.array([[0, 0], [1, 0]], dtype=np.uint8)]
        covered, grouped, links = count_raster(windows, masks, 3)
        self.assertEqual(covered, [(3, 1), (4, 1), (1, 1)])
        self.assertEqual(grouped, {1: 5, 3: 1})
        self.assertEqual(links, {(0, 1): 1, (0, 2): 1, (1, 2): 1})
        masks[2][1][0] = 2
        with self.assertRaises(ValueError):
            count_raster(windows, masks, 3)


if __name__ == "__main__":
    unittest.main()
