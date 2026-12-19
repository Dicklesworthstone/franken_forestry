"""Interrupt actual curl captures on loopback. Only the test process injects the mirror role."""

import contextlib
import io
import json
from pathlib import Path
import subprocess
import sys

import capture
import store
from testsupport import Base, TERMS_BODY, sha


HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "e2e"))
from data_week1_handoff import POPULATION, inputs

ROWS = [dict(source_id="usfs.fixture", release=str(i), path=f"/v{i}", tier="T3" if i == 2 else "T1")
        for i in (1, 2, 3)]

# Bypass Python cleanup at a chosen publication boundary, after the body
# and terms were stored by the unmodified transport and storage paths.
STOP = """
import os, sys
sys.path.insert(0, sys.argv[1])
import capture, store
write = store.Store._write
def interrupt(self, directory, name, data, mode):
    if os.path.basename(directory) == sys.argv[2] and name == sys.argv[3]:
        os._exit(79)
    return write(self, directory, name, data, mode)
store.Store._write = interrupt
sys.exit(capture.main(sys.argv[4:], expected_uid=os.geteuid()))
"""


class CaptureRecoveryTests(Base):
    def setUp(self):
        super().setUp()
        self.env.write(ROWS, self.contacts("usfs"))
        self.server.routes.update({r["path"]: {"body": r["path"].encode()} for r in ROWS})
        self.root = Path(self.env.root)
        self.st = store.Store(self.env.root)
        self.checkpoint = Path(self.st.custody) / "capture-progress.json"

    def run_process(self, command, code, expected_paths):
        start = self.server.requests
        result = subprocess.run([sys.executable, "-BI", *command], capture_output=True, timeout=60)
        self.assertEqual(result.returncode, code, (result.stdout, result.stderr))
        self.assertEqual([r[2] for r in self.server.log[start:]], expected_paths)
        if code != 79:
            return json.loads(result.stdout)

    def stop(self, directory, name, expected, *flags):
        self.run_process(["-c", STOP, HERE, directory, name, *self.env.args(*flags)], 79, expected)
        self.assertEqual(self.checkpoint.stat().st_mode & 0o777, 0o400)

    def resume(self, code, paths, *flags):
        return self.run_process([HERE / "inject_role.py", *self.env.args("--resume", *flags)], code, paths)

    def snapshot(self):
        return {name: ((self.root / name).read_bytes(), (self.root / name).stat().st_mtime_ns)
                for name in self.env.tree()}

    def assert_stopped(self, code="FFOREST-REF-218", *flags):
        before = self.snapshot()
        self.assertEqual(self.resume(8, [], *flags)["refusal"]["code"], code)
        self.assertEqual(self.snapshot(), before)

    def test_resume_torn_receipt_keeps_original_bytes_times_and_custody(self):
        self.stop("receipts", "usfs.fixture__2.json", ["/v1", "/terms.html", "/v2", "/terms.html"])
        before = self.snapshot()
        receipt = self.st.read_json(self.st.status, "usfs.fixture__2")["observations"][0]["receipt"]
        self.server.routes["/v1"] = {"body": b"revised"}
        self.server.routes["/v2"] = {"status": 404}
        for mode in ("--verify-only", "--bootchain-inputs", "--retry-pending"):
            self.assertEqual(self.env.run(mode)[0], 8)
        self.assertEqual((self.server.requests, self.snapshot()), (4, before))
        result = self.resume(0, ["/v3", "/terms.html"])["summary"]
        self.assertEqual(result["resumed_rows"], [{"source_id": "usfs.fixture", "release": "3"}])
        self.assertEqual((result["captured"], result["pending"]), (3, 0))
        self.assertEqual(self.env.receipt("usfs.fixture", "2")[1], receipt)
        self.assertFalse(Path(self.st.object_path(sha(b"/v2"), False)).exists())
        self.assertEqual(self.env.run("--bootchain-inputs")[:2], (0, [sorted(map(sha, (b"/v1", b"/v2", b"/v3")))]))
        self.assertFalse(self.checkpoint.exists())
        after = self.snapshot()
        for name in before:
            if self.root / name != self.checkpoint:
                self.assertEqual(before[name], after[name], name)
        self.assert_stopped()

    def test_same_vintage_replaces_only_the_stale_side_receipt(self):
        self.assertEqual(self.env.run()[0], 0)
        first = self.env.receipt("usfs.fixture", "2")[1]
        self.stop("receipts", "usfs.fixture__2.json", ["/v1", "/terms.html", "/v2", "/terms.html"])
        status = self.st.read_json(self.st.status, "usfs.fixture__2")
        self.assertEqual(self.env.receipt("usfs.fixture", "2")[1], first)
        self.assertNotEqual(status["receipt_sha256"], sha(store.p8(first)))
        self.server.routes["/v2"] = {"status": 503}
        self.resume(0, ["/v3", "/terms.html"])
        raw, current = self.env.receipt("usfs.fixture", "2")
        self.assertEqual(sha(raw), status["receipt_sha256"])
        self.assertNotEqual(current["retrieved"], first["retrieved"])
        self.assertEqual(status["observations"][0]["receipt"], first)
        self.assertEqual(len(status["observations"]), 1)

    def test_resume_can_itself_stop_before_status_and_summary(self):
        self.stop("status", "usfs.fixture__1.json", ["/v1", "/terms.html"])
        self.assertEqual(self.env.run()[0], 8)  # a fresh pass cannot discard an unpublished row
        self.stop("status", "usfs.fixture__2.json", ["/v2", "/terms.html"], "--resume")
        self.stop("week1", "summary.json", ["/v3", "/terms.html"], "--resume")
        self.assertEqual(self.env.run("--verify-only")[0], 8)
        summary = self.resume(0, [])["summary"]
        self.assertEqual(summary["resumed_rows"], [])
        self.assertEqual(self.st.read_json(self.st.mirror, "summary"), summary)
        self.assertFalse(self.checkpoint.exists())

    def test_old_valid_receipts_cannot_complete_an_interrupted_refresh(self):
        handoff = inputs(self.env, POPULATION)
        consumers = handoff[-2:]
        self.server.routes.update({"/" + label: {"body": label.encode()} for *_, label in POPULATION})
        self.server.routes["/terms"] = {"body": TERMS_BODY}
        self.assertEqual(self.env.run(*consumers)[0], 0)
        original = self.env.run(*handoff)[1][0]
        paths = [p for *_, label in POPULATION for p in ("/" + label, "/terms")]
        self.stop("status", "bls.ppi_wpu0811__2026-02.json", paths[:10], *consumers)
        before = self.snapshot()
        for flags in (["--verify-only"], ["--bootchain-inputs"], handoff, ["--retry-pending", *consumers]):
            code, messages, _ = self.env.run(*flags)
            self.assertEqual(code, 8)
            self.assertIn("--resume", messages[0]["refusal"]["reason"])
        self.assertEqual((self.server.requests, self.snapshot()), (30, before))
        self.assert_stopped()  # original consumer map is required
        self.server.routes["/ppi"] = {"status": 404}
        self.resume(0, paths[10:], *consumers)
        code, messages, _ = self.env.run(*handoff)
        self.assertEqual(code, 0)
        self.assertEqual(len(messages[0]["bindings"]), len(POPULATION))
        for old, new in zip(original["bindings"], messages[0]["bindings"]):
            self.assertNotEqual(old["receipt_sha256"], new["receipt_sha256"])
            self.assertEqual(new["receipt_sha256"], sha(self.env.receipt(new["publisher"], new["release"])[0]))
        content = sorted({sha(label.encode()) for *_, label in POPULATION})
        self.assertEqual(self.env.run("--bootchain-inputs")[:2], (0, [content]))

    def test_interrupted_retry_preserves_pending_and_uses_original_subset(self):
        for path in ("/v1", "/v3"):
            self.server.routes[path] = {"status": 404}
        self.assertEqual(self.env.run()[0], 4)
        self.server.routes["/v1"] = {"body": b"recovered"}
        self.stop("receipts", "usfs.fixture__1.json", ["/v1", "/terms.html"], "--retry-pending")
        self.assert_stopped()  # cannot turn retry into full refresh
        self.server.routes["/v2"] = {"body": b"changed"}
        result = self.resume(4, ["/v3"], "--retry-pending")["summary"]
        self.assertEqual([r["release"] for r in result["retried_rows"]], ["1", "3"])
        self.assertEqual([r["release"] for r in result["resumed_rows"]], ["3"])
        self.assertEqual(result["pending_rows"][0]["refusal"]["code"], "FFOREST-REF-268")
        self.assertEqual(result["dependent_gates_held"], ["BD-110"])
        self.assertEqual(self.env.run("--bootchain-inputs")[0], 4)
        self.server.routes["/v3"] = {"body": b"finally"}
        self.assertEqual(self.env.run("--retry-pending")[0], 0)
        self.assertEqual(self.env.run("--bootchain-inputs")[1], [sorted(map(sha, (b"recovered", b"/v2", b"finally")))])

    def test_quarantined_terms_and_outage_bytes_survive_recovery(self):
        self.server.routes["/terms.html"] = {"body": b"changed terms"}
        self.stop("receipts", "usfs.fixture__1.json", ["/v1", "/terms.html"])
        self.server.routes["/terms.html"] = {"status": 503}
        self.stop("status", "usfs.fixture__2.json", ["/v2", "/terms.html"], "--resume")
        self.server.routes["/terms.html"] = {"body": TERMS_BODY}
        result = self.resume(4, ["/v3", "/terms.html"])["summary"]
        self.assertEqual(result["pending_rows"][0]["events"][0]["kind"], "TermsChange")
        self.assertEqual(self.st.read_json(self.st.status, "usfs.fixture__2")["unreceipted_history"], [sha(b"/v2")])
        for body in (b"/v1", b"/v2", b"changed terms"):
            self.assertEqual(Path(self.st.object_path(sha(body), True)).read_bytes(), body)
            self.assertFalse(Path(self.st.object_path(sha(body), False)).exists())
        self.assertEqual(self.env.run("--retry-pending")[0], 0)

    def test_resume_retry_after_reviewed_repin_checks_old_and_new_terms(self):
        self.server.routes["/terms.html"] = {"body": b"revised terms"}
        self.assertEqual(self.env.run()[0], 4)
        rows = [dict(row, terms_sha=sha(b"revised terms")) for row in ROWS]
        self.env.write(rows, self.contacts("usfs"))
        self.stop("receipts", "usfs.fixture__2.json", ["/v1", "/terms.html", "/v2", "/terms.html"],
                  "--retry-pending")
        self.server.routes["/v1"] = self.server.routes["/v2"] = {"status": 404}
        self.resume(0, ["/v3", "/terms.html"], "--retry-pending")
        for row in rows:
            self.assertEqual(self.env.receipt("usfs.fixture", row["release"])[1]["terms_sha256"], row["terms_sha"])
            self.assertTrue(Path(self.st.object_path(sha(row["path"].encode()), True)).exists())
        self.assertEqual(self.env.run("--verify-only")[0], 0)

    def test_checkpoint_redacts_url_and_cannot_override_receipt_validation(self):
        row = dict(ROWS[0], path="/v1?token=synthetic")
        self.env.write([row, *ROWS[1:]], self.contacts("usfs"))
        self.stop("status", "usfs.fixture__1.json", [row["path"], "/terms.html"])
        raw = self.checkpoint.read_bytes()
        self.assertNotIn(b"token=synthetic", raw)
        saved = json.loads(raw)["row"]
        self.assertEqual(saved["receipt"]["argv"][-1], store.REDACTED)
        saved["receipt"]["body_bytes"] += 1
        self.st._write(self.st.custody, self.checkpoint.name,
                       store.p8(dict(row=saved, sha256=sha(store.p8(saved)))), 0o400)
        self.assert_stopped()
        self.st._write(self.st.custody, self.checkpoint.name, raw, 0o400)
        self.env.write([dict(row, path="/v1?token=changed"), *ROWS[1:]], self.contacts("usfs"))
        self.assert_stopped()
        self.env.write([row, *ROWS[1:]], self.contacts("usfs"))
        self.resume(0, ["/v2", "/terms.html", "/v3", "/terms.html"])

    def test_no_mutation_or_request_after_corruption_or_input_drift(self):
        # On a refresh, a missing old status or receipt is *not* a possible
        # pre-rename state. For an initial capture both start absent.
        self.assertEqual(self.env.run()[0], 0)
        self.server.routes["/v2"] = {"body": b"second version"}
        self.stop("receipts", "usfs.fixture__2.json", ["/v1", "/terms.html", "/v2", "/terms.html"])
        for change in (dict(path="/new"), dict(tier="T3"), dict(terms_path="/new-terms"),
                       dict(terms_sha=sha(b"new pin"))):
            self.env.write([dict(ROWS[0], **change), *ROWS[1:]], self.contacts("usfs"))
            self.assert_stopped()
        self.env.write(ROWS, self.contacts("usfs", ua="changed agent"))
        self.assert_stopped()
        self.env.write(ROWS, self.contacts("usfs"))
        for path in (self.checkpoint, Path(self.st.status) / "usfs.fixture__1.json",
                     Path(self.st.receipts) / "usfs.fixture__1.json", Path(self.st.status) / "usfs.fixture__2.json",
                     Path(self.st.receipts) / "usfs.fixture__2.json", Path(self.st.status) / "usfs.fixture__3.json",
                     Path(self.st.object_path(sha(b"second version"), True)), Path(self.st.object_path(sha(b"/v3"), False)),
                     Path(self.st.object_path(sha(b"/v2"), True)), Path(self.st.object_path(sha(b"/v1"), False))):
            backup = Path(self.env.dir) / "backup"
            path.rename(backup)
            self.assert_stopped("FFOREST-REF-267" if path.parent.name == "raw" else "FFOREST-REF-218")
            path.write_bytes(b"damaged")
            self.assert_stopped()
            backup.replace(path)
        self.st.write_receipt("usfs.fixture__2", self.env.receipt("usfs.fixture", "1")[1])
        self.assert_stopped()

    def test_requires_mirror_role_and_write_mode(self):
        self.assertEqual(self.env.run("--resume", expected_uid=4242, euid=501)[0], 7)
        for flag in ("--verify-only", "--bootchain-inputs", "--handoff"):
            with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as exc:
                capture.parse_args(self.env.args("--resume", flag))
            self.assertEqual(exc.exception.code, 2)
        self.assertEqual((self.server.requests, self.env.tree()), (0, []))
