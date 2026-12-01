"""role, terms, capture, summary, verify tests and the property tests.

INTEGRATION against a local http.server on 127.0.0.1 with the real `curl`; this is NOT the live capture.
"""

import ast
import contextlib
import io
import json
import os
import subprocess
import sys
import unittest
from unittest import mock

import capture
import manifest
import store
import verify
from testsupport import Base, Env, BODY, GZ_BODY, TERMS_BODY, sha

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
