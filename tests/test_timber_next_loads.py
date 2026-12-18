"""Exercise the public next-load command using copies of the supplied sale."""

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


TOOL = Path(__file__).resolve().parents[1] / "tools" / "timber_sale"
DAY = "2026-12-15"


def cents(amount):
    return round(Decimal(amount) * 100)


class NextLoads(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name) / "sale"
        shutil.copytree(TOOL / "dispatch_example", self.folder)

    def read(self, sheet):
        with (self.folder / (sheet + ".csv")).open(newline="") as stream:
            return list(csv.DictReader(stream))

    def write(self, sheet, rows):
        header = self.read(sheet)[0].keys()
        with (self.folder / (sheet + ".csv")).open("w", newline="") as stream:
            writer = csv.DictWriter(stream, header)
            writer.writeheader()
            writer.writerows(rows)

    def select(self, *keys):
        for name in ("loads", "load_origins"):
            self.write(name, [r for r in self.read(name) if r["load"] in keys])

    def change(self, name, match, **values):
        rows = self.read(name)
        self.assertTrue(any(match(r) for r in rows))
        for row in rows:
            if match(row):
                row.update(values)
        self.write(name, rows)

    def run_tool(self, *args, status=0):
        proc = subprocess.run([sys.executable, "-BI", str(TOOL), str(self.folder), *args],
                              cwd=self.folder, capture_output=True, text=True, timeout=20)
        self.assertEqual(proc.returncode, status, proc.stderr + proc.stdout[:600])
        if status == 2:
            self.assertEqual(proc.stdout, "")
            self.assertNotIn("Traceback", proc.stderr)
            return proc.stderr
        return proc.stdout

    def cli(self, *args, budget="3000", day=DAY, status=0):
        return self.run_tool("--next-loads", day, "--budget", str(budget), *args, status=status)

    def report(self, *args, **kwargs):
        return json.loads(self.cli("--json", *args, **kwargs))

    def enumerate_small_market(self, paid=None):
        """All legal assignments at DAY. Independently price the *whole* North purchase twice."""
        loads = self.read("loads")
        mills = {r["bid"]: r["buyer"] for r in self.read("buyers")}
        exposure = {"PineCo": 572801, "Union": 620000}  # Includes unbilled accepted wood.
        for buyer, amount in (paid or {}).items():
            exposure[buyer] -= amount
        room = {r["buyer"]: max(0, cents(r["limit_usd"]) - exposure[r["buyer"]]) for r in self.read("buyers")}
        rates = {(r["bid"], r["product"]): r for r in self.read("rates")}
        fee = {r["bid"]: Decimal(r["commission_pct"]) / 100 for r in self.read("bids")}
        intake = self.read("intake")
        origins = {r["load"]: r["tract"] for r in self.read("load_origins")}
        north = {(r["bid"], r["ticket"]) for r in self.read("origins") if r["tract"] == "North"}
        prior = Counter()
        for r in self.read("deliveries"):
            if (r["bid"], r["ticket"]) in north:
                prior[r["product"]] += Decimal(r["quantity"])
        stumpage = self.read("stumpage")

        def owner(qty):
            return max(cents(stumpage[0]["minimum_usd"]),
                       sum(cents(qty[r["product"]] * Decimal(r["rate_usd"])) for r in stumpage))

        paid = owner(prior)
        options = [[r["current_bid"]] if r["locked"] == "1" else [None, *mills] for r in loads]
        for choice in itertools.product(*options):
            gross, count, qty = Counter(), Counter(), prior.copy()
            cost = moves = 0
            routes = {}
            for r, mill in zip(loads, choice):
                if mill is None:
                    continue
                routes[r["load"]] = mill
                moves += mill != r["current_bid"]
                product, tons = r["product"], Decimal(r["quantity"])
                count[mill] += 1
                count[mill, product] += 1
                if origins[r["load"]] == "North":
                    qty[product] += tons
                rate = rates[mill, product]
                amount = cents(tons * Decimal(rate["price_usd"]))
                gross[mills[mill]] += amount
                cost += round(amount * fee[mill])  # All three mills already had setup charged at DAY.
                cost += sum(cents(tons * Decimal(rate[k])) for k in ("logging_usd", "haul_usd"))
            if any(count[r["bid"]] > int(r["slots"]) or count[r["bid"], r["product"]] > int(r["product_slots"])
                   for r in intake) or any(gross[b] > room[b] for b in room):
                continue
            cost += owner(qty) - paid
            yield (sum(gross.values()) - cost, -cost, -moves, -len(routes)), routes

    def small_market(self):
        self.select("T01", "T02", "T07", "T08", "T10", "T12")
        self.change("loads", lambda r: r["load"] == "T12", quantity="25")
        self.change("loads", lambda r: r["load"] == "T08", quantity="25.251")
        self.change("intake", lambda r: r["bid"] == "Valley", slots="1")
        self.change("intake", lambda r: r["bid"] == "Fork" and r["product"] == "ChipNSaw", product_slots="1")
        self.change("buyers", lambda r: r["buyer"] == "Union", limit_usd="9100.50")
        self.change("stumpage", lambda _: True, minimum_usd="5050.25")

    def test_maximum_and_route_comparison_by_enumeration(self):
        self.small_market()
        for locked in (False, True):
            if locked:
                self.change("loads", lambda r: r["load"] == "T01", locked="1")
            choices = list(self.enumerate_small_market())
            for budget in (600, 1350, 2700, 9000):
                with self.subTest(locked=locked, budget=budget):
                    data = self.report(budget=budget)
                    for name in ("best", "keep_destinations"):
                        possible = [(s, r) for s, r in choices if -s[1] <= budget * 100
                                    and (not s[2] or name == "best")]
                        score = max(s for s, _ in possible)
                        result = data[name]
                        self.assertEqual(score[:2], (result["net_cents"], -result["cost_cents"]))
                        self.assertIn((score, result["routes"]), possible)

    def test_shift_and_holds(self):
        result = self.cli("--json")
        data = json.loads(result)
        self.assertEqual(data["credit_room_cents"], {"PineCo": 427199, "Union": 1380000})
        self.assertEqual(data["prior_exceptions"], 13)
        self.assertEqual(data["keep_destinations"]["net_cents"], 366127)
        self.assertEqual(data["rerouting_gain_cents"], 76793)
        best = data["best"]
        self.assertEqual(best["routes"], {"T02": "Fork", "T05": "Fork", "T07": "Ridge",
                                          "T09": "Ridge", "T11": "Valley"})
        self.assertEqual((best["cost_cents"], best["net_cents"], best["projected_job_cents"]),
                         (271600, 442920, 425894))
        self.assertEqual(self.report(budget=2716)["best"], best)
        self.assertLess(self.report(budget="2715.99")["best"]["net_cents"], 442920)
        plan = list(csv.DictReader(io.StringIO(self.cli("--dispatch-csv"))))
        self.assertEqual([r["load"] for r in plan], [r["load"] for r in self.read("loads")])
        self.assertEqual({r["load"]: r["bid"] for r in plan if r["action"] == "ship"}, best["routes"])
        for r in plan:
            if r["load"] not in best["routes"]:
                self.assertEqual((r["action"], r["buyer"], r["bid"], r["cost_usd"]), ("hold", "", "", "0.00"))
        for field in ("cost", "gross", "purchase", "net", "setup", "commission", "haul", "logging"):
            self.assertEqual(sum(cents(r[field + "_usd"]) for r in plan), best[field + "_cents"])
        for name in ("loads", "load_origins", "intake", "buyers"):
            self.write(name, reversed(self.read(name)))
        self.assertEqual(self.cli("--json"), result)

    def test_replay_selected_loads_through_job_and_collections(self):
        for minimum in ("4100", "5000"):
            with self.subTest(minimum=minimum):
                self.change("stumpage", lambda _: True, minimum_usd=minimum)
                before = self.job()
                data = self.report(budget=15000)
                best = data["best"]
                if minimum == "4100":
                    self.assertEqual((len(best["routes"]), best["cost_cents"], best["purchase_cents"],
                                      best["net_cents"]), (11, 864982, 280400, 519888))
                    self.assertNotIn("T06", best["routes"])
                deliveries, origins = self.read("deliveries"), self.read("origins")
                for row in best["lines"]:
                    if row["action"] == "ship":
                        ref = dict(sale=data["sale"], bid=row["bid"], ticket="N-" + row["load"])
                        deliveries.append(dict(**ref, delivered=DAY, product=row["product"], unit=row["unit"],
                                               quantity=Decimal(row["quantity_thousandths"]) / 1000))
                        origins.append(dict(**ref, tract=row["tract"]))
                self.write("deliveries", deliveries)
                self.write("origins", origins)
                after = self.job()
                job = after["job"]["totals"]
                self.assertEqual(job["contribution_cents"], best["projected_job_cents"])
                for key in ("setup", "purchase", "commission", "logging", "haul"):
                    field = key + "_cents"
                    self.assertEqual(job[field] - before["job"]["totals"][field], best[field])
                for buyer, room in data["credit_room_cents"].items():
                    self.assertEqual(after["collections"]["buyers"][buyer]["headroom_cents"],
                                     room - best["gross_by_buyer_cents"].get(buyer, 0))
                self.write("deliveries", [r for r in deliveries if not r["ticket"].startswith("N-")])
                self.write("origins", [r for r in origins if not r["ticket"].startswith("N-")])

    def job(self):
        # The example contains existing invoice, service and owner exceptions.
        return json.loads(self.run_tool("--margins", DAY, "--purchases", "--json", status=1))

    def test_locks_and_shared_buyer_credit_to_the_cent(self):
        self.assertEqual(self.report(budget=0)["best"]["routes"], {})
        self.select("T02", "T11")
        self.change("loads", lambda r: r["load"] == "T02", current_bid="Fork")
        self.change("loads", lambda _: True, locked="1")
        union = lambda r: r["buyer"] == "Union"
        self.change("buyers", union, limit_usd="8250")
        data = self.report()
        self.assertEqual(data["best"]["routes"], {"T02": "Fork", "T11": "Valley"})
        cost = data["best"]["cost_cents"]
        self.assertEqual(self.report(budget=Decimal(cost - 1) / 100, status=1)["violations"],
                         ["locked work short $0.01 cash"])
        self.change("buyers", union, limit_usd="8249.99")
        self.change("intake", lambda r: r["bid"] == "Fork", slots="0", product_slots="0")
        refused = self.report(status=1)
        self.assertIsNone(refused["best"])
        self.assertEqual(set(refused["violations"]), {"Union short $0.01 credit", "Fork short 1 slots",
                                                      "Fork short 1 ChipNSaw slots"})
        self.assertEqual(self.cli("--dispatch-csv", status=1), "")

    def test_unused_guarantee_and_setup_once(self):
        self.select("T01", "T03")
        self.change("loads", lambda _: True, locked="1")
        data = self.report(day="2026-09-15")
        best = data["best"]
        self.assertEqual((best["setup_cents"], best["purchase_cents"]), (20000, 0))
        self.assertEqual(best["lines"][1]["setup_cents"], 0)
        self.assertEqual(self.report()["best"]["purchase_cents"], 100500)

    def test_one_cent_gain_and_required_loss(self):
        self.select("T11")
        self.change("loads", lambda _: True, quantity="0.001")
        # Each charge on a tiny scale increment rounds separately.
        line = self.report(budget="0.02")["best"]["lines"][0]
        self.assertEqual((line["gross_cents"], line["haul_cents"], line["logging_cents"]), (4, 1, 1))
        self.assertEqual(line["net_cents"], 2)
        self.change("load_origins", lambda _: True, tract="North")
        self.assertEqual(self.report(budget="0.03")["best"]["net_cents"], 1)
        self.change("loads", lambda _: True, quantity="25", current_bid="Fork")
        self.change("stumpage", lambda r: r["product"] == "Pulpwood", rate_usd="22")
        self.assertEqual(self.report()["best"]["routes"], {})
        self.change("loads", lambda _: True, locked="1")
        self.assertEqual(self.report()["best"]["net_cents"], -31500)

    def test_input_failures(self):
        for args in (("--next-loads", DAY), ("--dispatch", "--budget", "1")):
            self.run_tool(*args, status=2)
        self.cli("--dispatch-csv", "--closed", "Ridge", status=2)
        self.cli(budget="-1", status=2)
        self.assertIn("signed tract", self.cli(day="2026-09-29", status=2))
        original = self.read("load_origins")
        for rows in (original[:-1], original + original[:1], [dict(original[0], sale="Other")],
                     [dict(original[0], load="Unlisted")], [dict(original[0], tract="Unknown")]):
            self.write("load_origins", rows)
            self.assertIn("load_origins.csv", self.cli(status=2))
        self.write("load_origins", original)
        self.change("loads", lambda r: r["load"] == "T01", unit="cord")
        self.assertIn("unit", self.cli(status=2))

    def test_every_funding_step_by_enumeration(self):
        self.small_market()
        for locked in (False, True):
            if locked:
                self.change("loads", lambda r: r["load"] == "T02", locked="1")
            choices = list(self.enumerate_small_market())
            data = self.report("--funding-steps", budget=1350)
            steps = data["funding"]["steps"]
            expected = []
            for cost in sorted({-s[1] for s, _ in choices}):
                score = max(s for s, _ in choices if -s[1] == cost)
                if not expected or expected[-1][0] < score[0]:
                    expected.append(score)
            self.assertEqual([(s["net_cents"], -s["cost_cents"]) for s in steps], [s[:2] for s in expected])
            for step, score in zip(steps, expected):
                self.assertIn((score, step["routes"]), choices)
                gain = score[0] - data["best"]["net_cents"]
                self.assertEqual(gain, step["gain_cents"])
                if gain > 0:
                    self.assertEqual(step["net_cents"] - step["max_fee_cents"], data["best"]["net_cents"] + 1)
                    self.assertEqual(step["net_cents"] - step["tie_fee_cents"], data["best"]["net_cents"])
                else:
                    self.assertIsNone(step["max_fee_cents"])
                    self.assertIsNone(step["tie_fee_cents"])

    def test_small_scale_every_cent(self):
        self.select("T02", "T07", "T11")
        self.change("loads", lambda _: True, quantity="0.001")
        choices = list(self.enumerate_small_market())
        for cash in range(2 + max(-s[1] for s, _ in choices)):
            expected = max(s for s, _ in choices if -s[1] <= cash)
            data = self.report("--funding-steps", budget=Decimal(cash) / 100)
            self.assertIn((expected, data["best"]["routes"]), choices)
            better = [(-s[1], s[0]) for s, _ in choices if s[0] > expected[0]]
            step = data["funding"]["next"]
            if better:
                self.assertEqual(step["cost_cents"], min(better)[0])
                self.assertEqual(step["net_cents"], max(n for c, n in better if c == min(better)[0]))
            else:
                self.assertIsNone(step)
            self.assertIsNone(data["funding"]["break_even"])

    def test_funding_boundaries_and_full_export(self):
        data = self.report("--funding-steps")
        f = data["funding"]
        self.assertEqual(f["minimum"]["cost_cents"], 0)
        self.assertEqual(f["break_even"]["routes"], {"T11": "Valley"})
        self.assertEqual(f["next"]["additional_cash_cents"], 41284)
        self.assertEqual(f["next"]["gain_cents"], 15156)
        self.assertEqual(f["best_per_dollar"]["additional_cash_cents"], 41351)
        self.assertEqual(f["best_per_dollar"]["gain_cents"], 18449)
        self.assertEqual(f["peak"]["net_cents"], 519888)
        for key, cost in (("break_even", 49300), ("next", 341284), ("best_per_dollar", 341351), ("peak", 864982)):
            self.assertEqual(f[key]["cost_cents"], cost)
            before = self.report(budget=Decimal(cost - 1) / 100)["best"]
            at = self.report(budget=Decimal(cost) / 100)["best"]
            self.assertLess(before["net_cents"], f[key]["net_cents"])
            self.assertEqual((at["routes"], at["net_cents"]), (f[key]["routes"], f[key]["net_cents"]))
        self.assertIsNone(self.report("--funding-steps", budget="8649.82")["funding"]["next"])
        rows = list(csv.DictReader(io.StringIO(self.cli("--steps-csv"))))
        self.assertEqual(len(rows), len(f["steps"]))
        for row, step in zip(rows, f["steps"]):
            self.assertEqual(row["within_budget"], str(int(step["cost_cents"] <= 300000)))
            self.assertEqual(json.loads(row["routes_json"]), step["routes"])
            for key in ("cost", "additional_cash", "net", "projected_job", "gain", "max_fee", "tie_fee"):
                value = row[key + "_usd"]
                self.assertEqual(cents(value) if value else None, step[key + "_cents"])
        self.cli("--dispatch-csv", "--funding-steps", status=2)
        self.run_tool("--dispatch", "--steps-csv", status=2)

    def test_funding_shortfall_with_and_without_physical_room(self):
        self.select("T11")
        self.change("loads", lambda _: True, locked="1")
        data = self.report("--funding-steps", budget="492.99", status=1)
        self.assertIsNone(data["best"])
        self.assertIsNone(data["funding"]["next"])
        self.assertEqual(data["funding"]["minimum"]["additional_cash_cents"], 1)
        self.assertIsNone(data["funding"]["peak"]["gain_cents"])
        rows = list(csv.DictReader(io.StringIO(self.cli("--steps-csv", budget=0, status=1))))
        self.assertEqual(len(rows), 1)
        self.assertEqual((rows[0]["within_budget"], rows[0]["gain_usd"], rows[0]["max_fee_usd"]), ("0", "", ""))
        self.change("intake", lambda r: r["bid"] == "Valley", slots="0")
        self.assertEqual(self.report("--funding-steps", status=1)["funding"]["steps"], [])
        self.assertEqual(self.cli("--steps-csv", status=1), "")

    def test_equal_contribution_prefers_least_spend(self):
        self.select("T02", "T11")
        self.change("loads", lambda r: r["load"] == "T02", quantity="0.001")
        self.change("loads", lambda r: r["load"] == "T11", quantity="0.002")
        self.change("intake", lambda r: r["bid"] != "Valley", slots="0")
        self.change("intake", lambda r: r["bid"] == "Valley", slots="1")
        self.change("rates", lambda r: r["bid"] == "Valley" and r["product"] == "Pulpwood", price_usd="25")
        steps = self.report("--funding-steps", budget=0)["funding"]["steps"]
        self.assertEqual([(s["cost_cents"], s["net_cents"]) for s in steps], [(0, 0), (2, 2)])
        self.assertEqual(steps[1]["routes"], {"T02": "Valley"})

    def test_replay_collection_steps_on_cleared_sheets(self):
        current = self.report()
        result = self.report("--collection-steps")
        options = result.pop("collection_steps")
        self.assertEqual(result, current)
        self.assertEqual(options["eligible_by_buyer_cents"], {"PineCo": 178080, "Union": 0})
        self.assertEqual(options["unapplied_by_buyer_cents"], {"PineCo": 0, "Union": 10000})
        steps = options["steps"]
        self.assertEqual((len(steps), steps[0]["collection_cents"], steps[0]["gain_cents"]),
                         (14, 41284, 15156))
        self.assertEqual((steps[-1]["collection_cents"], steps[-1]["gain_cents"]), (120721, 74906))
        self.assertEqual([t["target_cents"] for t in steps[-1]["targets"]], [38080, 82641])
        self.assertIn("gain $749.06", self.cli("--collection-steps"))
        for name in ("receipts", "applications", "loads", "invoices", "buyers"):
            self.write(name, reversed(self.read(name)))
        self.assertEqual(options, self.report("--collection-steps")["collection_steps"])
        receipts, applications = self.read("receipts"), self.read("applications")
        previous = current["best"]["net_cents"]
        for step in steps:
            self.assertGreater(step["net_cents"], previous)
            for short in (0, 1):
                links = []
                for i, t in enumerate(step["targets"]):
                    self.assertIn(t["invoice"], ("R-1", "R-2"))
                    self.assertEqual((t["buyer"], t["part"]), ("PineCo", "principal"))
                    amount = t["target_cents"] - (short if i == 0 else 0)
                    links.append(dict(sale="South80", receipt="NEW", invoice=t["invoice"], part=t["part"],
                                      applied=DAY, amount_usd=Decimal(amount) / 100))
                dollars = Decimal(step["collection_cents"] - short) / 100
                self.write("receipts", receipts + [dict(sale="South80", buyer="PineCo", receipt="NEW",
                           received=DAY, cleared=DAY, returned="", amount_usd=dollars)])
                self.write("applications", applications + links)
                replay = self.report(budget=3000 + dollars)["best"]
                if short:
                    self.assertEqual(replay["net_cents"], previous)
                else:
                    for field in ("routes", "cost_cents", "net_cents", "projected_job_cents"):
                        self.assertEqual(replay[field], step[field])
            previous = step["net_cents"]

    def test_every_cent_and_buyer_split_against_every_assignment(self):
        # A cent of old excess at PineCo and two cents free across both Union mills.
        self.select("T02", "T07", "T11")
        self.change("loads", lambda _: True, quantity="0.001")
        self.change("buyers", lambda r: r["buyer"] == "Union", limit_usd="6200.02")
        self.change("buyers", lambda r: r["buyer"] == "PineCo", limit_usd="5728")
        self.change("invoices", lambda r: r["invoice"] == "V-1", due=DAY)
        # Enumerate payments beyond the largest possible gross + excess.
        feasible = []
        for total in range(21):
            for p in range(total + 1):
                split = {"PineCo": p, "Union": total - p}
                for score, routes in self.enumerate_small_market(split):
                    if -score[1] <= total:
                        feasible.append((total, split, score, routes))
        result = self.report("--collection-steps", budget=0)
        options = result["collection_steps"]
        self.assertEqual(options["eligible_by_buyer_cents"], {"PineCo": 178080, "Union": 330000})
        previous = result["best"]["net_cents"]
        expected = []
        for total in range(21):
            score = max(s for n, _, s, _ in feasible if n == total)
            if score[0] > previous:
                expected.append((total, score))
                previous = score[0]
        self.assertTrue(expected)
        for (amount, score), step in zip(expected, options["steps"], strict=True):
            self.assertEqual((amount, *score[:2]),
                             (step["collection_cents"], step["net_cents"], -step["cost_cents"]))
            paid = Counter()
            for t in step["targets"]:
                paid[t["buyer"]] += t["target_cents"]
            self.assertIn((amount, dict(PineCo=paid["PineCo"], Union=paid["Union"]), score, step["routes"]), feasible)

    def test_collections_cannot_evade_locks_or_replace_a_real_dispatch(self):
        self.select("T02", "T11")
        self.change("loads", lambda r: r["load"] == "T02", current_bid="Fork")
        self.change("loads", lambda _: True, locked="1")
        self.change("buyers", lambda r: r["buyer"] == "Union", limit_usd="8249.99")
        blocked = self.report("--collection-steps", status=1)
        self.assertIsNone(blocked["best"])
        self.assertEqual(blocked["collection_steps"]["steps"], [])  # No use of PineCo cash as Union credit.
        self.change("invoices", lambda r: r["invoice"] == "V-1", due=DAY)
        [step] = self.report("--collection-steps", status=1)["collection_steps"]["steps"]
        self.assertEqual((step["collection_cents"], step["targets"][0]["invoice"], step["gain_cents"]),
                         (1, "V-1", None))
        self.assertEqual(step["routes"], {"T02": "Fork", "T11": "Valley"})
        self.change("intake", lambda r: r["bid"] == "Fork", slots="0")
        self.assertFalse(self.report("--collection-steps", status=1)["collection_steps"]["steps"])
        for other in ("--dispatch-csv", "--steps-csv", "--finance"):
            self.assertIn("--collection-steps", self.cli("--collection-steps", other, status=2))
        self.assertIn("--next-loads", self.run_tool("--collections", DAY, "--collection-steps", status=2))

    def test_due_dates_clearance_return_and_holdback_change_eligibility(self):
        for day, room, eligible in [(14, 427199, 38080), (15, 427199, 178080),
                                    (16, 564120, 178080), (18, 427199, 315001), (20, 427199, 365001)]:
            with self.subTest(day=day):
                report = self.report("--collection-steps", day=f"2026-12-{day}")
                self.assertEqual(report["credit_room_cents"]["PineCo"], room)
                options = report["collection_steps"]
                self.assertEqual(options["eligible_by_buyer_cents"], {"PineCo": eligible, "Union": 0})
                if day == 14:
                    self.assertFalse(options["steps"])
                else:
                    targets = options["steps"][-1]["targets"]
                    self.assertEqual(any(t["part"] == "holdback" for t in targets), day == 20)
                    self.assertTrue(all(t["target_cents"] <= t["eligible_cents"] for t in targets))

    def test_dated_shift_and_delay_protection(self):
        data = self.report("--finance")
        self.assertEqual(data["selected"], "Local")
        self.assertEqual(data["gain_over_cash_cents"], 72330)
        self.assertEqual(data["projected_job_after_finance_cents"], 498224)
        self.assertEqual(data["offers"]["Early"]["status"], "no_receipts_by_maturity")
        loan = data["offers"]["Local"]
        self.assertEqual((loan["draw_cents"], loan["interest_cents"], loan["net_cents"]), (568482, 1138, 515250))
        self.assertEqual(loan["events"][0]["principal_cents"], 50487)
        self.assertEqual(loan["events"][1]["principal_cents"], 0)
        self.assertEqual(sum(r["receipt_cents"] for r in loan["events"]), data["best"]["gross_cents"])
        self.assertEqual(data["one_day_delay"]["Valley"]["maturity_gap_cents"], 50535)
        covered = self.report("--finance", "--cover-late")
        self.assertEqual(covered["selected"], "Season")
        self.assertEqual(covered["worst_projected_job_cents"], 489701)
        self.assertEqual(covered["gain_over_cash_cents"], 63807)
        self.assertNotEqual(covered["offers"]["Local"]["routes"], loan["routes"])
        self.assertTrue(all(r["status"] == "funded" for r in covered["one_day_delay"].values()))
        rows = list(csv.DictReader(io.StringIO(self.cli("--finance", "--cover-late", "--dispatch-csv"))))
        self.assertEqual({r["facility"] for r in rows}, {"Season"})
        self.assertEqual({r["cover_late"] for r in rows}, {"1"})
        self.assertEqual({r["load"]: r["bid"] for r in rows if r["action"] == "ship"}, covered["best"]["routes"])
        self.assertEqual(sum(cents(r["before_finance_usd"]) for r in rows), 519888)
        self.assertEqual(self.report("--finance", "--cover-late", budget=15000)["selected"], "Cash")
        for sheet in ("loads", "payments", "credit"):
            self.write(sheet, reversed(self.read(sheet)))
        self.assertEqual(covered, self.report("--finance", "--cover-late"))

    def loan(self, limit="100", fee="5", maturity="10"):
        self.write("credit", [dict(sale="South80", facility="Draw", limit_usd=limit, annual_pct="0",
                                   fee_usd=fee, maturity_day=maturity)])

    def test_dated_solver_recovers_route_dominated_on_price_and_cost(self):
        self.select("T11")
        self.loan()
        # Valley earns more and costs less, but Fork alone pays by day ten.
        self.assertEqual(self.report(budget=515)["best"]["routes"], {"T11": "Valley"})
        data = self.report("--finance", budget=450)
        self.assertEqual(data["best"]["routes"], {"T11": "Fork"})
        self.assertEqual(data["offers"]["Draw"]["net_cents"], 23000)
        self.assertEqual(self.report("--finance", "--cover-late", budget=450)["selected"], "Cash")
        self.loan(maturity="11")
        self.assertEqual(self.report("--finance", "--cover-late", budget=450)["best"]["routes"], {"T11": "Fork"})

    def test_locked_draw_capacity_fee_and_deadline(self):
        self.select("T11")
        self.change("loads", lambda _: True, locked="1")
        self.loan("50", "7", "15")
        data = self.report("--finance", budget=450)
        self.assertEqual(data["offers"]["Draw"]["draw_cents"], 5000)
        self.assertEqual(data["offers"]["Cash"]["cash_gap_cents"], 4300)
        self.assertIsNone(data["gain_over_cash_cents"])
        self.assertEqual(self.cli("--finance", "--cover-late", "--dispatch-csv", budget=450, status=1), "")
        self.assertEqual(self.report("--finance", budget="6.99", status=1)["offers"]["Draw"],
                         {"status": "fee_shortfall", "cash_gap_cents": 1})
        self.loan("49.99", "7", "15")
        self.assertEqual(self.report("--finance", budget=450, status=1)["offers"]["Draw"],
                         {"status": "opening_shortfall", "cash_gap_cents": 1})
        self.loan("50", "7", "14")
        failure = self.report("--finance", budget=450, status=1)
        self.assertEqual(failure["offers"]["Draw"]["maturity_gap_cents"], 5000)
        self.assertIsNone(failure["best"])
        self.change("intake", lambda r: r["bid"] == "Valley", slots="0")
        self.assertEqual(self.report("--finance", status=1)["violations"], ["Valley short 1 slots"])

    def test_cash_tie_and_finance_inputs(self):
        self.select("T11")
        self.loan("450", "407", "16")
        result = self.report("--finance", "--cover-late", budget=450)
        self.assertEqual(result["offers"]["Draw"]["net_cents"], 0)
        self.assertEqual(result["selected"], "Cash")
        self.loan("450", "406.99", "16")
        self.assertEqual(self.report("--finance", "--cover-late", budget=450)["gain_over_cash_cents"], 1)
        self.cli("--cover-late", status=2)
        self.cli("--finance", "--steps-csv", status=2)
        self.cli("--finance", "--funding-steps", status=2)
        self.change("payments", lambda r: r["bid"] == "Ridge", share_pct="99.99")
        self.assertIn("100%", self.cli("--finance", "--dispatch-csv", status=2))
        self.assertEqual(self.report()["best"]["routes"], {"T11": "Valley"})

    def test_dated_offers_against_all_assignments(self):
        self.small_market()
        # Independently service the supplied schedules with decimal interest.
        choices = list(self.enumerate_small_market())
        rate = {(r["bid"], r["product"]): Decimal(r["price_usd"]) for r in self.read("rates")}
        loads = {r["load"]: r for r in self.read("loads")}
        cash = 135000

        def payoff(terms, score, routes, delayed):
            draw = -score[1] + cents(terms["fee_usd"]) - cash
            if -score[1] <= cash or draw > cents(terms["limit_usd"]):
                return None
            gross = Counter()
            for key, mill in routes.items():
                load = loads[key]
                gross[mill] += cents(rate[mill, load["product"]] * Decimal(load["quantity"]))
            fork = round(gross["Fork"] * Decimal("0.70"))
            receipts = [(10 + (delayed == "Fork"), fork), (15 + (delayed == "Valley"), gross["Valley"]),
                        (30 + (delayed == "Ridge"), gross["Ridge"]),
                        (45 + (delayed == "Fork"), gross["Fork"] - fork)]
            last = carry = charges = 0
            for day, payment in receipts:
                if day > int(terms["maturity_day"]) or not draw:
                    break
                if not payment:
                    continue
                interest = round(draw * Decimal(terms["annual_pct"]) * (day - last) / 36500)
                charges += interest
                available = payment - carry - interest
                carry = max(0, -available)
                draw = max(0, draw - max(available, 0))
                last = day
            if not draw:
                return score[0] - cents(terms["fee_usd"]) - charges
            return None

        for args in (("--finance",), ("--finance", "--cover-late")):
            data = self.report(*args, budget=1350)
            for terms in self.read("credit"):
                result = data["offers"][terms["facility"]]
                candidates = []
                for score, routes in choices:
                    cases = [None, *set(routes.values())] if data["cover_late"] else [None]
                    values = [payoff(terms, score, routes, late) for late in cases]
                    if None not in values:
                        candidates.append((min(values), values[0], routes))
                if candidates:
                    self.assertEqual(result["decision_net_cents"], max(c[0] for c in candidates))
                    self.assertIn((result["decision_net_cents"], result["net_cents"], result["routes"]), candidates)
                else:
                    self.assertNotEqual(result["status"], "funded")

    def test_equal_loads_and_search_limit(self):
        def repeat(count):
            for name in ("loads", "load_origins"):
                row = self.read(name)[0]
                self.write(name, [dict(row, load=f"Q{i}") for i in range(count)])
        self.change("loads", lambda _: True, current_bid="")
        repeat(100)
        result = self.report()
        self.assertIsNone(result["keep_destinations"])
        self.assertEqual(len(result["best"]["routes"]), 2)
        repeat(201)
        self.assertIn("200 proposed loads", self.cli("--dispatch-csv", status=2))


if __name__ == "__main__":
    unittest.main()
