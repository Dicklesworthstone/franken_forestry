"""Evidence joins never allocate pixels or sites to unplaced counties."""

import json
import unittest

import timber_screen as ts


def area(code="23003", match=True):
    return dict(fia_fips=code, state="ME", county="Aroostook", evaluation=code[:2]+"2025",
                all_acres="3753621.99", matches_2024_code=str(match))


def cells(counts):
    return dict(pixels=sum(counts.values()), within=100, cell_m2=900, counts=counts)


class ScreenTests(unittest.TestCase):
    def test_inventory_preserves_negative_growth_and_precision(self):
        row = dict(area(), all_growth_ft3_yr="-345.9", all_growth_ft3_yr_se_pct="130.8",
                   all_acres_plots="41")
        r, = ts.join([row], {"roads": {}})
        self.assertEqual(r["all_growth_ft3_yr"], "-345.9")
        self.assertEqual(r["all_growth_ft3_yr_se_pct"], "130.8")
        self.assertEqual(r["all_acres_plots"], "41")
        self.assertEqual(r["all_removals_ft3_yr"], "")
        for bad in [dict(all_acres="nan"), dict(all_acres=""), dict(all_acres_se_pct="-1"),
                    dict(all_acres_plots="0"), dict(all_acres_plots="2.5"), dict(all_volume_ft3="-1"),
                    dict(all_growth_ft3_yr_plots="12"), dict(evaluation="23")]:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                ts.join([{**area(), **bad}], {"roads": {}})

    def test_nearest_mill_can_be_outside_the_county(self):
        site = dict(nearest_sawmill_id="0012", direct_km=3.5, active_registry_candidates=0,
                    sawmill_candidates=0)
        row, = ts.join([area()], {"destinations": {"23003": site}})
        self.assertEqual(row["nearest_sawmill_registry_id"], "0012")
        self.assertNotIn("in_state_network_km", row)
        for bad in [dict(nearest_sawmill_id=""), dict(sawmill_candidates=1)]:
            with self.assertRaises(ValueError):
                ts.join([area()], {"destinations": {"23003": {**site, **bad}}})

    def test_unmapped_rows_and_observed_zero(self):
        rows = ts.join([area(), area("09001", False)], {"PADUS-matches": {"23003": []}})
        self.assertEqual(rows[0]["padus_easements_ge1000ac"], 0)
        self.assertNotIn("padus_easements_ge1000ac", rows[1])

    def test_ownership_denominator_excludes_pixels_without_class(self):
        row, = ts.join([area()], {"cells-own": {"23003": cells({"1": 3, "3": 2})}})
        self.assertEqual(row["modeled_timo_reit_pct"], 40)
        self.assertEqual(row["modeled_corporate_pct"], 0)
        self.assertEqual(row["ownership_pixels"], 5)

    def test_tree_removal_is_class_nine_and_stays_distinct_from_gain(self):
        r, = ts.join([area()], {"cells-2025": {"23003": cells({"9": 10, "10": 4, "14": 2})}})
        self.assertEqual(r["lcms_2025_tree_removal_ac"], 2.22)
        self.assertEqual(r["lcms_2025_gain_ac"], 0.44)
        self.assertEqual(r["lcms_2025_wildfire_ac"], 0)
        self.assertNotIn("lcms_2024_tree_removal_ac", r)

    def test_invalid_histograms(self):
        with self.assertRaises(ValueError):
            ts.join([area()], {"cells-FORTYPCD": {"23003": cells({"-1": 3})}})
        for data in [cells({"16": 8}), cells({"1": 101}), cells({"1": 0}),
                     dict(cells({"1": 1}), pixels=2), dict(cells({"1": 1}), cell_m2=8100)]:
            with self.subTest(data=data), self.assertRaises(ValueError):
                ts.join([area()], {"cells-2023": {"23003": data}})

    def test_reject_foreign_codes_and_double_counting(self):
        for layers in [{"ME-matches": {"23003": [10, 10]}}, {"roads": {"01001": {}}},
                       {"wesm": {"23003": dict(nodes=10, covered=8, ql012=9)}}]:
            with self.assertRaises(ValueError):
                ts.join([area()], layers)
        with self.assertRaises(ValueError):
            ts.join([area(), area()], {"roads": {}})
        with self.assertRaises(ValueError):
            json.loads('{"23003": [], "23003": []}', object_pairs_hook=ts.unique)

    def test_geographic_exclusions(self):
        for code, ok, layer in [("09001", False, "roads"), ("02100", True, "cells-own"),
                                ("15001", True, "cells-2023"), ("01001", True, "ME-matches")]:
            with self.subTest(code=code), self.assertRaises(ValueError):
                ts.join([area(code, ok)], {layer: {code: []}})

    def test_support_is_specific_to_each_measure(self):
        r, = ts.join([area()], {
            "cells-STANDHT": {"23003": dict(pixels=80, within=100, mean=61.5, cell_m2=900)},
            "cells-FORTYPCD": {"23003": cells({"802": 6, "801": 6})},
            "cells-VOLCFNET_L": {"23003": dict(pixels=72, within=100, mean=2033, cell_m2=900)}})
        self.assertEqual(r["treemap_modal_type"], "801")
        self.assertEqual(r["treemap_height_pixels"], 80)
        self.assertEqual(r["treemap_volume_pixels"], 72)

    def test_no_nonfinite_means_or_distances(self):
        for bad in [None, -1, float("nan"), float("inf"), True]:
            with self.assertRaises(ValueError):
                ts.join([area()], {"roads": {"23003": dict(primary_secondary_km=1,
                                                          to_state_network_km=bad)}})

    def test_network_only_cost_does_not_charge_for_unknown_access_roads(self):
        evidence = dict(network_km=16.09344, origin_gap_km=25, mill_gap_km=10, vertices=3,
                        registry_id="123")
        rows = ts.join([area(), area("23005")], {"routes": {"23003": evidence}})
        ts.estimate_costs(rows, 5, 25)
        self.assertEqual(rows[0]["network_only_round_trip_usd_per_ton"], 4)
        self.assertNotIn("network_only_round_trip_usd_per_ton", rows[1])
        for k, v in (("network_km", 0), ("origin_gap_km", 25.1), ("mill_gap_km", 10.1)):
            with self.assertRaises(ValueError):
                ts.join([area()], {"routes": {"23003": {**evidence, k: v}}})

    def test_cost_requires_both_inputs(self):
        for rate, tons in [(0, 10), (5, None), (None, 25), (5, float("nan"))]:
            with self.assertRaises(ValueError):
                ts.estimate_costs([], rate, tons)


if __name__ == "__main__":
    unittest.main()
