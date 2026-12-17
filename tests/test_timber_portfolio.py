"""Black-box checks against direct pricing of competing purchases from CSV."""

from collections import Counter
import csv
from decimal import Decimal as D
from io import StringIO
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


def enumerate_plans(folder, cash, days, loss, override=None, reservation=None, *, split=False, sorting_fee=0,
                    stumpage=None):
    """An independent ledger in cents. Enumerate combinations in a different order."""
    lots = read(folder, "tracts")
    standing = {(r["tract"], r["product"]): D(r["rate_usd"]) for r in read(folder, "stumpage")} if stumpage else {}
    if override:
        name, ask = override
        for lot in lots:
            if lot["tract"] == name:
                lot["ask_usd"] = str(D(ask) / 100)
    caps = {(r["bid"], r["product"]): D(r["capacity"]) for r in read(folder, "mill_limits")}
    if reservation is not None:
        for r in read(folder, "extra_capacity"):
            caps[r["bid"], r["product"]] += D(r["extra_capacity"])
    lines = read(folder, "credit") + [dict(facility="Cash", limit_usd="0", fee_usd="0", annual_pct="0", maturity_day="0")]
    choices, volumes, weights, rates, schedules, contracts = {}, {}, {}, {}, {}, {}
    for lot in lots:
        key = lot["tract"]
        src = folder / key
        mills = [r for r in read(src, "bids") if r["form"] == "delivered"]
        contracts.update({(key, r["bid"]): r for r in mills})
        for r in read(src, "volumes"):
            weights[r["case"]] = cents(r["probability_pct"])
            volumes.setdefault((key, r["case"]), {})[r["product"]] = D(r["quantity"])
        for r in read(src, "rates"):
            rates[key, r["bid"], r["product"]] = r
        for r in read(src, "payments"):
            schedules.setdefault((key, r["bid"]), {})[int(r["day"])] = D(r["share_pct"])
        grades = list(volumes[key, next(iter(weights))])
        options = {g: [r["bid"] for r in mills] for g in grades}
        if split and (folder / "specialty.csv").exists():
            for r in read(folder, "specialty"):
                if r["tract"] == key:
                    mill, grade = r["bid"], r["product"]
                    contracts[key, mill] = rates[key, mill, grade] = r
                    caps[mill, grade] = D(r["capacity"])
                    schedules[key, mill] = {int(r["payment_day"]): D(100)}
                    options[grade].append(mill)
        choices[key] = ([dict(zip(grades, names)) for names in product(*options.values())] if split
                        else [dict.fromkeys(grades, r["bid"]) for r in mills]) + [None]

    def profit(picks, bank, case):
        used = Counter()
        paid = cents(bank["fee_usd"]) + (reservation or 0) + sorting_fee
        if paid > cash:
            return None
        checks = Counter()
        gross = Counter()
        for lot, routes in zip(lots, picks):
            if not routes:
                continue
            key = lot["tract"]
            if stumpage and key in stumpage:
                scaled = sum(cents(size * standing[key, grade]) for grade, size in volumes[key, case].items())
                paid += max(stumpage[key], scaled)
            else:
                paid += cents(lot["ask_usd"])
            for grade, size in volumes[key, case].items():
                mill = routes[grade]
                used[mill, grade] += size
                if used[mill, grade] > caps[mill, grade]:
                    return None
                r = rates[key, mill, grade]
                gross[key, mill] += cents(size * D(r["price_usd"]))
                paid += cents(size * D(r["logging_usd"])) + cents(size * D(r["haul_usd"]))
        for (key, mill), revenue in gross.items():
            bid = contracts[key, mill]
            paid += cents(bid["fixed_cost_usd"])
            net = revenue - round(revenue * D(bid["commission_pct"]) / 100)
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
        if split:
            assignment = tuple(sorted(((k, g), m) for k, b in zip(choices, picks) if b for g, m in b.items()))
        else:
            assignment = tuple(sorted((k, next(iter(b.values()))) for k, b in zip(choices, picks) if b))
        if (reservation is not None or sorting_fee) and not assignment:
            continue
        for bank in lines:
            if not assignment and bank["facility"] != "Cash":
                continue
            profits = {k: profit(picks, bank, k) for k in weights}
            if any(n is None or n < -loss for n in profits.values()):
                continue
            results[assignment, bank["facility"]] = (sum(weights[k] * n for k, n in profits.items()), profits)
    return results


def covered_plans(answers):
    # Direct definition using the complete set of independently costed routes.
    def survives(pairs, lender, mill):
        return any(bank == lender and dict(other).keys() == dict(pairs).keys()
                   and mill not in dict(other).values() for other, bank in answers)

    return {(pairs, bank): v for (pairs, bank), v in answers.items()
            if all(survives(pairs, bank, mill) for _, mill in pairs)}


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

    def write(self, sheet, rows):
        path = self.folder / (sheet + ".csv")
        header = path.read_text().splitlines()[0]
        path.write_text("\n".join([header, *rows]) + "\n")

    def expand(self):
        for old, new in (("6300", "7800"), ("6000", "7800"), ("2600", "3750"), ("2500", "3750")):
            self.edit("mill_limits", old, new)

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


class Coverage(Files):
    def verify(self, cash="350000", days=80, loss="20000"):
        report = json.loads(self.cli("--cover-closures", "--json", cash=cash, days=days, loss=loss))
        raw = enumerate_plans(self.folder, cents(cash), days, cents(loss))
        covered = covered_plans(raw)
        groups = {(tuple(dict(pairs)), bank) for pairs, bank in covered}
        self.assertEqual(report["funding_results"]["eligible"], len(groups))
        for field in ("ordinary", "best", "best_single", "best_cash"):
            plan = report[field]
            paths, bank = plan["outlets"], plan["facility"]
            source = raw if field == "ordinary" else covered
            scores = {k: v for k, v in source.items() if (field != "best_single" or len(k[0]) <= 1)
                      and (field != "best_cash" or k[1] == "Cash")}
            key = tuple(sorted(paths.items())), bank
            self.assertEqual(scores[key][0], max(v[0] for v in scores.values()))
            self.assertEqual(scores[key][0], plan["weighted_net_cent_bp"])
            self.assertEqual(set(paths.values()), plan["fallbacks"].keys() | plan["uncovered"].keys())
            self.assertEqual(bool(plan["uncovered"]), key not in covered)
            for closed in set(paths.values()):
                possible = {pairs: score for (pairs, lender), score in raw.items()
                            if lender == bank and paths.keys() == dict(pairs).keys()
                            and closed not in dict(pairs).values()}
                self.assertEqual(bool(possible), closed in plan["fallbacks"])
                if not possible:
                    continue
                backup = plan["fallbacks"][closed]
                self.assertEqual(backup["facility"], bank)
                self.assertEqual(backup["purchase_cents"], plan["purchase_cents"])
                self.assertEqual(backup["crew_days"], plan["crew_days"])
                score, profits = possible[tuple(sorted(backup["outlets"].items()))]
                self.assertEqual(score, max(v[0] for v in possible.values()))
                self.assertEqual(score, backup["weighted_net_cent_bp"])
                self.assertEqual(profits, {k: r["net_cents"] for k, r in backup["by_case"].items()})
        return report

    def test_quota_strands_the_pair_and_exact_loss_threshold_switches_the_cut(self):
        r = self.verify()
        self.assertEqual(r["ordinary"]["purchase_cents"], 18900000)
        self.assertEqual(r["ordinary"]["uncovered"], {k: {"mill_capacity": 1} for k in ("Ridge", "Fork")})
        self.assertEqual(r["foregone_cent_bp"], 42111935000)
        self.assertEqual(r["best"]["outlets"], {"Hill": "Ridge"})
        self.assertEqual(r["best"]["covered_worst_net_cents"], 391200)
        self.assertEqual(self.verify(loss="22477.99")["best"]["outlets"], {"Hill": "Ridge"})
        self.assertEqual(self.verify(loss="22478")["best"]["outlets"], {"Creek": "Ridge"})
        self.assertIn("If Ridge closes  |  Hill -> Fork via Cash", self.cli("--cover-closures"))

    def test_combined_cuts_different_backup_borrowing_and_one_thousandth_of_capacity(self):
        self.expand()
        r = self.verify()
        self.assertEqual(r["foregone_cent_bp"], 0)
        plan = r["best"]
        self.assertEqual(plan["outlets"], {"Hill": "Ridge", "Creek": "Ridge"})
        self.assertEqual(plan["facility"], "Bridge")
        self.assertEqual(plan["peak_draw_cents"], 8210000)
        self.assertEqual(plan["covered_peak_draw_cents"], 10985000)
        self.assertEqual(plan["covered_worst_net_cents"], -1982074)
        for case in plan["fallbacks"]["Ridge"]["by_case"].values():
            self.assertEqual(case["fee_cents"], 120000)
            self.assertEqual(sum(r["principal_paid_cents"] for r in case["events"]), case["draw_cents"])
        self.edit("mill_limits", "Fork,Sawlog,green_short_ton,7800", "Fork,Sawlog,green_short_ton,7799.999")
        self.assertEqual(len(self.verify()["best"]["outlets"]), 1)

    def test_can_neither_switch_banks_after_purchase_nor_roll_over_maturity(self):
        self.expand()
        self.edit("credit", "140000", "109849.99")
        gap = self.verify()
        self.assertEqual(gap["ordinary"]["uncovered"], {"Ridge": {"opening_shortfall": 1}})
        self.assertEqual(len(gap["best"]["outlets"]), 1)
        self.edit("credit", "109849.99", "109850")
        self.assertEqual(len(self.verify()["best"]["outlets"]), 2)
        self.write("credit", ["Winter,Short,110000,6,350,30"])
        late = self.verify()
        self.assertEqual(late["ordinary"]["uncovered"], {"Fork": {"maturity_shortfall": 1}})
        for name in ("Hill", "Creek"):
            self.edit(name + "/payments", "Ridge,45", "Ridge,30")
        self.assertEqual(len(self.verify()["best"]["outlets"]), 2)

    def test_no_route_picking_after_volume_reveals_the_product_mix(self):
        self.write("tracts", ["Winter,Hill,5,1"])
        self.write("credit", [])
        self.write("Hill/volumes", [f"Hill,{k},50,x,{g},ton,{int(k == g)}" for k in "XY" for g in "XY"])
        self.write("Hill/bids", [f"Hill,{m},delivered,,0,0" for m in "ABC"])
        self.write("Hill/payments", [f"Hill,{m},1,100" for m in "ABC"])
        self.write("mill_limits", [f"Winter,{m},{g},ton,1" for m in "ABC" for g in "XY"])
        self.write("Hill/rates", [f"Hill,{m},{g},ton,{v},0,0" for m, values in zip("ABC", [(20, 20), (10, 0), (0, 10)])
                                  for g, v in zip("XY", values)])
        # After A closes, B fits X and C fits Y. Neither covers both cases.
        r = self.verify(loss="0")
        self.assertFalse(r["best"]["outlets"])
        self.assertEqual(r["ordinary"]["uncovered"], {"A": {"loss_limit": 2}})
        self.edit("Hill/rates", "C,X,ton,0", "C,X,ton,6")
        self.edit("Hill/rates", "B,Y,ton,0", "B,Y,ton,5")
        self.assertEqual(self.verify(loss="0")["best"]["fallbacks"]["A"]["outlets"], {"Hill": "C"})

    def test_one_outlet_pass_and_input_order(self):
        initial = self.cli("--cover-closures", "--json")
        for path in self.folder.rglob("*.csv"):
            header, *records = path.read_text().splitlines()
            path.write_text("\n".join([header, *reversed(records)]) + "\n")
        self.assertEqual(self.cli("--cover-closures", "--json"), initial)
        self.assertFalse(self.verify(days=0)["best"]["fallbacks"])
        self.write("tracts", ["Winter,Hill,85000,38"])
        for sheet in ("Hill/bids", "Hill/rates", "Hill/payments", "mill_limits"):
            path = self.folder / (sheet + ".csv")
            self.write(sheet, [r for r in path.read_text().splitlines()[1:] if ",Fork," not in r])
        r = self.verify()
        self.assertEqual(r["ordinary"]["uncovered"], {"Ridge": {"no_outlet": 1}})
        self.assertEqual(r["best"]["covered_peak_draw_cents"], 0)


