"""Independent controls for survey support, observation time and source joins."""
import csv
import gzip
import hashlib
import json
from pathlib import Path
import tempfile
import unittest

import atlas_verify as audit


def window(observations, start=2018, end=2019, completed=2020):
    trace = bytes(observations.get(y, 0) for y in audit.YEARS)
    return audit.time_fields(trace, start, end, completed)


class PortableAudit(unittest.TestCase):
    def test_completion_cohort_counts_shared_nodes_once_and_checks_every_recipient(self):
        records = {
            "1": dict(completed="2024-01-01", tile_memberships="1", buffered_points="4"),
            "2": dict(completed="2024-12-31", tile_memberships="2", buffered_points="8"),
            "3": dict(completed="2025-01-01", tile_memberships="2", buffered_points="8"),
        }
        targets = {k: dict(name="survey", fid=42) for k in records}
        project = dict(hierarchies=["root", "child"], tiles={
            "parent": [5, ["1", "2", "3"]], "leaf": [4, ["2"]], "outside": [6, ["3"]]})
        plan = dict(padding_m=24, years=[2024, 2025], targets=targets, projects={"survey": project})
        tiles = {"parent": [5, ["1", "2"]], "leaf": [4, ["2"]]}
        subset = dict(hierarchies=["root"], tiles=tiles)
        cohort = dict(padding_m=24, years=[2024], targets={k: targets[k] for k in ("1", "2")},
                      projects={"survey": subset})
        counts = audit.cohort_counts(plan, records, cohort, [2024])
        self.assertEqual(counts, dict(activities=2, surveys=1, tiles=2, uncut_points=9,
                                      clips=3, buffered_memberships=12))
        for changed in ({"parent": tiles["parent"]}, {**tiles, "leaf": [5, ["2"]]},
                        {**tiles, "parent": [5, ["2", "3"]]}, {**tiles, "extra": [1, ["1"]]}):
            with self.subTest(tiles=changed), self.assertRaises(ValueError):
                audit.cohort_counts(plan, records, {**cohort, "projects": {
                    "survey": {**subset, "tiles": changed}}}, [2024])
        for edit in (dict(padding_m=25), dict(years=[2025]), dict(targets=targets),
                     dict(projects={}), dict(projects={"survey": {**subset, "hierarchies": ["unknown"]}})):
            with self.subTest(edit=edit), self.assertRaises(ValueError):
                audit.cohort_counts(plan, records, {**cohort, **edit}, [2024])
        records["2"]["tile_memberships"] = "1"
        with self.assertRaisesRegex(ValueError, "clip count"):
            audit.cohort_counts(plan, records, cohort, [2024])

    def test_time_skips_both_endpoints_and_masks(self):
        timeline = {1985: 9, 1993: 7, 2016: 14, 2017: 9, 2018: 9, 2019: 9,
                    2020: 16, 2021: 255, 2022: 7, 2023: 9, 2024: 9, 2025: 15}
        self.assertEqual(window(timeline), dict(
            last_removal=2017, next_removal=2023, last_growth=2016, next_growth=None,
            last_fire=1993, next_fire=2022, observed_before=4, observed_after=4,
            completion_class=None))
        self.assertEqual(window(timeline, completed=2019)["completion_class"], 9)
        self.assertIsNone(window(timeline, completed=2026)["completion_class"])
        self.assertEqual(window({})["observed_before"], 0)
        self.assertEqual(window({1985: 15})["observed_before"], 1)

    def test_fine_boundary_support_cannot_create_a_satellite_observation(self):
        def row(cid, inside):
            y, x = divmod(cid, audit.WIDTH)
            timing = {k: (str(v) if inside and v is not None else "")
                      for k, v in window({2020: 9}).items()}
            return dict(cell_id=str(cid), native_row=str(y), native_col=str(x),
                        native_inside=str(inside), centers="2", core="1", terrain="2", supported="0",
                        mean_ground_m="0", mean_slope_pct="0", mean_first_p95_m="",
                        mean_first_over2_pct="", mean_first_over5_pct="", **timing)

        record = dict(survey_start="2018-05-01", survey_end="2019-02-19", completed="2020-06-30",
                      centers="4", core_centers="2", terrain="4", supported="0", native_centers="1",
                      native_without_fine="0", native_without_structure="1", fine_outside_native="2",
                      extra_boundary_pixels="1")
        cid = 2**33+7
        cells = {cid: bytes(9 if y == 2020 else 0 for y in audit.YEARS)}
        first, second = row(cid, True), row(cid+1, False)
        audit.native(record, [first, second], cells, [cid])
        for edit in (dict(completion_class="9"), dict(observed_before="0"), dict(centers="101"),
                     dict(mean_first_p95_m="0"), dict(mean_slope_pct="NaN"), dict(supported="-1"),
                     dict(cell_id=str(cid)), dict(native_row="0")):
            with self.subTest(edit=edit), self.assertRaises(ValueError):
                audit.native(record, [first, {**second, **edit}], cells, [cid])
        with self.assertRaises(ValueError):
            audit.native(record, [first, second], cells, [])

    def test_profile_thresholds_retain_first_return_denominators(self):
        bins = ["below_minus1", "minus1_to_2_inclusive", "above_2_through_5",
                "above_5_through_10", "above_10_through_15", "above_15_through_20",
                "above_20_through_25", "above_25_through_30", "above_30_through_40",
                "above_40_through_60", "above_60"]
        rows = [dict(order=str(i), normalized_height_m=label, all_returns="3", first_returns="2",
                     class_1="1", class_2="1", class_3="0", class_4="1", class_5="0")
                for i, label in enumerate(bins)]
        record = dict(normalized_returns="33", first_normalized="22", normalized_above2="18",
                      normalized_above5="16", below_minus_1m="2", above_60m="2", pooled_cover_2m="0.81818182")
        audit.check_profile(record, rows)
        for edit in (dict(class_5="2"), dict(class_2="-1"), dict(first_returns="4"), dict(order="0")):
            with self.subTest(edit=edit), self.assertRaises(ValueError):
                audit.check_profile(record, rows[:-1]+[{**rows[-1], **edit}])
        with self.assertRaises(ValueError):
            audit.check_profile({**record, "normalized_above5": "18"}, rows)
        with self.assertRaises(ValueError):
            audit.check_profile(record, rows[:-1])

    def test_receipt_paths_include_empty_and_shared_tiles(self):
        plan = {"projects": {"block": {"tiles": {"0-0-0-0": [3, ["0001", "AC02"]],
                                                  "1-0-1-0": [5, ["AC02"]]},
                                       "hierarchies": ["0-0-0-0"]}},
                "targets": {k: {"name": "block"} for k in ("0001", "AC02")}}
        project = dict(survey="block", selected_pages="1", selected_tiles="2", selected_points="8",
                       project_points="9", marked_uninserted="1", source_files="1",
                       wesm_vertical="5703", ept_horizontal="3857")
        expected, wanted = audit.selected(plan, {"block": project})
        self.assertEqual(len(expected), 5)
        self.assertTrue(wanted["0001"] < wanted["AC02"])
        objects = [dict(key=k, url=audit.ORIGIN+k, bytes=8, sha256="c"*64, uncut_points=n,
                        retrieved="2026-03-10T18:20:00+00:00") for k, n in sorted(expected.items())]
        clips, records = [], {}
        for key, paths in wanted.items():
            items = []
            start = 0
            for i, path in enumerate(sorted(paths)):
                checksum = hashlib.sha256(b"x"*i).hexdigest()
                items.append([path, i, checksum])
                clips.append(dict(activity_cn=key, key=path, first_ordinal=start, end_exclusive=start+i,
                                  points=i, sha256=checksum, area_sha256="a"*64))
                start += i
            receipt = hashlib.sha256(json.dumps(items, separators=(",", ":")).encode()).hexdigest()
            records[key] = dict(tile_memberships=str(len(paths)), buffered_points=str(start), clip_sha256=receipt)
        manifest = dict(objects=5, bytes=40, uncut_points=8, clips=3, buffered_memberships=1)
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)

            def save(name, rows):
                opener = gzip.open if name.endswith(".gz") else open
                with opener(folder/name, "wt", newline="", encoding="utf8") as f:
                    writer = csv.DictWriter(f, fieldnames=rows[0])
                    writer.writeheader()
                    writer.writerows(rows)

            save("projects.csv", [project])
            save("objects.csv.gz", objects)
            save("clips.csv.gz", clips)
            audit.verify_sources(folder, records, plan, manifest)
            for edit in (dict(first_ordinal=1), dict(points=7), dict(sha256="d"*64),
                         dict(area_sha256="a"*63+"b")):
                save("clips.csv.gz", clips[:-1]+[{**clips[-1], **edit}])
                with self.subTest(edit=edit), self.assertRaises(ValueError):
                    audit.verify_sources(folder, records, plan, manifest)
            save("clips.csv.gz", clips[1:])
            with self.assertRaises(ValueError):
                audit.verify_sources(folder, records, plan, manifest)
            save("clips.csv.gz", clips)
            save("objects.csv.gz", [dict(objects[0], retrieved="2026-12-01")]+objects[1:])
            with self.assertRaises(ValueError):
                audit.verify_sources(folder, records, plan, manifest)

    def test_unknown_and_changed_products_fail(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            (folder/"sample").write_bytes(b"old")
            info = dict(bytes=3, sha256=hashlib.sha256(b"old").hexdigest())
            manifest = dict(products={"sample": info})
            audit.products(folder, manifest, {"sample"})
            with self.assertRaises(ValueError):
                audit.products(folder, manifest, {"sample", "other"})
            (folder/"sample").write_bytes(b"new")
            with self.assertRaises(ValueError):
                audit.products(folder, manifest, {"sample"})
