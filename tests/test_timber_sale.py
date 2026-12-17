"""Black-box acceptance checks on private copies of the editable sheets."""

import csv
from decimal import Decimal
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


class Financing(SaleFixture):
    def credit(self, cash="125000", status=0):
        return json.loads(self.run_cli("--cash", cash, "--finance", "--target", "100000", "--json",
                                       status=status))

    def test_credit_reverses_cash_choice_without_creating_income(self):
        report = self.credit()
        self.assertEqual(report["cash_bids"], ["Oak"])
        self.assertEqual(report["best_plans"], [dict(bid="Ridge", facility="Bridge")])
        self.assertEqual(report["gain_over_cash_cent_bp"], 1291039 * 10000)
        bridge = report["plans"]["Ridge"]["Bridge"]
        self.assertEqual(bridge["worst_net_cents"], 7657400)
        self.assertEqual(bridge["below_target_bp"], 2500)
        high = bridge["by_case"]["High"]
        self.assertEqual(high["draw_cents"], 1550000)
        self.assertEqual([x["principal_cents"] for x in high["events"]], [835188, 0])
        self.assertEqual([x["accrued_cents"] for x in high["events"]], [15288, 12356])
        self.assertEqual(high["net_cents"], 15126356)
        # Independently compute debt service and reconcile each case to the original product proceeds.
        original = self.compare()
        for bid, alternatives in report["plans"].items():
            for facility, plan in alternatives.items():
                terms = report["facilities"][facility]
                for key, case in plan["by_case"].items():
                    if case["status"] != "funded":
                        continue
                    events = case["events"]
                    base = original["bids"][bid]["by_case"][key]
                    draw = case["draw_cents"]
                    self.assertEqual(sum(e["principal_paid_cents"] for e in events), draw)
                    self.assertEqual(sum(e["receipt_cents"] for e in events),
                                     base["gross_cents"] - base["commission_cents"])
                    self.assertEqual(case["net_cents"], base["net_cents"] - terms["fee_cents"]
                                     - sum(e["interest_paid_cents"] for e in events))
                    balance, last = draw, 0
                    for event in events:
                        days = event["day"] - last
                        interest = round(Decimal(balance * days * terms["annual_bp"]) / 3650000)
                        self.assertEqual(event["accrued_cents"], interest)
                        balance -= event["principal_paid_cents"]
                        self.assertEqual(balance, event["principal_cents"])
                        last = event["day"]
        human = self.run_cli("--cash", "125000", "--finance")
        self.assertIn("-$26,926.00", human)
        self.assertIn("$12,910.39", human)

    def test_due_date_is_inclusive_later_receipts_cannot_rescue(self):
        plans = self.credit()["plans"]["Ridge"]
        self.assertEqual(plans["Lean"]["by_case"]["High"]["cash_gap_cents"], 100)
        self.assertEqual(plans["Quick"]["by_case"]["High"]["maturity_gap_cents"], 1511687)
        self.assertIsNone(plans["Quick"]["weighted_net_cent_bp"])
        self.edit("credit", "500,90", "500,74")
        high = self.credit()["plans"]["Ridge"]["Bridge"]["by_case"]["High"]
        self.assertEqual(high["status"], "maturity_shortfall")
        self.assertEqual([e["day"] for e in high["events"]], [30, 74])
        self.edit("credit", "500,74", "500,75")
        self.assertTrue(self.credit()["plans"]["Ridge"]["Bridge"]["feasible"])

    def test_maximum_fee_and_cash_counteroffer_replay(self):
        data = self.credit()
        for name, old, threshold in [("Bridge", "12,500,90", 500000), ("Harvest", "9,1600,120", 1336801)]:
            self.assertEqual(data["plans"]["Ridge"][name]["max_fee_to_match_cash_cents"], threshold)
            for extra in [0, 1]:
                self.reset()
                rate, _, maturity = old.split(",")
                self.edit("credit", old, f"{rate},{Decimal(threshold + extra)/100},{maturity}")
                plan = self.credit()["plans"]["Ridge"][name]
                passes = plan["feasible"] and plan["weighted_net_cent_bp"] >= data["cash_net_cent_bp"]
                self.assertEqual(passes, extra == 0)
        self.assertEqual(data["first_winning_cash_lump_cents"], {"Oak": 12358989})
        for price in ["123589.88", "123589.89"]:
            self.reset()
            self.edit("bids", "110000", price)
            wins = self.credit()["best_plans"] == [dict(bid="Oak", facility="Cash")]
            self.assertEqual(wins, price == "123589.89")

    def test_no_credit_parity_and_missing_baseline(self):
        no_cash = self.credit("0", status=1)
        self.assertFalse(no_cash["best_plans"])
        self.assertIsNone(no_cash["gain_over_cash_cent_bp"])
        self.edit("credit", "130000,9,1600,120", "150000,9,0,120")
        report = self.credit("0")
        self.assertTrue(report["best_plans"])
        self.assertIsNone(report["cash_net_cent_bp"])
        self.assertIsNone(report["gain_over_cash_cent_bp"])
        (self.folder / "credit.csv").write_text("sale,facility,limit_usd,annual_pct,fee_usd,maturity_day\n")
        for cash in ["125000", "140000"]:
            report = self.credit(cash)
            self.assertEqual(report["cash_bids"], self.compare(cash)["best_funded_bids"])
            self.assertEqual(report["gain_over_cash_cent_bp"], 0)

    def test_first_payment_before_opening_is_never_assumed(self):
        self.edit("payments", "Ridge,30,2.50", "Ridge,0,2.50")
        high = self.credit()["plans"]["Ridge"]
        self.assertEqual(high["Cash"]["by_case"]["High"]["cash_gap_cents"], 1500000)
        first = high["Bridge"]["by_case"]["High"]["events"][0]
        self.assertEqual(first["principal_paid_cents"], 730100)
        self.assertEqual(first["accrued_cents"], 0)

    def test_partial_interest_and_rounding_conserve_cents(self):
        self.edit("payments", "Ridge,30,2.50", "Ridge,30,0.01")
        self.edit("payments", "Ridge,75,97.50", "Ridge,75,99.99")
        report = self.credit()
        events = report["plans"]["Ridge"]["Bridge"]["by_case"]["High"]["events"]
        self.assertEqual(events[0]["receipt_cents"], 2920)
        self.assertEqual(events[0]["unpaid_interest_cents"], 12368)
        self.assertEqual(events[0]["principal_cents"], 1550000)
        self.assertEqual(events[1]["interest_paid_cents"], 12368 + 22932)
        self.assertEqual(sum(e["receipt_cents"] for e in events), 29204000)
        self.reverse("volumes", "rates", "bids", "credit", "payments")
        self.assertEqual(self.credit(), report)

    def test_bad_terms_or_modes_do_not_produce_a_ranking(self):
        for sheet, old, new in [
            ("payments", "Pine40", "Different"), ("payments", "Oak", "Oak2"),
            ("payments", "Ridge,30", "Ridge,75"), ("payments", "Creek,45", "Creek,1.1"),
            ("payments", "2.50", "2.51"), ("payments", "97.50", "0"),
            ("payments", "Pine40,Oak,0,100\n", ""), ("credit", "Pine40", "Other"),
            ("credit", "Bridge", "Cash"), ("credit", "Bridge", "Quick"),
            ("credit", "20000", "0"), ("credit", "12,500", "12,-1"),
            ("credit", "12,500", "1e2,500"), ("credit", "500,90", "500,-1"),
        ]:
            self.reset()
            self.edit(sheet, old, new)
            with self.subTest(sheet=sheet, old=old):
                self.run_cli("--cash", "125000", "--finance", status=2)
        self.reset()
        for args in [("--cash", "1", "--cruise-fee", "1"), ("--dispatch",), ("--audit", "Ridge")]:
            self.run_cli("--finance", *args, status=2)