class Quotes(Files):
    def prices(self, **kwargs):
        return json.loads(self.cli("--quotes", "--json", **kwargs))["quotes"]

    def one(self, low="10", high="30", cost="0", pay=30):
        self.write("tracts", ["Winter,Creek,11,1"])
        self.write("Creek/bids", ["Creek,Ridge,delivered,,0,0"])
        self.write("Creek/rates", [f"Creek,Ridge,Sawlog,ton,1,{cost},0"])
        self.write("Creek/volumes", [f"Creek,Low,50,x,Sawlog,ton,{low}", f"Creek,High,50,x,Sawlog,ton,{high}"])
        self.write("Creek/payments", [f"Creek,Ridge,{pay},100"])
        self.write("mill_limits", ["Winter,Ridge,Sawlog,ton,100"])
        self.write("credit", [])

    def test_reprice_both_sides_of_each_full_sized_ceiling(self):
        quotes = self.prices()
        for name, ceiling in [("Creek", 13557439), ("Hill", 11657439), ("Longleaf", 13555756)]:
            with self.subTest(name=name):
                q = quotes[name]
                self.assertEqual(q["ceiling_cents"], ceiling)
                self.assertEqual(q["at_ceiling_gain_cent_bp"], 5000)
                self.assertEqual(q["tested_price_cents"], ceiling + 1)
                self.assertEqual(q["next_plan"]["blocker"], "better_alternative")
                for price in (ceiling, ceiling + 1):
                    self.reset()
                    self.edit("tracts", f",{name},{q['ask_cents']//100},", f",{name},{D(price)/100},")
                    results = enumerate_plans(self.folder, 35000000, 80, 2000000)
                    with_tract = max(v[0] for (pairs, _), v in results.items() if name in dict(pairs))
                    excluded = max(v[0] for (pairs, _), v in results.items() if name not in dict(pairs))
                    self.assertEqual(excluded, q["best_without"]["weighted_net_cent_bp"])
                    self.assertEqual(with_tract - excluded, 5000 if price == ceiling else -5000)
                    plan = json.loads(self.cli("--json"))["best"]
                    self.assertEqual(name in plan["outlets"], price == ceiling)
        self.assertEqual(quotes["Longleaf"]["best_at_ask"]["facility"], "Bridge")
        self.assertEqual(quotes["Longleaf"]["at_ceiling"]["facility"], "Cash")
        self.assertEqual(quotes["Longleaf"]["headroom_cents"], -3044244)

    def test_exact_tie_zero_no_bid_and_fractional_mean(self):
        self.one(low="10", high="10.01")
        q = self.prices()["Creek"]
        self.assertEqual(q["ceiling_cents"], 1000)
        self.assertEqual(q["at_ceiling_gain_cent_bp"], 5000)
        self.assertEqual(q["next_plan"]["weighted_net_cent_bp"], -5000)
        self.one(cost="1")
        tie = self.prices()["Creek"]
        self.assertEqual(tie["ceiling_cents"], 0)
        self.assertEqual(tie["at_ceiling_gain_cent_bp"], 0)
        row = next(csv.DictReader(StringIO(self.cli("--quotes-csv"))))
        self.assertEqual((row["at_ceiling"], row["individual_ceiling_usd"]), ("tie", "0.00"))
        self.one(cost="1.01")
        rejected = self.prices()["Creek"]
        self.assertIsNone(rejected["ceiling_cents"])
        self.assertEqual(rejected["tested_price_cents"], 0)
        self.assertEqual(rejected["blockers"], {"better_alternative": 1})
        row = next(csv.DictReader(StringIO(self.cli("--quotes-csv", days=0))))
        self.assertEqual((row["at_ceiling"], row["individual_ceiling_usd"]), ("no_bid", ""))
        self.assertIn("crew", row["blocking_constraints"])

    def test_each_constraint_can_set_the_limit(self):
        self.one()
        risk = self.prices(loss="1.25")["Creek"]
        self.assertEqual((risk["ceiling_cents"], risk["next_plan"]["blocker"]), (1125, "loss_limit"))
        cash = self.prices(cash="15")["Creek"]
        self.assertEqual((cash["ceiling_cents"], cash["next_plan"]["blocker"]), (1500, "opening_shortfall"))
        self.write("credit", ["Winter,Bank,100,0,0,30"])
        ready = self.prices(cash="15")["Creek"]
        self.assertEqual(ready["ceiling_cents"], 2000)
        self.assertEqual(ready["at_ceiling"]["facility"], "Bank")
        self.edit("Creek/payments", ",30,", ",31,")
        late = self.prices(cash="15")["Creek"]
        self.assertEqual(late["ceiling_cents"], 1500)
        self.assertEqual(late["blockers"], {"opening_shortfall": 1, "maturity_shortfall": 1})
        self.assertIsNone(self.prices(cash="0")["Creek"]["best_at_ask"])

    def test_price_can_change_which_companion_is_affordable(self):
        self.one(low="50", high="50")
        self.write("tracts", ["Winter,Creek,11,2", "Winter,Hill,10,1", "Winter,Longleaf,35,1"])
        for tract, extent in (("Hill", 18), ("Longleaf", 50)):
            self.write(tract + "/bids", [f"{tract},Ridge,delivered,,0,0"])
            self.write(tract + "/rates", [f"{tract},Ridge,Sawlog,ton,1,0,0"])
            self.write(tract + "/volumes", [f"{tract},{k},50,x,Sawlog,ton,{extent}" for k in ("Low", "High")])
            self.write(tract + "/payments", [f"{tract},Ridge,30,100"])
        # Longleaf is best alone. Hill leaves room to raise Creek farther.
        q = self.prices(cash="50", days=3)["Creek"]
        self.assertIn("Longleaf", q["best_at_ask"]["outlets"])
        self.assertIn("Hill", q["at_ceiling"]["outlets"])
        self.assertEqual(q["best_without"]["mean_net_cents"], 2300)
        self.assertEqual(q["ceiling_cents"], 3500)
        self.assertEqual(q["at_ceiling_gain_cent_bp"], 0)

    def test_all_pennies_in_competing_small_markets(self):
        self.check_pennies(False)

    def test_all_pennies_with_backup_and_joint_volumes(self):
        self.check_pennies(True)

    def check_pennies(self, cover):
        # Three cuts, two competing outlets, two joint scenarios, a short
        # loan and a cash alternative. Recompute every affordable price.
        for trial in range(4):
            self.write("credit", [f"Winter,L,0.17,29,0.01,{15 + trial * 5}"])
            self.write("mill_limits", ["Winter,A,Sawlog,ton,6", "Winter,B,Sawlog,ton,7"])
            names = ["Creek", "Hill", "Longleaf"]
            self.write("tracts", [f"Winter,{k},0.0{i + 3},{i + 1}" for i, k in enumerate(names)])
            for i, name in enumerate(names):
                self.write(name + "/volumes", [f"{name},Light,25,x,Sawlog,ton,{1 + i}",
                                                f"{name},Heavy,75,x,Sawlog,ton,{5 - i}"])
                self.write(name + "/bids", [f"{name},A,delivered,,0.01,5", f"{name},B,delivered,,0,0"])
                self.write(name + "/rates", [f"{name},A,Sawlog,ton,0.0{7-i},0.01,0.01",
                                             f"{name},B,Sawlog,ton,0.0{4+i},0.01,0"])
                self.write(name + "/payments", [f"{name},A,20,100", f"{name},B,25,100"])
            cash, days, loss = 9 + trial, 3 + trial, 1 + trial
            extra = ["--cover-closures"] if cover else []
            quotes = json.loads(self.cli("--json", "--quotes", *extra, cash=str(D(cash)/100),
                                         days=days, loss=str(D(loss)/100)))["quotes"]
            for name in names:
                approved = []
                for price in range(cash + 18):
                    plans = enumerate_plans(self.folder, cash, days, loss, (name, price))
                    if cover:
                        plans = covered_plans(plans)
                    best_without = max(v[0] for (pairs, _), v in plans.items() if name not in dict(pairs))
                    candidates = [v[0] for (pairs, _), v in plans.items() if name in dict(pairs)]
                    if candidates and max(candidates) >= best_without:
                        approved.append(price)
                self.assertEqual(quotes[name]["best_without"]["weighted_net_cent_bp"], best_without)
                self.assertEqual(quotes[name]["ceiling_cents"], max(approved, default=None))
                self.assertEqual(approved, list(range(len(approved))))

    def test_covered_cut_needs_discount_or_new_capacity(self):
        quotes = json.loads(self.cli("--cover-closures", "--quotes", "--json"))["quotes"]
        for name, limit in (("Creek", 10152200), ("Hill", 10891200), ("Longleaf", None)):
            q = quotes[name]
            self.assertEqual(q["ceiling_cents"], limit)
            self.assertEqual(q["tested_price_cents"], 0 if limit is None else limit + 1)
            for price in ([0] if limit is None else [limit, limit + 1]):
                options = covered_plans(enumerate_plans(self.folder, 35000000, 80, 2000000, (name, price)))
                other = max(v[0] for (pairs, _), v in options.items() if name not in dict(pairs))
                self.assertEqual(q["best_without"]["weighted_net_cent_bp"], other)
                eligible = [v[0] for (pairs, _), v in options.items() if name in dict(pairs) and v[0] >= other]
                self.assertEqual(bool(eligible), price == limit)
                if eligible:
                    self.assertEqual(max(eligible) - other, q["at_ceiling_gain_cent_bp"])
                    self.assertEqual(q["at_ceiling"]["covered_worst_net_cents"], -2000000)
                    self.assertEqual(q["next_plan"]["uncovered"], {"Ridge": {"loss_limit": 1}})
        self.assertEqual(quotes["Creek"]["headroom_cents"], -247800)
        self.assertEqual(quotes["Creek"]["at_ceiling_gain_cent_bp"], 11503250000)
        self.assertIn("mill_capacity", quotes["Longleaf"]["blocked_closures"]["Ridge"])
        self.assertIn("Ridge closed (maximum loss)", self.cli("--cover-closures", "--quotes"))

    def test_covered_pair_at_limit_rechecks_fees_interest_and_loan(self):
        self.expand()
        q = json.loads(self.cli("--cover-closures", "--quotes", "--json"))["quotes"]
        creek = q["Creek"]["at_ceiling"]
        self.assertEqual(q["Creek"]["ceiling_cents"], 10417838)
        self.assertEqual(creek["facility"], "Bridge")
        self.assertEqual(creek["covered_peak_draw_cents"], 11002838)
        self.assertEqual(creek["covered_worst_net_cents"], -2000000)
        self.assertEqual(q["Hill"]["at_ceiling"]["outlets"], {"Hill": "Ridge"})
        self.assertEqual(q["Longleaf"]["at_ceiling_gain_cent_bp"], 2500)
        self.assertEqual(q["Longleaf"]["next_plan"]["blocker"], "better_alternative")
        for price in (10417838, 10417839):
            self.edit("tracts", "104000", str(D(price)/100))
            result = json.loads(self.cli("--cover-closures", "--json"))
            self.assertEqual(result["best"] == creek, price == 10417838)
            self.assertEqual(len(result["best"]["outlets"]), 2 if price == 10417838 else 1)
            self.reset()
            self.expand()

    def test_covered_csv_preserves_zero_tie_no_bid_and_route_choice(self):
        def row(cash="100"):
            return next(csv.DictReader(StringIO(self.cli("--cover-closures", "--quotes-csv", cash=cash))))

        self.one(cost="1")
        self.assertEqual(row()["at_ceiling"], "no_bid")
        self.assertEqual(row()["individual_ceiling_usd"], "")
        self.assertIn("no other offer", row()["blocking_constraints"])
        self.write("Creek/bids", [f"Creek,{k},delivered,,0,0" for k in "ABC"])
        self.write("Creek/payments", [f"Creek,{k},30,100" for k in "ABC"])
        self.write("mill_limits", [f"Winter,{k},Sawlog,ton,100" for k in "ABC"])
        self.write("Creek/rates", [f"Creek,{k},Sawlog,ton,1,1,0" for k in "ABC"])
        tied = row()
        self.assertEqual((tied["at_ceiling"], tied["individual_ceiling_usd"]), ("tie", "0.00"))
        self.assertIn("A closed -> Creek -> B via Cash", tied["backup_routes_at_ceiling"])
        # The first physical option never fits. Its outlay must not bound B and C.
        self.edit("Creek/rates", "ton,1,1,0", "ton,1,0,0")
        self.edit("Creek/rates", "A,Sawlog,ton,1,0,0", "A,Sawlog,ton,1,2,0")
        self.assertEqual(row("15")["individual_ceiling_usd"], "15.00")
        self.assertEqual(row("15")["covered_worst_usd"], "-5.00")
        self.assertEqual(row("15")["covered_peak_draw_usd"], "0.00")
        self.assertEqual(row("15")["required_cover"], "any_one_mill")
        self.assertIn("B closed -> Creek -> C via Cash", row("15")["backup_routes_at_ceiling"])

    def test_covered_export_is_stable_and_exclusive_to_portfolio(self):
        initial = self.cli("--cover-closures", "--quotes-csv")
        for path in self.folder.rglob("*.csv"):
            header, *records = path.read_text().splitlines()
            path.write_text("\n".join([header, *reversed(records)]) + "\n")
        self.assertEqual(self.cli("--cover-closures", "--quotes-csv"), initial)
        result = subprocess.run([sys.executable, "-BI", str(TOOL), str(self.folder), "--cash", "1",
                                 "--cover-closures"], capture_output=True, text=True)
        self.assertEqual((result.returncode, result.stdout), (2, ""))
        self.assertIn("requires --portfolio", result.stderr)

    def test_negotiation_export_preserves_exact_edges_and_is_order_stable(self):
        raw = self.cli("--quotes-csv")
        data = list(csv.DictReader(StringIO(raw)))
        self.assertEqual([r["tract"] for r in data], ["Creek", "Hill", "Longleaf"])
        self.assertEqual(data[-1]["change_at_ask_usd"], "-31669.205000")
        self.assertEqual(data[-1]["change_at_ceiling_usd"], "0.005000")
        self.assertEqual(data[-1]["headroom_usd"], "-30442.44")
        self.assertEqual(data[-1]["at_ask"], "better_alternative")
        self.assertEqual(data[-1]["at_ceiling"], "advantage")
        self.assertEqual(data[-1]["peak_draw_at_ceiling_usd"], "0.00")
        self.assertIn("Longleaf -> Ridge via Cash", data[-1]["plan_at_ceiling"])
        for file in self.folder.rglob("*.csv"):
            header, *rows = file.read_text().splitlines()
            file.write_text("\n".join([header, *reversed(rows)]) + "\n")
        self.assertEqual(self.cli("--quotes-csv"), raw)
        self.assertIn("never combine", self.cli("--quotes"))
        self.cli("--quotes-csv", "--json", status=2)


