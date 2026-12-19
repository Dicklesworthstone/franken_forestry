"""Check invoice aging and released credit through public commands on private copies."""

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
DAY = "2026-12-15"


class Books(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name) / "one sale"
        self.reset()

    def reset(self):
        shutil.copytree(TOOL / "dispatch_example", self.folder, dirs_exist_ok=True)

    def edit(self, sheet, old, new):
        path = self.folder / (sheet + ".csv")
        text = path.read_text()
        self.assertIn(old, text)
        path.write_text(text.replace(old, new))

    def append(self, sheet, row):
        with (self.folder / (sheet + ".csv")).open("a") as out:
            out.write(row + "\n")

    def reverse(self, *sheets):
        for sheet in sheets:
            path = self.folder / (sheet + ".csv")
            header, *rows = path.read_text().splitlines()
            path.write_text("\n".join([header, *reversed(rows)]) + "\n")

    def cli(self, *args, status=0):
        result = subprocess.run([sys.executable, "-BI", str(TOOL), str(self.folder), *args],
                                capture_output=True, text=True, cwd=self.folder)
        self.assertEqual(result.returncode, status, result.stderr + result.stdout[:450])
        self.assertNotIn("Traceback", result.stderr)
        if status == 2 or (status and "--dispatch-csv" in args):
            self.assertFalse(result.stdout)
            return result.stderr
        self.assertFalse(result.stderr)
        return result.stdout

    def report(self, day=DAY):
        return json.loads(self.cli("--collections", day, "--json"))

    def correct_costs(self):
        self.edit("cost_lines", "RoadTwo,H1,1,Ridge,001", "RoadTwo,H1,1,Ridge,007")
        self.edit("cost_lines", "RoadTwo,H1,2,Fork,099", "RoadTwo,H1,2,Fork,004")
        self.edit("cost_lines", "27.9,8,223.20", "28.9,8,231.20")
        self.edit("cost_lines", "26,8,208", "25,8,200")
        self.edit("cost_lines", "25,16,400", "25,14,350")
        self.edit("cost_lines", "25,10,250", "25,12,300")
        self.edit("cost_bills", "2684.71", "2634.71")
        self.edit("cost_bills", "875", "925")

    def read(self, sheet):
        with (self.folder / (sheet + ".csv")).open() as stream:
            return list(csv.DictReader(stream))


class ContractorBills(Books):
    def audit(self, day=DAY, status=1):
        return json.loads(self.cli("--cost-audit", day, "--json", status=status))

    def test_balanced_total_hides_duplicate_and_unmatched_work(self):
        report = self.audit()
        self.assertEqual(report["totals"], dict(expected_cents=736478, billed_cents=736478,
                         excess_cents=25000, unbilled_cents=45000, unmatched_cents=20000, reserve_cents=781478))
        self.assertEqual(report["exception_count"], 8)
        self.assertEqual(report["review_bill_cents"], 395171)
        held = [(r["vendor"], r["bill"]) for r in report["bills"] if r["review"]]
        self.assertEqual(held, [("RoadOne", "H1"), ("RoadTwo", "H1"), ("TimberWorks", "L2")])
        lines = {(r["bid"], r["ticket"], r["service"]): r for r in report["lines"]}
        repeated = lines["Ridge", "001", "haul"]
        self.assertEqual(repeated["issues"], ["duplicate"])
        self.assertEqual(repeated["excess_cents"], 19200)
        self.assertEqual(len(repeated["charges"]), 2)
        self.assertEqual(lines["Fork", "001", "haul"]["issues"], ["quantity"])
        self.assertEqual(lines["Ridge", "001", "logging"]["issues"], [])
        self.assertIsNone(lines["Fork", "099", "haul"]["expected_cents"])
        self.assertIn("RoadTwo / H1 line 1", self.cli("--cost-audit", DAY, status=1))

    def test_independent_extensions_and_corrected_batch(self):
        self.correct_costs()
        report = self.audit(status=0)
        self.assertFalse(report["review_bill_cents"])
        self.assertEqual(report["totals"]["reserve_cents"], 736478)
        self.assertEqual(len(report["lines"]), 28)
        rates = {(r["bid"], r["product"]): r for r in self.read("rates")}
        accepted = {(r["bid"], r["ticket"]): r for r in self.read("deliveries")}
        for line in report["lines"]:
            ticket = accepted[line["bid"], line["ticket"]]
            price = rates[line["bid"], ticket["product"]][line["service"] + "_usd"]
            expected = round(100 * Decimal(price) * Decimal(ticket["quantity"]))
            self.assertEqual(line["expected_cents"], expected)
            self.assertEqual(line["billed_cents"], expected)
        self.assertEqual(len(self.cli("--cost-audit", DAY, "--exceptions-csv").splitlines()), 1)

    def test_half_cents_and_zero_rate_without_any_buyer_invoices(self):
        self.edit("rates", "72,13,8", "72,1,0")
        self.edit("deliveries", "Ridge,001,2026-09-29,Sawlog,green_short_ton,24",
                  "Ridge,001,2026-09-28,Sawlog,green_short_ton,0.025")
        self.edit("invoices", "R-1", "unused")
        r = self.audit("2026-09-28")
        self.assertEqual(len(r["lines"]), 1)
        self.assertEqual(r["totals"]["expected_cents"], 2)
        self.edit("deliveries", "0.025", "0.035")
        self.assertEqual(self.audit("2026-09-28")["totals"]["expected_cents"], 4)

    def test_future_bill_does_not_hide_unbilled_work(self):
        self.correct_costs()
        early = self.audit("2026-09-29")
        self.assertFalse(early["bills"])
        self.assertEqual(early["deliveries"], 2)
        self.assertEqual(early["totals"]["unbilled_cents"], 98400)
        self.assertEqual(self.audit("2026-12-04")["totals"]["unbilled_cents"], 39200)
        self.assertEqual(self.audit("2026-12-05", 0)["totals"]["unbilled_cents"], 0)
        self.edit("cost_bills", "RoadTwo,H1,2026-12-05", "RoadTwo,H1,2026-10-20")
        before = self.audit("2026-10-20")
        unseen = next(r for r in before["lines"] if r["ticket"] == "007")
        self.assertEqual(unseen["issues"], ["unmatched"])
        self.assertIsNone(unseen["delivered"])
        self.assertEqual([r["issues"] for r in self.audit()["lines"] if r["issues"]], [["before_delivery"]])

    def test_equal_value_differences_and_duplicate_split_still_hold_bill(self):
        self.correct_costs()
        self.edit("cost_lines", "24,8,192", "24,7.99,192")
        self.edit("cost_lines", "1,Ridge,001,haul,Sawlog", "1,Ridge,001,haul,ChipNSaw")
        first = self.audit()
        line = next(r for r in first["lines"] if r["bid"] == "Ridge" and r["ticket"] == "001" and r["service"] == "haul")
        self.assertEqual(line["issues"], ["arithmetic", "product", "rate"])
        self.assertEqual(first["totals"]["excess_cents"], 0)
        self.reset()
        self.correct_costs()
        self.edit("cost_lines", "1,Ridge,007,haul,Sawlog,green_short_ton,24,8,192",
                  "1,Ridge,007,haul,Sawlog,green_short_ton,12,8,96")
        self.append("cost_lines", "South80,RoadTwo,H1,3,Ridge,007,haul,Sawlog,green_short_ton,12,8,96")
        split = self.audit()
        self.assertEqual(split["totals"]["reserve_cents"], 736478)
        self.assertEqual(split["exception_count"], 1)
        self.assertEqual(split["review_bill_cents"], 39200)

    def test_csv_priority_line_references_and_stable_input_order(self):
        args = ("--cost-audit", DAY, "--exceptions-csv")
        raw = self.cli(*args, status=1)
        rows = list(csv.DictReader(StringIO(raw)))
        self.assertEqual(len(rows), 8)
        self.assertEqual((rows[0]["ticket"], rows[0]["expected_usd"]), ("099", ""))
        self.assertEqual(rows[1]["excess_usd"], "192.00")
        self.assertIn("RoadTwo / H1 line 1", rows[1]["bill_lines"])
        self.assertIn("RoadOne / H1 line 1", rows[1]["bill_lines"])
        self.assertEqual(sum(Decimal(r["unbilled_usd"]) for r in rows), 450)
        first = self.audit()
        self.reverse("cost_bills", "cost_lines", "deliveries", "rates", "bids")
        self.assertEqual(self.cli(*args, status=1), raw)
        self.assertEqual(self.audit(), first)

    def test_invalid_control_totals_identifiers_and_units_give_no_partial_list(self):
        for sheet, old, new in [
            ("cost_bills", "2684.71", "2684.70"), ("cost_bills", "South80", "North"),
            ("cost_bills", "RoadTwo", "RoadOne"), ("cost_bills", "12-05", "13-05"),
            ("cost_lines", "RoadOne,H1,2", "RoadOne,H1,1"), ("cost_lines", "RoadTwo", "Other"),
            ("cost_lines", ",logging,", ",cut,"), ("cost_lines", "green_short_ton", "dry_ton"),
            ("cost_lines", "25.439", "25.4391"), ("cost_lines", "24,13,312", "24,-13,312"),
            ("cost_lines", "Ridge", "Elsewhere"), ("deliveries", "Ridge,007", "Ridge,001"),
        ]:
            with self.subTest(old=old):
                self.reset()
                self.edit(sheet, old, new)
                self.cli("--cost-audit", DAY, "--exceptions-csv", status=2)
        self.reset()
        self.cli("--cost-audit", DAY, "--queue-csv", status=2)
        self.cli("--cost-audit", DAY, "--reconcile", status=2)



