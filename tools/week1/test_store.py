"""store::tests and receipt::tests. INTEGRATION against a local http.server; not the live capture."""

import json
import os
import stat
import time

import store
import testsupport
from testsupport import Base, BODY, GZ_BODY, TERMS_BODY, sha

ROW = {"source_id": "usfs.fixture", "release": "1", "path": "/data.bin"}


class StoreTests(Base):
    def read(self, rel):
        with open(os.path.join(self.env.root, rel), "rb") as f:
            return f.read()

    def test_body_named_by_sha256(self):
        self.env.write([ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        path = os.path.join(self.env.root, "mirror", "week1", "raw", sha(BODY))
        self.assertTrue(os.path.isfile(path), self.env.tree())
        with open(path, "rb") as f:
            self.assertEqual(f.read(), BODY)  # identical to the served bytes
        for name in os.listdir(os.path.dirname(path)):
            with open(os.path.join(os.path.dirname(path), name), "rb") as f:
                self.assertEqual(sha(f.read()), name)  # every object name is its content hash

    def test_no_transform(self):
        self.env.write([dict(ROW, path="/data.csv.gz")], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        with open(os.path.join(self.env.root, "mirror", "week1", "raw", sha(GZ_BODY)), "rb") as f:
            stored = f.read()
        self.assertEqual(stored, GZ_BODY)  # stored as received, despite Content-Encoding: gzip
        self.assertEqual(stored[:2], b"\x1f\x8b")  # still compressed
        _, receipt = self.env.receipt("usfs.fixture", "1")
        self.assertEqual(receipt["body_bytes"], len(GZ_BODY))

    def test_empty_body_is_stored(self):
        self.server.routes["/empty"] = {"body": b""}
        self.env.write([dict(ROW, path="/empty")], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        _, receipt = self.env.receipt("usfs.fixture", "1")
        self.assertEqual((receipt["body_bytes"], receipt["content_sha256"]), (0, sha(b"")))

    def test_protected_to_custody(self):
        self.env.write(
            [dict(ROW, source_id="usfs.t1row"), dict(ROW, source_id="usfs.t3row", tier="T3", path="/data.csv.gz"),
             dict(ROW, source_id="usfs.untiered", release="2", tier=None, path="/gone")],
            self.contacts("usfs"),
        )
        code, _, _ = self.env.run()
        self.assertEqual(code, 4)
        root = self.env.root
        self.assertTrue(os.path.isfile(os.path.join(root, "mirror", "week1", "raw", sha(BODY))))
        self.assertTrue(os.path.isfile(os.path.join(root, "custody", "week1", "raw", sha(GZ_BODY))))
        self.assertFalse(os.path.exists(os.path.join(root, "mirror", "week1", "raw", sha(GZ_BODY))))  # no protected byte in mirror/
        self.assertFalse(os.path.exists(os.path.join(root, "custody", "week1", "raw", sha(BODY))))
        for d in ("custody", os.path.join("custody", "week1"), os.path.join("custody", "week1", "raw")):
            self.assertEqual(stat.S_IMODE(os.stat(os.path.join(root, d)).st_mode), 0o700, d)
        mirror_bytes = b"".join(self.read(p) for p in self.env.tree() if p.startswith("mirror"))
        self.assertNotIn(GZ_BODY, mirror_bytes)

    def test_untiered_row_fails_closed_into_custody(self):
        self.env.write([dict(ROW, tier=None)], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        self.assertTrue(os.path.isfile(os.path.join(self.env.root, "custody", "week1", "raw", sha(BODY))))
        self.assertFalse(os.path.exists(os.path.join(self.env.root, "mirror", "week1", "raw", sha(BODY))))

    def test_terms_bytes_stored_beside_content(self):
        self.env.write([ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        self.assertTrue(os.path.isfile(os.path.join(self.env.root, "mirror", "week1", "raw", sha(TERMS_BODY))))

    def test_unwritable_custody_is_exit_5_before_any_request(self):
        self.env.write([ROW], self.contacts("usfs"))
        with open(os.path.join(self.env.root, "custody"), "w") as f:  # a file where the custody directory must be
            f.write("planted")
        code, lines, _ = self.env.run()
        self.assertEqual(code, 5)
        self.assertEqual(lines[0]["refusal"]["name"], "FoundationIoFailure")
        self.assertEqual(self.server.requests, 0)


class ReceiptTests(Base):
    def test_p8_field_set(self):
        self.env.write([ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        raw, receipt = self.env.receipt("usfs.fixture", "1")
        self.assertEqual(list(receipt), sorted(store.RECEIPT_KEYS))  # ten keys, in raw-byte order
        self.assertEqual(len(receipt), 10)
        self.assertEqual(raw, json.dumps(receipt, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode())
        self.assertFalse(raw.endswith(b"\n"))  # no trailing newline
        for key in ("headers_sha256", "content_sha256", "terms_sha256"):
            self.assertRegex(receipt[key], r"^[0-9a-f]{64}$")
        self.assertEqual(receipt["members"], [])
        self.assertEqual(receipt["http_status"], 200)
        self.assertEqual(receipt["body_bytes"], len(BODY))
        self.assertEqual(receipt["content_sha256"], sha(BODY))
        self.assertEqual(receipt["terms_sha256"], sha(TERMS_BODY))
        self.assertEqual(receipt["tool"], "FF-ORA-CURL")
        self.assertEqual(receipt["source_id"], "usfs.fixture")
        self.assertLessEqual(receipt["retrieved"]["lo"], receipt["retrieved"]["hi"])
        self.assertIsInstance(receipt["retrieved"]["lo"], int)

    def test_path_and_time_rule(self):
        self.env.write([ROW], self.contacts("usfs"))
        before = time.time_ns() // 1000
        self.assertEqual(self.env.run()[0], 0)
        after = time.time_ns() // 1000
        path = os.path.join(self.env.root, "mirror", "week1", "receipts", "usfs.fixture__1.json")
        self.assertTrue(os.path.isfile(path))
        _, receipt = self.env.receipt("usfs.fixture", "1")
        self.assertEqual(receipt["retrieved"]["evidence"], {"receipt": None, "source": "Mirror"})
        lo, hi = receipt["retrieved"]["lo"], receipt["retrieved"]["hi"]
        arrival = self.server.log[0][1]  # the server's wall clock when the content request arrived
        self.assertLessEqual(before, lo)
        self.assertLessEqual(lo, arrival)  # lo is taken before the request
        self.assertLessEqual(arrival, hi)  # hi is after it
        self.assertLessEqual(hi, after)
        self.assertLess(lo, self.server.log[1][1])  # the terms request came later than lo as well

    def test_argv_redacts_secrets(self):
        planted = "SECRETVALUE123"  # planted negative: this must never reach a receipt or disk
        self.env.write([dict(ROW, url=f"{self.server.base}/data.bin?api_key={planted}")], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        raw, receipt = self.env.receipt("usfs.fixture", "1")
        self.assertIn("<redacted>", receipt["argv"])
        self.assertNotIn(planted.encode(), raw)
        for rel in self.env.tree():  # the secret appears nowhere under mirror/ or custody/ (headers included)
            with open(os.path.join(self.env.root, rel), "rb") as f:
                self.assertNotIn(planted.encode(), f.read(), rel)
        # the request really carried it
        self.assertIn(f"api_key={planted}", [e[2] for e in self.server.log][0])

    def test_redact_argv_unit(self):
        r = store.redact_argv
        self.assertEqual(r(["curl", "-H", "Authorization: Bearer abc", "https://x/y"]), ["curl", "-H", "<redacted>", "https://x/y"])
        self.assertEqual(r(["curl", "--user", "name:pw", "https://x"]), ["curl", "--user", "<redacted>", "https://x"])
        self.assertEqual(r(["curl", "https://u:p@host/x"]), ["curl", "<redacted>"])
        self.assertEqual(r(["curl", "https://h/x?token=abc&a=1"]), ["curl", "<redacted>"])
        self.assertEqual(r(["curl", "--password=hunter2"]), ["curl", "<redacted>"])
        self.assertEqual(r(["curl", "--user-agent", "fixture/1", "https://h/plain"]), ["curl", "--user-agent", "fixture/1", "https://h/plain"])

    def test_headers_kept_only_in_custody(self):
        self.env.write([ROW], self.contacts("usfs"))
        self.assertEqual(self.env.run()[0], 0)
        _, receipt = self.env.receipt("usfs.fixture", "1")
        hpath = os.path.join(self.env.root, "custody", "week1", "raw", receipt["headers_sha256"])
        with open(hpath, "rb") as f:
            headers = f.read()
        self.assertTrue(headers.startswith(b"HTTP/1.1 200"))
        self.assertEqual(sha(headers), receipt["headers_sha256"])
        for rel in self.env.tree():
            if rel.startswith("mirror"):
                with open(os.path.join(self.env.root, rel), "rb") as f:
                    self.assertNotIn(b"HTTP/1.1", f.read(), rel)  # no header bytes under mirror/
        self.assertFalse(os.path.exists(os.path.join(self.env.root, "mirror", "week1", "raw", receipt["headers_sha256"])))


if __name__ == "__main__":
    import unittest
    unittest.main()
