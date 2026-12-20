"""Control plots for measured point profiles, sampling and replay."""
from importlib.util import find_spec
import json
from pathlib import Path
import tempfile
import unittest

GIS = all(find_spec(x) for x in ("numpy", "scipy", "shapely", "pyproj"))
if GIS:
    import numpy as np
    from lidar_points import POINT
    from lidar_sections import LIMIT, heights, profile, rank_indices, read_section
    from lidar_surfaces import archive


@unittest.skipUnless(GIS, "Requires the GIS runtime")
class Sections(unittest.TestCase):
    def test_stable_midpoints(self):
        group = np.array([3, 2, 2, 0, 8, 9, 1, 0])
        self.assertEqual(rank_indices(group).tolist(), [3, 7, 6, 1, 2, 0, 4, 5])
        self.assertEqual(rank_indices(group, 3).tolist(), [7, 2, 4])
        self.assertEqual(rank_indices(group[:0]).size, 0)
        for cap in (False, -1, LIMIT+1, 0, 3.5):
            with self.assertRaises(ValueError):
                rank_indices(group, cap)
        for invalid in (group.astype(float), group.reshape(2, 4)):
            with self.assertRaises(ValueError):
                rank_indices(invalid)

    def test_bins_and_spillover(self):
        z = np.array([-1.01, -1., 0., 2., 2.01, 5., 5.01, 10., 15., 20., 25.,
                      30., 40., 60., 60.01])
        self.assertEqual(heights(z).tolist(), [0, 1, 1, 1, 2, 2, 3, 3, 4, 5, 6, 7, 8, 9, 10])
        with self.assertRaises(ValueError):
            heights(np.array([np.nan]))

    def plot(self):
        # IDs 0,1 have ground at 100 and 110 m. Cell 2 has no ground.
        # In cell 0 a two metre rise over the row is removed using the local plane.
        points = np.zeros(6, dtype=POINT)
        points["z"] = [11500, 10100, 10500, 9900, 11100, 8800]
        points["ret"] = [1, 1, 1, 2, 2, 1]
        points["nret"] = [2, 1, 2, 2, 2, 1]
        points["strip"] = [12, 13, 14, 14, 12, 15]
        points["cls"] = [5, 1, 4, 2, 3, 1]
        return dict(points=points, i=np.arange(6), address=np.array([1, 0, 0, 0, 1, 2]),
                    x=np.array([3., .5, .5, .5, 5.999, 7.]), y=np.full(6, 1.5),
                    centers=np.array([[1.5, 1.5], [4.5, 1.5], [7.5, 1.5]]),
                    surface=np.array([[100., 1., 0.], [110., 0., 0.], [np.nan]*3]),
                    first=np.array([2, 1, 1]), over2=np.array([1, 1, 0]),
                    over5=np.array([1, 0, 0]))

    def test_before_rounding_and_order(self):
        a = profile(**self.plot())
        m = json.loads(a["profile"].tobytes())
        self.assertEqual((m["eligible"], m["sampled"], m["without_ground"]), (5, 5, 1))
        self.assertEqual((m["covered_cells"], m["occupied_cells"]), (2, 2))
        self.assertEqual(a["ordinal"].tolist(), [1, 2, 3, 0, 4])
        self.assertEqual(a["x_cm"].tolist(), [50, 50, 50, 300, 599])
        self.assertEqual(a["z_cm"].tolist(), [10100, 10500, 9900, 11500, 11100])
        self.assertEqual(a["height_mm"].tolist(), [2000, 6000, 0, 5000, 1000])
        self.assertEqual(a["strip"].tolist(), [13, 14, 14, 12, 12])
        self.assertEqual(m["first"], [0, 1, 1, 1]+[0]*7)
        self.assertEqual([sum(c) for c in m["by_class"]], [1]*5)

    def test_profile_caps_the_plot_only(self):
        n = LIMIT*2
        p = np.zeros(n, dtype=POINT)
        p["ret"] = p["nret"] = p["cls"] = 1
        c = np.arange(n) % 2
        a = profile(p, np.arange(n), c, 3*c+1., np.ones(n),
                    np.array([[1.5, 1.5], [4.5, 1.5]]), np.zeros((2, 3)),
                    np.array([LIMIT, LIMIT]), np.zeros(2), np.zeros(2))
        m = json.loads(a["profile"].tobytes())
        self.assertEqual((m["sampled"], m["eligible"]), (LIMIT, n))
        self.assertEqual((m["by_class"][0][1], m["first"][1]), (n, n))
        self.assertEqual(len(np.unique(a["ordinal"])), LIMIT)
        self.assertEqual(int(np.sum(a["x_cm"] < 300)), LIMIT//2)

    def test_empty_and_inconsistent(self):
        args = self.plot()
        for change in [dict(i=args["i"][::-1]), dict(i=args["i"]+1),
                       dict(address=args["address"]-1), dict(over2=np.zeros(3)),
                       dict(x=np.ones(6))]:
            with self.assertRaises(ValueError):
                profile(**{**args, **change})
        args["surface"][:] = np.nan
        args["over2"][:] = args["over5"][:] = 0
        a = profile(**args)
        m = json.loads(a["profile"].tobytes())
        self.assertEqual((m["eligible"], m["sampled"], m["without_ground"]), (0, 0, 6))

    def test_both_sources_and_activity_bound(self):
        data = profile(**self.plot())
        m = dict(id="AC12", surface_sha256="a"*64, clip_sha256="b"*64)
        raw = archive(m, data)
        self.assertEqual(raw, archive(m, profile(**self.plot())))
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp)/"AC12.npz"
            p.write_bytes(raw)
            summary, points = read_section(p, "a"*64, "b"*64)
            self.assertEqual(summary["eligible"], 5)
            self.assertEqual(points["ret"].tolist(), [1, 1, 2, 1, 2])
            for src, clip in (("z", "b"*64), ("a"*64, "z")):
                with self.assertRaises(ValueError):
                    read_section(p, src, clip)
            other = p.with_name("12.npz")
            other.write_bytes(raw)
            with self.assertRaises(ValueError):
                read_section(other, "a"*64, "b"*64)
            data["ordinal"][1] = data["ordinal"][0]
            damaged = p.parent/"broken"
            damaged.mkdir()
            broken = damaged/p.name
            broken.write_bytes(archive(m, data))
            with self.assertRaises(ValueError):
                read_section(broken, "a"*64, "b"*64)
