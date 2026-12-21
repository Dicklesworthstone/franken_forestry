"""Spatial checks for reference sampling, exports and the 30 m crosswalk."""
import importlib.util
from pathlib import Path
import tempfile
import unittest

GIS = all(importlib.util.find_spec(x) for x in ("numpy", "shapely", "pyproj", "rasterio", "scipy"))


@unittest.skipUnless(GIS, "Use the field guide GIS environment")
class CompareTests(unittest.TestCase):
    def test_replay_requires_every_selected_archive_before_processing(self):
        from lidar_surfaces import prepare_outputs, write

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            targets = [(root/name, ext) for name, ext in (
                ("surfaces", ".npz"), ("sections", ".npz"), ("terrain", ".npz"), ("geotiff", ".tif"))]

            def prepare(ids=None, replay=True, ready=False):
                return prepare_outputs({"b", "a"}, ids, targets, replay=replay, ready=ready)

            with self.assertRaises(FileNotFoundError):
                prepare()
            self.assertEqual(list(root.iterdir()), [])
            for ids in ([], ["a", "a"], ["unknown"]):
                with self.assertRaises(ValueError):
                    prepare(ids)
            with self.assertRaises(ValueError):
                prepare(ready=True)
            self.assertEqual(prepare(replay=False), ["a", "b"])
            for folder, suffix in targets:
                write(folder/("a"+suffix), b"first")
            self.assertEqual(prepare(["a"]), ["a"])
            for folder, suffix in targets:
                path = folder/("b"+suffix)
                with self.assertRaises(FileNotFoundError):
                    prepare()
                self.assertFalse(path.exists())
                write(path, b"second")
            self.assertEqual(prepare(), ["a", "b"])

    def test_replay_cannot_create_or_replace_evidence_even_after_preflight(self):
        from lidar_surfaces import write

        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)/"42.npz"
            with self.assertRaises(FileNotFoundError):
                write(path, b"expected", replay=True)
            self.assertFalse(path.exists())
            write(path, b"original")
            before = path.stat().st_mtime_ns
            for replay in (False, True):
                write(path, b"original", replay=replay)
                with self.assertRaisesRegex(ValueError, "Divergent"):
                    write(path, b"changed", replay=replay)
            self.assertEqual(path.read_bytes(), b"original")
            self.assertEqual(path.stat().st_mtime_ns, before)

    def test_plane_and_strict_interpolation_mask(self):
        import numpy as np
        from rasterio.io import MemoryFile
        from rasterio.transform import from_origin
        from lidar_compare import interpolate

        y, x = np.indices((5, 8), dtype=np.float32)
        z = 45+12*x-2*y
        with MemoryFile() as f, f.open(driver="GTiff", count=1, nodata=-99, dtype="float32",
                                       transform=from_origin(-94, 31, .125, .125), width=8, height=5) as ds:
            ds.write(z, 1)
            x = np.array([.5, 2.25, 6.875])
            y = np.array([1., .5, 3.875])
            lon, lat = -94+(x+.5)/8, 31-(y+.5)/8
            np.testing.assert_equal(interpolate(ds, lon, lat), 45+12*x-2*y)
            z[2, 1] = -99
            ds.write(z, 1)
            self.assertTrue(np.isnan(interpolate(ds, lon, lat)[0]))
            with self.assertRaises(ValueError):
                interpolate(ds, lon+1, lat)

    def test_fine_and_native_centers_can_disagree(self):
        import numpy as np
        from lidar_compare import coarse_grid, layers
        w = dict(width=30, height=20, col=90000, row=72200)
        cols = 154180
        origin = 72200*cols+90000
        self.assertGreater(origin, 2**32)
        data = dict(first=np.array([0, 8, 4]), p95=np.array([np.nan, 12., 20.]),
                    over2=np.array([0, 4, 3]), over5=np.array([0, 2, 1]),
                    core=np.array([False, True, True]),
                    surface=np.tile([10., .03, .04, 12, 4.], (3, 1)))
        bands = layers(data, np.array([10., 9., 11.]))
        out = coarse_grid(np.array([0, 10, 11]), w, cols, np.array([origin+1, origin+2]), bands)
        np.testing.assert_equal(out["cell"], [origin, origin+1, origin+2])
        np.testing.assert_equal(out["registered"], [False, True, True])
        np.testing.assert_equal(out["centers"], [1, 2, 0])
        np.testing.assert_equal(out["terrain"], [1, 2, 0])
        np.testing.assert_equal(out["supported"], [0, 2, 0])
        np.testing.assert_equal(out["mean_first_p95_m"], [np.nan, 16., np.nan])
        np.testing.assert_equal(out["mean_first_over2_pct"], [np.nan, 62.5, np.nan])
        np.testing.assert_equal(out["mean_slope_pct"], [5., 5., np.nan])
        data["over5"][0] = 1
        with self.assertRaises(ValueError):
            layers(data, np.array([10., 9., 11.]))

    def test_geotiff_replay_masks_counts_and_centers(self):
        import numpy as np
        from rasterio.crs import CRS
        from rasterio.io import MemoryFile
        from lidar_compare import BANDS, geotiff
        win = dict(top=1230, left=5400, width=10, height=10)
        values = {k: np.array([0, 4.5, np.nan]) for k in BANDS}
        grid = dict(crs=CRS.from_epsg(5070).to_wkt())
        cell = np.array([13, 24, 35])
        tags = dict(activity_cn="AC1418524010602")
        b = geotiff(cell, values, win, grid, tags)
        self.assertEqual(b, geotiff(cell, values, win, grid, tags))
        with MemoryFile(b) as stream, stream.open() as ds:
            self.assertEqual(ds.xy(0, 0), (5410.5, 1225.5))
            self.assertEqual(ds.shape, (3, 3))
            data = ds.read(1, masked=True)
            self.assertEqual(data[0, 0], 0)
            self.assertFalse(data.mask[0, 0])
            self.assertTrue(data.mask[2, 2])
            self.assertTrue(data.mask[1, 0])
        with self.assertRaises(ValueError):
            geotiff(cell[::-1], values, win, grid, tags)

    def test_empty_comparison_preserves_missingness(self):
        import numpy as np
        from lidar_compare import discrepancy
        self.assertIsNone(discrepancy(np.array([np.nan]))["mae_m"])
        s = discrepancy(np.array([-6., 0., np.nan, 3.]))
        self.assertEqual((s["count"], s["mean_m"], s["mae_m"], s["beyond_5m"]), (3, -1., 3., 1))


if __name__ == "__main__":
    unittest.main()