class OwnerSettlement(Books):
    def write(self, sheet, *rows):
        path = self.folder / (sheet + ".csv")
        path.write_text("\n".join([path.read_text().splitlines()[0], *rows]) + "\n")

    def statement(self, day=DAY, status=1):
        data = json.loads(self.cli("--settle", day, "--json", status=status))
        tracts = data["by_tract"]
        for key, total in data["totals"].items():
            self.assertEqual(total, sum(t[key] for t in tracts.values()))
        for t in tracts.values():
            self.assertEqual(t["purchase_cents"] + t["excess_cents"], t["reserve_cents"])
            self.assertEqual(t["reserve_cents"], t["cleared_cents"] + t["pending_cents"] + t["uncommitted_cents"])
            self.assertEqual(t["purchase_cents"] + t["cleared_excess_cents"], t["cleared_cents"] + t["open_cents"])
        return data

    def test_balanced_checks_hide_excess_and_underpayment_on_different_tracts(self):
        report = self.statement()
        t = report["totals"]
        self.assertEqual(t["purchase_cents"], t["cleared_cents"] + t["pending_cents"])
        self.assertEqual((t["purchase_cents"], t["excess_cents"], t["uncommitted_cents"]), (790093, 25093, 25093))
        self.assertEqual(report["exception_count"], 1)
        self.assertEqual(report["by_tract"]["South"]["excess_cents"], 25093)
        north = report["by_tract"]["North"]
        self.assertEqual((north["open_cents"], north["uncommitted_cents"]), (50093, 25093))
        rates = {r["product"]: Decimal(r["rate_usd"]) for r in self.read("stumpage")}
        sources = {(r["bid"], r["ticket"]): r["tract"] for r in self.read("origins")}
        self.assertEqual(len(sources), 14)
        qty = {g: Decimal(0) for g in rates}
        for row in self.read("deliveries"):
            if sources[row["bid"], row["ticket"]] == "North":
                qty[row["product"]] += Decimal(row["quantity"])
        self.assertEqual(north["purchase_cents"], sum(round(qty[g] * r * 100) for g, r in rates.items()))
        self.assertEqual(north["products"]["Sawlog"]["quantity_thousandths"], 73000)
        self.assertIn("CK-25  pending", self.cli("--settle", DAY, status=1))

    def test_returns_reopen_only_the_original_balance_and_pending_dates_are_private(self):
        earlier = self.statement("2026-12-13", 0)["totals"]
        self.assertEqual((earlier["uncommitted_cents"], earlier["excess_cents"]), (50093, 0))
        pending = self.statement()["by_tract"]["North"]["payments"][-1]
        self.assertEqual((pending["status"], pending["cleared"], pending["returned"]), ("pending", None, None))
        paid = self.statement("2026-12-16")["by_tract"]
        self.assertEqual(paid["North"]["open_cents"], 25093)
        self.assertEqual(paid["South"]["cleared_excess_cents"], 25093)
        self.assertIsNone(paid["North"]["payments"][-1]["returned"])
        back = self.statement("2026-12-18")["by_tract"]
        self.assertEqual(back["North"]["returned_cents"], 25000)
        self.assertEqual(back["North"]["uncommitted_cents"], 50093)
        self.assertEqual(paid["South"], back["South"])
        self.append("owner_payments", "South80,North,Maple,CK-26,2026-12-18,,,500.93")
        replaced = self.statement("2026-12-18")["by_tract"]["North"]
        self.assertEqual((replaced["uncommitted_cents"], replaced["open_cents"]), (0, 50093))

    def test_contract_effective_at_signature_and_minimum_absorbs_early_volume(self):
        self.assertEqual(self.statement("2026-08-31", 0)["by_tract"], {})
        first = self.statement("2026-09-01", 0)["by_tract"]
        self.assertEqual(list(first), ["North"])
        self.assertEqual((first["North"]["top_up_cents"], first["North"]["pending_cents"]), (410000, 310000))
        self.assertEqual(self.statement("2026-09-29", 0)["totals"]["top_up_cents"], 281600)
        signed = self.statement("2026-10-01", 0)["by_tract"]["South"]
        self.assertFalse(signed["tickets"])
        self.assertEqual(signed["purchase_cents"], 350000)
        self.assertEqual(self.statement()["totals"]["top_up_cents"], 0)

    def test_round_aggregate_per_product_across_mills_before_guarantee(self):
        self.write("owner_payments")
        self.write("stumpage", "South80,North,Sawlog,ton,1,0.01", "South80,North,Pulp,ton,3,0.01")
        self.write("deliveries", "South80,A,001,2026-10-01,Sawlog,ton,0.005",
                   "South80,B,001,2026-10-01,Sawlog,ton,0.005", "South80,B,002,2026-10-01,Pulp,ton,0.015")
        self.write("origins", "South80,A,001,North", "South80,B,001,North", "South80,B,002,North")
        row = self.statement(status=0)["by_tract"]["North"]
        self.assertEqual(row["purchase_cents"], 5)  # 1 cent sawlog and 4.5 cents rounded down
        self.assertEqual(row["products"]["Sawlog"]["scaled_cents"], 1)
        self.edit("stumpage", ",0.01", ",0.06")
        self.assertEqual(self.statement(status=0)["by_tract"]["North"]["top_up_cents"], 1)

    def test_replay_negotiated_rate_and_guarantee_without_forecasts_or_buyer_invoices(self):
        portfolio = TOOL / "portfolio_example"
        cmd = [sys.executable, "-BI", str(TOOL), str(portfolio), "--cash", "350000", "--portfolio",
               "--crew-days", "80", "--max-loss", "0", "--cover-closures", "--stumpage", "--quotes", "--json"]
        q = json.loads(subprocess.check_output(cmd))["guarantees"]["Creek"]
        offer = q["counteroffers"][q["best_counter_product"]]
        rate = Decimal(offer["rate_cents"]) / 100
        minimum = Decimal(q["buyer_limit_cents"]) / 100
        self.write("purchases", "Winter,Creek,Maple,2026-09-01,pay_as_cut,")
        self.write("stumpage", f"Winter,Creek,Sawlog,green_short_ton,25,{minimum}",
                   f"Winter,Creek,Pulpwood,green_short_ton,{rate},{minimum}")
        self.write("owner_payments", f"Winter,Creek,Maple,0001,2026-09-01,2026-09-02,,{minimum}")
        self.write("origins", "Winter,Ridge,001,Creek", "Winter,Fork,001,Creek")
        for case, saw, pulp in [("Low", 2700, 1000), ("Base", 3700, 1400), ("High", 4200, 1700)]:
            self.write("deliveries", f"Winter,Ridge,001,2026-09-30,Sawlog,green_short_ton,{saw}",
                       f"Winter,Fork,001,2026-10-01,Pulpwood,green_short_ton,{pulp}")
            totals = self.statement(status=0)["totals"]
            self.assertEqual(totals["purchase_cents"], offer["seller"]["by_case_cents"][case])
            self.assertEqual(totals["open_cents"], totals["purchase_cents"] - q["buyer_limit_cents"])

    def test_csv_is_stable_and_rejects_wrong_sale_payee_basis_and_chronology(self):
        args = ("--settle", DAY, "--settlement-csv")
        original = self.cli(*args, status=1)
        data = list(csv.DictReader(StringIO(original)))
        self.assertEqual([r["reserve_usd"] for r in data], ["4400.93", "3750.93"])
        self.reverse("purchases", "deliveries", "origins", "owner_payments", "stumpage")
        self.assertEqual(original, self.cli(*args, status=1))
        self.cli("--margins", DAY, "--settlement-csv", status=2)
        self.cli("--settle", DAY, "--margins-csv", status=2)
        for edit in [("purchases", "fixed,3500", "fixed,"), ("purchases", "pay_as_cut,", "pay_as_cut,1"),
                     ("origins", "Ridge,001", "Ridge,002"), ("origins", "Fork,001", "Fork,0001"),
                     ("deliveries", "Fork,001", "Fork,002"), ("deliveries", "2026-09-29", "2026-08-29"),
                     ("stumpage", "Sawlog", "Other"), ("stumpage", "green_short_ton", "lb"),
                     ("owner_payments", "Oak", "Maple"), ("owner_payments", "CK-22", "CK-21"),
                     ("owner_payments", "2026-12-18", "2026-12-15"), ("owner_payments", "2026-10-01", "2026-09-30"),
                     ("owner_payments", "South80", "Other"), ("owner_payments", ",250.93", ",0")]:
            with self.subTest(edit=edit):
                self.reset()
                self.edit(*edit)
                self.cli(*args, status=2)
        self.reset()
        self.append("origins", "South80,Ridge,missing,North")
        self.cli(*args, status=2)


