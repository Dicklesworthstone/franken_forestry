"""Small synthetic EVALIDator reports exercise the offline county reader."""

from copy import deepcopy
import csv
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import fia_counties as fia


def report(index=0):
    def cell(value, **keys):
        return dict(ESTIMATE=value, SE=abs(value) / 10, SE_PERCENT=10, PLOT_COUNT=2, **keys)

    county = "\x6001001 1001 AL Autauga"
    public, private, *_ = fia.OWNERS
    return dict(
        metadata=dict(
            grpMeta=[dict(GRPID=i, GRPTIME="CURRENT", LABEL_VAR=label) for i, label in fia.GROUPS],
            FIAorRPA="FIADEF", dataRetrieved=True, spatialFilter="", strFilter="", warnings=[],
            grmRatioWarning=False, evalGrps=["Alabama 012025"], stateCd=["01"],
            numEstDesc=list(fia.MEASURES)[index], dbVersion="FIADB_test",
        ),
        estimates=[cell(20, GRP1=county, GRP2=public), cell(80, GRP1=county, GRP2=private)],
        subtotals=dict(GRP1=[cell(100, GRP1=county)],
                       GRP2=[cell(20, GRP2=public), cell(80, GRP2=private)]),
        totals=[cell(100)],
    )


class CountyTests(unittest.TestCase):
    def test_join_keeps_reported_uncertainty_and_leading_zero(self):
        row, = fia.join([report(i) for i in range(4)])
        self.assertEqual((row["fia_fips"], row["evaluation"]), ("01001", "012025"))
        self.assertEqual(row["private_volume_ft3"], 80)
        self.assertEqual(row["public_growth_ft3_yr"], 20)
        self.assertEqual(row["all_removals_ft3_yr_se_pct"], 10)
        self.assertEqual(row["all_acres_plots"], 2)
        self.assertEqual(row["all_acres_se"], 10)

    def test_missing_ownership_is_unknown(self):
        volume = report(1)
        volume["estimates"].pop()
        volume["subtotals"]["GRP2"].pop()
        for row in [volume["subtotals"]["GRP1"][0], volume["totals"][0]]:
            row.update(ESTIMATE=20, SE=2)
        row, = fia.join([report(), volume])
        self.assertNotIn("private_volume_ft3", row)
        self.assertEqual(row["all_volume_ft3"], 20)

    def test_only_growth_can_be_negative(self):
        cell = dict(ESTIMATE=-10, SE=2, SE_PERCENT=20, PLOT_COUNT=1)
        self.assertEqual(fia.measurement(cell, "growth_ft3_yr")[0], -10)
        with self.assertRaises(ValueError):
            fia.measurement(cell, "volume_ft3")

    def test_flows_can_be_present_without_current_area(self):
        flow = json.loads(json.dumps(report(2)).replace("01001 1001 AL Autauga", "01003 1003 AL Baldwin")
                          .replace("0001 Public", "0003 Not available"))
        first, second = fia.join([report(), flow])
        self.assertNotIn("all_growth_ft3_yr", first)
        self.assertNotIn("all_acres", second)
        self.assertEqual(second["unavailable_growth_ft3_yr"], 20)
        self.assertNotIn("public_growth_ft3_yr", second)

    def test_empty_grid_cell_differs_from_supported_zero(self):
        flow = report(3)
        for r in [flow["estimates"][0], flow["subtotals"]["GRP2"][0]]:
            r.update(ESTIMATE=0, PLOT_COUNT=0.0, SE=0, SE_PERCENT=0)
        for r in [flow["subtotals"]["GRP1"][0], flow["totals"][0]]:
            r.update(ESTIMATE=80, SE=8)
        row, = fia.join([report(), flow])
        self.assertNotIn("public_removals_ft3_yr", row)
        flow["estimates"][0]["PLOT_COUNT"] = 1.0
        flow["subtotals"]["GRP2"][0]["PLOT_COUNT"] = 1
        row, = fia.join([report(), flow])
        self.assertEqual(row["public_removals_ft3_yr"], 0)

    def test_metadata(self):
        for field, value in [
            ("dbVersion", "other"), ("warnings", ["incomplete"]), ("spatialFilter", "circle"),
            ("strFilter", "cond"), ("evalGrps", ["Alabama 012024"]),
            ("evalGrps", ["Alabama 012025", "Alabama 012024"]), ("stateCd", ["01", "02"]),
            ("dataRetrieved", False), ("FIAorRPA", "RPA"), ("grpMeta", []),
        ]:
            volume = report(1)
            volume["metadata"][field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                fia.join([report(), volume])

    def test_rejects_duplicate_or_unanchored_measures(self):
        for reports in [[report(1)], [report(), report()]]:
            with self.assertRaises(ValueError):
                fia.join(reports)

    def test_regional_reports_must_be_disjoint(self):
        area = report()
        area["metadata"]["stateCd"].append("22")
        area["metadata"]["evalGrps"].append("Louisiana 222026")
        other = json.loads(json.dumps(report(2)).replace("01001 1001 AL Autauga", "22085 22085 LA Sabine")
                           .replace("Alabama 012025", "Louisiana 222026").replace('"01"', '"22"'))
        first, second = fia.join([area, other, report(2)])
        self.assertEqual(first["state"], "AL")
        self.assertEqual(second["evaluation"], "222026")
        with self.assertRaises(ValueError):
            fia.join([area, other, report(2), other])

    def test_totals_are_reconciled_at_each_level(self):
        base = report()
        for rows in [base["totals"], base["estimates"], *base["subtotals"].values()]:
            before = deepcopy(rows)
            rows[0].update(ESTIMATE=10, SE=1)
            with self.assertRaises(ValueError):
                fia.join([base])
            rows[:] = before
            rows.append(rows[0])
            with self.assertRaises(ValueError):
                fia.join([base])
            rows.pop()

    def test_sampling_errors(self):
        for key, value in [("PLOT_COUNT", True), ("ESTIMATE", float("inf")),
                           ("SE", -2), ("SE_PERCENT", None), ("SE_PERCENT", 20)]:
            area = report()
            area["estimates"][0][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                fia.join([area])

    def test_no_fuzzy_or_mismatched_county_joins(self):
        for bad in ["01999 1999 AL Elsewhere", "01001 1001 AL Other",
                    "01001 1002 AL Autauga", "48001 48001 TX Anderson"]:
            volume = json.loads(json.dumps(report(1)).replace("01001 1001 AL Autauga", bad))
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                fia.join([report(), volume])

    def test_cli_rejects_duplicate_keys_before_emitting_any_csv(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "report.json"
            cmd = [sys.executable, "-BI", fia.__file__, path]
            payload = json.dumps(report())
            path.write_text(payload)
            csv_text = subprocess.check_output(cmd, text=True)
            row, = csv.DictReader(csv_text.splitlines())
            self.assertEqual(row["fia_fips"], "01001")
            path.write_text('{"totals":[],' + payload[1:])
            result = subprocess.run(cmd, capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(result.stdout, b"")


if __name__ == "__main__":
    unittest.main()
