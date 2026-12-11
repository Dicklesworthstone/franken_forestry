"""Run with python3 -I planning/tools/test_m0_inventory.py -v."""
import json
import re
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from m0_inventory import ROOT, commands, gate_rows, inventory


class RepositoryTest(unittest.TestCase):
    def test_plan_and_generated_handlers_match_repeatable_cli(self):
        plan = (ROOT / "COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md").read_text()
        m0 = plan.split("### 40.2 ", 1)[1].split("### 40.3 ", 1)[0]
        exits = re.findall(r"GATE-[A-Z0-9-]+[a-z]?", m0.split("**Exit gates.**", 1)[1])
        self.assertEqual(len(exits), 24)
        verbs = ROOT / "crates/fforest-cli/src/verbs"
        rows = tomllib.loads((ROOT / "registries/verbs.toml").read_text())["verb"]
        names = {row["name"] for row in rows if row["milestone"] == "M0"}
        handlers = re.findall(
            r'VerbDef \{ name: "([^"]+)".*?handler: crate::handlers::',
            (verbs / "generated/table.rs").read_text(),
        )
        inputs = [
            ROOT / "planning/beads/gate_beads.tsv", ROOT / "registries/gates.toml",
            ROOT / "registries/verbs.toml", verbs / "placement.toml",
            *(ROOT / "docs/delivery/gates").glob("*/*.json"),
        ]
        before = [path.read_bytes() for path in inputs]
        cmd = [sys.executable, "-I", "planning/tools/m0_inventory.py"]
        output = subprocess.check_output(cmd, cwd=ROOT)
        self.assertEqual(output, subprocess.check_output(cmd, cwd=ROOT))
        self.assertEqual(before, [path.read_bytes() for path in inputs])
        report = json.loads(output)
        self.assertCountEqual(report["gates"].keys(), exits)
        self.assertEqual(report["counts"]["planned_gates"], len(exits))
        cli = report["commands"]
        self.assertEqual(cli["registered"], len(names))
        wired = [name for name in handlers if name in names]
        self.assertCountEqual(wired, names - set(cli["locked"]))
        self.assertEqual(cli["dispatch"], len(wired))
        self.assertEqual(sum(cli["families"].values()), len(wired))
        self.assertEqual(sum(cli["kinds"].values()), len(wired))
        print(json.dumps({"case": "repository", "plan": len(exits), "dispatch": len(wired),
                          "identical_bytes": True, "inputs_unchanged": True}, sort_keys=True))

    def test_ingest_effects_match_adapters_and_notice_writer(self):
        cli = commands(ROOT)
        effects = cli["known_ingest_effects"]
        source = (ROOT / "crates/fforest-cli/src/data.rs").read_text()
        # Inspect the actual receivers, including the read-classified ones.
        leaves = re.findall(r'invoke_ingest_leaf\(\s*"([^"]+)"', source)
        names = ["data " + (leaf if leaf == "license-check" else leaf.replace("-", " "))
                 for leaf in leaves]
        self.assertIn("data notice", names)
        self.assertCountEqual(effects["may_retain_result_in_FFOREST_STORE"], names)
        self.assertNotIn("data notice", cli["review_before_use"])
        writer = ROOT / "ingest/crates/fforest-ingest/src/licence/notice.rs"
        files = re.findall(r'fs::write\(out\.join\("([^"]+)"\)', writer.read_text())
        self.assertCountEqual(files, ["NOTICE.txt", "attribution.json"])
        self.assertCountEqual(effects["output_files"]["data notice"], ["<out>/" + f for f in files])
        self.assertEqual(effects["output_files"]["data corpus build"], ["<out>"])
        print(json.dumps({"case": "ingest", "commands": sorted(names), "files": files}))


class InventoryTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        registry = self.root / "registries"
        registry.mkdir()
        self.records = self.root / "docs/delivery/gates/A"
        self.records.mkdir(parents=True)
        self.roster = self.root / "planning/beads/gate_beads.tsv"
        self.roster.parent.mkdir(parents=True)
        self.roster.write_text(
            "milestone\tgate\tbead\nM0\tA\tBD-1\nM0\tB\tBD-2\nM0\tC\tBD-3\nM1\tD\tBD-4\n"
        )
        (registry / "gates.toml").write_text("""
            [[gate]]
            id = "A"
            runs = [{milestone="M0",scope="x"}, {milestone="M0",scope="y"}]
            [[gate]]
            id = "B"
            runs = [{milestone="M1",scope="x"}]
        """)
        (registry / "verbs.toml").write_text("""
            verb = [
                {milestone="M0",name="data get",kind="read"},
                {milestone="M0",name="data set",kind="commit"},
                {milestone="M0",name="data future",kind="explain"},
                {milestone="M1",name="future run",kind="admin"},
            ]
        """)
        self.placement = self.root / "crates/fforest-cli/src/verbs/placement.toml"
        self.placement.parent.mkdir(parents=True)
        self.placement.write_text("""
            [[verb]]
            milestone="M0"
            name="data get"
            built=["dispatch","discovery"]
            [[verb]]
            milestone="M0"
            name="data set"
            built=["dispatch"]
            [[verb]]
            milestone="M0"
            name="data future"
            built=["locked-name"]
        """)

    def record(self, filename, **changes):
        row = dict(milestone="M0", gate="A", scope="x", bead="BD-1",
                   run=1, commit="a" * 40, verdict="Pass")
        (self.records / filename).write_text(json.dumps(row | changes))

    def test_pending_definition_later_slot_and_absent_export(self):
        self.record("later.json", milestone="M1")
        report = inventory(self.root)
        self.assertNotIn("closure", report)
        self.assertEqual(report["counts"], {
            "planned_gates": 3, "defined_gates": 2, "gates_with_slots": 1,
            "registered_slots": 2, "slots_with_exports": 0,
        })
        self.assertEqual(report["gates"], {
            "A": {"bead": "BD-1", "defined": True, "latest_export_by_scope": {"x": None, "y": None}},
            "B": {"bead": "BD-2", "defined": True, "latest_export_by_scope": {}},
            "C": {"bead": "BD-3", "defined": False, "latest_export_by_scope": {}},
        })

    def test_latest_run_by_scope_instead_of_filename_or_verdict(self):
        self.record("z.json")
        self.record("a.json", run=2, verdict="Fail", commit="b" * 40)
        self.record("other.json", scope="y")
        report = inventory(self.root)
        self.assertEqual(report["counts"]["slots_with_exports"], 2)
        self.assertEqual(report["gates"]["A"]["latest_export_by_scope"], {
            "x": {"file": "a.json", "run": 2, "verdict": "Fail", "commit": "b" * 40},
            "y": {"file": "other.json", "run": 1, "verdict": "Pass", "commit": "a" * 40},
        })

    def test_foreign_gate_owner_or_scope_rejected(self):
        for change in ({"gate": "B"}, {"bead": "BD-2"}, {"scope": "z"}):
            with self.subTest(**change), self.assertRaisesRegex(ValueError, "outside"):
                self.record("bad.json", **change)
                gate_rows(self.root)

    def test_duplicate_or_invalid_run_rejected(self):
        self.record("first.json")
        for n in (1, 0, -1, True, "2"):
            with self.subTest(n=n), self.assertRaisesRegex(ValueError, "run"):
                self.record("second.json", run=n)
                gate_rows(self.root)

    def test_duplicate_exit_rejected(self):
        with self.roster.open("a") as stream:
            stream.write("M0\tA\tBD-1\n")
        with self.assertRaisesRegex(ValueError, "duplicate gate"):
            gate_rows(self.root)

    def test_locked_names_and_future_commands_are_excluded(self):
        self.assertEqual(commands(self.root), {
            "registered": 3, "dispatch": 2, "families": {"data": 2},
            "kinds": {"read": 1, "commit": 1}, "review_before_use": {"data set": "commit"},
            "known_ingest_effects": {"output_files": {}, "may_retain_result_in_FFOREST_STORE": []},
            "locked": ["data future"],
        })

    def test_locked_notice_has_no_runnable_effects(self):
        registry = self.root / "registries/verbs.toml"
        for path in (registry, self.placement):
            path.write_text(path.read_text().replace("data future", "data notice"))
        effects = commands(self.root)["known_ingest_effects"]
        self.assertEqual(effects["output_files"], {})
        self.assertEqual(effects["may_retain_result_in_FFOREST_STORE"], [])

    def test_missing_duplicate_and_contradictory_placement_rejected(self):
        original = self.placement.read_text()
        for text in ("", original * 2, original.replace('"locked-name"', '"locked-name","dispatch"')):
            with self.subTest(text=text), self.assertRaises(ValueError):
                self.placement.write_text(text)
                commands(self.root)


if __name__ == "__main__":
    unittest.main()
