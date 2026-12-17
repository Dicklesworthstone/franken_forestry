"""Black-box acceptance checks on private copies of the editable sheets."""

import csv
from itertools import product
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


TOOL = Path(__file__).resolve().parents[1] / "tools" / "timber_sale"


class SaleFixture(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.folder = Path(tmp.name) / "owner copy"
        self.reset()

    def reset(self):
        shutil.copytree(TOOL / "example", self.folder, dirs_exist_ok=True)

    def edit(self, sheet, old, new):
        path = self.folder / (sheet + ".csv")
        data = path.read_text()
        self.assertIn(old, data)
        path.write_text(data.replace(old, new))

    def run_cli(self, *args, status=0):
        run = subprocess.run([sys.executable, "-BI", str(TOOL), str(self.folder), *args],
                             capture_output=True, text=True, cwd=self.folder)
        self.assertEqual(run.returncode, status, run.stderr + run.stdout)
        self.assertNotIn("Traceback", run.stderr)
        if status == 2:
            self.assertFalse(run.stdout)
            return run.stderr
        self.assertFalse(run.stderr)
        return run.stdout

    def compare(self, cash="150000", fee="1250"):
        return json.loads(self.run_cli("--cash", cash, "--target", "100000", "--cruise-fee", fee, "--json"))

    def reverse(self, *sheets):
        for sheet in sheets:
            path = self.folder / (sheet + ".csv")
            head, *lines = path.read_text().splitlines()
            path.write_text("\n".join([head, *lines[::-1]]) + "\n", encoding="utf-8-sig")


class Compare(SaleFixture):
    def test_owner_net_and_downside(self):
        data = self.compare()
        self.assertEqual(data["best_funded_bids"], ["Ridge"])
        self.assertEqual(data["bids"]["Oak"]["mean_net_cents"], 10350000)
        self.assertEqual(data["bids"]["Creek"]["mean_net_cents"], 10271125)
        ridge = data["bids"]["Ridge"]
        self.assertEqual(ridge["mean_net_cents"], 11697950)
        self.assertEqual(ridge["below_target_bp"], 2500)
        self.assertEqual(ridge["worst_net_cents"], 7707400)
        for name, (saw, chip, pulp) in {"Low": (1400, 800, 1500), "Base": (2300, 1200, 1600),
                                        "High": (2900, 1500, 2100)}.items():
            flow = ridge["by_case"][name]
            gross = saw * 59 + chip * 44 + pulp * 29
            outlay = 4200 + 22 * saw + 20 * (chip + pulp)
            self.assertEqual(flow["gross_cents"], gross * 100)
            self.assertEqual(flow["net_cents"], gross * 98 - outlay * 100)
            self.assertEqual(flow["upfront_cents"], outlay * 100)
            self.assertEqual(flow["lines"]["Sawlog"]["haul_cents"], 900 * saw)
            self.assertEqual(flow["lines"]["Pulpwood"]["logging_cents"], 1200 * pulp)

    def test_one_cent_of_cash_changes_winner_and_fee_limit(self):
        data = self.compare("139999.99")
        self.assertEqual(data["best_funded_bids"], ["Oak"])
        self.assertEqual(data["bids"]["Ridge"]["funding_gap_cents"], 1)
        self.assertNotIn("Ridge", data["counteroffers"])
        data = self.compare("140000")
        self.assertEqual(data["best_funded_bids"], ["Ridge"])
        self.assertEqual(data["cruise"]["max_break_even_fee_cents"], 0)
        self.assertLess(data["cruise"]["paid_gain_cent_bp"], 0)
        self.assertEqual(self.compare("141250")["cruise"]["max_break_even_fee_cents"], 125000)

    def test_observable_information_against_all_policies(self):
        # Low, Base, High. Fully independent dollar entries from pricing all nine outcomes.
        flows = {"Creek": ((68640, 104724, 132757), (1200,) * 3),
                 "Oak": ((103500,) * 3, (1000,) * 3),
                 "Ridge": ((77074, 119402, 152040), (81000, 110800, 140000))}
        def optimum(cash, groups):
            scores = []
            for assignment in product(flows.values(), repeat=max(groups) + 1):
                plan = [assignment[g] for g in groups]
                if all(p[1][i] <= cash for i, p in enumerate(plan)):
                    scores.append(sum(p[0][i] * w for i, (p, w) in enumerate(zip(plan, (1, 2, 1)))))
            return max(scores) * 250000  # quarter dollars to cent-bp
        for cash in (125000, 140000, 150000):
            info = self.compare(str(cash))["cruise"]
            base = optimum(cash, [0, 0, 0])
            self.assertEqual(info["free_gain_cent_bp"], optimum(cash, [0, 1, 1]) - base)
            self.assertEqual(info["perfect_gain_cent_bp"], optimum(cash, [0, 1, 2]) - base)
            self.assertEqual(info["paid_gain_cent_bp"], optimum(cash - 1250, [0, 1, 1]) - base - 1250000000)
        info = self.compare("125000")["cruise"]
        self.assertEqual(info["paid_choices"]["Stocked"]["bids"], ["Creek"])
        self.assertLess(info["free_gain_cent_bp"], info["perfect_gain_cent_bp"])
        self.edit("volumes", "Light", "Stocked")
        self.assertEqual(self.compare()["cruise"]["free_gain_cent_bp"], 0)

    def test_boundaries_replay_all_seven_counteroffers(self):
        data = self.compare()
        checks = 0
        for bid, offer in data["counteroffers"].items():
            for term in offer["prices"]:
                for delta in [-1, 0]:
                    self.reset()
                    file = self.folder / ("bids.csv" if term["product"] is None else "rates.csv")
                    with file.open() as stream:
                        rows = list(csv.reader(stream))
                    price = term["first_win_cents"] + delta
                    for row in rows[1:]:
                        if row[1] == bid and (not term["product"] or row[2] == term["product"]):
                            row[3 if not term["product"] else 4] = f"{price//100}.{price%100:02}"
                    with file.open("w", newline="") as stream:
                        csv.writer(stream).writerows(rows)
                    wins = self.compare()["best_funded_bids"] == [bid]
                    self.assertEqual(wins, delta == 0, (bid, term, delta))
                    checks += 1
        self.assertEqual(checks, 14)

    def test_no_liquid_offer_and_fee_unfunded(self):
        data = self.compare("999")
        self.assertEqual(data["best_funded_bids"], [])
        self.assertIsNone(data["cruise"])
        data = self.compare("1000")
        self.assertEqual(data["best_funded_bids"], ["Oak"])
        self.assertFalse(data["counteroffers"])
        self.assertIsNone(data["cruise"]["paid_choices"])
        self.assertIsNone(data["cruise"]["paid_gain_cent_bp"])

    def test_exact_ties_and_unrounded_ranking(self):
        self.edit("bids", "110000,1000,5", "103911.25,1200,0")
        self.assertEqual(self.compare("125000")["best_funded_bids"], ["Creek", "Oak"])
        self.edit("volumes", "1400", "1400.001")
        self.edit("bids", "103911.25", "103911.26")
        data = self.compare("125000")
        # One extra thousandth of a ton in the 25% case adds 3 cents there.
        self.assertEqual(data["bids"]["Creek"]["mean_net_cents"], data["bids"]["Oak"]["mean_net_cents"])
        self.assertEqual(data["best_funded_bids"], ["Oak"])
        self.assertEqual(data["counteroffers"]["Oak"]["margin_cent_bp"], 2500)

    def test_half_even_mixed_units_and_negative_cash(self):
        for sheet in ("volumes", "rates"):
            self.edit(sheet, "Sawlog,green_short_ton", "Sawlog,MBF_Doyle_2020")
        self.edit("volumes", "1400", "0.5")
        self.edit("rates", "59,13,9", "0.01,13.03,9.05")
        data = self.compare()
        low = data["bids"]["Ridge"]["by_case"]["Low"]
        self.assertEqual(low["lines"]["Sawlog"], dict(gross_cents=0, logging_cents=652, haul_cents=452))
        self.edit("bids", "4200,2", "120000,2")
        self.assertLess(self.compare()["bids"]["Ridge"]["worst_net_cents"], 0)

    def test_lump_only_explicit_fee_rounding(self):
        (self.folder / "bids.csv").write_text("sale,bid,form,lump_usd,fixed_cost_usd,commission_pct\n"
                                              "Pine40,A,lump,0.05,0,50\nPine40,B,lump,0.07,0,50\n")
        rates = self.folder / "rates.csv"
        rates.write_text(rates.read_text().splitlines()[0] + "\n")
        data = self.compare("0", "0")
        self.assertEqual(data["best_funded_bids"], ["A", "B"])
        self.assertEqual(data["bids"]["A"]["mean_net_cents"], 3)

    def test_zero_quantity_cannot_make_losing_bid_win(self):
        for q in ("1400", "2300", "2900"):
            self.edit("volumes", q, "0")
        terms = self.compare()["counteroffers"]["Creek"]["prices"]
        self.assertIsNone(next(t for t in terms if t["product"] == "Sawlog")["first_win_cents"])

    def test_invariance_and_human_readout(self):
        args = ("--cash", "125000", "--cruise-fee", "1250")
        original = self.run_cli(*args, "--json")
        human = self.run_cli(*args)
        self.assertIn("$32.37", human)
        self.assertIn("$6,676.25", human)
        self.reverse("volumes", "bids", "rates")
        self.assertEqual(self.run_cli(*args, "--json"), original)
        self.assertEqual(self.run_cli(*args), human)

    def test_refusals_leave_stdout_empty(self):
        for sheet, old, new in [
            ("rates", "Creek,Sawlog", "Creek,Pulpwood"),
            ("rates", "Pine40,Creek,Sawlog,green_short_ton,32,0,0\n", ""),
            ("rates", "Creek,Sawlog", "Oak,Sawlog"),
            ("rates", "green_short_ton", "metric_tonne"),
            ("rates", "32,0,0", "32,0,1"),
            ("rates", "59,13,9", "59,13,"),
            ("volumes", "Base,50", "Base,49.99"),
            ("volumes", "Low,25,Light,Sawlog", "Low,25,Different,Sawlog"),
            ("volumes", "Pine40,Low,25,Light,Sawlog,green_short_ton,1400\n", ""),
            ("volumes", "Pine40,Low", "Pine40,High"),
            ("volumes", "green_short_ton,1400", "CCF,1400"),
            ("volumes", "1400", "0.0001"),
            ("bids", ",Oak,", ",Creek,"),
            ("bids", ",Oak,", ", Oak,"),
            ("bids", "110000", ""),
            ("bids", "pay_as_cut,,", "pay_as_cut,5,"),
            ("bids", "1000,5", "1000,100"),
            ("bids", "lump", "other"),
            ("bids", "Pine40", "AnotherSale"),
            ("bids", "4200", "1e5"),
            ("bids", "4200", "-1"),
            ("bids", "4200", "NaN"),
            ("bids", "4200", "1.002"),
            ("bids", "4200", "5,6"),
        ]:
            with self.subTest(sheet=sheet, replacement=new):
                self.reset()
                self.edit(sheet, old, new)
                self.run_cli("--cash", "125000", status=2)


if __name__ == "__main__":
    unittest.main()
