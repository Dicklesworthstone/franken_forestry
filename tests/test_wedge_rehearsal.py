"""Independent synthetic checks for e2e/wedge_rehearsal.py."""
from contextlib import ExitStack
from itertools import product
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

E2E = Path(__file__).resolve().parents[1] / "e2e"
sys.path.insert(0, str(E2E))
import wedge_rehearsal as w


def enumerate_pairs(rows):
    # Membership oracle for internally consistent fixtures, independent of SQL.
    return {(state, current.strip(), prior.strip()) for state, current, prior, _, year,
            _, _, _, evaluation, planted, kind, period in rows
            if state in (22, 48) and evaluation == "fixture-grow" and planted == 1
            and kind == 161 and 2015 <= year <= 2025 and period > 0
            and current.strip() and prior.strip()}


def actual_pairs(rows):
    visits = w.eligible(w.snapshot(rows), "fixture-grow")
    return {(state, current, value[0]) for (state, current), value in visits.items()}


def normalized(log):
    rows = [json.loads(line) for line in log.splitlines()]
    if [r["step"] for r in rows] != list(w.STEPS):
        raise ValueError("step membership")
    for row in rows:
        if row.pop("duration_ns") < 0 or not row["fixture"] or len(row["input_sha256"]) != 64:
            raise ValueError("invalid telemetry")
    return rows


