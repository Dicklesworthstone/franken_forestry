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

    def test_fewest_changes_exact_earnings_and_one_cent_above(self):
        self.start()
        self.notices.write_text(HEADER + CLOSED)
        current = self.report("--max-changes", "1", status=1)
        for target, count in (("0", 2), ("2710.35", 2), ("2710.36", 4), ("2766.52", 4), ("2766.53", None)):
            data = self.report("--max-changes", "1", "--changes-for", target, status=1)
            goal = data.pop("change_goal")
            self.assertEqual(data, current)
            self.assertEqual(goal["first_feasible"]["max_changes"], 2)
            self.assertEqual(goal["before_first"], dict(max_changes=1, feasible=False))
            self.assertEqual(goal["unrestricted"]["decision_net_cents"], 276652)
            if count is None:
                self.assertIsNone(goal["minimum"])
                self.assertIsNone(goal["one_fewer"])
            else:
                self.assertEqual(goal["minimum"]["max_changes"], count)
                self.assertEqual(len(goal["minimum"]["changes"]), count)
                self.assertEqual(goal["one_fewer"]["max_changes"], count - 1)
                if count == 4:
                    self.assertEqual(goal["one_fewer"]["decision_net_cents"], 271035)
                else:
                    self.assertFalse(goal["one_fewer"]["feasible"])
        text = self.cli("--changes-for", "2750", "--max-changes", "1", status=1)
        self.assertIn("Fewest changes for $2,750.00  |  4", text)
        self.assertIn("One fewer change  |  $2,710.35", text)
        self.assertIn("Target out of reach", self.cli("--changes-for", "2766.53"))

    def test_financed_threshold_against_every_cap_with_payout_and_buyer_delay(self):
        self.start()
        self.notices.write_text(HEADER + CLOSED)
        terms = ("--finance", "--cover-buyer-late", "3", "--cash-by", "15", "900", "--pay-by", "46", "2000")
        reports = [self.report(*terms, "--max-changes", str(i), status=int(i < 2)) for i in range(10)]
        scores = [r["offers"][r["selected"]]["decision_net_cents"] if r["best"] else None for r in reports]
        for target in (0, 320000, 329526, 329527):
            data = self.report(*terms, "--max-changes", "3", "--changes-for", str(Decimal(target) / 100))
            goal = data.pop("change_goal")
            self.assertEqual(data, reports[3])
            expected = next((i for i, net in enumerate(scores) if net is not None and net >= target), None)
            if expected is None:
                self.assertIsNone(goal["minimum"])
                continue
            self.assertEqual(goal["minimum"]["max_changes"], expected)
            for point in (goal["minimum"], goal["one_fewer"], goal["first_feasible"], goal["unrestricted"]):
                actual = reports[point["max_changes"]]
                self.assertEqual(point["feasible"], bool(actual["best"]))
                if point["feasible"]:
                    self.assertEqual(point["facility"], actual["selected"])
                    self.assertEqual(point["changes"], actual["progress"]["changes"])
                    for name in ("routes", "decision_net_cents", "draw_cents", "fee_cents", "payouts", "cash_by"):
                        self.assertEqual(point[name], actual["offers"][actual["selected"]][name])
            if target == 320000:
                self.assertEqual(expected, 6)
                self.assertEqual(goal["one_fewer"]["decision_net_cents"], 317206)
                self.assertEqual(goal["minimum"]["scheduled_net_cents"], 329713)
                self.assertEqual(goal["minimum"]["decision_net_cents"], 329526)
                self.assertEqual(goal["minimum"]["projected_job_cents"], 312500)

    def test_return_funds_and_hypothetical_collections_stay_separate(self):
        self.start()
        self.notices.write_text(HEADER + CLOSED)
        args = ("--cover-return", "B-1", "--max-changes", "4")
        cash = self.report(*args, "--changes-for", "0.01", "--collection-steps")
        self.assertEqual(cash["budget_cents"], 0)
        self.assertEqual(cash["change_goal"]["first_feasible"]["max_changes"], 4)
        self.assertIsNone(cash["change_goal"]["minimum"])
        loan = self.report(*args, "--changes-for", "0", "--finance", "--collect-for", "100")
        self.assertEqual(loan["change_goal"]["minimum"]["routes"], {})
        self.assertEqual(loan["change_goal"]["unrestricted"]["decision_net_cents"], 0)
        impossible = self.report(*args, "--changes-for", "0", budget="2999.99", status=1)
        self.assertIsNone(impossible["change_goal"]["first_feasible"])
        self.assertFalse(impossible["change_goal"]["unrestricted"]["feasible"])

    def test_issued_plan_controls_zero_change_replay_even_with_a_different_target(self):
        self.start()
        self.notices.write_text(HEADER + CLOSED)
        issued = self.sale / "issued.json"
        initial = self.report("--max-changes", "2", "--changes-for", "2750")
        self.assertNotEqual(initial["best"]["routes"], initial["change_goal"]["minimum"]["routes"])
        issued.write_text(json.dumps(initial))
        later = self.report("--issued-from", issued, "--changes-for", "2700", day="2026-12-01")
        goal = later["change_goal"]
        self.assertEqual(goal["minimum"]["max_changes"], 0)
        self.assertEqual(goal["minimum"]["routes"], initial["best"]["routes"])
        self.assertIsNone(goal["one_fewer"])
        self.assertEqual(goal["minimum"]["changes"], [])
        initial["best"]["routes"] = initial["change_goal"]["minimum"]["routes"]
        issued.write_text(json.dumps(initial))
        self.cli("--issued-from", issued, "--changes-for", "0", day="2026-12-01", status=2)

    def test_progress_excludes_transit_and_resets_a_rejected_instruction(self):
        self.start()
        (self.sale / "rejections.csv").write_text("sale,load,bid,rejected,reference,slot_used,extra_usd\n"
                                                 "South80,T05,Fork,2026-11-30,FO5,0,50\n")
        (self.sale / "in_transit.csv").write_text("sale,load,bid\nSouth80,T04,Fork\n")
        flags = ("--job-cash", "17000", "--cash-floor", "175")
        goal = self.report(*flags, "--changes-for", "2500", budget=None)["change_goal"]
        plan = goal["minimum"]
        self.assertEqual(goal["first_feasible"]["max_changes"], 0)
        self.assertEqual(goal["unrestricted"]["max_changes"], 8)
        self.assertNotIn("T04", plan["routes"])
        self.assertNotIn("T05", goal["first_feasible"]["routes"])
        replay = self.report(*flags, "--max-changes", str(plan["max_changes"]), budget=None)
        self.assertEqual(plan["changes"], replay["progress"]["changes"])
        self.assertEqual(plan["routes"], replay["best"]["routes"])
        self.assertEqual(plan["projected_job_cents"], replay["best"]["projected_job_cents"])

    def test_impossible_payout_refuses_even_with_all_instructions_free(self):
        self.start()
        self.notices.write_text(HEADER + CLOSED)
        args = ("--finance", "--pay-by", "20", "99999", "--payout-grace", "5", "--changes-for", "0")
        data = self.report(*args, status=1)
        self.assertIsNone(data["change_goal"]["minimum"])
        self.assertIn("No change limit", self.cli(*args, status=1))

    def test_change_goal_is_a_comparison_only(self):
        self.run_tool("--next-loads", "2026-11-30", "--budget", "0", "--changes-for", "0", status=2)
        self.start()
        for flag in ("--dispatch-csv", "--changes-csv", "--progress-csv", "--steps-csv"):
            self.cli("--changes-for", "1250", flag, status=2)
        for amount in ("-1", "12.333", "1e10", "inf"):
            self.cli("--changes-for", amount, status=2)
        self.cli("--changes-for", "0", "--changes-for", "1", status=2)
