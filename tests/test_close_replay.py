"""Audit a retained timeline without importing the driver or its clock."""
import copy
import json
from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[1]
STEPS = """failed missing before recover after retry race early at late straddle predates inverted
exclusive uncertain reclose restore stale rollback wrong-binding wrong-head wrong-mirror duplicate
bad-calendar replay""".split()
STATUS = """missing missing interrupt timely interrupt timely timely timely timely late ambiguous predates
interval late ambiguous timely timely conflict rollback binding head wrong_subexit closure calendar timely""".split()


def verify(rows):
    if [r["step"] for r in rows] != STEPS:
        raise ValueError("population")
    by_name = {r["step"]: r["detail"] for r in rows}
    original = by_name["recover"]["event"]
    head = by_name["reclose"]["head"]
    if original == head:
        raise ValueError("lost history")
    for r, status in zip(rows, STATUS, strict=True):
        name, d = r["step"], r["detail"]
        measured = status in {"timely", "late", "ambiguous"}
        code = 0 if measured else 75 if status == "interrupt" else 8
        if (r["exit_code"] != code or d["status"] != status or r["verdict"] != "match" or
                r["expected"] != r["observed"] or r["observed"] != d["output"] or
                d["durable"] != (name not in {"failed", "missing", "before", "wrong-mirror"}) or
                d["processes"] != (4 if name == "race" else 1)):
            raise ValueError(name)
        if not measured:
            continue
        width = 2 if name == "uncertain" else 0
        first, last = {"early": (-1,-1), "late": (1,1), "straddle": (-1,1),
                       "uncertain": (1,1)}.get(name, (0,0))
        limit = -1 if name == "exclusive" else 0
        remaining = [limit-last, limit-first+width]
        if (d["science"] != "pass" or d["origin"] != [1767225600,1767225600+width] or
                d["due"] != [1768435200,1768435200+width] or d["remaining"] != remaining or
                d["elapsed"] != [1209600+first-width,1209600+last] or
                d["late_by"] != [max(0,-v) for v in reversed(remaining)]):
            raise ValueError(name)
        if name not in {"exclusive", "uncertain"}:
            expected_head = head if name in {"reclose", "restore", "replay"} else original
            if d["head"] != expected_head or d["event"] != original:
                raise ValueError(name)


class Replay(unittest.TestCase):
    @staticmethod
    def run_driver():
        raw = subprocess.check_output(["bash", "e2e/week1_close_witness.sh"], cwd=ROOT)
        if not raw.endswith(b"\n"):
            raise ValueError("truncated")
        rows = [json.loads(line) for line in raw.splitlines()]
        verify(rows)
        for row in rows:
            del row["ts"]
        return rows

    def test_restarts(self):
        rows = self.run_driver()
        self.assertEqual(rows, self.run_driver())
        for changed in [rows[1:], rows + rows[:1], rows[:-1], rows[::-1]]:
            with self.assertRaises(ValueError):
                verify(changed)
        for name, key, new in [
            ("restore", "head", rows[3]["detail"]["head"]), ("reclose", "event", "substitute"),
            ("restore", "due", [1768435207]*2), ("at", "status", "late"), ("race", "processes", 1),
            ("straddle", "status", "timely"), ("late", "science", "fail"), ("missing", "status", "timely"),
            ("uncertain", "elapsed", [1209601]*2), ("before", "durable", True), ("after", "durable", False),
            ("late", "late_by", [0,0]), ("early", "remaining", [0,0]), ("wrong-binding", "status", "timely"),
        ]:
            bad = copy.deepcopy(rows)
            bad[STEPS.index(name)]["detail"][key] = new
            with self.subTest(name=name, key=key), self.assertRaises(ValueError):
                verify(bad)
        print("2 x 25 steps, 11 refusals and 2 interruptions per run, 18/18 planted defects caught, 0 skipped, 0 mismatches")


if __name__ == "__main__":
    unittest.main()