def split_key(plan):
    return tuple(sorted(((t, g), m) for t, grades in plan["outlets"].items() for g, m in grades.items())), plan["facility"]


def stumpage_plans(folder, cash, days, loss, cover=False, split=False, override=None):
    floors = {r["tract"]: cents(r["minimum_usd"]) for r in read(folder, "stumpage")}
    if override:
        floors.update([override])
    # Exhaust entire markets with forms locked, including for backup
    # eligibility. Only then compete those markets against each other.
    for flags in product([False, True], repeat=len(floors)):
        selected = {k: floors[k] for k, take in zip(floors, flags) if take}
        plans = enumerate_plans(folder, cash, days, loss, split=split, stumpage=selected)
        pool = covered_plans(plans) if cover else plans
        for (pairs, bank), (value, profits) in pool.items():
            bought = {k[0] if split else k for k, _ in pairs}
            if selected.keys() <= bought:
                yield frozenset(selected), pairs, bank, value, profits


class Stumpage(Files):
    def verify(self, cover=False, split=False, cash="350000", days=80, loss="20000"):
        flags = ["--stumpage"]
        if cover:
            flags.append("--cover-closures")
        if split:
            flags.append("--split-products")
        report = json.loads(self.cli(*flags, "--json", cash=cash, days=days, loss=loss))
        pool = list(stumpage_plans(self.folder, cents(cash), days, cents(loss), cover, split))
        for field in ("fixed", "best"):
            plan = report[field]
            forms = {k for k, p in plan["seller_payments"].items() if p["form"] == "pay_as_cut"}
            self.assertEqual(plan["weighted_net_cent_bp"], max(v for f, _, _, v, _ in pool if not f or field == "best"))
            self.assertEqual(plan["seller_payments"].keys(), plan["outlets"].keys())
            for closed, state in [("", plan), *plan.get("fallbacks", {}).items()]:
                key = split_key(state)[0] if split else tuple(sorted(state["outlets"].items()))
                self.assertNotIn(closed, dict(key).values())
                self.assertEqual(state["facility"], plan["facility"])
                self.assertEqual(state["outlets"].keys(), plan["outlets"].keys())
                profits = next(p for f, r, bank, _, p in pool
                               if f == forms and r == key and bank == state["facility"])
                for case, row in state["by_case"].items():
                    self.assertEqual(row["net_cents"], profits[case])
                    self.assertEqual(row["purchase_cents"],
                                     sum(s["by_case_cents"][case] for s in plan["seller_payments"].values()))
        return report

    def test_risk_sharing_makes_a_better_covered_purchase_possible(self):
        result = self.verify(cover=True)
        self.assertEqual(result["fixed"]["outlets"], {"Hill": "Ridge"})
        self.assertEqual(result["fixed"]["covered_worst_net_cents"], 391200)
        self.assertEqual(result["gain_over_fixed_cent_bp"], 802525 * 10000)
        best = result["best"]
        self.assertEqual(best["outlets"], {"Creek": "Ridge"})
        self.assertEqual(best["covered_worst_net_cents"], -1247800)
        seller = best["seller_payments"]["Creek"]
        self.assertEqual(seller["change_from_ask_cent_bp"], 100000 * 10000)
        self.assertEqual(seller["by_case_cents"], dict(Low=9400000, Base=10370000, High=11860000))
        self.assertEqual(best["fallbacks"]["Ridge"]["purchase_by_case_cents"], seller["by_case_cents"])
        self.assertIn("Creek", self.verify(True, loss="12478")["best"]["outlets"])
        self.assertEqual(self.verify(True, loss="12477.99")["gain_over_fixed_cent_bp"], 0)
        self.assertEqual(self.verify()["best"]["seller_payments"]["Creek"]["form"], "fixed")

    def test_multiple_sellers_and_loans_with_and_without_sorting(self):
        self.edit("stumpage", "94000", "80000")
        with (self.folder / "stumpage.csv").open("a") as stream:
            stream.write("Winter,Hill,Sawlog,green_short_ton,18,64000\nWinter,Hill,Pulpwood,green_short_ton,8,64000\n")
        pair = self.verify()["best"]
        self.assertEqual(pair["facility"], "Short")
        self.assertEqual({k: p["form"] for k, p in pair["seller_payments"].items()},
                         {"Creek": "pay_as_cut", "Hill": "pay_as_cut"})
        for cash in ("120000", "290000", "350000"):
            for cover in (False, True):
                self.verify(cover, True, cash=cash)
        self.edit("stumpage", ",18,", ",80,")
        mixed = self.verify()["best"]
        self.assertEqual({k: p["form"] for k, p in mixed["seller_payments"].items()},
                         {"Creek": "pay_as_cut", "Hill": "fixed"})

    def test_one_floor_including_empty_cut_and_half_even_product_rounding(self):
        self.write("Creek/volumes", [f"Creek,{case},{w},x,{g},green_short_ton,{q}"
                                     for case, w, q in [("Low", 25, "0"), ("Base", 50, "0.005"), ("High", 25, "0.015")]
                                     for g in ["Sawlog", "Pulpwood"]])
        self.edit("stumpage", "94000", "0.02")
        self.edit("stumpage", ",25,", ",1,")
        self.edit("stumpage", ",8,", ",3,")
        report = self.verify(days=0)
        offer = report["stumpage"]["Creek"]
        self.assertEqual(offer["scaled_cents"], dict(Low=0, Base=2, High=6))
        self.assertEqual(offer["proposed"]["by_case_cents"], dict(Low=2, Base=2, High=6))
        self.assertEqual(report["best"]["seller_payments"], {})

    def test_route_sheet_counts_the_seller_once_in_each_state(self):
        self.edit("stumpage", "94000", "80000")
        for split in (False, True):
            flags = ["--split-products"] if split else []
            best = self.verify(True, split)["best"]
            rows = list(csv.DictReader(StringIO(self.cli("--stumpage", "--cover-closures", *flags, "--routes-csv"))))
            self.assertEqual({r["purchase_form"] for r in rows}, {"pay_as_cut"})
            for closed, state in [("", best), *best["fallbacks"].items()]:
                for case, ledger in state["by_case"].items():
                    group = [r for r in rows if (r["closed_mill"], r["case"]) == (closed, case)]
                    self.assertEqual(sum(cents(r["purchase_usd"]) for r in group), ledger["purchase_cents"])
                    self.assertEqual(sum(cents(r["net_usd"]) for r in group), ledger["net_cents"])

    def test_malformed_offers_are_opt_in_and_never_produce_partial_output(self):
        ordinary = self.cli("--json")
        row = "Winter,Creek,Sawlog,green_short_ton,25,94000"
        other = row.replace("Sawlog", "Pulpwood")
        for bad in ([], [row], [row, row, other], [row, other.replace("94000", "0")],
                    [row, other.replace("Winter", "X")], [row, other.replace("Creek", "X")],
                    [row, other.replace("_ton", "_lb")], [row, other.replace("25", "25.001")]):
            self.write("stumpage", bad)
            self.assertIn("stumpage.csv", self.cli("--stumpage", "--routes-csv", status=2))
        self.assertEqual(ordinary, self.cli("--json"))
        for args in [("--reserve-quota", "0"), ("--split-products", "--sorting-fee", "0")]:
            self.assertIn("--stumpage requires", self.cli("--stumpage", *args, status=2))

    def test_size_limit_includes_optional_purchase_forms(self):
        for k in range(5):
            name = f"West{k}"
            (self.folder / name).mkdir()
            for src in (self.folder / "Creek").glob("*.csv"):
                (self.folder / name / src.name).write_text(src.read_text().replace("Creek", name))
            with (self.folder / "tracts.csv").open("a") as f:
                f.write(f"Winter,{name},90000,5\n")
            with (self.folder / "stumpage.csv").open("a") as f:
                for g in ("Sawlog", "Pulpwood"):
                    f.write(f"Winter,{name},{g},green_short_ton,25,94000\n")
        self.assertIn("stumpage combinations", self.cli("--stumpage", "--json", status=2))


