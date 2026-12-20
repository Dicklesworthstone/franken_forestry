"""Portable source controls and optional GIS tests on known terrain."""
import importlib.util
import sqlite3
import tempfile
import unittest

from atlas_capture import source, validate_response
from lidar_capture import Source, ORIGIN
from lidar_footprints import phase, wkb
from lidar_points import manifest, pack, sha
from lidar_tiles import coords, source_name, tile_bounds, validate_hierarchy, validate_schema

ROOT = "0-0-0-0"
NAME = "LA_CPRA_B5_2019"
GIS = all(importlib.util.find_spec(x) for x in ("numpy", "scipy", "shapely", "laspy", "rasterio"))


def schema():
    return dict(dataType="laszip", hierarchyType="json", srs=dict(horizontal="3857"),
                bounds=[0, 0, 0, 8, 8, 8],
                schema=[dict(name=name, scale=.01, offset=0) for name in
                        ["X", "Y", "Z", "ReturnNumber", "NumberOfReturns", "Classification"]],
                points=123)


class Inputs(unittest.TestCase):
    def test_whole_acquisition_period(self):
        for end, start, expected in [
                ("2019-02-03", "2019-01-01", "before"),
                ("2020-03-01", "2020-02-29", "overlap"),
                ("2021-01-01", "2020-03-01", "after"),
                (None, "2018-01-01", "unknown")]:
            self.assertEqual(phase(start, end, "2020-02-29"), expected)
        with self.assertRaises(ValueError):
            phase("2025-01-02", "2025-01-01", "2023-01-01")

    def test_geopackage_ignores_only_declared_envelope(self):
        geom = b"\x01\x03\0\0\0"
        for flag, order in [(0, "big"), (1, "little")]:
            for code, length in enumerate([0, 32, 48, 48, 64]):
                data = (b"GP\0" + bytes([flag | code << 1]) + (4269).to_bytes(4, order) +
                        b"x"*length + geom)
                self.assertEqual(wkb(data), geom)
                with self.assertRaises(ValueError):
                    wkb(data[:-1])
        with self.assertRaises(ValueError):
            wkb(b"GP\0\1" + (4326).to_bytes(4, "little") + geom)

    def test_hierarchy_demands_all_ancestors(self):
        valid = {ROOT: 1, "1-0-0-0": 3, "1-0-0-1": -1, "2-1-0-0": 1}
        validate_hierarchy(ROOT, valid)
        self.assertEqual(tile_bounds(schema()["bounds"], "2-1-2-3"), [2, 4, 6, 4, 6, 8])
        for change in [{ROOT: -1}, {"1-0-0-0": -1}, {"1-0-0-0": True},
                       {"1-0-1-1": 0}, {"1-1-1-1": -2}, {"2-0-3-1": 1}]:
            with self.assertRaises(ValueError):
                validate_hierarchy(ROOT, {**valid, **change})
        for node in ("01-0-0-0", "1-2-0-0", "33-0-0-0", "../root", "1-0--1-1"):
            with self.assertRaises(ValueError):
                coords(node)

    def test_sources_must_match_block_and_count(self):
        unit = dict(name="LA_Bayou_Nezpique_B1_2018", vertical="5703",
                    link="https://example.invalid/LA_Bayou_Nezpique_B1_2018")
        name = source_name(unit)
        row = dict(path=f"s3://example.invalid/{name}/xyz", points=123, inserted=False)
        self.assertEqual(manifest(name, schema(), [row])["flag_false"], 1)
        for rows in [[row, row], [dict(row, points=9)], [dict(row, path="other/project")]]:
            with self.assertRaises(ValueError):
                manifest(name, schema(), rows)
        for invalid in [dict(unit, vertical="unknown"), dict(unit, link="other/project")]:
            with self.assertRaises(ValueError):
                source_name(invalid)
        for bad in [dict(srs=dict(horizontal="4269")), dict(bounds=[0]*6), dict(dataType="binary")]:
            with self.assertRaises(ValueError):
                validate_schema({**schema(), **bad})

    def test_changed_cache_bytes_or_origin_refuse(self):
        key = NAME + "/ept.json"
        raw = pack(schema())
        with tempfile.TemporaryDirectory() as d:
            with Source(d, writable=True) as s:
                s.db.execute("insert into objects values(?,?,?,?,?,?)",
                             (key, ORIGIN+key, "2026-01-01T00:00Z", len(raw), sha(raw), raw))
                s.db.commit()
                self.assertEqual(s.get_json(key), schema())
                with self.assertRaises(sqlite3.IntegrityError):
                    s.db.execute("update objects set bytes=0")
                s.db.execute("update objects set body=?", (raw[::-1],))
                with self.assertRaises(ValueError):
                    s.read(key)
                s.db.execute("update objects set body=?,url='other'", (raw,))
                with self.assertRaises(ValueError):
                    s.read(key)
            with Source(d) as s:
                with self.assertRaises(ValueError):
                    s.fetch([key])

    def test_resumed_raster_requires_matching_entity_and_range(self):
        r = {"bytes": 25, "etag": '"z"'}
        h = {"Content-Length": "10", "Content-Range": "bytes 15-24/25", "ETag": '"z"'}
        validate_response(15, 206, h, r)
        for start, code, headers in [(15, 200, h), (14, 206, h), (15, 206, dict(h, ETag='"v"')),
                                     (15, 206, {**h, "Content-Range": "bytes 14-23/25"})]:
            with self.assertRaises(ValueError):
                validate_response(start, code, headers, r)
        for k in ["../", "1985", 2026, 1984]:
            with self.assertRaises(ValueError):
                source(k)


