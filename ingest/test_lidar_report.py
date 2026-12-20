"""Controls on survey chronology, subcell support and residual denominators."""
from importlib.util import find_spec
import unittest

GIS = all(find_spec(x) for x in ("numpy", "rasterio", "shapely", "scipy", "pyproj"))
if GIS:
    import numpy as np
    from atlas_capture import YEARS
    from lidar_report import Quality, native_rows, temporal, slope_stratum, reconcile


@unittest.skipUnless(GIS, "Requires the GIS runtime")
class StructureReport(unittest.TestCase):
    def setUp(self):
        self.series = np.full((2, len(YEARS)), 15, dtype=np.uint8)
        for year in (1999, 2016, 2017, 2018, 2019, 2024, 2025):
            self.series[0, year-YEARS[0]] = 9
        self.series[1, :] = 16
        self.series[1, 0:2] = (14, 7)
        self.series[1, -3:] = (0, 255, 9)

    def test_survey_bounds_omit_both_partial_years(self):
        d = temporal(self.series, 2017, 2019, 2019)
        self.assertEqual(d["observed_before"].tolist(), [32, 2])
        self.assertEqual(d["observed_after"].tolist(), [6, 1])
        self.assertEqual(d["last_removal"].tolist(), [2016, 0])
        self.assertEqual(d["next_removal"].tolist(), [2024, 2025])
        self.assertEqual(d["completion_class"].tolist(), [9, 0])
        self.assertEqual(d["last_fire"].tolist(), [0, 1986])
        self.assertEqual(d["last_growth"].tolist(), [0, 1985])
        self.assertEqual(temporal(self.series, 2019, 2019, 2026)["completion_class"].tolist(), [0, 0])
        with self.assertRaises(ValueError):
            temporal(self.series, 2019, 2018, 2025)
        with self.assertRaises(ValueError):
            temporal(self.series[:, 1:], 2019, 2019, 2025)

    def test_fine_boundary_membership_never_gets_annual_label(self):
        c = dict(cell=np.array([5010000021, 5010000022, 5010000023]), registered=[True, False, True],
                 centers=[95, 8, 0], core=[75, 0, 0], terrain=[90, 2, 0], supported=[90, 1, 0],
                 mean_first_p95_m=[15., 0., np.nan])
        record = dict(key="AC001", survey=dict(start="2017-02-02", end="2019-04-03"),
                      event=dict(completed="2025-01-01"), matrix=self.series, coarse=c)
        first, edge, last = native_rows(record, 100000)
        self.assertEqual((first["native_row"], first["native_col"]), (50100, 21))
        self.assertEqual(first["completion_class"], 9)
        self.assertFalse(edge["native_inside"])
        self.assertIsNone(edge["completion_class"])
        self.assertIsNone(edge["observed_before"])
        self.assertEqual(edge["mean_first_p95_m"], 0.)
        self.assertIsNone(last["mean_first_p95_m"])
        self.assertEqual(last["completion_class"], 9)
        with self.assertRaises(ValueError):
            list(native_rows({**record, "matrix": np.vstack([self.series, self.series])}, 100000))

    def test_unknown_support_and_pooled_error(self):
        slopes = np.array([0., 5., 14.99, 15., np.nan])
        self.assertEqual(slope_stratum(slopes).tolist(), [0, 1, 1, 2, 3])
        q = Quality()
        for survey, err in [("x", [1, 2, -3, 4, np.nan]), ("y", [3, np.nan, np.nan, np.nan, np.nan])]:
            q.add(dict(m=dict(target=dict(name=survey)),
                       a=dict(cell=np.arange(5), validation_cell=np.array([1, 3]), error=np.array([5., np.nan])),
                       values=dict(slope_pct=slopes, ground_minus_usgs_m=np.array(err))))
        out = {(r["comparison"], r["survey"], r["terrain_slope_pct"]): r for r in q.rows()}
        self.assertEqual(len(out), 30)
        combined = out["usgs_at_3m_center", "all", "all"]
        self.assertEqual((combined["candidates"], combined["count"], combined["mae_m"]), (10, 5, 2.6))
        self.assertEqual(combined["mean_m"], 1.4)
        self.assertEqual(out["withheld_1m_bin", "x", "all"]["mae_m"], 5.)
        self.assertIsNone(out["withheld_1m_bin", "all", "15_or_more"]["mae_m"])
        self.assertEqual(out["usgs_at_3m_center", "x", "unknown"]["candidates"], 1)

    def test_measured_sample_must_agree_with_its_plane(self):
        m = dict(centers=1, supported=1, first_screened=1, first_normalized=1,
                 below_minus_1m=0, above_60m=0, validation_bins=0, predicted_bins=0,
                 classes={"1": 1}, observed_returns=1, rejected=0, buffered_points=1)
        meta = dict(summary=m, window=dict(width=20, height=30))
        a = dict(cell=np.array([0]), p95=np.array([3.]), first=np.array([1]),
                 over2=np.array([1]), over5=np.array([0]), validation_cell=np.array([], int),
                 surface=np.array([[100., 1., .5, 6., 2.]]), error=np.array([]))
        p = dict(first=[0, 0, 1]+[0]*8, eligible=1, without_ground=0, covered_cells=1)
        samples = dict(ordinal=np.array([0]), x_cm=np.array([150]), y_cm=np.array([150]),
                       z_cm=np.array([10300]), height_mm=np.array([3000]))
        reconcile(meta, a, p, samples)
        for name, v in (("height_mm", 3020), ("z_cm", 10310), ("ordinal", 1),
                        ("x_cm", 300), ("y_cm", 299)):
            with self.assertRaises(ValueError):
                reconcile(meta, a, p, {**samples, name: np.array([v])})
        with self.assertRaises(ValueError):
            reconcile(meta, a, {**p, "first": [0, 1]+[0]*9}, samples)
