"""Offline controls for the WP-00 exit report and both fixture drivers."""
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest

import xtask_ci_report as report


def digest(value):
    return hashlib.sha256(value.encode()).hexdigest()


def records():
    rows = [dict(ts="2026-12-01T00:00:00Z", bead="BD-029", step=name,
                 expected="expected", observed="observed", verdict="pass",
                 exit_code=code, input_sha256=digest(name)) for name, code in report.WP00_STEPS]
    rows[0]["observed"] = "; ".join(
        f"{gate}={digest(gate)} (bead=BD-{i:03}, exit=0)"
        for i, gate in enumerate(report.GATES, 23))
    for i in (3, 9):
        rows[i]["input_sha256"] = rows[2]["input_sha256"]
    for i, message in enumerate(report.HOOK_REFUSALS, 5):
        rows[i]["observed"] = "remote: FFOREST-REF-240 " + message
    rows[11]["observed"] = "bad digest has uppercase hex"
    rows[12]["observed"] = "FFOREST-REF-240 record is bead BD-023's evidence, not this row's BD-024"
    return rows


class ExitReport(unittest.TestCase):
    def test_exact_population_and_order(self):
        rows = records()
        self.assertEqual(len(rows), 14)
        report.verify(rows, "wp00_exit")
        with self.assertRaises(ValueError):
            report.verify([dict(step=str(i), verdict="pass") for i in range(14)], "wp00_exit")
        for i in range(len(rows)):
            j = (i + 1) % len(rows)
            swaps = rows.copy()
            swaps[i], swaps[j] = swaps[j], swaps[i]
            for changed in (swaps, rows[:i]+rows[i+1:], rows[:i]+[rows[i]]+rows[i:],
                            rows[:i]+[dict(rows[i], step="other")]+rows[i+1:]):
                with self.subTest(step=i), self.assertRaises(ValueError):
                    report.verify(changed, "wp00_exit")

    def test_incomplete_or_contradictory_evidence(self):
        rows = records()
        gates = rows[0]["observed"]
        for i, key, value in (
            (0, "observed", gates.replace("BD-023", "BD-024")),
            (0, "observed", gates.replace(digest(report.GATES[0]), digest(report.GATES[1]))),
            (0, "observed", gates.replace("exit=0", "exit=8")),
            (1, "bead", "BD-021"), (2, "exit_code", False), (3, "input_sha256", "b"*64),
            (4, "ts", "2026-02-30T12:10:10Z"), (5, "exit_code", 0),
            (6, "input_sha256", rows[7]["input_sha256"]), (7, "observed", rows[5]["observed"]),
            (8, "verdict", "fail"), (9, "input_sha256", rows[8]["input_sha256"]),
            (10, "expected", " "), (11, "observed", "bad command"),
            (12, "observed", "FFOREST-REF-240"), (13, "input_sha256", "A"*64),
        ):
            with self.subTest(index=i, key=key), self.assertRaises(ValueError):
                report.verify(rows[:i]+[dict(rows[i], **{key: value})]+rows[i+1:], "wp00_exit")
        for i in (2, 3, 9):
            rows[i]["input_sha256"] = digest("")
        with self.assertRaises(ValueError):
            report.verify(rows, "wp00_exit")

    def test_remote_source_and_exact_invocation(self):
        source = b"[RCH] clean-overlay receipt: base=abc overlay-fingerprint=123 tree=def"
        argv = ["cargo", "test", "-j", "2", "-p", "xtask", "--test", "wp00_exit_e2e",
                "--config", 'target.x86_64-unknown-linux-gnu.runner="bash e2e/wp00_exit.sh --worker bundle abc tracker"',
                "--", "--ignored", "--exact", "wp00_exit_e2e", "--nocapture"]
        result = dict(api_version="1.0", location="remote", outcome="completed",
                      worker_id="fixture", remote_exit_code=0, command=shlex.join(argv),
                      admission=dict(strict_remote=True, terminal_acknowledged=True,
                                     worker_id="fixture", local_wrapper_id="test", remote_build_id="1"))
        lines = [source, json.dumps(result).encode()]
        report.check_remote(lines, "abc", "wp00_exit", "def", argv)
        for tree, cmd in (("def1", argv), ("def", argv[:8]+argv[-5:]),
                          ("def", [s.replace("bundle", "another") for s in argv])):
            with self.assertRaises(ValueError):
                report.check_remote(lines, "abc", "wp00_exit", tree, cmd)
        with self.assertRaises(ValueError):
            report.check_remote(lines, "abc")

    def test_run_history_and_streams(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            lines = [report.WP00_MARKER + json.dumps(row).encode() + b"\n" for row in records()]
            for i, (stream, suffix, rc, want) in enumerate((
                    (lines, b"", 0, 0), (lines[:13], b"", 0, 8),
                    (lines, b"", 124, 8), (lines, report.MARKER+b"{}\n", 0, 8),
                    (lines, report.WP00_MARKER+b"{", 0, 8))):
                run = root / str(i)
                run.mkdir()
                (run/"wp00_exit.stdout").write_bytes(b"running 1 test\n")
                (run/"wp00_exit.stderr").write_bytes(b"".join(stream) + suffix)
                result = subprocess.run([sys.executable, "-BI", report.__file__, str(rc), str(run), "", "wp00_exit"],
                                        capture_output=True, timeout=15)
                self.assertEqual(result.returncode, want, result.stderr)
                saved = (run/"wp00_exit.ndjson").read_bytes().splitlines()
                self.assertEqual([json.loads(line) for line in saved],
                                 [dict(r, attempts=1) for r in records()[:len(stream)]])
            self.assertEqual(len((root/"wp00_exit.ndjson").read_bytes().splitlines()), 69)
            missing = subprocess.run([sys.executable, "-BI", report.__file__, "0", str(root), "", "wp00_exit"],
                                     capture_output=True, timeout=15)
            self.assertEqual(missing.returncode, 8)
            self.assertIn(b"wp00_exit.stdout", missing.stderr)


class Driver(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.env = {k: v for k, v in os.environ.items() if not k.startswith(("GIT_", "RCH_", "E2E_"))}
        self.env.update(RCH_REQUIRE_REMOTE="1", PATH=str(self.root)+os.pathsep+self.env["PATH"],
                        GIT_AUTHOR_NAME="test", GIT_AUTHOR_EMAIL="test@example.invalid",
                        GIT_COMMITTER_NAME="test", GIT_COMMITTER_EMAIL="test@example.invalid")
        (self.root/"e2e").mkdir()
        for name in ("ci_fixture.sh", "wp00_exit.sh", "xtask_ci.sh", "xtask_ci_report.py"):
            shutil.copyfile(Path(__file__).with_name(name), self.root/"e2e"/name)
        (self.root/".beads").mkdir()
        (self.root/".beads/issues.jsonl").write_text("{}\n")
        # A one-file history in a bare object store is enough for the driver.
        self.git("init", "--bare", "-q", "-b", "main", ".git")
        tracker = self.git("hash-object", "-w", ".beads/issues.jsonl")
        beads = self.git("mktree", data=f"100644 blob {tracker}\tissues.jsonl\n")
        tree = self.git("mktree", data=f"040000 tree {beads}\t.beads\n")
        self.git("update-ref", "HEAD", self.git("commit-tree", tree, "-m", "fixture"))

    def git(self, *args, data=""):
        return subprocess.check_output(["git", *args], cwd=self.root, env=self.env,
                                       text=True, input=data, timeout=15).strip()

    def invoke(self, name, *args):
        return subprocess.run(["bash", "e2e/"+name+".sh", *args], cwd=self.root,
                              env=self.env, capture_output=True, timeout=15)

    def test_strict_remote_interruption_never_retries_or_overwrites(self):
        runner = self.root/"rch"
        runner.write_text('#!/bin/sh\necho "$@" >> attempts\necho timeout >&2\nexit 124\n')
        runner.chmod(0o755)
        for name in ("wp00_exit", "xtask_ci"):
            for args in ([], ["--rch"]):
                result = self.invoke(name, *args)
                self.assertEqual(result.returncode, 8, result.stderr)
            logs = list((self.root/"target/e2e").glob(name+".*/"+name+".stderr"))
            self.assertEqual([p.read_text() for p in logs], ["timeout\n"]*2)
        attempts = (self.root/"attempts").read_text().splitlines()
        self.assertEqual(len(attempts), 4)
        cached = self.root/".scratch"/("ci-history-"+self.git("rev-parse", "HEAD")+".bundle")
        bundles = list((self.root/".scratch").glob("*/history.bundle"))
        self.assertEqual(len(bundles), 4)
        self.assertTrue(all(b.samefile(cached) for b in bundles))
        for line in attempts:
            self.assertIn("--require-remote --base "+self.git("rev-parse", "HEAD"), line)
            self.assertIn("--clean-overlay --overlay-path", line)
            self.assertIn("cargo test -q -j 2", line)

        # A cache entry named for the right commit with different contents
        # must be rejected before a worker is requested.
        cached.write_bytes(b"not a bundle")
        self.assertNotEqual(self.invoke("wp00_exit").returncode, 0)
        self.assertEqual((self.root/"attempts").read_text().splitlines(), attempts)

    def test_worker_checks_source_and_tracker_before_starting(self):
        self.git("bundle", "create", "history.bundle", "HEAD")
        base = self.git("rev-parse", "HEAD")
        tracker = self.git("rev-parse", "HEAD:.beads/issues.jsonl")
        def run(commit=base, blob=tracker):
            return self.invoke("wp00_exit", "--worker", "history.bundle", commit, blob, "echo", "started")
        self.assertNotEqual(run().returncode, 0)  # Never stage into the caller's repository.
        (self.root/".git").rename(self.root/"fixture-objects")
        self.assertNotEqual(run(commit="0"*40).returncode, 0)
        self.assertNotEqual(run(blob="0"*40).returncode, 0)
        self.assertEqual(run().stdout, b"started\n")
        self.assertNotEqual(run().returncode, 0)  # Existing destination.


if __name__ == "__main__":
    unittest.main()