class Purchase(SaleFixture):
    def buy(self, ask="110000", cash="125000", minimum="10000", loss="25000", status=0):
        return json.loads(self.run_cli("--cash", cash, "--buy", "Ridge", "--ask", ask,
                                       "--min-profit", minimum, "--max-loss", loss, "--json", status=status))

    def test_price_ceiling_and_ask(self):
        report = self.buy()
        self.assertEqual(report["highest_ceiling_cents"], 9945799)
        self.assertEqual(report["highest_ceiling_facilities"], ["Harvest"])
        self.assertEqual(report["qualifying_at_ask"], [])
        line = report["options"]["Harvest"]
        self.assertEqual(line["headroom_cents"], -1054201)
        self.assertEqual(line["at_ask"]["mean_net_cents"], 363620)
        self.assertEqual(line["at_ask"]["worst_net_cents"], -3573783)
        self.assertEqual(line["at_ask"]["reasons"], ["expected_profit", "loss_limit"])
        self.assertEqual(line["at_ceiling"]["worst_net_cents"], -2500000)
        self.assertEqual(line["first_failure"]["reasons"], ["loss_limit"])
        self.assertEqual(report["options"]["Bridge"]["first_failure"]["reasons"], ["opening_shortfall"])
        self.assertEqual(report["options"]["Quick"]["first_failure"]["reasons"], ["maturity_shortfall"])
        for trial in ("at_ask", "at_ceiling", "first_failure"):
            result = line[trial]
            for case in result["by_case"].values():
                self.assertEqual(case["net_cents"], case["gross_cents"] - case["commission_cents"]
                                 - case["operating_cents"] - result["price_cents"]
                                 - case["fee_cents"] - case["interest_cents"])
        human = self.run_cli("--cash", "125000", "--buy", "Ridge", "--ask", "110000",
                             "--min-profit", "10000", "--max-loss", "25000")
        self.assertIn("$10,542.01", human)
        self.assertIn("At $99,458.00  loss exceeds limit", human)

    def test_replay_price_and_next_penny_for_every_passing_line(self):
        tested = 0
        for loss, highest in [("25000", 9945799), ("40000", 10375225)]:
            report = self.buy(loss=loss)
            self.assertEqual(report["highest_ceiling_cents"], highest)
            for facility, entry in report["options"].items():
                cap = entry["ceiling_cents"]
                if cap is None:
                    self.assertEqual(entry["first_failure"]["price_cents"], 0)
                    continue
                for extra in (0, 1):
                    check = self.buy(str(Decimal(cap + extra) / 100), loss=loss)
                    self.assertEqual(facility in check["qualifying_at_ask"], not extra)
                    self.assertEqual(check["options"][facility]["at_ask"],
                                     entry["first_failure" if extra else "at_ceiling"])
                tested += 1
        self.assertEqual(tested, 4)

    def test_zero_is_a_price_but_infeasible_has_no_price(self):
        (self.folder / "credit.csv").write_text("sale,facility,limit_usd,annual_pct,fee_usd,maturity_day\n")
        at_zero = self.buy("0", "140000")
        self.assertEqual(at_zero["highest_ceiling_cents"], 0)
        self.assertEqual(at_zero["qualifying_at_ask"], ["Cash"])
        for cash, minimum in [("139999.99", "0"), ("150000", "120000")]:
            failed = self.buy("0", cash, minimum, status=1)
            self.assertIsNone(failed["highest_ceiling_cents"])
            self.assertFalse(failed["highest_ceiling_facilities"])
            self.assertIsNone(failed["options"]["Cash"]["at_ceiling"])

    def test_ties_and_unrounded_hurdle(self):
        with (self.folder / "credit.csv").open("a") as stream:
            stream.write("Pine40,Second,130000,9,1600,120\n")
        self.assertEqual(self.buy()["highest_ceiling_facilities"], ["Harvest", "Second"])
        # Seven extra cents in the low case add 1.75 cents to expected net.
        # A floor set to the displayed mean must fail by a quarter of a cent.
        self.edit("volumes", "1400", "1400.002")
        cash = self.buy("0", "250000", "0")["options"]["Cash"]["at_ask"]
        score = cash["weighted_net_cent_bp"]
        self.assertEqual(score, 11697950 * 10000 + 17500)
        ceiling = cash["mean_net_cents"]
        self.assertEqual(ceiling, 11697952)
        report = self.buy("0", "250000", str(Decimal(ceiling) / 100), status=1)
        self.assertEqual(report["options"]["Cash"]["first_failure"]["reasons"], ["expected_profit"])

    def test_twelve_markets_by_enumerating_every_price(self):
        # An independent integer-cent ledger with two installments, three
        # volumes and five funding options. Exhaust the entire affordable range.
        (self.folder / "bids.csv").write_text("sale,bid,form,lump_usd,fixed_cost_usd,commission_pct\n"
                                              "T,Ridge,delivered,,0.15,2.50\n")
        (self.folder / "rates.csv").write_text("sale,bid,product,unit,price_usd,logging_usd,haul_usd\n"
                                               "T,Ridge,Logs,CCF,1.25,0.33,0.12\n")
        (self.folder / "volumes.csv").write_text("sale,case,probability_pct,signal,product,unit,quantity\n"
                                                 "T,A,25,X,Logs,CCF,1\nT,B,50,X,Logs,CCF,2\nT,C,25,X,Logs,CCF,4\n")
        (self.folder / "payments.csv").write_text("sale,bid,day,share_pct\nT,Ridge,30,20\nT,Ridge,90,80\n")
        (self.folder / "credit.csv").write_text("sale,facility,limit_usd,annual_pct,fee_usd,maturity_day\n"
                                                "T,Quick,5,6.50,0.01,30\nT,Lean,1.25,5,0.01,90\n"
                                                "T,Bridge,2,12,0.05,90\nT,Harvest,4,9,0.16,120\n")
        policies = {"Cash": (0, 0, 0, 0), "Quick": (500, 650, 1, 30), "Lean": (125, 500, 1, 90),
                    "Bridge": (200, 1200, 5, 90), "Harvest": (400, 900, 16, 120)}

        def profit(capital, price, policy, quantity):
            limit, bp, fee, last = policy
            gross = 125 * quantity
            proceeds = gross - round(Decimal(gross) / 40)
            cost = 15 + 45 * quantity + price + fee
            draw = max(0, cost - capital)
            if draw > limit:
                return None
            first = round(Decimal(proceeds) / 5)
            interest1 = round(Decimal(draw * bp * 30) / 3650000)
            remaining = max(0, draw + interest1 - first)
            if remaining and last < 90:
                return None
            interest2 = round(Decimal(remaining * bp * 60) / 3650000)
            if remaining + interest2 > proceeds - first:
                return None
            return proceeds - cost - interest1 - interest2

        def usd(cents):
            return str(Decimal(cents) / 100)

        for capital, floor, loss in product([90, 200, 300], [0, 25], [0, 45]):
            expected = {}
            for name, policy in policies.items():
                feasible = []
                for price in range(capital + policy[0] + 1):
                    values = [profit(capital, price, policy, q) for q in (1, 2, 4)]
                    if None in values or min(values) < -loss:
                        continue
                    if values[0] + 2 * values[1] + values[2] >= 4 * floor:
                        feasible.append(price)
                expected[name] = max(feasible, default=None)
            report = self.buy("0.75", usd(capital), usd(floor), usd(loss))
            found = {name: option["ceiling_cents"] for name, option in report["options"].items()}
            self.assertEqual(found, expected, (capital, floor, loss))

    def test_buyer_requires_complete_delivered_request(self):
        valid = ["--cash", "125000", "--buy", "Ridge", "--ask", "0", "--min-profit", "0", "--max-loss", "0"]
        for i in range(0, len(valid), 2):
            self.run_cli(*(valid[:i] + valid[i + 2:]), status=2)
        for bid in ("Oak", "Creek", "Unknown"):
            self.run_cli(*valid[:3], bid, *valid[4:], status=2)
        for extra in [("--target", "0"), ("--cruise-fee", "0"), ("--finance",), ("--audit", "Ridge")]:
            self.run_cli(*valid, *extra, status=2)