class MillMargins(Books):
    def check(self, day=DAY, status=1):
        report = json.loads(self.cli("--margins", day, "--json", status=status))
        t = report["totals"]
        for key, value in t.items():
            self.assertEqual(sum(m[key] for m in report["by_mill"].values()), value, key)
        for m in [t, *report["by_mill"].values()]:
            self.assertEqual(m["applied_cents"], m["usable_cents"] + m["restricted_applied_cents"]
                             + m["review_applied_cents"])
            self.assertEqual(m["accepted_cents"], m["invoiced_cents"] + m["buyer_gap_cents"]
                             - m["buyer_excess_cents"] - m["buyer_unmatched_cents"])
            self.assertEqual(m["cost_reserve_cents"], m["contract_cost_cents"]
                             + m["service_excess_cents"] + m["service_unmatched_cents"])
            self.assertEqual(m["cost_reserve_cents"], m["service_billed_cents"] + m["service_unbilled_cents"]
                             + m["commission_cents"] + m["setup_cents"])
            self.assertEqual(m["after_reserve_cents"], m["usable_cents"] - m["cost_reserve_cents"])
        self.assertEqual(report["receipts"]["cleared_cents"],
                         t["applied_cents"] + report["receipts"]["unapplied_cents"])
        recovered = sum(r["target_cents"] for r in report["collection_targets"])
        self.assertEqual(recovered + report["uncovered_cents"], max(0, -t["after_reserve_cents"]))
        self.assertEqual(report["uncovered_cents"], max(0, -t["after_follow_up_cents"]))
        return report

    def correct_buyer(self):
        self.edit("invoice_lines", "F-1,099", "F-1,004")
        self.edit("invoice_lines", "F-1,001,Pulpwood,green_short_ton,25,30,750",
                  "F-1,001,Sawlog,green_short_ton,25,56,1400")
        self.edit("invoices", "3000,500", "3650,500")
        self.append("invoices", "South80,Ridge,R-3,2026-12-15,2026-12-30,1728,0,,0")
        self.append("invoice_lines", "South80,Ridge,R-3,007,Sawlog,green_short_ton,24,72,1728")

    def test_price_each_accepted_load_independently_and_charge_setup_only_once(self):
        r = self.check()
        rates = {(q["bid"], q["product"]): q for q in self.read("rates")}
        for bid in self.read("bids"):
            key = bid["bid"]
            net = -round(100 * Decimal(bid["fixed_cost_usd"]))
            for delivery in self.read("deliveries"):
                if delivery["bid"] != key:
                    continue
                row = rates[key, delivery["product"]]
                price, logging, haul = [round(100 * Decimal(delivery["quantity"]) * Decimal(row[k + "_usd"]))
                                        for k in ("price", "logging", "haul")]
                net += price - logging - haul - round(Decimal(bid["commission_pct"]) * price / 100)
            self.assertEqual(r["by_mill"][key]["contribution_cents"], net)
        self.assertEqual(r["totals"]["contribution_cents"], 773067)
        self.assertEqual(r["totals"]["after_reserve_cents"], -539734)
        self.assertEqual(r["uncovered_cents"], 361654)
        self.assertEqual(r["totals"]["buyer_gap_cents"], 312800)
        self.assertEqual(r["by_mill"]["Fork"]["review_applied_cents"], 275000)
        self.assertEqual(r["by_mill"]["Valley"]["usable_cents"], 20000)
        self.assertEqual([q["target_cents"] for q in r["collection_targets"]], [140000, 38080])
        self.assertIn("Still uncovered", self.cli("--margins", DAY, status=1))

    def test_correct_both_sides_and_collect_exact_target_no_speculative_cash(self):
        self.correct_costs()
        self.assertEqual(self.check()["totals"]["after_reserve_cents"], -494734)
        self.correct_buyer()
        r = self.check(status=0)
        self.assertEqual(r["totals"]["contribution_cents"], 773067)
        self.assertEqual(r["totals"]["after_reserve_cents"], -219734)
        self.assertEqual(r["uncovered_cents"], 0)
        self.assertLess(r["collection_targets"][-1]["target_cents"], r["collection_targets"][-1]["follow_up_cents"])
        for i, row in enumerate(r["collection_targets"]):
            usd = Decimal(row["target_cents"]) / 100
            self.append("receipts", f"South80,{row['buyer']},T{i},{DAY},{DAY},,{usd}")
            self.append("applications", f"South80,T{i},{row['invoice']},{row['part']},{DAY},{usd}")
        paid = self.check(status=0)
        self.assertEqual(paid["totals"]["after_reserve_cents"], 0)
        self.assertFalse(paid["collection_targets"])

    def test_pending_then_clear_then_return_no_double_collection(self):
        waiting, clear, returned = (self.check("2026-12-" + day) for day in ("15", "16", "18"))
        self.assertEqual(clear["totals"]["usable_cents"], 456921)
        self.assertEqual(waiting["totals"]["usable_cents"], returned["totals"]["usable_cents"])
        self.assertEqual(returned["receipts"]["returned_cents"], 136921)
        self.assertEqual(returned["totals"]["follow_up_cents"], 315001)
        self.assertEqual(clear["uncovered_cents"], returned["uncovered_cents"])
        self.assertEqual(clear["totals"]["contribution_cents"], returned["totals"]["contribution_cents"])

    def test_cleared_holdback_and_dispute_do_not_release_cash_early(self):
        self.append("receipts", f"South80,PineCo,B-4,{DAY},{DAY},,750")
        self.append("applications", f"South80,B-4,R-1,holdback,{DAY},500")
        self.append("applications", f"South80,B-4,R-1,disputed,{DAY},250")
        t = self.check()["totals"]
        self.assertEqual((t["restricted_applied_cents"], t["usable_cents"]), (75000, 320000))
        released = self.check("2026-12-20")["totals"]
        self.assertEqual((released["restricted_applied_cents"], released["usable_cents"]), (25000, 370000))

    def test_empty_window_writes_no_phantom_setup_and_exposes_loss(self):
        empty = self.check("2026-09-28", 0)
        self.assertFalse(any(empty["totals"].values()))
        first = self.check("2026-09-29")
        self.assertEqual(first["totals"]["setup_cents"], 20000)
        self.assertEqual(first["totals"]["service_unbilled_cents"], 98400)
        self.assertFalse(first["collection_targets"])
        self.edit("bids", "Fork,delivered,,180", "Fork,delivered,,2000")
        self.assertEqual(self.check()["by_mill"]["Fork"]["contribution_cents"], -44800)

    def test_sheet_is_additive_stable_and_bad_inputs_do_not_produce_partial_output(self):
        args = ("--margins", DAY, "--margins-csv")
        raw = self.cli(*args, status=1)
        records = list(csv.DictReader(StringIO(raw)))
        self.assertEqual([row["bid"] for row in records], ["Fork", "Ridge", "Valley"])
        self.assertEqual(sum(Decimal(row["after_reserve_usd"]) for row in records), Decimal("-5397.34"))
        self.reverse("invoices", "invoice_lines", "cost_lines", "cost_bills", "receipts", "applications", "buyers")
        self.assertEqual(self.cli(*args, status=1), raw)
        self.cli("--collections", DAY, "--margins-csv", status=2)
        self.cli("--margins", DAY, "--exceptions-csv", status=2)
        self.edit("cost_bills", "392", "391")
        self.cli(*args, status=2)
        self.reset()
        self.edit("invoices", "5000.01", "5000.02")
        self.cli(*args, status=2)


class JobMargins(Books):
    def job(self, day=DAY, status=1):
        report = json.loads(self.cli("--margins", day, "--purchases", "--json", status=status))
        t, job = report["totals"], report["job"]
        j, s = job["totals"], job["settlement"]["totals"]
        self.assertEqual(j["contribution_cents"], t["contribution_cents"] - s["purchase_cents"])
        self.assertEqual(j["reserve_cents"], t["cost_reserve_cents"] + s["reserve_cents"])
        self.assertEqual(j["after_reserve_cents"], t["usable_cents"] - j["reserve_cents"])
        self.assertEqual(j["after_follow_up_cents"], j["after_reserve_cents"] + t["follow_up_cents"])
        targets = sum(x["target_cents"] for x in report["collection_targets"])
        self.assertEqual(targets + report["uncovered_cents"], max(0, -j["after_reserve_cents"]))
        self.assertEqual(report["uncovered_cents"], max(0, -j["after_follow_up_cents"]))
        return report

    def test_reprice_tracts_independently_and_identify_loss_hidden_by_mill_margins(self):
        report = self.job()
        job = report["job"]
        self.assertEqual(report["exception_count"], 13)
        self.assertTrue(all(row["contribution_cents"] > 0 for row in report["by_mill"].values()))
        origins = {(r["bid"], r["ticket"]): r["tract"] for r in self.read("origins")}
        rates = {(r["bid"], r["product"]): r for r in self.read("rates")}
        commission = {r["bid"]: Decimal(r["commission_pct"]) / 100 for r in self.read("bids")}
        prices = {r["product"]: Decimal(r["rate_usd"]) for r in self.read("stumpage")}
        quantity = {g: Decimal(0) for g in prices}
        earnings = {"North": 0, "South": 0}
        for line in self.read("deliveries"):
            mill, grade, size = line["bid"], line["product"], Decimal(line["quantity"])
            tract = origins[mill, line["ticket"]]
            gross, log, haul = [round(size * Decimal(rates[mill, grade][k + "_usd"]) * 100)
                                for k in ("price", "logging", "haul")]
            earnings[tract] += gross - log - haul - round(gross * commission[mill])
            if tract == "North":
                quantity[grade] += size
        earnings["North"] -= max(410000, sum(round(100 * qty * prices[g]) for g, qty in quantity.items()))
        earnings["South"] -= 350000
        self.assertEqual(earnings, {"North": 133274, "South": -103800})
        self.assertEqual({k: r["contribution_cents"] for k, r in job["by_tract"].items()}, earnings)
        self.assertEqual(sum(r["setup_cents"] for r in job["mill_costs"].values()), 46500)
        self.assertEqual(job["mill_costs"]["Fork"]["service_unmatched_cents"], 20000)
        self.assertEqual(job["totals"]["contribution_cents"], -17026)
        self.assertEqual(job["totals"]["after_reserve_cents"], -1354920)
        self.assertEqual(report["uncovered_cents"], 1176840)
        self.assertIn("Job contribution after purchases -$170.26", self.cli("--margins", DAY, "--purchases", status=1))

    def test_receipt_holds_and_owner_check_returns_affect_coverage_once(self):
        report = self.job()
        original = report["job"]["totals"]
        self.assertEqual(report["totals"]["review_applied_cents"], 275000)
        self.assertEqual(report["totals"]["usable_cents"], 320000)
        self.assertEqual(original["owner_excess_cents"], 25093)
        self.assertEqual(original["reserve_cents"], 1674920)
        self.assertEqual(self.job("2026-12-16")["job"]["totals"]["after_reserve_cents"], -1354920 + 136921)
        self.assertEqual(self.job("2026-12-18")["job"]["totals"]["reserve_cents"], 1674920)
        self.edit("owner_payments", "2026-12-16,,250.93", "2026-12-16,2026-12-18,250.93")
        cleared = self.job("2026-12-16")["job"]["totals"]
        reversed_check = self.job("2026-12-18")["job"]["totals"]
        self.assertEqual(cleared["reserve_cents"] - reversed_check["reserve_cents"], 25093)
        self.assertEqual(reversed_check["after_reserve_cents"], -1354920 + 25093)
        self.assertEqual(reversed_check["contribution_cents"], original["contribution_cents"])
        self.assertEqual(reversed_check["owner_excess_cents"], 0)

    def test_retarget_only_the_remaining_gap_after_checking_purchase_exposure(self):
        self.correct_costs()
        MillMargins.correct_buyer(self)
        self.assertEqual(self.job()["exception_count"], 1)
        # A small fixed purchase keeps enough eligible invoice parts to cover
        # the enlarged gap exactly, including a partial last collection.
        OwnerSettlement.write(self, "owner_payments")
        OwnerSettlement.write(self, "purchases", "South80,North,Maple,2026-09-01,fixed,51.01",
                              "South80,South,Oak,2026-10-01,fixed,49")
        report = self.job(status=0)
        self.assertEqual(report["totals"]["after_reserve_cents"], -219734)
        self.assertEqual(report["job"]["totals"]["after_reserve_cents"], -229735)
        self.assertFalse(report["uncovered_cents"])
        self.assertEqual(sum(x["target_cents"] for x in report["collection_targets"]), 229735)
        self.assertNotIn("disputed", {r["part"] for r in report["collection_targets"]})
        self.assertLess(report["collection_targets"][-1]["target_cents"], report["collection_targets"][-1]["follow_up_cents"])
        for i, r in enumerate(report["collection_targets"]):
            usd = Decimal(r["target_cents"]) / 100
            self.append("receipts", f"South80,{r['buyer']},New{i},{DAY},{DAY},,{usd}")
            self.append("applications", f"South80,New{i},{r['invoice']},{r['part']},{DAY},{usd}")
        paid = self.job(status=0)
        self.assertEqual(paid["job"]["totals"]["after_reserve_cents"], 0)
        self.assertFalse(paid["collection_targets"])
        self.edit("purchases", ",51.01", ",51.02")
        self.assertEqual(self.job(status=0)["collection_targets"][0]["target_cents"], 1)

    def test_zero_load_minimum_counts_at_signing_without_artificial_setup(self):
        before = self.job("2026-08-31", 0)["job"]
        self.assertEqual(before["by_tract"], {})
        self.assertFalse(any(before["totals"].values()))
        signed = self.job("2026-09-01", 0)["job"]
        self.assertEqual(signed["by_tract"]["North"]["contribution_cents"], -410000)
        self.assertFalse(signed["mill_costs"])
        self.assertEqual(signed["totals"]["reserve_cents"], 410000)
        self.assertEqual(self.job("2026-10-01")["job"]["by_tract"]["South"]["reserve_cents"], 350000)

    def test_additive_export_and_refusals_do_not_change_the_original_report(self):
        args = ("--margins", DAY, "--purchases", "--tracts-csv")
        ordinary = self.cli("--margins", DAY, "--json", status=1)
        raw = self.cli(*args, status=1)
        rows = list(csv.DictReader(StringIO(raw)))
        self.assertEqual([r["scope"] for r in rows], ["tract"] * 2 + ["mill_cost"] * 3)
        self.assertEqual(sum(int(r["tickets"]) for r in rows), 14)
        totals = self.job()["job"]["totals"]
        for key in rows[0]:
            if key.endswith("_usd"):
                self.assertEqual(sum(Decimal(r[key]) * 100 for r in rows), totals[key[:-4] + "_cents"])
        self.reverse("purchases", "owner_payments", "deliveries", "origins", "stumpage")
        self.assertEqual(self.cli(*args, status=1), raw)
        self.cli("--settle", DAY, "--purchases", status=2)
        self.cli("--margins", DAY, "--tracts-csv", status=2)
        self.cli("--margins", DAY, "--purchases", "--margins-csv", status=2)
        self.edit("origins", "Valley,001", "Valley,999")
        self.cli(*args, status=2)
        self.assertEqual(self.cli("--margins", DAY, "--json", status=1), ordinary)
        self.reset()
        self.edit("owner_payments", "CK-25", "CK-24")
        self.cli(*args, status=2)
        self.reset()
        self.edit("cost_bills", "392", "391")
        self.cli(*args, status=2)


