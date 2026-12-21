"""Controls for the independent clip and order-statistic reader."""
from hashlib import sha256
from importlib.util import find_spec
import json
import sqlite3
import unittest

GIS = all(find_spec(m) for m in ("numpy", "pyproj"))
if GIS:
    import numpy as np
    from pyproj import CRS, Transformer
    import atlas_verify_sections as audit


@unittest.skipUnless(GIS, "Requires NumPy and PyProj")
class ClipReader(unittest.TestCase):
    def setUp(self):
        self.transform = Transformer.from_crs(3857, 3857, always_xy=True)
        self.points = np.array([
            (450, 150, 1500, 5, 0, 1, 2, 70),  # 5 m in cell one
            (150, 150, 1200, 1, 2, 1, 1, 71),  # key-point flag, 2 m
            (150, 150, 900, 2, 0, 2, 2, 72),   # exactly -1 m
            (750, 150, 300, 2, 0, 1, 1, 73),   # first return, no terrain
            (450, 150, 1700, 3, 0, 2, 2, 70),
            (150, 150, 1600, 3, 0, 1, 2, 74),
            (150, 150, 800, 3, 1, 1, 1, 71),
            (150, 150, 800, 3, 4, 1, 1, 71),
            (150, 150, 800, 3, 8, 1, 1, 71),
            (150, 150, 800, 3, 0, 2, 1, 71),
            (150, 150, 800, 7, 0, 1, 1, 71),   # noise
            (1050, 150, 800, 3, 0, 1, 1, 71),  # outside activity
        ], dtype=audit.RAW)
        self.meta = dict(window=dict(left=0., top=3., width=4, height=1),
                         summary=dict(buffered_points=12, observed_returns=11, rejected=4))
        self.grid = dict(cell=np.arange(3), first=np.array([2, 1, 1]), over2=np.array([1, 1, 0]),
                         over5=np.array([1, 0, 0]), p95=np.array([6., 5., np.nan]),
                         surface=np.array([[10., 0., 0.], [10., 0., 0.], [np.nan]*3]))
        by_class = [[0]*11 for _ in range(5)]
        by_class[0][1] = by_class[1][1] = by_class[4][2] = 1
        by_class[2][3] = 2
        self.profile = dict(classes=[1, 2, 3, 4, 5], upper_after_low_m=[2, 5, 10, 15, 20, 25, 30, 40, 60],
                            eligible=5, sampled=5, occupied_cells=2, covered_cells=2, without_ground=1,
                            by_class=by_class, first=[0, 1, 1, 1]+[0]*7)
        self.sample = {k: np.array(v) for k, v in dict(
            ordinal=[1, 2, 5, 0, 4], x_cm=[150, 150, 150, 450, 450], y_cm=[150]*5,
            z_cm=[1200, 900, 1600, 1500, 1700], cls=[1, 2, 3, 5, 3], strip=[71, 72, 74, 70, 70],
            ret=[1, 2, 1, 1, 2], nret=[1, 2, 2, 2, 2], height_mm=[2000, -1000, 6000, 5000, 7000]).items()}

    def measure(self, size=3):
        parts = (self.points[i:i+size] for i in range(0, len(self.points), size))
        return audit.recount(parts, self.transform, self.meta, self.grid, self.profile, self.sample)

    def test_chunk_edges_and_source_fields(self):
        self.assertEqual(audit.RAW.itemsize, 18)
        result = self.measure(1)
        self.assertEqual(result["boundary_intervals"], 3)
        self.assertEqual(result["eligible"], 5)
        self.assertEqual(result["first"], 3)
        self.assertEqual(result["p95"], 2)
        for n in range(2, 14):
            self.assertEqual(result, self.measure(n))
        json.dumps(result)
        for key in self.sample:
            self.sample[key][0] += 1
            with self.subTest(field=key), self.assertRaises(ValueError):
                self.measure()
            self.sample[key][0] -= 1

    def test_excluded_returns_and_clipped_ordinals(self):
        for i in (3, 6, 7, 8, 9, 10, 11):
            self.sample["ordinal"][0] = i
            with self.subTest(index=i), self.assertRaisesRegex(ValueError, "Ineligible"):
                self.measure()
        self.sample["ordinal"][0] = 1
        self.points["flags"][0] = 16
        with self.assertRaisesRegex(ValueError, "Unknown flag"):
            self.measure()

    def test_midpoints_detect_wrong_tie_order_and_off_by_one(self):
        n = audit.MAX_SAMPLE
        population = np.array([2*n])
        cells = np.zeros(n, dtype=int)
        slots = np.arange(1, 2*n, 2)
        audit.check_ranks(population, slots, cells)
        slots[200] -= 1
        with self.assertRaisesRegex(ValueError, "rank"):
            audit.check_ranks(population, slots, cells)
        for v in self.sample.values():
            v[[0, 2]] = v[[2, 0]]
        with self.assertRaisesRegex(ValueError, "rank"):
            self.measure()

    def test_rounded_planes_allow_bounds_but_refuse_impossible_results(self):
        self.grid["surface"][0, 0] += 0.0000002
        self.measure()
        for name in ("over2", "over5", "first", "p95"):
            self.grid[name][0] -= 1
            with self.subTest(name=name), self.assertRaises(ValueError):
                self.measure()
            self.grid[name][0] += 1
        self.profile["first"][3] -= 1
        self.profile["first"][5] += 1
        with self.assertRaisesRegex(ValueError, "Height bins"):
            self.measure()

    def test_database_order_includes_empty_intersections(self):
        db = sqlite3.connect(":memory:")
        self.addCleanup(db.close)
        db.execute("create table clips(path text,id text,count integer,sha text,points blob)")
        inventory = []
        for key, raw in (("d", self.points[3:]), ("c", self.points[0:0]), ("a", self.points[:3])):
            digest = sha256(raw.tobytes()).hexdigest()
            inventory.append([key, len(raw), digest])
            db.execute("insert into clips values (?,?,?,?,?)", (key, "1", len(raw), digest, raw.tobytes()))
        pin = sha256(json.dumps(sorted(inventory), separators=(",", ":")).encode()).hexdigest()
        meta = dict(nodes=3, clip_sha256=pin)
        self.assertTrue(np.array_equal(np.concatenate(list(audit.batches(db, "1", meta, 2))), self.points))
        with self.assertRaisesRegex(ValueError, "inventory"):
            list(audit.batches(db, "1", dict(meta, nodes=2)))
        db.execute("update clips set sha='incorrect' where path='c'")
        with self.assertRaisesRegex(ValueError, "Different clip"):
            list(audit.batches(db, "1", meta))

    def test_wgs84_albers_and_nad83_have_distinct_bin_edges(self):
        self.assertFalse(CRS.from_user_input(audit.ALBERS).equals(CRS.from_epsg(5070)))
        # An input just north of a bin edge on the native grid.
        native = Transformer.from_crs(3857, audit.ALBERS, always_xy=True)
        projected = Transformer.from_crs(3857, 5070, always_xy=True)
        point = native.transform(320000., 900000.000005, direction="INVERSE")
        _, y = native.transform(*point)
        _, other = projected.transform(*point)
        self.assertLess(abs(other-y), 0.000023)
        self.assertGreater(abs(other-y), 0.000005)
        self.assertNotEqual(int(y*100), int(other*100))
