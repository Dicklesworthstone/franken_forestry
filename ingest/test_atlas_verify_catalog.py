"""Retained-file integrity checks use only the standard library."""
from hashlib import sha256
from html import escape
from pathlib import Path
import tempfile
import unittest

from atlas_guide import Anchors
import atlas_verify_catalog as audit


def pin(data):
    return sha256(data).hexdigest()


class FileInventory(unittest.TestCase):
    def test_filter_inputs_agree_with_per_activity_flight_tables(self):
        days = [{f"{year}-08-15": 25} for year in range(2010, 2026, 2)]
        days[-1] = {"2024-08-01": 18, "2024-08-02": 7}
        photos, dates = {}, {}
        for i, hist in enumerate(days):
            year = str(2010+2*i)
            photos[i] = dict(campaign=year, valid="24" if i == 0 else "25", centers="25")
            dates[i] = dict(campaign=year, completed="2017-04-09", days=str(len(hist)),
                            dates=";".join(hist), centers_by_date=";".join(map(str, hist.values())))
        names = ("deep", "far", "season", "shared")
        results = {k: dict(reason="ok", contrast="0.0") for k in (*names, "primary")}
        results["primary"].update(change_in="-0.1", change_out="-0.1", weight="550", matched="1")
        results["prior"] = dict(reason="no_pair", contrast="")
        shift = dict(reason="ok", weight=540, values=[0., .1, -.1, .2, 0.], maximum=.2, spans=True)
        alignment = dict(reason="ok", weight="540", center="0", north=".1", east="-.1", south=".2",
                         west="0", max_change=".2", spans_zero="True")
        flight = dict(days=days, mixed=True, partial=True, reason="ok", contrast=0., prior=None,
                      inside=-.1, outside=-.1, weight=550, matched=1,
                      prior_reason="no_pair", alternatives={k: dict(reason="ok", value=0.) for k in names},
                      shift=shift)
        row = dict(id="23", area=dict(centers_1m=25), completed="2017-04-09")

        def check(f, a=alignment):
            audit.flight_values(dict(row, flight=f), photos, dates, results, a)

        check(flight)
        for change in (dict(mixed=False), dict(partial=False), dict(days=days[::-1]), dict(contrast=None),
                       dict(inside=.1), dict(outside=None), dict(weight=551), dict(matched=2),
                       dict(prior=0.), dict(prior_reason="ok"), dict(shift=dict(shift, maximum=0.)),
                       dict(shift=dict(shift, values=shift["values"][::-1])),
                       dict(alternatives=dict(flight["alternatives"], deep=dict(reason="ok", value=.1)))):
            with self.subTest(change=change), self.assertRaisesRegex(ValueError, "aerial measurements for 23"):
                check(dict(flight, **change))
        unavailable = dict(reason="too_few", weight=0, values=None, maximum=None, spans=None)
        check(dict(flight, shift=unavailable), dict(reason="too_few", weight="0"))
        no_shift = {k: v for k, v in flight.items() if k != "shift"}
        check(no_shift, None)
        with self.assertRaises(ValueError):
            check(flight, None)

    def test_overlapping_activities_must_link_both_ways(self):
        def record(key, *peers):
            return dict(id=key, area=dict(links=[[peer, .13] for peer in peers]))
        def compare(*records):
            audit.overlap_links(dict(rows=records, repeated=dict(pairs={"1-2": []})))
        a, b = record("1", "2"), record("2", "1")
        compare(a, b, record("3"))
        for rows in ((a,), (a, record("2")), (a, record("2", "2")),
                     (record("1", "2", "2"), record("2")), (a, b, record("3", "1"))):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                compare(*rows)

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name).resolve()

    def test_no_traversal_or_references_outside_the_data_directory(self):
        page = self.root/"view.html"
        page.write_bytes(b"body")
        self.assertEqual(audit.local(self.root, page.name), page)
        (self.root/"alias.html").symlink_to(page)
        for name in ("../view.html", "./view.html", "alias.html", "missing", str(page), "%2E%2E/view"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                audit.local(self.root, name)
        with self.assertRaises(ValueError):
            audit.read('{"rows":[1],"rows":[2]}')
        with self.assertRaises(ValueError):
            audit.read('{"records":{"AC1":{},"AC1":{"different":true}}}')

    def test_different_edition_stops_before_opening_files(self):
        (self.root/"atlas.json").write_bytes(b"changed")
        with self.assertRaisesRegex(ValueError, "Different atlas manifest"):
            audit.verify(self.root, pin=pin(b"expected"))

    def test_stale_files_missing_files_and_same_length_changes(self):
        data = b"abc"
        info = dict(bytes=len(data), sha256=pin(data))
        expected = {"01.js": info, "current/01.js": info}
        (self.root/"current").mkdir()
        (self.root/"01.js").write_bytes(data)
        (self.root/"._01.js").write_bytes(b"resource fork")
        with self.assertRaisesRegex(ValueError, "stale"):
            audit.asset_set(self.root, expected, quick=True)
        frame = self.root/"current/01.js"
        frame.write_bytes(data)
        self.assertEqual(audit.asset_set(self.root, expected), 6)
        frame.write_bytes(b"cba")
        self.assertEqual(audit.asset_set(self.root, expected, quick=True), 6)
        with self.assertRaisesRegex(ValueError, "Different bytes"):
            audit.asset_set(self.root, expected)
        frame.write_bytes(b"bad size")
        with self.assertRaisesRegex(ValueError, "Different size"):
            audit.asset_set(self.root, expected, quick=True)
        (self.root/"current/old.js").write_bytes(data)
        with self.assertRaisesRegex(ValueError, "stale"):
            audit.asset_set(self.root, expected, quick=True)

    def test_every_page_target_is_checked_in_both_directions(self):
        path = self.root/"index.html"
        page = b'<a href="guide.html">Guide</a><a href="#metric">Value</a><div id="metric"></div>'
        path.write_bytes(page)
        audit.parse_page(path, pin(page), {"guide.html"})
        for targets in (set(), {"guide.html", "forgotten.pdf"}):
            with self.assertRaises(ValueError):
                audit.parse_page(path, pin(page), targets)
        external = page+b'<a href="https://example.org">more</a>'
        path.write_bytes(external)
        with self.assertRaises(ValueError):
            audit.parse_page(path, pin(external), {"guide.html"})
        audit.parse_page(path, pin(external), {"guide.html"}, guide=True)

    def test_embedded_method_bytes_must_match_after_html_decoding(self):
        name, source = "ingest/method.py", "a = 6 < 7 and '&amp;' != '&'\n"
        anchor = "ref-"+pin(name.encode())[:16]
        digest = pin(source.encode())
        build = dict(inputs={"docs/timberland/README.md": pin(b"guide"), name: digest},
                     repository_links=1, publisher_links=0)
        box = (f'<details id="{anchor}"><summary>{name}</summary><p>SHA-256 <code>{digest}</code></p>'
               f'<pre tabindex="0">{escape(source)}</pre></details>')
        parser = Anchors()
        parser.feed(f'<a href="#{anchor}">Method</a>'+box)
        audit.attachments(box, parser, build)
        for body in (box+box, box.replace("7 and", "5 and"), box.replace(name, "old.py"), ""):
            with self.assertRaises(ValueError):
                audit.attachments(body, parser, build)