class Guarantees(Files):
    def quote(self, *args, **kwargs):
        return json.loads(self.cli("--stumpage", "--quotes", "--json", *args, **kwargs))["guarantees"]["Creek"]

    def test_full_sized_endpoints_and_replay_of_seller_and_buyer_boundary(self):
        q = self.quote("--cover-closures")
        self.assertEqual((q["seller_minimum_cents"], q["buyer_limit_cents"]), (9000000, 10152200))
        self.assertEqual(q["outcome"], "overlap")
        self.assertEqual(q["at_limit"]["covered_worst_net_cents"], -2000000)
        self.assertEqual(q["next_plan"]["uncovered"], {"Ridge": {"loss_limit": 1}})
        self.assertEqual(q["at_seller_minimum"]["weighted_net_cent_bp"], 5286450 * 10000)
        for floor in (8999999, 9000000, 10152200, 10152201):
            self.reset()
            self.edit("stumpage", "94000", str(D(floor) / 100))
            report = json.loads(self.cli("--stumpage", "--cover-closures", "--json"))
            change = report["stumpage"]["Creek"]["proposed"]["change_from_ask_cent_bp"]
            self.assertEqual(change >= 0, floor >= 9000000)
            self.assertEqual("Creek" in report["best"]["outlets"], floor <= 10152200)
            if floor == 8999999:
                self.assertEqual(change, -2500)  # 1/4 cent below equivalent even when displayed means tie
            answers = list(stumpage_plans(self.folder, 35000000, 80, 2000000, True))
            self.assertEqual(report["best"]["weighted_net_cent_bp"], max(a[3] for a in answers))

    def test_fixed_price_stays_available_and_loan_cost_blocks_mean_equivalence(self):
        q = self.quote()
        self.assertEqual(q["outcome"], "gap")
        self.assertEqual(q["gap_cents"], 4602)
        self.assertEqual(q["buyer_limit_cents"], 8995398)
        self.assertEqual(q["alternative"]["seller_payments"]["Creek"]["form"], "fixed")
        self.assertEqual(q["at_limit"]["weighted_net_cent_bp"], q["alternative"]["weighted_net_cent_bp"])
        self.assertEqual(q["next_plan"]["blocker"], "better_alternative")
        self.assertIsNone(q["at_seller_minimum"])
        for minimum in (8995398, 8995399):
            pool = list(stumpage_plans(self.folder, 35000000, 80, 2000000, override=("Creek", minimum)))
            self.assertEqual(max(a[3] for a in pool if a[0]) >= max(a[3] for a in pool if not a[0]),
                             minimum == 8995398)

    def test_exact_tie_with_split_routes_and_gap_when_all_losses_excluded(self):
        tie = self.quote("--split-products", "--cover-closures")
        self.assertEqual(tie["outcome"], "overlap")
        self.assertEqual(tie["buyer_limit_cents"], tie["seller_minimum_cents"])
        self.assertEqual(tie["at_limit"]["weighted_net_cent_bp"], tie["alternative"]["weighted_net_cent_bp"])
        self.assertEqual(set(tie["at_limit"]["fallbacks"]), {"Fiber", "Ridge"})
        q = self.quote("--cover-closures", loss="0")
        self.assertEqual(q["buyer_limit_cents"], 8152200)
        self.assertEqual(q["gap_cents"], 847800)
        self.assertEqual(q["at_limit"]["covered_worst_net_cents"], 0)
        self.assertIn("No overlap", self.cli("--cover-closures", "--stumpage", "--quotes", loss="0"))

    def test_no_bid_and_zero_are_distinct_and_maximum_input_is_allowed(self):
        Quotes.one(self, low="1", high="1")
        self.write("stumpage", ["Winter,Creek,Sawlog,ton,2,0"])
        no = self.quote()
        self.assertEqual((no["outcome"], no["buyer_limit_cents"], no["tested_price_cents"]), ("no_bid", None, 0))
        self.assertIn("better_alternative", no["blockers"])
        self.assertIn("No competitive offer", self.cli("--stumpage", "--quotes"))
        self.assertEqual(self.quote(days=0)["blockers"], {})
        self.write("stumpage", ["Winter,Creek,Sawlog,ton,0,0"])
        self.edit("tracts", ",11,", ",0,")
        zero = self.quote()
        self.assertEqual((zero["seller_minimum_cents"], zero["buyer_limit_cents"], zero["outcome"]), (0, 0, "overlap"))
        maximum = "999999999999.99"
        self.write("tracts", [f"Winter,Creek,{maximum},1"])
        self.write("Creek/rates", [f"Creek,Ridge,Sawlog,ton,{maximum},0,0"])
        q = self.quote(cash=maximum)
        self.assertEqual((q["buyer_limit_cents"], q["tested_price_cents"]), (cents(maximum), None))
        self.assertEqual(q["seller_minimum_cents"], cents(maximum))
        self.assertIn("maximum input price", self.cli("--stumpage", "--quotes-csv", cash=maximum))

    def test_all_pennies_with_other_sellers_loans_and_optional_closure_protection(self):
        self.write("tracts", ["Winter,Creek,0.07,1", "Winter,Hill,0.05,1"])
        self.write("mill_limits", ["Winter,A,Sawlog,ton,6", "Winter,B,Sawlog,ton,7"])
        self.write("stumpage", ["Winter,Creek,Sawlog,ton,0.02,0.06", "Winter,Hill,Sawlog,ton,0.01,0.03"])
        for name, low, high in [("Creek", 1, 4), ("Hill", 3, 2)]:
            self.write(name + "/volumes", [f"{name},Dry,25,x,Sawlog,ton,{low}", f"{name},Wet,75,x,Sawlog,ton,{high}"])
            self.write(name + "/bids", [f"{name},A,delivered,,0.01,5", f"{name},B,delivered,,0,0"])
            self.write(name + "/rates", [f"{name},A,Sawlog,ton,0.08,0.01,0.01", f"{name},B,Sawlog,ton,0.05,0.01,0"])
            self.write(name + "/payments", [f"{name},A,20,100", f"{name},B,25,100"])
        for cover in (False, True):
            for cash, days, maturity in [(7, 1, 20), (10, 2, 24), (12, 2, 25)]:
                self.write("credit", [f"Winter,L,0.16,75,0.01,{maturity}"])
                extra = ["--cover-closures"] if cover else []
                quotes = json.loads(self.cli("--stumpage", "--json", "--quotes", *extra, cash=str(D(cash) / 100),
                                             days=days, loss="0.02"))["guarantees"]
                for name, ask, dry, wet in [("Creek", 7, 2, 8), ("Hill", 5, 3, 2)]:
                    q = quotes[name]
                    lower = next(i for i in range(ask + 1) if max(dry, i) + 3 * max(wet, i) >= 4 * ask)
                    self.assertEqual(q["seller_minimum_cents"], lower)
                    approved = {}
                    for guarantee in range(cash + 17):
                        candidates = list(stumpage_plans(self.folder, cash, days, 2, cover, override=(name, guarantee)))
                        rival = max(v for f, _, _, v, _ in candidates if name not in f)
                        self.assertEqual(q["alternative"]["weighted_net_cent_bp"], rival)
                        qualified = [v for f, _, _, v, _ in candidates if name in f and v >= rival]
                        if qualified:
                            approved[guarantee] = max(qualified)
                    self.assertEqual(q["buyer_limit_cents"], max(approved, default=None))
                    self.assertEqual(list(approved), list(range(len(approved))))
                    self.assertEqual(q["outcome"] == "overlap", lower in approved)
                    if approved:
                        self.assertEqual(q["at_limit"]["weighted_net_cent_bp"], approved[max(approved)])
                        self.assertTrue(q["next_plan"]["blocker"])
                    if lower in approved:
                        self.assertEqual(q["at_seller_minimum"]["weighted_net_cent_bp"], approved[lower])

    def test_export_preserves_fractional_means_and_distinguishes_refusal_causes(self):
        def sheet(*args, **kwargs):
            output = self.cli("--stumpage", "--quotes-csv", *args, **kwargs)
            return list(csv.DictReader(StringIO(output)))[0]

        ordinary = sheet()
        self.assertEqual(ordinary["seller_mean_at_limit_usd"], "103988.495000")
        self.assertEqual(ordinary["gap_usd"], "46.02")
        self.assertEqual(ordinary["blocking_constraints"], "higher expected profit elsewhere")
        covered = sheet("--cover-closures")
        self.assertEqual(covered["blocking_constraints"], "Ridge closed (maximum loss)")
        self.assertIn("opening cash", covered["all_constraints"])
        self.assertEqual(covered["tested_minimum_usd"], "101522.01")
        self.assertEqual(covered["worst_at_limit_usd"], "-20000.00")
        self.assertEqual(covered["required_cover"], "any_one_mill")
        skipped = sheet(days=0)
        self.assertEqual((skipped["outcome"], skipped["buyer_limit_usd"]), ("no_bid", ""))
        self.assertEqual(skipped["blocking_constraints"], "crew or mill capacity")
        self.assertEqual(skipped["tested_minimum_usd"], "0.00")
        self.write("stumpage", list(reversed((self.folder / "stumpage.csv").read_text().splitlines()[1:])))
        self.assertEqual(covered, sheet("--cover-closures"))

    def test_all_routes_fail_at_first_unfunded_cent_with_unchanged_seller_terms(self):
        self.write("tracts", ["Winter,Creek,11,1"])
        self.write("credit", [])
        self.write("mill_limits", [f"Winter,{m},Sawlog,ton,20" for m in "AB"])
        self.write("Creek/bids", [f"Creek,{m},delivered,,0,0" for m in "AB"])
        self.write("Creek/rates", [f"Creek,{m},Sawlog,ton,2,0,0" for m in "AB"])
        self.write("Creek/payments", [f"Creek,{m},30,100" for m in "AB"])
        self.write("Creek/volumes", ["Creek,Low,50,x,Sawlog,ton,10", "Creek,High,50,x,Sawlog,ton,20"])
        self.write("stumpage", ["Winter,Creek,Sawlog,ton,0.50,8"])
        q = self.quote("--cover-closures", cash="10")
        self.assertEqual(q["buyer_limit_cents"], 1000)
        refusal = q["next_plan"]
        self.assertEqual(refusal["route_failures"], {"opening_shortfall": 2})
        self.assertEqual(refusal["seller_payments"]["Creek"]["minimum_cents"], 1001)
        self.assertEqual(refusal["purchase_by_case_cents"], {"Low": 1001, "High": 1001})


