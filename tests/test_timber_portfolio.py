"""Black-box checks against direct pricing of competing purchases from CSV."""

from collections import Counter
import csv
from decimal import Decimal as D
from itertools import product
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


TOOL = Path(__file__).resolve().parents[1] / "tools" / "timber_sale"


def read(folder, sheet):
    with (folder / (sheet + ".csv")).open() as stream:
        return list(csv.DictReader(stream))


def cents(value):
    return round(100 * D(value))


def enumerate_plans(folder, cash, days, loss):
    """An independent ledger in cents. Enumerate combinations in a different order."""
    lots = read(folder, "tracts")
    caps = {(r["bid"], r["product"]): D(r["capacity"]) for r in read(folder, "mill_limits")}
    lines = read(folder, "credit") + [dict(facility="Cash", limit_usd="0", fee_usd="0", annual_pct="0", maturity_day="0")]
    choices, volumes, weights, rates, schedules = {}, {}, {}, {}, {}
    for lot in lots:
        key = lot["tract"]
        src = folder / key
        choices[key] = [r for r in read(src, "bids") if r["form"] == "delivered"] + [None]
        for r in read(src, "volumes"):
            weights[r["case"]] = cents(r["probability_pct"])
            volumes.setdefault((key, r["case"]), {})[r["product"]] = D(r["quantity"])
        for r in read(src, "rates"):
            rates[key, r["bid"], r["product"]] = r
        for r in read(src, "payments"):
            schedules.setdefault((key, r["bid"]), {})[int(r["day"])] = D(r["share_pct"])

    def profit(picks, bank, case):
        used = Counter()
        paid = cents(bank["fee_usd"])
        if paid > cash:
            return None
        checks = Counter()
        for lot, bid in zip(lots, picks):
            if not bid:
                continue
            key, mill = lot["tract"], bid["bid"]
            paid += cents(lot["ask_usd"]) + cents(bid["fixed_cost_usd"])
            gross = 0
            for grade, size in volumes[key, case].items():
                used[mill, grade] += size
                if used[mill, grade] > caps[mill, grade]:
                    return None
                r = rates[key, mill, grade]
                gross += cents(size * D(r["price_usd"]))
                paid += cents(size * D(r["logging_usd"])) + cents(size * D(r["haul_usd"]))
            net = gross - round(gross * D(bid["commission_pct"]) / 100)
            share = prior = 0
            for date, pct in sorted(schedules[key, mill].items()):
                share += pct
                running = round(net * share / 100)
                checks[date] += running - prior
                prior = running
        principal = max(0, paid - cash)
        if principal > cents(bank["limit_usd"]):
            return None
        # Each incoming check retires accrued interest first. Total profit
        # equals receipts less actual bills and total interest, excluding draw.
        total_interest = owed = last = 0
        for date, payment in sorted(checks.items()):
            if not payment:
                continue
            if date > int(bank["maturity_day"]) and principal + owed:
                return None
            charge = round(principal * D(bank["annual_pct"]) * (date - last) / 36500)
            total_interest += charge
            owed += charge
            last = date
            principal = max(0, principal - max(0, payment - owed))
            owed = max(0, owed - payment)
        if principal or owed:
            return None
        return sum(checks.values()) - paid - total_interest

    results = {}
    for picks in product(*choices.values()):
        if sum(int(r["crew_days"]) for r, bid in zip(lots, picks) if bid) > days:
            continue
        assignment = tuple(sorted((k, b["bid"]) for k, b in zip(choices, picks) if b))
        for bank in lines:
            if not assignment and bank["facility"] != "Cash":
                continue
            profits = {k: profit(picks, bank, k) for k in weights}
            if any(n is None or n < -loss for n in profits.values()):
                continue
            results[assignment, bank["facility"]] = (sum(weights[k] * n for k, n in profits.items()), profits)
    return results


