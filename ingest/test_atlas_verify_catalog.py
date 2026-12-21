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


class NationalTables(unittest.TestCase):
    def test_apply_acre_threshold_before_rounding_and_preserve_missing_precision(self):
        area = dict(state="AL", county="Autauga", evaluation="012025")
        for name in audit.INVENTORY:
            area.update({name: "250000", name+"_se_pct": "20", name+"_plots": "3"})
        inventory = {"01001": area, "01003": dict(area, all_acres="249999.9999"),
                     "01005": dict(area, all_removals_ft3_yr_se_pct=""), "01007": dict(area, all_acres="")}
        selected = {k: inventory[k].copy() for k in ("01001", "01005")}
        self.assertEqual(audit.priority_areas(inventory, selected), {"01001"})
        absent = dict(area, all_removals_ft3_yr="")
        self.assertEqual(audit.priority_areas({"01001": absent}, {"01001": absent}), set())
        with self.assertRaisesRegex(ValueError, "selection"):
            audit.priority_areas(inventory, {**selected, "01003": inventory["01003"]})
        with self.assertRaisesRegex(ValueError, "reporting code"):
            audit.priority_areas({"1001": area}, {"1001": area})
        for change in (dict(all_removals_ft3_yr_se_pct="0"), dict(evaluation="12025"),
                       dict(all_volume_ft3_plots="2"), dict(all_growth_ft3_yr="0")):
            with self.subTest(change=change), self.assertRaisesRegex(ValueError, "01005"):
                audit.priority_areas(inventory, {**selected, "01005": {**selected["01005"], **change}})

    def test_priority_table_preserves_owner_subtotals_rank_flags_and_historical_codes(self):
        first = {m: "1" for m in audit.INVENTORY}
        first.update(all_acres="250000.02", public_acres="1000.01", private_acres="249000.01")
        last = dict(first, all_acres="250000.01", all_growth_ft3_yr="", private_acres="249000")
        original = {"01001": last, "02201": first}
        areas = {"01001": {"matches_2024_code": "True"}, "02201": {"matches_2024_code": "False"}}
        major = {"02201": dict(first, **areas["02201"], all_four_reported="True", all_four_se_at_most_20pct="True"),
                 "01001": dict(last, **areas["01001"], all_four_reported="False", all_four_se_at_most_20pct="False")}

        def check(rows, missing=("02201",)):
            audit.priority_table(original, areas, rows, missing, {"02201"})

        check(major)
        with self.assertRaisesRegex(ValueError, "order"):
            check(dict(reversed(major.items())))
        with self.assertRaisesRegex(ValueError, "02201"):
            check(major, ())
        for field in ("public_acres", "private_acres", "all_four_reported",
                      "all_four_se_at_most_20pct", "matches_2024_code"):
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "01001"):
                check({**major, "01001": {**major["01001"], field: ""}})

    def test_joint_support_requires_all_inputs_in_the_same_area(self):
        row = dict.fromkeys(audit.GRIDS, "1")
        row.update(state="AL", matches_2024_code="True", wesm_lidar_nodes="2", in_state_network_km="0.1",
                   all_acres="250000.004", echo_sawmill_candidates="0")
        areas = {"01001": row, "01003": dict(row, lcms_2023_pixels="0"), "01005": dict(row, wesm_lidar_nodes=""),
                 "01007": dict(row, in_state_network_km="0", echo_sawmill_candidates="2")}
        state = dict(state="AL", priority_areas="4", estimated_timberland_ac="1000000.02", exact_boundaries="4",
                     all_seven_grids="3", lidar_footprint_hits="3", routes="3", local_sawmill_candidate_present="1",
                     grids_plus_lidar_footprint_plus_route="1", estimated_timberland_ac_in_joint_areas="250000.00")
        totals, covered = audit.state_support(areas, {"AL": state})
        self.assertEqual(covered, {"01001"})
        self.assertEqual(str(totals["estimated_timberland_ac"]), "1000000.016")
        for field in audit.GRIDS:
            altered = {**areas, "01001": {**row, field: ""}}
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "coverage"):
                audit.state_support(altered, {"AL": state})
        with self.assertRaisesRegex(ValueError, "coverage"):
            audit.state_support(areas, {"AL": dict(state, grids_plus_lidar_footprint_plus_route="3")})
        with self.assertRaisesRegex(ValueError, "roster"):
            audit.state_support(areas, {})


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