class Counteroffers(Files):
    def quotes(self, *args, **kwargs):
        return json.loads(self.cli("--stumpage", "--quotes", "--json", *args, **kwargs))["guarantees"]["Creek"]

    def test_both_rate_counters_replay_and_beat_the_next_best_covered_purchase(self):
        q = self.quotes("--cover-closures", loss="0")
        self.assertEqual(q["outcome"], "gap")
        self.assertEqual(q["best_counter_product"], "Pulpwood")
        for grade, price, gain in [("Pulpwood", 989, 901850), ("Sawlog", 2574, 899875)]:
            self.reset()
            row = q["counteroffers"][grade]
            self.assertEqual(row["rate_cents"], price)
            self.assertEqual(row["gain_cent_bp"], gain * 10000)
            self.assertEqual(row["plan"]["covered_worst_net_cents"], 0)
            self.assertEqual(row["plan"]["fallbacks"]["Ridge"]["outlets"], {"Creek": "Fork"})
            # Rebuild payments with Decimal and check every lower rate down to the submitted one.
            volumes = read(self.folder / "Creek", "volumes")
            rates = {r["product"]: D(r["rate_usd"]) for r in read(self.folder, "stumpage")}
            for trial in range(cents(rates[grade]), price + 1):
                rates[grade] = D(trial) / 100
                scaled, weights = Counter(), {}
                for r in volumes:
                    scaled[r["case"]] += cents(rates[r["product"]] * D(r["quantity"]))
                    weights[r["case"]] = cents(r["probability_pct"])
                receipts = sum(max(8152200, x) * weights[k] for k, x in scaled.items())
                self.assertEqual(receipts >= 10400000 * 10000, trial == price)
                if trial == price - 1:
                    self.assertEqual(row["previous_change_cent_bp"], receipts - 10400000 * 10000)
            self.assertEqual(row["seller"]["expected_cent_bp"], receipts)
            self.write("stumpage", [f"Winter,Creek,{g},green_short_ton,{r},81522" for g, r in rates.items()])
            replay = json.loads(self.cli("--stumpage", "--cover-closures", "--json", loss="0"))
            self.assertEqual(row["plan"], replay["best"])
            pool = list(stumpage_plans(self.folder, 35000000, 80, 0, cover=True))
            self.assertEqual(row["plan"]["weighted_net_cent_bp"], max(p[3] for p in pool))

    def test_price_changes_cannot_displace_better_competing_purchase(self):
        q = self.quotes()
        self.assertIsNone(q["best_counter_product"])
        for grade, row in q["counteroffers"].items():
            self.assertEqual(row["outcome"], "decline")
            self.assertIn("better_alternative", row["blockers"])
            self.reset()
            rates = {r["product"]: D(r["rate_usd"]) for r in read(self.folder, "stumpage")}
            rates[grade] = D(row["rate_cents"]) / 100
            self.write("stumpage", [f"Winter,Creek,{g},green_short_ton,{r},89953.98" for g, r in rates.items()])
            pool = list(stumpage_plans(self.folder, 35000000, 80, 2000000))
            self.assertLess(max(p[3] for p in pool if p[0]), q["alternative"]["weighted_net_cent_bp"])

    def test_counter_extension_rounds_the_new_rate_and_handles_zero_volume(self):
        Quotes.one(self, low="0.5", high="1.5")
        self.write("tracts", ["Winter,Creek,1.01,1"])
        self.write("Creek/volumes", [f"Creek,{case},50,x,{grade},ton,{q}" for case, qty in [("Low", ".5"), ("High", "1.5")]
                                     for grade, q in [("Sawlog", str(D(qty))), ("Pulp", "0")]])
        self.write("Creek/rates", ["Creek,Ridge,Sawlog,ton,1,0,0", "Creek,Ridge,Pulp,ton,0,0,0"])
        self.write("mill_limits", ["Winter,Ridge,Sawlog,ton,100", "Winter,Ridge,Pulp,ton,0"])
        self.write("stumpage", ["Winter,Creek,Sawlog,ton,0.03,0", "Winter,Creek,Pulp,ton,1,0"])
        q = self.quotes(loss="0")
        self.assertEqual(q["buyer_limit_cents"], 50)
        row = q["counteroffers"]["Sawlog"]
        self.assertEqual(row["rate_cents"], 101)
        self.assertEqual(row["seller"]["by_case_cents"], {"Low": 50, "High": 152})
        self.assertEqual(row["previous_change_cent_bp"], -10000)
        self.assertIn("loss_limit", row["blockers"])
        self.assertEqual(q["counteroffers"]["Pulp"]["outcome"], "no_volume")
        self.assertIn("zero volume", self.cli("--stumpage", "--quotes", loss="0"))

    def test_export_identifies_the_covered_counter_and_leaves_rejected_terms_blank(self):
        def export(*args, **kwargs):
            rows = list(csv.DictReader(StringIO(self.cli("--stumpage", "--quotes-csv", *args, **kwargs))))
            self.assertEqual(len(rows), 1)
            self.assertNotIn(None, rows[0])
            self.assertNotIn(None, rows[0].values())
            return rows[0]

        result = export("--cover-closures", loss="0")
        self.assertEqual(result["counter_status"], "competitive")
        self.assertEqual(result["outcome"], "gap")
        self.assertEqual((result["counter_product"], result["unit"]), ("Pulpwood", "green_short_ton"))
        self.assertEqual((result["counter_rate_usd"], result["counter_minimum_usd"]), ("9.89", "81522.00"))
        self.assertEqual(result["counter_seller_mean_usd"], "104006.750000")
        self.assertEqual(result["counter_buyer_gain_usd"], "9018.500000")
        self.assertEqual(result["counter_worst_usd"], "0.00")
        self.assertEqual(export()["counter_status"], "none_competitive")
        self.assertEqual(export()["counter_product"], "")
        self.assertEqual(export("--cover-closures")["counter_status"], "not_tested")
        self.assertNotIn("counteroffers", self.quotes("--cover-closures"))
        self.assertNotIn("counteroffers", self.quotes(days=0))