class Collections(Books):
    def test_clearance_and_return_replay_at_close_of_day(self):
        for day, pending, credited, returned, follow in [
            ("2026-12-14", 136921, 300000, 0, 38080),
            (DAY, 136921, 300000, 0, 178080),
            ("2026-12-16", 0, 436921, 0, 178080),
            ("2026-12-17", 0, 436921, 0, 178080),
            ("2026-12-18", 0, 300000, 136921, 315001),
            ("2026-12-20", 0, 300000, 136921, 365001),
        ]:
            with self.subTest(day=day):
                report = self.report(day)
                pine = report["buyers"]["PineCo"]
                self.assertEqual(pine["pending_cents"], pending)
                self.assertEqual(pine["applied_cents"], credited)
                self.assertEqual(pine["returned_cents"], returned)
                self.assertEqual(pine["disputed_cents"], 35000)
                self.assertEqual(pine["headroom_cents"], 1000000 - 700001 + credited)
                self.assertEqual(pine["follow_up_cents"], follow)
                for a in report["buyers"].values():
                    self.assertEqual(a["invoiced_cents"], a["open_cents"] + a["applied_cents"])
                    self.assertEqual(a["cleared_cents"], a["applied_cents"] + a["unapplied_cents"])
                    self.assertEqual(a["open_cents"], sum(a[k + "_cents"] for k in
                                                         ("overdue", "today", "future", "held", "disputed")))
                    self.assertEqual(a["follow_up_cents"] + a["pending_due_cents"],
                                     a["overdue_cents"] + a["today_cents"])

    def test_shared_credit_unapplied_and_postdated_allocation(self):
        self.edit("applications", "V-1,principal,2026-12-02", "V-1,principal,2026-12-16")
        late = self.report()["buyers"]["Union"]
        self.assertEqual(late["invoiced_cents"], 650000)
        self.assertEqual(late["unapplied_cents"], 30000)
        self.assertEqual(late["headroom_cents"], 1500000)
        posted = self.report("2026-12-16")["buyers"]["Union"]
        self.assertEqual(posted["unapplied_cents"], 10000)
        self.assertEqual(posted["headroom_cents"], 1520000)
        self.assertEqual(posted["applied_cents"], 295000)
        self.assertEqual(posted["held_cents"], 0)
        self.assertEqual(posted["overdue_cents"], 25000)
        self.edit("buyers", "20000,1250", "4500,1250")
        over = self.report()["buyers"]["Union"]
        self.assertEqual(over["headroom_cents"], 0)
        self.assertEqual(over["over_limit_cents"], 50000)

    def test_excludes_future_activity_and_ages_principal_and_holdbacks(self):
        before = self.report("2026-09-30")
        self.assertFalse(before["invoices"])
        self.assertFalse(before["receipts"])
        self.assertFalse(before["queue"])
        mid = self.report("2026-11-01")
        self.assertEqual(set(mid["invoices"]), {"R-1", "F-1"})
        self.assertEqual(mid["buyers"]["PineCo"]["today_cents"], 425001)
        self.assertEqual(mid["buyers"]["Union"]["held_cents"], 50000)
        self.assertEqual(len(mid["queue"]), 1)
        self.assertEqual(mid["queue"][0]["days_late"], 0)
        self.assertEqual(self.report()["queue"][1]["days_late"], 44)

    def test_order_and_queue_export(self):
        initial = self.cli("--collections", DAY, "--json")
        queue = self.cli("--collections", DAY, "--queue-csv")
        records = list(csv.DictReader(StringIO(queue)))
        self.assertEqual([r["invoice"] for r in records], ["R-2", "R-1", "F-1"])
        self.assertEqual(sum(Decimal(r["follow_up_usd"]) for r in records), Decimal("2030.80"))
        self.assertEqual(records[1]["pending_usd"], "1369.21")
        self.assertEqual(records[2]["part"], "holdback")
        self.reverse("buyers", "invoices", "receipts", "applications")
        self.assertEqual(self.cli("--collections", DAY, "--json"), initial)
        self.assertEqual(self.cli("--collections", DAY, "--queue-csv"), queue)

    def test_replacement_requires_the_original_to_return_first(self):
        self.append("receipts", "South80,PineCo,B-4,2026-12-17,2026-12-18,,1750.01")
        self.append("applications", "South80,B-4,R-1,principal,2026-12-17,1750.01")
        self.assertIn("over-applied", self.cli("--collections", "2026-12-20", status=2))
        self.edit("applications", "2026-12-17,1750.01", "2026-12-18,1750.01")
        after = self.report("2026-12-18")
        self.assertEqual(after["buyers"]["PineCo"]["applied_cents"], 475001)
        self.assertEqual(after["buyers"]["PineCo"]["follow_up_cents"], 140000)

    def test_ambiguous_data_never_releases_credit(self):
        for sheet, old, new in [
            ("buyers", "Valley,Union,20000", "Valley,Union,19999"),
            ("buyers", "Valley,Union", "Fork,Union"),
            ("buyers", "Ridge,PineCo", "Unknown,PineCo"),
            ("invoices", "R-2", "R-1"),
            ("invoices", "5000.01", "749.99"),
            ("invoices", "500,2026-12-20", "500,"),
            ("invoices", "2026-11-01", "2026-09-30"),
            ("invoices", "2026-11-10", "2026-02-30"),
            ("invoices", "3500", "3500.001"),
            ("receipts", "B-3", "B-1"),
            ("receipts", "2026-11-24", "2026-11-21"),
            ("receipts", "2026-12-18", "2026-12-15"),
            ("receipts", "3050", "2949.99"),
            ("applications", "B-1,R-1", "B-3,R-1"),
            ("applications", "B-1,R-2", "B-1,R-1"),
            ("applications", "B-1,R-2", "B-1,R-20"),
            ("applications", "B-1,R-2", "Unknown,R-2"),
            ("applications", "2026-11-23", "2026-11-22"),
            ("applications", "principal", "unconfirmed"),
            ("applications", "1369.21", "-1369.21"),
            ("applications", "South80", "South800"),
        ]:
            with self.subTest(sheet=sheet, new=new):
                self.reset()
                self.edit(sheet, old, new)
                self.cli("--collections", DAY, status=2)
        self.reset()
        for day in ["2026-02-30", "20261215", "2026-12-15T12:30"]:
            self.cli("--collections", day, status=2)
        self.cli("--dispatch", "--queue-csv", status=2)


