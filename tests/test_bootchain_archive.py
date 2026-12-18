"""Exercise the BD-116 public archive drill against a synthetic joint auction lane."""
import hashlib
import json
import math
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


TOOL = Path(__file__).resolve().parents[1] / "tools/bootchain/bootchain.py"
GOLD = TOOL.parent / "goldens"
BC = "bc.bcts.auction"
WA = "wa.dnr.auction"
HEADER = "stream_id,quarter,outcome_id,date,value,unit,content_sha256,locator"
SCORES = ",baseline_score,forecast_score"
HASH = "a" * 64


class Archive(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.ids = self.root / "ids.csv"
        self.spans = self.root / "spans.json"
        self.receipts = self.root / "receipts.json"
        self.receipts.write_text(json.dumps([HASH]))
        self.spans.write_text(json.dumps({BC: 2, WA: 4}, separators=(",", ":")))
        self.map_streams(BC, WA)
        self.bc = self.root / (BC + ".csv")
        self.wa = self.root / (WA + ".csv")
        self.bc.write_text(HEADER + SCORES + "\n" +
                           f"{BC},2024Q2,lot2,2024-04-02,24,CAD/m3,{HASH},p2,6,1\n"
                           f"{BC},2024Q1,lot1,2024-01-02,21,CAD/m3,{HASH},p1,2,1\n"
                           f"{BC},2024Q1,last,2024-02-01,19,CAD/m3,{HASH},p1,999,1\n")
        self.wa.write_text(HEADER + SCORES + "\n" +
                           f"{WA},2024Q1,lot1,2024-01-02,81,USD/MBF,{HASH},p1,4,1\n"
                           f"{WA},2024Q2,lot2,2024-05-09,90,USD/MBF,{HASH},p2,10,1\n")

    def map_streams(self, *streams):
        self.ids.write_text("stream_id,resolver_id,lane_id,series_id,region_id\n" +
                            "".join(f"{s},{s},auction,{s},region\n" for s in streams))

    def drill(self, *, refused=False, spans=True):
        out = self.root / "report.json"
        cmd = [sys.executable, "-BI", TOOL, "archive-drill", "--archive-dir", self.root,
               "--ids-csv", self.ids, "--bd115-receipts", self.receipts, "--out", out]
        if spans:
            cmd.extend(["--spans-json", self.spans])
        run = subprocess.run(cmd, capture_output=True, timeout=20)
        if refused:
            self.assertEqual((run.returncode, run.stdout, out.exists()), (8, b"", False), run.stderr)
            self.assertEqual(json.loads(run.stderr)["code"], "FFOREST-REF-218")
            return
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertEqual(out.read_bytes(), run.stdout)
        report = json.loads(run.stdout)
        self.assertEqual(report["prospective_resolutions_spent"], 0)
        for path in (self.ids, self.bc, self.wa, self.spans):
            if path.name in report["input_digests"]:
                self.assertEqual(report["input_digests"][path.name], hashlib.sha256(path.read_bytes()).hexdigest())
        return report

    def test_auction_balances_after_combining_markets(self):
        report = self.drill()
        self.assertEqual(set(report["input_digests"]), {p.name for p in (self.ids, self.bc, self.wa, self.spans)})
        lane = report["lanes"]["auction"]
        self.assertEqual((lane["n"], lane["status"]), (4, "admissible"))
        self.assertEqual(lane["quarter_design"], {"q": 2, "m": 2})
        # Kept differences [1, 3] and [5, 9]. MS between = 25 and MS within = 5.
        self.assertAlmostEqual(lane["sd_d"], math.sqrt(35 / 3))
        self.assertAlmostEqual(lane["max_abs_d_over_sd"], 9 / math.sqrt(35 / 3))
        self.assertAlmostEqual(lane["f_stat"], 5)
        self.assertAlmostEqual(lane["rho_hat"], 2 / 3)
        # For F(1,2) the CDF is sqrt(x/(x+2)). Invert it directly at 5%.
        lower = 2 * .05 ** 2 / (1 - .05 ** 2)
        self.assertAlmostEqual(lane["f_0_05"], lower)
        self.assertAlmostEqual(lane["rho_upper"], (5 - lower) / (5 + lower))
        self.assertAlmostEqual(lane["out_of_span_rate"], 0.5)
        self.assertEqual([(d["stream_id"], d["outcome_id"]) for d in lane["dropped_rows"]], [(BC, "last")])
        self.map_streams(WA, BC)
        self.assertEqual(self.drill()["lanes"]["auction"], lane)

    def test_duplicate_cannot_turn_one_sale_per_quarter_into_two(self):
        self.map_streams(WA)
        self.wa.write_text(self.wa.read_text() + "".join(self.wa.read_text().splitlines(True)[1:]))
        self.drill(refused=True, spans=False)

    def test_no_implicit_currency_conversion_or_mixed_score_methods(self):
        def unscored(path):
            path.write_text("".join(",".join(row.split(",")[:8]) + "\n" for row in path.read_text().splitlines()))

        unscored(self.bc)
        self.drill(refused=True)
        unscored(self.wa)
        lane = self.drill()["lanes"]["auction"]
        self.assertEqual((lane["status"], lane["n"]), ("descriptive", 4))
        self.assertIsNone(lane["sd_d"])
        self.assertIsNone(lane["rho_upper"])

    def test_tied_market_ids_at_the_cutoff_drop_deterministically(self):
        self.bc.write_text(self.bc.read_text().replace("last,2024-02-01", "early,2024-01-01"))
        lane = self.drill()["lanes"]["auction"]
        self.assertEqual([(d["stream_id"], d["outcome_id"]) for d in lane["dropped_rows"]], [(WA, "lot1")])
        self.map_streams(WA, BC)
        self.assertEqual(self.drill()["lanes"]["auction"], lane)

    def test_per_slot_span_and_missing_span(self):
        self.assertIsNone(self.drill(spans=False)["lanes"]["auction"]["out_of_span_rate"])
        self.assertEqual(self.drill(spans=False)["lanes"]["auction"]["status"], "descriptive")
        for path in (self.bc, self.wa):
            lines = path.read_text().splitlines()
            path.write_text(lines[0] + ",span\n" + "".join(line + ",5\n" for line in lines[1:]))
        lane = self.drill(spans=False)["lanes"]["auction"]
        self.assertEqual((lane["out_of_span_rate"], lane["status"]), (0.25, "admissible"))

    def test_unscored_history_uses_only_prior_values_once(self):
        self.map_streams(BC)
        self.spans.write_text(json.dumps({BC: 2}, separators=(",", ":")))
        self.bc.write_text(HEADER + "\n" + "".join(
            f"{BC},2024Q{q},{month},2024-{month:02}-01,{value},ratio,{HASH},p1\n"
            for q, month, value in [(1, 1, 1), (1, 2, 5), (2, 4, 9), (2, 5, 1)]))
        lane = self.drill()["lanes"]["auction"]
        # Persistence vs prior mean gives [0, 0, -2, 4].
        self.assertAlmostEqual(lane["sd_d"], math.sqrt(19 / 3))
        self.assertEqual(lane["status"], "descriptive")
        self.assertEqual(lane["out_of_span_rate"], 0.25)

    def test_missing_market_does_not_publish_a_partial_report(self):
        self.map_streams(BC, WA, "absent")
        self.drill(refused=True)

    def test_unreadable_or_empty_transcriptions(self):
        for content in [b"", b"\xff", (HEADER + "\n").encode(), b'"unfinished\n']:
            with self.subTest(content=content):
                self.wa.write_bytes(content)
                self.drill(refused=True)

    def test_no_empty_or_ambiguous_mapping(self):
        header, bc, wa = self.ids.read_text().splitlines()
        for rows in [[], [bc, bc], [bc, wa.replace(WA, "../other")]]:
            with self.subTest(rows=rows):
                self.ids.write_text("\n".join([header, *rows]) + "\n")
                self.drill(refused=True, spans=False)

    def test_invalid_rows_include_ones_that_would_be_dropped(self):
        original = self.bc.read_text()
        for old, new in [("2024-02-01", "2024-04-01"), ("2024-02-01", "2024-02-30"),
                         ("999,1", "bad,1"), ("999,1", ",1"), ("999,1", "999"),
                         ("999,1", "999,1,extra"), ("999,1", "1e308,-1e308"),
                         ("p1,999", ",999"), ("last", "lot2"), ("last", ""),
                         ("locator", "value"), ("locator", "locator,locator")]:
            with self.subTest(new=new):
                self.bc.write_text(original.replace(old, new))
                self.drill(refused=True)

    def test_invalid_registered_spans(self):
        for bad in [None, [], {BC: False}, {BC: 0}, {BC: -1}, {BC: "1"}, {"typo": 1}]:
            with self.subTest(spans=bad):
                self.spans.write_text(json.dumps(bad, separators=(",", ":")))
                self.drill(refused=True)

    def test_frozen_report_unchanged(self):
        run = subprocess.run([sys.executable, "-BI", TOOL, "archive-drill",
                              "--archive-dir", GOLD / "archive", "--ids-csv", GOLD / "ids.csv",
                              "--bd115-receipts", GOLD / "bd115_receipts.json"],
                             capture_output=True, timeout=20)
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertEqual(run.stdout, (GOLD / "archive_drill_report.golden.json").read_bytes())
