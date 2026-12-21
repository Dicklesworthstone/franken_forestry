"""Cohort and source isolation tests. Use real on-disk SQLite databases offline."""
from base64 import b64encode
from hashlib import sha256
from importlib.util import find_spec
from pathlib import Path
from struct import pack
import tempfile
import unittest

import atlas_verify_pairs as audit

GIS = all(find_spec(m) for m in ("numpy", "pyproj", "shapely", "rasterio", "scipy", "laspy"))
if GIS:
    import numpy as np
    from atlas_payload import encode
    from atlas_second_survey import alternate, Supplement
    from atlas_survey_pairs import cell_rows, compare, package, paired
    from lidar_capture import ORIGIN, Source


class PairedReader(unittest.TestCase):
    def test_archived_ground_and_structure_use_separate_masks(self):
        raw = dict(cell=pack("<3i", 1, 2, 4), core=bytes([1, 0, 0]), ground=pack("<3f", 0, 4, float("nan")),
                   first=pack("<3i", 1, 0, 3), p95=pack("<3f", 0, float("nan"), float("nan")), over5=bytes(12))
        a, b, c = audit.cells(raw)
        self.assertEqual(a, (1, True, 0, 1, 0, 0))
        self.assertEqual(b, (2, False, 4, 0, None, None))
        self.assertEqual(c, (4, False, None, 3, None, None))
        for patch in ({"cell": pack("<3i", 1, 1, 4)}, {"first": bytes(12)}, {"over5": pack("<3i", 0, 0, 1)}):
            with self.assertRaises(ValueError):
                list(audit.cells(dict(raw, **patch)))

    def test_measured_zero_is_present_even_in_the_other_study(self):
        self.assertEqual(audit.state(0, None), "primary_only")
        self.assertEqual(audit.state(None, 0), "second_only")
        self.assertEqual(audit.state(0, 0), "both")
        self.assertEqual(audit.state(None, None), "neither")

    def test_denominator_uses_paired_centers_and_marker_is_not_a_zero(self):
        region = audit.Region()
        for i in range(100):
            region.add((i, True, 100, 20, 5.0, 2), (i, True, 95, 10, 7.0, 3))
        region.add((101, False, 0, 1, 0., 0), (101, False, None, 5, None, None))
        self.assertEqual(region.counts["structure_both"], 100)
        self.assertEqual(region.counts["ground_primary_only"], 1)
        self.assertIsNone(audit.differences(region.delta["p95_m"][:-1])["mean"])
        self.assertEqual(audit.differences(region.delta["cover5_pp"])["mean"], 20.)
        self.assertEqual(audit.differences(region.delta["ground_m"])["mean"], -5.)