class Reconciliation(Books):
    def reconciled(self, day=DAY, status=1):
        return json.loads(self.cli("--collections", day, "--reconcile", "--json", status=status))

    def test_screened_invoice_queue_and_delivery_exceptions(self):
        report = self.reconciled()
        rec = report["reconciliation"]
        self.assertEqual((rec["deliveries"], rec["billed_lines"], rec["exception_count"]), (14, 13, 4))
        self.assertEqual(rec["review_invoices"], ["F-1"])
        self.assertEqual(rec["totals"], dict(expected_cents=1587801, billed_cents=1350001,
                         unbilled_cents=247800, short_cents=65000, gross_gap_cents=312800,
                         excess_cents=0, unmatched_cents=75000))
        self.assertEqual(rec["by_buyer"]["PineCo"]["gross_gap_cents"], 172800)
        self.assertEqual(rec["by_buyer"]["Union"]["gross_gap_cents"], 140000)
        self.assertEqual(report["buyers"]["Union"]["review_due_cents"], 25000)
        self.assertEqual(report["buyers"]["Union"]["follow_up_cents"], 0)
        self.assertEqual(report["buyers"]["PineCo"]["follow_up_cents"], 178080)
        self.assertEqual(report["receipts"], self.report()["receipts"])
        args = ("--collections", DAY, "--reconcile")
        raw = self.cli(*args, "--exceptions-csv", status=1)
        differences = list(csv.DictReader(StringIO(raw)))
        self.assertEqual([(r["bid"], r["ticket"], r["difference_usd"]) for r in differences],
                         [("Ridge", "007", "1728.00"), ("Fork", "004", "750.00"),
                          ("Fork", "001", "650.00"), ("Fork", "099", "")])
        self.assertEqual(differences[0]["days_since_delivery"], "34")
        self.assertFalse(differences[0]["invoice"])
        self.assertEqual(differences[2]["product_difference_usd"], "650.00")
        self.assertEqual(differences[3]["billed_gross_usd"], "750.00")
        queued = self.cli(*args, "--queue-csv", status=1)
        self.assertEqual([r["invoice"] for r in csv.DictReader(StringIO(queued))], ["R-2", "R-1"])
        self.reverse("rates", "deliveries", "invoices", "invoice_lines", "buyers", "applications")
        self.assertEqual(self.reconciled(), report)
        self.assertEqual(self.cli(*args, "--exceptions-csv", status=1), raw)
        self.assertEqual(self.cli(*args, "--queue-csv", status=1), queued)

    def test_delivery_before_billing_and_no_future_invoice_leak(self):
        self.assertFalse(self.reconciled("2026-09-28", 0)["reconciliation"]["lines"])
        delivered = self.reconciled("2026-09-30")["reconciliation"]
        self.assertEqual(delivered["totals"]["unbilled_cents"], 500001)
        self.assertFalse(any(line["invoice"] for line in delivered["lines"]))
        self.assertFalse(delivered["review_invoices"])
        posted = self.reconciled("2026-10-01", 0)["reconciliation"]
        self.assertEqual(posted["totals"]["billed_cents"], 500001)
        self.assertEqual(posted["totals"]["gross_gap_cents"], 0)
        self.assertEqual({r["invoice"] for r in posted["lines"]}, {"R-1"})

    def test_corrected_books_release_only_the_matching_invoice(self):
        self.edit("invoice_lines", "F-1,099", "F-1,004")
        self.assertEqual(self.reconciled()["reconciliation"]["review_invoices"], ["F-1"])
        self.edit("invoice_lines", "F-1,001,Pulpwood,green_short_ton,25,30,750",
                  "F-1,001,Sawlog,green_short_ton,25,56,1400")
        self.edit("invoices", "3000,500", "3650,500")
        result = self.reconciled()
        self.assertEqual(result["buyers"]["Union"]["follow_up_cents"], 90000)
        self.assertEqual(result["reconciliation"]["exception_count"], 1)
        self.append("invoices", "South80,Ridge,R-3,2026-12-15,2026-12-30,1728,0,,0")
        self.append("invoice_lines", "South80,Ridge,R-3,007,Sawlog,green_short_ton,24,72,1728")
        clean = self.reconciled(status=0)
        self.assertEqual(clean["reconciliation"]["totals"]["billed_cents"], 1587801)
        self.assertEqual(clean["reconciliation"]["totals"]["gross_gap_cents"], 0)
        self.assertEqual(clean["queue"], self.report()["queue"])
        self.assertEqual(len(self.cli("--collections", DAY, "--reconcile", "--exceptions-csv").splitlines()), 1)

    def test_balanced_invoice_can_still_be_wrong_and_stay_flagged_after_payment(self):
        self.edit("invoice_lines", "R-1,001,Sawlog,green_short_ton,24,72,1728",
                  "R-1,001,ChipNSaw,green_short_ton,24,48,1152")
        self.edit("invoice_lines", "R-1,002,ChipNSaw,green_short_ton,24,48,1152",
                  "R-1,002,Sawlog,green_short_ton,24,72,1728")
        result = self.reconciled()
        pine = result["buyers"]["PineCo"]
        self.assertEqual(pine["review_due_cents"], 175001)
        self.assertEqual(pine["follow_up_cents"], 140000)
        self.assertEqual(pine["pending_due_cents"], 0)
        self.assertEqual([r["invoice"] for r in result["queue"]], ["R-2"])
        self.append("receipts", "South80,PineCo,B-4,2026-12-17,2026-12-17,,1130.80")
        for part, paid in (("principal", "380.80"), ("holdback", "500"), ("disputed", "250")):
            self.append("applications", f"South80,B-4,R-1,{part},2026-12-17,{paid}")
        paid = self.reconciled("2026-12-17")
        self.assertEqual(sum(p["open_cents"] for p in paid["invoices"]["R-1"]["parts"].values()), 0)
        account = paid["reconciliation"]["by_buyer"]["PineCo"]
        self.assertEqual((account["short_cents"], account["excess_cents"]), (57600, 57600))
        self.assertEqual(paid["reconciliation"]["review_invoices"], ["F-1", "R-1"])

    def test_independent_repricing_and_detect_changed_rates(self):
        # New mixed batch with fractional quantities and stated gross errors.
        expected = billed = short = excess = 0
        for i in range(1, 101):
            q = Decimal(22000 + 7 * i) / 1000
            due = round(Decimal("47.99") * q * 100)
            stated = due + (i % 7 - 3)
            expected += due
            billed += stated
            short += max(0, due - stated)
            excess += max(0, stated - due)
            self.append("deliveries", f"South80,Ridge,X{i},2026-09-02,ChipNSaw,green_short_ton,{q}")
            self.append("invoice_lines", f"South80,Ridge,R-0,X{i},ChipNSaw,green_short_ton,{q},47.99,{Decimal(stated)/100}")
        self.append("invoices", f"South80,Ridge,R-0,2026-09-05,2026-09-08,{Decimal(billed)/100},0,,0")
        self.edit("rates", "48,12,8", "47.99,12,8")
        rec = self.reconciled("2026-09-09")["reconciliation"]
        totals = rec["totals"]
        self.assertEqual((totals["expected_cents"], totals["billed_cents"]), (expected, billed))
        self.assertEqual((totals["short_cents"], totals["excess_cents"]), (short, excess))
        for line in rec["lines"]:
            self.assertEqual(line["difference_cents"], line["causes_cents"]["arithmetic"])
        self.edit("rates", "47.99,12,8", "48,12,8")
        changed = self.reconciled("2026-09-09")["reconciliation"]
        self.assertEqual(changed["exception_count"], 100)
        for line in changed["lines"]:
            self.assertIn("rate", line["issues"])
            self.assertEqual(sum(line["causes_cents"].values()), line["difference_cents"])

    def test_reject_ambiguous_or_unbalanced_evidence_before_any_export(self):
        for sheet, old, new in [
            ("deliveries", "Ridge,001", "Ridge,002"),
            ("deliveries", "Fork,003", "Other,003"),
            ("deliveries", "2026-09-29", "2026-10-02"),
            ("deliveries", "2026-09-29", "2026-02-30"),
            ("deliveries", "green_short_ton,24", "tonne,24"),
            ("deliveries", "Ridge,007", "Ridge,=bad"),
            ("deliveries", "25.439", "0"),
            ("invoice_lines", "South80", "North"),
            ("invoice_lines", "Fork,F-1", "Valley,F-1"),
            ("invoice_lines", "F-1,001", "F-2,001"),
            ("invoice_lines", "R-2,005", "R-2,001"),
            ("invoice_lines", "28.998", "28.9981"),
            ("invoice_lines", "1104.10", "1104.09"),
            ("invoice_lines", "48,1152", "48,-1152"),
        ]:
            with self.subTest(sheet=sheet, value=new):
                self.reset()
                self.edit(sheet, old, new)
                self.cli("--collections", DAY, "--reconcile", "--exceptions-csv", status=2)
        self.reset()
        self.cli("--collections", DAY, "--exceptions-csv", status=2)
        self.cli("--dispatch", "--reconcile", status=2)
        self.cli("--audit", "Ridge", "--reconcile", status=2)

def exhaustive(folder, room, payments=None):
    """Price every assignment from the CSVs, independently of the flow solver."""
    def read(sheet):
        with (folder / (sheet + ".csv")).open() as stream:
            return list(csv.DictReader(stream))

    owners = {r["bid"]: r["buyer"] for r in read("buyers")}
    bids = {r["bid"]: r for r in read("bids")}
    fees = {k: int(100 * Decimal(v["fixed_cost_usd"])) for k, v in bids.items()}
    slots = {r["bid"]: int(r["slots"]) for r in read("intake")}
    grades = {(r["bid"], r["product"]): int(r["product_slots"]) for r in read("intake")}
    choices = []
    for truck in read("loads"):
        lanes = []
        for rate in read("rates"):
            mill, grade = rate["bid"], rate["product"]
            if grade != truck["product"] or not grades[mill, grade]:
                continue
            if truck["locked"] == "1" and mill != truck["current_bid"]:
                continue
            q = Decimal(truck["quantity"])
            gross, logging, haul = (round(q * Decimal(rate[k + "_usd"]) * 100)
                                    for k in ("price", "logging", "haul"))
            fee = round(gross * Decimal(bids[mill]["commission_pct"]) / 100)
            lanes.append((mill, grade, gross, gross - logging - haul - fee, truck["current_bid"] not in ("", mill)))
        choices.append(lanes)
    # Amounts independently reconciled as of 12/15, including the pending split once.
    if payments is None:
        payments = {None: 0, "PineCo": 315001, "Union": 25000}
    winners = dict.fromkeys(payments)
    count = 0
    for route in product(*choices):
        count += 1
        used, lanes, charges = {}, {}, {}
        net = moves = 0
        for mill, grade, gross, margin, moved in route:
            key = mill, grade
            used[mill] = used.get(mill, 0) + 1
            lanes[key] = lanes.get(key, 0) + 1
            if used[mill] > slots[mill] or lanes[key] > grades[key]:
                break
            buyer = owners[mill]
            charges[buyer] = charges.get(buyer, 0) + gross
            net += margin
            moves += moved
        else:
            net -= sum(fees[k] for k in used)
            gaps = {k: value - room[k] for k, value in charges.items() if value > max(0, room[k])}
            for buyer, due in payments.items():
                if gaps.keys() - {buyer} or gaps.get(buyer, 0) > due:
                    continue
                score = net, -gaps.get(buyer, 0), -moves
                if winners[buyer] is None or score > winners[buyer]:
                    winners[buyer] = score
    return count, winners


