"""Black-box dispatch checks. The oracle enumerates routes without importing the solver."""

from collections import Counter
import csv
from decimal import Decimal
from io import StringIO
from itertools import product
import json
from pathlib import Path
import random
import shutil
import subprocess
import sys
import tempfile
import unittest


TOOL = Path(__file__).resolve().parents[1] / "tools" / "timber_sale"


def data(folder, sheet):
    with (folder / f"{sheet}.csv").open(encoding="utf-8-sig") as f:
        return list(csv.DictReader(f))


def save(folder, sheet, rows):
    with (folder / f"{sheet}.csv").open("w", newline="") as f:
        out = csv.DictWriter(f, fieldnames=rows[0])
        out.writeheader()
        out.writerows(rows)


def enumerate_routes(folder, allow_skips):
    bids = {r["bid"]: r for r in data(folder, "bids")}
    rates = {(r["bid"], r["product"]): r for r in data(folder, "rates")}
    loads = data(folder, "loads")
    intake = data(folder, "intake")
    slots = {r["bid"]: int(r["slots"]) for r in intake}
    limits = {(r["bid"], r["product"]): int(r["product_slots"]) for r in intake}
    fixed = {k: int(100 * Decimal(b["fixed_cost_usd"])) for k, b in bids.items()}
    values = []
    for load in loads:
        alternatives = {}
        for name, bid in bids.items():
            if load["locked"] == "1" and name != load["current_bid"]:
                continue
            key = name, load["product"]
            if not limits[key]:
                continue
            rate = rates[key]
            size = Decimal(load["quantity"])
            gross, logging, haul = (round(100 * size * Decimal(rate[k + "_usd"]))
                                    for k in ("price", "logging", "haul"))
            fee = round(gross * Decimal(bid["commission_pct"]) / 100)
            alternatives[name] = gross - logging - haul - fee
        if allow_skips:
            alternatives[None] = 0
        values.append(alternatives)

    cases = {"optimal": slots}
    for name, n in slots.items():
        cases["closed", name] = {**slots, name: 0}
        cases["extra_slot", name] = {**slots, name: n + 1}
    best = dict.fromkeys(cases)
    examined = 0
    for assignment in product(*values):
        examined += 1
        by_grade = Counter((k, load["product"]) for k, load in zip(assignment, loads) if k)
        if any(n > limits[key] for key, n in by_grade.items()):
            continue
        counts = Counter(k for k in assignment if k)
        total = sum(v[k] for v, k in zip(values, assignment)) - sum(fixed[k] for k in counts)
        changes = sum(load["current_bid"] not in ("", k) for k, load in zip(assignment, loads))
        score = sum(counts.values()), total, -changes
        for scenario, caps in cases.items():
            if all(n <= caps[k] for k, n in counts.items()):
                if best[scenario] is None or score > best[scenario]:
                    best[scenario] = score
    return best, examined