class Settlement(SaleFixture):
    def audit(self, *args, status=1):
        return json.loads(self.run_cli("--audit", "Ridge", "--json", *args, status=status))

    def test_zero_net_still_has_four_exceptions(self):
        report = self.audit()
        self.assertEqual(report["expected_cents"], 555900)
        self.assertEqual(report["stated_cents"], 555900)
        self.assertEqual(report["difference_cents"], 0)
        self.assertEqual(report["gross_short_cents"], 118000)
        self.assertEqual(report["matched_short_cents"], 48400)
        self.assertEqual(report["missing_cents"], 69600)
        self.assertEqual(report["matched_excess_cents"], 2500)
        self.assertEqual(report["unmatched_cents"], 115500)
        self.assertEqual(report["exception_count"], 4)
        by_id = {line["ticket"]: line for line in report["lines"]}
        self.assertIsNone(by_id["S-999"]["difference_cents"])
        self.assertIsNone(by_id["S-103"]["stated"])
        self.assertEqual(by_id["S-102"]["causes_cents"],
                         dict(quantity=5900, product=37500, rate=5000, arithmetic=0))
        self.assertEqual(by_id["S-104"]["causes_cents"],
                         dict(quantity=0, product=0, rate=-2400, arithmetic=-100))
        self.assertIn("Gross short $1,180.00", self.run_cli("--audit", "Ridge", status=1))

    def test_export_with_empty_cells_and_reverse_order(self):
        args = ("--audit", "Ridge", "--exceptions-csv")
        data = self.run_cli(*args, status=1)
        rows = list(csv.DictReader(StringIO(data)))
        self.assertEqual([r["ticket"] for r in rows], ["S-999", "S-103", "S-102", "S-104"])
        self.assertEqual(rows[0]["difference_cents"], "")
        self.assertEqual(rows[1]["stated_gross_cents"], "")
        self.assertEqual(rows[2]["accepted_product"], "Sawlog")
        self.assertEqual(rows[2]["stated_quantity_thousandths"], "25000")
        self.assertEqual(rows[2]["difference_cents"], "48400")
        before = self.audit()
        self.reverse("rates", "tickets", "statement", "bids")
        self.assertEqual(self.audit(), before)
        self.assertEqual(self.run_cli(*args, status=1), data)

    def test_correction_needs_no_forecast(self):
        (self.folder / "volumes.csv").write_text("no forecast\n")
        corrected = self.audit("--statement", "corrected.csv", status=0)
        self.assertEqual(corrected["exception_count"], 0)
        self.assertEqual(len(corrected["lines"]), 5)
        self.assertTrue(all(x["accepted"] == x["stated"] for x in corrected["lines"]))
        self.assertEqual(corrected["gross_short_cents"], 0)
        self.assertEqual(corrected["stated_cents"], 555900)
        self.assertEqual(self.audit()["exception_count"], 4)

    def test_all_missing_and_free_grade(self):
        path = self.folder / "statement.csv"
        path.write_text(path.read_text().splitlines()[0] + "\n")
        self.edit("rates", "29,12,8", "0,12,8")
        report = self.audit()
        self.assertEqual(report["statement_rows"], 0)
        self.assertEqual(report["missing_cents"], 410900)
        self.assertEqual(report["exception_count"], 5)

    def test_subcent_and_offsetting_errors_survive(self):
        self.edit("tickets", "S-101,Sawlog,green_short_ton,25", "S-101,Sawlog,green_short_ton,0.001")
        self.edit("corrected", "25,59,1475", "0.001,59.01,0.06")
        self.edit("corrected", "26,59,1534", "26,58,1534")
        report = self.audit("--statement", "corrected.csv")
        self.assertEqual(report["difference_cents"], 0)
        self.assertEqual(report["gross_short_cents"], 0)
        self.assertEqual(report["exception_count"], 2)
        self.assertEqual(report["lines"][0]["issues"], ["rate"])
        self.assertEqual(report["lines"][1]["issues"], ["rate", "arithmetic"])

    def test_pay_as_cut_uses_selected_terms(self):
        for name in ("tickets", "corrected"):
            self.edit(name, "Ridge", "Creek")
        report = json.loads(self.run_cli("--audit", "Creek", "--statement", "corrected.csv", "--json", status=1))
        self.assertEqual(report["expected_cents"], (51 * 32 + 50 * 8 + 25 * 19) * 100)
        self.assertEqual(report["matched_excess_cents"], 555900 - report["expected_cents"])

    def test_input_and_mode_refusals(self):
        for sheet, old, new in [
            ("tickets", "S-101", "S-102"),
            ("statement", "S-999", "S-102"),
            ("statement", "S-101", "=500"),
            ("statement", "Ridge", "Creek"),
            ("tickets", "Ridge", "Creek"),
            ("statement", "Pine40", "Pine4"),
            ("tickets", "Pine40", "Pine400"),
            ("tickets", "Sawlog", "Unknown"),
            ("statement", "S-102,ChipNSaw", "S-102,Unknown"),
            ("statement", "1475", "1475.003"),
            ("statement", "1475", "-1475"),
            ("tickets", "green_short_ton,25", "green_short_ton,0"),
            ("tickets", "green_short_ton,25", "green_short_ton,25.0001"),
            ("statement", "green_short_ton", "CCF"),
            ("rates", "59,13,9", "59,13,9,"),
        ]:
            with self.subTest(sheet=sheet, replacement=new):
                self.reset()
                self.edit(sheet, old, new)
                self.run_cli("--audit", "Ridge", status=2)
        self.reset()
        for args in [("--audit", "Oak"), ("--audit", "Rid"), ("--audit", "Ridge", "--cash", "5"),
                     ("--audit", "Ridge", "--target", "0"), ("--cash", "5", "--exceptions-csv"),
                     ("--cash", "5", "--statement", "corrected.csv")]:
            self.run_cli(*args, status=2)
        self.edit("rates", "Sawlog,green_short_ton", "Sawlog,CCF")
        self.edit("tickets", "Sawlog,green_short_ton", "Sawlog,CCF")
        self.edit("statement", "Sawlog,green_short_ton", "Sawlog,CCF")
        self.assertIn("changes measurement basis", self.run_cli("--audit", "Ridge", status=2))

    def test_independent_batch_reprices_fractional_loads(self):
        # Independent Decimal extensions, penny rounding and a variety of simultaneous changes.
        prices = {"Sawlog": "59.05", "ChipNSaw": "44.17", "Pulpwood": "29.81"}
        for p, new in prices.items():
            self.edit("rates", f"Ridge,{p},green_short_ton,{new[:2]},", f"Ridge,{p},green_short_ton,{new},")
        header = "sale,bid,ticket,product,unit,quantity"
        tickets = [header]
        statement = [header + ",price_usd,gross_usd"]
        deltas = []
        for i in range(1, 501):
            key = f"Pine40,Ridge,T{i:03}"
            grade = list(prices)[i % 3]
            stated_grade = list(prices)[(i // 5) % 3]
            q = Decimal(20000 + i) / 1000
            billed = q + Decimal(i % 7 - 3) / 100
            rate = Decimal(prices[stated_grade]) + Decimal(i % 3 - 1) / 100
            gross = round(rate * billed, 2) + Decimal(i % 5 - 2) / 100
            tickets.append(f"{key},{grade},green_short_ton,{q}")
            statement.append(f"{key},{stated_grade},green_short_ton,{billed},{rate},{gross}")
            deltas.append(int(100 * (round(Decimal(prices[grade]) * q, 2) - gross)))
        (self.folder / "tickets.csv").write_text("\n".join(tickets))
        (self.folder / "statement.csv").write_text("\n".join(statement))
        report = self.audit()
        self.assertEqual(report["tickets"], 500)
        self.assertEqual(report["gross_short_cents"], sum(max(x, 0) for x in deltas))
        self.assertEqual(report["matched_excess_cents"], sum(max(-x, 0) for x in deltas))
        self.assertEqual(report["difference_cents"], sum(deltas))
        self.assertEqual([sum(line["causes_cents"].values()) for line in report["lines"]], deltas)
        self.assertEqual([line["difference_cents"] for line in report["lines"]], deltas)



if __name__ == "__main__":
    unittest.main()