class InvoiceRevisions(Books):
    def setUp(self):
        super().setUp()
        self.original = self.screened(DAY)
        self.revisions()

    def revisions(self):
        shutil.copytree(TOOL / "reissue_example", self.folder, dirs_exist_ok=True)

    def screened(self, day):
        return json.loads(self.cli("--collections", day, "--reconcile", "--json", status=1))

    def test_posting_replaces_only_the_revised_bill_and_preserves_aging(self):
        self.assertEqual(self.screened(DAY), self.original)
        first = self.screened("2026-12-16")
        last = self.screened("2026-12-17")
        for book, gap, unmatched, due, follow, headroom in (
                (self.original, 140000, 75000, 25000, 0, 1380000),
                (first, 65000, 0, 25000, 0, 1455000),
                (last, 0, 0, 0, 90000, 1455000)):
            detail, buyer = book["reconciliation"]["by_buyer"]["Union"], book["buyers"]["Union"]
            self.assertEqual(detail["expected_cents"], 715000)
            self.assertEqual((detail["gross_gap_cents"], detail["unmatched_cents"]), (gap, unmatched))
            self.assertEqual((buyer["review_due_cents"], buyer["follow_up_cents"]), (due, follow))
            self.assertEqual((buyer["headroom_cents"], buyer["applied_cents"]), (headroom, 295000))
            self.assertEqual(buyer["exposure_cents"], 125000 + buyer["invoiced_cents"] - 295000 + gap)
        self.assertEqual(first["reconciliation"]["review_invoices"], ["F-1"])
        self.assertEqual(last["reconciliation"]["review_invoices"], [])
        self.assertEqual([r["reference"] for r in first["invoice_revisions"]], ["Fork-A"])
        self.assertEqual([(r["reference"], r["change_cents"]) for r in last["invoice_revisions"]],
                         [("Fork-A", 0), ("Fork-B", 65000)])
        self.assertEqual(last["invoices"]["F-1"]["issued"], "2026-10-15")
        self.assertEqual(last["invoices"]["F-1"]["posted"], "2026-12-17")
        self.assertEqual(self.report("2026-12-17")["invoices"], last["invoices"])
        queue = self.cli("--collections", "2026-12-17", "--reconcile", "--queue-csv", status=1)
        self.assertEqual([(r["part"], r["follow_up_usd"], r["days_late"]) for r in csv.DictReader(StringIO(queue))
                          if r["invoice"] == "F-1"], [("principal", "650.00", "32"), ("holdback", "250.00", "7")])
        self.reverse("invoices", "invoice_lines", "invoice_revisions", "invoice_revision_lines", "applications")
        self.assertEqual(self.screened("2026-12-17"), last)

    def test_new_holdback_date_and_reopened_review_exclude_cash_again(self):
        self.edit("invoice_revisions", "3650,500,2026-12-10", "3650,500,2026-12-19")
        held = self.screened("2026-12-17")
        self.assertEqual(held["invoice_revisions"][-1]["balance"]["usable_cents"], 250000)
        self.assertEqual(held["buyers"]["Union"]["follow_up_cents"], 65000)
        due = self.screened("2026-12-19")
        self.assertEqual(due["invoice_revisions"][-1]["balance"]["usable_cents"], 275000)
        self.assertEqual(due["buyers"]["Union"]["follow_up_cents"], 90000)
        # A later document can have the same total and still use the wrong rate.
        self.append("invoice_revisions", "South80,Fork,F-1,Fork-C,2026-12-20,2026-11-15,3650,500,2026-12-19,0")
        for row in (self.folder / "invoice_revision_lines.csv").read_text().splitlines():
            if "Fork-B" in row:
                self.append("invoice_revision_lines", row.replace("Fork-B", "Fork-C").replace(",56,", ",55,"))
        self.assertEqual(self.screened("2026-12-19"), due)
        suspect = self.screened("2026-12-20")
        self.assertEqual(suspect["invoice_revisions"][-1]["balance"],
                         dict(under_review=True, open_cents=90000, applied_cents=275000, usable_cents=0))
        self.assertEqual(suspect["buyers"]["Union"]["follow_up_cents"], 0)

    def test_application_cannot_use_a_future_increase_or_spend_pending_cash(self):
        self.append("receipts", "South80,Union,D4,2026-12-16,2026-12-19,,650")
        self.append("applications", "South80,D4,F-1,principal,2026-12-16,650")
        self.assertIn("over-applied on 2026-12-16", self.cli("--collections", "2026-12-19", status=2))
        self.edit("applications", "2026-12-16,650", "2026-12-17,650")
        waiting, paid = (self.screened(day)["buyers"]["Union"] for day in ("2026-12-17", "2026-12-19"))
        self.assertEqual((waiting["follow_up_cents"], waiting["pending_due_cents"]), (25000, 65000))
        self.assertEqual((paid["follow_up_cents"], paid["pending_due_cents"]), (25000, 0))
        self.assertEqual(paid["headroom_cents"] - waiting["headroom_cents"], 65000)

    def test_reduction_checks_every_day_and_respects_a_same_day_return(self):
        # The intermediate revision cuts principal to $2,499.99. A later
        # increase cannot validate the split that exceeded this amount.
        self.edit("invoice_revisions", "3000,500,", "3000,500.01,")
        for cleared in ("2026-12-02", ""):
            self.reset()
            self.edit("receipts", "2026-12-02,,3050", f"{cleared},,3050")
            self.assertIn("over-applied on 2026-12-16", self.cli("--collections", DAY, status=2))
            self.edit("receipts", ",,3050", ",2026-12-16,3050")
            account = self.screened("2026-12-16")["buyers"]["Union"]
            self.assertEqual((account["applied_cents"], account["returned_cents"]), (0, 305000))

    def test_every_replacement_requires_matching_header_and_complete_lines(self):
        for sheet, old, new in (
                ("invoice_revisions", "Fork-A,2026-12-16", "Fork-A,2026-10-15"),
                ("invoice_revisions", "2026-12-17", "2026-12-16"),
                ("invoice_revisions", "Fork-A", "Fork-B"),
                ("invoice_revisions", "Fork,F-1", "Valley,F-1"),
                ("invoice_revisions", "3650", "3650.01"),
                ("invoice_revisions", "2026-11-15", "2026-10-14"),
                ("invoice_revision_lines", "South80", "South90"),
                ("invoice_revision_lines", "Fork-B,004", "Fork-B,001"),
                ("invoice_revision_lines", "Fork-A,001", "Absent,001"),
                ("invoice_revision_lines", "Fork,F-1", "Valley,V-1"),
                ("invoice_revision_lines", "South80,Fork,F-1,Fork-B,004,Pulpwood,green_short_ton,25,30,750", ""),
                ("invoice_revision_lines", "56,1400", "56,1399.99")):
            with self.subTest(sheet=sheet, old=old, new=new):
                self.revisions()
                self.edit(sheet, old, new)
                self.cli("--collections", DAY, "--queue-csv", status=2)
        for sheet in ("invoice_revisions", "invoice_revision_lines"):
            self.revisions()
            (self.folder / (sheet + ".csv")).rename(self.folder / (sheet + ".absent"))
            self.assertIn("together", self.cli("--collections", DAY, "--queue-csv", status=2))

    def test_same_day_ticket_transfer_never_leaves_two_active_claims(self):
        self.append("invoices", "South80,Fork,F-2,2026-12-16,2026-12-31,750,0,,0")
        self.append("invoice_lines", "South80,Fork,F-2,099,Pulpwood,green_short_ton,25,30,750")
        book = self.screened("2026-12-17")
        self.assertEqual(book["reconciliation"]["review_invoices"], ["F-2"])
        self.assertEqual(self.screened(DAY), self.original)
        self.edit("invoices", "F-2,2026-12-16", "F-2,2026-12-15")
        self.assertIn("already billed", self.cli("--collections", "2026-12-17", "--reconcile", status=2))

    def test_reissue_may_add_a_later_delivery_only_after_acceptance(self):
        self.edit("deliveries", "Fork,004,2026-10-13", "Fork,004,2026-12-16")
        self.assertEqual(self.screened("2026-12-17")["reconciliation"]["review_invoices"], [])
        self.edit("deliveries", "Fork,004,2026-12-16", "Fork,004,2026-12-17")
        self.assertIn("precedes delivery", self.cli("--collections", DAY, "--reconcile", status=2))