class Sorting(Files):
    def verify(self, cover=False, cash="350000", days=80, loss="20000"):
        flags = ["--cover-closures"] if cover else []
        report = json.loads(self.cli("--split-products", "--json", *flags, cash=cash, days=days, loss=loss))
        args = self.folder, cents(cash), days, cents(loss)
        raw = enumerate_plans(*args, split=True)
        whole = enumerate_plans(*args)
        choices = covered_plans(raw) if cover else raw
        base = covered_plans(whole) if cover else whole
        plan = report["best"]
        self.assertEqual(max(v[0] for v in base.values()), report["best_whole"]["weighted_net_cent_bp"])
        self.assertGreaterEqual(report["gain_over_whole_cent_bp"], 0)
        for name in ("best", "best_single", "best_cash"):
            p = report[name]
            key = split_key(p)
            eligible = {k: v for k, v in choices.items() if (name != "best_cash" or k[1] == "Cash")
                        and (name != "best_single" or len({t for (t, _), _ in k[0]}) <= 1)}
            self.assertEqual(max(v[0] for v in eligible.values()), eligible[key][0])
            self.assertEqual(eligible[key][0], p["weighted_net_cent_bp"])
            self.assertEqual(eligible[key][1], {k: v["net_cents"] for k, v in p["by_case"].items()})
        if cover:
            route, line = split_key(plan)
            self.assertEqual(set(dict(route).values()), set(plan["fallbacks"]))
            for closed, backup in plan["fallbacks"].items():
                possible = {k: v for k, v in raw.items() if k[1] == line and dict(k[0]).keys() == dict(route).keys()
                            and closed not in dict(k[0]).values()}
                self.assertEqual(possible[split_key(backup)][0], max(v[0] for v in possible.values()))
                self.assertEqual(backup["weighted_net_cent_bp"], possible[split_key(backup)][0])
        return report

    def test_contract_level_rounding_pooled_dates_and_measured_improvement(self):
        report = self.verify()
        self.assertEqual(report["assignments"], 343)
        self.assertEqual(report["gain_over_whole_cent_bp"], 35567912500)
        p = report["best"]
        self.assertEqual((p["purchase_cents"], p["crew_days"], p["facility"]), (18900000, 77, "Short"))
        self.assertEqual(p["outlets"]["Hill"], {"Sawlog": "Fork", "Pulpwood": "Fiber"})
        self.assertEqual(p["outlets"]["Creek"], {"Sawlog": "Ridge", "Pulpwood": "Fiber"})
        self.assertEqual(p["by_case"]["High"]["events"][0]["principal_paid_cents"], 7530000)
        for case, row in p["by_case"].items():
            flows = [f for tract in report["selected_flows"].values() for f in tract[case].values()]
            self.assertEqual(sum(f["upfront_cents"] for f in flows), row["operating_cents"])
            self.assertEqual(sum(sum(f["receipts_cents"].values()) for f in flows),
                             sum(event["receipt_cents"] for event in row["events"]))
        self.edit("Creek/rates", "62,13,7", "62.17,13.39,7.14")
        self.edit("Creek/volumes", ",3700", ",3700.123")
        self.edit("Hill/volumes", ",3600", ",3600.507")
        self.verify()

    def test_shared_capacity_crew_and_specialty_day_affect_the_same_purchase(self):
        self.edit("specialty", ",3750,", ",3749.999,")
        p = self.verify()["best"]
        self.assertEqual(sum(r["Pulpwood"] == "Fiber" for r in p["outlets"].values()), 1)
        self.reset()
        self.edit("specialty", ",1,15", ",1,31")
        self.assertEqual(self.verify(days=76)["best"]["facility"], "Bridge")
        self.edit("specialty", ",1,31", ",1,30")
        self.assertEqual(self.verify(days=76)["best"]["facility"], "Short")
        self.assertFalse(self.verify(days=0)["best"]["outlets"])

    def test_closures_remove_the_actual_mill_from_all_products(self):
        report = self.verify(True)
        self.assertEqual(report["gain_over_whole_cent_bp"], 24600250000)
        plan = report["best"]
        self.assertEqual(plan["covered_worst_net_cents"], -449800)
        self.assertEqual(plan["fallbacks"]["Fiber"]["outlets"]["Creek"], {"Pulpwood": "Ridge", "Sawlog": "Ridge"})
        self.assertEqual(plan["fallbacks"]["Ridge"]["outlets"]["Creek"]["Sawlog"], "Fork")
        self.expand()
        self.verify(True)
        self.reset()
        result = json.loads(self.cli("--split-products", "--cover-closures", "--reserve-quota", "150", "--json"))
        alternatives = covered_plans(enumerate_plans(self.folder, 35000000, 80, 2000000, reservation=15000, split=True))
        self.assertEqual(result["at_fee"]["weighted_net_cent_bp"], max(v[0] for v in alternatives.values()))
        self.assertEqual(result["decision"], "reserve")
        self.assertEqual(len(result["at_fee"]["outlets"]), 2)

    def test_independently_reprice_all_individual_limits_and_first_refusals(self):
        for cover in (False, True):
            flags = ["--cover-closures"] if cover else []
            quotes = json.loads(self.cli("--split-products", "--quotes", "--json", *flags))["quotes"]
            for name, quote in quotes.items():
                cap = quote["ceiling_cents"]
                for value in ([0] if cap is None else [cap, cap + 1]):
                    raw = enumerate_plans(self.folder, 35000000, 80, 2000000, (name, value), split=True)
                    plans = covered_plans(raw) if cover else raw
                    with_tract, without = [], []
                    for (pairs, _), (score, _) in plans.items():
                        (with_tract if name in {t for (t, _), _ in pairs} else without).append(score)
                    self.assertEqual(quote["best_without"]["weighted_net_cent_bp"], max(without))
                    self.assertEqual(bool(with_tract) and max(with_tract) >= max(without), value == cap)
        self.assertIn("Pulpwood -> Fiber", self.cli("--split-products", "--quotes-csv"))

    def test_no_specialty_required_and_only_one_setup_per_mill_and_tract(self):
        self.write("specialty", [])
        self.edit("Hill/rates", "30,12,7", "54,12,7")
        p = self.verify(days=38)["best"]
        self.assertEqual(p["outlets"]["Hill"], {"Pulpwood": "Fork", "Sawlog": "Ridge"})
        self.assertNotIn("Fiber", str(p["outlets"]))
        self.edit("Creek/bids", ",4500,", ",40000,")
        self.verify()
        self.reset()
        self.edit("specialty", ",1200,", ",90000,")
        self.assertEqual(self.verify()["gain_over_whole_cent_bp"], 0)

    def test_bad_specialty_data_cannot_leak_into_ordinary_reports_or_return_partial_quotes(self):
        plain = self.cli("--json")
        before = self.cli("--split-products", "--json")
        for path in self.folder.rglob("*.csv"):
            header, *records = path.read_text().splitlines()
            path.write_text("\n".join([header, *reversed(records)]) + "\n")
        self.assertEqual(before, self.cli("--split-products", "--json"))
        for old, new in [("Winter", "Other"), ("Fiber", "Ridge"), ("Creek", "Hill"), ("Creek", "Missing"),
                         ("Pulpwood", "Pine"), ("green_short_ton", "ton"), ("3750,42,12,6", "3751,42,12,6"),
                         (",1,15", ",1,-1"), (",1,15", ",100,15"), ("42,12", "42.001,12")]:
            self.reset()
            self.edit("specialty", old, new)
            self.cli("--split-products", "--quotes-csv", status=2)
            self.assertEqual(plain, self.cli("--json"))

    def test_expansion_limit_applies_before_creating_product_combinations(self):
        for k in range(8):
            grade = "Other" + str(k)
            for sheet in ("Creek/rates", "Creek/volumes", "mill_limits"):
                path = self.folder / (sheet + ".csv")
                copies = [r.replace("Sawlog", grade) for r in path.read_text().splitlines() if ",Sawlog," in r]
                with path.open("a") as stream:
                    stream.write("\n".join(copies) + "\n")
        self.assertIn("no optimum established", self.cli("--split-products", "--json", status=2))


