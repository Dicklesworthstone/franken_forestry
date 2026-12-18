"""fetch::tests. INTEGRATION against a local http.server on 127.0.0.1 with the real `curl`; not the live capture."""

import os
import time

import fetch
import testsupport
from testsupport import Base, BODY, sha

ROW = {"source_id": "usfs.fixture", "release": "1", "path": "/data.bin"}


class FetchTests(Base):
    def test_status_404_is_pending_268(self):
        self.env.write([dict(ROW, path="/gone")], self.contacts("usfs"))
        code, lines, _ = self.env.run()
        self.assertEqual(code, 4)
        s = lines[0]["summary"]
        self.assertEqual((s["captured"], s["pending"]), (0, 1))
        r = s["pending_rows"][0]["refusal"]
        self.assertEqual(r["code"], "FFOREST-REF-268")
        self.assertEqual(r["exit"], 5)
        self.assertIs(r["retryable"], True)
        self.assertIn("HTTP 404", r["reason"])
        self.assertEqual(os.listdir(os.path.join(self.env.root, "mirror", "week1", "raw")), [])  # no body stored
        self.assertEqual(os.listdir(os.path.join(self.env.root, "custody", "week1", "raw")), [])
        self.assertEqual(os.listdir(os.path.join(self.env.root, "mirror", "week1", "receipts")), [])

    def test_timeout_is_pending_268(self):
        self.env.write([dict(ROW, path="/stall")], self.contacts("usfs"))
        t0 = time.monotonic()
        code, lines, _ = self.env.run()  # the harness passes --stall-timeout 2
        self.assertLess(time.monotonic() - t0, 25)
        self.assertEqual(code, 4)
        r = lines[0]["summary"]["pending_rows"][0]["refusal"]
        self.assertEqual(r["code"], "FFOREST-REF-268")
        self.assertIn("curl exit 28", r["reason"])

    def test_missing_contact_is_pending_268_with_zero_requests(self):
        self.env.write([ROW], self.contacts("someoneelse"))  # no [[contact]] for usfs
        code, lines, _ = self.env.run()
        self.assertEqual(code, 4)
        self.assertEqual(self.server.requests, 0)
        self.assertIn("no declared User-Agent", lines[0]["summary"]["pending_rows"][0]["refusal"]["reason"])

    def test_unset_user_agent_is_pending_268_with_zero_requests(self):
        self.env.write([ROW], {"usfs": {"ua": None, "hosts": []}})
        code, _, _ = self.env.run()
        self.assertEqual(code, 4)
        self.assertEqual(self.server.requests, 0)

    def test_declared_user_agent_is_sent(self):
        self.env.write([ROW], self.contacts("usfs", ua="declared-agent/9"))
        code, _, _ = self.env.run()
        self.assertEqual(code, 0)
        self.assertEqual({entry[3] for entry in self.server.log}, {"declared-agent/9"})

    def test_curl_pin_mismatch_526(self):
        self.env.write([ROW], self.contacts("usfs"))
        with open(self.env.lock, "w") as f:
            f.write(testsupport.real_curl_pin_lines(digest="0" * 64))
        code, lines, _ = self.env.run()
        self.assertEqual((code, lines[0]["refusal"]["code"], lines[0]["refusal"]["exit"]), (6, "FFOREST-REF-526", 6))
        self.assertEqual(self.server.requests, 0)
        self.assertEqual(self.env.tree(), [])
        with open(self.env.lock, "w") as f:
            f.write(testsupport.real_curl_pin_lines(version="0.0.1"))
        code, lines, _ = self.env.run()
        self.assertEqual((code, lines[0]["refusal"]["code"]), (6, "FFOREST-REF-526"))
        self.assertEqual(self.server.requests, 0)

    def test_missing_stack_lock_is_526(self):
        self.env.write([ROW], self.contacts("usfs"))
        os.unlink(self.env.lock)
        code, lines, _ = self.env.run()
        self.assertEqual((code, lines[0]["refusal"]["code"]), (6, "FFOREST-REF-526"))
        self.assertEqual(self.server.requests, 0)

    def test_pin_accepts_the_matching_curl(self):
        pin = fetch.resolve_pin(self.env.lock)
        self.assertEqual(pin.sha256, fetch._file_sha256(pin.path))

    def test_a_substitute_curl_binary_fails_the_pin(self):
        substitute = os.path.join(self.env.dir, "curl")
        with open(substitute, "w") as f:
            f.write('#!/bin/sh\necho ran > "$0.ran"\necho "curl 8.7.1 (substitute)"\n')
        os.chmod(substitute, 0o755)
        with self.assertRaises(fetch.PinError):
            fetch.resolve_pin(self.env.lock, substitute)
        self.assertFalse(os.path.exists(substitute + ".ran"))

    def test_ambiguous_curl_pin_never_selects_first_row(self):
        with open(self.env.lock, "a") as f:
            f.write(testsupport.real_curl_pin_lines(digest="0" * 64))
        with self.assertRaisesRegex(fetch.PinError, "duplicate"):
            fetch.resolve_pin(self.env.lock)

    def test_redirect_outside_hosts_pending_268(self):
        self.server.routes["/hop"] = {"status": 302, "headers": {"Location": f"{self.server.alt_base}/data.bin"}}
        self.env.write([dict(ROW, path="/hop")], self.contacts("usfs", hosts=["example.invalid"]))
        code, lines, _ = self.env.run()
        self.assertEqual(code, 4)
        r = lines[0]["summary"]["pending_rows"][0]["refusal"]
        self.assertEqual(r["code"], "FFOREST-REF-268")
        self.assertIn("not in redirect_hosts", r["reason"])
        self.assertEqual([e[2] for e in self.server.log], ["/hop"])  # the Location was never requested

    def test_redirect_inside_hosts_is_followed(self):
        self.server.routes["/hop"] = {"status": 302, "headers": {"Location": f"{self.server.alt_base}/data.bin"}}
        self.env.write([dict(ROW, path="/hop")], self.contacts("usfs", hosts=["localhost"]))
        code, lines, _ = self.env.run()
        self.assertEqual(code, 0)
        self.assertEqual([e[2] for e in self.server.log][:2], ["/hop", "/data.bin"])
        _, receipt = self.env.receipt("usfs.fixture", "1")
        self.assertEqual(receipt["content_sha256"], sha(BODY))

    def _five_rows(self):
        return [dict(ROW, release=str(i)) for i in range(5)]

    def test_rate_cap_default_1(self):
        self.env.write(self._five_rows(), self.contacts("usfs", rate=1))
        # unset max_requests_per_s must behave as 1: drop the key from the identity file
        with open(self.env.identity) as f:
            text = f.read().replace("max_requests_per_s = 1\n", "")
        with open(self.env.identity, "w") as f:
            f.write(text)
        self.assertNotIn("max_requests_per_s", text)
        code, _, _ = self.env.run()
        self.assertEqual(code, 0)
        stamps = [e[0] for e in self.server.log]
        self.assertEqual(len(stamps), 10)
        for a, b in zip(stamps, stamps[1:]):
            self.assertGreaterEqual(b - a, 1.0)
        for i, s in enumerate(stamps):  # no 1 s window ever holds two requests
            self.assertEqual(sum(1 for t in stamps if s <= t < s + 1.0), 1, f"request {i}")

    def test_rate_cap_10_allows_10(self):
        self.env.write(self._five_rows(), self.contacts("usfs", rate=10))
        t0 = time.monotonic()
        code, _, _ = self.env.run()
        self.assertEqual(code, 0)
        stamps = [e[0] for e in self.server.log]
        self.assertEqual(len(stamps), 10)
        gaps = [b - a for a, b in zip(stamps, stamps[1:])]
        self.assertGreaterEqual(min(gaps), 0.1)  # the cap holds
        self.assertLess(max(gaps), 0.9)  # and it is not the 1/s regime
        self.assertLess(time.monotonic() - t0, 8)
        self.assertGreater(sum(1 for s in stamps if s < stamps[0] + 1.0), 2)  # more than 1 request in the first second

    def test_rate_limiter_unit(self):
        now = [0.0]
        slept = []
        lim = fetch.RateLimiter(clock=lambda: now[0], sleep=lambda s: slept.append(s))
        lim.wait("p", 4)
        self.assertEqual(slept, [])
        lim.done("p")
        now[0] = 0.1
        lim.wait("p", 4)
        self.assertAlmostEqual(slept[0], 0.15)
        lim.wait("other", 4)  # a different publisher is not throttled
        self.assertEqual(len(slept), 1)


if __name__ == "__main__":
    import unittest
    unittest.main()