class WedgeTests(unittest.TestCase):
    def test_false_threshold_and_region(self):
        rows = list(w.conditions(20, 200))
        for index, value, reason in [
            (2, " \tplot-0\n", "self_link"),
            (5, False, "conflicting_region"),
            (11, "0", "invalid_interval"),
            (11, "unknown", "invalid_interval"),
            (11, b"5", "invalid_interval"),
        ]:
            changed = list(rows[0])
            changed[index] = value
            for ordered in ([changed, *rows[1:]], [*rows[1:], changed]):
                with self.subTest(index=index, value=value), self.assertRaisesRegex(w.Block, reason):
                    actual_pairs(ordered)
            changed[8] = "outside"
            self.assertEqual(actual_pairs(rows + [changed]), enumerate_pairs(rows))

    def test_grid(self):
        for counties, pairs in product((19, 20, 21), (199, 200, 201)):
            with self.subTest(counties=counties, pairs=pairs):
                rows = list(w.conditions(counties, pairs))
                visits = w.eligible(w.snapshot(rows), "fixture-grow")
                self.assertTrue(actual_pairs(rows) == enumerate_pairs(rows), "membership")
                self.assertEqual(w.summarize(visits), dict(tx=[counties, pairs],
                                 east_tx=[15, (pairs // counties) * 15 + min(15, pairs % counties)],
                                 west_la=[1, 1]))
                expected = "fail" if 19 == counties or 199 == pairs else "pass"
                self.assertEqual(w.decision(w.summarize(visits), [("usable", 1)] * 2, None)["result"],
                                 expected)

    def test_filter_membership_and_substitution(self):
        rows = list(w.conditions())
        expected = enumerate_pairs(rows)
        for index, wrong in [(0, 12), (1, " "), (2, ""), (4, 2014), (4, 2026), (8, "prior"),
                             (9, 0), (10, 160), (11, 0), (11, -1)]:
            extra = list(rows[0])
            extra[1] = "extra"
            extra[index] = wrong
            rows.append(tuple(extra))
        self.assertTrue(actual_pairs(rows) == expected, "filter")
        replacement = list(rows[0])
        replacement[1] = "substitute"
        changed = actual_pairs([tuple(replacement)] + rows[1:])
        self.assertEqual(len(changed), len(expected))
        self.assertFalse(changed == expected, "substitution escaped membership check")

    def test_visit_agreement(self):
        rows = list(w.conditions(19))
        clean = actual_pairs(rows)
        self.assertTrue(clean == actual_pairs(list(reversed(rows)) + rows), "order sensitivity")
        for index, value in [(2, "another"), (3, 20), (4, 2016), (5, False), (7, "LA")]:
            other = list(rows[0])
            other[index] = value
            for sequence in ([other] + rows, rows + [other]):
                with self.assertRaises(w.Block):
                    actual_pairs(sequence)
        second = list(rows[0])
        second[1] = "second"
        self.assertEqual(len(actual_pairs([*rows, rows[0], second])), len(rows) + 1)

    def test_county_identity_before_counting(self):
        rows = list(w.conditions(19, 200))
        self.assertEqual(w.summarize(w.eligible(w.snapshot(rows), "fixture-grow"))["tx"],
                         [19, 200])
        for county in (None, "001", 0, 1.5, 85, 999):
            with self.subTest(county=county):
                changed = (*rows[0][:3], county, *rows[0][4:])
                for ordered in ([changed, *rows[1:]], [*rows[1:], changed]):
                    with self.assertRaisesRegex(w.Block, "^invalid_county$"):
                        actual_pairs(ordered)
        # SQLite DISTINCT can coalesce integer 1 and real 1.0. Even an
        # otherwise identical condition must have the expected storage type.
        alias = (*rows[0][:3], 1.0, *rows[0][4:])
        for sequence in ([alias, *rows], [*rows, alias]):
            with self.assertRaisesRegex(w.Block, "^invalid_county$"):
                actual_pairs(sequence)
        outside = (*rows[0][:3], None, *rows[0][4:8], "prior", *rows[0][9:])
        self.assertEqual(actual_pairs([*rows, rows[0], outside]), enumerate_pairs(rows))

    def test_price_table(self):
        # Rows and columns are usable, high, pending and empty.
        expected = ["PPPP", "PF??", "P???", "P???"]
        for i, j in product(range(4), repeat=2):
            tokens = ("*N", "RRE", "pending", "")
            issues = [w.classify(tokens[i]), w.classify(tokens[j])]
            result = w.decision({"tx": [20, 200]}, issues, None)
            self.assertEqual(result["result"], {"P": "pass", "F": "fail", "?": "pending"}[expected[i][j]])
            self.assertEqual(result["freeze_replay"], i == j == 1)
            self.assertEqual(w.decision({"tx": [19, 200]}, issues, None)["result"], "fail")
        with self.assertRaises(w.Block):
            w.classify("0")
        self.assertEqual(w.classify("*REN"), ("usable", 4))

    def test_revision_order(self):
        _, data = w.fixture("backfill")
        args = data["expected"], data["history"][::-1]
        self.assertEqual(w.prices(*args, 0), [("usable", 2), ("high", 3)])
        self.assertEqual(w.prices(*args, 1), [("high", 2), ("high", 3)])
        for expected in ([], ["nov"], ["nov", "nov"], ["nov", " "], ["nov", "absent"]):
            with self.assertRaises(w.Block):
                w.prices(expected, args[1], 0)
        with self.assertRaisesRegex(w.Block, "ambiguous_revision"):
            w.prices(args[0], args[1] * 2, 0)
        data["history"][0]["tokens"] = "RR"
        with self.assertRaisesRegex(w.Block, "issue_digest"):
            w.prices(data["expected"], data["history"], 0)


class ProcessTests(unittest.TestCase):
    def run_case(self, root, case, *args, reason=None):
        proc = subprocess.run([sys.executable, "-BI", str(E2E / "wedge_rehearsal.py"),
                               "--case", case, *args], cwd=root, capture_output=True, timeout=20)
        self.assertTrue(not proc.stderr and b"plot-" not in proc.stdout and b"prior-" not in proc.stdout)
        self.assertEqual(proc.returncode, 8 if reason else 0)
        rows = normalized(proc.stdout)
        self.assertEqual(len({r["input_sha256"] for r in rows}), 1)
        self.assertEqual(rows[-1]["first_block"], reason)
        self.assertEqual(rows[-1]["exit_code"], proc.returncode)
        self.assertEqual(list(Path(root).iterdir()), [])
        if reason:
            at = next(i for i, r in enumerate(rows) if r["verdict"] == "blocked")
            self.assertTrue(all(r["first_block"] == reason and r["verdict"] == "skipped"
                                for r in rows[at+1:]))
        else:
            self.assertEqual([r["verdict"] for r in rows],
                             ["checked"] * 4 + ["disabled"] * 2 + ["checked"])
            self.assertEqual([r["observed"] for r in rows[4:6]], [{"writes": 0}] * 2)
            self.assertEqual(len(rows[6]["observed"]["diagnostic_sha256"]), 64)
        return rows

    def test_process_cases(self):
        blocks = {"high-pending": "insufficient_ttpt", "both-pending": "insufficient_ttpt",
                  "missing-county": "invalid_county", "county-alias": "invalid_county",
                  "unlisted-county": "invalid_county",
                  "conflict": "conflicting_visit", "wrong-state": "inconsistent_state",
                  "wrong-edition": "receipt_edition", "stale-evalid": "receipt_evalid",
                  "missing-receipt": "missing_bd179_receipt", "bad-digest": "receipt_snapshot",
                  "changed-vintage": "receipt_vintage"}
        fail = {"both-high", "suspended", "short-county", "short-pair", "la-short"}
        good = {"half", "pending", "duplicate", "backfill"}
        self.assertEqual(set(w.CASES), blocks.keys() | fail | good)
        with TemporaryDirectory() as root:
            for case in w.CASES:
                with self.subTest(case=case):
                    rows = self.run_case(root, case, reason=blocks.get(case))
                    result = rows[3]["observed"]
                    if case in blocks:
                        self.assertFalse(result.get("geography_fallback"))
                        continue
                    self.assertEqual(result["result"], "fail" if case in fail else "pass")
                    self.assertEqual(result["la"], "short" if case == "la-short" else "untested")
                    self.assertEqual(result["freeze_replay"], case in {"both-high", "suspended"})
                    self.assertEqual(result["geography_fallback"],
                                     "pool" if case.startswith("short-") else
                                     "east_tx" if case == "la-short" else None)

    def test_county_block_replay(self):
        inputs = set()
        for case in ("missing-county", "county-alias", "unlisted-county"):
            with self.subTest(case=case), TemporaryDirectory() as first, TemporaryDirectory() as second:
                rows = self.run_case(first, case, reason="invalid_county")
                self.assertEqual(rows, self.run_case(second, case, reason="invalid_county"))
                self.assertEqual([r["verdict"] for r in rows], ["checked", "blocked"] + ["skipped"] * 5)
                self.assertEqual(rows[1]["step"], "run_pinned_sqlite3_query")
                self.assertTrue(all(r["exit_code"] == 8 and r["observed"] == {} for r in rows[1:]))
                inputs.add(rows[0]["input_sha256"])
        self.assertEqual(len(inputs), 3)

    def test_clock_and_wrong_oracle(self):
        with TemporaryDirectory() as root:
            due = self.run_case(root, "half", "--elapsed-seconds", "1209600")
            self.assertEqual(due[0]["remaining_s"], 0)
            for _ in range(2):
                late = self.run_case(root, "half", "--elapsed-seconds", "1209601",
                                     reason="past_fixture_deadline")
                self.assertEqual(late[0]["remaining_s"], -1)
            self.run_case(root, "half", "--expect", "fail", reason="oracle_mismatch")

    def test_replay_after_interrupted_log(self):
        with ExitStack() as stack:
            first, second = (stack.enter_context(TemporaryDirectory()) for _ in range(2))
            rows = self.run_case(first, "half")
            # Cut the actual NDJSON stream during a record, leaving the partial
            # file outside both runner roots. There is no mutable gate to resume.
            logs = Path(stack.enter_context(TemporaryDirectory()))
            run = subprocess.run([sys.executable, "-BI", str(E2E / "wedge_rehearsal.py")],
                                 capture_output=True, check=True, timeout=20, cwd=first)
            lines = run.stdout.splitlines()
            with (logs / "partial").open("wb") as stream:
                for line in lines[:3]:
                    stream.write(line + b"\n")
                stream.write(lines[3][:10])
            partial = (logs / "partial").read_bytes()
            with self.assertRaises(ValueError):
                normalized(partial)
            self.assertEqual(rows, normalized(run.stdout))
            for invalid in (lines[:3], lines + lines[-1:]):
                with self.assertRaises(ValueError):
                    normalized(b"\n".join(invalid))
            self.assertEqual(rows, self.run_case(first, "half"))
            self.assertEqual(rows, self.run_case(second, "half"))


if __name__ == "__main__":
    unittest.main(verbosity=2)