class CreditDispatch(Books):
    def dispatch(self, day=DAY, status=0):
        return json.loads(self.cli("--dispatch", "--credit-as-of", day, "--json", status=status))

    def subset(self, *keys):
        path = self.folder / "loads.csv"
        header, *lines = path.read_text().splitlines()
        path.write_text(header + "\n" + "".join(r + "\n" for r in lines if r.split(",")[1] in keys))

    def verify(self, pine, union):
        room = {"PineCo": pine, "Union": union}
        examined, expected = exhaustive(self.folder, room)
        report = self.dispatch(status=int(expected[None] is None))
        for buyer, score in expected.items():
            plan = report["collections"][buyer]["plan"] if buyer else report["optimal"]
            if score is None:
                self.assertFalse(plan["feasible"])
                self.assertIsNone(plan["net_cents"])
                self.assertNotIn("lines", plan)
                continue
            self.assertTrue(plan["feasible"])
            self.assertEqual((plan["net_cents"], -plan["collection_cents"], -len(plan["changed_loads"])),
                             score, buyer)
            self.assertEqual(len(plan["lines"]), report["loads"])
            for owner, cap in room.items():
                gross = sum(r["gross_cents"] for r in plan["lines"] if report["buyer_by_bid"][r["bid"]] == owner)
                self.assertEqual(plan["gross_by_buyer_cents"].get(owner, 0), gross)
                self.assertLessEqual(gross, max(0, cap + (plan["collection_cents"] if buyer == owner else 0)))
        return examined

    def test_all_157464_grade_eligible_routes(self):
        self.assertEqual(self.verify(599999, 1520000), 157464)

    def test_small_markets_changing_prices_limits_and_commitments(self):
        for i, (pine, union) in enumerate(product((0, 180000, 354000, 500000), (210000, 350000, 612000))):
            with self.subTest(pine=pine, union=union):
                self.reset()
                self.subset("T01", "T03", "T05", "T06", "T08", "T10")
                self.edit("buyers", "10000,0", f"{4000 + pine // 100}.01,0")
                self.edit("buyers", "20000,1250", f"{4800 + union // 100},1250")
                self.edit("rates", "72,13,8", f"{60 + i}.03,13,8.19")
                self.edit("intake", "Fork,6,", f"Fork,{i % 3 + 1},")
                if i % 2:
                    self.edit("loads", "24,Fork,0", "24,Fork,1")
                self.verify(pine, union)

    def test_payment_clears_and_returns_with_one_load_at_stake(self):
        before = self.dispatch()
        case = before["collections"]["PineCo"]
        self.assertEqual(before["optimal"]["net_cents"], 878080)
        self.assertEqual(before["improvement_cents"], 101440)
        self.assertEqual(case["gain_cents"], 39200)
        self.assertEqual(case["plan"]["collection_cents"], 136921)
        self.assertEqual(case["pending_receipts_cents"], {"B-2": 136921})
        self.assertEqual(case["beyond_pending_cents"], 0)
        self.assertEqual(case["reroutes"], [dict(load="T06", from_bid="Fork", to_bid="Ridge")])
        self.assertEqual(before["collections"]["Union"]["gain_cents"], 0)
        paid = self.dispatch("2026-12-16")
        self.assertEqual(paid["optimal"]["lines"], case["plan"]["lines"])
        self.assertEqual(paid["optimal"]["net_cents"], 917280)
        self.assertEqual(paid["collections"]["PineCo"]["plan"]["collection_cents"], 0)
        returned = self.dispatch("2026-12-18")
        self.assertEqual(returned["optimal"], before["optimal"])
        self.assertEqual(returned["collections"]["PineCo"]["pending_receipts_cents"], {})
        self.assertEqual(returned["collections"]["PineCo"]["beyond_pending_cents"], 136921)
        for sheet in ("applications", "receipts"):
            self.edit(sheet, "1369.21", "1369.20")
        short = self.dispatch("2026-12-16")
        self.assertLess(short["optimal"]["net_cents"], 917280)
        self.assertEqual(short["collections"]["PineCo"]["plan"]["collection_cents"], 1)

    def test_pending_receipt_counts_only_due_splits_toward_the_shortfall(self):
        self.edit("applications", "1369.21", "1000")
        self.append("applications", "South80,B-2,R-1,holdback,2026-12-14,300")
        self.append("applications", "South80,B-2,R-2,principal,2026-12-15,50")
        case = self.dispatch()["collections"]["PineCo"]
        self.assertEqual(case["pending_receipts_cents"], {"B-2": 105000})
        self.assertEqual(case["beyond_pending_cents"], 31921)
        text = self.cli("--dispatch", "--credit-as-of", DAY)
        self.assertIn("Check B-2  |  pending against due invoices $1,050.00", text)
        self.assertIn("Gap beyond pending amounts on due items $319.21", text)
        self.assertIn("Check $100.00 in unapplied receipts", text)

    def test_shared_buyer_can_block_a_batch_and_only_one_payment_releases_it(self):
        self.subset("T05", "T10")
        self.edit("loads", ",0\n", ",1\n")
        # Fork $1,344 and Valley $900 each fit individually. The buyer has $2,100.
        self.edit("buyers", "20000,1250", "6900,1250")
        report = self.dispatch(status=1)
        self.assertIsNone(report["improvement_cents"])
        self.assertIsNone(report["current"]["net_cents"])
        self.assertIn("Union needs $144.00", report["current"]["violations"][0])
        self.assertFalse(report["collections"]["PineCo"]["plan"]["feasible"])
        case = report["collections"]["Union"]
        self.assertEqual(case["plan"]["collection_cents"], 14400)
        self.assertIsNone(case["gain_cents"])
        self.assertEqual(case["plan"]["gross_by_buyer_cents"], {"Union": 224400})
        self.assertIn("No complete dispatch", self.cli("--dispatch", "--credit-as-of", DAY, "--dispatch-csv", status=1))
        self.edit("buyers", "6900,1250", "6793.99,1250")
        self.assertFalse(self.dispatch(status=1)["collections"]["Union"]["plan"]["feasible"])

    def test_payment_must_cover_prior_excess_and_cannot_use_hold_or_dispute(self):
        self.subset("T05")
        self.edit("loads", "24,Fork,0", "24,Ridge,1")
        self.edit("buyers", "10000,0", "2578,0")
        plan = self.dispatch(status=1)["collections"]["PineCo"]["plan"]
        self.assertEqual(plan["collection_cents"], 315001)
        self.edit("buyers", "2578,0", "2577.99,0")
        self.assertFalse(self.dispatch(status=1)["collections"]["PineCo"]["plan"]["feasible"])
        self.edit("loads", "24,Ridge,1", "24,Ridge,0")
        report = self.dispatch()
        self.assertIsNone(report["improvement_cents"])
        self.assertNotIn("PineCo", report["optimal"]["gross_by_buyer_cents"])

    def test_same_net_prefers_smaller_payment_even_if_a_truck_must_move(self):
        self.subset("T05")
        self.edit("loads", "24,Fork,0", "24,Ridge,0")
        self.edit("buyers", "10000,0", "5000,0")
        self.edit("rates", "72,13,8", "56,13,8")
        self.edit("bids", ",200,2", ",180,2")
        self.verify(99999, 1520000)
        case = self.dispatch()["collections"]["PineCo"]
        self.assertEqual(case["plan"]["collection_cents"], 0)
        self.assertEqual(case["plan"]["changed_loads"], ["T05"])
        self.assertEqual(case["gain_cents"], 0)

    def test_csv_exports_only_current_credit_and_is_stable(self):
        args = ("--dispatch", "--credit-as-of", DAY, "--dispatch-csv")
        csv_text = self.cli(*args)
        records = list(csv.DictReader(StringIO(csv_text)))
        self.assertEqual(len(records), 12)
        self.assertEqual({r["credit_as_of"] for r in records}, {DAY})
        self.assertEqual([r["buyer"] for r in records if r["load"] == "T06"], ["Union"])
        self.assertEqual(sum(Decimal(r["net_usd"]) for r in records), Decimal("8780.80"))
        before = self.dispatch()
        self.reverse("loads", "intake", "rates", "buyers", "bids", "receipts", "applications")
        self.assertEqual(self.cli(*args), csv_text)
        self.assertEqual(self.dispatch(), before)
        for flag in ("--closed", "--extra-slot"):
            self.cli(*args, flag, "Ridge", status=2)
        self.cli("--credit-as-of", DAY, "--cash", "1000", status=2)
        self.edit("buyers", "South80,Ridge,PineCo,10000,0\n", "")
        self.edit("invoices", ",Ridge,", ",Fork,")
        self.edit("receipts", ",PineCo,", ",Union,")
        self.assertIn("coverage", self.cli(*args, status=2))

    def test_120_trucks_under_a_binding_credit_limit(self):
        self.edit("buyers", "10000,0", "58000.01,0")
        self.edit("buyers", "20000,1250", "205000,1250")
        for mill, slots in (("Fork", 6), ("Valley", 7), ("Ridge", 4)):
            self.edit("intake", f"{mill},{slots},", f"{mill},120,")
        for limit in (3, 5):
            self.edit("intake", f"Sawlog,green_short_ton,{limit}\n", "Sawlog,green_short_ton,120\n")
        path = self.folder / "loads.csv"
        header = path.read_text().splitlines()[0]
        path.write_text(header + "\n" + "".join(
            f"South80,T{i:03},Sawlog,green_short_ton,25,Fork,0\n" for i in range(120)))
        report = self.dispatch()
        plan = report["optimal"]
        self.assertEqual(plan["by_mill"]["Ridge"]["loads"], 30)
        self.assertEqual(plan["by_mill"]["Fork"]["loads"], 90)
        self.assertEqual(plan["net_cents"], 30 * 123900 + 90 * 84700 - 38000)
        self.assertEqual(report["improvement_cents"], 1156000)
        case = report["collections"]["PineCo"]
        self.assertEqual(case["plan"]["collection_cents"], 180000)
        self.assertEqual(case["beyond_pending_cents"], 43079)
        self.assertEqual(case["gain_cents"], 39200)
        self.assertEqual(len(case["reroutes"]), 1)

    def test_interchangeable_trucks_share_credit_across_different_mills(self):
        # Same dimensions and prior destination, separate mills with common credit.
        # The last truck has the same grade but a binding commitment, so cannot swap.
        self.subset("T06")
        for i in range(6):
            self.append("loads", f"South80,W{i},Sawlog,green_short_ton,25,Fork,{int(i == 5)}")
        self.edit("rates", "56,13,8", "79,13,8")
        self.edit("rates", "60,13,14", "84,13,14")
        self.edit("buyers", "20000,1250", "12700,1250")
        self.edit("buyers", "10000,0", "11200.01,0")
        self.edit("intake", "Fork,6,", "Fork,2,")
        self.assertEqual(self.verify(720000, 790000), 729)
        report = self.dispatch()
        self.assertEqual(report["optimal"]["by_mill"]["Ridge"]["loads"], 4)
        self.assertEqual(report["collections"]["Union"]["plan"]["collection_cents"], 25000)
        self.assertEqual(report["committed"], {"W5": "Fork"})

    def test_physical_shortage_has_no_credit_solution(self):
        self.edit("intake", "Valley,7,", "Valley,1,")
        report = self.dispatch(status=1)
        self.assertEqual(report["optimal"]["max_loads"], 11)
        self.assertIsNone(report["net_before_credit_cents"])
        for case in report["collections"].values():
            self.assertIsNone(case["gain_cents"])
            self.assertFalse(case["plan"]["feasible"])


