"""Independent checks for the terrain audit. No network or private stand data."""
from importlib.util import find_spec
import unittest

GIS = all(find_spec(m) for m in ("numpy", "rasterio", "pyproj", "scipy"))
if GIS:
    from contextlib import ExitStack
    import numpy as np
    from rasterio.io import MemoryFile
    from rasterio.transform import from_origin
    import atlas_verify_terrain as audit


@unittest.skipUnless(GIS, "Requires the GIS runtime")
class TerrainAudit(unittest.TestCase):
    def tile(self, stack, west, value=0, mask=False):
        # Include a one-pixel halo on each side of a one-degree tile with 4 x 4 pixels.
        y, x = np.indices((6, 6))
        values = (x+10*y+value).astype("f4")
        if mask:
            values[2, 2] = -9999.
        raw = stack.enter_context(MemoryFile())
        with raw.open(driver="GTiff", width=6, height=6, count=1, dtype="float32",
                      transform=from_origin(west-.25, 32.25, .25, .25), nodata=-9999) as dst:
            dst.write(values, 1)
        return stack.enter_context(raw.open())

    def test_linear_surface_at_centers_and_midpoints_and_nodata(self):
        x = np.array([-93.875, -93.75, -93.5625])
        y = np.array([31.875, 31.75, 31.0625])
        with ExitStack() as stack:
            src = self.tile(stack, -94)
            got = audit.sample(src, x, y)
            np.testing.assert_array_equal(got, [11., 16.5, 44.75])
            bad = self.tile(stack, -94, mask=True)
            self.assertTrue(np.isnan(audit.sample(bad, x[1:2], y[1:2])[0]))
            with self.assertRaisesRegex(ValueError, "halo"):
                audit.sample(src, x-2., y)

    def test_nominal_degree_not_first_available_halo_owns_the_seam(self):
        with ExitStack() as stack:
            left = self.tile(stack, -94)
            right = self.tile(stack, -93, value=100)
            tiles = {(-93, 32): right, (-94, 32): left}
            x, y = np.array([-93.125, -93., -92.875]), np.full(3, 31.875)
            vals, coverage = audit.interpolate(tiles, x, y)
            self.assertEqual(coverage, {"n32w094": 1, "n32w093": 2})
            np.testing.assert_array_equal(vals, [14., 110.5, 111.])
            with self.assertRaisesRegex(ValueError, "Missing"):
                audit.interpolate(tiles, x, y+1.)

    def test_one_ulp_is_not_a_generic_absolute_tolerance(self):
        a = np.array([0., 4., -2., np.nan], dtype="f4")
        b = np.nextafter(a, np.float32(np.inf))
        self.assertEqual(audit.compare_rounded(b, a, "elevation"), 3)
        for invalid in (np.nextafter(b, np.float32(np.inf)), np.nan_to_num(a), a[:-1], np.full(4, np.inf)):
            with self.assertRaises(ValueError):
                audit.compare_rounded(invalid, a, "elevation")

    def test_held_bins_are_in_the_center_patch_and_the_actual_grid(self):
        cells = np.array([10, 44, 45, 54, 55, 59])
        bins = np.array([45, 44, 45, 55, 54])
        np.testing.assert_array_equal(audit.test_positions(cells, 10, bins), [2, 1, 2, 4, 3])
        for invalid in ([10], [59], [100], [44]*10, [46]):
            with self.assertRaises(ValueError):
                audit.test_positions(cells, 10, np.array(invalid))

    def test_empty_residuals_are_excluded_and_absolute_limits_are_strict(self):
        empty = audit.summarize(np.array([np.nan]))
        self.assertEqual((empty["count"], empty["candidates"], empty["mae_m"]), (0, 1, None))
        a = np.array([-6., -5., -1., 0., 1., np.nan])
        row = audit.summarize(a)
        self.assertEqual((row["count"], row["beyond_1m"], row["beyond_5m"]), (5, 2, 1))
        self.assertEqual((row["mean_m"], row["mae_m"], row["p95_abs_m"]), (-2.2, 2.6, 5.8))
        self.assertEqual(audit.summarize(a[:1])["p95_abs_m"], 6.)
