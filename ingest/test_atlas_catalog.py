"""Offline acceptance tests for the field index. No geospatial libraries required."""
import base64
import gzip
import json
from pathlib import Path
import tempfile
import unittest

import atlas_catalog as catalog
from atlas_guide import Anchors, EXAMPLES, example_links, supporting_files


def sample():
    row = dict(id="AC0001", state="TX", district="One", activity="Thin", completed="2025-01-01",
               routed=False, acres=0.5, phase="after", x=1, y=3, script_sha256="a"*64, sha256="c"*64,
               samples=120000, returns=500000, centers=1102, supported=1100, shared=0, observed=11,
               nearby=0, height=0., removal=0)
    event = dict(activity_cn=row["id"], state=row["state"], district=row["district"],
                 activity=row["activity"], completed=row["completed"], registry_id="", reported_acres="0.5")
    return row, event


class PublishedAtlas(unittest.TestCase):
    def test_worked_examples_are_local_and_unambiguous(self):
        from html import escape
        codes = ["<p><code>"+escape(fragment)+"</code></p>" for fragment in EXAMPLES]
        for target in ("index.html", "check-atlas.html"):
            parser = Anchors()
            parser.feed(example_links("\n".join(codes), target))
            self.assertEqual(parser.links, {target+fragment for fragment in EXAMPLES})
            self.assertFalse(parser.external)
            for broken in (codes[:-1], codes+[codes[0]]):
                with self.assertRaisesRegex(ValueError, "example"):
                    example_links("\n".join(broken), target)

    def test_counts_keys_and_observation_window(self):
        row, event = sample()
        box = [0, 0, 100, 100]
        catalog.validate(row, event, box)
        for edit in (dict(id="001"), dict(phase="unknown"), dict(x=0), dict(routed=True),
                     dict(sha256="x"*64), dict(supported=1300), dict(returns=5000), dict(nearby=-1),
                     dict(observed=True), dict(observed=0), dict(removal=None), dict(removal=12),
                     dict(removal=False), dict(removal=0.5),
                     dict(completed="2026-01-01"), dict(supported=0), dict(height=None)):
            with self.subTest(edit=edit), self.assertRaises(ValueError):
                catalog.validate({**row, **edit}, event, box)
        row["completed"] = event["completed"] = "2026-02-11"
        with self.assertRaises(ValueError):
            catalog.validate(row, event, box)
        row.update(observed=0, removal=None, supported=0, height=None)
        catalog.validate(row, event, box)

    def test_selection_matches_the_primary_record_and_its_raster(self):
        row, _ = sample()
        key, tif = row["id"], "b"*64
        row.update(survey_position="before", comparison="ok")
        comparison = dict(activity_cn=key, method="primary", survey_position="before", reason="ok",
                          difference_height_m=0., difference_cover_pp=-1.25)
        summary = dict(activity_cn=key, geotiff_sha256=tif, median_cell_p95_m=0., supported=1100,
                       surfaces_sha256="3"*64, core_centers=979)
        annual = dict(activity_cn=key, footprint_completed_observed="11", footprint_completed_removal="0")

        def packet(**edit):
            header = json.dumps(dict(id=key, version=1, summary=summary, chronology=annual,
                                     structure=dict(variants=[{**comparison, **edit}]))).encode()
            header += b" "*(-len(header) % 4)
            return gzip.compress(len(header).to_bytes(4, "little")+header+b"grid")

        catalog.selection_context(packet(), row, tif)
        self.assertEqual(row["contrast"], [0., -1.25])
        for changed in (dict(method="wide"), dict(survey_position="after"), dict(reason="unsupported"),
                        dict(activity_cn="AC0002"), dict(difference_height_m=None),
                        dict(difference_cover_pp=False), dict(difference_height_m=float("nan"))):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                catalog.selection_context(packet(**changed), row, tif)
        for field, other in (("height", 0.2), ("observed", 10), ("removal", 1), ("supported", 1099)):
            with self.subTest(field=field), self.assertRaises(ValueError):
                catalog.selection_context(packet(), {**row, field: other}, tif)
        for data, pin in ((packet(), "0"*64), (gzip.compress(b"\x00"*8), tif), (packet()+b"!", tif)):
            with self.assertRaises(ValueError):
                catalog.selection_context(data, row, pin)

        row.update(observed=0, removal=None, comparison="no_year")
        comparison.update(reason="no_year", difference_height_m=None, difference_cover_pp=None)
        for empty in ("", "0"):
            annual.update(footprint_completed_observed=empty, footprint_completed_removal=empty)
            catalog.selection_context(packet(), row, tif)
            self.assertEqual(row["contrast"], [None, None])
        annual["footprint_completed_removal"] = "1"
        with self.assertRaises(ValueError):
            catalog.selection_context(packet(), row, tif)

    def test_inline_catalog_cannot_close_script(self):
        obj = dict(text="</script>\n<script>alert(1)</script>", tree="山 & <pine>")
        encoded = catalog.embed(obj)
        self.assertNotIn("<", encoded)
        self.assertEqual(json.loads(encoded), obj)
        with self.assertRaises(ValueError):
            catalog.embed(dict(value=float("nan")))

    def test_script_and_packet_are_distinct_receipts(self):
        with tempfile.TemporaryDirectory() as d:
            row, _ = sample()
            data = b"packet"
            path = Path(d)/"AC0001.js"
            packet = b'window.fieldRecord("AC0001","'+base64.b64encode(data)+b'");\n'
            row.update(bytes=len(packet), script_sha256=catalog.sha(packet), sha256=catalog.sha(data))
            path.write_bytes(packet)
            catalog.check_script(path, row)
            for changed in (packet.replace(b"AC0001", b"AC0100"), packet+b"alert(0)",
                            packet.replace(base64.b64encode(data), base64.b64encode(b"changed"))):
                path.write_bytes(changed)
                with self.assertRaises(ValueError):
                    catalog.check_script(path, row)
                changed_row = dict(row, bytes=len(changed), script_sha256=catalog.sha(changed))
                with self.assertRaises(ValueError):
                    catalog.check_script(path, changed_row)

    def test_published_page_is_immutable_and_replay_never_creates(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            plane = root/"index.html"
            plane.write_bytes(b"retained")
            with self.assertRaises(ValueError):
                catalog.install(root, {"guide.html": b"new", "index.html": b"replacement"})
            with self.assertRaises(ValueError):
                catalog.install(root, {"guide.html": b"new"}, replay=True)
            with self.assertRaises(ValueError):
                catalog.install(root, {"index.html": b"draft"}, sample=True)
            with self.assertRaises(ValueError):
                catalog.install(root, {"check-atlas.html": b"draft"})
            self.assertFalse((root/"guide.html").exists())
            self.assertEqual(plane.read_bytes(), b"retained")

    def test_anchor_checks_include_internal_targets(self):
        anchors = Anchors()
        anchors.feed('<a href="index.html">Atlas</a><a href="#method">Guide</a>')
        with self.assertRaises(ValueError):
            anchors.check({"index.html"})
        anchors.feed('<h2 id="method">Guide</h2>')
        anchors.check({"index.html"})
        with self.assertRaises(ValueError):
            anchors.feed('<h2 id="method">Obsolete</h2>')

    def test_follow_indirect_map_links_once_and_pin_nested_files(self):
        with tempfile.TemporaryDirectory() as d:
            base = Path(d)
            a, b = base/"national", base/"us-timberland"
            a.mkdir()
            b.mkdir()
            (a/"index.html").write_text('<a href="README.md">Methods</a><a href="https://example.org">Source</a>')
            (a/"README.md").write_text("[FIA](../us-timberland/atlas.html) [Map](index.html)")
            leaf = b/"atlas.html"
            leaf.write_text('<a href="areas.csv">Data</a>')
            direct = {"national/index.html"}
            with self.assertRaisesRegex(ValueError, "areas.csv"):
                supporting_files(base, direct)
            (b/"areas.csv").write_bytes(b"test")
            info = supporting_files(base, direct)
            self.assertEqual((info["pages"], info["links"]), (3, 4))
            self.assertEqual(len(info["files"]), 3)
            self.assertEqual(info["files"]["us-timberland/areas.csv"],
                             dict(bytes=4, sha256=catalog.sha(b"test")))
            (base/"tmp").mkdir()
            (base/"tmp/old.html").write_text("obsolete")
            for ref in ('<a href="../tmp/old.html">old</a>', '<script src="https://example.org"></script>',
                        '<a href="#missing">here</a>', '<a href="file:///tmp/page">outside</a>'):
                leaf.write_text(ref)
                with self.subTest(ref=ref), self.assertRaises(ValueError):
                    supporting_files(base, direct)

    def test_review_keeps_full_data_paths_and_uses_isolated_navigation(self):
        with tempfile.TemporaryDirectory() as d:
            base = Path(d)
            for group in catalog.FILES.values():
                for key in group:
                    path = base/key
                    path.parent.mkdir(exist_ok=True, parents=True)
                    path.write_bytes(b"test")
            links, files = catalog.resources(base, base/"structure/inspect", False, "../../")
            self.assertIn('href="check-replay.json"', links)
            self.assertIn('href="check-guide.html"', links)
            self.assertIn("../../structure/aerial/views.json", files)
            self.assertNotIn('href="atlas.json"', links)
            with self.assertRaises(ValueError):
                catalog.generate(base, base/"tmp/check", sample=True, review=True)
            (base/"structure/aerial/images.json").write_bytes(b"")
            with self.assertRaisesRegex(ValueError, "images.json"):
                catalog.resources(base, base/"structure/inspect", False, "../../")

    def test_catalog_uses_no_test_directories(self):
        paths = [k for group in catalog.FILES.values() for k in group]
        self.assertEqual(len(set(paths)), len(paths))
        for path in paths:
            self.assertNotRegex(path, r"tmp|retired|preview|checked|\.\.|^/")
        template = (catalog.HERE/catalog.ASSETS[0]).read_text(encoding="utf-8")
        self.assertIn("default-src 'none'", template)
        self.assertNotIn("http:", template)
        for name in catalog.ASSETS[2:]:
            code = (catalog.HERE/name).read_text(encoding="utf-8")
            self.assertNotIn("</script", code.lower())