class ReconciledDispatch(Books):
    def plan(self, day=DAY, status=0):
        return json.loads(self.cli("--dispatch", "--credit-as-of", day, "--reconcile", "--json", status=status))

    def test_exhaustive_routes_for_today_pending_only_and_additional_collection(self):
        # Independently subtract the two missing tickets and the sale grade error.
        available = {"PineCo": 1000000 - 400001 - 172800, "Union": 2000000 - 480000 - 75000 - 65000}
        report = self.plan()
        self.assertIsNone(report["improvement_cents"])
        self.assertEqual(report["current"]["violations"], ["PineCo needs $588.01 more credit"])
        self.assertEqual(set(report["collections"]), {"PineCo"})
        case = report["collections"]["PineCo"]
        for due, plan in [(136921, case["pending_only"]), (315001, case["plan"])]:
            count, scores = exhaustive(self.folder, available, {None: 0, "PineCo": due})
            self.assertEqual(count, 157464)
            for buyer, route in [(None, report["optimal"]), ("PineCo", plan)]:
                self.assertEqual(scores[buyer], (route["net_cents"], -route["collection_cents"],
                                                  -len(route["changed_loads"])))
                for owner, cap in available.items():
                    gross = sum(r["gross_cents"] for r in route["lines"] if report["buyer_by_bid"][r["bid"]] == owner)
                    self.assertLessEqual(gross, cap + (route["collection_cents"] if owner == buyer else 0))
        self.assertEqual(report["optimal"]["net_cents"], 833496)
        self.assertEqual(case["pending_only"]["net_cents"], 878080)
        self.assertEqual(case["pending_gain_cents"], 44584)
        self.assertEqual(case["plan"]["net_cents"], 917280)
        self.assertEqual(case["gain_after_pending_cents"], 39200)
        self.assertEqual(case["gain_cents"], 83784)
        self.assertEqual(case["plan"]["collection_cents"], 309721)
        self.assertEqual([r["load"] for r in case["reroutes"]], ["T05", "T06", "T08"])

    def test_pay_exact_parts_then_withhold_a_penny(self):
        case = self.plan()["collections"]["PineCo"]
        self.assertEqual(case["pending_receipts_cents"], {"B-2": 136921})
        self.assertEqual(case["beyond_pending_cents"], 172800)
        self.assertEqual([(p["invoice"], p["part"], p["cents"]) for p in case["collection_parts"]],
                         [("R-1", "principal", 38080), ("R-2", "principal", 134720)])
        self.assertEqual(self.plan("2026-12-16")["optimal"]["lines"], case["pending_only"]["lines"])
        self.append("receipts", "South80,PineCo,B-4,2026-12-16,2026-12-16,,1728")
        for p in case["collection_parts"]:
            self.append("applications", f"South80,B-4,{p['invoice']},{p['part']},2026-12-16,{Decimal(p['cents'])/100}")
        paid = self.plan("2026-12-16")
        self.assertEqual(paid["optimal"]["lines"], case["plan"]["lines"])
        self.assertEqual(paid["buyers"]["PineCo"]["delivery_reserve_cents"], 172800)
        self.edit("applications", "2026-12-16,1347.2", "2026-12-16,1347.19")
        short = self.plan("2026-12-16")
        self.assertEqual(short["buyers"]["PineCo"]["unapplied_cents"], 1)
        self.assertLess(short["optimal"]["net_cents"], 917280)
        self.assertEqual(short["collections"]["PineCo"]["collection_parts"][0]["cents"], 1)

    def test_billing_moves_exposure_then_clearance_and_return_replay(self):
        before = self.plan("2026-12-18")
        self.append("invoices", "South80,Ridge,R-3,2026-12-19,2026-12-20,1728,0,,0")
        self.append("invoice_lines", "South80,Ridge,R-3,007,Sawlog,green_short_ton,24,72,1728")
        self.append("receipts", "South80,PineCo,B-4,2026-12-19,2026-12-20,2026-12-21,1728")
        self.append("applications", "South80,B-4,R-3,principal,2026-12-19,1728")
        self.assertEqual(self.plan("2026-12-18"), before)
        for day, reserve, booked, room, net in [
            ("2026-12-18", 172800, 400001, 427199, 833496),
            ("2026-12-19", 0, 572801, 427199, 833496),
            ("2026-12-20", 0, 400001, 599999, 878080),
            ("2026-12-21", 0, 572801, 427199, 833496),
        ]:
            with self.subTest(day=day):
                result = self.plan(day)
                a = result["buyers"]["PineCo"]
                self.assertEqual(a["book_exposure_cents"], booked)
                self.assertEqual(a["delivery_reserve_cents"], reserve)
                self.assertEqual(a["exposure_cents"], booked + reserve)
                self.assertEqual(a["headroom_cents"], room)
                self.assertEqual(result["optimal"]["net_cents"], net)
                book = json.loads(self.cli("--collections", day, "--reconcile", "--json", status=1))
                self.assertEqual(book["buyers"], result["buyers"])

    def test_mismatched_invoice_cannot_release_conditional_credit(self):
        # No change in invoice total, but the stated unit price contradicts the terms.
        self.edit("invoice_lines", "24,72,1728", "24,71,1728")
        report = self.plan()
        case = report["collections"]["PineCo"]
        self.assertEqual(case["due_cents"], 140000)
        self.assertEqual(case["pending_receipts_cents"], {})
        self.assertNotIn("pending_only", case)
        self.assertEqual([r["invoice"] for r in case["collection_parts"]], ["R-2"])
        self.assertEqual(case["plan"]["net_cents"], 878080)
        self.assertNotIn("Union", report["collections"])
        self.edit("invoice_lines", "28.9,31,895.90", "28.9,32,895.90")
        self.assertFalse(self.plan()["collections"])

    def test_shared_room_no_netting_and_no_false_rescue(self):
        path = self.folder / "loads.csv"
        header, *lines = path.read_text().splitlines()
        path.write_text(header + "\n" + "".join(row[:-1] + "1\n" for row in lines if row.split(",")[1] in {"T05", "T10"}))
        # Both loads individually fit. Combined $2,244 is one cent over Union's room.
        self.edit("buyers", "20000,1250", "8443.99,1250")
        failed = self.plan(status=1)
        self.assertIsNone(failed["optimal"]["net_cents"])
        self.assertNotIn("Union", failed["collections"])
        self.assertFalse(failed["collections"]["PineCo"]["plan"]["feasible"])
        self.assertEqual(failed["buyers"]["Union"]["delivery_reserve_cents"], 140000)
        args = ("--dispatch", "--credit-as-of", DAY, "--reconcile", "--dispatch-csv")
        self.cli(*args, status=1)
        self.edit("buyers", "8443.99,1250", "8444,1250")
        rows = list(csv.DictReader(StringIO(self.cli(*args))))
        self.assertEqual([(r["load"], r["bid"], r["buyer"]) for r in rows],
                         [("T05", "Fork", "Union"), ("T10", "Valley", "Union")])
        self.assertEqual({r["credit_basis"] for r in rows}, {"invoices_plus_ticket_reserve"})
        self.assertEqual(sum(Decimal(r["gross_usd"]) for r in rows), 2244)
        self.edit("invoice_lines", "30,750", "30,751")
        self.cli(*args, status=2)
        self.cli("--dispatch", "--credit-as-of", DAY, "--reconcile", "--exceptions-csv", status=2)

    def test_pending_only_can_fail_and_no_gain_is_stated_for_an_infeasible_batch(self):
        self.edit("loads", ",0\n", ",1\n")
        self.edit("buyers", "10000,0", "9000,0")
        case = self.plan(status=1)["collections"]["PineCo"]
        self.assertFalse(case["pending_only"]["feasible"])
        self.assertIsNone(case["gain_cents"])
        self.assertIsNone(case["pending_gain_cents"])
        self.assertIsNone(case["gain_after_pending_cents"])
        self.assertEqual(case["plan"]["collection_cents"], 158801)
        self.assertEqual(case["collection_parts"][0]["cents"], 21880)
        self.edit("buyers", "9000,0", "10000,0")
        case = self.plan(status=1)["collections"]["PineCo"]
        self.assertTrue(case["pending_only"]["feasible"])
        self.assertEqual(case["plan"]["collection_cents"], 58801)
        self.assertFalse(case["collection_parts"])
        self.assertIsNone(case["gain_cents"])

    def test_export_today_and_replan_after_payment(self):
        def export(day):
            raw = self.cli("--dispatch", "--credit-as-of", day, "--reconcile", "--dispatch-csv")
            return list(csv.DictReader(StringIO(raw)))

        now = export(DAY)
        posted = export("2026-12-16")
        self.assertEqual(len(now), 12)
        self.assertEqual(sum(Decimal(r["net_usd"]) for r in now), Decimal("8334.96"))
        self.assertEqual(sum(Decimal(r["net_usd"]) for r in posted), Decimal("8780.80"))
        self.assertEqual([r["load"] for r in now if r["bid"] == "Ridge"], ["T07", "T09"])
        self.assertEqual([r["load"] for r in posted if r["bid"] == "Ridge"], ["T07", "T08", "T09"])
        self.reverse("deliveries", "invoice_lines", "loads", "invoices", "applications")
        self.assertEqual(export(DAY), now)

if __name__ == "__main__":
    unittest.main()
