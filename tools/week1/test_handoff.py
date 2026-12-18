"""Unit mutations of the independent release population. No live contacts."""
import sys
import unittest
from pathlib import Path

import handoff
import manifest
import testsupport

sys.path.insert(0, str(handoff.ROOT / "e2e"))
from data_week1_handoff import POPULATION, inputs


class HandoffTests(testsupport.Base):
    def setUp(self):
        super().setUp()
        self.args = inputs(self.env, POPULATION)
        self.sel = Path(self.env.selection)
        self.sources = Path(self.args[2])
        self.resolvers = Path(self.args[4])
        self.consumers = Path(self.args[6])

    def check(self):
        return manifest.reconcile(manifest.load_manifest(self.env.manifest), manifest.load_selection(self.sel),
                                  self.sources, self.resolvers, self.consumers)

    def test_explicit_rename_and_two_vintages(self):
        result = self.check()
        self.assertEqual(result["problems"], [])
        by_pub = lambda name: [b for b in result["bindings"] if b["publisher"] == name]
        self.assertEqual([b["catalog"] for b in by_pub("tamu.ttpt")], ["tx.tfs.ttpt"] * 2)
        self.assertEqual([b["vintage"] for b in by_pub("wadnr.auction_results")], ["sale1-first", "sale2-first"])
        self.assertEqual([b["stream"] for b in by_pub("usfs.fiadb")], ["ga.fia.plot_grm", "none"])

    def test_missing_and_draft(self):
        self.sources.write_text("")
        self.assertEqual(self.check()["missing"], sorted(manifest.LAUNCH))
        self.assertEqual(self.env.run(*self.args)[0], 8)
        self.assertEqual(self.server.requests, 0)

    def test_pending_holds_follow_exact_map_until_both_issues_recover(self):
        for pub, _, _, _, label in POPULATION:
            if pub != "tamu.ttpt":
                self.server.routes["/" + label] = {"body": label.encode()}
        self.server.routes["/terms"] = {"body": testsupport.TERMS_BODY}
        self.consumers.write_text(self.consumers.read_text() +
                                  "tamu.ttpt,GATE-FCST-01,forecast, eligibility\n"
                                  "tamu.ttptx,BD-999,unrelated source\n")
        args = ["--consumers", str(self.consumers)]
        holds = ["BD-103", "BD-110", "BD-114", "GATE-FCST-01"]
        for mode in ([], ["--verify-only"], ["--retry-pending"]):
            code, lines, _ = self.env.run(*args, *mode)
            self.assertEqual(code, 4)
            summary = lines[0]["summary"]
            self.assertEqual(summary["dependent_gates_held"], holds)
            self.assertEqual([r["dependents_held"] for r in summary["pending_rows"]], [holds, holds])
        self.server.routes["/pine-old"] = {"body": b"first"}
        code, lines, _ = self.env.run(*args, "--retry-pending")
        self.assertEqual(code, 4)
        self.assertEqual(lines[0]["summary"]["pending"], 1)
        self.assertEqual(lines[0]["summary"]["dependent_gates_held"], holds)
        self.server.routes["/pine-new"] = {"body": b"second"}
        code, lines, _ = self.env.run(*args, "--retry-pending")
        self.assertEqual(code, 0)
        self.assertEqual(lines[0]["summary"]["dependent_gates_held"], [])

    def test_invalid_consumer_map_stops_before_capture_or_retry(self):
        original = self.consumers.read_text()
        for invalid in ("# STATUS: DRAFT\n" + original, original.replace("tamu.ttpt,", "tamu.ttptx,"),
                        original + "tamu.ttpt,BD-110,duplicate\n", original + "bad row\n"):
            self.consumers.write_text(invalid)
            for mode in ([], ["--retry-pending"]):
                code, lines, _ = self.env.run("--consumers", str(self.consumers), *mode)
                self.assertEqual(code, 8)
                self.assertEqual(lines[0]["refusal"]["name"], "ReleaseBindingMismatch")
                self.assertEqual((self.server.requests, self.env.tree()), (0, []))

    def test_ambiguous_selection_refuses_before_io(self):
        original = self.sel.read_text()
        for bad in (original + original, original.replace("tier=T1", "tier=T1 | tier=T3", 1)):
            self.sel.write_text(bad)
            self.assertEqual(self.env.run(*self.args)[0], 8)
            self.assertEqual(self.server.requests, 0)

    def test_single_changes(self):
        for path, old, new in (
            (self.sel, "**Owner", "**Owner review: unresolved**\n**Owner"),
            (self.sel, "approved", "unreviewed"),
            (self.sel, "state=GA", "state=TX"),
            (self.sel, "catalog=tx.tfs.ttpt", "catalog=tamu.ttpt"),
            (self.sel, "stream=wa.dnr.auction", "stream=none"),
            (self.sel, "tamu.ttpt 2026-01", "tamu.ttpt 2026-02"),
            (self.consumers, "tamu.ttpt,BD-110", "tamu.ttptx,BD-110"),
            (self.consumers, "source_key,", "# STATUS: DRAFT\nsource_key,"),
            (self.resolvers, "wa.dnr.sales", "tx.tfs.ttpt"),
            (self.resolvers, "wa.dnr.auction", "tx.ttpt.pine_saw"),
            (self.sources, "wa.dnr.sales", "tx.tfs.ttpt"),
        ):
            with self.subTest(old=old, new=new):
                original = path.read_text()
                self.assertIn(old, original)
                path.write_text(original.replace(old, new, 1))
                self.assertTrue(self.check()["problems"])
                self.assertEqual(self.env.run(*self.args)[0], 8)
                path.write_text(original)
        self.assertEqual(self.server.requests, 0)

    def test_prefix_does_not_cover_ttpt(self):
        rows = manifest.load_manifest(self.env.manifest)
        rows[0].source_id = "tamu.ttptx"
        self.assertTrue(manifest.expected_issue_errors(rows, True))

    def test_changed_bytes_under_one_release_cannot_inherit_first_vintage(self):
        self.server.routes["/terms"] = {"body": testsupport.TERMS_BODY}
        self.server.routes["/pine-old"] = {"body": b"first"}
        self.assertEqual(self.env.run()[0], 4)
        self.assertEqual(self.env.run(*self.args)[0], 4)
        reviewed = self.sel.read_text()
        for field in ("verified=2026-11-28", "tier=T1"):
            self.sel.write_text(reviewed.replace(field, "", 1))
            self.assertEqual(self.env.run(*self.args)[0], 8)
        self.sel.write_text(reviewed)
        self.server.routes["/pine-old"] = {"body": b"revision"}
        self.assertEqual(self.env.run()[0], 4)
        code, result, _ = self.env.run(*self.args)
        self.assertEqual(code, 8)
        self.assertEqual(result[-1]["refusal"]["name"], "AmbiguousVintage")

    def test_refuse_one_missing_and_one_surplus_even_at_equal_size(self):
        self.sel.write_text(self.sel.read_text().replace("sale1 ", "sale3 "))
        issues = self.check()["problems"]
        self.assertIn("unlisted selection wadnr.auction_results/sale3", issues)
        self.assertIn("unbound release wadnr.auction_results/sale1", issues)