class Dispatch(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name) / "sale sheets"
        self.reset()

    def reset(self):
        shutil.copytree(TOOL / "dispatch_example", self.folder, dirs_exist_ok=True)

    def edit(self, sheet, old, new):
        path = self.folder / (sheet + ".csv")
        content = path.read_text()
        self.assertIn(old, content)
        path.write_text(content.replace(old, new))

    def run_cli(self, *args, status=0):
        result = subprocess.run([sys.executable, "-BI", str(TOOL), str(self.folder), "--dispatch", *args],
                                capture_output=True, text=True, cwd=self.folder)
        self.assertEqual(result.returncode, status, result.stderr + result.stdout[:200])
        self.assertNotIn("Traceback", result.stderr)
        if status == 2 or (status == 1 and "--dispatch-csv" in args):
            self.assertFalse(result.stdout)
            return result.stderr
        self.assertFalse(result.stderr)
        return result.stdout

    def report(self, status=0):
        return json.loads(self.run_cli("--json", status=status))

    def check_oracle(self, allow_skips):
        oracle, examined = enumerate_routes(self.folder, allow_skips)
        count = len(data(self.folder, "loads"))
        report = self.report(status=int(oracle["optimal"][0] != count))
        ids = {row["load"] for row in data(self.folder, "loads")}
        for scenario, score in oracle.items():
            if scenario == "optimal":
                plan = report[scenario]
            else:
                kind, name = scenario
                plan = report[kind][name]
                change = None
                if score and score[0] == count and oracle["optimal"][0] == count:
                    change = score[1] - oracle["optimal"][1]
                self.assertEqual(plan["change_cents"], change)
            if not score or score[0] < count:
                self.assertFalse(plan["feasible"])
                self.assertIsNone(plan["net_cents"])
                self.assertNotIn("lines", plan)
                if allow_skips:
                    self.assertEqual(plan["max_loads"], score[0])
                    self.assertEqual(len(plan["unplaced_example"]), count - score[0])
            else:
                self.assertTrue(plan["feasible"])
                self.assertEqual({r["load"] for r in plan["lines"]}, ids)
                self.assertEqual((len(plan["lines"]), plan["net_cents"], -len(plan["changed_loads"])),
                                 score, scenario)
                self.assertEqual(plan["net_cents"], plan["gross_cents"] - plan["commission_cents"]
                                 - plan["logging_cents"] - plan["haul_cents"] - plan["fixed_cents"])
                for key, info in report["intake"].items():
                    cap = info["slots"]
                    if scenario == ("closed", key):
                        cap = 0
                    if scenario == ("extra_slot", key):
                        cap += 1
                    grades = Counter(r["product"] for r in plan["lines"] if r["bid"] == key)
                    self.assertLessEqual(sum(grades.values()), cap)
                    for grade, n in grades.items():
                        self.assertLessEqual(n, info["product_slots"][grade])
        return report, examined

    def test_complete_example_against_157464_routes(self):
        report, examined = self.check_oracle(False)
        self.assertEqual(examined, 3**9 * 2**3)
        self.assertEqual(report["current"]["net_cents"], 776640)
        self.assertEqual(report["improvement_cents"], 140640)
        self.assertEqual(report["optimal"]["changed_loads"], ["T01", "T02", "T03", "T04",
                                                             "T06", "T07", "T08", "T09"])
        self.assertEqual(report["extra_slot"]["Ridge"]["change_cents"], 37632)
        self.assertEqual(report["closed"]["Ridge"]["change_cents"], -155929)
        self.assertEqual(report["closed"]["Fork"]["max_loads"], 11)
        self.assertEqual(report["closed"]["Valley"]["max_loads"], 10)

    def test_24_small_markets_including_infeasible_batches(self):
        rng = random.Random(602)
        outcomes = Counter()
        for case in range(24):
            self.reset()
            bids = data(self.folder, "bids")
            for b in bids:
                b.update(fixed_cost_usd=str(rng.choice([0, 200, 700, 1500])),
                         commission_pct=rng.choice(["0", "2.25", "5.5", "10"]))
            save(self.folder, "bids", bids)
            rates = data(self.folder, "rates")
            for rate in rates:
                rate.update(price_usd=f"{rng.randrange(100, 7500) / 100:.2f}",
                            haul_usd=str(rng.randrange(5, 16)))
            save(self.folder, "rates", rates)
            loads = data(self.folder, "loads")
            loads = [loads[i] for i in (0, 1, 4, 6, 11)]
            loads[0]["quantity"] = "0.125"
            loads[2]["quantity"] = "23.825"
            save(self.folder, "loads", loads)
            intake = data(self.folder, "intake")
            caps = {b["bid"]: rng.randrange(1, 4) for b in bids}
            for row in intake:
                row.update(slots=str(caps[row["bid"]]), product_slots=str(rng.randrange(3)))
            save(self.folder, "intake", intake)
            with self.subTest(case=case):
                report, _ = self.check_oracle(True)
                outcomes[report["optimal"]["feasible"]] += 1
        self.assertGreater(outcomes[True], 0)
        self.assertGreater(outcomes[False], 0)

    def test_first_come_trap_and_reassignment(self):
        # First load prefers Ridge by $1.96/t, second load by $15.68/t.
        # Ridge has just one slot. The second load must displace the first.
        loads = data(self.folder, "loads")
        save(self.folder, "loads", [loads[1], loads[5]])
        self.edit("intake", "Ridge,4,", "Ridge,1,")
        self.edit("bids", "200,2", "0,2")
        self.edit("bids", "180,2", "0,2")
        report, _ = self.check_oracle(True)
        self.assertEqual([r["bid"] for r in report["optimal"]["lines"]], ["Fork", "Ridge"])
        self.assertEqual(report["improvement_cents"], 34300)

    def test_commitments_survive_repricing_closures_and_slot_changes(self):
        loads = data(self.folder, "loads")
        loads[0]["locked"] = "1"
        save(self.folder, "loads", loads)
        report, examined = self.check_oracle(False)
        self.assertEqual(examined, 3**8 * 2**3)
        self.assertEqual(report["committed"], {"T01": "Ridge"})
        self.assertEqual(report["optimal"]["net_cents"], 917280 - 34202)
        self.assertEqual(report["closed"]["Ridge"]["unplaced_example"], ["T01"])
        self.assertIn("No complete dispatch",
                      self.run_cli("--dispatch-csv", "--closed", "Ridge", status=1))
        self.assertIn("locked to Ridge", self.run_cli())
        for plan in (report["optimal"], *report["extra_slot"].values()):
            self.assertEqual(plan["lines"][0]["bid"], "Ridge")
            self.assertEqual(plan["lines"][0]["locked"], 1)

    def test_export_priced_contingency_and_capacity_rescue(self):
        for flag, scenario, net in [("--closed", "closed", 917280 - 155929),
                                    ("--extra-slot", "extra_slot", 917280 + 37632)]:
            csv_data = self.run_cli("--dispatch-csv", flag, "Ridge")
            lines = list(csv.DictReader(StringIO(csv_data)))
            self.assertEqual(len(lines), 12)
            self.assertTrue(all(r["scenario"] == scenario and r["scenario_bid"] == "Ridge"
                                for r in lines))
            self.assertEqual(sum(Decimal(x["net_usd"]) * 100 for x in lines), net)
        self.edit("intake", "Ridge,4,", "Ridge,1,")
        self.edit("intake", "Valley,7,", "Valley,4,")
        self.assertFalse(self.report(status=1)["optimal"]["feasible"])
        self.assertEqual(len(self.run_cli("--dispatch-csv", "--extra-slot", "Ridge").splitlines()), 13)

    def test_charge_paid_only_once_and_one_cent_switch(self):
        loads = data(self.folder, "loads")
        save(self.folder, "loads", [loads[5], loads[8]])
        self.edit("bids", "180,2", "0,2")
        self.edit("bids", "200,2", "799.68,2")
        report, _ = self.check_oracle(True)
        self.assertEqual(report["optimal"]["by_mill"]["Fork"]["loads"], 2)  # tie, preserve current plan
        self.edit("bids", "799.68", "799.67")
        report, _ = self.check_oracle(True)
        self.assertEqual(report["improvement_cents"], 1)
        self.assertEqual(report["optimal"]["by_mill"]["Ridge"]["loads"], 2)
        self.assertEqual(report["optimal"]["fixed_cents"], 79967)

    def test_export_and_stability(self):
        result = self.run_cli("--dispatch-csv")
        report = self.run_cli("--json")
        rows = list(csv.DictReader(StringIO(result)))
        self.assertEqual(len(rows), 12)
        self.assertEqual(sum(Decimal(r["before_fixed_usd"]) - Decimal(r["fixed_on_first_load_usd"])
                             for r in rows), Decimal("9172.80"))
        self.assertEqual(sum(Decimal(r["fixed_on_first_load_usd"]) > 0 for r in rows), 3)
        self.assertEqual(rows[0]["quantity"], "25.500")
        self.assertIn("$1,406.40", self.run_cli())
        for sheet in ("intake", "bids", "rates", "loads"):
            save(self.folder, sheet, data(self.folder, sheet)[::-1])
        self.assertEqual(self.run_cli("--dispatch-csv"), result)
        self.assertEqual(self.run_cli("--json"), report)

    def test_no_fabricated_gain_for_infeasible_or_absent_prior(self):
        self.edit("intake", "Ridge,4,", "Ridge,3,")
        report = self.report()
        self.assertIsNone(report["improvement_cents"])
        self.assertIn("Ridge over shared limit by 1", report["current"]["violations"])
        for name in ("Ridge", "Valley", "Fork"):
            self.edit("loads", f",{name},0\n", ",,0\n")
        report = self.report()
        self.assertIsNone(report["improvement_cents"])
        self.assertIsNone(report["current"])
        self.assertEqual(report["optimal"]["changed_loads"], [])

    def test_no_sink_for_unsellable_grade_or_short_batch(self):
        self.edit("intake", "Pulpwood,green_short_ton,3", "Pulpwood,green_short_ton,0")
        plan = self.report(status=1)["optimal"]
        self.assertIsNone(plan["net_cents"])
        self.assertEqual(plan["unplaced_example"], ["T10", "T11", "T12"])
        self.assertIn("No complete dispatch", self.run_cli("--dispatch-csv", status=1))
        self.reset()
        self.edit("intake", "Ridge,4,", "Ridge,1,")
        self.edit("intake", "Valley,7,", "Valley,4,")
        report = self.report(status=1)
        self.assertEqual(report["optimal"]["max_loads"], 11)
        self.assertTrue(report["extra_slot"]["Ridge"]["feasible"])
        self.assertIsNone(report["extra_slot"]["Ridge"]["change_cents"])

    def test_obligated_negative_margin_is_visible(self):
        loads = data(self.folder, "loads")
        save(self.folder, "loads", [loads[-1]])
        self.edit("rates", "36,12,7", "0,12,7")
        self.edit("rates", "30,12,8", "0,12,8")
        report, _ = self.check_oracle(True)
        self.assertEqual(report["optimal"]["net_cents"], -55050)
        self.assertIn("-550.50", self.run_cli("--dispatch-csv"))
        self.assertEqual(report["optimal"]["lines"][0]["bid"], "Valley")

    def test_120_load_shift_through_three_mill_statements(self):
        # Simulate unchanged scale weights and grades, then independently invoice
        # all assigned loads at the contract prices for each receiving mill.
        shift = []
        for wave in range(10):
            for original in data(self.folder, "loads"):
                q = Decimal(original["quantity"]) + Decimal(wave) / 1000
                shift.append({**original, "load": f"W{wave}-{original['load']}", "quantity": str(q),
                              "locked": "1" if wave == 0 else "0"})
        save(self.folder, "loads", shift)
        intake = data(self.folder, "intake")
        for row in intake:
            for key in ("slots", "product_slots"):
                row[key] = str(10 * int(row[key]))
        save(self.folder, "intake", intake)
        rows = list(csv.DictReader(StringIO(self.run_cli("--dispatch-csv"))))
        plan = self.report()["optimal"]
        self.assertEqual(len(rows), 120)
        self.assertEqual({r["load"] for r in rows}, {r["load"] for r in shift})
        self.assertEqual(sum(Decimal(r["net_usd"]) * 100 for r in rows), plan["net_cents"])
        self.assertEqual(len(plan["by_mill"]), 3)
        self.assertTrue(all(r["current_bid"] == r["bid"] for r in rows if r["locked"] == "1"))
        actual = {r["load"]: r for r in shift}
        prices = {(r["bid"], r["product"]): r["price_usd"] for r in data(self.folder, "rates")}
        for name, mill in plan["by_mill"].items():
            tickets, statement = [], []
            for row in rows:
                if row["bid"] != name:
                    continue
                source = actual[row["load"]]
                record = dict(sale=source["sale"], bid=name, ticket=row["load"], product=source["product"],
                              unit=source["unit"], quantity=source["quantity"])
                tickets.append(record)
                price = prices[name, source["product"]]
                gross = round(Decimal(source["quantity"]) * Decimal(price), 2)
                statement.append(dict(**record, price_usd=price, gross_usd=str(gross)))
                self.assertEqual(Decimal(row["gross_usd"]), gross)
            self.assertEqual(len(tickets), mill["loads"])
            save(self.folder, "tickets", tickets)
            save(self.folder, "statement", statement)
            run = subprocess.run([sys.executable, "-BI", str(TOOL), str(self.folder), "--audit", name, "--json"],
                                 capture_output=True, text=True, cwd=self.folder)
            self.assertEqual(run.returncode, 0, run.stderr)
            audit = json.loads(run.stdout)
            self.assertEqual(audit["exception_count"], 0)
            self.assertEqual(audit["stated_cents"], mill["gross_cents"])


    def test_ambiguous_or_exclusive_inputs_refuse(self):
        for sheet, old, new in [
            ("intake", "Ridge,4,Sawlog", "Ridge,3,Sawlog"),
            ("intake", "Ridge,4,Sawlog", "Ridge,4,Pulpwood"),
            ("intake", "Ridge,4,", "Ridge,4.1,"),
            ("intake", "Fork,6", "Absent,6"),
            ("intake", "South80,Ridge,4,Pulpwood,green_short_ton,0\n", ""),
            ("intake", "green_short_ton,0", "green_short_ton,-1"),
            ("intake", "green_short_ton", "tonne"),
            ("intake", "South80", "Wrong"),
            ("loads", "South80", "South8"),
            ("loads", "T03", "T01"),
            ("loads", "T03", "=HYPERLINK"),
            ("loads", "Ridge", "Unknown"),
            ("loads", "Ridge", ""),
            ("loads", "green_short_ton", "tonne"),
            ("loads", "Sawlog", "Logs"),
            ("loads", "26.1", "0"),
            ("loads", "26.1", "26.1111"),
            ("loads", "Ridge,0", "Ridge,yes"),
            ("loads", "Ridge,0", ",1"),
        ]:
            with self.subTest(sheet=sheet, new=new):
                self.reset()
                self.edit(sheet, old, new)
                self.run_cli(status=2)
        self.reset()
        self.edit("bids", "Ridge,delivered,,", "Ridge,lump,1000,")
        save(self.folder, "rates", [r for r in data(self.folder, "rates") if r["bid"] != "Ridge"])
        self.assertIn("delivered bid", self.run_cli(status=2))
        self.reset()
        for args in [("--closed", "Fork"), ("--dispatch-csv", "--closed", "Rid"),
                     ("--dispatch-csv", "--extra-slot", "Valley", "--closed", "Fork"),
                     ("--cash", "1000"), ("--audit", "Fork"), ("--target", "0"),
                     ("--statement", "a.csv"), ("--exceptions-csv",), ("--cruise-fee", "0")]:
            self.run_cli(*args, status=2)


if __name__ == "__main__":
    unittest.main()
