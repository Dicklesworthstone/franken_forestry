"""Offline controls for the BD-021 console reader, separate from running CI."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import xtask_ci_report as report


def records():
    return [dict(ts="2026-12-01T00:00:00Z", bead="BD-021", step=name, input_sha256="a"*64,
                 expected="fixture", observed="fixture", verdict="pass", exit_code=code)
            for name, code in report.STEPS]


class OrderedReport(unittest.TestCase):
    def test_population_and_order(self):
        rows = records()
        self.assertEqual(len(rows), 20)
        report.verify(rows)
        for i in range(20):
            for changed in (rows[:i]+rows[i+1:], rows[:i]+[rows[i]]+rows[i:],
                            rows[:i]+[dict(rows[i], step=f"unrelated-{i}")]+rows[i+1:]):
                with self.subTest(step=i), self.assertRaises(ValueError):
                    report.verify(changed)
        with self.assertRaises(ValueError):
            report.verify(rows[:10] + rows[10:17][::-1] + rows[17:])

    def test_wrong_receipt_or_unexpected_success(self):
        for index, field, value in ((0, "exit_code", False), (3, "verdict", "fail"), (5, "bead", "BD-020"),
                                    (6, "exit_code", 0), (7, "input_sha256", "b"*64),
                                    (10, "input_sha256", ""), (16, "input_sha256", "b"*64),
                                    (18, "exit_code", 0), (19, "observed", "")):
            with self.subTest(index=index, field=field), self.assertRaises(ValueError):
                rows = records()
                rows[index][field] = value
                report.verify(rows)

    def test_duplicate_keys_and_malformed_steps(self):
        for line in (b'{"verdict":"fail","verdict":"pass"}', b'{"step":', b'[]'):
            with self.assertRaises(ValueError):
                list(report.records([report.MARKER+line]))

    def test_unconfirmed_wrong_source_or_wrong_job(self):
        source = b"[RCH] clean-overlay receipt: base=abc overlay-fingerprint=123 tree=def"
        admission = dict(strict_remote=True, terminal_acknowledged=True, worker_id="fixture",
                         local_wrapper_id="test", remote_build_id="1")
        result = dict(api_version="1.0", location="remote", outcome="completed", worker_id="fixture",
                      remote_exit_code=0, admission=admission,
                      command="cargo test -q -j 2 -p xtask --locked --test ci_e2e -- --ignored --exact xtask_ci_e2e --nocapture")
        def terminal(**changes):
            return json.dumps(dict(result, **changes)).encode()

        report.check_remote([source, terminal()], "abc")
        for lines in ([source], [terminal()], [source, terminal(), terminal()],
                      [source.replace(b"abc", b"abcd"), terminal()], [source, terminal(command="cargo test")],
                      [source, terminal(location="local")], [source, terminal(remote_exit_code=1)],
                      [source, terminal(admission=dict(admission, terminal_acknowledged=False))],
                      [source, terminal(admission=dict(admission, worker_id="other"))]):
            with self.assertRaises(ValueError):
                report.check_remote(lines, "abc")

    def test_previous_rows_cannot_fill_in_a_partial_or_failed_run(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for i, (count, rc, expected) in enumerate(((20, 0, 0), (0, 1, 8), (17, 0, 8), (20, 101, 8))):
                run = root / str(i)
                run.mkdir()
                (run/"xtask_ci.stdout").write_bytes(b"progress\n")
                (run/"xtask_ci.stderr").write_bytes(
                    b"".join(report.MARKER+json.dumps(row).encode()+b"\n" for row in records()[:count]))
                result = subprocess.run([sys.executable, "-BI", report.__file__, str(rc), str(run), ""],
                                        capture_output=True, timeout=15)
                self.assertEqual(result.returncode, expected, result.stderr)
            self.assertEqual(len((root/"xtask_ci.ndjson").read_bytes().splitlines()), 57)


if __name__ == "__main__":
    unittest.main()
