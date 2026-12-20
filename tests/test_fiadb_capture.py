"""Capture a generated state archive over loopback, then measure it offline."""
from io import BytesIO
import json
from pathlib import Path
import subprocess
import sys
import unittest
import zipfile

import test_fiadb_counts as counts

sys.path.insert(0, str(counts.ROOT / "e2e"))
from data_week1_handoff import Env, FixtureServer, POPULATION, TERMS_BODY, inputs, sha, store


def archive(member, extra=False):
    raw = BytesIO()
    with zipfile.ZipFile(raw, "w", zipfile.ZIP_DEFLATED) as output:
        output.writestr("nested/private-source.db", member)
        if extra:
            output.writestr("nested/private-source.db-wal", b"new transaction")
    return raw.getvalue()


class Capture(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        counts.Command.setUpClass()
        c = counts.Command()
        cls.addClassCleanup(c.doCleanups)
        c.setUp()
        selection = c.growth_data()
        c.change("UPDATE PLOT SET REMPER=NULL WHERE COUNTYCD=20;")
        cls.direct = c.growth(selection)
        cls.member = c.path.read_bytes()
        cls.review = c.root / "private-review.json"
        cls.scratch = c.root / "staging"
        cls.scratch.mkdir()
        cls.export = c.root / "handoff.json"
        routes = {"/" + row[-1]: {"body": row[-1].encode()} for row in POPULATION}
        routes["/terms"] = {"body": TERMS_BODY}
        routes["/texas"] = {"body": archive(cls.member)}
        with FixtureServer(routes) as server:
            env = Env(server)
            cls.addClassCleanup(env.cleanup)
            args = inputs(env, POPULATION)
            code, _, err = env.run(*args[args.index("--consumers"):])
            if code:
                raise AssertionError(err)
            before = server.requests
            code, result, err = env.run(*args)
            if code or before != server.requests:
                raise AssertionError(err)
            cls.export.write_bytes(store.p8(result[-1]) + b"\n")
            cls.root = Path(env.root)
        cls.mirror = cls.root / "mirror/week1"
        cls.receipt = cls.mirror / "receipts/usfs.fiadb__TX-2026.json"
        cls.content = cls.mirror / "raw" / json.loads(cls.receipt.read_bytes())["content_sha256"]

    def measure(self, *, status=3, support=False, **overrides):
        pins = dict(root=self.root, handoff=self.export, handoff_sha256=sha(self.export.read_bytes()),
                    release="TX-2026", max_member_bytes=len(self.member), scratch=self.scratch,
                    state="TX", evalid=counts.PIN, sha256=sha(self.member),
                    sqlite3=counts.Command.engine, sqlite3_sha256=counts.Command.engine_pin,
                    growth_selection=self.review, selection_sha256=sha(self.review.read_bytes()))
        pins.update(overrides)
        argv = [sys.executable, "-BI", counts.ROOT / "ingest/fiadb_capture.py"]
        if support:
            argv.append("--county-support")
        for key, value in pins.items():
            if value is not None:
                argv.extend(["--" + key.replace("_", "-"), str(value)])
        result = subprocess.run(argv, cwd=self.scratch, capture_output=True, timeout=20, text=True)
        self.assertEqual(result.returncode, status, result.stderr)
        self.assertEqual(list(self.scratch.iterdir()), [])
        for needle in ("private-", "prev-", "Traceback", "PLT_CN", str(self.root), "http://"):
            self.assertNotIn(needle, result.stdout + result.stderr)
        if status:
            self.assertEqual(result.stdout, "")
            return result.stderr
        self.assertEqual(result.stderr, "")
        return json.loads(result.stdout)

    def test_offline_measurement_matches_the_member(self):
        def inventory():
            return {p: sha(p.read_bytes()) for p in self.root.rglob("*") if p.is_file()}

        original = inventory()
        report = self.measure(status=0)
        self.assertEqual(report, self.measure(status=0))
        self.assertEqual(report, self.measure(status=0, sha256=None))
        first = self.measure(status=0, sha256=None, growth_selection=None, selection_sha256=None,
                             max_member_bytes=len(self.member) * 2)
        self.assertEqual(first["snapshot_sha256"], sha(self.member))
        self.assertEqual(first["label"], "provisional")
        self.assertEqual(first["valid_2015_2025_pairs"], 200)
        self.assertEqual(inventory(), original)
        self.assertEqual(report.pop("capture"), dict(
            archive_sha256=sha(self.content.read_bytes()), member_bytes=len(self.member),
            terms_sha256=sha(TERMS_BODY), handoff_sha256=sha(self.export.read_bytes()),
            receipt_sha256=sha(self.receipt.read_bytes())))
        self.assertEqual(report, self.direct)
        self.assertEqual(report["tx_shortfall"], dict(counties=1, pairs=10))
        supported = self.measure(status=0, support=True)
        self.assertEqual(supported["county_support"]["statewide"],
                         [f"48{i:03}" for i in range(1, 20)])
        self.assertEqual(supported["county_support"]["region"],
                         [f"48{i:03}" for i in range(1, 16)])
        self.assertEqual(inventory(), original)

    def test_release_and_member_substitutions(self):
        for change in (dict(handoff_sha256="0" * 64), dict(state="LA"), dict(release="GA-2026"),
                       dict(release="../private-unknown"), dict(sha256="0" * 64),
                       dict(max_member_bytes=len(self.member) - 1), dict(scratch=self.root)):
            with self.subTest(change=change):
                self.assertTrue(self.measure(**change))

    def test_handoff_is_unambiguous_public_and_settled(self):
        for change, reason in (({"protected": True}, "Public"), ({"pending": "outage"}, "268"),
                               ({"status_sha256": "0" * 64}, "digest"),
                               ({"receipt_sha256": "0" * 64}, "status"), ({}, "Expected one")):
            with self.subTest(change=change):
                data = json.loads(self.export.read_bytes())
                row = next(b for b in data["bindings"] if b["release"] == "TX-2026")
                if change:
                    row.update(change)
                else:
                    data["bindings"].append(row)
                changed = self.export.with_name("altered.json")
                changed.write_bytes(store.p8(data))
                self.assertIn(reason, self.measure(handoff=changed, handoff_sha256=sha(changed.read_bytes())))

    def test_changed_store_objects(self):
        for path in (self.receipt, self.content, self.mirror / "raw" / sha(TERMS_BODY)):
            with self.subTest(folder=path.parent.name):
                original, mode = path.read_bytes(), path.stat().st_mode & 0o777
                try:
                    path.chmod(0o600)
                    path.write_bytes(bytes([original[0] ^ 1]) + original[1:])
                    self.assertIn("digest", self.measure())
                finally:
                    path.write_bytes(original)
                    path.chmod(mode)

    def test_extra_member_or_corrupt_archive(self):
        sys.path.insert(0, str(counts.ROOT / "ingest"))
        import fiadb_capture
        for data in (archive(self.member, extra=True), b"private-broken"):
            source = self.export.with_name("test.zip")
            source.write_bytes(data)
            with self.assertRaises(fiadb_capture.Refused):
                fiadb_capture.stage(source, self.scratch / "state.db", len(self.member))
            self.assertEqual(list(self.scratch.iterdir()), [])
