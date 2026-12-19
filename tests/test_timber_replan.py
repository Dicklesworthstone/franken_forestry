"""Exercise dated remaining intake through the public timber planner."""

from collections import Counter
import csv
from decimal import Decimal
import io
import itertools
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


TOOL = Path(__file__).resolve().parents[1] / "tools/timber_sale"
HEADER = "sale,posted,reference,bid,slots,product,unit,product_slots\n"
GRADES = ("ChipNSaw", "Sawlog", "Pulpwood")


def offer(day, ref, mill, slots, limits=(0, 0, 0)):
    return "".join(f"South80,{day},{ref},{mill},{slots},{grade},green_short_ton,{n}\n"
                   for grade, n in zip(GRADES, limits))


CLOSED = offer("2026-11-30", "R1", "Ridge", 0)


class Replan(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.sale = Path(tmp.name) / "sale"
        shutil.copytree(TOOL / "dispatch_example", self.sale)
        self.notices = self.sale / "intake_changes.csv"
        self.first = self.sale / "first.json"
        self.resume = ("--resume-from", self.first)

    def run_tool(self, *args, status=0):
        result = subprocess.run([sys.executable, "-BI", TOOL, self.sale, *args], cwd=self.sale,
                                text=True, capture_output=True, timeout=40)
        self.assertEqual(result.returncode, status, result.stderr + result.stdout[:500])
        if status == 2:
            self.assertEqual(result.stdout, "")
            self.assertNotIn("Traceback", result.stderr)
            return result.stderr
        return result.stdout

    def start(self):
        self.first.write_text(self.run_tool("--next-loads", "2026-11-28", "--budget", "3000", "--json"))
        (self.sale / "load_tickets.csv").write_text(
            "sale,load,bid,ticket\nSouth80,T02,Valley,001\nSouth80,T06,Valley,002\nSouth80,T11,Valley,003\n")

    def cli(self, *args, day="2026-11-30", budget="3000", status=0):
        funds = ("--budget", str(budget)) if budget is not None else ()
        return self.run_tool("--next-loads", day, *funds, *self.resume, *args, status=status)

    def report(self, *args, **options):
        return json.loads(self.cli(*args, "--json", **options))

    def edit(self, name, transform):
        path = self.sale / (name + ".csv")
        with path.open() as stream:
            reader = csv.DictReader(stream)
            fields, rows = reader.fieldnames, list(reader)
        with path.open("w", newline="") as stream:
            writer = csv.DictWriter(stream, fields)
            writer.writeheader()
            for row in rows:
                if updated := transform(row):
                    writer.writerow(updated)

    def test_closure_reuses_original_and_revises_only_outstanding_work(self):
        self.start()
        before = self.report()
        self.notices.write_text(HEADER + CLOSED)
        data = self.report()
        self.assertEqual(before["best"]["net_cents"], 358345)
        for key in ("completed", "original_projection_cents", "totals", "original_routes"):
            self.assertEqual(data["progress"][key], before["progress"][key])
        self.assertEqual(data["best"]["routes"], dict(T05="Fork", T07="Fork", T09="Fork", T10="Valley"))
        self.assertEqual((data["best"]["net_cents"], data["best"]["cost_cents"]), (276652, 239508))
        self.assertEqual(data["progress"]["intake_changes"][0]["prior_slots"], 4)
        self.assertIn("Ridge available for new loads  |  0 total", self.cli())
        for flag, n in (("--changes-csv", 4), ("--dispatch-csv", 9), ("--steps-csv", None)):
            rows = list(csv.DictReader(io.StringIO(self.cli(flag))))
            self.assertTrue(rows)
            if n:
                self.assertEqual(len(rows), n)
            for row in rows:
                self.assertEqual(json.loads(row["intake_references_json"]), {"Ridge": "R1"})
                self.assertNotEqual(row.get("bid"), "Ridge")
        self.assertEqual(self.cli("--max-changes", "1", "--changes-csv", status=1), "")
        self.assertEqual(len(self.report("--max-changes", "2")["progress"]["changes"]), 2)

    def test_all_19683_choices_under_the_closure_and_exact_spending_limit(self):
        self.start()
        self.notices.write_text(HEADER + CLOSED)

        def read(name):
            with (self.sale / (name + ".csv")).open() as stream:
                return list(csv.DictReader(stream))

        # Only Fork and Valley remain. Both draw on Union's $10,850 room
        # and have already served this job. All three new tickets went to Valley.
        loads = {r["load"]: r for r in read("loads") if r["load"] not in {"T02", "T06", "T11"}}
        issued = {"T04": "Fork", "T05": "Fork", "T07": "Ridge", "T09": "Ridge"}
        north = {r["load"] for r in read("load_origins") if r["tract"] == "North"}
        prices = {(r["bid"], r["product"]): r for r in read("rates")}
        rates = {r["product"]: Decimal(r["rate_usd"]) for r in read("stumpage")}
        prior = {"Sawlog": Decimal("73"), "ChipNSaw": Decimal("72.441"), "Pulpwood": Decimal("57.898")}

        def owner(added):
            return max(410000, sum(round((prior[g] + added[g]) * rates[g] * 100) for g in GRADES))

        old = owner(Counter())
        self.assertEqual(old, 440093)
        cases = []
        for choices in itertools.product((None, "Fork", "Valley"), repeat=len(loads)):
            routes = {k: v for k, v in zip(loads, choices) if v}
            count = Counter(routes.values())
            lanes = Counter((m, loads[k]["product"]) for k, m in routes.items())
            if count["Fork"] > 6 or count["Valley"] > 4 or any(lanes["Valley", g] > 2 for g in GRADES):
                continue  # Fork's per-grade limits exceed or equal the remaining load counts.
            added = Counter()
            gross = cost = 0
            for key, mill in routes.items():
                load = loads[key]
                grade, qty = load["product"], Decimal(load["quantity"])
                rate = prices[mill, grade]
                line = round(qty * Decimal(rate["price_usd"]) * 100)
                gross += line
                cost += round(Decimal(line) / 50)
                cost += sum(round(qty * Decimal(rate[f]) * 100) for f in ("logging_usd", "haul_usd"))
                if key in north:
                    added[grade] += qty
            if gross <= 1085000:
                cost += owner(added) - old
                changes = sum(issued.get(k) != routes.get(k) for k in loads)
                cases.append((changes, cost, gross - cost))
        self.assertEqual(3 ** len(loads), 19683)
        limits = [(n, 300000) for n in range(10)] + [(4, 239507), (4, 239508), (4, 239509)]
        for limit, cash in limits:
            best = max(((net, -cost) for n, cost, net in cases if n <= limit and cost <= cash), default=None)
            plan = self.report("--max-changes", str(limit), budget=Decimal(cash) / 100, status=int(best is None))["best"]
            self.assertEqual(best, (plan["net_cents"], -plan["cost_cents"]) if plan else None)

    def test_reopening_replays_previous_limits_and_detects_an_edited_notice(self):
        self.start()
        original = self.report()
        restored = offer("2026-12-01", "R2", "Ridge", 4, (4, 5, 0))
        self.notices.write_text(HEADER + restored)
        self.assertEqual(original, self.report())
        self.notices.write_text(HEADER + restored + CLOSED)
        issued = self.sale / "issued.json"
        issued.write_text(self.cli("--json", "--finance", "--max-changes", "3", "--cover-late"))
        prior = json.loads(issued.read_text())
        flags = ("--issued-from", issued)
        after = self.report(*flags, day="2026-12-01")
        self.assertEqual(after["progress"]["issued_routes"], prior["best"]["routes"])
        self.assertIn("Ridge", after["best"]["routes"].values())
        self.assertEqual([n["reference"] for n in after["progress"]["intake_changes"]], ["R1", "R2"])
        self.notices.write_text(HEADER + CLOSED.replace("R1", "changed") + restored)
        self.assertIn("does not replay", self.cli(*flags, "--changes-csv", day="2026-12-01", status=2))

    def test_same_day_scale_consumes_old_offer_and_future_reset_cannot_repair_overuse(self):
        self.edit("loads", lambda r: dict(r, product="ChipNSaw") if r["load"] == "T11" else r)
        self.start()
        first = offer("2026-11-29", "V1", "Valley", 1, (0, 0, 1))
        reopened = offer("2026-11-30", "V2", "Valley", 3, (1, 1, 1))
        self.notices.write_text(HEADER + reopened + first)
        progress = self.report()["progress"]
        self.assertIn("product changed", progress["completed"][-1]["changes"])
        self.assertEqual([n["prior_slots"] for n in progress["intake_changes"]], [5, 0])
        self.assertEqual(progress["intake"]["Valley"]["slots"], 3)
        self.assertEqual(progress["intake_changes"][0]["product_slots"]["Pulpwood"], 1)
        self.notices.write_text(HEADER + offer("2026-11-29", "V1", "Valley", 1, (0, 1, 0)) + reopened)
        self.assertIn("no remaining intake", self.cli("--dispatch-csv", status=2))

    def test_failed_trips_and_transit_use_the_correct_offer(self):
        self.start()
        (self.sale / "rejections.csv").write_text("sale,load,bid,rejected,reference,slot_used,extra_usd\n"
                                                 "South80,T05,Fork,2026-11-30,FO5,1,50\n"
                                                 "South80,T07,Fork,2026-12-01,FO7,1,1\n")
        (self.sale / "in_transit.csv").write_text("sale,load,bid\nSouth80,T09,Fork\n")
        self.notices.write_text(HEADER + offer("2026-11-30", "F1", "Fork", 2, (2, 2, 2)))
        data = self.report(day="2026-12-01")
        progress = data["progress"]
        self.assertEqual(progress["intake_changes"][0]["prior_slots"], 5)
        self.assertEqual(progress["intake"]["Fork"], dict(slots=0, product_slots=dict(ChipNSaw=2, Sawlog=0, Pulpwood=2)))
        self.assertEqual(progress["rejection_cost_cents"], 5100)
        self.assertNotIn("T09", data["best"]["routes"])
        self.assertNotIn("Fork", data["best"]["routes"].values())
        self.notices.write_text(HEADER + offer("2026-11-30", "F1", "Fork", 1, (1, 1, 1)))
        self.assertIn("no remaining intake", self.cli("--dispatch-csv", day="2026-12-01", status=2))

    def test_added_product_capacity_applies_to_pending_and_new_trucks(self):
        self.start()
        (self.sale / "in_transit.csv").write_text("sale,load,bid\nSouth80,T10,Ridge\n")
        self.assertIn("no remaining intake", self.cli("--dispatch-csv", status=2))
        self.notices.write_text(HEADER + offer("2026-11-30", "R2", "Ridge", 2, (0, 0, 2)))
        progress = self.report()["progress"]
        self.assertEqual(progress["in_transit"]["violations"], [])
        self.assertEqual(progress["intake"]["Ridge"]["product_slots"]["Pulpwood"], 1)
        self.assertEqual(progress["intake"]["Ridge"]["slots"], 1)

    def test_locked_closed_destination_cannot_be_funded(self):
        self.edit("loads", lambda r: dict(r, locked="1", current_bid="Ridge") if r["load"] == "T07" else r)
        self.start()
        self.notices.write_text(HEADER + CLOSED)
        cash = self.report("--collection-steps", "--funding-steps", status=1)
        self.assertIsNone(cash["best"])
        self.assertEqual(cash["funding"]["steps"], [])
        self.assertEqual(cash["collection_steps"]["steps"], [])
        self.assertEqual(self.cli("--finance", "--dispatch-csv", status=1), "")

    def test_reduced_offer_matches_separately_prepared_job(self):
        self.start()
        self.notices.write_text(HEADER + CLOSED + offer("2026-11-30", "F1", "Fork", 2, (2, 1, 0)))
        modes = [("--funding-steps", "--collection-steps", "--collection-cap", "PineCo", "300"),
                 ("--finance", "--cover-buyer-late", "2", "--pay-by", "30", "800", "--collect-for", "2400")]
        actual = [self.report(*mode, day="2026-12-15") for mode in modes]
        for name in ("loads", "load_origins"):
            self.edit(name, lambda r: r if r["load"] not in {"T02", "T06", "T11"} else None)
        remaining = {"Valley": (4, (2, 2, 2)), "Ridge": (0, (0, 0, 0)), "Fork": (2, (2, 1, 0))}

        def reduce(row):
            cap, limits = remaining[row["bid"]]
            return dict(row, slots=cap, product_slots=limits[GRADES.index(row["product"])])

        self.edit("intake", reduce)
        for name in ("intake_changes", "load_tickets"):
            (self.sale / (name + ".csv")).rename(self.sale / (name + ".used"))
        self.resume = ()
        for mode, outcome in zip(modes, actual):
            outcome.pop("progress")
            self.assertEqual(outcome, self.report(*mode, day="2026-12-15"))

    def test_bad_or_unanchored_offers_never_issue_a_dispatch(self):
        self.start()
        self.notices.write_text(HEADER + CLOSED)
        for mode in (("--dispatch",), ("--next-loads", "2026-12-01", "--job-cash", "20000")):
            self.run_tool(*mode, "--dispatch-csv", status=2)
        for bad in [CLOSED * 2, CLOSED.splitlines()[0], CLOSED.replace("Ridge", "Bad"),
                    CLOSED.replace("South80", "Other"), CLOSED.replace("2026-11-30", "2026-11-28"),
                    CLOSED.replace("2026-11-30", "2026-11-31"), CLOSED.replace("R1", "", 1),
                    CLOSED.replace("green_short_ton", "ton"), CLOSED.replace(",0,", ",1,", 1),
                    CLOSED.replace(",0,", ",-1,"), CLOSED.replace(",0\n", ",0.5\n"),
                    CLOSED + offer("2026-12-01", "R1", "Fork", 4), CLOSED + offer("2026-11-30", "R2", "Ridge", 1)]:
            with self.subTest(bad=bad):
                self.notices.write_text(HEADER + bad)
                self.cli("--dispatch-csv", status=2)
