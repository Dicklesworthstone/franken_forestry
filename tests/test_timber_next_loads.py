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

    def job_funded(self, capital, *args, day=DAY, status=0):
        return json.loads(self.run_tool("--next-loads", day, "--job-cash", capital, "--json", *args, status=status))

    def original_dispatch(self, *options, day="2026-11-28",
                          links=("T02,Valley,001", "T06,Valley,002", "T11,Valley,003")):
        path = self.folder / "first.csv"
        text = self.run_tool("--next-loads", day, "--dispatch-csv", *(options or ("--budget", "3000")))
        path.write_text(text)
        (self.folder / "load_tickets.csv").write_text(
            "sale,load,bid,ticket\n" + "".join(f"South80,{link}\n" for link in links))
        return "--resume-from", str(path)

    def test_resume_matches_manually_reduced_proposal(self):
        self.assertTrue({"T02", "T11"} <= self.report()["best"]["routes"].keys())
        resume = self.original_dispatch()
        day = "2026-11-30"
        result = self.report(*resume, day=day)
        progress = result.pop("progress")
        self.assertEqual((progress["original_as_of"], progress["remaining"]), ("2026-11-28", 9))
        self.assertEqual([(r["load"], r["planned_bid"], r["ticket"], r["changes"]) for r in progress["completed"]],
                         [("T02", "Fork", "001", ["rerouted"]), ("T06", None, "002", ["originally held"]),
                          ("T11", None, "003", ["originally held"])])
        self.assertEqual(progress["intake"]["Valley"], dict(slots=4, product_slots=dict(ChipNSaw=2, Sawlog=2, Pulpwood=2)))
        self.assertEqual(progress["intake"]["Fork"]["slots"], 6)
        self.assertEqual(result["best"]["routes"], dict(T05="Fork", T07="Ridge", T09="Ridge", T10="Valley"))
        self.assertEqual((result["best"]["net_cents"], result["best"]["projected_job_cents"]), (358345, 341319))
        self.assertIn("3 delivered  |  9 remaining", self.cli(*resume, day=day))
        self.assertIn("requires --resume-from", self.cli("--dispatch-csv", status=2))
        options = [("--funding-steps", "--collection-steps", "--collection-cap", "PineCo", "900"),
                   ("--finance", "--cover-buyer-late", "2", "--cash-by", "15", "1500")]
        funded = [self.job_funded("16549.2", *resume, *opt) for opt in options]
        for data in funded:
            data.pop("progress")
        self.write("load_tickets", reversed(self.read("load_tickets")))
        self.write("first", reversed(self.read("first")))
        self.assertEqual(self.report(*resume, day=day), dict(result, progress=progress))
        exported = self.cli(*resume, "--dispatch-csv")
        (self.folder / "load_tickets.csv").rename(self.folder / "saved.csv")
        self.select(*(r["load"] for r in self.read("loads") if r["load"] not in {"T02", "T06", "T11"}))
        self.change("intake", lambda r: r["bid"] == "Valley", slots="4", product_slots="2")
        self.assertEqual(self.report(day=day), result)
        self.assertEqual(self.cli("--dispatch-csv"), exported)
        for opt, data in zip(options, funded):
            self.assertEqual(self.job_funded("16549.2", *opt), data)

    def test_resume_traces_gross_and_job_contribution_before_and_after_posting(self):
        original = self.report(day="2026-11-28")
        resume = self.original_dispatch()
        for day, posted in [("2026-11-30", False), ("2026-12-01", True)]:
            report = self.report(*resume, day=day)
            progress = report["progress"]
            expected = dict(planned_gross_cents=115000, scheduled_change_cents=-5000,
                            additional_gross_cents=240000, gross_cents=350000, short_cents=0, excess_cents=0,
                            unbilled_cents=0 if posted else 350000, billed_cents=350000 if posted else 0)
            self.assertEqual(progress["totals"], expected)
            self.assertEqual(progress["original_projection_cents"], original["best"]["projected_job_cents"])
            self.assertEqual(progress["job_change_cents"], report["job_before_cents"] - original["job_before_cents"])
            self.assertEqual((progress["job_change_cents"], progress["projection_change_cents"]), (131907, 22824))
            sheet = list(csv.DictReader(io.StringIO(self.cli(*resume, "--progress-csv", day=day))))
            self.assertEqual([(r["ticket"], r["gross_change_usd"]) for r in sheet],
                             [("001", "-50.00"), ("002", "1500.00"), ("003", "900.00")])
            for row, line in zip(sheet, progress["completed"]):
                self.assertEqual(row["invoice"], "V-1" if posted else "")
                self.assertEqual(row["billed_usd"], row["gross_usd"] if posted else "")
                self.assertEqual(row["issues"], "" if posted else "missing")
                self.assertEqual(line["billed_cents"], line["gross_cents"] if posted else None)
            text = self.cli(*resume, day=day)
            self.assertIn("Revised projection $3,413.19  |  change $228.24", text)
            self.assertIn("Billed $3,500.00" if posted else "unbilled $3,500.00", text)
        data = self.job_funded("16549.20", *resume, "--finance", "--cover-buyer-late", "2")
        self.assertEqual(data["selected"], "Local")
        progress = data["progress"]
        self.assertEqual(progress["revised_projection_cents"], data["projected_job_after_finance_cents"])
        self.assertEqual(progress["worst_change_cents"], data["worst_projected_job_cents"] - 318495)
        self.assertEqual((progress["projection_change_cents"], progress["worst_change_cents"]), (75882, 75757))

    def test_resume_zero_dollar_invoice_line_and_offsetting_excess(self):
        resume = self.original_dispatch()
        for key, gross in (("001", "0"), ("002", "2600")):
            self.change("invoice_lines", lambda r: r["bid"] == "Valley" and r["ticket"] == key, gross_usd=gross)
        report = self.report(*resume)
        progress = report["progress"]
        t = progress["totals"]
        self.assertEqual(t["gross_cents"], t["billed_cents"])
        self.assertEqual((t["unbilled_cents"], t["short_cents"], t["excess_cents"]), (0, 110000, 110000))
        lines = progress["completed"]
        self.assertEqual([r["issues"] for r in lines], [["arithmetic"], ["arithmetic"], []])
        self.assertTrue(all(r["invoice_review"] for r in lines))
        sheet = list(csv.DictReader(io.StringIO(self.cli(*resume, "--progress-csv"))))
        self.assertEqual(sheet[0]["billed_usd"], "0.00")
        self.assertEqual(sheet[0]["short_usd"], "1100.00")
        self.assertEqual(sheet[1]["excess_usd"], "1100.00")
        self.assertEqual(sheet[2]["invoice_review"], "1")
        self.assertIn("review invoice", self.cli(*resume))
        for options in [(), ("--finance",)]:
            args = ("--next-loads", DAY, "--job-cash", "0", *resume, *options)
            data = json.loads(self.run_tool(*args, "--json", status=1))
            self.assertNotIn("revised_projection_cents", data["progress"])
            self.assertEqual(self.run_tool(*args, "--dispatch-csv", status=1), "")
            self.assertEqual(self.run_tool(*args, "--progress-csv", status=1).splitlines()[1:],
                             self.cli(*resume, "--progress-csv").splitlines()[1:])

    def test_resume_no_deliveries_since_dispatch(self):
        self.assertIn("requires --resume-from", self.cli("--progress-csv", status=2))
        self.change("loads", lambda _: True, current_bid="")
        first = self.report(day="2026-12-01")
        path = self.folder / "empty.csv"
        path.write_text(self.cli("--dispatch-csv", day="2026-12-01"))
        (self.folder / "load_tickets.csv").write_text("sale,load,bid,ticket\n")
        args = ("--resume-from", str(path))
        report = self.report(*args, day="2026-12-02")
        self.assertEqual(report["best"], first["best"])
        self.assertEqual(report["progress"]["completed"], [])
        self.assertEqual(set(report["progress"]["totals"].values()), {0})
        self.assertEqual(report["progress"]["job_change_cents"], 0)
        self.assertEqual(len(self.cli(*args, "--progress-csv", day="2026-12-02").splitlines()), 1)

    def test_resume_progressive_cutoffs_locks_and_last_truck(self):
        self.select("T02", "T06", "T11")
        self.change("loads", lambda r: r["load"] != "T06", current_bid="Valley", locked="1")
        resume = self.original_dispatch("--job-cash", "20000", "--cash-floor", "500")
        links = self.read("load_tickets")
        self.write("load_tickets", links[:2])
        self.assertIn("missing new accepted ticket Valley 003", self.cli(*resume, "--dispatch-csv", status=2))
        first = self.report(*resume, day="2026-11-29")
        self.assertEqual(first["locked"], dict(T11="Valley"))
        self.assertEqual(first["best"]["routes"], first["locked"])
        self.assertEqual(self.cli(*resume, "--dispatch-csv", day="2026-11-29", budget=0, status=1), "")
        (self.folder / "partial.csv").write_text(self.cli(*resume, "--dispatch-csv", day="2026-11-29"))
        self.write("load_tickets", links)
        self.assertIn("original proposal", self.cli("--resume-from", "partial.csv", "--dispatch-csv", status=2))
        for opt in [(), ("--finance", "--cash-by", "0", "3000"), ("--funding-steps", "--collection-steps")]:
            done = self.report(*resume, *opt)
            self.assertEqual((done["locked"], done["best"]["lines"], done["best"]["cost_cents"]), ({}, [], 0))
            self.assertEqual(done["progress"]["remaining"], 0)
        self.assertEqual(len(self.cli(*resume, "--dispatch-csv").splitlines()), 1)

    def test_resume_uses_accepted_grade_scale_and_capacity(self):
        self.change("deliveries", lambda r: r["bid"] == "Valley" and r["ticket"] == "001",
                    product="Sawlog", quantity="24.875")
        resume = self.original_dispatch()
        data = self.report(*resume)
        line = data["progress"]["completed"][0]
        self.assertEqual(line["changes"], ["rerouted", "product changed", "scale changed"])
        self.assertEqual((line["product"], line["quantity_thousandths"]), ("Sawlog", 24875))
        self.assertEqual(data["progress"]["intake"]["Valley"]["product_slots"], dict(Sawlog=1, ChipNSaw=3, Pulpwood=2))
        self.assertEqual(data["job_before_cents"], self.job()["job"]["totals"]["contribution_cents"])
        self.change("intake", lambda r: r["bid"] == "Valley" and r["product"] == "Sawlog", product_slots="1")
        self.assertIn("no remaining intake", self.cli(*resume, "--dispatch-csv", status=2))
        self.change("intake", lambda r: r["bid"] == "Valley", product_slots="3", slots="2")
        self.assertIn("no remaining intake", self.cli(*resume, "--dispatch-csv", status=2))

    def test_resume_rejects_ambiguous_or_stale_links(self):
        resume = self.original_dispatch()
        links = self.read("load_tickets")
        for fields in [dict(sale="Other"), dict(load="T06"), dict(load="Other"), dict(load="T01"),
                       dict(ticket="1"), dict(ticket="002"), dict(bid="Ridge"), dict(ticket="099")]:
            with self.subTest(fields=fields):
                self.write("load_tickets", [dict(links[0], **fields), *links[1:]])
                self.cli(*resume, "--dispatch-csv", status=2)
        self.write("load_tickets", links)
        for day in ("2026-11-28", "2026-11-29"):
            self.cli(*resume, "--dispatch-csv", day=day, status=2)
        self.run_tool("--dispatch", *resume, "--dispatch-csv", status=2)
        (self.folder / "load_tickets.csv").rename(self.folder / "saved.csv")
        self.cli(*resume, "--dispatch-csv", status=2)
        self.change("loads", lambda r: r["load"] == "T02", locked="1")
        resume = self.original_dispatch()
        self.assertIn("conflicts with commitment", self.cli(*resume, "--dispatch-csv", status=2))

    def test_resume_checks_whole_original_export(self):
        resume = self.original_dispatch("--job-cash", "20000")
        rows = self.read("first")
        for fields in [dict(sale="Other"), dict(as_of="2026-11-27"), dict(load="T03"), dict(tract="North"),
                       dict(product="Pulpwood"), dict(unit="Ton"), dict(quantity="25.01"), dict(current_bid="Valley"),
                       dict(locked="1"), dict(action="bad"), dict(bid="Other"), dict(buyer="Other"),
                       dict(gross_usd="0.01"), dict(cost_usd="9999999"), dict(budget_usd="0.00")]:
            with self.subTest(fields=fields):
                self.write("first", [rows[0], dict(rows[1], **fields), *rows[2:]])
                self.cli(*resume, "--dispatch-csv", status=2)
        self.write("first", rows[:-1])
        self.cli(*resume, "--dispatch-csv", status=2)
        (self.folder / "load_tickets.csv").rename(self.folder / "saved.csv")
        resume = self.original_dispatch("--budget", "3000", "--finance")
        self.assertIn("without --finance", self.cli(*resume, "--dispatch-csv", status=2))

    def transit(self, *links):
        (self.folder / "in_transit.csv").write_text("sale,load,bid\n" + "".join(f"{s}\n" for s in links))

    def reject(self, *entries):
        (self.folder / "rejections.csv").write_text(
            "sale,load,bid,rejected,reference,slot_used,extra_usd\n" + "".join(r + "\n" for r in entries))

    def returned_truck(self):
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        issued = self.issue("road.json", *resume, "--job-cash", "16549.20")
        self.transit()
        self.reject("South80,T05,Fork,2026-12-01,FO-5,1,192")
        return resume + issued

    def test_rejection_releases_transit_and_respects_restart_cost_to_the_cent(self):
        args = self.returned_truck()
        day = "2026-12-01"
        one = (*args, "--max-changes", "1")
        below = self.job_funded("16553.44", *one, day=day)
        at = self.job_funded("16553.45", *one, day=day)
        held = self.job_funded("17000", *args, "--max-changes", "0", day=day)
        prior = json.loads(Path(args[-1]).read_text())
        for result in (below, held):
            self.assertEqual(result["best"]["routes"], prior["best"]["routes"])
            self.assertEqual(result["progress"]["changes"], [])
            self.assertEqual(result["progress"]["change_since_issue_cents"], -81312 - 19200)
        progress = at["progress"]
        self.assertEqual(progress["returned_to_landing"], ["T05"])
        self.assertEqual(progress["remaining"], 9)
        self.assertEqual([r["load"] for r in progress["completed"]], ["T02", "T06", "T11"])
        self.assertEqual(progress["totals"]["gross_cents"], prior["progress"]["totals"]["gross_cents"])
        self.assertEqual(progress["totals"]["billed_cents"], 350000)
        self.assertEqual(progress["intake"], prior["progress"]["intake"])
        self.assertNotIn("in_transit", progress)
        self.assertEqual(at["credit_room_cents"]["Union"], 1085000)
        self.assertNotIn("in_transit_reserve_cents", at["job_cash"])
        self.assertEqual(at["job_cash"]["rejection_in_work_reserve_cents"], 19200)
        self.assertEqual(at["budget_cents"], at["best"]["cost_cents"])
        self.assertEqual(at["best"], self.report(*one, day=day, budget="3255.18")["best"])
        self.assertEqual(at["best"]["projected_job_cents"], 335576)
        self.assertEqual(progress["changes"], [dict(load="T05", previous_bid=None, bid="Valley", change="start")])
        self.assertNotIn("T05", self.job_funded("16553.45", *one, "--cash-floor", "0.01", day=day)["best"]["routes"])
        export = self.cli(*one, "--changes-csv", budget="3255.18", day=day)
        change, = csv.DictReader(io.StringIO(export))
        self.assertEqual([change[k] for k in ("load", "previous_bid", "change", "bid")], ["T05", "", "start", "Valley"])
        self.assertEqual(json.loads(change["rejected_mills_json"]), ["Fork"])
        self.assertIn("T05 rejected by Fork", self.cli(*one, day=day))
        self.assertNotIn("T05", self.cli(*one, "--progress-csv", day=day))

    def test_rejection_keeps_one_expense_through_redelivery_and_scale(self):
        args = self.returned_truck()
        sent = self.issue("retry.json", *args, "--job-cash", "17000", "--max-changes", "1", day="2026-12-01")
        self.transit("South80,T05,Valley")
        args += sent
        pending = self.issue("pending.json", *args, "--job-cash", "17000", day="2026-12-02")
        args += pending
        day = "2026-12-03"
        before = self.job_funded("17000", *args, day=day)
        self.assertEqual(before["progress"]["in_transit"]["cost_cents"], 67680)
        self.assertNotIn("redelivery", before["progress"]["rejections"][0])
        self.transit()
        self.assertIn("was in transit", self.cli(*args, day=day, status=2))
        ref = dict(sale="South80", bid="Valley", ticket="004")
        self.write("deliveries", self.read("deliveries") + [dict(**ref, delivered=day, product="Sawlog",
                                                                unit="green_short_ton", quantity="24")])
        self.write("origins", self.read("origins") + [dict(**ref, tract="South")])
        self.write("load_tickets", self.read("load_tickets") + [dict(**ref, load="T05")])
        after = self.job_funded("17000", *args, day=day)
        self.assertEqual(after["job_before_cents"], before["job_before_cents"] + 144000 - 67680)
        self.assertEqual(after["progress"]["rejection_cost_cents"], 19200)
        self.assertEqual(after["progress"]["rejections"][0]["redelivery"],
                         dict(bid="Valley", ticket="004", delivered=day))
        self.assertEqual(after["progress"]["intake"], before["progress"]["intake"])
        self.assertEqual(after["progress"]["totals"]["unbilled_cents"], 144000)
        for key in ("budget_cents", "credit_room_cents", "best"):
            self.assertEqual(before[key], after[key], key)
        self.assertNotIn("T05", after["best"]["routes"])
        self.change("rejections", lambda r: True, extra_usd="192.01")
        self.assertIn("does not replay on 2026-12-01", self.cli(*args, day=day, status=2))
        self.change("origins", lambda r: r["bid"] == "Valley" and r["ticket"] == "004", tract="North")
        self.assertIn("original source tract", self.run_tool("--margins", day, "--purchases", status=2))


    def test_rejection_reconciles_one_cost_by_mill_tract_and_job(self):
        args = self.original_dispatch()
        day = "2026-12-01"

        def margins(*options):
            return self.run_tool("--margins", day, *options, status=1)

        original = json.loads(margins("--purchases", "--json"))
        self.reject("South80,T05,Fork,2026-12-01,FO-5,0,192",
                    "South80,T08,Ridge,2026-12-02,RI-8,1,14.25")
        changed = json.loads(margins("--purchases", "--json"))
        self.assertEqual(changed["collections"], original["collections"])
        self.assertEqual(changed["costs"], original["costs"])
        self.assertEqual(changed["job"]["settlement"], original["job"]["settlement"])
        for path, reserve in [(("by_mill", "Fork"), "cost_reserve_cents"), (("totals",), "cost_reserve_cents"),
                              (("job", "by_tract", "South"), "reserve_cents"), (("job", "totals"), "reserve_cents")]:
            old, new = original, changed
            for k in path:
                old, new = old[k], new[k]
            self.assertEqual(new["rejection_cents"], 19200)
            self.assertEqual(new[reserve], old[reserve] + 19200)
            self.assertEqual(new["contribution_cents"], old["contribution_cents"] - 19200)
        for flags in [("--purchases", "--tracts-csv"), ("--margins-csv",)]:
            self.assertEqual(sum(cents(r["rejection_usd"]) for r in csv.DictReader(io.StringIO(margins(*flags)))), 19200)
        self.assertIn("included extra cost $192.00", margins())
        self.assertEqual(self.report(*args, day=day)["progress"]["intake"]["Fork"]["slots"], 6)
        self.assertEqual(self.report(*args, day="2026-12-02")["progress"]["rejection_cost_cents"], 20625)
        short = self.job_funded("13298.26", *args, day=day, status=1)
        self.assertIsNone(short["best"])
        self.assertEqual(short["job_cash"]["shortfall_cents"], 1)
        self.assertEqual(self.run_tool("--next-loads", day, "--job-cash", "13298.26", *args,
                                       "--dispatch-csv", status=1), "")

    def test_rejection_respects_slot_limits_and_holds_only_the_stranded_load(self):
        args = self.returned_truck()
        self.reject("South80,T05,Valley,2026-12-03,V5,0,0", "South80,T05,Ridge,2026-12-02,R5,1,7.10",
                    "South80,T05,Fork,2026-12-01,FO-5,1,192")
        report = self.report(*args, budget=10000)
        progress = report["progress"]
        self.assertEqual(progress["rejection_cost_cents"], 19910)
        self.assertEqual(progress["intake"]["Ridge"]["slots"], 3)
        self.assertEqual(progress["intake"]["Ridge"]["product_slots"]["Sawlog"], 4)
        self.assertEqual(progress["intake"]["Valley"]["slots"], 4)
        self.assertNotIn("T05", report["best"]["routes"])
        self.assertIn("T07", report["best"]["routes"])
        rows = list(csv.DictReader(io.StringIO(self.cli(*args, "--dispatch-csv", budget=10000))))
        self.assertEqual(len(rows), 9)
        truck, = [r for r in rows if r["load"] == "T05"]
        self.assertEqual(truck["action"], "hold")
        self.assertEqual(json.loads(truck["rejected_mills_json"]), ["Fork", "Ridge", "Valley"])
        self.reject("South80,T05,Fork,2026-12-01,FO-5,1,192", "South80,T10,Ridge,2026-12-02,R10,1,10")
        self.assertIn("no remaining intake", self.cli(*args, status=2))

    def test_rejection_checks_dates_commitments_references_and_custody(self):
        args = self.returned_truck()
        trip = "South80,T05,Fork,2026-12-01,FO-5,1,192"
        self.transit("South80,T05,Fork")
        self.assertIn("was rejected by Fork", self.cli(*args, status=2))
        self.transit()
        for extra in ["South80,T07,Valley,2026-12-02,FO-5,0,3", "South80,T05,Fork,2026-12-02,F5,0,3",
                      "South80,T05,Valley,2026-12-01,V5,0,3"]:
            self.reject(trip, extra)
            self.assertIn("repeated rejection", self.cli(*args, status=2))
        for old, new in [("South80", "Other"), ("T05", "Missing"), ("Fork", "Missing"), ("FO-5", ""),
                         ("1,192", "2,192"), ("192", "-1"), ("192", "14.221"), ("12-01", "13-01")]:
            self.reject(trip.replace(old, new))
            self.cli(*args, "--dispatch-csv", status=2)
        self.reject(trip.replace("Fork", "Ridge"), trip.replace("FO-5", "FO-6").replace("12-01", "12-02"))
        self.assertIn("was in transit", self.cli(*args, status=2))
        self.reject(trip.replace("12-01", "11-28"))
        self.assertIn("after the original dispatch", self.cli(*args, status=2))
        for entry in ["T06,Fork,2026-11-29", "T06,Valley,2026-11-28", "T06,Fork,2026-11-30"]:
            self.reject("South80," + entry + ",ref,0,0")
            self.assertIn("later acceptance at a different mill", self.cli(*args, status=2))
        self.reject(trip)
        self.change("loads", lambda r: r["load"] == "T05", locked="1")
        self.assertIn("locked commitment", self.cli(*args, status=2))
        for name in ("in_transit", "load_tickets"):
            (self.folder / (name + ".csv")).rename(self.folder / (name + ".old"))
        self.assertIn("rejections.csv requires --resume-from", self.cli(status=2))
        self.assertIn("shift progress present", self.run_tool("--dispatch", status=2))

    def test_rejection_follows_borrowing_collection_delay_and_return_constraints(self):
        args = self.returned_truck()
        result = self.job_funded("17000", *args, "--finance", "--cover-buyer-late", "3", "--cover-any-return",
                                 "--collect-for", "3500", day="2026-12-01")
        self.assertEqual(result["return_cover"]["cash_reserve_cents"], 300000)
        self.assertEqual(result["budget_cents"], 70173)
        self.assertEqual(result["best"]["routes"]["T05"], "Valley")
        self.assertEqual(result["selected"], "Season")
        self.assertEqual(result["offers"]["Season"]["decision_net_cents"], 320124)
        target = result["collection_goal"]["minimum"]
        self.assertEqual(target["collection_cents"], 45601)
        self.assertEqual(target["one_cent_less"], dict(reason="buyer_credit", gap_cents=1))
        self.assertEqual(target["routes"]["T05"], "Ridge")
        for offer in result["offers"].values():
            self.assertNotEqual(offer.get("routes", {}).get("T05"), "Fork")


    def test_rejection_ends_the_original_order_even_without_a_transit_snapshot(self):
        args = self.original_dispatch()
        day = "2026-12-01"
        self.reject("South80,T05,Fork,2026-12-01,FO-5,0,0")
        prior = self.report(*args, "--max-changes", "0", day="2026-11-30")
        self.assertNotIn("rejections", prior["progress"])
        self.assertEqual(prior["best"]["routes"]["T05"], "Fork")
        held = self.report(*args, "--max-changes", "0", day=day)
        orders = held["progress"]["original_routes"].copy()
        self.assertEqual(orders.pop("T05"), "Fork")
        self.assertEqual(held["best"]["routes"], orders)
        self.assertEqual(held["progress"]["changes"], [])
        issued = self.issue("restart.json", *args, "--budget", "5000", day=day)
        restarted = json.loads(Path(issued[-1]).read_text())
        self.assertIn(restarted["best"]["routes"]["T05"], ("Ridge", "Valley"))
        later = self.report(*args, *issued, "--max-changes", "0", budget="5000", day="2026-12-02")
        self.assertEqual(later["best"]["routes"], restarted["best"]["routes"])
        self.assertEqual(later["progress"]["changes"], [])
        self.assertNotIn("returned_to_landing", later["progress"])


    def test_transit_reprices_as_scale_without_repeating_the_truck(self):
        resume = self.original_dispatch()
        day = "2026-11-30"
        opening = self.job_funded("16549.20", *resume, day=day)
        self.assertEqual(opening["best"]["routes"]["T05"], "Fork")
        self.transit("South80,T05,Fork")
        pending = self.job_funded("16549.20", *resume, day=day)
        held = pending["progress"]["in_transit"]
        self.assertEqual((held["cost_cents"], held["gross_cents"], held["net_cents"]), (53088, 134400, 81312))
        self.assertEqual((held["lines"][0]["action"], held["routes"]), ("in_transit", {"T05": "Fork"}))
        self.assertEqual(pending["job_cash"]["in_transit_reserve_cents"], 53088)
        self.assertEqual((pending["budget_cents"], pending["credit_room_cents"]["Union"]), (297005, 950600))
        self.assertEqual(pending["progress"]["intake"]["Fork"]["slots"], 5)
        self.assertEqual(pending["progress"]["intake"]["Fork"]["product_slots"]["Sawlog"], 4)
        self.assertEqual(pending["job_before_cents"], opening["job_before_cents"])
        self.assertEqual(pending["progress"]["totals"], opening["progress"]["totals"])
        self.assertEqual(pending["best"]["projected_job_cents"], opening["best"]["projected_job_cents"])
        self.assertEqual(pending["best"], self.report(*resume, day=day, budget="2970.05")["best"])
        self.assertEqual(self.report(*resume, day=day)["budget_cents"], 300000)
        self.assertIn("On the road 1  |  reserve $530.88", self.cli(*resume, day=day))
        for kind, count in [("--dispatch-csv", 8), ("--progress-csv", 3)]:
            sheet = list(csv.DictReader(io.StringIO(self.cli(*resume, kind, day=day))))
            self.assertEqual(len(sheet), count)
            self.assertNotIn("T05", {r["load"] for r in sheet})
        options = [("--funding-steps", "--collection-steps"), ("--finance", "--cover-buyer-late", "2",
                    "--cash-by", "15", "1500", "--collect-for", "3500")]
        reports = [self.job_funded("16549.20", *resume, *opt, day=day) for opt in options]
        self.transit()
        ref = dict(sale="South80", bid="Fork", ticket="005")
        self.write("deliveries", self.read("deliveries") + [dict(**ref, delivered=day, product="Sawlog",
                                                                unit="green_short_ton", quantity="24")])
        self.write("origins", self.read("origins") + [dict(**ref, tract="South")])
        self.write("load_tickets", self.read("load_tickets") + [dict(**ref, load="T05")])
        for flags, data in zip(options, reports):
            accepted = self.job_funded("16549.20", *resume, *flags, day=day)
            self.assertNotIn("in_transit", accepted["progress"])
            self.assertEqual(accepted["job_before_cents"], data["job_before_cents"] + 81312)
            self.assertEqual(accepted["job_cash"]["work_reserve_cents"], data["job_cash"]["work_reserve_cents"] + 53088)
            for name in ("budget_cents", "credit_room_cents", "best", "funding", "collection_steps", "offers",
                         "collection_goal", "projected_job_after_finance_cents", "worst_projected_job_cents"):
                self.assertEqual(accepted.get(name), data.get(name), name)
        self.change("deliveries", lambda r: r["ticket"] == "005" and r["bid"] == "Fork", quantity="23")
        lighter = self.job_funded("16549.2", *resume, day=day)
        self.assertEqual(lighter["budget_cents"], 297005 + 2212)
        self.assertEqual(lighter["credit_room_cents"]["Union"], 950600 + 5600)
        self.assertEqual(lighter["job_before_cents"], pending["job_before_cents"] + 81312 - 3388)

    def test_transit_carries_first_setup_and_stumpage_across_acceptance(self):
        original = self.cli("--dispatch-csv", day="2026-11-27")
        (self.folder / "original.csv").write_text(original)
        args = ("--resume-from", "original.csv")
        links = self.folder / "load_tickets.csv"
        links.write_text("sale,load,bid,ticket\n")
        self.transit("South80,T06,Valley", "South80,T02,Valley")
        pending = self.job_funded("16549.2", *args, day="2026-11-28")
        held = pending["progress"]["in_transit"]
        self.assertEqual([(r["load"], r["setup_cents"], r["purchase_cents"]) for r in held["lines"]],
                         [("T02", 8500, 0), ("T06", 0, 30093)])
        self.assertIsNone(held["lines"][1]["planned_bid"])
        self.assertEqual(pending["best"]["setup_cents"], 0)
        self.write("in_transit", reversed(self.read("in_transit")))
        self.assertEqual(self.job_funded("16549.2", *args, day="2026-11-28"), pending)
        self.transit()
        links.write_text("sale,load,bid,ticket\nSouth80,T02,Valley,001\nSouth80,T06,Valley,002\n")
        arrived = self.job_funded("16549.2", *args, day="2026-11-29")
        for name in ("budget_cents", "credit_room_cents", "best", "keep_destinations"):
            self.assertEqual(pending[name], arrived[name], name)

    def test_transit_shared_overage_before_collection_can_fund_locked_truck(self):
        self.select("T02", "T05", "T06", "T10", "T11")
        self.change("loads", lambda r: r["load"] == "T10", locked="1")
        self.change("buyers", lambda r: r["buyer"] == "Union", limit_usd="7543.99")
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        day = "2027-01-01"
        report = self.report(*resume, "--collection-steps", day=day, status=1)
        self.assertEqual(report["credit_room_cents"]["Union"], 0)
        self.assertEqual(report["progress"]["in_transit"]["violations"], ["Union short $0.01 credit"])
        step, = report["collection_steps"]["steps"]
        self.assertEqual(step["credit_gap_by_buyer_cents"]["Union"], 90001)
        self.assertEqual(step["routes"], {"T10": "Valley"})
        self.assertEqual(step["targets"][0]["invoice"], "V-1")
        for cap, feasible in [("900", False), ("900.01", True)]:
            args = (*resume, "--collection-cap", "Union", cap)
            options = self.report(*args, "--collection-steps", day=day, status=1)
            self.assertEqual(bool(options["collection_steps"]["steps"]), feasible)
            goal = self.report(*args, "--finance", "--collect-for", "100", day=day, status=1)
            self.assertEqual(bool(goal["collection_goal"]["minimum"]), feasible)
        self.assertEqual(self.cli(*resume, "--dispatch-csv", day=day, status=1), "")

    def test_transit_receipts_never_service_new_debt_or_release_the_floor(self):
        self.select("T02", "T05", "T06", "T07", "T11")
        self.change("loads", lambda r: r["load"] == "T07", locked="1", current_bid="Ridge")
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        self.loan("700", "35", "15")
        args = (*resume, "--finance", "--cash-floor", "500")
        # Fork pays on day 10 but that truck left earlier. Ridge pays on day 30.
        missed = self.job_funded("14615.08", *args, status=1)
        self.assertEqual(missed["budget_cents"], 3500)
        self.assertEqual(missed["offers"]["Draw"]["status"], "maturity_shortfall")
        self.loan("700", "35", "30")
        too_low = self.job_funded("14615.07", *args, status=1)
        self.assertEqual(too_low["offers"]["Draw"]["cash_gap_cents"], 1)
        funded = self.job_funded("14615.08", *args)
        self.assertEqual(funded["selected"], "Draw")
        self.assertEqual(funded["offers"]["Draw"]["gross_cents"], 187920)
        self.assertEqual(funded["best"]["routes"], {"T07": "Ridge"})
        self.assertIsNone(self.job_funded("14615.08", *args, "--cash-by", "15", "0.01", status=1)["best"])

    def test_transit_invalid_replays_withhold_dispatch(self):
        self.change("loads", lambda r: r["load"] == "T07", current_bid="Ridge", locked="1")
        resume = self.original_dispatch()
        self.transit()
        self.assertNotIn("in_transit", self.report(*resume)["progress"])
        for links in [("Other,T05,Fork",), ("South80,T02,Fork",), ("South80,T07,Fork",),
                      ("South80,T05,Mill",), ("South80,T00,Fork",), ("South80,T10,Ridge",),
                      ("South80,T05,Fork", "South80,T05,Valley")]:
            with self.subTest(links=links):
                self.transit(*links)
                self.cli(*resume, "--dispatch-csv", status=2)
        self.transit("South80,T07,Ridge")
        self.assertEqual(self.report(*resume)["locked"], {})
        self.assertIn("repeat dispatch", self.run_tool("--dispatch", "--dispatch-csv", status=2))
        (self.folder / "load_tickets.csv").rename(self.folder / "saved.csv")
        self.assertIn("in_transit.csv requires --resume-from", self.cli("--dispatch-csv", status=2))

    def issue(self, filename, *args, day="2026-11-30"):
        path = self.folder / filename
        report = self.run_tool("--next-loads", day, *args, "--json")
        path.write_text(report)
        return "--issued-from", str(path)

    def test_issued_replacement_preserves_first_audit_and_changes_only_the_latest_list(self):
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        opening = ("--job-cash", "16549.20")
        one = ("--max-changes", "1")
        first = self.issue("sent.json", *resume, *opening, *one, "--funding-steps")
        args = (*resume, *first)
        day = "2026-12-01"
        current = self.job_funded(opening[1], *args, *one, day=day)
        prior = self.job_funded(opening[1], *resume, *one, day=day)
        p = current["progress"]
        self.assertEqual(p["original_routes"], dict(T04="Fork", T07="Ridge", T09="Ridge"))
        self.assertEqual(p["issued_routes"], dict(p["original_routes"], T10="Valley"))
        self.assertEqual((p["original_projection_cents"], p["issued_projection_cents"]), (318495, 354527))
        self.assertEqual((p["revised_projection_cents"], p["change_since_issue_cents"]), (341319, -13208))
        for key in ("totals", "completed", "intake", "in_transit", "job_change_cents"):
            self.assertEqual(p[key], prior["progress"][key])
        self.assertEqual(p["changes"], [dict(load="T04", change="hold", previous_bid="Fork", bid=None)])
        # Issue the hold. One further change can now start T12.
        second = self.issue("held.json", *args, *opening, *one, day=day)
        final = ("--next-loads", "2026-12-02", *opening, *args, *second, *one)
        data = json.loads(self.run_tool(*final, "--json"))
        self.assertEqual(data["progress"]["issued_routes"], current["best"]["routes"])
        changes = list(csv.DictReader(io.StringIO(self.run_tool(*final, "--changes-csv"))))
        row, = changes
        self.assertEqual((row["original_as_of"], row["issued_as_of"]), ("2026-11-28", "2026-12-01"))
        self.assertEqual((row["load"], row["change"], row["previous_bid"], row["bid"]), ("T12", "start", "", "Valley"))
        expected = dict(current["best"]["routes"], T12="Valley")
        self.assertEqual(data["best"]["routes"], expected)
        full = list(csv.DictReader(io.StringIO(self.run_tool(*final, "--dispatch-csv"))))
        self.assertEqual({r["load"]: r["bid"] for r in full if r["bid"]}, expected)
        self.assertEqual(data["progress"]["revised_projection_cents"], 359768)
        self.assertIn("Instructions as of 2026-12-01", self.run_tool(*final))
        self.cli(*resume, *second, "--changes-csv", status=2)
        self.cli(*args, *first, "--changes-csv", status=2)
        self.cli(*args, "--dispatch-csv", day="2026-11-30", status=2)

    def test_issued_change_limit_controls_funding_collections_and_finance(self):
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        sent = self.issue("sent.json", *resume, "--job-cash", "16549.20", "--max-changes", "1")
        args = (*resume, *sent, "--max-changes", "0")
        day = "2026-12-01"
        cash = self.job_funded("16549.20", *args, "--funding-steps", "--collection-steps", day=day, status=1)
        self.assertIsNone(cash["best"])
        self.assertEqual((cash["budget_cents"], cash["funding"]["minimum"]["cost_cents"]), (291205, 294479))
        routes = cash["progress"]["issued_routes"]
        step, = cash["collection_steps"]["steps"]
        self.assertEqual((step["collection_cents"], step["routes"]), (3274, routes))
        self.assertEqual(self.cli(*args, "--dispatch-csv", budget="2944.78", day=day, status=1), "")
        self.assertEqual(self.report(*args, budget="2944.79", day=day)["best"]["routes"], routes)
        financed = self.job_funded("16549.20", *args, "--finance", "--collect-for", "2890", day=day)
        self.assertEqual((financed["selected"], financed["offers"]["Small"]["draw_cents"]), ("Small", 5274))
        self.assertEqual(financed["best"]["routes"], routes)
        self.assertEqual(financed["collection_goal"]["minimum"]["routes"], routes)
        self.assertEqual(financed["progress"]["changes"], [])
        self.assertEqual(len(self.cli(*args, "--changes-csv", day=day).splitlines()), 1)

    def test_issued_transit_must_reach_scale_or_stay_out_and_later_departures_are_excluded(self):
        resume = self.original_dispatch()
        links = self.read("load_tickets")
        self.write("load_tickets", links[:2])
        self.transit("South80,T11,Valley", "South80,T05,Fork")
        sent = self.issue("sent.json", *resume, "--budget", "3000", day="2026-11-29")
        args = (*resume, *sent)
        self.write("load_tickets", links)
        self.transit()
        self.assertIn("was in transit", self.cli(*args, "--dispatch-csv", status=2))
        self.transit("South80,T05,Valley")
        self.assertIn("was in transit", self.cli(*args, "--dispatch-csv", status=2))
        self.transit("South80,T05,Fork", "South80,T07,Ridge")
        result = self.report(*args, "--finance", "--max-changes", "0")
        progress = result["progress"]
        self.assertEqual(len(progress["completed"]), 3)
        self.assertEqual(progress["remaining"], 7)
        self.assertEqual(progress["issued_routes"], result["best"]["routes"])
        self.assertFalse(set(progress["issued_routes"]) & {"T02", "T05", "T06", "T07", "T11"})
        self.assertEqual(progress["changes"], [])
        self.assertEqual(self.cli(*args, "--progress-csv"), self.cli(*resume, "--progress-csv"))

    def test_issued_rejects_cross_sale_stale_and_incomplete_reports(self):
        resume = self.original_dispatch()
        sent = self.issue("sent.json", *resume, "--budget", "3000")
        original = Path(sent[1]).read_text()
        self.cli(*sent, "--dispatch-csv", status=2)
        self.cli(*resume, *resume, "--dispatch-csv", status=2)
        self.cli(*resume, "--issued-from", "first.csv", "--dispatch-csv", status=2)
        for change in (lambda r: r.update(sale="Other"), lambda r: r.update(budget_cents=True),
                       lambda r: r["best"]["routes"].pop("T05"), lambda r: r["best"]["lines"].pop(),
                       lambda r: r.update(progress=None), lambda r: r["progress"].update(max_changes=True),
                       lambda r: r["progress"]["completed"][0].update(ticket="002"),
                       lambda r: r["progress"].update(in_transit=dict(lines=[{"load": []}]))):
            altered = json.loads(original)
            change(altered)
            Path(sent[1]).write_text(json.dumps(altered))
            self.cli(*resume, *sent, "--dispatch-csv", status=2)
        Path(sent[1]).write_text('{"sale":"South80",' + original[1:])
        self.assertIn("duplicate JSON", self.cli(*resume, *sent, "--changes-csv", status=2))

    def test_issued_returned_receipt_requires_one_real_reroute(self):
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        issued = self.issue("cleared.json", *resume, "--budget", "9000", day="2026-12-16")
        day = "2026-12-18"
        args = (*resume, *issued)
        self.assertEqual(self.cli(*args, "--max-changes", "0", "--dispatch-csv", day=day,
                                  budget=9000, status=1), "")
        revised = self.report(*args, "--max-changes", "1", day=day, budget=9000)
        self.assertEqual(revised["progress"]["changes"],
                         [dict(load="T08", change="reroute", previous_bid="Ridge", bid="Fork")])
        self.assertEqual(revised["best"]["routes"], self.report(*resume, day=day, budget=9000)["best"]["routes"])
        self.assertEqual(revised["credit_room_cents"]["PineCo"], 427199)

    def test_issued_cash_report_matches_csv_and_can_keep_all_trucks_on_hold(self):
        initial = self.report(day="2026-11-28")
        path = self.folder / "first.json"
        path.write_text(json.dumps(initial))
        csv_resume = self.original_dispatch()
        resume = ("--resume-from", str(path))
        self.assertEqual(self.report(*resume), self.report(*csv_resume))
        issued = self.issue("holds.json", *resume, "--budget", "0")
        held = self.report(*resume, *issued, "--max-changes", "0")
        self.assertTrue(held["progress"]["original_routes"])
        self.assertEqual(held["progress"]["issued_routes"], {})
        self.assertEqual(held["best"]["routes"], {})
        self.assertEqual(held["progress"]["changes"], [])

    def test_issued_cash_payout_requires_net_budget_even_with_no_loan(self):
        first = self.report("--finance", "--pay-by", "0", "100", day="2026-11-28", budget=20000)
        self.assertEqual(first["selected"], "Cash")
        self.original_dispatch()
        path = self.folder / "payout.json"
        path.write_text(json.dumps(first))
        resume = ("--resume-from", str(path))
        self.run_tool("--next-loads", DAY, "--job-cash", "20000", *resume, "--dispatch-csv", status=2)
        prior, = self.report(*resume)["progress"]["prior_obligations"]
        self.assertEqual((prior["draw_cents"], prior["payouts"][0]["amount_cents"]), (0, 10000))
        path.write_text('{"best":null,"as_of":"2026-11-28","payout_grace":{"windows":[]}}')
        self.cli(*resume, "--dispatch-csv", status=2)

    def test_issued_financed_original_is_repriced_with_old_terms_and_new_cash(self):
        first = self.report("--finance", "--cover-late", day="2026-11-28")
        source = self.folder / "initial.json"
        source.write_text(json.dumps(first))
        cash = self.original_dispatch()
        self.transit("South80,T05,Fork")
        resume = ("--resume-from", str(source))
        report = self.report(*resume, "--finance")
        ref = self.report(*cash, "--finance")
        for key in ("budget_cents", "credit_room_cents", "offers", "best", "selected"):
            self.assertEqual(report[key], ref[key])
        p = report["progress"]
        self.assertEqual(p["original_projection_cents"], first["projected_job_after_finance_cents"])
        self.assertEqual(p["original_routes"], {k: v for k, v in first["best"]["routes"].items()
                                                if k not in {"T02", "T05", "T06", "T11"}})
        prior, = p["prior_obligations"]
        self.assertEqual((prior["facility"], prior["draw_cents"], prior["interest_cents"]), ("Local", 382884, 734))
        self.assertIn("fresh net --budget", self.run_tool("--next-loads", DAY, "--job-cash", "20000",
                                                        *resume, "--dispatch-csv", status=2))
        self.change("credit", lambda r: r["facility"] == "Local", annual_pct="7.01")
        self.assertIn("does not replay", self.cli(*resume, "--dispatch-csv", status=2))

    def test_issued_financed_revision_checks_calendar_and_preserves_only_issued_routes(self):
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        sent = self.issue("sent.json", *resume, "--job-cash", "16549.20", "--max-changes", "1")
        issued = self.issue("loan.json", *resume, *sent, "--job-cash", "16549.20", "--max-changes", "0",
                            "--finance", "--cover-buyer-late", "3", "--cover-late", "--pay-by", "16", "100",
                            "--cash-by", "30", "100", "--payout-grace", "9", "--collect-for", "2890", day="2026-12-01")
        args = (*resume, *sent, *issued)
        old = Path(issued[1]).read_text()
        report = self.report(*args, "--max-changes", "0")
        self.assertEqual(report["budget_cents"], 300000)
        self.assertEqual(report["best"]["routes"], json.loads(old)["best"]["routes"])
        prior, = report["progress"]["prior_obligations"]
        self.assertEqual(prior["payouts"], [dict(day=16, amount_cents=10000)])
        self.assertEqual((prior["draw_cents"], prior["interest_cents"]), (5274, 14))
        self.assertEqual(report["progress"]["changes"], [])
        self.run_tool("--next-loads", DAY, "--job-cash", "17000", *args, "--changes-csv", status=2)
        for change in (lambda r: r.update(best=None), lambda r: r.update(selected="Cash"),
                       lambda r: r["offers"]["Small"]["events"][0].update(interest_paid_cents=13),
                       lambda r: r["payouts"][0].update(day=17), lambda r: r.update(buyer_delay_days=366),
                       lambda r: r.update(payouts=[None]), lambda r: r["cash_by"].update(required_cents=-1)):
            altered = json.loads(old)
            change(altered)
            Path(issued[1]).write_text(json.dumps(altered))
            self.cli(*args, "--dispatch-csv", status=2)

    def test_revision_changes_reconstruct_full_dispatch(self):
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        original = dict(T04="Fork", T07="Ridge", T09="Ridge")
        for cap, changed, net in [(0, [], 271416), (1, ["T10"], 290241), (2, ["T10"], 290241),
                                  (3, ["T04", "T10", "T12"], 295482), (None, ["T04", "T10", "T12"], 295482)]:
            flags = ("--max-changes", str(cap)) if cap is not None else ()
            args = ("--next-loads", "2026-11-30", "--job-cash", "16549.20", *resume, *flags)
            data = json.loads(self.run_tool(*args, "--json"))
            self.assertEqual(data["progress"].get("max_changes"), cap)
            self.assertEqual(data["progress"]["original_routes"], original)
            self.assertEqual(data["best"]["net_cents"], net)
            sheet = list(csv.DictReader(io.StringIO(self.run_tool(*args, "--changes-csv"))))
            self.assertEqual([r["load"] for r in sheet], changed)
            rebuilt = original.copy()
            for row in sheet:
                key = row["load"]
                self.assertEqual(row["original_as_of"], "2026-11-28")
                self.assertEqual(rebuilt.pop(key, ""), row["previous_bid"])
                self.assertEqual(row["change"], "hold" if key == "T04" else "start")
                if row["bid"]:
                    rebuilt[key] = row["bid"]
            self.assertEqual(rebuilt, data["best"]["routes"])
            full = list(csv.DictReader(io.StringIO(self.run_tool(*args, "--dispatch-csv"))))
            self.assertEqual(len(full), 8)
            self.assertEqual({r["load"]: r["bid"] for r in full if r["bid"]}, rebuilt)

    def test_revision_identical_trucks_with_distinct_instructions(self):
        self.select("T05", "T07", "T02")
        self.change("loads", lambda r: r["load"] == "T07", quantity="24")
        self.change("intake", lambda r: r["bid"] == "Ridge", slots="1")
        resume = self.original_dispatch("--budget", "1200", links=(), day="2026-12-14")
        self.transit("South80,T02,Ridge")
        # T02 filled Ridge. To honor the one-change limit the first identical
        # truck must wait while the second keeps its original order.
        zero = (*resume, "--max-changes", "0")
        refused = self.report(*zero, "--funding-steps", "--collection-steps", status=1)
        self.assertEqual(refused["progress"]["original_routes"], dict(T05="Ridge", T07="Fork"))
        self.assertEqual(refused["funding"]["steps"], [])
        self.assertEqual(refused["collection_steps"]["steps"], [])
        self.assertNotIn("changes", refused["progress"])
        self.assertIn("change limit", self.cli(*zero, status=1))
        for output in ("--changes-csv", "--dispatch-csv"):
            self.assertEqual(self.cli(*zero, output, status=1), "")
        one = (*resume, "--max-changes", "1")
        kept = self.report(*one, budget=531)
        self.assertEqual(kept["best"]["routes"], {"T07": "Fork"})
        self.assertEqual(kept["progress"]["changes"], [dict(load="T05", previous_bid="Ridge", bid=None, change="hold")])
        reroute, = csv.DictReader(io.StringIO(self.cli(*one, "--changes-csv", budget=1100)))
        self.assertEqual((reroute["load"], reroute["change"], reroute["previous_bid"], reroute["bid"]),
                         ("T05", "reroute", "Ridge", "Fork"))

    def test_revision_all_assignments_and_funding_steps(self):
        self.small_market()
        resume = self.original_dispatch("--budget", "1350", links=(), day="2026-12-14")
        saved = {r["load"]: r["bid"] for r in self.read("first") if r["bid"]}
        choices = list(self.enumerate_small_market())
        for limit in (0, 1, 2, 3, 6):
            allowed = [(s, r) for s, r in choices
                       if sum(saved.get(k) != r.get(k) for k in saved.keys() | r.keys()) <= limit]
            frontier = {}
            for score, routes in allowed:
                cost = -score[1]
                frontier[cost] = max(frontier.get(cost, score), score)
            expected = []
            for cost, score in sorted(frontier.items()):
                if not expected or score[0] > expected[-1][1]:
                    expected.append((cost, score[0]))
            for budget in (0, 900, 1350, 5000):
                possible = [(s, r) for s, r in allowed if -s[1] <= budget * 100]
                result = self.report(*resume, "--max-changes", str(limit), "--funding-steps",
                                     budget=budget, status=0 if possible else 1)
                steps = result["funding"]["steps"]
                self.assertEqual([(r["cost_cents"], r["net_cents"]) for r in steps], expected)
                for row in steps:
                    self.assertIn(row["routes"], [r for s, r in allowed if s == frontier[row["cost_cents"]]])
                keep = [(s, r) for s, r in possible if not s[2]]
                for key, candidates in [("best", possible), ("keep_destinations", keep)]:
                    if not candidates:
                        self.assertIsNone(result[key])
                        continue
                    best = max(s for s, _ in candidates)
                    self.assertIn(result[key]["routes"], [r for s, r in candidates if s == best])
                    self.assertEqual((result[key]["net_cents"], result[key]["cost_cents"]), (best[0], -best[1]))

    def test_revision_finance_collections_deadlines_and_earlier_instructions(self):
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        mode = (*resume, "--finance", "--cover-buyer-late", "2", "--cash-by", "15", "500")
        cap = ("--collect-for", "3100", "--collection-cap", "PineCo", "1250")
        fixed = self.report(*mode, *cap, "--max-changes", "0", budget=1200, status=1)
        self.assertIsNone(fixed["best"])
        self.assertEqual(self.cli(*mode, "--changes-csv", "--max-changes", "0", budget=1200, status=1), "")
        fallback = fixed["collection_goal"]["best_within_caps"]
        self.assertEqual(fallback["routes"], fixed["progress"]["original_routes"])
        self.assertEqual(fallback["collection_cents"], 103304)
        one = (*mode, "--max-changes", "1")
        report = self.report(*one, *cap, budget=1200)
        self.assertEqual(report["selected"], "Local")
        change, = csv.DictReader(io.StringIO(self.cli(*one, "--changes-csv", budget=1200)))
        self.assertEqual((change["load"], change["previous_bid"], change["bid"], change["facility"]),
                         ("T09", "Ridge", "Fork", "Local"))
        self.assertEqual(change["required_cash_usd"], "500.00")
        self.assertIsNone(report["collection_goal"]["minimum"])
        fallback = report["collection_goal"]["best_within_caps"]
        self.assertEqual(fallback["routes"], dict(report["progress"]["original_routes"], T01="Fork"))
        self.assertEqual(fallback["decision_net_cents"], 280672)
        for cents_paid, ok in [(124897, False), (124898, True)]:
            goal = self.report(*one, "--collect-for", "2806.72", "--collection-cap", "PineCo",
                               str(Decimal(cents_paid) / 100), budget=1200)["collection_goal"]
            self.assertEqual(goal["minimum"] is not None, ok)

    def test_revision_rejects_unknown_or_conflicting_limits(self):
        for flags in [("--changes-csv",), ("--max-changes", "1")]:
            self.assertIn("--resume-from", self.cli(*flags, status=2))
        resume = self.original_dispatch()
        for bad in ["-1", "1.5", "201", "1_0", "two", "１"]:
            self.cli(*resume, "--max-changes", bad, "--changes-csv", status=2)
        self.cli(*resume, "--max-changes", "2", "--max-changes", "4", status=2)
        for flags in [("--funding-steps",), ("--collection-steps",), ("--finance", "--collect-for", "2000")]:
            self.cli(*resume, *flags, "--changes-csv", status=2)

    def corrected_fork(self):
        shutil.copytree(TOOL / "reissue_example", self.folder, dirs_exist_ok=True)

    def test_invoice_revision_releases_applied_cash_once_without_creating_timber_or_credit(self):
        self.corrected_fork()
        args = ("--cash-floor", "500")
        held, released = (self.job_funded("17049.20", *args, day=d) for d in ("2026-12-16", "2026-12-17"))
        self.assertEqual(held["invoice_revisions"][-1]["balance"],
                         dict(under_review=True, open_cents=25000, applied_cents=275000, usable_cents=0))
        self.assertEqual(released["invoice_revisions"][-1]["balance"],
                         dict(under_review=False, open_cents=90000, applied_cents=275000, usable_cents=275000))
        self.assertNotIn("balance", released["invoice_revisions"][0])
        self.assertEqual(held["job_before_cents"], released["job_before_cents"])
        self.assertEqual(held["credit_room_cents"], released["credit_room_cents"])
        self.assertEqual((held["budget_cents"], released["budget_cents"]), (436921, 711921))
        self.assertEqual((len(held["best"]["routes"]), len(released["best"]["routes"])), (7, 9))
        self.assertEqual((held["best"]["net_cents"], released["best"]["net_cents"]), (517826, 543988))
        for report, day in ((held, "2026-12-16"), (released, "2026-12-17")):
            margins = json.loads(self.run_tool("--margins", day, "--purchases", "--json", status=1))
            credit = json.loads(self.run_tool("--dispatch", "--credit-as-of", day, "--reconcile", "--json"))
            self.assertTrue(credit["optimal"]["feasible"])
            self.assertGreater(credit["reconciliation"]["exception_count"], 0)
            self.assertEqual(margins["collections"]["invoice_revisions"], report["invoice_revisions"])
            self.assertEqual(credit["invoice_revisions"], report["invoice_revisions"])
            self.assertEqual(credit["buyers"]["Union"]["headroom_cents"], report["credit_room_cents"]["Union"])
            self.assertEqual(margins["job"]["totals"]["contribution_cents"], report["job_before_cents"])
            self.assertEqual(margins["totals"]["usable_cents"], report["job_cash"]["usable_cents"])

    def test_invoice_revision_corrected_principal_funds_a_cash_shift_only_after_clearance(self):
        self.corrected_fork()
        day = "2026-12-17"
        finance = ("--finance", "--cover-buyer-late", "3")
        goal = (*finance, "--collect-for", "5565", "--collection-cap", "PineCo", "0")
        for limit in ("133.87", "133.88", "133.89"):
            report = self.job_funded("16549.20", *goal, "--collection-cap", "Union", limit, day=day)
            self.assertEqual(report["selected"], "Local")
            self.assertEqual(report["offers"]["Local"]["draw_cents"], 296419)
            target = report["collection_goal"]["minimum"]
            if limit == "133.87":
                self.assertIsNone(target)
                self.assertEqual(report["collection_goal"]["best_within_caps"]["decision_net_cents"], 556224)
                continue
            self.assertEqual((target["collection_cents"], target["facility"]), (13388, "Cash"))
            self.assertEqual([(r["invoice"], r["part"], r["target_cents"]) for r in target["targets"]],
                             [("F-1", "principal", 13388)])
        with (self.folder / "receipts.csv").open("a") as out:
            out.write("South80,Union,New,2026-12-17,,,133.88\n")
        with (self.folder / "applications.csv").open("a") as out:
            out.write("South80,New,F-1,principal,2026-12-17,133.88\n")
        pending = self.job_funded("16549.20", *finance, day=day)
        self.assertEqual(pending["offers"], report["offers"])
        self.change("receipts", lambda r: r["receipt"] == "New", cleared=day)
        paid = self.job_funded("16549.20", *finance, day=day)
        self.assertEqual(paid["budget_cents"] - pending["budget_cents"], 13388)
        self.assertEqual(paid["credit_room_cents"]["Union"] - pending["credit_room_cents"]["Union"], 13388)
        self.assertEqual(paid["best"]["routes"], target["routes"])
        self.assertEqual((paid["selected"], paid["best"]["net_cents"]), ("Cash", 556561))
        self.assertEqual(paid["invoice_revisions"][-1]["balance"]["open_cents"], 76612)

    def test_invoice_revision_covered_return_removes_only_newly_usable_cash(self):
        self.corrected_fork()
        flags = ("--finance", "--cover-buyer-late", "3")
        prior, after = (self.job_funded("16549.20", *flags, "--cover-return", "B-3", day=day)
                        for day in ("2026-12-16", "2026-12-17"))
        self.assertEqual(prior["return_cover"]["cash_reserve_cents"], 20000)
        self.assertEqual(after["return_cover"]["cash_reserve_cents"], 295000)
        self.change("receipts", lambda r: r["receipt"] == "B-3", returned="2026-12-17")
        returned = self.job_funded("16549.20", *flags, day="2026-12-17")
        for key in ("budget_cents", "credit_room_cents", "offers", "best", "buyer_delays"):
            self.assertEqual(prior[key], after[key])
            self.assertEqual(after[key], returned[key])
        self.assertEqual(returned["invoice_revisions"][-1]["balance"]["usable_cents"], 0)

    def test_invoice_revision_replays_first_and_issued_lists_at_their_own_cutoffs(self):
        args = ("--job-cash", "16549.20")
        first = self.folder / "original.json"
        first.write_text(self.run_tool("--next-loads", DAY, *args, "--json"))
        self.corrected_fork()
        self.assertEqual(first.read_text(), self.run_tool("--next-loads", DAY, *args, "--json"))
        (self.folder / "load_tickets.csv").write_text("sale,load,bid,ticket\n")
        resume = ("--resume-from", str(first))
        issued = self.issue("held.json", *resume, *args, day="2026-12-16")
        financed = (*args, "--finance", "--cover-buyer-late", "3")
        revised = self.issue("new.json", *resume, *issued, *financed, day="2026-12-17")
        loan = json.loads(Path(revised[1]).read_text())
        self.assertEqual(loan["offers"]["Local"]["draw_cents"], 296419)
        final = self.report(*resume, *issued, *revised, day="2026-12-18", budget=5750)
        self.assertEqual(final["progress"]["prior_obligations"][0]["draw_cents"], 296419)
        self.assertEqual(final["progress"]["issued_routes"], loan["best"]["routes"])
        # Changing even an equal-total historical posting invalidates issued instructions.
        self.change("invoice_revisions", lambda r: r["reference"] == "Fork-A", due="2026-11-16")
        error = self.cli(*resume, *issued, *revised, day="2026-12-18", budget=5750, status=2)
        self.assertIn("invoice_revisions", error)

    def test_invoice_revision_csv_keeps_current_reference_and_needs_full_decision_for_replay(self):
        self.corrected_fork()
        day = "2026-12-17"
        flags = ("--cover-return", "B-3")
        for mode in ("--steps-csv", "--dispatch-csv"):
            rows = list(csv.DictReader(io.StringIO(self.cli(*flags, mode, day=day, budget=7119.21))))
            self.assertTrue(rows)
            self.assertTrue(all(json.loads(row["invoice_references_json"]) == {"F-1": "Fork-B"}
                                and row["return_reserve_usd"] == "2950.00" for row in rows))
        text = self.cli(day=day)
        self.assertIn("Fork-B  |  revised bill $3,650.00  |  change $650.00", text)
        self.assertIn("applied $2,750.00  |  usable $2,750.00", text)
        original = self.folder / "dispatch.csv"
        original.write_text(self.cli("--dispatch-csv", day=day))
        (self.folder / "load_tickets.csv").write_text("sale,load,bid,ticket\n")
        error = self.cli("--resume-from", str(original), "--dispatch-csv", day="2026-12-18", status=2)
        self.assertIn("full --json", error)

    def test_return_cover_matches_later_reversal_without_spending_it_twice(self):
        day = "2026-12-16"
        opts = ("--cash-floor", "500")
        ordinary = self.job_funded("17049.20", *opts, day=day)
        covered = self.job_funded("17049.20", *opts, "--cover-return", "B-2", day=day)
        returned = self.job_funded("17049.20", *opts, day="2026-12-18")
        for key in ("best", "credit_room_cents", "budget_cents"):
            self.assertEqual(covered[key], returned[key])
        cover = covered["return_cover"]
        self.assertEqual(cover["unprotected"]["routes"], ordinary["best"]["routes"])
        self.assertEqual(cover["contribution_cost_cents"], 517826 - 442920)
        self.assertEqual((cover["budget_before_cents"], covered["budget_cents"]), (436921, 300000))
        self.assertEqual(covered["job_cash"]["after_reserve_cents"], 350000)
        self.assertEqual(covered["job_cash"]["return_reserve_cents"], 136921)
        case = cover["cases"]["B-2"]
        self.assertEqual((case["credit_gap_cents"], case["opening_gap_cents"]), (120721, 113294))
        # No knowledge of the future return is required to protect this payment.
        self.change("receipts", lambda r: r["receipt"] == "B-2", returned="")
        self.assertEqual(covered, self.job_funded("17049.20", *opts, "--cover-return", "B-2", day=day))

    def test_return_cover_splits_across_buyers_review_and_unapplied_cash(self):
        day = "2026-12-16"
        all_cases = self.report("--cover-any-return", day=day, budget="4369.21")
        flags = ("--cover-return", "B-3", "--cover-return", "B-2", "--cover-return", "B-1")
        chosen = self.report(*flags, day=day, budget="4369.21")
        self.assertEqual(chosen["return_cover"].pop("selection"), ["B-1", "B-2", "B-3"])
        self.assertEqual(all_cases["return_cover"].pop("selection"), "any")
        self.assertEqual(chosen, all_cases)
        cover = chosen["return_cover"]
        self.assertEqual(cover["cash_reserve_cents"], 300000)
        self.assertEqual(cover["credit_reserve_cents"], dict(PineCo=300000, Union=295000))
        self.assertEqual(chosen["credit_room_cents"], dict(PineCo=264120, Union=1085000))
        case = cover["cases"]["B-3"]
        self.assertEqual((case["receipt_cents"], case["exposure_increase_cents"], case["cash_loss_cents"]),
                         (305000, 295000, 20000))
        text = self.cli("--cover-return", "B-3", day=day)
        self.assertIn("cash loss $200.00  |  exposure rises $2,950.00", text)
        before = self.report("--cover-return", "B-3", day=day)
        self.change("receipts", lambda r: r["receipt"] == "B-3", returned=day)
        after = self.report(day=day, budget=2800)
        for key in ("best", "credit_room_cents", "budget_cents"):
            self.assertEqual(before[key], after[key])

    def test_return_cover_counts_holdback_only_after_release_and_never_spends_a_dispute(self):
        self.select("T02")
        self.write("receipts", self.read("receipts") + [
            dict(sale="South80", buyer="PineCo", receipt="PRE", received=DAY, cleared=DAY,
                 returned="", amount_usd="750")])
        self.write("applications", self.read("applications") + [
            dict(sale="South80", receipt="PRE", invoice="R-1", part=part, applied=DAY, amount_usd=amount)
            for part, amount in [("disputed", "250"), ("holdback", "500")]])
        for day, loss in ((DAY, 0), ("2026-12-20", 50000)):
            cover = self.report("--cover-return", "PRE", day=day)["return_cover"]
            self.assertEqual(cover["cash_reserve_cents"], loss)
            self.assertEqual(cover["credit_reserve_cents"]["PineCo"], 75000)

    def test_return_cover_exact_optimum_with_both_buyers_and_restricted_intake(self):
        self.small_market()
        for flags, paid, loss in [(("--cover-any-return",), dict(PineCo=-300000, Union=-295000), 300000),
                                  (("--cover-return", "B-3"), dict(Union=-295000), 20000),
                                  (("--cover-return", "B-1"), dict(PineCo=-300000), 300000)]:
            candidates = list(self.enumerate_small_market(paid))
            for cash in (0, 50000, 135000, 600000):
                report = self.report(*flags, budget=Decimal(cash + loss) / 100)
                feasible = [(score, r) for score, r in candidates if -score[1] <= cash]
                best = max(score for score, _ in feasible)
                self.assertEqual(report["budget_cents"], cash)
                self.assertIn((best, report["best"]["routes"]), feasible)
                self.assertEqual(report["best"]["net_cents"], best[0])

    def test_return_cover_credit_overage_must_clear_before_new_gross(self):
        self.select("T02")
        self.change("loads", lambda _: True, locked="1")
        self.change("buyers", lambda r: r["buyer"] == "PineCo", limit_usd="8300")
        options = ("--cover-return", "B-1")
        result = self.report(*options, "--collection-steps", budget=6000, status=1)
        self.assertEqual(result["credit_room_cents"]["PineCo"], 0)
        self.assertEqual(result["return_cover"]["cases"]["B-1"]["prior_over_limit_cents"], 42801)
        step, = result["collection_steps"]["steps"]
        self.assertEqual(step["collection_cents"], 42801 + 120000)
        self.assertEqual(step["credit_gap_by_buyer_cents"]["PineCo"], 162801)
        for cap, found in [("1628", False), ("1628.01", True)]:
            goal = self.report(*options, "--finance", "--collect-for", "1", "--collection-cap", "PineCo", cap,
                               budget=6000, status=1)["collection_goal"]
            self.assertEqual(bool(goal["minimum"]), found)
        self.assertEqual(self.cli(*options, "--dispatch-csv", budget=6000, status=1), "")

    def test_return_cover_obeys_current_invoice_queue_and_adjacent_cents(self):
        flags = ("--cover-any-return", "--finance", "--cover-buyer-late", "3", "--collect-for", "5000")
        day = "2026-12-16"
        report = self.job_funded("16549.20", *flags, day=day)
        self.assertEqual(report["selected"], "Season")
        self.assertEqual(report["offers"]["Season"]["decision_net_cents"], 464477)
        goal = report["collection_goal"]
        self.assertEqual(goal["eligible_by_buyer_cents"], dict(PineCo=178080, Union=0))
        best = goal["minimum"]
        self.assertEqual((best["collection_cents"], best["decision_net_cents"]), (95880, 502362))
        self.assertEqual([(r["invoice"], r["target_cents"]) for r in best["targets"]],
                         [("R-1", 38080), ("R-2", 57800)])
        self.assertEqual(best["one_cent_less"], dict(reason="buyer_credit", gap_cents=1))
        capped = self.job_funded("16549.20", *flags, "--collection-cap", "PineCo", "958.79", day=day)
        self.assertIsNone(capped["collection_goal"]["minimum"])
        self.assertEqual(capped["collection_goal"]["best_within_caps"]["decision_net_cents"], 489376)

    def test_return_cover_replay_with_loan_and_payout_grace(self):
        day = "2026-12-16"
        flags = ("--finance", "--cover-late", "--pay-by", "15", "3000", "--pay-by", "30", "4000",
                 "--collect-for", "5000", "--payout-grace", "16")
        guarded = self.job_funded("16549.20", *flags, "--cover-return", "B-2", day=day, status=1)
        later = self.job_funded("16549.20", *flags, day="2026-12-18", status=1)
        self.assertTrue(guarded["return_cover"]["unprotected"])
        self.assertEqual(guarded["offers"], later["offers"])
        # A possible return does not make the old invoice collectible a
        # second time. The real return two days later reopens R-1.
        for report, expected in ((guarded, [("R-1", 38080, 38080), ("R-2", 140000, 312)]),
                                 (later, [("R-1", 175001, 38392)])):
            target = report["payout_grace"]["windows"][1]["for_target"]
            self.assertEqual([(t["invoice"], t["eligible_cents"], t["target_cents"]) for t in target.pop("targets")],
                             expected)
        self.assertEqual(guarded["payout_grace"], later["payout_grace"])
        self.assertEqual([(w["first_days"], (w["for_target"] or {}).get("collection_cents"))
                          for w in guarded["payout_grace"]["windows"]], [(0, None), (1, 38392), (16, 0)])
        term = ("--finance", "--cover-late", "--pay-by", "16", "3000", "--pay-by", "31", "4000")
        report = self.job_funded("16549.20", *term, "--cover-return", "B-2", day=day)
        path = self.folder / "plan.json"
        path.write_text(json.dumps(report))
        (self.folder / "load_tickets.csv").write_text("sale,load,bid,ticket\n")
        resume = ("--resume-from", str(path))
        replay = self.report(*term, *resume, "--max-changes", "0", day="2026-12-18")
        self.assertEqual(replay["progress"]["changes"], [])
        self.assertEqual(replay["offers"]["Local"], report["offers"]["Local"])
        self.assertEqual(replay["progress"]["prior_obligations"][0]["draw_cents"], 116026)
        report["return_cover"]["cases"]["B-2"]["cash_loss_cents"] -= 1
        path.write_text(json.dumps(report))
        self.cli(*resume, "--dispatch-csv", day="2026-12-18", status=2)

    def test_return_cover_prevents_a_reroute_after_an_issued_revision(self):
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        day = "2026-12-16"
        covered = ("--cover-return", "B-2")
        issued = self.issue("safe.json", *resume, "--budget", "9000", *covered, day=day)
        old = json.loads(Path(issued[1]).read_text())
        self.assertEqual(old["return_cover"]["unprotected"]["routes"]["T08"], "Ridge")
        self.assertEqual(old["best"]["routes"]["T08"], "Fork")
        self.assertEqual(old["return_cover"]["contribution_cost_cents"], 39592)
        report = self.report(*resume, *issued, "--max-changes", "0", day="2026-12-18", budget="7630.79")
        self.assertEqual(report["progress"]["changes"], [])
        self.assertEqual(report["credit_room_cents"], old["credit_room_cents"])
        for mode in ("--changes-csv", "--dispatch-csv", "--steps-csv"):
            rows = list(csv.DictReader(io.StringIO(self.cli(*resume, *covered, mode, day=day, budget=9000))))
            self.assertTrue(rows)
            self.assertTrue(all(r["return_reserve_usd"] == "1369.21" and
                                json.loads(r["covered_receipts_json"]) == ["B-2"] for r in rows))
        self.change("receipts", lambda r: r["receipt"] == "B-2", cleared="2026-12-17")
        self.cli(*resume, *issued, "--dispatch-csv", day="2026-12-18", status=2)

    def test_return_cover_rebuilds_cash_after_a_real_return_and_rejects_incomplete_history(self):
        flags = ("--cash-floor", "500", "--cover-any-return")
        first = self.job_funded("17049.20", *flags, day="2026-12-16")
        path = self.folder / "guarded.json"
        path.write_text(json.dumps(first))
        (self.folder / "guarded.csv").write_text(self.run_tool("--next-loads", "2026-12-16", "--job-cash",
                                                             "17049.20", *flags, "--dispatch-csv"))
        (self.folder / "load_tickets.csv").write_text("sale,load,bid,ticket\n")
        day = "2026-12-18"
        self.assertIn("full --json", self.cli("--resume-from", "guarded.csv", "--dispatch-csv", day=day, status=2))
        args = ("--resume-from", str(path), "--cash-floor", "500")
        current = self.job_funded("17049.20", *args, day=day)
        self.assertEqual(current["budget_cents"], 300000)
        self.assertNotIn("return_cover", current)
        protected = self.job_funded("17049.20", *args, "--cover-any-return", day=day)
        self.assertEqual(protected["budget_cents"], 0)
        self.assertEqual(set(protected["return_cover"]["cases"]), {"B-1", "B-3"})
        first["return_cover"]["selection"] = [None]
        path.write_text(json.dumps(first))
        self.cli("--resume-from", str(path), "--dispatch-csv", day=day, status=2)

    def test_return_cover_refuses_invalid_requests_and_preserves_signed_shortfalls(self):
        self.select("T02")
        for options in (("--cover-return", "B-2"), ("--cover-return", "unknown"),
                        ("--cover-return", "B-1", "--cover-return", "B-1"),
                        ("--cover-return", "B-1", "--cover-any-return")):
            self.cli(*options, "--dispatch-csv", status=2)
        self.cli("--cover-return", "B-2", day="2026-12-18", status=2)
        self.run_tool("--collections", DAY, "--cover-any-return", status=2)
        self.assertEqual(self.report("--cover-any-return", day="2026-11-21")["return_cover"]["cases"], {})
        args = ("--cover-return", "B-1")
        for options in ((), ("--finance",)):
            result = self.job_funded("16549.19", *options, *args, status=1)
            self.assertEqual(result["budget_cents"], -1)
            self.assertEqual(result["job_cash"]["shortfall_cents"], 1)
            self.assertEqual(self.cli(*options, *args, "--dispatch-csv", status=1, budget="2999.99"), "")

    def test_job_cash_reconciles_reserves_and_tracks_a_return(self):
        expected = dict(opening_cents=1704920, usable_cents=320000, excluded_cleared_cents=285000,
                        work_reserve_cents=859734, purchase_reserve_cents=815186,
                        after_reserve_cents=350000, floor_cents=50000, shortfall_cents=0)
        for day, payment, net, shipped in [(DAY, 0, 442920, 5), ("2026-12-16", 136921, 517826, 7),
                                            ("2026-12-18", 0, 442920, 5)]:
            report = self.job_funded("17049.20", "--cash-floor", "500", day=day)
            self.assertEqual(report.pop("job_cash"), dict(expected, usable_cents=320000 + payment,
                                                          after_reserve_cents=350000 + payment))
            self.assertEqual(report, self.report(day=day, budget=Decimal(300000 + payment) / 100))
            self.assertEqual((report["best"]["net_cents"], len(report["best"]["routes"])), (net, shipped))
        text = self.run_tool("--next-loads", DAY, "--job-cash", "17049.20", "--cash-floor", "500")
        for amount in ("$17,049.20", "$3,200.00", "$2,850.00", "$8,597.34", "$8,151.86", "$500.00"):
            self.assertIn(amount, text)
        for options in [("--funding-steps", "--collection-steps", "--collection-cap", "PineCo", "900"),
                        ("--finance", "--cover-buyer-late", "6")]:
            result = self.job_funded("16549.20", *options)
            self.assertEqual(result.pop("job_cash")["floor_cents"], 0)
            self.assertEqual(result, self.report(*options))

    def test_job_surplus_and_restricted_receipts(self):
        self.select("T02", "T07")
        for name in ("cost_bills", "cost_lines", "owner_payments"):
            self.write(name, [])
        self.change("purchases", lambda _: True, form="fixed", fixed_usd="100")
        self.change("rates", lambda _: True, logging_usd="0", haul_usd="0")
        self.change("bids", lambda _: True, commission_pct="0", fixed_cost_usd="0")
        self.write("receipts", self.read("receipts") + [
            dict(sale="South80", buyer="PineCo", receipt="PRE", received=DAY, cleared=DAY,
                 returned="", amount_usd="750")])
        self.write("applications", self.read("applications") + [
            dict(sale="South80", receipt="PRE", invoice="R-1", part=part, applied=DAY, amount_usd=amount)
            for part, amount in [("disputed", "250"), ("holdback", "500")]])
        before = self.job_funded("0")
        self.assertEqual(before["budget_cents"], 320000 - 20000)
        self.assertEqual(before["job_cash"]["excluded_cleared_cents"], 285000 + 75000)
        released = self.job_funded("0", day="2026-12-20")
        self.assertEqual(released["budget_cents"], 350000)
        self.assertEqual(released["job_cash"]["excluded_cleared_cents"], 285000 + 25000)

    def test_cover_prior_cash_before_any_work_or_draw(self):
        args = ("--next-loads", DAY, "--job-cash", "13549.19")
        for options in [(), ("--finance",)]:
            self.assertEqual(self.run_tool(*args, *options, "--dispatch-csv", status=1), "")
            self.assertIn("prior reserves and cash floor short $0.01", self.run_tool(*args, *options, status=1))
        report = self.job_funded("13549.19", "--funding-steps", "--collection-steps", status=1)
        self.assertEqual((report["budget_cents"], report["job_cash"]["shortfall_cents"]), (-1, 1))
        self.assertIsNone(report["best"])
        self.assertEqual(report["funding"]["minimum"]["additional_cash_cents"], 1)
        self.assertEqual(report["collection_steps"]["steps"][0]["collection_cents"], 1)
        goal = self.job_funded("13549.19", "--finance", "--collect-for", "0", status=1)
        self.assertFalse(goal["offers"])
        minimum = goal["collection_goal"]["minimum"]
        self.assertEqual((minimum["collection_cents"], minimum["routes"]), (1, {}))
        self.assertEqual(minimum["one_cent_less"], dict(reason="prior_reserves_and_cash_floor", gap_cents=1))
        self.assertEqual(self.job_funded("13549.20")["best"]["routes"], {})
        self.change("credit", lambda _: True, fee_usd="0")
        self.assertIsNone(self.job_funded("13549.19", "--finance", status=1)["selected"])
        self.assertIsNotNone(self.job_funded("13549.20", "--finance")["selected"])

    def test_job_cash_cap_rescue_and_actual_receipt_replay(self):
        args = ("--finance", "--collect-for", "500", "--collection-cap", "PineCo")
        for financed in (False, True):
            flags = (*args, "99.99") if financed else ("--collection-steps", "--collection-cap", "PineCo", "99.99")
            result = self.job_funded("13449.20", *flags, status=1)
            if financed:
                self.assertIsNone(result["collection_goal"]["best_within_caps"])
            else:
                self.assertEqual(result["collection_steps"]["steps"], [])
        less = self.job_funded("13449.20", *args, "134.99", status=1)["collection_goal"]
        self.assertIsNone(less["minimum"])
        self.assertEqual(less["best_within_caps"]["decision_net_cents"], 38504)
        needed = self.job_funded("13449.20", *args, "135", status=1)["collection_goal"]["minimum"]
        self.assertEqual((needed["collection_cents"], needed["facility"], needed["decision_net_cents"]),
                         (13500, "Local", 488656))
        self.assertEqual(needed["one_cent_less"], dict(reason="signing_fee", gap_cents=1))
        self.assertEqual([t["target_cents"] for t in needed["targets"]], [13500])
        self.write("receipts", self.read("receipts") + [
            dict(sale="South80", buyer="PineCo", receipt="NEW", received=DAY, cleared=DAY,
                 returned="", amount_usd="135")])
        self.write("applications", self.read("applications") + [
            dict(sale="South80", receipt="NEW", invoice="R-1", part="principal", applied=DAY, amount_usd="135")])
        replay = self.job_funded("13449.20", "--finance")
        self.assertEqual((replay["budget_cents"], replay["selected"], replay["best"]["routes"]),
                         (3500, "Local", needed["routes"]))
        self.assertEqual(replay["offers"]["Local"]["events"], needed["scheduled"]["events"])
        self.assertEqual(replay["offers"]["Local"]["decision_net_cents"], needed["decision_net_cents"])

    def test_collection_goal_bounds_each_loan_by_its_own_fee_and_limit(self):
        # Small has the lowest fee and Local the highest limit. A bound that pools them never closes a branch,
        # and with one load more than the example the search used to pass its node limit and refuse.
        loads, origins = self.read("loads"), self.read("load_origins")
        extra = next(r for r in loads if r["load"] == "T07")
        self.write("loads", loads + [dict(extra, load="X00")])
        self.write("load_origins", origins + [dict(r, load="X00") for r in origins if r["load"] == "T07"])
        goal = self.job_funded("13449.20", "--finance", "--collect-for", "500", "--collection-cap", "PineCo", "135",
                               status=1)["collection_goal"]["minimum"]
        self.assertEqual((goal["collection_cents"], goal["facility"]), (13500, "Local"))
        self.assertGreaterEqual(goal["decision_net_cents"], 488656)
        self.assertEqual(goal["one_cent_less"], dict(reason="signing_fee", gap_cents=1))

    def test_eighteen_loads_answer_every_question(self):
        # PineCo's credit takes only two or three whole loads. While the bound allowed parts of loads and gave every load
        # the best mill, the funding question passed the node limit on a shift of this size and refused.
        loads, origins = self.read("loads"), self.read("load_origins")
        tract = {r["load"]: r for r in origins}
        extra = [dict(r, load=f"X{i:02d}", quantity=f"{Decimal(r['quantity']) + Decimal(i + 1) / 20:.2f}")
                 for i, r in enumerate(loads[:6])]
        self.write("loads", loads + extra)
        self.write("load_origins", origins + [dict(tract[r["load"]], load=e["load"]) for r, e in zip(loads, extra)])
        # With 3% of the usual limit. The bound knows what the money still to be spent can add at most.
        limited = ("import runpy, sys; sys.path.insert(0, sys.argv[1]); import next_loads; next_loads.MAX_NODES = 60_000; "
                   "sys.argv = sys.argv[1:]; runpy.run_path(sys.argv[0], run_name='__main__')")
        proc = subprocess.run([sys.executable, "-BI", "-c", limited, str(TOOL), str(self.folder), "--next-loads", DAY,
                               "--budget", "9000", "--json", "--funding-steps"], capture_output=True, text=True, timeout=20)
        self.assertEqual(proc.returncode, 0, proc.stderr)
        plan = json.loads(proc.stdout)
        best, funding = plan["best"], plan["funding"]
        self.assertEqual((best["net_cents"], best["cost_cents"], len(best["routes"])), (652401, 844229, 12))
        within = [step for step in funding["steps"] if step["cost_cents"] <= 900000]
        self.assertEqual((within[-1]["routes"], funding["peak"]["net_cents"]), (best["routes"], 653204))
        self.assertTrue(self.report("--collection-steps")["collection_steps"]["steps"])
        loan = self.job_funded("16549.20", "--finance", "--cover-buyer-late", "2")
        self.assertEqual((loan["best"]["net_cents"], loan["gain_over_cash_cents"]), (651822, 162689))

    def test_job_cash_exports_locks_and_bad_options(self):
        for args in [("--next-loads", DAY, "--job-cash", "0", "--budget", "0"),
                     ("--next-loads", DAY, "--cash-floor", "0", "--budget", "1"),
                     ("--dispatch", "--job-cash", "0"), ("--next-loads", DAY, "--job-cash", "-1"),
                     ("--next-loads", DAY, "--job-cash", "1000", "--cash-floor", "1.001")]:
            self.run_tool(*args, status=2)
        self.select("T02")
        self.change("loads", lambda _: True, locked="1")
        args = ("--next-loads", DAY, "--job-cash", "13550.20", "--cash-floor", "2")
        steps = list(csv.DictReader(io.StringIO(self.run_tool(*args, "--steps-csv", status=1))))
        self.assertEqual(len(steps), 1)
        self.assertEqual((steps[0]["budget_usd"], steps[0]["within_budget"]), ("-1.00", "0"))
        self.assertEqual(cents(steps[0]["additional_cash_usd"]), cents(steps[0]["cost_usd"]) + 100)
        for options in [(), ("--finance",)]:
            data = self.run_tool("--next-loads", DAY, "--job-cash", "16550.20", "--cash-floor", "1",
                                 *options, "--dispatch-csv")
            row, = csv.DictReader(io.StringIO(data))
            self.assertEqual([row[k] for k in ("job_cash_usd", "cash_floor_usd", "budget_usd", "load", "bid")],
                             ["16550.20", "1.00", "3000.00", "T02", "Ridge"])
            self.assertNotIn(None, row)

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
        for limits in ({}, {"PineCo": 0}, {"Union": 0}, {"PineCo": 5, "Union": 6}, {"PineCo": 1, "Union": 0}):
            args = [arg for b, cap in limits.items() for arg in ("--collection-cap", b, str(Decimal(cap) / 100))]
            allowed = [entry for entry in feasible if all(entry[1][b] <= cap for b, cap in limits.items())]
            result = self.report("--collection-steps", *args, budget=0)
            options = result["collection_steps"]
            self.assertEqual(options["eligible_by_buyer_cents"], {"PineCo": 178080, "Union": 330000})
            previous = result["best"]["net_cents"]
            expected = []
            for total in sorted({entry[0] for entry in allowed}):
                score = max(s for n, _, s, _ in allowed if n == total)
                if score[0] > previous:
                    expected.append((total, score))
                    previous = score[0]
            if not limits:
                self.assertTrue(expected)
            for (amount, score), step in zip(expected, options["steps"], strict=True):
                self.assertEqual((amount, *score[:2]),
                                 (step["collection_cents"], step["net_cents"], -step["cost_cents"]))
                paid = Counter()
                for t in step["targets"]:
                    paid[t["buyer"]] += t["target_cents"]
                self.assertIn((amount, dict(PineCo=paid["PineCo"], Union=paid["Union"]), score, step["routes"]), allowed)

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

    def test_reapply_minimum_for_after_finance_goal(self):
        receipts, applications = self.read("receipts"), self.read("applications")
        for flags, facility, amount, draw, net in [
                ([], "Local", 58801, 508354, 518466),
                (["--cover-late"], "Local", 88382, 339758, 519563),
                (["--cover-buyer-late", "1"], "Local", 88447, 339693, 519563),
                (["--cover-late", "--cover-buyer-late", "6"], "Season", 107401, 507063, 529232)]:
            self.write("receipts", receipts)
            self.write("applications", applications)
            mode = ["--finance", *flags]
            data = self.report(*mode, "--collect-for", "5175")
            goal = data.pop("collection_goal")
            self.assertEqual(data, self.report(*mode))
            answer = goal["minimum"]
            self.assertEqual((answer["facility"], answer["collection_cents"], answer["decision_net_cents"],
                              answer["scheduled"]["draw_cents"]), (facility, amount, net, draw))
            self.assertEqual(goal["cash_only"]["collection_cents"], 120721)
            self.assertEqual([(p["invoice"], p["target_cents"]) for p in answer["targets"]],
                             [("R-1", 38080), ("R-2", amount - 38080)])
            valley = answer["one_day_delay"]["Valley"]
            if "--cover-buyer-late" in flags:
                union = answer["buyer_delays"]["Union"]
                self.assertEqual(union["delayed_mills"], ["Fork", "Valley"])
                self.assertEqual(union["delay_days"], int(flags[-1]))
                self.assertEqual(union["net_cents"], net)
                if facility == "Local":
                    self.assertEqual(answer["one_cent_less"], dict(reason="maturity", gap_cents=1,
                                     delayed_buyer="Union", delayed_mills=["Fork", "Valley"], delay_days=1))
                    first = union["events"][0]
                    self.assertEqual((first["day"], first["receipt_cents"], first["interest_paid_cents"],
                                      first["principal_paid_cents"]), (11, 340410, 717, draw))
                else:
                    self.assertEqual(answer["one_cent_less"], dict(reason="buyer_credit", gap_cents=1))
                    self.assertEqual(data["offers"]["Local"], dict(status="no_receipts_by_maturity",
                                     delayed_buyer="Union", delayed_mills=["Fork", "Valley"], delay_days=6))
            elif flags:
                # At the binding cent Fork pays off the entire loan, before Valley is due.
                self.assertEqual(answer["one_cent_less"], dict(reason="maturity", gap_cents=1, delayed_mill="Valley"))
                event = valley["events"][0]
                self.assertEqual((event["day"], event["receipt_cents"], event["principal_paid_cents"],
                                  event["interest_paid_cents"], event["released_cents"]), (10, 340410, draw, 652, 0))
            else:
                self.assertEqual(answer["one_cent_less"], dict(reason="buyer_credit", gap_cents=1))
                self.assertEqual(valley["maturity_gap_cents"], 66671)
            for short in (0, 1):
                paid = Decimal(amount - short) / 100
                self.write("receipts", receipts + [dict(sale="South80", buyer="PineCo", receipt="NEW",
                           received=DAY, cleared=DAY, returned="", amount_usd=paid)])
                self.write("applications", applications + [
                    dict(sale="South80", receipt="NEW", invoice=p["invoice"], part=p["part"], applied=DAY,
                         amount_usd=Decimal(p["target_cents"] - (short if i else 0)) / 100)
                    for i, p in enumerate(answer["targets"])])
                replay = self.report(*mode, budget=3000 + paid)
                selected = replay["offers"][replay["selected"]]
                if short:
                    self.assertLess(selected["decision_net_cents"], 517500)
                else:
                    self.assertEqual(replay["selected"], answer["facility"])
                    self.assertEqual(selected, dict(answer["scheduled"], routes=answer["routes"],
                                                     decision_net_cents=net))
                    self.assertEqual(replay["one_day_delay"], answer["one_day_delay"])
                    self.assertEqual(replay.get("buyer_delays"), answer.get("buyer_delays"))

    def test_single_mill_minimum_fails_on_the_same_routes_when_union_is_late(self):
        old = self.report("--finance", "--cover-late", "--collect-for", "5175")["collection_goal"]["minimum"]
        routes = old["routes"]
        self.select(*routes)
        self.write("loads", [dict(r, current_bid=routes[r["load"]], locked="1") for r in self.read("loads")])
        self.write("credit", [r for r in self.read("credit") if r["facility"] == "Local"])
        self.write("receipts", self.read("receipts") + [dict(sale="South80", buyer="PineCo", receipt="NEW",
                   received=DAY, cleared=DAY, returned="", amount_usd="883.82")])
        self.write("applications", self.read("applications") + [
            dict(sale="South80", receipt="NEW", invoice=p["invoice"], part=p["part"], applied=DAY,
                 amount_usd=Decimal(p["target_cents"]) / 100) for p in old["targets"]])
        budget = "3883.82"
        self.assertEqual(self.report("--finance", "--cover-late", budget=budget)["selected"], "Local")
        for days, gap in [(1, 65), (2, 130), (5, 325)]:
            flags = ["--finance", "--cover-buyer-late", str(days)]
            plan = self.report(*flags, budget=budget, status=1)
            loan = plan["offers"]["Local"]
            self.assertEqual((loan["routes"], loan["draw_cents"]), (routes, 339758))
            self.assertEqual((loan["delayed_buyer"], loan["delay_days"], loan["maturity_gap_cents"]),
                             ("Union", days, gap))
            self.assertEqual(self.cli(*flags, "--dispatch-csv", budget=budget, status=1), "")
        # Replay the six-day slip on the original schedule through the ordinary solver.
        self.write("payments", [dict(r, day=str(int(r["day"]) + 6)) if r["bid"] in ("Fork", "Valley") else r
                                for r in self.read("payments")])
        replay = self.report("--finance", budget=budget, status=1)
        self.assertEqual(replay["offers"]["Local"]["status"], "no_receipts_by_maturity")
        draw = old["scheduled"]["draw_cents"]
        terms = replay["facilities"]["Local"]
        interest = Decimal(draw) * terms["annual_bp"] * terms["maturity_day"] / 3650000
        self.assertEqual(draw + round(interest), 340735)

    def test_buyer_delay_moves_both_mills_and_preserves_dispatch_limits(self):
        self.select("T02", "T11")
        self.change("loads", lambda r: r["load"] == "T02", current_bid="Fork")
        self.change("loads", lambda _: True, locked="1")
        self.loan("200", "0", "10")
        self.write("payments", [dict(sale="South80", bid=m, day="10", share_pct="100")
                                for m in ("Fork", "Valley", "Ridge")])
        # Both loads are payable by Union. Either one would cover the draw.
        self.assertEqual(self.report("--finance", "--cover-late", budget=900)["selected"], "Draw")
        flags = ["--finance", "--cover-buyer-late", "1"]
        failure = self.report(*flags, budget=900, status=1)
        self.assertIsNone(failure["best"])
        short = failure["offers"]["Draw"]
        self.assertEqual(short["status"], "maturity_shortfall")
        self.assertEqual(short["delayed_buyer"], "Union")
        self.assertEqual(short["maturity_gap_cents"], short["draw_cents"])
        self.assertEqual(self.cli(*flags, "--dispatch-csv", budget=900, status=1), "")
        self.assertIn("Union 1 day late", self.cli(*flags, budget=900, status=1))
        self.change("credit", lambda _: True, maturity_day="11")
        winner = self.report(*flags, budget=900)
        receipts = winner["buyer_delays"]["Union"]["events"]
        self.assertEqual(len(receipts), 1)
        self.assertEqual((receipts[0]["day"], receipts[0]["receipt_cents"]), (11, 205000))
        self.assertEqual(receipts[0]["principal_cents"], 0)
        self.assertEqual(winner["best"]["routes"], {"T02": "Fork", "T11": "Valley"})
        self.assertEqual(self.report(*flags, budget=2000)["selected"], "Cash")

    def test_buyer_delay_checks_intermediate_days_at_rounded_interest_boundaries(self):
        self.select("T07", "T11")
        self.change("loads", lambda r: r["load"] == "T07", current_bid="Ridge")
        self.change("loads", lambda _: True, locked="1")
        self.loan("500", "0", "35")
        self.change("credit", lambda _: True, annual_pct="10")
        self.write("payments", [dict(sale="South80", bid=m, day=str(day), share_pct=str(share))
                                for m, day, share in [("Valley", 10, 1), ("Valley", 40, 99),
                                                      ("Ridge", 15, 100), ("Fork", 10, 100)]])
        data = self.report("--finance", "--cover-buyer-late", "5", budget="578.85")
        # Interest is rounded twice when the small payment precedes Ridge.
        # At five days both receipts coincide, with only one rounding.
        self.assertEqual(data["offers"]["Draw"]["draw_cents"], 49983)
        charges = []
        for slip in range(6):
            first = round(Decimal(49983) * (10 + slip) / 3650)
            charges.append(first + round(Decimal(49983 + first - 900) * (5 - slip) / 3650))
        self.assertEqual(charges, [204, 205, 204, 205, 206, 205])
        union = data["buyer_delays"]["Union"]
        self.assertEqual((union["delay_days"], union["interest_cents"]), (4, 206))
        self.assertEqual([e["day"] for e in union["events"]], [14, 15, 44])

    def test_buyer_delay_cli_order_and_coverage_on_export(self):
        flags = ["--finance", "--cover-buyer-late", "6"]
        data = self.report(*flags)
        for sheet in ("loads", "payments", "credit", "buyers", "load_origins"):
            self.write(sheet, reversed(self.read(sheet)))
        self.assertEqual(data, self.report(*flags))
        self.assertEqual(data["buyer_delay_days"], 6)
        rows = list(csv.DictReader(io.StringIO(self.cli(*flags, "--dispatch-csv"))))
        self.assertEqual({(r["facility"], r["cover_late"], r["buyer_delay_days"]) for r in rows},
                         {("Season", "0", "6")})
        self.assertEqual({r["load"]: r["bid"] for r in rows if r["action"] == "ship"}, data["best"]["routes"])
        self.assertNotIn("buyer_delay_days", self.cli("--finance", "--dispatch-csv"))
        self.assertNotIn("buyer_delays", self.report("--finance", "--cover-late"))
        self.assertIn("Union 6 days late (Fork, Valley)", self.cli(*flags))
        for bad in ("0", "-1", "1.5", "366", "1_0", "+1"):
            self.cli("--finance", "--cover-buyer-late", bad, status=2)
        self.cli("--cover-buyer-late", "1", status=2)
        self.run_tool("--cash", "3000", *flags, status=2)
        self.cli(*flags, "--collect-for", "5175", "--dispatch-csv", status=2)

    def test_capped_alternative_replays_on_receipts_and_preserves_the_current_plan(self):
        mode = ["--finance", "--cover-buyer-late", "6"]
        cap = ["--collection-cap", "PineCo", "900"]
        request = ["--collect-for", "5175", *cap]
        current = self.report(*mode)
        data = self.report(*mode, *request)
        goal = data.pop("collection_goal")
        self.assertEqual(data, current)
        self.assertIsNone(goal["minimum"])
        self.assertIsNone(goal["cash_only"])
        self.assertEqual(goal["collection_caps_cents"], {"PineCo": 90000})
        self.assertEqual(goal["eligible_by_buyer_cents"], {"PineCo": 178080, "Union": 0})
        self.assertEqual(goal["available_by_buyer_cents"], {"PineCo": 90000, "Union": 0})
        best = goal["best_within_caps"]
        self.assertEqual((best["decision_net_cents"], best["collection_cents"], best["facility"],
                          best["scheduled"]["draw_cents"]), (511339, 89895, "Season", 486191))
        self.assertEqual([(t["invoice"], t["target_cents"]) for t in best["targets"]],
                         [("R-1", 38080), ("R-2", 51815)])
        self.assertEqual(best["one_cent_less"], dict(reason="contribution", gap_cents=1, delayed_buyer="Union",
                                                     delayed_mills=["Fork", "Valley"], delay_days=6))
        self.assertEqual(self.report(*mode, *cap, "--collect-for", "5113.39")["collection_goal"]["minimum"], best)
        self.assertIn("short of target by $61.61", self.cli(*mode, *request))
        steps = self.report("--collection-steps", *cap)
        comparison = steps.pop("collection_steps")
        self.assertEqual(steps, self.report())
        self.assertEqual(comparison["steps"], [s for s in self.report("--collection-steps")["collection_steps"]["steps"]
                                               if s["collection_cents"] <= 90000])
        self.assertEqual(comparison["steps"][-1]["collection_cents"], 67921)
        receipts, applications = self.read("receipts"), self.read("applications")
        for amount in (89894, 89895, 90000):
            paid = Decimal(amount) / 100
            self.write("receipts", receipts + [dict(sale="South80", buyer="PineCo", receipt="NEW",
                       received=DAY, cleared=DAY, returned="", amount_usd=paid)])
            self.write("applications", applications + [
                dict(sale="South80", receipt="NEW", invoice=key, part="principal", applied=DAY,
                     amount_usd=Decimal(value) / 100) for key, value in (("R-1", 38080), ("R-2", amount - 38080))])
            replay = self.report(*mode, budget=3000 + paid)
            selected = replay["offers"][replay["selected"]]
            self.assertEqual(selected["decision_net_cents"], 511338 if amount < 89895 else 511339)
            if amount == 89895:
                self.assertEqual(selected, dict(best["scheduled"], routes=best["routes"], decision_net_cents=511339))
                self.assertEqual(replay["buyer_delays"], best["buyer_delays"])

    def test_collection_caps_exact_cents_and_invalid_terms(self):
        mode = ["--finance", "--collect-for", "5175", "--cover-buyer-late", "1"]
        cap = ["--collection-cap", "PineCo"]
        default = self.report(*mode)["collection_goal"]
        at = self.report(*mode, *cap, "884.47")["collection_goal"]
        self.assertEqual(at["minimum"], default["minimum"])
        self.assertIsNone(at["cash_only"])
        self.assertNotIn("best_within_caps", at)
        self.assertIsNone(self.report(*mode, *cap, "884.46")["collection_goal"]["minimum"])
        above = self.report(*mode, *cap, "9999", "--collection-cap", "Union", "20")["collection_goal"]
        self.assertEqual(above.pop("available_by_buyer_cents"), default["eligible_by_buyer_cents"])
        self.assertEqual(above.pop("collection_caps_cents"), {"PineCo": 999900, "Union": 2000})
        self.assertEqual(above, default)
        zero = self.report(*mode, *cap, "0")["collection_goal"]["best_within_caps"]
        self.assertEqual((zero["collection_cents"], zero["targets"]), (0, []))
        self.assertNotIn("meets the target", self.cli(*mode, *cap, "0"))
        self.assertEqual(self.report("--collection-steps", *cap, "0")["collection_steps"]["steps"], [])
        for args in [[], ["--finance"], ["--funding-steps"], [*mode, "--dispatch-csv"],
                     ["--collection-steps", "--steps-csv"], [*mode, *cap, "1"]]:
            self.cli(*args, *cap, "0", status=2)
        for args in (mode, ["--collection-steps"]):
            self.assertIn("unknown buyer", self.cli(*args, "--collection-cap", "Ridge", "1", status=2))
            for bad in ("-1", "0.001", "NaN", "1e2", "1,000"):
                self.cli(*args, *cap, bad, status=2)

    def test_goal_cannot_export_conditional_loads_or_override_a_lock(self):
        self.select("T11")
        self.change("loads", lambda _: True, locked="1")
        self.change("buyers", lambda r: r["buyer"] == "Union", limit_usd="7099.99")
        self.loan("49.99", "7", "15")
        mode = ["--finance", "--collect-for", "400"]

        def compare(*args):
            data = self.report(*mode, *args, budget=450, status=1)
            self.assertIsNone(data["best"])
            self.assertEqual(data["violations"], ["Union short $0.01 credit"])
            return data["collection_goal"]

        self.assertIsNone(compare()["minimum"])  # PineCo cash cannot cover Union credit.
        self.change("invoices", lambda r: r["invoice"] == "V-1", due=DAY)
        blocked = compare("--collection-cap", "Union", "0")
        self.assertIsNone(blocked["minimum"])
        self.assertIsNone(blocked["best_within_caps"])
        answer = compare()["minimum"]
        self.assertEqual(compare("--collection-cap", "Union", "0.01")["minimum"], answer)
        self.assertEqual((answer["collection_cents"], answer["scheduled"]["draw_cents"],
                          answer["decision_net_cents"], answer["targets"][0]["invoice"]), (1, 4999, 40000, "V-1"))
        covered = compare("--cover-late")
        self.assertEqual(covered["cash_only"], covered["minimum"])
        self.assertEqual(covered["minimum"]["collection_cents"], 4300)
        self.assertEqual(covered["minimum"]["one_cent_less"]["reason"], "cash_budget")
        caps = ["--collection-cap", "Union", "0.01", "--collection-cap", "PineCo", "42.99"]
        shared = compare("--cover-late", *caps)
        self.assertEqual(shared["minimum"], shared["cash_only"])
        self.assertEqual([(p["buyer"], p["target_cents"]) for p in shared["minimum"]["targets"]],
                         [("PineCo", 4299), ("Union", 1)])
        self.assertEqual(compare("--cover-late", *caps[3:], *caps[:3]), shared)
        self.assertIsNone(compare("--cover-late", *caps[:-1], "42.98")["minimum"])
        self.assertIn("Conditional routes", self.cli(*mode, budget=450, status=1))
        self.assertIn("--collect-for", self.cli(*mode, "--dispatch-csv", budget=450, status=2))
        self.change("intake", lambda r: r["bid"] == "Valley", slots="0")
        self.assertIsNone(self.report(*mode, budget=450, status=1)["collection_goal"]["minimum"])

    def test_goal_existing_finance_cash_fees_and_unreachable_target(self):
        mode = ["--finance", "--cover-late", "--collect-for"]
        for target in ("0", "5067.27"):
            report = self.report(*mode, target)
            answer = report["collection_goal"]["minimum"]
            self.assertEqual((answer["collection_cents"], answer["targets"], answer["facility"]),
                             (0, [], report["selected"]))
            self.assertEqual(answer["routes"], report["best"]["routes"])
            self.assertIsNone(answer["one_cent_less"])
        self.assertIsNone(self.report(*mode, "10000")["collection_goal"]["minimum"])
        self.assertIn("--collect-for", self.cli("--collect-for", "20", status=2))
        self.assertIn("--collect-for", self.run_tool("--cash", "3000", "--finance", "--collect-for", "0", status=2))
        self.select("T11")
        self.loan("500", "7", "16")
        answer = self.report(*mode, "400", budget="6.99")["collection_goal"]["minimum"]
        self.assertEqual((answer["collection_cents"], answer["scheduled"]["draw_cents"]), (1, 49300))
        self.assertEqual(answer["one_cent_less"]["reason"], "signing_fee")
        answer = self.report(*mode, "400.01", budget="6.99")["collection_goal"]["minimum"]
        self.assertEqual((answer["facility"], answer["collection_cents"]), ("Cash", 48601))

    def test_goal_requires_rounded_interest_to_clear_the_exact_target(self):
        self.select("T11")
        self.change("loads", lambda _: True, locked="1")
        self.loan("49.99", "7", "15")
        mode = ["--finance", "--collect-for", "399.30"]
        answer = self.report(*mode, budget=450, status=1)["collection_goal"]["minimum"]
        self.assertEqual(answer["one_cent_less"]["reason"], "draw_limit")
        self.change("credit", lambda _: True, annual_pct="36.50")
        answer = self.report(*mode, budget=450, status=1)["collection_goal"]["minimum"]
        # $47 x 36.5% x 15/365 gives 70.5 cents, rounded to even. $47.01 costs 71 cents.
        self.assertEqual((answer["collection_cents"], answer["scheduled"]["interest_cents"],
                          answer["decision_net_cents"]), (300, 70, 39930))
        self.assertEqual(answer["one_cent_less"], dict(reason="contribution", gap_cents=1, delayed_mill=None))
        self.change("credit", lambda _: True, maturity_day="16")
        self.assertIn("Valley a day late  |  misses target by $0.05", self.cli(*mode, budget=450, status=1))

    def test_goal_against_all_splits_and_routes_at_every_earnings_cent(self):
        self.select("T02", "T07", "T11")
        self.change("loads", lambda _: True, quantity="0.001")
        self.change("buyers", lambda r: r["buyer"] == "Union", limit_usd="6200.07")
        self.change("buyers", lambda r: r["buyer"] == "PineCo", limit_usd="5728.05")
        self.change("invoices", lambda r: r["invoice"] == "V-1", due=DAY)
        self.loan("0.07", "0.01", "10")
        self.change("credit", lambda _: True, annual_pct="365")
        self.write("payments", [dict(sale="South80", bid=m, day="10", share_pct="100")
                                for m in ("Fork", "Valley", "Ridge")])
        # All proceeds arrive at maturity. A late mill contributes nothing
        # to repayment. Ten days of interest are exactly 10% before rounding.
        loads = {r["load"]: r["product"] for r in self.read("loads")}
        prices = {(r["bid"], r["product"]): Decimal(r["price_usd"]) for r in self.read("rates")}
        choices = {(): [], ("--cover-late",): [], ("--cover-buyer-late", "1"): []}
        # The three loads together cannot gross more than 16 cents, so
        # 16 new cents cover even routing every load to a single buyer.
        for total in range(17):
            for pine in range(total + 1):
                split = dict(PineCo=pine, Union=total - pine)
                for score, routes in self.enumerate_small_market(split):
                    net, cost = score[0], -score[1]
                    available = total + 1
                    draw = cost + 1 - available if cost > available else 0
                    if draw > 7:
                        continue
                    gross = Counter()
                    for key, mill in routes.items():
                        gross[mill] += round(prices[mill, loads[key]] / 10)
                    interest = round(Decimal(draw) / 10)
                    earned = net - int(bool(draw)) - interest
                    for flags in choices:
                        lost = 0
                        if "--cover-late" in flags:
                            lost = max(gross.values(), default=0)
                        if "--cover-buyer-late" in flags:
                            lost = max(gross["Ridge"], gross["Fork"] + gross["Valley"])
                        received = sum(gross.values()) - lost
                        if received >= draw + interest:
                            choices[flags].append(((total, -earned, draw), split, routes))

        for flags, options in list(choices.items()):
            for pine, union in ((0, 7), (3, 2), (6, 0)):
                caps = ("--collection-cap", "PineCo", str(Decimal(pine) / 100),
                        "--collection-cap", "Union", str(Decimal(union) / 100))
                choices[flags + caps] = [o for o in options if o[1]["PineCo"] <= pine and o[1]["Union"] <= union]
        winners = set()
        for flags, options in choices.items():
            mode = ["--finance", *flags]
            ceiling = max(-key[1] for key, _, _ in options)
            for target in range(ceiling + 2):
                with self.subTest(flags=flags, target=target):
                    goal = self.report(*mode, "--collect-for", str(Decimal(target) / 100),
                                       budget="0.01")["collection_goal"]
                    outputs = ["minimum", "cash_only"]
                    if target > ceiling and "--collection-cap" in flags:
                        outputs.append("best_within_caps")
                    else:
                        self.assertNotIn("best_within_caps", goal)
                    for name in outputs:
                        answer = goal[name]
                        required = ceiling if name == "best_within_caps" else target
                        best = min((key for key, _, _ in options if -key[1] >= required
                                    and (name != "cash_only" or not key[2])), default=None)
                        if not best:
                            self.assertIsNone(answer)
                            continue
                        paid = Counter()
                        for part in answer["targets"]:
                            paid[part["buyer"]] += part["target_cents"]
                        actual = answer["collection_cents"], -answer["decision_net_cents"], answer["scheduled"]["draw_cents"]
                        self.assertEqual(actual, best)
                        self.assertIn((best, dict(PineCo=paid["PineCo"], Union=paid["Union"]), answer["routes"]), options)
                        if name == "minimum":
                            winners.add((flags, answer["facility"]))
        self.assertIn(((), "Draw"), winners)
        self.assertIn((("--cover-late",), "Cash"), winners)
        self.assertIn((("--cover-buyer-late", "1"), "Cash"), winners)

    def test_cash_deadline_changes_routes_and_survives_export(self):
        flags = ("--finance", "--cash-by", "15", "3000")
        result = self.job_funded("17049.20", "--cash-floor", "500", *flags)
        self.assertEqual(result["selected"], "Local")
        local = result["offers"]["Local"]
        self.assertEqual((local["net_cents"], local["cash_by"]["minimum_cents"]), (505920, 305475))
        self.assertEqual(len(local["routes"]), 10)
        original = self.report("--finance")["offers"]["Local"]
        self.assertEqual(next(e["cash_cents"] for e in original["events"] if e["day"] == 15), 217665)
        self.assertNotEqual(local["routes"], original["routes"])
        exact = self.report("--finance", "--cash-by", "15", "2176.65")["offers"]["Local"]
        above = self.report("--finance", "--cash-by", "15", "2176.66")["offers"]["Local"]
        self.assertEqual(exact["routes"], original["routes"])
        self.assertLess(above["net_cents"], original["net_cents"])
        robust = self.report(*flags, "--cover-late")
        chosen = robust["offers"][robust["selected"]]
        self.assertEqual((robust["selected"], len(chosen["routes"]), chosen["decision_net_cents"]),
                         ("Local", 7, 407219))
        self.assertEqual(chosen["cash_by"]["delayed_mill"], "Fork")
        self.assertEqual(chosen["cash_by"]["minimum_cents"], 307229)
        self.assertIn("minimum $3,072.29 with Fork late", self.cli(*flags, "--cover-late"))
        export = self.run_tool("--next-loads", DAY, "--job-cash", "17049.20", "--cash-floor", "500",
                               *flags, "--cover-late", "--dispatch-csv")
        rows = list(csv.DictReader(io.StringIO(export)))
        self.assertEqual({r["load"]: r["bid"] for r in rows if r["action"] == "ship"}, chosen["routes"])
        self.assertEqual({(r["facility"], r["cash_day"], r["required_cash_usd"], r["minimum_cash_usd"],
                           r["cash_floor_usd"]) for r in rows}, {("Local", "15", "3000.00", "3072.29", "500.00")})

    def test_cash_deadline_collection_changes_the_decision_only_after_clearance(self):
        flags = ("--finance", "--cash-by", "15", "3000", "--cover-buyer-late", "6")
        args = (*flags, "--collect-for", "400", "--collection-cap", "PineCo")
        too_little = self.report(*args, "492.99")["collection_goal"]
        self.assertIsNone(too_little["minimum"])
        self.assertEqual(too_little["best_within_caps"]["decision_net_cents"], 0)
        result = self.report(*args, "493")
        self.assertEqual(result["best"]["routes"], {})
        need = result["collection_goal"]["minimum"]
        self.assertEqual((need["collection_cents"], need["routes"], need["decision_net_cents"]),
                         (49300, {"T11": "Valley"}, 40700))
        self.assertEqual(need["one_cent_less"]["reason"], "cash_by")
        self.assertEqual(need["one_cent_less"]["minimum_cents"], 299999)
        self.assertEqual(need["scheduled"]["cash_by"]["minimum_cents"], 300000)
        self.assertEqual(need["scheduled"]["cash_by"]["delayed_buyer"], "Union")
        self.write("receipts", self.read("receipts") + [
            dict(sale="South80", buyer="PineCo", receipt="NEW", received=DAY, cleared=DAY,
                 returned="2026-12-16", amount_usd="493")])
        self.write("applications", self.read("applications") + [
            dict(sale="South80", receipt="NEW", invoice=t["invoice"], part=t["part"], applied=DAY,
                 amount_usd=Decimal(t["target_cents"]) / 100) for t in need["targets"]])
        replay = self.job_funded("16549.20", *flags)
        self.assertEqual(replay["best"]["routes"], need["routes"])
        self.assertEqual(replay["offers"]["Cash"]["cash_by"], need["scheduled"]["cash_by"])
        self.assertEqual(self.job_funded("16549.20", *flags, day="2026-12-18")["best"]["routes"], {})
        financed = self.report("--finance", "--cash-by", "15", "3000", "--collect-for", "5100")
        need = financed["collection_goal"]["minimum"]
        self.assertEqual((need["facility"], need["collection_cents"], need["one_cent_less"]["reason"]),
                         ("Local", 32196, "cash_by"))
        self.assertEqual(need["scheduled"]["cash_by"]["minimum_cents"], 300000)

    def test_cash_deadline_day_zero_and_post_maturity_delays(self):
        self.select("T11")
        self.change("loads", lambda _: True, locked="1")
        flags = ("--finance", "--cash-by", "0", "3000")
        self.assertEqual(self.cli(*flags, "--dispatch-csv", status=1), "")
        self.assertIsNone(self.report(*flags, status=1)["best"])
        self.change("payments", lambda r: r["bid"] == "Valley", day="0")
        credited = self.report(*flags)["offers"]["Cash"]
        self.assertEqual(credited["cash_by"]["minimum_cents"], 340700)
        self.assertIsNone(self.report(*flags, "--cover-late", status=1)["best"])
        self.change("payments", lambda r: r["bid"] == "Valley", day="15")
        # Cash has no maturity. Slips of two or more days lose the whole
        # receipt at this checkpoint even though a one-day slip would fit.
        self.assertIsNone(self.report("--finance", "--cash-by", "16", "3000", "--cover-buyer-late", "2",
                                      status=1)["best"])
        for args in [("--cash-by", "1", "1"), ("--finance", "--cash-by", "-1", "1"),
                     (*flags, "--cash-by", "1", "0"),
                     ("--finance", "--cash-by", "100000", "1"), ("--finance", "--cash-by", "2", "-1"),
                     ("--finance", "--cash-by", "1", "1.001")]:
            self.cli(*args, status=2)

    def test_repaid_loan_still_needs_late_cash_after_maturity(self):
        self.select("T07", "T11")
        self.change("loads", lambda _: True, locked="1")
        self.change("loads", lambda r: r["load"] == "T07", current_bid="Ridge")
        self.change("payments", lambda r: r["bid"] == "Ridge", day="1")
        self.loan("500", "0", "10")
        # Ridge covers the $78.68 draw long before day 10. Valley's day 15
        # receipt can still miss day 16 after repayment.
        args = ("--finance", "--cover-buyer-late", "2", "--cash-by", "16")
        result = self.report(*args, "1800.52", budget=1000)
        plan = result["offers"]["Draw"]
        self.assertEqual(plan["draw_cents"], 7868)
        self.assertEqual(plan["cash_by"], dict(day=16, required_cents=180052, minimum_cents=180052,
                                                scheduled_cents=270052, gap_cents=0, delayed_buyer="Union",
                                                delayed_mills=["Valley"], delay_days=2))
        self.assertEqual(self.cli(*args, "1800.53", "--dispatch-csv", budget=1000, status=1), "")

    def test_cash_deadline_against_all_small_routes_and_payment_splits(self):
        self.select("T02", "T07", "T11")
        self.change("loads", lambda _: True, quantity="0.001")
        self.change("buyers", lambda r: r["buyer"] == "Union", limit_usd="6200.07")
        self.change("buyers", lambda r: r["buyer"] == "PineCo", limit_usd="5728.05")
        self.change("invoices", lambda r: r["invoice"] == "V-1", due=DAY)
        self.loan("0.07", "0.01", "10")
        self.change("credit", lambda _: True, annual_pct="365")
        self.write("payments", [dict(sale="South80", bid=m, day="10", share_pct="100")
                                for m in ("Fork", "Valley", "Ridge")])
        grades = {r["load"]: r["product"] for r in self.read("loads")}
        prices = {(r["bid"], r["product"]): Decimal(r["price_usd"]) for r in self.read("rates")}
        # Day ten is both checkpoint and maturity. A slip costs the entire
        # installment that day. Principal earns 10% interest before rounding.
        choices = {(): [], ("--cover-late",): [], ("--cover-buyer-late", "2"): []}
        for pine, union in itertools.product(range(5), repeat=2):
            amount = pine + union
            opening = 1 + amount
            for score, routes in self.enumerate_small_market(dict(PineCo=pine, Union=union)):
                cost = -score[1]
                draw = cost + 1 - opening if cost > opening else 0
                if draw > 7:
                    continue
                gross = Counter()
                for key, mill in routes.items():
                    gross[mill] += round(prices[mill, grades[key]] / 10)
                charges = int(bool(draw)) + round(Decimal(draw) / 10)
                earned = score[0] - charges
                for flags in choices:
                    loss = 0
                    if "--cover-late" in flags:
                        loss = max(gross.values(), default=0)
                    if "--cover-buyer-late" in flags:
                        loss = max(gross["Ridge"], gross["Fork"] + gross["Valley"])
                    free = opening + earned - loss
                    if free >= 0:
                        choices[flags].append(((amount, -earned, draw), free, routes))
        for flags, choices_for_delay in choices.items():
            for required in (1, 4, 9):
                feasible = [(key, free, routes) for key, free, routes in choices_for_delay if free >= required]
                current = [key for key, _, _ in feasible if key[0] == 0]
                for target in (0, 4, 10):
                    case = self.report("--finance", "--cash-by", "10", str(Decimal(required) / 100),
                                       "--collect-for", str(Decimal(target) / 100), *flags,
                                       "--collection-cap", "PineCo", "0.04", "--collection-cap", "Union", "0.04",
                                       budget="0.01", status=0 if current else 1)
                    if current:
                        actual = case["offers"][case["selected"]]
                        self.assertEqual((0, -actual["decision_net_cents"], actual["draw_cents"]), min(current))
                    goal = case["collection_goal"]
                    for name in ("minimum", "cash_only", "best_within_caps"):
                        if name == "best_within_caps" and goal["minimum"]:
                            continue
                        minimum = max((-k[1] for k, _, _ in feasible), default=0) if name == "best_within_caps" else target
                        best = min((k for k, _, _ in feasible if -k[1] >= minimum
                                    and (name != "cash_only" or not k[2])), default=None)
                        answer = goal[name]
                        if best is None:
                            self.assertIsNone(answer)
                            continue
                        self.assertEqual((answer["collection_cents"], -answer["decision_net_cents"],
                                          answer["scheduled"]["draw_cents"]), best)
                        self.assertIn((best, answer["scheduled"]["cash_by"]["minimum_cents"], answer["routes"]),
                                      feasible)

    def test_payouts_fund_two_dates_without_reusing_the_first_receipts(self):
        # Checking only the first payout misses a $338.05 shortfall by day 30.
        before = self.report("--finance", "--cash-by", "15", "3000")["offers"]["Local"]
        self.assertEqual(next(e["cash_cents"] for e in before["events"] if e["day"] == 30), 666195)
        flags = ("--finance", "--pay-by", "30", "4000", "--pay-by", "15", "3000")
        actual = self.job_funded("17049.20", "--cash-floor", "500", *flags)
        self.assertEqual(actual["selected"], "Local")
        plan = actual["offers"]["Local"]
        self.assertEqual((len(plan["routes"]), plan["net_cents"], plan["draw_cents"]), (9, 484619, 348756))
        self.assertEqual([(r["day"], r["cumulative_cents"], r["minimum_remaining_cents"]) for r in plan["payouts"]],
                         [(15, 300000, 38429), (30, 700000, 13549)])
        rows = list(csv.DictReader(io.StringIO(self.cli(*flags, "--dispatch-csv"))))
        self.assertEqual({r["load"]: r["bid"] for r in rows if r["action"] == "ship"}, plan["routes"])
        self.assertEqual({(r["day_15_payout_usd"], r["day_30_minimum_remaining_usd"]) for r in rows},
                         {("3000.00", "135.49")})
        # Same-day free cash is tested after the payout. It can be spent later.
        keep = self.report(*flags, "--cash-by", "15", "384.29")["offers"]["Local"]
        self.assertEqual(keep["routes"], plan["routes"])
        self.assertEqual(keep["cash_by"]["minimum_cents"], 38429)
        change = self.report(*flags, "--cash-by", "15", "384.30")["offers"]["Local"]
        self.assertLess(change["net_cents"], plan["net_cents"])
        self.assertEqual(self.cli(*flags, "--cover-late", "--dispatch-csv", status=1), "")

    def test_payouts_collect_just_enough_for_both_dates_or_explain_the_cap(self):
        flags = ("--finance", "--pay-by", "15", "3000", "--pay-by", "30", "4000", "--collect-for", "5000")
        report = self.report(*flags)
        need = report["collection_goal"]["minimum"]
        self.assertEqual((need["collection_cents"], need["decision_net_cents"], need["facility"]),
                         (30163, 509562, "Local"))
        self.assertEqual(need["targets"][0]["invoice"], "R-1")
        self.assertNotEqual(report["best"]["routes"], need["routes"])
        self.assertEqual(need["scheduled"]["payouts"][-1]["minimum_remaining_cents"], 0)
        why = need["one_cent_less"]
        self.assertEqual((why["reason"], why["day"], why["gap_cents"]), ("payout", 30, 1))
        self.assertIn("day 30 payout short by $0.01", self.cli(*flags))
        for amount in ("301.62", "301.63"):
            goal = self.report(*flags, "--collection-cap", "PineCo", amount)["collection_goal"]
            self.assertEqual(goal["minimum"], need if amount == "301.63" else None)
        capped = self.report(*flags, "--collection-cap", "PineCo", "100")["collection_goal"]
        self.assertIsNone(capped["minimum"])
        fallback = capped["best_within_caps"]
        self.assertEqual((fallback["collection_cents"], fallback["decision_net_cents"]), (9989, 497147))
        self.assertEqual(fallback["scheduled"]["payouts"][1]["minimum_remaining_cents"], 1566)

    def test_payouts_day_zero_late_and_unavailable_cash(self):
        self.select("T11")
        self.change("loads", lambda _: True, locked="1")
        self.change("payments", lambda r: r["bid"] == "Valley", day="0")
        self.loan("500", "0", "2")
        flags = ("--finance", "--pay-by", "0", "100", "--pay-by", "1", "337")
        exact = self.report(*flags, budget=30)["offers"]["Draw"]
        self.assertEqual(exact["payouts"][1]["minimum_remaining_cents"], 0)
        self.assertEqual(self.cli(*flags, "--cover-late", "--dispatch-csv", budget=30, status=1), "")
        # Even on a cash shift, a late receipt can miss the second payout.
        self.change("payments", lambda r: r["bid"] == "Valley", day="15")
        cash = ("--finance", "--pay-by", "0", "1", "--pay-by", "16", "900", "--cover-buyer-late", "2")
        self.assertIsNone(self.report(*cash, budget=494, status=1)["best"])
        allowed = self.report(*cash, budget=1394)["offers"]["Cash"]
        self.assertEqual(allowed["payouts"][1]["delay_days"], 2)
        self.assertEqual(allowed["payouts"][1]["minimum_remaining_cents"], 0)

    def test_payouts_with_trucks_already_dispatched(self):
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        flags = (*resume, "--finance", "--cover-buyer-late", "2", "--pay-by", "15", "300",
                 "--pay-by", "16", "200", "--max-changes", "1")
        result = self.report(*flags, budget=1200)
        self.assertNotIn("T05", result["best"]["routes"])
        change, = csv.DictReader(io.StringIO(self.cli(*flags, "--changes-csv", budget=1200)))
        self.assertEqual(change["load"], result["progress"]["changes"][0]["load"])
        self.assertEqual(change["day_16_payout_usd"], "200.00")
        self.assertEqual(self.cli(*flags, "--pay-by", "0", "1200", "--changes-csv", budget=1200, status=1), "")

    def test_payouts_refuse_bad_dates_and_amounts(self):
        self.cli("--pay-by", "1", "1", status=2)
        for day, amount in [("-1", "1"), ("100000", "1"), ("１", "1"), ("1.5", "1"), ("1", "0"),
                            ("1", "-1"), ("2", "0.001"), ("015", "1")]:
            self.cli("--finance", "--pay-by", "15", "1", "--pay-by", day, amount, status=2)

    def test_payouts_against_all_small_allocations_routes_and_delays(self):
        # Three loads, two buyers with 0..4 cents each to allocate, one loan.
        # Price whole routes and service a separate integer ledger through day 9.
        self.select("T02", "T07", "T11")
        self.change("loads", lambda _: True, quantity="0.001")
        self.change("buyers", lambda r: r["buyer"] == "Union", limit_usd="6200.07")
        self.change("buyers", lambda r: r["buyer"] == "PineCo", limit_usd="5728.05")
        self.change("invoices", lambda r: r["invoice"] == "V-1", due=DAY)
        self.loan("0.07", "0.01", "8")
        self.change("credit", lambda _: True, annual_pct="365")
        self.write("payments", [dict(sale="South80", bid=m, day=str(d), share_pct=str(share))
                                for m, d, share in [("Fork", 2, 50), ("Fork", 7, 50),
                                                    ("Ridge", 5, 100), ("Valley", 3, 100)]])
        grades = {r["load"]: r["product"] for r in self.read("loads")}
        prices = {(r["bid"], r["product"]): Decimal(r["price_usd"]) for r in self.read("rates")}
        policies = {(): [{}], ("--cover-late",): [{}, {"Fork": 1}, {"Valley": 1}, {"Ridge": 1}],
                    ("--cover-buyer-late", "2"): [{}, {"Ridge": 1}, {"Ridge": 2},
                                                 {"Fork": 1, "Valley": 1}, {"Fork": 2, "Valley": 2}]}

        def ledger(gross, opening, cost, delay):
            debt = cost + 1 - opening if cost > opening else 0
            if debt > 7:
                return None
            free = max(0, opening - cost)
            receipts = Counter()
            half = round(Decimal(gross["Fork"]) / 2)
            receipts[2 + delay.get("Fork", 0)] += half
            receipts[7 + delay.get("Fork", 0)] += gross["Fork"] - half
            receipts[3 + delay.get("Valley", 0)] += gross["Valley"]
            receipts[5 + delay.get("Ridge", 0)] += gross["Ridge"]
            balances = {}
            last = 0
            for day in range(10):
                if receipts[day]:
                    charge = round(Decimal(debt * (day - last)) / 100)
                    last = day
                    # A charge never exceeds one cent on this tiny line.
                    available = receipts[day] - charge
                    free += max(0, available - debt)
                    debt = max(0, debt - available)
                if day == 8 and debt:
                    return None
                balances[day] = free
            return balances

        alternatives = {key: [] for key in policies}
        for pine, union in itertools.product(range(5), repeat=2):
            amount = pine + union
            opening = 1 + amount
            for score, routes in self.enumerate_small_market(dict(PineCo=pine, Union=union)):
                cost = -score[1]
                gross = Counter()
                for key, mill in routes.items():
                    gross[mill] += round(prices[mill, grades[key]] / 10)
                for flags, delays in policies.items():
                    rows = [ledger(gross, opening, cost, delay) for delay in delays]
                    if None in rows:
                        continue
                    low = {day: min(r[day] for r in rows) for day in range(10)}
                    draw = cost + 1 - opening if cost > opening else 0
                    alternatives[flags].append(((amount, opening - low[9], draw), low, routes))
        seen = set()
        for flags, options in alternatives.items():
            for first, a, second, b in [(3, 1, 7, 4), (5, 4, 8, 3), (7, 1, 9, 2)]:
                feasible = []
                for key, low, routes in options:
                    remaining = (low[first] - a, low[second] - a - b)
                    tested = low[7] - a - (b if second <= 7 else 0)
                    if min(remaining) >= 0 and tested >= 1:
                        feasible.append((key, remaining, tested, routes))
                current = [key for key, *_ in feasible if not key[0]]
                for target in (0, 5, 10):
                    args = ("--finance", "--pay-by", str(first), f"0.0{a}", "--pay-by", str(second), f"0.0{b}",
                            "--cash-by", "7", "0.01", "--collect-for", str(Decimal(target) / 100), *flags,
                            "--collection-cap", "PineCo", "0.04", "--collection-cap", "Union", "0.04")
                    case = self.report(*args, budget="0.01", status=0 if current else 1)
                    if current:
                        selected = case["offers"][case["selected"]]
                        self.assertEqual((0, -selected["decision_net_cents"], selected["draw_cents"]), min(current))
                    goal = case["collection_goal"]
                    for name in ("minimum", "cash_only", "best_within_caps"):
                        if name == "best_within_caps" and goal["minimum"]:
                            continue
                        limit = max((-k[1] for k, *_ in feasible), default=0) if name == "best_within_caps" else target
                        best = min((k for k, *_ in feasible if -k[1] >= limit and (name != "cash_only" or not k[2])),
                                   default=None)
                        answer = goal[name]
                        if best is None:
                            self.assertIsNone(answer)
                            continue
                        plan = answer["scheduled"]
                        seen.add(answer["facility"])
                        self.assertEqual((answer["collection_cents"], -answer["decision_net_cents"], plan["draw_cents"]),
                                         best)
                        balances = tuple(r["minimum_remaining_cents"] for r in plan["payouts"])
                        self.assertIn((best, balances, plan["cash_by"]["minimum_cents"], answer["routes"]), feasible)
        self.assertEqual(seen, {"Cash", "Draw"})

    def test_grace_compares_extensions_without_replacing_the_original_decision(self):
        flags = ("--finance", "--pay-by", "30", "4000", "--pay-by", "15", "3000",
                 "--cover-late", "--collect-for", "5000")
        output = self.report(*flags, "--payout-grace", "365", status=1)
        study = output.pop("payout_grace")
        self.assertEqual(output, self.report(*flags, status=1))
        self.assertEqual((study["first_funded_days"], study["first_target_days"],
                          study["first_without_collection_days"]), (1, 1, 16))
        self.assertEqual([(w["first_days"], w["last_days"]) for w in study["windows"]], [(0, 0), (1, 15), (16, 365)])
        none, first, later = study["windows"]
        self.assertIsNone(none["current"])
        self.assertIsNone(none["for_target"])
        self.assertEqual(first["current"]["decision_net_cents"], 476449)
        offer = first["for_target"]
        self.assertEqual((offer["facility"], offer["collection_cents"], offer["decision_net_cents"]),
                         ("Season", 38392, 501333))
        self.assertEqual([(r["invoice"], r["target_cents"]) for r in offer["targets"]],
                         [("R-1", 38080), ("R-2", 312)])
        self.assertEqual([(r["day"], r["minimum_remaining_cents"]) for r in offer["payouts"]],
                         [(16, 24880), (31, 0)])
        self.assertEqual(later["for_target"]["collection_cents"], 0)
        self.assertEqual(later["current"]["decision_net_cents"], 506727)
        for amount, first_day in (("383.91", 16), ("383.92", 1)):
            limited = self.report(*flags, "--payout-grace", "16", "--collection-cap", "PineCo", amount, status=1)
            self.assertEqual(limited["payout_grace"]["first_target_days"], first_day)
        text = self.cli(*flags, "--payout-grace", "16", status=1)
        self.assertIn("original dates still control dispatch", text)
        self.assertIn("Target with $383.92 collected", text)
        self.assertIn("Pay $4,000.00 on day 31", text)

    def test_grace_keeps_fixed_cash_test_and_combines_transfers_after_delays(self):
        self.select("T11")
        self.change("loads", lambda _: True, locked="1")
        # With exactly $493 at opening, all funds are tied up in this load.
        # Valley pays $900 on day 15 or up through day 18 when delayed.
        flags = ("--finance", "--pay-by", "1", "100", "--pay-by", "5", "150",
                 "--cover-buyer-late", "3", "--payout-grace", "25")
        study = self.report(*flags, budget=493, status=1)["payout_grace"]
        self.assertEqual(study["first_funded_days"], 17)
        grouped, = study["windows"][-1]["current"]["payouts"]
        self.assertEqual((grouped["requested_days"], grouped["day"], grouped["amount_cents"],
                          grouped["minimum_remaining_cents"]), ([1, 5], 18, 25000, 65000))
        # $800 must be free after the first $100 payment on day 18.
        fixed = self.report(*flags, "--cash-by", "18", "800", budget=493, status=1)["payout_grace"]
        plan = fixed["windows"][-1]["current"]
        self.assertEqual([r["day"] for r in plan["payouts"]], [18, 19])
        self.assertEqual(plan["cash_by"]["minimum_cents"], 80000)
        impossible = self.report(*flags, "--cash-by", "17", "1", budget=493, status=1)["payout_grace"]
        self.assertIsNone(impossible["first_funded_days"])
        self.assertEqual(impossible["windows"], [dict(first_days=0, last_days=25, current=None)])

    def test_grace_preserves_earlier_cash_and_handles_a_funded_idle_shift(self):
        self.select("T11")
        flags = ("--finance", "--pay-by", "0", "100", "--pay-by", "5", "250", "--payout-grace", "30")
        report = self.report(*flags, budget=600)
        self.assertEqual(report["best"]["routes"], {})
        study = report["payout_grace"]
        self.assertEqual(study["first_funded_days"], 0)
        idle, full = study["windows"]
        self.assertEqual((idle["current"]["routes"], idle["last_days"]), ({}, 9))
        self.assertEqual((full["first_days"], full["current"]["routes"]), (10, {"T11": "Valley"}))
        self.assertEqual([r["day"] for r in full["current"]["payouts"]], [0, 15])
        self.assertNotIn("for_target", full)
        self.assertNotIn("first_target_days", study)

    def test_grace_respects_dispatch_changes_and_job_reserves(self):
        resume = self.original_dispatch()
        self.transit("South80,T05,Fork")
        flags = (*resume, "--finance", "--max-changes", "0", "--pay-by", "0", "200", "--payout-grace", "45")
        report = self.job_funded("17049.20", "--cash-floor", "500", *flags)
        self.assertEqual(report["job_cash"]["in_transit_reserve_cents"], 53088)
        routes = report["progress"]["original_routes"]
        self.assertTrue(routes)
        self.assertNotIn("T05", routes)
        for window in report["payout_grace"]["windows"]:
            self.assertEqual(window["current"]["routes"], routes)
        self.assertIn("--payout-grace", self.cli(*flags, "--changes-csv", status=2))
        self.assertIn("--payout-grace", self.cli(*flags, "--progress-csv", status=2))

    def test_grace_rejects_ambiguous_requests_and_keeps_zero_as_one_calendar(self):
        args = ("--finance", "--pay-by", "15", "3000", "--payout-grace")
        for n in ("-1", "1.2", "366", "１"):
            self.cli(*args, n, status=2)
        self.cli(*args, "4", "--payout-grace", "5", status=2)
        self.cli(*args, "1", "--dispatch-csv", status=2)
        self.cli("--finance", "--payout-grace", "2", status=2)
        self.cli("--finance", "--pay-by", "99999", "1", "--payout-grace", "1", status=2)
        self.select("T11")
        study = self.report(*args, "0")["payout_grace"]
        self.assertEqual([(r["first_days"], r["last_days"]) for r in study["windows"]], [(0, 0)])

    def test_grace_windows_match_every_day_and_conditional_route(self):
        self.select("T02", "T07", "T11")
        self.write("payments", [dict(sale="South80", bid=m, day=str(day), share_pct=str(share))
                                for m, day, share in [("Fork", 1, 70), ("Fork", 9, 30),
                                                      ("Ridge", 6, 100), ("Valley", 4, 100)]])
        self.loan("1400", "10", "6")
        self.change("credit", lambda _: True, annual_pct="10")
        self.change("buyers", lambda r: r["buyer"] == "PineCo", limit_usd="7600")
        seen = set()
        for flags in [(), ("--cover-late",), ("--cover-buyer-late", "2", "--cover-late")]:
            common = ("--finance", "--cash-by", "4", "100", "--collect-for", "1900",
                      "--collection-cap", "PineCo", "850", *flags)

            def run(extra, *mode):
                return self.report(*common, "--pay-by", str(extra), "400",
                                   "--pay-by", str(3 + extra), "500", *mode, budget=1000)

            all_days = run(0, "--payout-grace", "12")
            study = all_days.pop("payout_grace")
            expanded = [(day, w) for w in study["windows"] for day in range(w["first_days"], w["last_days"] + 1)]
            self.assertEqual([d for d, _ in expanded], list(range(13)))
            for day, window in expanded:
                direct = run(day)
                if not day:
                    self.assertEqual(all_days, direct)
                actual = direct["offers"][direct["selected"]]
                winner = window["current"]
                for field in ("routes", "draw_cents", "decision_net_cents", "interest_cents"):
                    self.assertEqual(winner[field], actual[field])
                need, offer = direct["collection_goal"]["minimum"], window["for_target"]
                self.assertEqual(need is None, offer is None)
                if need:
                    seen.add(bool(need["collection_cents"]))
                    for field in ("routes", "collection_cents", "targets", "decision_net_cents", "facility"):
                        self.assertEqual(need[field], offer[field])
                    self.assertEqual(need["scheduled"]["events"], offer["events"])
                for plan in (winner, offer):
                    if plan:
                        self.assertLessEqual(plan["needed_days"], day)
                        self.assertEqual([d for r in plan["payouts"] for d in r["requested_days"]], [0, 3])
                        self.assertGreaterEqual(plan["cash_by"]["minimum_cents"], 10000)
        self.assertEqual(seen, {True, False})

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
            receipts = Counter()
            receipts[10 + delayed.get("Fork", 0)] += fork
            receipts[15 + delayed.get("Valley", 0)] += gross["Valley"]
            receipts[30 + delayed.get("Ridge", 0)] += gross["Ridge"]
            receipts[45 + delayed.get("Fork", 0)] += gross["Fork"] - fork
            last = carry = charges = 0
            for day, payment in sorted(receipts.items()):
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

        for args in (("--finance",), ("--finance", "--cover-late"),
                     ("--finance", "--cover-buyer-late", "1"),
                     ("--finance", "--cover-late", "--cover-buyer-late", "20")):
            data = self.report(*args, budget=1350)
            cases = [{}]
            if "--cover-late" in args:
                cases.extend({m: 1} for m in ("Fork", "Valley", "Ridge"))
            if "--cover-buyer-late" in args:
                for days in range(1, int(args[-1]) + 1):
                    cases.extend([{"Ridge": days}, {"Fork": days, "Valley": days}])
            for terms in self.read("credit"):
                result = data["offers"][terms["facility"]]
                candidates = []
                for score, routes in choices:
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