class SortingFee(Files):
    def fee(self, value, cover=False, **kwargs):
        flags = ["--cover-closures"] if cover else []
        return json.loads(self.cli("--split-products", "--sorting-fee", str(D(value)/100), "--json", *flags, **kwargs))

    def test_exact_fee_limit_loan_switch_and_covered_purchase_switch(self):
        for cover, limit in [(False, 3470000), (True, 1999749)]:
            base = enumerate_plans(self.folder, 35000000, 80, 2000000)
            benchmark = max(v[0] for v in (covered_plans(base) if cover else base).values())
            for price in (1000000, limit, limit + 1):
                r = self.fee(price, cover)
                self.assertEqual((r["ceiling_cents"], r["tested_fee_cents"]), (limit, limit + 1))
                raw = enumerate_plans(self.folder, 35000000, 80, 2000000, split=True, sorting_fee=price)
                eligible = covered_plans(raw) if cover else raw
                best = max(v[0] for v in eligible.values())
                self.assertEqual(r["decision"], "reserve" if best > benchmark else "decline")
                self.assertEqual(r["decision"] == "reserve", price <= limit)
                self.assertEqual(r["offered_gain_cent_bp"], best - benchmark)
                self.assertEqual(eligible[split_key(r["at_fee"])][0], best)
                if price == 1000000 and cover:
                    self.assertEqual(list(r["at_fee"]["outlets"]), ["Creek"])
            if cover:
                self.assertEqual(list(r["at_ceiling"]["outlets"]), ["Hill"])
                self.assertEqual(r["offered_gain_cent_bp"], 0)
            else:
                self.assertEqual(r["at_ceiling"]["facility"], "Short")
                self.assertEqual(r["at_fee"]["facility"], "Bridge")
                self.assertEqual(r["next_plan"]["blocker"], "opening_shortfall")

    def test_every_fee_cent_across_small_credit_and_risk_cases(self):
        self.write("tracts", ["Winter,Creek,0.06,1"])
        self.write("mill_limits", [f"Winter,{m},{g},ton,5" for m in "AB" for g in "XY"])
        self.write("Creek/bids", ["Creek,A,delivered,,0.01,4", "Creek,B,delivered,,0.02,5"])
        self.write("Creek/payments", ["Creek,A,20,100", "Creek,B,30,100"])
        self.write("Creek/volumes", [f"Creek,{case},{pct},x,{g},ton,{q}"
                                    for case, pct, qty in [("Light", 35, [1, 2]), ("Heavy", 65, [4, 3])]
                                    for g, q in zip("XY", qty)])
        self.write("Creek/rates", [f"Creek,{m},{g},ton,0.0{rate},0.01,0"
                                  for m, rates in [("A", [8, 1]), ("B", [2, 7])] for g, rate in zip("XY", rates)])
        self.write("specialty", ["Winter,Creek,C,Y,ton,3,0.09,0.01,0,0.02,0,10"])
        for cover in [True, False]:
            for cash, loss, due in [(2, 0, 30), (8, 3, 20), (10, 1, 30), (18, 12, 35)]:
                self.write("credit", [f"Winter,Line,0.20,30,0.02,{due}"])

                def best(price):
                    plans = enumerate_plans(self.folder, cash, 1, loss, split=price is not None, sorting_fee=price or 0)
                    return max((v[0] for v in (covered_plans(plans) if cover else plans).values()), default=-1)

                benchmark = best(None)
                passing = [p for p in range(cash + 2) if best(p) > benchmark]
                self.assertEqual(passing, list(range(len(passing))))
                result = self.fee(len(passing), cover, cash=str(D(cash)/100), days=1, loss=str(D(loss)/100))
                self.assertEqual(result["ceiling_cents"], max(passing, default=None))
                self.assertEqual(result["decision"], "decline")

    def test_route_sheet_rebuilds_every_case_and_closure_after_reserve_or_decline(self):
        for args in [(), ("--split-products",), ("--split-products", "--sorting-fee", "10000"),
                     ("--split-products", "--sorting-fee", "30000"),
                     ("--split-products", "--reserve-quota", "150")]:
            flags = (*args, "--cover-closures")
            report = json.loads(self.cli(*flags, "--json"))
            decision = report.get("decision", "")
            plan = report["best"] if not decision else report["at_fee" if decision == "reserve" else "current"]
            rows = list(csv.DictReader(StringIO(self.cli(*flags, "--routes-csv"))))
            self.assertEqual({r["decision"] for r in rows}, {decision})
            self.assertEqual({r["closed_mill"] for r in rows}, {"", *plan["fallbacks"]})
            self.assertEqual({r["required_cover"] for r in rows}, {"any_one_mill"})
            for closed, state in [("", plan), *plan["fallbacks"].items()]:
                for case, ledger in state["by_case"].items():
                    group = [r for r in rows if (r["closed_mill"], r["case"]) == (closed, case)]
                    expected = {(name, row["product"]): D(row["quantity"]) for name in state["outlets"]
                                for row in read(self.folder/name, "volumes") if row["case"] == case}
                    self.assertEqual(len(group), len(expected))
                    self.assertEqual({(r["tract"], r["product"]): D(r["quantity"]) for r in group}, expected)
                    self.assertNotIn(closed, {r["mill"] for r in group})
                    for r in group:
                        outlet = state["outlets"][r["tract"]]
                        self.assertEqual(r["mill"], outlet[r["product"]] if isinstance(outlet, dict) else outlet)
                    for column, key in [("net", "net"), ("bank_fee", "fee"), ("gross", "gross"),
                                        ("commission", "commission"), ("purchase", "purchase"),
                                        ("interest", "interest"), ("draw", "draw"), ("package_fee", "reservation")]:
                        self.assertEqual(sum(cents(r[column + "_usd"]) for r in group), ledger.get(key + "_cents", 0))
                    self.assertEqual(sum(int(r["crew_days"]) for r in group), state["crew_days"])
                    payments = Counter()
                    for r in group:
                        if r["contract_receipts_day_usd"]:
                            for entry in r["contract_receipts_day_usd"].split(" | "):
                                day, usd = entry.split("=")
                                payments[int(day)] += cents(usd)
                    self.assertEqual(dict(payments), {r["day"]: r["receipt_cents"] for r in ledger["events"]})

    def test_no_gain_even_for_free_fee_conflicts_and_input_order(self):
        args = ("--split-products", "--sorting-fee", "10000", "--routes-csv")
        raw = self.cli(*args)
        for path in self.folder.rglob("*.csv"):
            header, *records = path.read_text().splitlines()
            path.write_text("\n".join([header, *reversed(records)]) + "\n")
        self.assertEqual(raw, self.cli(*args))
        self.assertEqual(len(self.cli(*args, days=0).splitlines()), 1)
        self.write("specialty", [])
        r = self.fee(0)
        self.assertIsNone(r["ceiling_cents"])
        self.assertEqual(r["decision"], "decline")
        self.cli("--sorting-fee", "0", status=2)
        self.cli("--split-products", "--sorting-fee", "0", "--quotes", status=2)
        self.cli("--split-products", "--sorting-fee", "1", "--reserve-quota", "1", status=2)
        self.cli("--split-products", "--sorting-fee", "-1", status=2)
        self.cli("--routes-csv", "--quotes", status=2)


