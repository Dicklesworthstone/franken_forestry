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

    def enumerate_small_market(self):
        """All legal assignments at DAY. Independently price the *whole* North purchase twice."""
        loads = self.read("loads")
        mills = {r["bid"]: r["buyer"] for r in self.read("buyers")}
        exposure = {"PineCo": 572801, "Union": 620000}  # Includes unbilled accepted wood.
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