@unittest.skipUnless(GIS, "Requires the GIS runtime")
class SecondSurvey(unittest.TestCase):
    a = dict(fid=1, fraction=.75, phase="before", full=False)
    b = dict(fid=2, fraction=.75, phase="after", full=False)

    def test_tied_area_and_measured_coverage_never_reorder_the_surveys(self):
        self.assertEqual(alternate([self.b, self.a], dict(self.a, supported=0)), self.b)
        self.assertEqual(alternate([self.a, self.b], dict(self.a, supported=200)), self.b)
        smaller = dict(self.a, fraction=.5)
        self.assertEqual(alternate([self.b, smaller], self.b), smaller)
        self.assertIsNone(alternate([self.a], self.a))
        with self.assertRaisesRegex(ValueError, "Primary"):
            alternate([self.a, self.b], self.b)

    def test_unexpected_rosters_fail(self):
        for units in ([], [self.a, self.a], [self.a, self.b, dict(self.b, fid=3)]):
            with self.assertRaisesRegex(ValueError, "count"):
                alternate(units, self.a)

    def test_reuse_binds_time_hash_and_url_without_changing_original(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            out = base/"second"
            out.mkdir()
            key = "project/ept.json"
            row = (key, ORIGIN+key, "2020-01-01T00:00:00Z", 2, sha256(b"{}").hexdigest(), b"{}")
            with Source(base, writable=True) as seed, seed.db:
                seed.db.execute("insert into objects values (?,?,?,?,?,?)", row)
                wrong = "other/ept.json"
                seed.db.execute("insert into objects values (?,?,?,?,?,?)", (wrong, ORIGIN+wrong, *row[2:-1], b"[]"))
            with Source(base) as first:
                with self.assertRaisesRegex(ValueError, "own archive"):
                    Supplement(base, first, writable=True)
                with Supplement(out, first, writable=True) as dest:
                    dest.fetch([key, key])
                    dest.fetch([key])
                    self.assertEqual(dest.added, 1)
                    with self.assertRaisesRegex(ValueError, "Unverifiable"):
                        dest.fetch([wrong])
                with Supplement(out, first) as verify:
                    with self.assertRaisesRegex(ValueError, "Offline"):
                        verify.fetch([key])
                    self.assertEqual(verify.db.execute("select * from objects").fetchall(), [row])
                self.assertEqual(first.db.execute("select count(*) from objects").fetchone(), (2,))


@unittest.skipUnless(GIS, "Requires the GIS runtime")
class PairStudy(unittest.TestCase):
    def test_second_point_callback_handles_empty_views_and_unsigned_strip_ids(self):
        for n in (0, 3):
            fields = {name: np.arange(n, dtype=kind) for name, kind in audit.POINTS.items()}
            fields["strip"][:] = 65535
            packet = encode(dict(id="42", profile=dict(sampled=n, eligible=n)), fields)
            body = b'window.secondPoints("42","'+b64encode(packet)+b'");\n'
            entry = dict(bytes=len(body), sha256=sha256(body).hexdigest(),
                         packet_sha256=sha256(packet).hexdigest(), sampled=n, eligible=n)
            with self.subTest(n=n), tempfile.TemporaryDirectory() as tmp:
                path = Path(tmp)/"42.js"
                path.write_bytes(body)
                _, recovered = audit.view(path, "42", entry, sample=True)
                self.assertEqual(recovered, {k: v.tobytes() for k, v in fields.items()})
                with self.assertRaisesRegex(ValueError, "Different view"):
                    audit.view(path, "42", entry)
                with self.assertRaisesRegex(ValueError, "denominator"):
                    audit.view(path, "42", dict(entry, eligible=n+1), sample=True)
                with self.assertRaisesRegex(ValueError, "denominator"):
                    audit.view(path, "42", dict(entry, sampled=n+1), sample=True)
                with self.assertRaisesRegex(ValueError, "compressed input"):
                    audit.view(path, "42", dict(entry, packet_sha256="0"*64), sample=True)

    @staticmethod
    def record(size=102):
        return dict(cell=np.arange(size, dtype="<i4"), core=np.arange(size) < 99,
                    surface=np.zeros((size, 5), "<f4"), first=np.full(size, 5, "<i4"),
                    over5=np.zeros(size, "<i4"), p95=np.full(size, 4., "<f4"))

    def test_support_states_include_no_returns_and_no_plane(self):
        a, b = self.record(4), self.record(4)
        a["surface"][[0, 2], 0] = np.nan
        a["p95"][[0, 2]] = np.nan
        b["first"][:2] = 0
        b["p95"][:2] = np.nan
        result, _ = compare("7", a, b)
        self.assertEqual(result["ground_both"], 2)
        self.assertEqual([result["structure_"+s] for s in ("neither", "primary_only", "second_only", "both")],
                         [1, 1, 1, 1])
        self.assertIsNone(result["cover5_pp_mean"])
        win = dict(width=2, left=0, top=12)
        x, y, z, w = cell_rows("7", win, a, b)
        self.assertIsNone(x["primary_ground_m"])
        self.assertIsNone(x["second_over5"])
        self.assertEqual((y["primary_first"], y["primary_over5"]), (5, 0))
        self.assertEqual((z["easting_m"], z["northing_m"]), (1.5, 7.5))
        self.assertEqual(w["primary_p95_m"], 4.)

    def test_use_only_common_cells_and_withhold_99(self):
        a, b = self.record(), self.record()
        a["first"][-2:] = 0
        a["p95"][-2:] = np.nan
        b["surface"][:, 0] = -1
        b["p95"][-2:] = 300
        b["p95"][:100] = 6
        b["first"][:50] = 10
        b["over5"][:50] = 2
        x, y = compare("42", a, b)
        self.assertEqual((x["structure_both"], x["p95_m_mean"], x["ground_m_mean"]), (100, 2., -1.))
        self.assertEqual((x["cover5_pp_mean"], x["cover5_pp_mae"]), (10., 10.))
        self.assertEqual(y["structure_both"], 99)
        self.assertIsNone(y["ground_m_mae"])
        self.assertIsNone(y["p95_m_mean"])
        self.assertIsNone(y["cover5_pp_p95_abs"])
        body, entry = package({"activity_cn": "42"}, [x, y], {}, b)
        self.assertEqual(entry["bytes"], len(body))
        self.assertEqual(entry["sha256"], sha256(body).hexdigest())
        self.assertTrue(body.startswith(b'window.secondRecord("42","'))
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)/"42.js"
            complete, receipt = package({"activity_cn": "42", "centers": 102}, [x, y], {}, b)
            path.write_bytes(complete)
            meta, raw = audit.view(path, "42", receipt)
            self.assertEqual(meta["comparisons"], [x, y])
            self.assertEqual(raw["first"], b["first"].tobytes())
            with self.assertRaisesRegex(ValueError, "Different view"):
                audit.view(path, "42", dict(receipt, sha256="0"*64))

    def test_empty_inset_zero_pair_and_misalignment(self):
        a, b = self.record(), self.record()
        a["core"][:] = b["core"][:] = False
        x, y = compare("42", a, b)
        self.assertEqual(x["p95_m_mean"], 0)
        self.assertEqual(y["centers"], 0)
        self.assertIsNone(y["p95_m_mean"])
        b["cell"][-1] += 1
        with self.assertRaisesRegex(ValueError, "Misaligned"):
            list(compare("42", a, b))

    def test_error_quantile_is_interpolated_and_absolute(self):
        values = -np.arange(100, dtype=float)
        row = paired(values)
        self.assertAlmostEqual(row["p95_abs"], 94.05)
        self.assertEqual((row["mean"], row["mae"], row["median_abs"]), (-49.5, 49.5, 49.5))
        with self.assertRaises(ValueError):
            paired(np.array([np.nan]))