class Quota(Files):
    def value(self, fee, cover=True, **kwargs):
        extra = ["--cover-closures"] if cover else []
        return json.loads(self.cli("--reserve-quota", str(D(fee)/100), "--json", *extra, **kwargs))

    def test_same_package_priced_with_and_without_contingencies(self):
        for cover, cap in [(True, 17838), (False, 898160)]:
            def ledger(price=None):
                plans = enumerate_plans(self.folder, 35000000, 80, 2000000, reservation=price)
                return covered_plans(plans) if cover else plans

            baseline = max(v[0] for v in ledger().values())
            for fee in [0, 15000, cap, cap + 1]:
                r = self.value(fee, cover)
                options = ledger(fee)
                actual = r["at_fee"]
                key = tuple(sorted(actual["outlets"].items())), actual["facility"]
                optimal = max(v[0] for v in options.values())
                self.assertEqual(options[key][0], optimal)
                self.assertEqual(actual["weighted_net_cent_bp"], optimal)
                self.assertEqual(r["current"]["weighted_net_cent_bp"], baseline)
                self.assertEqual(r["offered_gain_cent_bp"], optimal - baseline)
                self.assertEqual(r["decision"], "reserve" if optimal > baseline else "decline")
                self.assertEqual(r["decision"] == "reserve", fee <= cap)
                self.assertEqual((r["ceiling_cents"], r["tested_fee_cents"]), (cap, cap + 1))
                for plan in [actual, *actual.get("fallbacks", {}).values()]:
                    key = tuple(sorted(plan["outlets"].items())), plan["facility"]
                    for case, row in plan["by_case"].items():
                        self.assertEqual(row["net_cents"], options[key][1][case])
                        self.assertEqual(row["reservation_cents"] if fee else 0, fee)
                        self.assertEqual(row["events"][-1]["cash_cents"], row["net_cents"] + 35000000)
            self.assertEqual(r["next_plan"]["blocker"], "no_backup" if cover else "no_gain")

    def test_paid_once_in_every_state_and_capacity_is_never_summed_across_states(self):
        r = self.value(15000)
        self.assertEqual(r["offered_gain_cent_bp"], 51026420000)
        p = r["at_fee"]
        self.assertEqual((p["facility"], p["purchase_cents"]), ("Bridge", 18900000))
        low = p["fallbacks"]["Ridge"]["by_case"]["Low"]
        self.assertEqual((low["fee_cents"], low["reservation_cents"]), (120000, 15000))
        self.assertEqual((low["draw_cents"], low["interest_cents"], low["net_cents"]), (1125000, 5548, -1997148))
        self.assertEqual(p["covered_peak_draw_cents"], 11000000)
        self.assertEqual(r["next_plan"]["uncovered"], {"Ridge": {"loss_limit": 1}})
        for row in r["capacity_at_fee"]:
            self.assertEqual(row["needed_thousandths"], row["offered_thousandths"])
        self.edit("extra_capacity", ",1800", ",1800.001")
        self.assertEqual(self.value(15000)["capacity_at_fee"][1]["needed_thousandths"], 1800000)
        normal = self.value(15000, False)["capacity_at_fee"]
        self.assertFalse(any(row["needed_thousandths"] for row in normal if row["bid"] == "Fork"))
        self.assertIn("Decline the package", self.cli("--reserve-quota", "178.39", "--cover-closures"))

    def miniature(self):
        self.write("tracts", ["Winter,Hill,0.08,1"])
        self.write("credit", ["Winter,Line,0.30,39,0.02,40"])
        self.write("Hill/bids", [f"Hill,{m},delivered,,0,0" for m in "AB"])
        self.write("Hill/rates", ["Hill,A,Sawlog,ton,0.25,0.05,0", "Hill,B,Sawlog,ton,0.14,0.05,0"])
        self.write("Hill/payments", ["Hill,A,30,100", "Hill,B,35,100"])
        self.write("Hill/volumes", ["Hill,Low,25,x,Sawlog,ton,1", "Hill,High,75,x,Sawlog,ton,2"])
        self.write("mill_limits", ["Winter,A,Sawlog,ton,1", "Winter,B,Sawlog,ton,2"])
        self.write("extra_capacity", ["Winter,A,Sawlog,ton,1"])

    def test_enumerate_all_fees_when_loan_and_reservation_must_both_fit_cash(self):
        self.miniature()
        for cover in (False, True):
            for cash in (2, 8, 19):
                def best(fee):
                    plans = enumerate_plans(self.folder, cash, 1, 6, reservation=fee)
                    if cover:
                        plans = covered_plans(plans)
                    return max((v[0] for v in plans.values()), default=None)

                base = best(None)
                improving = [fee for fee in range(cash + 2) if (best(fee) or 0) > base]
                self.assertEqual(improving, list(range(len(improving))))
                cap = max(improving, default=None)
                for fee in (0, len(improving), cash + 1):
                    r = self.value(fee, cover, cash=str(D(cash)/100), days=1, loss="0.06")
                    self.assertEqual(r["ceiling_cents"], cap)
                    self.assertEqual(r["decision"] == "reserve", fee in improving)
                    self.assertEqual(r["at_fee"] is None, best(fee) is None)
                    if fee > cash:
                        self.assertEqual(r["decision"], "decline")
                if cash == 2:
                    self.assertEqual(cap, 0)
                if cash == 8 and cover:
                    self.assertIsNotNone(cap)
                    self.assertLessEqual(cap, 6)

    def test_identical_payoffs_decline_and_zero_only_improvement(self):
        self.miniature()
        self.edit("Hill/rates", ",0.25,", ",0.14,")
        tied = self.value(0, False)
        self.assertEqual(tied["decision"], "decline")
        self.assertIsNone(tied["ceiling_cents"])
        self.assertEqual(tied["tested_fee_cents"], 0)
        self.edit("Hill/rates", "A,Sawlog,ton,0.14", "A,Sawlog,ton,0.15")
        self.write("Hill/volumes", ["Hill,Only,100,x,Sawlog,ton,1"])
        self.edit("mill_limits", "A,Sawlog,ton,1", "A,Sawlog,ton,0")
        self.assertEqual(self.value(0, False)["ceiling_cents"], 0)
        self.assertEqual(self.value(1, False)["decision"], "decline")
        idle = self.value(0, days=0)
        self.assertIsNone(idle["at_fee"])
        self.assertIsNone(idle["ceiling_cents"])
        self.assertEqual(idle["decision"], "decline")

    def test_requires_valid_named_capacity_terms_and_fixed_asks(self):
        raw = self.cli("--reserve-quota", "150", "--cover-closures", "--json")
        for path in self.folder.rglob("*.csv"):
            header, *records = path.read_text().splitlines()
            path.write_text("\n".join([header, *reversed(records)]) + "\n")
        self.assertEqual(self.cli("--reserve-quota", "150", "--cover-closures", "--json"), raw)
        row = "Winter,Ridge,Sawlog,green_short_ton,9"
        for bad in [[], [row, row], [row.replace("Winter", "Other")], [row.replace("Ridge", "Other")],
                    [row.replace("Sawlog", "Other")], [row.replace("green", "dry")],
                    [row + ".0001"], [row.replace("9", "0")], [row.replace("9", "-1")]]:
            self.write("extra_capacity", bad)
            self.cli("--reserve-quota", "150", "--json", status=2)
        self.cli("--json")
        for flag in ["--quotes", "--quotes-csv"]:
            self.assertIn("fixed asks", self.cli("--reserve-quota", "0", flag, status=2))


if __name__ == "__main__":
    unittest.main()
