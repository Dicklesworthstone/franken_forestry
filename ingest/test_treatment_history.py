"""Checks for 30 m registration, masks, neighbouring treatments and prior results."""
import importlib.util
import unittest

GIS = all(importlib.util.find_spec(x) for x in ("numpy", "shapely", "pyproj", "rasterio", "scipy"))


@unittest.skipUnless(GIS, "Use the field guide GIS environment")
class LocationTests(unittest.TestCase):
    def test_native_blocks_and_missing_classes(self):
        import numpy as np
        from rasterio.io import MemoryFile
        from rasterio.transform import from_origin
        import treatment_history as th
        grid = {"width": 6, "height": 4}
        codes = np.array([[1, 2, 3, 4, 5, 6], [7, 8, 9, 10, 11, 12], [13, 14, 15, 16, 0, 255],
                          [1, 2, 3, 4, 5, 6]], dtype=np.uint8)
        indices = np.array([0, 2, 3, 6, 8, 9, 13, 14, 15, 16, 17, 23])
        chunks = list(th.windows(indices, grid, 3))
        with MemoryFile() as mem, mem.open(driver="GTiff", count=1, width=6, height=4, dtype="uint8",
                                            transform=from_origin(20, 40, 30, 30)) as src:
            src.write(codes, 1)
            out = th.sample(src, chunks, len(indices))
            np.testing.assert_equal(out, codes.ravel()[indices])
            np.testing.assert_equal(th.supported(out), [True]*8+[False]*3+[True])
            with self.assertRaises(ValueError):
                th.sample(src, chunks[:-1], len(indices))
            codes[1, 2] = 18
            src.write(codes, 1)
            with self.assertRaises(ValueError):
                th.sample(src, chunks, len(indices))
        for bad in [[0, 1, 1], [0, -1], [24], [2, 1], []]:
            with self.assertRaises(ValueError):
                list(th.windows(np.array(bad), grid))

    def test_exact_footprints_and_ring_edges(self):
        import numpy as np
        from shapely.geometry import box
        from treatment_history import zones, contains
        grid = dict(width=80, height=80, transform=[30, 0, 0, 0, -30, 2400, 0, 0, 1])
        # An off-center edge gives different inside/core memberships.
        geom = box(912, 1392, 1008, 1488)
        ids = np.array([80*y+x for y in range(30, 34) for x in range(30, 34)])
        other = 80*31+39
        used = np.sort(np.append(ids, other))
        core, ring, drop = zones(geom, grid, ids, used)
        self.assertEqual(int(core.sum()), 4)
        self.assertEqual(drop, 1)
        self.assertNotIn(other, ring)
        self.assertIn(80*31+37, ring)
        self.assertNotIn(80*31+36, ring)
        self.assertNotIn(80*31+44, ring)
        self.assertFalse(contains(used, ring).any())
        with self.assertRaises(ValueError):
            zones(geom, grid, ids[:-1], used)
        np.testing.assert_equal(contains(np.array([]), ids), np.zeros(len(ids), bool))

    def test_repeated_geography_and_annual_order(self):
        import numpy as np
        from treatment_history import reconcile
        loc = dict(keys=["a", "b"], inside=np.array([0, 1, 1]))
        values = np.array([[8, 255, 0, 16], [7, 9, 15, 14]])
        history = dict(a=[[20, 0, 0, 0], [21, 9, 15, 14]], b=[[21, 9, 15, 14]])
        reconcile(values, loc, history)
        with self.assertRaises(ValueError):
            reconcile(values[:, ::-1], loc, history)
        history["b"][0][2] = 9
        with self.assertRaises(ValueError):
            reconcile(values, loc, history)


if __name__ == "__main__":
    unittest.main()
