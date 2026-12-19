"""role, terms, capture, summary, verify tests and the property tests.

INTEGRATION against a local http.server on 127.0.0.1 with the real `curl`; this is NOT the live capture.
"""

import ast
import contextlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import unittest
from unittest import mock

import capture
import manifest
import store
import verify
from testsupport import Base, Env, BODY, GZ_BODY, TERMS_BODY, real_curl_pin_lines, sha

HERE = os.path.dirname(os.path.abspath(__file__))
ROW = {"source_id": "usfs.fixture", "release": "1", "path": "/data.bin"}


def flip_first_byte(path):
    os.chmod(path, 0o600)
    with open(path, "r+b") as f:
        b = f.read(1)
        f.seek(0)
        f.write(bytes([b[0] ^ 0xFF]))


class RoleTests(Base):
    def test_euid_mirror_only(self):
        self.env.write([ROW], self.contacts("usfs"))
        code, lines, _ = self.env.run(expected_uid=4242, euid=501)
        self.assertEqual(code, 7)
        r = lines[0]["refusal"]
        self.assertEqual((r["code"], r["name"], r["exit"]), ("FFOREST-REF-330", "RoleRequired", 7))
        self.assertEqual(self.server.requests, 0)
        self.assertEqual(os.listdir(self.env.root), [])  # zero bytes written

    def test_environment_cannot_assert_the_role(self):
        self.env.write([ROW], self.contacts("usfs"))
        fake = {"FFOREST_ROLE": "mirror", "ROLE": "fforest-mirror", "USER": "fforest-mirror", "LOGNAME": "fforest-mirror",
                "SUDO_USER": "fforest-mirror", "FFOREST_MIRROR": "1", "FORCE": "1"}
        with mock.patch.dict(os.environ, fake):
            code, lines, _ = self.env.run(expected_uid=4242, euid=501)
        self.assertEqual((code, lines[0]["refusal"]["code"]), (7, "FFOREST-REF-330"))
        self.assertEqual(self.server.requests, 0)
        self.assertEqual(os.listdir(self.env.root), [])

    def test_no_flag_can_assert_the_role(self):
        for flag in (["--role", "mirror"], ["--uid", "0"], ["--as-mirror"], ["--force"]):
            with self.subTest(flag=flag):
                err = io.StringIO()
                with contextlib.redirect_stderr(err), self.assertRaises(SystemExit) as cm:
                    capture.main(["--manifest", self.env.manifest, *flag], expected_uid=4242, euid=501)
                self.assertEqual(cm.exception.code, 2)
                self.assertIn("unrecognized arguments", err.getvalue())

    def test_matching_uid_proceeds(self):  # the positive twin of the refusals above
        self.env.write([ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run(expected_uid=777, euid=777)[0], 0)
        self.assertGreater(self.server.requests, 0)

    def test_real_cli_refuses_for_a_non_mirror_account(self):
        import pwd
        try:
            pwd.getpwnam("fforest-mirror")
            self.skipTest("a fforest-mirror account exists on this host")
        except KeyError:
            pass
        self.env.write([ROW], self.contacts("usfs"))
        proc = subprocess.run(
            [sys.executable, "-I", os.path.join(HERE, "capture.py"), *self.env.args()], capture_output=True, text=True,
            timeout=120, check=False,
        )
        self.assertEqual(proc.returncode, 7, proc.stderr)
        self.assertIn("FFOREST-REF-330", proc.stderr)
        self.assertEqual(self.server.requests, 0)
        self.assertEqual(os.listdir(self.env.root), [])


class TermsObservationTests(Base):
    observe = ("--observe-terms", "usfs.fixture", "1")

    def setUp(self):
        super().setUp()
        self.env.write([ROW], self.contacts("usfs"))
        self.selection = Path(self.env.selection)
        self.root = Path(self.env.root)

    def test_unreviewed_or_ambiguous_list_makes_no_requests_or_writes(self):
        ok = self.selection.read_text()
        row = next(line for line in ok.splitlines() if line.startswith("- "))
        for decision in ("", "**Owner review: NOT YET RECORDED.**", "**Owner review: approved**",
                         "**Owner review: approved** synthetic\n  **Owner review: withdrawn**"):
            with self.subTest(decision=decision):
                self.selection.write_text(decision + "\n" + row + "\n")
                for mode in ((), self.observe, ("--bootchain-inputs",)):
                    code, lines, _ = self.env.run(*mode)
                    self.assertEqual((code, lines[0]["refusal"]["name"]), (8, "SelectionUnreviewed"))
        self.assertEqual(self.server.requests, 0)
        self.assertEqual(list(self.root.iterdir()), [])

    def test_withdrawn_review_or_changed_tier_blocks_exports_but_preserves_offline_rehash(self):
        self.assertEqual(self.env.run()[0], 0)
        original = self.selection.read_text()
        for old, new in (("approved", "withdrawn"), ("tier=T1", "tier=T3"),
                         ("verified=2026-11-28", "verified=2026-02-29"), ("terms=", "missing=")):
            with self.subTest(old=old):
                self.selection.write_text(original.replace(old, new))
                self.assertEqual(self.env.run("--verify-only")[0], 0)
                code, lines, _ = self.env.run("--bootchain-inputs")
                self.assertEqual((code, lines[0]["refusal"]["code"]), (8, "FFOREST-REF-218"))
        self.assertEqual(self.server.requests, 2)

    def test_private_terms_without_manifest_then_activation_and_changed_terms(self):
        # A second release has a different endpoint. Request exactly the chosen release.
        self.env.write([dict(ROW, release="10", terms_path="/gone"), ROW], self.contacts("usfs", ua="test-agent"))
        self.env.manifest = str(self.root.parent / "not-yet-activated.toml")
        body = b"terms v1\r\n\xff"
        self.server.routes["/terms.html"] = {"body": body, "headers": {"X-Test": "private-header"}}
        code, lines, err = self.env.run(*self.observe)
        self.assertEqual((code, err, len(lines)), (0, "", 1))
        self.assertFalse(Path(self.env.manifest).exists())
        result = lines[0]
        self.assertEqual([x[2:] for x in self.server.log], [("/terms.html", "test-agent")])
        self.assertLessEqual(result["retrieved"]["lo"], self.server.log[0][1])
        self.assertGreaterEqual(result["retrieved"]["hi"], self.server.log[0][1])
        self.assertEqual(result["tool"]["id"], "FF-ORA-CURL")
        self.assertIn(result["tool"]["binary_sha256"], Path(self.env.lock).read_text())
        self.assertEqual((result["source_id"], result["release"], result["terms_sha256"], result["body_bytes"]),
                         ("usfs.fixture", "1", sha(body), len(body)))
        self.assertNotIn("private-header", str(result))
        self.assertNotIn(self.server.base, str(result))
        raw = self.root / "custody/week1/raw"
        self.assertEqual({self.root / name for name in self.env.tree()},
                         {raw / sha(body), raw / result["headers_sha256"]})
        self.assertEqual((raw / sha(body)).read_bytes(), body)
        self.assertEqual((raw / sha(body)).stat().st_mode & 0o777, 0o400)
        headers = (raw / result["headers_sha256"]).read_bytes()
        self.assertEqual(sha(headers), result["headers_sha256"])
        self.assertIn(b"private-header", headers)

        self.env.write([dict(ROW, terms_sha=result["terms_sha256"])], self.contacts("usfs"))
        self.assertEqual(self.env.run("--bootchain-inputs")[0], 8)
        self.assertEqual(self.env.run()[0], 0)
        self.assertEqual([x[2] for x in self.server.log], ["/terms.html", "/data.bin", "/terms.html"])
        public = self.root / "mirror"
        before = {p: p.read_bytes() for p in public.rglob("*") if p.is_file()}
        self.server.routes["/terms.html"] = {"body": b"new terms"}
        self.assertEqual(self.env.run(*self.observe)[1][0]["terms_sha256"], sha(b"new terms"))
        self.assertEqual({p: p.read_bytes() for p in public.rglob("*") if p.is_file()}, before)
        self.assertEqual(self.env.run("--bootchain-inputs")[:2], (0, [[sha(BODY)]]))
        code, lines, _ = self.env.run()
        self.assertEqual(code, 4)
        pending = lines[0]["summary"]["pending_rows"][0]
        self.assertEqual(pending["events"][0]["kind"], "TermsChange")
        status = json.loads((public / "week1/status/usfs.fixture__1.json").read_bytes())
        self.assertTrue(status["custody"])
        self.assertEqual([item["custody"] for item in status["observations"]], [False, True])
        self.assertEqual((raw / sha(BODY)).read_bytes(), BODY)
        self.assertEqual(self.env.run("--bootchain-inputs")[0], 4)

    def test_observation_requires_role_exact_rationale_and_real_curl_pin(self):
        self.assertEqual(self.env.run(*self.observe, expected_uid=4242, euid=501)[0], 7)
        for sid, rel, expected in (("usfs.fixture", "10", 267), ("usfs.fixture.extra", "1", 267),
                                   ("usfs.fixture", "../1", 218)):
            code, lines, _ = self.env.run("--observe-terms", sid, rel)
            self.assertEqual((code, lines[0]["refusal"]["code"]), (8, f"FFOREST-REF-{expected}"))
        Path(self.env.lock).write_text(real_curl_pin_lines(digest="0" * 64))
        self.assertEqual(self.env.run(*self.observe)[0], 6)
        self.selection.write_text(self.selection.read_text().replace("fixture rationale", ""))
        self.assertEqual(self.env.run(*self.observe)[1][0]["refusal"]["code"], "FFOREST-REF-267")
        self.assertEqual((self.server.requests, list(self.root.iterdir())), (0, []))

    def test_unverified_or_invalid_terms_never_start_either_transfer(self):
        ok = self.selection.read_text()
        for bad in ("--version", "file:///terms", "http://[", "https://", "https://invalid:99999/"):
            self.selection.write_text(ok.replace(self.server.base + "/terms.html", bad))
            self.assertEqual(self.env.run(*self.observe)[0], 5)
            self.assertEqual(self.env.run()[0], 4)
        for row, contacts in ((ROW, {}), (ROW, self.contacts("usfs", ua=" ")),
                              (dict(ROW, verified="2026-02-29"), self.contacts("usfs")),
                              (dict(ROW, terms_path=None), self.contacts("usfs"))):
            self.env.write([row], contacts)
            self.assertEqual(self.env.run(*self.observe)[0], 5)
            self.assertEqual(self.env.run()[0], 4)
        self.assertEqual(self.server.requests, 0)

    def test_refused_redirect_http_error_and_empty_body_offer_no_digest(self):
        self.server.routes["/redirect"] = {"status": 302, "headers": {"Location": self.server.alt_base + "/data.bin"}}
        self.server.routes["/empty"] = {"body": b""}
        for path in ("/redirect", "/gone", "/empty"):
            self.env.write([dict(ROW, terms_path=path + "?token=private")], self.contacts("usfs"))
            code, lines, err = self.env.run(*self.observe)
            self.assertEqual((code, lines[0]["refusal"]["code"]), (5, "FFOREST-REF-268"))
            self.assertNotIn("terms_sha256", lines[0])
            self.assertNotIn("private", err + str(lines))
        self.assertEqual((self.server.requests, self.env.tree()), (3, []))

    def test_literal_terms_url_and_damaged_private_copy(self):
        self.env.write([dict(ROW, terms_path="/terms.html?q={a,b}")], self.contacts("usfs"))
        self.assertEqual(self.env.run(*self.observe)[0], 0)
        self.assertEqual([x[2] for x in self.server.log], ["/terms.html?q={a,b}"])
        flip_first_byte(self.root / "custody/week1/raw" / sha(TERMS_BODY))
        code, lines, _ = self.env.run(*self.observe)
        self.assertEqual((code, lines[0]["refusal"]["name"]), (5, "FoundationIoFailure"))

    def test_observation_cannot_be_combined_with_manifest_or_offline_flags(self):
        for flags in (["--manifest", "x"], ["--verify-only"], ["--bootchain-inputs"],
                      ["--handoff"], ["--require-expected-issues"]):
            with self.subTest(flags=flags), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as cm:
                capture.parse_args([*self.observe, *flags])
            self.assertEqual(cm.exception.code, 2)


class TermsTests(Base):
    def test_mismatch_to_custody_pending_268(self):
        other = sha(b"terms the owner pinned earlier")
        self.env.write([dict(ROW, terms_sha=other, tier="T1")], self.contacts("usfs"))
        code, lines, _ = self.env.run()
        self.assertEqual(code, 4)  # Pending, not a 218 verification failure
        s = lines[0]["summary"]
        self.assertEqual(s["digest_mismatches"], [])
        row = s["pending_rows"][0]
        self.assertEqual(row["refusal"]["code"], "FFOREST-REF-268")
        ev = row["events"][0]
        self.assertEqual(ev["kind"], "TermsChange")
        self.assertEqual((ev["pinned_terms_sha256"], ev["observed_terms_sha256"]), (other, sha(TERMS_BODY)))
        root = self.env.root
        self.assertTrue(os.path.isfile(os.path.join(root, "custody", "week1", "raw", sha(BODY))))  # content in custody
        self.assertTrue(os.path.isfile(os.path.join(root, "custody", "week1", "raw", sha(TERMS_BODY))))  # terms snapshot
        self.assertEqual(os.listdir(os.path.join(root, "mirror", "week1", "raw")), [])  # nothing admitted under mirror/
        _, receipt = self.env.receipt("usfs.fixture", "1")
        self.assertEqual(receipt["terms_sha256"], sha(TERMS_BODY))  # the new digest, not the pin
        self.assertIn("BD-110", row["dependents_held"])

    def test_matching_terms_stays_in_mirror(self):  # positive twin: without the mismatch the T1 row is admitted to mirror/
        self.env.write([dict(ROW, tier="T1")], self.contacts("usfs"))
        code, lines, _ = self.env.run()
        self.assertEqual(code, 0)
        self.assertTrue(os.path.isfile(os.path.join(self.env.root, "mirror", "week1", "raw", sha(BODY))))

    def test_terms_fetch_failure_holds_row_and_keeps_content_in_custody(self):
        self.env.write([dict(ROW, terms_path="/gone")], self.contacts("usfs"))
        code, lines, _ = self.env.run()
        self.assertEqual(code, 4)
        r = lines[0]["summary"]["pending_rows"][0]["refusal"]
        self.assertIn("terms fetch failed", r["reason"])
        self.assertTrue(os.path.isfile(os.path.join(self.env.root, "custody", "week1", "raw", sha(BODY))))
        self.assertEqual(os.listdir(os.path.join(self.env.root, "mirror", "week1", "receipts")), [])
        self.assertEqual(os.listdir(os.path.join(self.env.root, "mirror", "week1", "raw")), [])

    def test_missing_terms_url_is_pending_with_zero_requests(self):
        self.env.write([dict(ROW, terms_path=None)], self.contacts("usfs"))
        code, lines, _ = self.env.run()
        self.assertEqual(code, 4)
        self.assertEqual(self.server.requests, 0)


class PendingRetryTests(Base):
    missing = dict(ROW, release="2", path="/gone")

    def snapshot(self):
        return {name: (Path(self.env.root) / name).read_bytes() for name in self.env.tree()}

    def retry(self, expected):
        start = self.server.requests
        result = subprocess.run(
            [sys.executable, "-I", Path(HERE) / "inject_role.py", *self.env.args("--retry-pending")],
            capture_output=True, timeout=60,
        )
        self.assertEqual(result.returncode, expected, result.stderr)
        return json.loads(result.stdout), [r[2] for r in self.server.log[start:]]

    def test_only_pending_retried_with_revisions_and_another_outage(self):
        protected = dict(ROW, release="3", path="/data.csv.gz", tier="T3")
        self.env.write([ROW, self.missing, protected], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 4)
        before = self.snapshot()
        self.server.routes["/data.bin"] = {"body": b"revised"}
        self.server.routes["/data.csv.gz"] = {"status": 503}
        self.env.write([protected, self.missing, ROW], self.contacts("usfs"))
        result, paths = self.retry(4)
        self.assertEqual(paths, ["/gone"])
        summary = result["summary"]
        self.assertEqual(summary["retried_rows"], [{"source_id": "usfs.fixture", "release": "2"}])
        self.assertEqual(summary["dependent_gates_held"], ["BD-110"])
        self.assertEqual(summary["pending_rows"][0]["refusal"]["code"], "FFOREST-REF-268")
        self.assertEqual(self.env.run("--bootchain-inputs")[0], 4)

        self.server.routes["/gone"] = {"body": b"restored"}
        result, paths = self.retry(0)
        self.assertEqual(paths, ["/gone", "/terms.html"])
        summary = result["summary"]
        self.assertEqual((summary["captured"], summary["pending"], summary["manifest_len"]), (3, 0, 3))
        self.assertEqual((summary["dependent_gates_held"], summary["revised_rows"]), ([], []))
        self.assertEqual(self.env.run("--bootchain-inputs")[:2],
                         (0, [sorted([sha(BODY), sha(GZ_BODY), sha(b"restored")])]))
        after = self.snapshot()
        for name, data in before.items():
            if not name.endswith(("summary.json", "__2.json")):
                self.assertEqual(after[name], data, name)
        result, paths = self.retry(0)
        self.assertEqual((result["summary"]["retried_rows"], paths, self.snapshot()), ([], [], after))
        # An ordinary run still records the revision and the new outage.
        code, lines, _ = self.env.run()
        self.assertEqual(code, 4)
        self.assertEqual(lines[0]["summary"]["revised_rows"][0]["release"], "1")
        self.assertEqual(lines[0]["summary"]["pending_rows"][0]["release"], "3")

    def test_repin_needs_fresh_content_and_terms_and_retains_custody(self):
        self.env.write([dict(ROW, terms_sha=sha(b"old"))], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 4)
        original = self.env.receipt("usfs.fixture", "1")[1]
        self.env.write([ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run("--verify-only")[0], 8)
        self.server.routes["/data.bin"] = {"body": b"fresh"}
        result, paths = self.retry(0)
        self.assertEqual(paths, ["/data.bin", "/terms.html"])
        self.assertEqual(result["summary"]["revised_rows"][0]["distinct_vintages"], 2)
        self.assertEqual(self.env.run("--bootchain-inputs")[:2], (0, [[sha(b"fresh")]]))
        st = store.Store(self.env.root)
        self.assertFalse(Path(st.object_path(sha(BODY), False)).exists())
        self.assertEqual(Path(st.object_path(sha(BODY), True)).read_bytes(), BODY)
        earlier, current = st.read_json(st.status, "usfs.fixture__1")["observations"]
        self.assertEqual((earlier["receipt"], earlier["custody"], current["custody"]), (original, True, False))

    def test_terms_outages_survive_retries_without_becoming_receipts(self):
        self.env.write([ROW], self.contacts("usfs"))
        self.server.routes["/terms.html"] = {"status": 503}
        self.assertEqual(self.env.run()[0], 4)
        st = store.Store(self.env.root)
        stem = "usfs.fixture__1"
        # Migrate an old pending status that remembers only one unreceipted body.
        legacy = st.read_json(st.status, stem)
        del legacy["unreceipted_history"]
        legacy["observations_sha256"] = sha(store.p8(legacy["observations"]))
        st.write_status(stem, legacy)
        self.server.routes["/data.bin"] = {"status": 503}
        self.assertEqual(self.retry(4)[1], ["/data.bin"])
        self.server.routes["/data.bin"] = {"body": b"second"}
        for _ in range(2):
            self.assertEqual(self.retry(4)[1], ["/data.bin", "/terms.html"])
        self.assertFalse(os.listdir(st.receipts))
        self.server.routes["/terms.html"] = {"body": TERMS_BODY}
        self.server.routes["/data.bin"] = {"body": b"current"}
        self.assertEqual(self.retry(0)[0]["summary"]["revised_rows"], [])
        self.assertEqual(self.env.run()[0], 0)  # Ordinary refresh must keep the same history.
        status = st.read_json(st.status, stem)
        self.assertNotIn("unreceipted_content_sha256", status)
        self.assertEqual(status["unreceipted_history"], [sha(BODY), sha(b"second")])
        self.assertEqual(len(status["observations"]), 1)
        self.assertEqual(self.env.run("--bootchain-inputs")[:2], (0, [[sha(b"current")]]))
        # Losing either earlier body must withhold even an otherwise valid export.
        for digest in status["unreceipted_history"]:
            path = Path(st.object_path(digest, True))
            self.assertFalse(Path(st.object_path(digest, False)).exists())
            saved = path.with_name("unavailable")
            path.rename(saved)
            before = self.server.requests
            for flag in ("--retry-pending", "--verify-only", "--bootchain-inputs"):
                code, lines, _ = self.env.run(flag)
                self.assertEqual(code, 8)
                self.assertEqual(lines[0]["summary"]["missing_objects"][0]["code"], "FFOREST-REF-267")
            self.assertEqual(self.server.requests, before)
            saved.rename(path)

    def test_public_copy_cannot_replace_unreceipted_custody_copy(self):
        self.env.write([ROW], self.contacts("usfs"))
        self.server.routes["/terms.html"] = {"status": 503}
        self.assertEqual(self.env.run()[0], 4)
        self.server.routes["/terms.html"] = {"body": TERMS_BODY}
        self.assertEqual(self.env.run()[0], 0)
        st = store.Store(self.env.root)
        flip_first_byte(st.object_path(sha(BODY), True))
        self.assertEqual(Path(st.object_path(sha(BODY), False)).read_bytes(), BODY)
        response, paths = self.retry(8)
        self.assertEqual(paths, [])
        self.assertEqual(response["summary"]["digest_mismatches"][0]["code"], "FFOREST-REF-218")

    def test_unreceipted_history_must_survive_the_next_write_intact(self):
        self.env.write([ROW], self.contacts("usfs"))
        self.server.routes["/terms.html"] = {"status": 503}
        self.assertEqual(self.env.run()[0], 4)
        self.server.routes["/data.bin"] = {"body": b"second"}
        self.retry(4)
        st = store.Store(self.env.root)
        stem = "usfs.fixture__1"
        original = st.read_json(st.status, stem)
        a, b = original["unreceipted_history"]
        before = self.server.requests
        for history in (None, [], [a], [b], [a, a, b], [b, a], [a, {}], [sha(b"other"), b]):
            with self.subTest(history=history):
                damaged = dict(original, unreceipted_history=history)
                if history is None:
                    del damaged["unreceipted_history"]
                st.write_status(stem, damaged)
                for flags in (("--verify-only",), ("--retry-pending",), ()):
                    self.assertEqual(self.env.run(*flags)[0], 8)
                self.assertEqual(self.server.requests, before)
                self.assertEqual(st.read_json(st.status, stem), damaged)

    def test_outage_after_success_never_reuses_the_old_receipt(self):
        self.env.write([ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        first = self.env.receipt("usfs.fixture", "1")
        self.server.routes["/data.bin"] = {"status": 503}
        self.assertEqual(self.env.run()[0], 4)
        self.assertEqual(self.retry(4)[1], ["/data.bin"])
        self.assertEqual(self.env.receipt("usfs.fixture", "1"), first)
        self.assertEqual(self.env.run("--bootchain-inputs")[0], 4)
        self.server.routes["/data.bin"] = {"body": b"recovered"}
        result, paths = self.retry(0)
        self.assertEqual(paths, ["/data.bin", "/terms.html"])
        self.assertEqual(result["summary"]["revised_rows"][0]["distinct_vintages"], 2)
        self.assertEqual(self.env.run("--bootchain-inputs")[:2], (0, [[sha(b"recovered")]]))

    def test_late_orphan_receipt_stops_the_whole_retry_before_fetch(self):
        self.env.write([self.missing, ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 4)
        self.server.routes["/data.bin"] = {"status": 503}
        self.assertEqual(self.env.run()[0], 4)
        st = store.Store(self.env.root)
        legacy = st.read_json(st.status, "usfs.fixture__1")
        del legacy["observations"], legacy["observations_sha256"]
        st.write_status("usfs.fixture__1", legacy)
        self.server.routes["/gone"] = {"body": b"restored"}
        before = self.snapshot()
        self.assertEqual(self.retry(8)[1], [])
        self.assertEqual(self.snapshot(), before)

    def test_refuse_changed_completed_row_before_pending_request(self):
        self.env.write([self.missing, ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 4)
        before = self.snapshot()
        for changes in (dict(tier="T3"), dict(path="/different"), dict(verified=None),
                        dict(terms_sha=sha(b"different")), dict(terms_path=None)):
            with self.subTest(changes=changes):
                self.env.write([self.missing, dict(ROW, **changes)], self.contacts("usfs"))
                self.assertEqual(self.retry(8)[1], [])
                self.assertEqual(self.snapshot(), before)

    def test_verify_all_rows_before_retry_even_when_damage_could_be_refetched(self):
        self.env.write([self.missing, ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 4)
        self.server.routes["/gone"] = {"body": BODY}
        path = Path(store.Store(self.env.root).object_path(sha(BODY), False))
        flip_first_byte(path)
        for key in ("digest_mismatches", "missing_objects"):
            if key == "missing_objects":
                path.unlink()
            before = self.snapshot()
            result, paths = self.retry(8)
            self.assertEqual(paths, [])
            self.assertEqual(result["summary"][key][0]["path"], str(path.relative_to(self.env.root)))
            self.assertEqual(self.snapshot(), before)

    def test_retry_requires_previous_pass_review_role_and_pin(self):
        self.env.write([self.missing], self.contacts("usfs"))
        result, paths = self.retry(8)
        self.assertEqual(paths, [])
        self.assertEqual(result["summary"]["missing_objects"][0]["code"], "FFOREST-REF-267")
        self.assertEqual(self.env.run()[0], 4)
        before = self.snapshot()
        requests = self.server.requests
        self.assertEqual(self.env.run("--retry-pending", expected_uid=42, euid=1)[0], 7)
        Path(self.env.lock).write_text(real_curl_pin_lines(digest="0" * 64))
        self.assertEqual(self.retry(6)[1], [])
        sel = Path(self.env.selection)
        sel.write_text(sel.read_text().replace("approved", "unreviewed"))
        self.assertEqual(self.retry(8)[1], [])
        self.assertEqual((self.server.requests, self.snapshot()), (requests, before))

    def test_incompatible_modes(self):
        for mode in (["--verify-only"], ["--handoff"], ["--bootchain-inputs"],
                     ["--observe-terms", "usfs.fixture", "1"]):
            with self.subTest(mode=mode), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as error:
                capture.parse_args(self.env.args(*mode, "--retry-pending"))
            self.assertEqual(error.exception.code, 2)


class RetainedObservationsTests(Base):
    stem = "usfs.fixture__1"

    def setUp(self):
        super().setUp()
        self.env.write([ROW], self.contacts("usfs"))
        self.st = store.Store(self.env.root)

    def status(self):
        return self.st.read_json(self.st.status, self.stem)

    def assert_retry_refused(self):
        def snapshot():
            return {name: (Path(self.env.root) / name).read_bytes() for name in self.env.tree()}

        before = snapshot()
        requests = self.server.requests
        self.server.routes["/data.bin"] = {"body": b"replacement data"}
        code, _, err = self.env.run()
        self.assertEqual((code, self.server.requests), (8, requests), err)
        self.assertEqual(snapshot(), before)

    def test_missing_status_does_not_replace_the_only_receipt(self):
        self.assertEqual(self.env.run()[0], 0)
        os.unlink(os.path.join(self.st.status, self.stem + ".json"))
        self.assert_retry_refused()

    def test_legacy_outage_cannot_erase_an_unlinked_receipt(self):
        self.assertEqual(self.env.run()[0], 0)
        self.server.routes["/data.bin"] = {"status": 404}
        self.assertEqual(self.env.run()[0], 4)
        legacy = self.status()
        del legacy["observations"]
        del legacy["observations_sha256"]
        self.st.write_status(self.stem, legacy)
        self.assert_retry_refused()

    def test_interrupted_first_receipt_preserves_both_observations(self):
        with mock.patch.object(store.Store, "write_receipt", side_effect=store.StoreError("interrupted")):
            self.assertEqual(self.env.run()[0], 5)
        first = self.status()["observations"][0]
        self.assertEqual(self.env.run("--verify-only")[0], 8)
        self.server.routes["/data.bin"] = {"body": b"revision"}
        self.assertEqual(self.env.run()[0], 0)
        prior, current = self.status()["observations"]
        self.assertEqual(prior, first)
        self.assertEqual(current["receipt"]["content_sha256"], sha(b"revision"))
        self.assertEqual(self.env.run("--verify-only")[0], 0)

    def test_old_history_must_cover_current_receipt_before_retry(self):
        self.assertEqual(self.env.run()[0], 0)
        status = self.status()
        status.pop("observations_sha256", None)
        status["observations"] = []
        self.st.write_status(self.stem, status)
        self.assertEqual(self.env.run("--verify-only")[0], 8)
        self.assert_retry_refused()

    def test_duplicate_legacy_history_fails_before_fetch(self):
        self.assertEqual(self.env.run()[0], 0)
        status = self.status()
        status.pop("observations_sha256", None)
        status["observations"] *= 2
        self.st.write_status(self.stem, status)
        self.assert_retry_refused()

    def test_truncating_or_reordering_prior_revisions_cannot_move_first_observation(self):
        self.assertEqual(self.env.run()[0], 0)
        self.server.routes["/data.bin"] = {"body": b"revised"}
        self.assertEqual(self.env.run()[0], 0)
        status = self.status()
        history = status["observations"]
        for changed in [history[1:], history[::-1], None]:
            with self.subTest(length=len(changed or [])):
                damaged = dict(status, observations=changed)
                if changed is None:
                    del damaged["observations"]
                self.st.write_status(self.stem, damaged)
                self.assertEqual(self.env.run("--verify-only")[0], 8)
                self.assert_retry_refused()

    def test_distinct_releases_cannot_share_a_store_path(self):
        rows = [dict(ROW, release="east__1"), dict(ROW, source_id="usfs.fixture__east")]
        self.env.write(rows, self.contacts("usfs"))
        code, _, err = self.env.run()
        self.assertEqual((code, self.server.requests, self.env.tree()), (8, 0, []), err)
        self.assertIn("usfs.fixture__east__1", err)

    def test_revision_after_outage_preserves_original_interval_and_bytes(self):
        self.assertEqual(self.env.run()[0], 0)
        _, first = self.env.receipt("usfs.fixture", "1")
        self.server.routes["/data.bin"] = {"status": 404}
        self.assertEqual(self.env.run()[0], 4)
        self.assertIsNone(self.status()["receipt"])
        self.assertEqual(self.status()["observations"][0]["receipt"], first)
        self.server.routes["/data.bin"] = {"body": b"revised volume"}
        code, lines, _ = self.env.run()
        self.assertEqual(code, 0)
        revised = lines[0]["summary"]["revised_rows"][0]
        self.assertEqual((revised["distinct_vintages"], revised["first_receipt_sha256"]),
                         (2, sha(store.p8(first))))
        _, second = self.env.receipt("usfs.fixture", "1")
        # Returning to already observed bytes retains their original evidence.
        self.server.routes["/data.bin"] = {"body": BODY}
        self.assertEqual(self.env.run()[0], 0)
        self.assertEqual([o["receipt"] for o in self.status()["observations"]], [first, second])
        os.unlink(self.st.object_path(second["content_sha256"], False))
        code, _, err = self.env.run("--verify-only")
        self.assertEqual(code, 8)
        self.assertIn(second["content_sha256"], err)

    def test_changed_terms_keep_original_and_quarantined_observation(self):
        self.assertEqual(self.env.run()[0], 0)
        self.server.routes["/terms.html"] = {"body": b"new terms"}
        self.assertEqual(self.env.run()[0], 4)
        history = self.status()["observations"]
        self.assertEqual([o["custody"] for o in history], [False, True])
        self.assertEqual([o["receipt"]["terms_sha256"] for o in history], [sha(TERMS_BODY), sha(b"new terms")])
        self.assertEqual(self.env.run("--verify-only")[0], 4)

    def test_legacy_first_capture_survives_interrupted_current_receipt_update(self):
        self.assertEqual(self.env.run()[0], 0)
        _, first = self.env.receipt("usfs.fixture", "1")
        legacy = self.status()
        del legacy["observations"]
        del legacy["observations_sha256"]
        del legacy["receipt_sha256"]
        self.st.write_status(self.stem, legacy)
        self.server.routes["/data.bin"] = {"body": b"revision"}
        with mock.patch.object(store.Store, "write_receipt", side_effect=store.StoreError("interrupted")):
            self.assertEqual(self.env.run()[0], 5)
        self.assertEqual(self.env.run("--verify-only")[0], 8)
        self.server.routes["/data.bin"] = {"body": b"newer revision"}
        self.assertEqual(self.env.run()[0], 0)
        history = self.status()["observations"]
        self.assertEqual(history[0]["receipt"], first)
        self.assertEqual([o["receipt"]["content_sha256"] for o in history],
                         [sha(BODY), sha(b"revision"), sha(b"newer revision")])

    def test_corrupt_history_blocks_recapture(self):
        self.assertEqual(self.env.run()[0], 0)
        status = self.status()
        status["observations"][0]["receipt"]["retrieved"]["lo"] = 0
        self.st.write_status(self.stem, status)
        self.assertEqual(self.env.run("--verify-only")[0], 8)
        requests = self.server.requests
        self.assertEqual(self.env.run()[0], 8)
        self.assertEqual(self.server.requests, requests)


class BootstrapInputsTests(Base):
    boot = Path(HERE).parent / "bootchain"
    gold = boot / "goldens"

    def setUp(self):
        super().setUp()
        self.inputs = Path(self.env.dir) / "inputs.json"

    def export(self, expected=0):
        def snapshot():
            return {name: (Path(self.env.root) / name).read_bytes() for name in self.env.tree()}

        before = snapshot()
        requests = self.server.requests
        result = subprocess.run(
            [sys.executable, "-I", Path(HERE) / "inject_role.py", *self.env.args("--bootchain-inputs")],
            capture_output=True, timeout=60,
        )
        self.assertEqual((result.returncode, self.server.requests), (expected, requests), result.stderr)
        self.assertEqual(snapshot(), before)
        if expected:
            self.assertEqual(json.loads(result.stdout)["summary"]["exit_code"], expected)
        else:
            self.inputs.write_bytes(result.stdout)
        return result.stdout

    def consume(self, verb, expected=0):
        if verb == "verify":
            args = ["--chain", self.gold / "golden.ndjson", "--info-dir", self.gold / "info"]
        elif verb == "register":
            args = ["--chain", self.inputs.parent / "forecasts.ndjson", "--batch", self.boot / "registration.json"]
        else:
            spans = Path(self.env.dir) / "spans.json"
            spans.write_bytes(store.p8({"bc.bcts.auction": 1, "tx.ttpt.pine_saw": 5, "us.bls.wpu0811": 10}))
            args = ["--archive-dir", self.gold / "archive", "--spans-json", spans]
        result = subprocess.run(
            [sys.executable, "-I", self.boot / "bootchain.py", verb, *args,
             "--ids-csv", self.gold / "ids.csv", "--bd115-receipts", self.inputs],
            capture_output=True, timeout=120,
        )
        self.assertEqual(result.returncode, expected, result.stderr)
        if expected:
            self.assertEqual(result.stdout, b"")
            self.assertEqual(json.loads(result.stderr)["code"], "FFOREST-REF-218")
        return result.stdout

    def test_capture_to_frozen_forecasts_and_archive(self):
        # These are the exact bodies hashed by build_golden_bundle. Repeat
        # one body under a second release to exercise content deduplication.
        rows = []
        for i, lane in enumerate(["ttpt", "bcts", "ppi-wpu0811", "bcts"]):
            path = f"/{i}"
            self.server.routes[path] = {"body": f"fixture-bd115-{lane}-2026-01".encode()}
            rows.append(dict(ROW, release=str(i), path=path))
        self.env.write(rows, self.contacts("usfs"))
        # Obtain the pin before activating the four rows for the bootstrap commands.
        Path(self.env.manifest).write_text("")
        code, observed, _ = self.env.run("--observe-terms", ROW["source_id"], "0")
        self.assertEqual((code, self.server.requests), (0, 1))
        self.env.write([dict(row, terms_sha=observed[0]["terms_sha256"]) for row in rows], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        original = self.export()
        self.assertEqual(original, (self.gold / "bd115_receipts.json").read_bytes())
        self.assertEqual(len(json.loads(self.consume("register"))["line_digests"]), 2)
        chain = self.inputs.parent / "forecasts.ndjson"
        ttpt = b"".join((self.gold / "golden.ndjson").read_bytes().splitlines(keepends=True)[:2])
        self.assertEqual(chain.read_bytes(), ttpt)
        self.assertEqual(json.loads(self.consume("verify"))["forecasts"], 5)
        self.assertEqual(self.consume("archive-drill"), (self.gold / "archive_drill_report.golden.json").read_bytes())

        # Revised source bytes must not authorize an older forecast input.
        self.server.routes["/0"] = {"body": b"revised TTPT"}
        self.assertEqual(self.env.run()[0], 0)
        updated = json.loads(self.export())
        self.assertIn(sha(b"revised TTPT"), updated)
        self.assertNotIn(sha(b"fixture-bd115-ttpt-2026-01"), updated)
        for verb in ["verify", "archive-drill", "register"]:
            self.consume(verb, 8)
        self.assertEqual(chain.read_bytes(), ttpt)

    def test_two_capture_dates_feed_one_forecast_chain_without_union(self):
        root = self.inputs.parent
        chain, captures = root / "prices.ndjson", root / "captures"
        batch = root / "batch.json"
        request = json.loads((self.boot / "registration.json").read_bytes())
        self.env.write([ROW], self.contacts("usfs"))

        def run(verb, *args, expected=0):
            result = subprocess.run(
                [sys.executable, "-BI", self.boot / "bootchain.py", verb, "--chain", chain,
                 "--ids-csv", self.gold / "ids.csv", *args], capture_output=True, timeout=60)
            self.assertEqual(result.returncode, expected, result.stderr)
            if expected:
                self.assertEqual(json.loads(result.stderr)["code"], "FFOREST-REF-218")
            else:
                return json.loads(result.stdout)

        register = ["--batch", batch, "--bd115-receipts", self.inputs, "--batch-receipts", captures]
        verify = ["--info-dir", root / "info", "--require-pairable"]
        for number, body in enumerate((b"fixture-bd115-ttpt-2026-01", b"revised TTPT")):
            self.server.routes["/data.bin"] = {"body": body}
            self.assertEqual(self.env.run()[0], 0)
            exported = self.export()
            self.assertEqual(json.loads(exported), [sha(body)])
            request["batch"] = number
            request["questions"][0]["inputs"] = [sha(body)]
            batch.write_bytes(store.p8(request))
            run("register", *register)
            self.assertEqual((captures / f"{number}.json").read_bytes(), exported)
        before = chain.read_bytes()
        self.assertTrue(before.startswith(b"".join((self.gold / "golden.ndjson").read_bytes().splitlines(True)[:2])))
        run("verify", *verify, "--bd115-receipts", self.inputs, expected=8)
        report = run("verify", *verify, "--batch-receipts", captures)
        self.assertEqual((report["verified_capture_batches"], report["forecasts"]), ([0, 1], 4))
        request["batch"] = 2
        request["questions"][0]["inputs"] = json.loads((captures / "0.json").read_bytes())
        batch.write_bytes(store.p8(request))
        run("register", *register, expected=8)
        self.assertFalse((captures / "2.json").exists())
        self.assertEqual(chain.read_bytes(), before)

    def test_no_consumer_treats_object_keys_as_receipts(self):
        hashes = json.loads((self.gold / "bd115_receipts.json").read_bytes())
        for verb in ["verify", "archive-drill", "register"]:
            self.consume(verb, 8)  # missing file
            for bad in [dict.fromkeys(hashes, False), hashes + [[]], hashes + ["A" * 64]]:
                self.inputs.write_bytes(store.p8(bad))
                self.consume(verb, 8)
            self.inputs.unlink()

    def test_role_pending_terms_and_corrupt_store_never_export_partial_inputs(self):
        self.env.write([ROW, dict(ROW, release="2", path="/gone")], self.contacts("usfs"))
        self.assertEqual(self.env.run("--bootchain-inputs", expected_uid=4242, euid=501)[0], 7)
        self.assertEqual(self.server.requests, 0)
        self.assertEqual(self.env.run()[0], 4)
        self.export(4)
        self.env.write([ROW], self.contacts("usfs"))
        self.server.routes["/terms.html"] = {"body": b"changed terms"}
        self.assertEqual(self.env.run()[0], 4)
        self.export(4)
        self.server.routes["/terms.html"] = {"body": TERMS_BODY}
        self.assertEqual(self.env.run()[0], 0)
        self.assertEqual(json.loads(self.export()), [sha(BODY)])
        flip_first_byte(store.Store(self.env.root).object_path(sha(BODY), False))
        self.export(8)


class PresaleTests(Base):
    def test_presale_raw_only(self):
        self.env.write([dict(ROW, source_id="wadnr.presale", release="2026-11", tier="T3", path="/data.csv.gz")],
                       self.contacts("wadnr"))
        self.assertEqual(self.env.run()[0], 0)
        tree = self.env.tree()
        self.assertEqual(len([t for t in tree if "receipts" in t]), 1)
        for rel in tree:
            top = rel.split(os.sep)
            self.assertIn(top[2], ("raw", "receipts", "status", "summary.json"), rel)
            for word in ("snapshot", "classif", "blake3", "manifest"):
                self.assertNotIn(word, rel.lower())
        _, receipt = self.env.receipt("wadnr.presale", "2026-11")
        self.assertEqual(len(receipt["content_sha256"]), 64)
        self.assertEqual(receipt["members"], [])
        with open(os.path.join(self.env.root, "custody", "week1", "raw", sha(GZ_BODY)), "rb") as f:
            self.assertEqual(f.read(), GZ_BODY)  # still compressed: no member listing, no decode

    def test_tool_modules_are_stdlib_only_and_do_not_parse(self):
        stdlib = set(sys.stdlib_module_names)
        local = {"capture", "fetch", "manifest", "store", "tomlsubset", "verify"}
        banned_calls = {"gzip", "zipfile", "tarfile", "bz2", "lzma", "zlib", "sqlite3", "csv", "xml", "hashlib.blake2b"}
        for name in sorted(os.listdir(HERE)):
            if not name.endswith(".py") or name.startswith("test") or name == "inject_role.py":
                continue
            with open(os.path.join(HERE, name), encoding="utf-8") as f:
                tree = ast.parse(f.read())
            for node in ast.walk(tree):
                mods = []
                if isinstance(node, ast.Import):
                    mods = [a.name.split(".")[0] for a in node.names]
                elif isinstance(node, ast.ImportFrom) and node.module:
                    mods = [node.module.split(".")[0]]
                for m in mods:
                    self.assertTrue(m in stdlib or m in local, f"{name} imports non-stdlib {m}")
                    self.assertNotIn(m, banned_calls, f"{name} imports a decoder: {m}")


class SummaryAndVerifyTests(Base):
    def three(self):
        self.env.write(
            [dict(ROW, source_id="usfs.one"), dict(ROW, source_id="usfs.two", tier="T3", path="/data.csv.gz"),
             dict(ROW, source_id="usfs.three", path="/gone")],
            self.contacts("usfs"),
        )
        return self.env.run()

    def test_identity(self):
        code, lines, _ = self.three()
        self.assertEqual(code, 4)
        s = lines[0]["summary"]
        self.assertEqual((s["manifest_len"], s["captured"], s["pending"]), (3, 2, 1))
        self.assertEqual(s["identity"], {"captured_plus_pending": 3, "manifest_len": 3, "holds": True})
        self.assertEqual([p["source_id"] for p in s["pending_rows"]], ["usfs.three"])
        self.assertEqual(s["pending_rows"][0]["refusal"]["code"], "FFOREST-REF-268")
        self.assertEqual(s["dependent_gates_held"], ["BD-110"])  # usfs.three has no per-source bead in the table
        with open(os.path.join(self.env.root, "mirror", "week1", "summary.json"), "rb") as f:
            self.assertEqual(json.loads(f.read())["captured"], 2)  # the summary is also on disk
        # verification alone agrees
        code, lines, _ = self.env.run("--verify-only")
        self.assertEqual(code, 4)
        self.assertEqual(lines[0]["summary"]["captured"], 2)

    def test_deleting_a_receipt_breaks_identity(self):
        self.three()
        os.unlink(os.path.join(self.env.root, "mirror", "week1", "receipts", "usfs.one__1.json"))
        code, lines, err = self.env.run("--verify-only")
        self.assertEqual(code, 8)
        s = lines[0]["summary"]
        self.assertFalse(s["identity"]["holds"])
        self.assertEqual((s["captured"], s["pending"]), (1, 1))
        self.assertEqual(s["missing_objects"][0]["code"], "FFOREST-REF-267")
        self.assertIn("usfs.one__1.json", err)

    def test_deleting_a_status_record_breaks_identity(self):
        self.three()
        os.unlink(os.path.join(self.env.root, "mirror", "week1", "status", "usfs.three__1.json"))
        code, lines, _ = self.env.run("--verify-only")
        self.assertEqual(code, 8)
        self.assertFalse(lines[0]["summary"]["identity"]["holds"])

    def test_flip_byte_218(self):
        self.three()
        for where, digest in (("mirror", sha(BODY)), ("custody", sha(GZ_BODY))):
            path = os.path.join(self.env.root, where, "week1", "raw", digest)
            with open(path, "rb") as f:
                original = f.read()
            flip_first_byte(path)
            code, lines, err = self.env.run("--verify-only")
            self.assertEqual(code, 8, where)
            mism = lines[0]["summary"]["digest_mismatches"]
            self.assertEqual([m["path"] for m in mism], [os.path.join(where, "week1", "raw", digest)])
            self.assertEqual(mism[0]["code"], "FFOREST-REF-218")
            self.assertIn(os.path.join(where, "week1", "raw", digest), err)
            with open(path, "wb") as f:  # restore: the verification is clean again
                f.write(original)
            os.chmod(path, 0o400)
            self.assertEqual(self.env.run("--verify-only")[0], 4)

    def test_flip_in_header_object_and_missing_object(self):
        self.three()
        _, receipt = self.env.receipt("usfs.one", "1")
        hpath = os.path.join(self.env.root, "custody", "week1", "raw", receipt["headers_sha256"])
        flip_first_byte(hpath)
        code, lines, _ = self.env.run("--verify-only")
        self.assertEqual(code, 8)
        self.assertEqual(lines[0]["summary"]["digest_mismatches"][0]["path"], os.path.relpath(hpath, self.env.root))
        os.unlink(hpath)
        code, lines, _ = self.env.run("--verify-only")
        self.assertEqual(code, 8)
        self.assertEqual(lines[0]["summary"]["missing_objects"][0]["code"], "FFOREST-REF-267")

    def test_verify_rejects_replaced_manifest_url_or_terms(self):
        self.env.write([ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        requests = self.server.requests
        for changed in (dict(ROW, path="/later"), dict(ROW, terms_sha=sha(b"other terms"))):
            with self.subTest(row=changed):
                self.env.write([changed], self.contacts("usfs"))
                code, lines, _ = self.env.run("--verify-only")
                self.assertEqual(code, 8)
                self.assertEqual(lines[0]["summary"]["captured"], 0)
        self.assertEqual(self.server.requests, requests)

    def test_receipt_swapped_between_releases_with_same_url(self):
        rows = [ROW, dict(ROW, release="2")]
        self.env.write(rows, self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        st = store.Store(self.env.root)
        _, receipt = self.env.receipt("usfs.fixture", "2")
        st.write_receipt("usfs.fixture__1", receipt)
        code, lines, err = self.env.run("--verify-only")
        self.assertEqual((code, lines[0]["summary"]["captured"]), (8, 1))
        self.assertIn("receipt digest differs", err)

    def test_read_existing_receipt_without_new_status_digest(self):
        self.env.write([ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        st = store.Store(self.env.root)
        status = st.read_json(st.status, "usfs.fixture__1")
        del status["receipt_sha256"]
        st.write_status("usfs.fixture__1", status)
        self.assertEqual(self.env.run("--verify-only")[0], 0)
        _, receipt = self.env.receipt("usfs.fixture", "1")
        for bad in (dict(receipt, source_id="usfs.wrong"), dict(receipt, body_bytes=True),
                    dict(receipt, retrieved=None), dict(receipt, content_sha256="/invalid"),
                    dict(receipt, retrieved={**receipt["retrieved"], "lo": 2**63}), "invalid"):
            with self.subTest(record=bad):
                st.write_receipt("usfs.fixture__1", bad)
                code, lines, _ = self.env.run("--verify-only")
                self.assertEqual((code, lines[0]["summary"]["captured"]), (8, 0))

    def test_rehash_once_per_path_including_shared_terms(self):
        self.three()
        with mock.patch.object(store, "sha256_file", wraps=store.sha256_file) as hashed:
            code, _, _ = self.env.run("--verify-only")
        self.assertEqual(code, 4)
        paths = [call.args[0] for call in hashed.call_args_list]
        self.assertCountEqual(paths, [os.path.join(self.env.root, p) for p in self.env.tree() if "/raw/" in p])

    def test_lost_unreceipted_custody_bytes_fail_verification(self):
        self.env.write([dict(ROW, terms_path="/gone")], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 4)
        os.unlink(store.Store(self.env.root).object_path(sha(BODY), True))
        code, lines, _ = self.env.run("--verify-only")
        self.assertEqual(code, 8)
        self.assertEqual(lines[0]["summary"]["missing_objects"][0]["code"], "FFOREST-REF-267")

    def test_malformed_status_is_reported_without_crashing_summary(self):
        self.env.write([dict(ROW, path="/gone")], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 4)
        st = store.Store(self.env.root)
        status = st.read_json(st.status, "usfs.fixture__1")
        for bad in ([], dict(status, refusal=None), dict(status, release="other")):
            with self.subTest(record=bad):
                st.write_status("usfs.fixture__1", bad)
                code, lines, _ = self.env.run("--verify-only")
                self.assertEqual((code, lines[0]["summary"]["pending"]), (8, 0))

    def test_verify_only_fetches_nothing_and_creates_nothing(self):
        self.env.write([ROW], self.contacts("usfs"))
        code, _, _ = self.env.run("--verify-only")
        self.assertEqual(code, 8)  # nothing was captured, so the registered row has no status record
        self.assertEqual(self.server.requests, 0)
        self.assertEqual(os.listdir(self.env.root), [])


def strip_retrieved(receipt):
    r = dict(receipt)
    r.pop("retrieved")
    return r


class PropertyTests(Base):
    rows = [
        dict(ROW, source_id="usfs.a"),
        dict(ROW, source_id="usfs.b", tier="T3", path="/data.csv.gz"),
        dict(ROW, source_id="usfs.c", path="/gone"),
        dict(ROW, source_id="usfs.d", terms_sha=sha(b"not the terms")),
    ]

    def receipts(self, env):
        d = os.path.join(env.root, "mirror", "week1", "receipts")
        out = {}
        for n in sorted(os.listdir(d)):
            with open(os.path.join(d, n), "rb") as f:
                out[n] = f.read()
        return out

    def check_invariants(self, env, lines):
        s = lines[0]["summary"]
        self.assertEqual(s["captured"] + s["pending"], s["manifest_len"])
        _, counts = verify.verify(store.Store(env.root), manifest.load_manifest(env.manifest))
        self.assertTrue(counts["identity"])
        self.assertEqual(s["digest_mismatches"], [])

    def test_rerun_is_idempotent_except_retrieved(self):
        env = self.env
        env.write(self.rows, self.contacts("usfs"))
        c1, l1, _ = env.run()
        first, tree1 = self.receipts(env), env.tree()
        c2, l2, _ = env.run()
        second, tree2 = self.receipts(env), env.tree()
        self.assertEqual((c1, c2), (4, 4))
        self.assertEqual(tree1, tree2)  # same stored file names
        self.assertEqual(sorted(first), sorted(second))
        for name in first:
            a, b = json.loads(first[name]), json.loads(second[name])
            self.assertEqual(strip_retrieved(a), strip_retrieved(b), name)  # content and terms digests identical
        self.check_invariants(env, l1)
        self.check_invariants(env, l2)

    def test_row_order_changes_nothing(self):
        env_a = self.env
        env_b = Env(self.server)
        self.addCleanup(env_b.cleanup)
        env_a.write(self.rows, self.contacts("usfs"))
        env_b.write(list(reversed(self.rows)), self.contacts("usfs"))
        ca, la, _ = env_a.run()
        cb, lb, _ = env_b.run()
        self.assertEqual((ca, cb), (4, 4))
        ra, rb = self.receipts(env_a), self.receipts(env_b)
        self.assertEqual(sorted(ra), sorted(rb))
        for name in ra:
            self.assertEqual(strip_retrieved(json.loads(ra[name])), strip_retrieved(json.loads(rb[name])), name)
        key = lambda p: (p["source_id"], p["release"])
        self.assertEqual(sorted(la[0]["summary"]["pending_rows"], key=key), sorted(lb[0]["summary"]["pending_rows"], key=key))
        self.assertEqual(env_a.tree(), env_b.tree())
        self.check_invariants(env_a, la)
        self.check_invariants(env_b, lb)

    def test_rehash_every_stored_object(self):
        env = self.env
        env.write(self.rows, self.contacts("usfs"))
        _, lines, _ = env.run()
        self.check_invariants(env, lines)
        for rel in env.tree():
            if "/raw/" in rel:
                with open(os.path.join(env.root, rel), "rb") as f:
                    self.assertEqual(sha(f.read()), os.path.basename(rel))


if __name__ == "__main__":
    unittest.main()
