"""Endpoint and authority checks, independent of the live Week-1 stores."""
import json
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools/week1"))
sys.path.insert(0, str(ROOT / "e2e"))
import close_witness as clock
from fixture_steps import check, step


class ClosedBounds(unittest.TestCase):
    def test_all_integer_completions(self):
        for width in range(4):
            for first in range(1209599, 1209605):
                for last in range(first, 1209606):
                    for due in ("inclusive", "exclusive"):
                        witness = dict(origin=[0, width], calendar=dict(due=due))
                        possibilities = {time - start <= (1209600 if due == "inclusive" else 1209599)
                                         for start in range(width + 1) for time in range(first, last + 1)}
                        expected = {frozenset([True]): "timely", frozenset([False]): "late"}.get(
                            frozenset(possibilities), "ambiguous")
                        answer = clock.assess(witness, [first, last])
                        self.assertEqual(answer["status"], expected)
                        self.assertEqual(answer["elapsed"], [first-width, last])

    def test_preclose_is_never_timely(self):
        witness = dict(origin=[10, 13], calendar=dict(due="inclusive"))
        self.assertEqual(clock.assess(witness, [12, 14])["status"], "ambiguous")
        for finish in ([5, 9], [11, 10], [False, 23], [10, 11.0], None):
            with self.assertRaises(clock.Unresolved):
                clock.assess(witness, finish)

    def test_rejects_bad_log(self):
        rows = [step("fixture", name, "a"*64, 1, 1, 0) for name in ("first", "second")]
        raw = b"".join(json.dumps(r).encode() + b"\n" for r in rows)
        self.assertEqual(len(check(raw, rows)), 2)
        for bad in (raw.splitlines(keepends=True)[0], raw + raw, raw[:-2], raw[:-1],
                    b"".join(reversed(raw.splitlines(keepends=True)))):
            with self.assertRaises(ValueError):
                check(bad, rows)


if __name__ == "__main__":
    unittest.main()