@unittest.skipUnless(GIS, "Run on the data volume with the documented GIS libraries")
class Terrain(unittest.TestCase):
    def test_planar_hillside_tilt_is_removed_at_the_observation(self):
        import numpy as np
        from lidar_terrain import estimate, evaluate, held_out, holdout_errors

        xy = np.indices((90, 90)).reshape(2, -1).T + .5
        z = 86. + xy[:, 0]*.18 - .06*xy[:, 1]
        bins = np.column_stack([xy, z])
        self.assertEqual(held_out(bins).sum(), 9*36)
        centers = np.array([[12., 15.], [32., 28.]])
        fit = estimate(bins, centers)
        np.testing.assert_allclose(fit[:, 1:3], [[.18, -.06]]*2, atol=1e-12)
        points = np.array([[12.3, 14.25], [31.4, 28.9]])
        ref = 86. + points[:, 0]*.18 - .06*points[:, 1]
        pred = evaluate(points, fit, centers, np.array([0, 1]))
        np.testing.assert_allclose(pred, ref, atol=1e-12)
        _, _, err = holdout_errors(bins, np.ones(900, bool), 30)
        self.assertEqual(len(err), 324)
        self.assertLess(np.max(np.abs(err)), 1e-10)

    def test_terrain_requires_surrounding_support_and_rejects_outlier(self):
        import numpy as np
        from lidar_terrain import estimate
        xy = np.indices((12, 12)).reshape(2, -1).T + .5
        bins = np.column_stack([xy, np.full(len(xy), 53.)])
        bins[65, 2] = 353.
        fit = estimate(bins, np.array([[6., 6.], [-1., 6.], [50., 6.]]))
        self.assertAlmostEqual(fit[0, 0], 53.)
        self.assertTrue(np.isnan(fit[1:]).all())
        self.assertTrue(np.isnan(estimate(bins[:12], np.array([[.5, 6.]]))).all())

    def test_each_worker_builds_its_own_point_index(self):
        from concurrent.futures import ThreadPoolExecutor
        import threading
        import shapely as sh
        from lidar_points import prepared
        shape = sh.box(0, 0, 10, 10)
        with self.assertRaises(TypeError):
            prepared(shape)
        data = sh.to_wkb(shape)
        start = threading.Barrier(2, timeout=15)

        def locate(_):
            polygon = prepared(data)
            start.wait()
            self.assertIs(prepared(data), polygon)
            self.assertTrue(sh.is_prepared(polygon))
            self.assertEqual(sh.intersects_xy(polygon, [0, 5, 11], [0, 5, 10]).tolist(),
                             [True, True, False])
            return id(polygon)

        with ThreadPoolExecutor(max_workers=2) as workers:
            first, second = workers.map(locate, range(2))
        self.assertNotEqual(first, second)

    def test_laz_projection_count_extent_flags_and_clip(self):
        import io
        import numpy as np
        import laspy
        from pyproj import CRS
        import shapely as sh
        from lidar_points import clip, POINT
        from lidar_terrain import support_mask

        header = laspy.LasHeader(point_format=1, version="1.2")
        header.add_crs(CRS.from_epsg(3857))
        header.add_extra_dim(laspy.ExtraBytesParams(name="ClassFlags", type="uint8"))
        cloud = laspy.LasData(header)
        cloud.x = np.arange(1, 7, dtype=float)
        cloud.y = np.arange(1, 7, dtype=float)
        cloud.z = np.arange(1, 7, dtype=float)
        cloud.classification = np.full(6, 2, dtype=np.uint8)
        cloud.return_number = np.ones(6, dtype=np.uint8)
        cloud.number_of_returns = np.ones(6, dtype=np.uint8)
        cloud.ClassFlags = np.array([0, 1, 2, 4, 8, 0], dtype=np.uint8)
        buf = io.BytesIO()
        cloud.write(buf, do_compress=True)
        payload = buf.getvalue()
        shapes = {"a": sh.to_wkb(sh.box(0, 0, 5.5, 5.5)), "b": sh.to_wkb(sh.box(7, 7, 8, 8))}
        _, _, _, result = clip(schema(), ROOT, 6, shapes, payload)
        self.assertEqual(result["b"][0], 0)
        pts = np.frombuffer(result["a"][2], dtype=POINT)
        self.assertEqual(list(pts["z"]), [100, 200, 300, 400, 500])
        self.assertEqual(support_mask(pts).tolist(), [True, False, True, False, False])
        for node, n in [(ROOT, 7), ("1-1-1-1", 6)]:
            with self.assertRaises(ValueError):
                clip(schema(), node, n, shapes, payload)

    def test_zero_above_threshold_and_missing_canopy_are_different(self):
        import numpy as np
        from lidar_surfaces import first_stats
        data = first_stats(np.array([0, 0, 1, 2, 2]), np.array([1., 2., np.nan, 5., 8.]), 4)
        self.assertEqual(data["over2"].tolist(), [0, 0, 2, 0])
        self.assertEqual(data["over5"].tolist(), [0, 0, 1, 0])
        self.assertEqual(data["p95"][[0, 2]].tolist(), [2., 8.])
        self.assertTrue(np.isnan(data["p95"][[1, 3]]).all())
