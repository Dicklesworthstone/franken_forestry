"""Challenge retained Rust decisions without importing either implementation."""
import copy
import hashlib
import json
from pathlib import Path
import re
import sqlite3
import sys
import unittest

LOG = Path(__file__).resolve().parents[1] / "docs/delivery/artifacts/54695b68b6494a63474c4905918bd33d15ba563423264511d44d2e4bd435ed17"
CONTROL = (b"2026-01|R*EN", b"2026-03|RE")
NOTICE = (b"2026-01|suspended", b"2026-03|E")
# Ordinal issue manifest independent of the joiner's token parser and calendar.
CASES = {
    "half": ("Pass", CONTROL), "repeat": ("Pass", CONTROL),
    "backfill": ("Pass", (b"2026-01|*REN", b"2026-03|ER")),
    "short-county": ("Fail", CONTROL), "short-pair": ("Fail", CONTROL),
    "high-pending": ("Pending", (b"2026-01|RRE", None)),
    "freeze": ("Fail", (b"2026-01|RRE", b"2026-03|**N")),
    "notice": ("Fail", NOTICE), "notice-pending": ("Pending", NOTICE),
    "la-short": ("Fail", CONTROL), "la-pass": ("Pass", CONTROL),
    "empty": ("Pending", (b"2026-01|", None)), "both-pending": ("Pending", (None, None)),
    "good-pending": ("Pass", (b"2026-01|RN", None)), "filtered": ("Pass", CONTROL),
}
BAD = """no-pins rotated duplicate-release changed-region county-null county-text county-unknown
wrong-state conflict sql sqlite edition release evalid cut calendar roster provisional source terms
cas vintage sqlite-bytes missing-position changed-row bad-token missing-receipt swap-in-transit
region-in-transit drop-support missing-anchor change-share""".split()


def expected(name):
    verdict, files = CASES[name]
    mapping = [[body[:7].decode(), hashlib.sha256(body).hexdigest()] for body in files if body is not None]
    # Twenty groups of ten. With nineteen groups the first ten get eleven,
    # including all ten extras in the eastern subtotal. Pair 200 is in #20.
    n, total, east = {"short-county": (19,200,160), "short-pair": (20,199,150)}.get(name,(20,200,150))
    texas = [str(i) for i in range(48001, 48001+n)]
    pool = name in ("short-county", "short-pair")
    la = {"la-short": "Failed", "la-pass": "Passed"}.get(name, "Untested")
    freeze = name in ("notice", "notice-pending", "freeze")
    scope = dict(counties=texas[:15] if name=="la-short" else ["22085"]+texas,
                 county_count=n, pair_count=total, volume_edition="NSVB-2023-09",
                 effective_release="2026-02-01", evalids=["fixture-grow"], ttpt_issues=mapping,
                 fia_geography="PooledGulfSouth" if pool else "EastTxOnly" if name=="la-short" else "EastTxWLa",
                 price_mode="FrozenReplay" if freeze else "Current", kill_fired=pool or freeze or name=="la-short")
    return dict(verdict=verdict, support=[[total,texas],[east,texas[:15]],[1,["22085"]]], scope=scope,
                synthetic=True, indeterminate=freeze, ldaf="ValidationOnly", la=la)


def check(rows):
    if [r["step"] for r in rows] != [*CASES, *BAD] or len(rows) != 47:
        raise ValueError("population")
    histories = set()
    for r in rows:
        name = r["step"]
        if r["verdict"] != "match" or r["observed"] != r["expected"] or not re.fullmatch("[a-f0-9]{64}", r["input_sha256"]):
            raise ValueError("trace")
        result = dict(r["detail"])
        if name in CASES:
            evidence = result.pop("provenance", "")
            if not re.fullmatch("[a-f0-9]{64}", evidence) or r["exit_code"] or result != expected(name) or r["observed"] != CASES[name][0]:
                raise ValueError(name)
            if name in ("half","repeat","backfill"):
                histories.add(evidence)
        elif r["exit_code"] != 8 or result != {"error": r["observed"]}:
            raise ValueError(name)
    if len(histories) != 3:
        raise ValueError("conflated provenance")


def private_run(root):
    # Inspect only our own generated scratch inputs. No rows go in a report.
    rows = [json.loads(x) for x in (root/"quarantine.ndjson").read_bytes().splitlines()]
    if len(rows) != 84 or rows != rows[::-1]:
        raise ValueError("order")
    for name, (_, packet) in zip(CASES, rows):
        with sqlite3.connect(":memory:") as db:
            db.deserialize(bytes.fromhex(packet["db"]))
            rows_by_county = db.execute("""SELECT state*1000+county, count(DISTINCT plot)
                FROM conditions WHERE kind=161 AND planted=1 AND remper>0 AND year>=2015
                AND evalid='fixture-grow' GROUP BY state,county ORDER BY 1""").fetchall()
        db.close()
        groups = ([11]*10+[10]*9 if name=="short-county" else
                  [10]*19+[9] if name=="short-pair" else [10]*20)
        if rows_by_county != [(22085,1)] + list(enumerate(groups,48001)):
            raise ValueError("county histogram")
    if (root/"records"/"existing").read_bytes()!=b"prior fixture record" or len(list((root/"records").iterdir()))!=1:
        raise ValueError("changed record store")
    print("15/15 SQLite histograms matched. One prior record preserved.")


class Replay(unittest.TestCase):
    def test_join(self):
        raw = LOG.read_bytes()
        self.assertTrue(raw.endswith(b"\n"))
        rows = [json.loads(x) for x in raw.splitlines()]
        check(rows)
        for bad in [rows[:-1], rows[1:], rows[::-1], rows + rows[:1]]:
            with self.assertRaises(ValueError):
                check(bad)
        for key, value in [("synthetic",False),("ldaf","Current"),("la","Passed"),("indeterminate",True),
                           ("provenance",rows[1]["detail"]["provenance"])]:
            changed = copy.deepcopy(rows)
            changed[0]["detail"][key] = value
            with self.assertRaises(ValueError):
                check(changed)
        for index in range(3):
            changed = copy.deepcopy(rows)
            changed[0]["detail"]["support"][index][1][0] = "48021"
            with self.assertRaises(ValueError):
                check(changed)
        for index in range(3):
            changed = copy.deepcopy(rows)
            issues = changed[0]["detail"]["scope"]["ttpt_issues"]
            if index == 2:
                issues[0][1], issues[1][1] = issues[1][1], issues[0][1]
            else:
                issues[index][1] = issues[1-index][1]
            with self.assertRaises(ValueError):
                check(changed)
        for i in range(47):
            changed = copy.deepcopy(rows)
            if i < 15:
                changed[i]["detail"]["scope"]["counties"][0]="48021"
            else:
                changed[i]["detail"] = rows[0]["detail"]
            with self.assertRaises(ValueError):
                check(changed)
        print("47 cases, 15 decisions, 32 required refusals, 62/62 seeded defects caught, 0 skipped, 0 mismatches")


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--scratch":
        private_run(Path(sys.argv[2]))
        del sys.argv[1:]
    unittest.main()