class Files(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name) / "season book"
        self.reset()

    def reset(self):
        shutil.copytree(TOOL / "portfolio_example", self.folder, dirs_exist_ok=True)

    def edit(self, sheet, old, new):
        file = self.folder / (sheet + ".csv")
        text = file.read_text()
        self.assertIn(old, text)
        file.write_text(text.replace(old, new))

    def cli(self, *extra, cash="350000", days=80, loss="20000", status=0):
        cmd = [sys.executable, "-BI", str(TOOL), str(self.folder), "--cash", cash, "--portfolio",
               "--crew-days", str(days), "--max-loss", loss, *extra]
        result = subprocess.run(cmd, cwd=self.folder, capture_output=True, text=True)
        self.assertEqual(result.returncode, status, result.stderr + result.stdout[:260])
        if status:
            self.assertFalse(result.stdout)
            self.assertNotIn("Traceback", result.stderr)
            return result.stderr
        self.assertFalse(result.stderr)
        return result.stdout


class Portfolio(Files):
    def verify(self, cash="350000", days=80, loss="20000"):
        report = json.loads(self.cli("--json", cash=cash, days=days, loss=loss))
        answers = enumerate_plans(self.folder, cents(cash), days, cents(loss))
        self.assertEqual(report["funding_results"]["eligible"], len(answers))
        for key in ("best", "best_cash", "best_single"):
            selected = report[key]
            eligible = {k: v for k, v in answers.items() if (key != "best_cash" or k[1] == "Cash")
                        and (key != "best_single" or len(k[0]) <= 1)}
            winner = tuple(sorted(selected["outlets"].items())), selected["facility"]
            value, profits = eligible[winner]
            self.assertEqual(value, max(v[0] for v in eligible.values()))
            self.assertEqual(value, selected["weighted_net_cent_bp"])
            self.assertEqual(profits, {k: v["net_cents"] for k, v in selected["by_case"].items()})
        return report

    def test_best_single_displaces_more_profitable_pair(self):
        report = self.verify()
        self.assertEqual(report["assignments"], 27)
        self.assertEqual(report["rejected_assignments"], {"crew_days": 16, "mill_capacity": 3})
        self.assertEqual(report["best_single"]["outlets"], {"Longleaf": "Ridge"})
        self.assertEqual(report["gain_over_single_cent_bp"], 31669205000)
        plan = report["best"]
        self.assertEqual(plan["outlets"], {"Creek": "Ridge", "Hill": "Fork"})
        self.assertEqual(plan["facility"], "Short")
        self.assertEqual(plan["crew_days"], 77)
        self.assertEqual(plan["peak_draw_cents"], 7460000)
        for key, case in plan["by_case"].items():
            self.assertEqual(case["fee_cents"], 35000)
            self.assertEqual(sum(r["principal_paid_cents"] for r in case["events"]), case["draw_cents"])
            self.assertEqual(case["events"][-1]["cash_cents"] - 35000000, case["net_cents"])
            self.assertEqual(sum(r["receipt_cents"] for r in case["events"]),
                             sum(sum(t[key]["receipts_cents"].values()) for t in report["selected_flows"].values()))
        self.assertIn("Creek -> Ridge", self.cli())

    def test_shared_days_cash_and_maturity_boundaries(self):
        self.assertEqual(len(self.verify(days=76)["best"]["outlets"]), 1)
        self.assertEqual(len(self.verify(days=77)["best"]["outlets"]), 2)
        self.assertFalse(self.verify(days=0)["best"]["outlets"])
        self.assertEqual(self.verify(cash="424250")["best"]["facility"], "Cash")
        self.assertNotEqual(self.verify(cash="424249.99")["best"]["facility"], "Cash")
        self.edit("Hill/payments", "Fork,20,", "Fork,30,")
        self.assertEqual(self.verify()["best"]["facility"], "Short")
        self.edit("Hill/payments", "Fork,30,", "Fork,31,")
        self.assertEqual(self.verify()["best"]["facility"], "Bridge")
        self.assertFalse(self.verify(cash="0")["best"]["outlets"])

    def test_joint_mill_limits_and_fixed_decision(self):
        self.edit("mill_limits", "6300", "6600")
        self.edit("mill_limits", "2600", "3300")
        self.assertEqual(self.verify(cash="500000")["best"]["outlets"]["Hill"], "Fork")
        self.edit("Hill/volumes", ",High,", ",Swap,")
        self.edit("Hill/volumes", ",Low,", ",High,")
        self.edit("Hill/volumes", ",Swap,", ",Low,")
        paired = self.verify(cash="500000")["best"]
        self.assertEqual(paired["outlets"], {"Creek": "Ridge", "Hill": "Ridge"})
        self.edit("mill_limits", "6600", "6599.999")
        self.assertEqual(self.verify(cash="500000")["best"]["outlets"]["Hill"], "Fork")

    def test_risk_binds_and_idle_never_owes_a_bank_fee(self):
        self.edit("tracts", "104000", "124000")
        self.edit("tracts", "85000", "95000")
        self.assertGreater(self.verify(loss="0")["funding_results"]["loss_limit"], 0)
        # The higher asks require a $19,050 draw even in Low. Twenty
        # days of interest add $62.63 to the $13,506 operating loss.
        allowed = self.verify(loss="13568.63")["best"]
        self.assertEqual(allowed["by_case"]["Low"]["interest_cents"], 6263)
        self.assertEqual(allowed["worst_net_cents"], -1356863)
        self.assertEqual(self.verify(loss="13568.62")["best"]["outlets"], {"Longleaf": "Ridge"})
        self.edit("tracts", "166000", "999999")
        self.edit("tracts", "124000", "999999")
        self.edit("tracts", "95000", "999999")
        idle = self.verify()["best"]
        self.assertEqual((idle["outlets"], idle["facility"], idle["mean_net_cents"]), ({}, "Cash", 0))

    def test_input_order_and_contract_prices(self):
        first = self.cli("--json")
        for path in self.folder.rglob("*.csv"):
            header, *records = path.read_text().splitlines()
            path.write_text("\n".join([header, *reversed(records)]) + "\n")
        self.assertEqual(self.cli("--json"), first)
        self.edit("Creek/rates", "62,13,7", "43.55,14.02,10")
        self.assertNotEqual(self.verify()["best"]["outlets"], json.loads(first)["best"]["outlets"])

    def test_invalid_or_misaligned_inputs_refuse_without_partial_result(self):
        for sheet, old, new in [
            ("tracts", ",Creek,", ",Hill,"), ("tracts", ",Hill,", ",x/../Hill,"),
            ("tracts", "85000", "0.001"), ("tracts", "104000,39", "104000,0"),
            ("Hill/volumes", ",Base,", ",Wind,"), ("Creek/volumes", ",25,", ",24,"),
            ("Hill/volumes", ",High,", ",Low,"), ("Longleaf/bids", "Longleaf", "Long"),
            ("Hill/payments", "Fork,20,50", "Fork,20,51"),
            ("credit", "Winter", "Spring"), ("credit", "Bridge", "Cash"),
            ("mill_limits", "green_short_ton", "dry_tonnes"), ("mill_limits", "6300", "6300.0001"),
            ("mill_limits", "Winter,Ridge,Sawlog,green_short_ton,6300\n", ""),
        ]:
            with self.subTest(sheet=sheet, old=old):
                self.reset()
                self.edit(sheet, old, new)
                self.cli("--json", status=2)
        self.reset()
        for arg in ("--target", "--cruise-fee", "--min-profit", "--ask"):
            self.cli(arg, "0", status=2)
        self.cli("--finance", status=2)
        self.cli("--json", days=-1, status=2)

    def test_no_ranking_after_search_bound(self):
        for i in range(8):
            name = f"Other{i}"
            for path in (self.folder / "Hill").glob("*.csv"):
                (self.folder / name).mkdir(exist_ok=True)
                (self.folder / name / path.name).write_text(path.read_text().replace("Hill", name))
            with (self.folder / "tracts.csv").open("a") as f:
                f.write(f"Winter,{name},90000,5\n")
        self.assertIn("no optimum established", self.cli("--json", status=2))


if __name__ == "__main__":
    unittest.main()
