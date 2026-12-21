"""Check grid positions even when the denominators happen to agree."""
from importlib.util import find_spec
from io import BytesIO
import unittest
from zipfile import ZipFile

from atlas_verify_grids import compare, totals, vector

GIS = all(find_spec(m) for m in ("numpy", "pyproj", "shapely", "rasterio"))
if GIS:
    from atlas_grid_membership import mechanism


class Membership(unittest.TestCase):
    def setUp(self):
        self.win = dict(top=30, left=60, width=2, height=2)
        self.a, self.b = b"\1\0\1\5", b"\0\1\5\1"
        self.entry = dict(survey=3, survey_interior=1, aerial=3, aerial_interior=1, surface_sha256="a"*64,
                          edits=[
                              dict(cell=0, e=61.5, n=28.5, layer="footprint", only="survey", factor="projection",
                                   survey_edge_m=.000004, aerial_edge_m=-.000016),
                              dict(cell=1, e=64.5, n=28.5, layer="footprint", only="aerial", factor="projection",
                                   survey_edge_m=-.000003, aerial_edge_m=.000017),
                              dict(cell=2, e=61.5, n=25.5, layer="interior", only="aerial", factor="projection",
                                   survey_edge_m=14.99999, aerial_edge_m=15.00001),
                              dict(cell=3, e=64.5, n=25.5, layer="interior", only="survey", factor="arc",
                                   survey_edge_m=14.99, aerial_edge_m=14.99)])

    def test_equal_counts_can_hide_position_changes_in_both_masks(self):
        totals(self.entry, 3, 1, 3, "a"*64)
        compare(self.a, self.b, self.win, self.entry)
        for edits in ([], self.entry["edits"][:2], self.entry["edits"][2:]):
            partial = dict(self.entry, edits=edits)
            totals(partial, 3, 1, 3, "a"*64)
            with self.assertRaisesRegex(ValueError, "Undocumented"):
                compare(self.a, self.b, self.win, partial)

    def test_reject_unexplained_positions_directions_and_distances(self):
        edits = self.entry["edits"]
        for edit in (dict(only="aerial"), dict(e=64.5), dict(n=25.5), dict(layer="interior"),
                     dict(cell=-1), dict(factor="arc"), dict(survey_edge_m=.000024), dict(aerial_edge_m=.000017)):
            with self.subTest(edit=edit), self.assertRaises(ValueError):
                compare(self.a, self.b, self.win, dict(self.entry, edits=[dict(edits[0], **edit), *edits[1:]]))
        with self.assertRaisesRegex(ValueError, "membership change"):
            compare(self.a, self.b, self.win, dict(self.entry, edits=edits+[edits[-1]]))

    def test_reject_other_source_or_lost_inset(self):
        with self.assertRaises(ValueError):
            totals(self.entry, 3, 1, 3, "b"*64)
        with self.assertRaises(ValueError):
            totals(dict(self.entry, edits=self.entry["edits"][:-1]), 3, 1, 3, "a"*64)
        with self.assertRaises(ValueError):
            compare(self.a, b"\0\1\1\1", self.win, self.entry)

    def test_standard_library_reader_checks_type_shape_and_bounds(self):
        header = b"{'descr': '|b1', 'fortran_order': False, 'shape': (3,), }".ljust(117)+b"\n"
        raw = b"\x93NUMPY\x01\0"+len(header).to_bytes(2, "little")+header+b"\1\0\1"
        with ZipFile(BytesIO(), "w") as archive:
            archive.writestr("core.npy", raw)
            archive.writestr("short.npy", raw[:-1])
            self.assertEqual(vector(archive, "core", "|b1", 3), b"\1\0\1")
            for args in (("core", "|u1", 3), ("core", "|b1", 2), ("short", "|b1", 3)):
                with self.assertRaisesRegex(ValueError, "header"):
                    vector(archive, *args)

    @unittest.skipUnless(GIS, "Requires the GIS runtime")
    def test_attribution_requires_agreement_in_both_orders(self):
        self.assertEqual(mechanism(True, False, False, True), "projection")
        self.assertEqual(mechanism(False, True, False, True), "arc")
        for both in (True, False):
            self.assertEqual(mechanism(False, True, both, both), "interaction")
        with self.assertRaises(ValueError):
            mechanism(True, True, False, False)
