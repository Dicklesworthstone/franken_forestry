"""Offline checks for Sim dispatch. Run python3 -BI -m unittest discover -s tests."""
import os
import subprocess
import sys
import tempfile
import unittest
from itertools import product
from pathlib import Path

E2E = Path(__file__).resolve().parents[1] / "e2e"
sys.path.insert(0, str(E2E))
import early_collection
import fa_scratch
import next_cut


def schedule(dates, opening, deadline, limit=1200000):
    """Two buyers. Either surviving mill must be able to take all 3,200 tonnes."""
    buyers = [{"debtor": b, "mills": [m], "limit_cents": limit, "prior_cents": 0, "new_cents": 480000,
               "held_cents": 0, "room_cents": limit - 480000, "collections": []} for b, m in zip("PQ", "AB")]
    items = [{"debtor": b, "mill": m, "invoice": m, "open_cents": 480000, "scheduled_day": day}
             for b, m, day in zip("PQ", "AB", dates)]
    prior = {"buyers": buyers, "calendar": [], "timber_items": items, "cash_troughs": [],
             "funding": {"harvest": {"outlays_cents": 770000, "required_cents": 770100}}}
    funds = {"opening_cents": opening, "floor_cents": 100}
    cash = opening
    for day in sorted({0, 365, 730, *dates} - {None}):
        cash -= {0: 700000, 365: 35000, 730: 35000}.get(day, 0)
        prior["cash_troughs"].append((day, cash))
        for buyer, due in zip(buyers, dates):
            if due == day:
                cash += 480000
                buyer["collections"].append({"day": day, "prior_cents": 0, "new_cents": 0,
                                             "held_cents": 0, "room_cents": limit})
                prior["calendar"].append({"day": day, "received_cents": 480000})

    snapshots = []
    for when, balances in next_cut.openings(buyers, deadline):
        owner = next_cut.owner_at(prior, funds, when)
        available = early_collection.open_items(prior, when)
        needs = []
        for survivor in "PQ":
            credit = {b["debtor"]: max(0, 960000 - b["room_cents"]) if b["debtor"] == survivor else 0
                      for b in balances}
            needs.append({"credit_by_buyer_cents": credit,
                          "cash_cents": max(0, 700100 - owner["second_opening_cents"])})
        offer = early_collection.cover_plans(available, needs)
        if owner["required_through_cents"] > opening:
            offer["payment_cents"] = None
        offer.update(lower_bound_cents=offer["payment_cents"], minimum_proven=True, saving_cents=0)
        snapshots.append({"when": when, "cases": [], "contingency": offer})
    return next_cut.by_day(prior, funds, snapshots, deadline)


def daily(dates, opening, deadline):
    """Issue is slot zero. Later slots follow that day's scheduled receipts."""
    payments = []
    left, cash, missed = 2, opening - 700000, None
    for day in range(deadline + 1):
        if day in (365, 730):
            cash -= 35000
        if cash < 100 and missed is None:
            missed = day
        left -= dates.count(day)
        cash += 480000 * dates.count(day)
        # Reserve all future bills. Each still-open buyer needs $2,400 more
        # room. Those same receipts also count toward the next cut's cash.
        reserve = 35000 * ((day < 365) + (day < 730))
        need = max(240000 * left, 700100 + reserve - cash)
        payments.append(need if missed is None and need <= 480000 * left else None)
    return payments, missed


def slot(point):
    if point == {"day": 1, "phase": "after_invoices"}:
        return 0
    if point["phase"] != "after_collections" or point["day"] < 1:
        raise AssertionError(f"unexpected dispatch phase {point}")
    return point["day"]


class NextCutTests(unittest.TestCase):
    def test_deadline_errors_before_build(self):
        with tempfile.TemporaryDirectory() as directory:
            for count in (1, 2, 3):
                bids = [f"{m}:320:10:3200:61" for m in "ABC"[:count]]
                start = ["--least-payment", "-", "contingency", "prior.json", "nominal"]
                end = ["--mills", "43", "10", "1000", "2", *bids]
                for day in (1, 60, 730):
                    parsed = fa_scratch.early_command([*start, "--by-day", str(day), *end])
                    self.assertEqual(parsed[-1][-1], day)
                for day in (None, "", "0", "731", "１"):
                    with self.subTest(mills=count, day=day):
                        flag = [] if day is None else ["--by-day", day]
                        # Only the absolute Python executable is available. A call
                        # to Git or Cargo before validation fails this test.
                        result = subprocess.run(
                            [sys.executable, "-BI", E2E / "fa_scratch.py", *start, *flag, *end],
                            cwd=directory, env={**os.environ, "PATH": directory}, timeout=10,
                            capture_output=True, text=True, check=False)
                        reason = "least payment requires --by-day" if day is None else "invalid dispatch day"
                        self.assertEqual(result.stderr.strip(), f"scratch comparison failed: {reason}")
                        self.assertEqual((result.returncode, result.stdout), (1, ""))
                        self.assertEqual(list(Path(directory).iterdir()), [])

    def test_ready_at_issue_wins_a_tie_with_same_day_and_later_receipts(self):
        joint = schedule((1, 60), 1470100, 61, limit=1440000)["contingency"]
        self.assertEqual([w["payment_cents"] for w in joint["windows"]], [0, 0, 0])
        self.assertEqual(joint["status"], "ready")
        self.assertEqual(joint["least_payment"]["from"], {"day": 1, "phase": "after_invoices"})

    def test_windows_match_each_day(self):
        phases = 0
        for a, b, opening, deadline in product(
                (1, 61, 365, 730), (1, 60, 364, 365, 729, 730, None),
                (700099, 700100, 735099, 735100, 770100, 870100, 1470100),
                (1, 2, 59, 60, 61, 62, 364, 365, 366, 729, 730)):
            with self.subTest(a=a, b=b, opening=opening, deadline=deadline):
                expected, missed = daily((a, b), opening, deadline)
                report = schedule((a, b), opening, deadline)
                self.assertEqual(report["first_missed_bill_day"], missed)
                joint = report["contingency"]
                actual = [None] * (deadline + 1)
                for window in joint["windows"]:
                    first, last = slot(window["from"]), slot(window["through"])
                    self.assertTrue(0 <= first <= last <= deadline)
                    length = last - first + 1
                    self.assertEqual(actual[first:last + 1], [None] * length)
                    actual[first:last + 1] = [window["payment_cents"]] * length
                self.assertEqual(actual, expected)
                self.assertEqual(joint["at_issue_cents"], expected[0])
                cost = min((p for p in expected if p is not None), default=None)
                saving = expected[0] - cost if expected[0] is not None else None
                self.assertEqual(joint["early_payment_reduction_cents"], saving)
                best = joint["least_payment"]
                if cost is None:
                    self.assertIsNone(best)
                    self.assertEqual(joint["status"], "unavailable")
                else:
                    self.assertTrue(joint["minimum_proven"])
                    self.assertEqual((joint["lower_bound_cents"], best["payment_cents"]), (cost, cost))
                    self.assertEqual(slot(best["from"]), expected.index(cost))
                    status = "conditional" if cost else "wait" if expected.index(cost) else "ready"
                    self.assertEqual(joint["status"], status)
                phases += len(actual)
        self.assertEqual(phases, 550760)

    def test_bounded_payments_and_loads(self):
        next_cut.check_payments()
        next_cut.check_mixes()
        next_cut.check_survivors()
        next_cut.check_joint_budget()
