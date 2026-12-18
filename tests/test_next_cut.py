"""Offline checks for Sim dispatch. Run python3 -BI -m unittest discover -s tests."""
import base64
import errno
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
import zipfile
from copy import deepcopy
from itertools import product
from pathlib import Path

E2E = Path(__file__).resolve().parents[1] / "e2e"
sys.path.insert(0, str(E2E))
import check_verified_cut
import early_collection
import fa_scratch
import next_cut
import verified_cut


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
    def test_first_assignment_is_independent_of_next_cut_closure_and_payment_day(self):
        bids = [*check_verified_cut.TWO, "--debtors", "P:1200000:0:0:0:0:0:A", "Q:1200000:0:0:0:0:0:B"]
        for policy, closed in product(("nominal", "receipt_pv"), (None, "A", "B")):
            selector = policy if closed is None else f"{policy}:{closed}"
            self.assertEqual(next_cut.assignment(selector), (policy, closed))
            choice, command = fa_scratch.mill_command([selector, *bids])
            self.assertEqual(choice, selector)
            expected = bids.copy()
            if policy == "receipt_pv":
                expected.insert(expected.index("--debtors"), "--receipt-pv")
            self.assertEqual(command, expected)
            request = ["prior.json", selector, "--by-day", "60", *check_verified_cut.TWO]
            for next_closed in ("A", "B", "-"):
                args = ["--least-payment", next_closed, "minimum_harvest", *request]
                when, mill, target, parsed = fa_scratch.early_command(args)
                self.assertIsNone(when)
                self.assertEqual((mill, target), (None if next_closed == "-" else next_closed, "minimum_harvest"))
                self.assertEqual(parsed, (Path("prior.json"), selector, check_verified_cut.TWO, 60))

    def test_delivery_and_audited_sale_choose_the_same_prior_case_by_identity(self):
        rows = [dict(choice=policy, closed=closed) for policy, closed in
                product(("nominal", "receipt_pv"), ("B", None, "A"))]
        doc = {"cases": rows[:3], "receipt_pv": {"cases": rows[3:]}}
        for row in rows:
            selector = row["choice"] + (":" + row["closed"] if row["closed"] else "")
            self.assertIs(next_cut.select_sale(reversed(rows), selector), row)
            self.assertIs(next_cut.delivery_case(doc, selector), row)
        for bad in ([], rows[:3], rows + [rows[-1]]):
            with self.assertRaisesRegex(ValueError, "missing or repeated"):
                next_cut.select_sale(bad, "receipt_pv:A")
        for bad in ({}, {"receipt_pv": {"cases": [rows[5], rows[5]]}}):
            with self.assertRaisesRegex(ValueError, "missing or repeated"):
                next_cut.delivery_case(bad, "receipt_pv:A")

    def test_invalid_prior_closures_refuse_without_git_or_cargo(self):
        for value in ("nominal:", "nominal:-", "receipt_pv:A:B", "nominal:Ä", "nominal:landing",
                      "nominal:" + "A" * 33, "nominal: A", "nominal:AA", "receipt_pv:a"):
            with self.subTest(selector=value):
                bids = check_verified_cut.TWO
                with self.assertRaises(ValueError):
                    next_cut.parse(["prior.json", value, *bids, "--roads", "AA:1:2"])
                with self.assertRaises(ValueError):
                    fa_scratch.mill_command([value, *bids, "--debtors", "AA:1:0:0:0:0:0:A+B"])
        with tempfile.TemporaryDirectory() as folder:
            for script, prefix in [("mill_cash_fa.py", ["--next-cut", "prior.json"]),
                                   ("fa_scratch.py", []),
                                   ("fa_scratch.py", ["--early-payment", "1", "after_invoices", "-",
                                                      "contingency", "prior.json"])]:
                result = subprocess.run([sys.executable, "-BI", E2E / script, *prefix, "nominal:X",
                                         *check_verified_cut.TWO], cwd=folder, env={"PATH": ""},
                                        text=True, capture_output=True, timeout=10)
                self.assertEqual((result.returncode, result.stdout), (1, ""))
                self.assertIn("first-sale mill missing from bid roster", result.stderr)
                self.assertNotIn("Traceback", result.stderr)
                self.assertEqual(list(Path(folder).iterdir()), [])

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


def shared_buyer(dates, advances, at_issue=True):
    """Two invoices on one limit. Older work and a hold free five cents on day 2."""
    items = [{"invoice": m, "mill": m, "debtor": "P", "open_cents": 3, "scheduled_day": day}
             for m, day in zip("AB", dates, strict=True)]
    buyer = {"debtor": "P", "mills": ["A", "B"], "limit_cents": 15, "room_cents": 4,
             "prior_cents": 2, "held_cents": 3, "new_cents": 6, "collections": []}
    for day in sorted({2, *dates} - {None}):
        paid = 3 * sum(1 for d in dates if d is not None and d <= day)
        buyer["collections"].append({"day": day, "prior_paid_cents": 2 if day == 2 else 0,
                                     "released_cents": 3 if day == 2 else 0, "new_cents": 6 - paid,
                                     "new_paid_cents": 3 * dates.count(day),
                                     "room_cents": 4 + paid + (5 if day >= 2 else 0)})
    prior = {"invoiced_cents": 6, "timber_items": items, "buyers": [buyer]}
    payments = [dict(i, payment_cents=p, remaining_cents=3-p)
                for i, p in zip(items, advances, strict=True) if p]
    collected = 0 if at_issue else 3 * dates.count(1)
    offer = {"payments": payments, "payment_cents": sum(advances),
             "replay": {"room_by_buyer_cents": {"P": 4 + collected + sum(advances)}}}
    when = {"day": 1, "phase": "after_invoices" if at_issue else "after_collections"}
    return prior, {"when": when, "collected_cents": collected, "offer": offer}


class VerifiedCutTests(unittest.TestCase):
    def test_build_disposal_retries_only_stale_entries_and_propagates_failures(self):
        calls = []

        def dispose(failure, recovery=None):
            calls.append(failure)
            if len(calls) != recovery:
                raise OSError(failure, "interrupted disposal")

        fa_scratch.finish_build(lambda: dispose(errno.ESTALE, 2))
        self.assertEqual(calls, [errno.ESTALE] * 2)
        for error, attempts in ((errno.ESTALE, 4), (errno.EACCES, 1), (errno.EIO, 1)):
            calls.clear()
            with self.assertRaises(OSError) as refused:
                fa_scratch.finish_build(lambda: dispose(error))
            self.assertEqual((refused.exception.errno, calls), (error, [error] * attempts))
        with self.assertRaisesRegex(ValueError, "replay failed"):
            with fa_scratch.build_space("verified-tests-") as root:
                (root / "accounting").mkdir()
                (root / "accounting" / "source").write_bytes(b"temporary")
                raise ValueError("replay failed")
        self.assertFalse(root.exists())

    def test_invalid_saved_sales_leave_no_proof_or_build(self):
        # Deliberately incomplete documents only exercise the read-before-build check.
        # The native runner supplies an actual sale for posting and verification.
        header = {"terms": "a" * 64, "inputs": {"cut_tonnes": 3200, "bids": [{"mill": "A"}]}}
        suffix = ["--from-sale", "prior.json", "nominal:A"]
        cases = [
            (suffix[:1], "", "expected --from-sale"),
            ([*suffix, "--mills"], "", "expected --from-sale"),
            (["--from-sale", "prior.json", "nominal:landing"], "", "invalid first-sale mill"),
            (["--settle-through", "1", *suffix], "", "settlement requires a payment selection"),
            (suffix, "[]", "expected a saved mill sale"),
            (suffix, '{"terms":"bad","inputs":{}}', "invalid digest"),
            (suffix, '{"inputs":{},"inputs":{}}', "duplicate JSON field"),
            (suffix, '{"inputs":{"a":NaN}}', "non-finite sale value"),
            (suffix, json.dumps(dict(header, cases=None)), "invalid prior delivery cases"),
            (suffix, json.dumps(dict(header, cases=[{}])), "invalid prior delivery cases"),
            (suffix, json.dumps(dict(header, cases=[{"closed": None}])), "missing or repeated prior delivery case"),
            (suffix, json.dumps(dict(header, cases=[{"closed": "A"}] * 2)), "missing or repeated prior delivery case"),
            (suffix, json.dumps(dict(header, cases=[{"closed": "A"}])), "missing prior deliveries"),
            (["--from-sale", "prior.json", "receipt_pv:A"], json.dumps(header), "missing or repeated prior delivery case"),
        ]
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "prior.json"
            for args, data, reason in cases:
                with self.subTest(reason=reason, args=args):
                    path.write_text(data)
                    result = subprocess.run([sys.executable, "-BI", E2E / "fa_scratch.py", "--proof-out", "proof", *args],
                                            cwd=folder, env={"PATH": ""}, text=True, capture_output=True, timeout=10)
                    self.assertEqual((result.returncode, result.stdout), (1, ""))
                    self.assertIn(reason, result.stderr)
                    self.assertNotIn("Traceback", result.stderr)
                    self.assertEqual(list(Path(folder).iterdir()), [path])
                    self.assertEqual(path.read_text(), data)

    @staticmethod
    def saved(name):
        saved = check_verified_cut.archives()[name]
        with zipfile.ZipFile(io.BytesIO(base64.b64decode(saved["archive_base64"]))) as archive:
            return json.loads(archive.read("trusted.json"))["example"]

    def test_each_saved_invoice_at_each_cut(self):
        # These are allocations in the trusted comparison. The RCH run also
        # checks the original sale and signed aggregate balances with FA.
        paid = [480000, 240000]
        advance = [163800, 163800, 0, 76200]
        for name, stages in [
                ("deadline", {"closing": paid}), ("interior", {"closing": advance}),
                ("staggered", {"conditional": paid, "closing": [480000, 480000]}),
                ("joint", {"conditional": advance, "closing": [300000, 180000, 120000, 360000]})]:
            example = self.saved(name)
            prior = example["checked_sale"]
            keys = [row["invoice"] for row in prior["timber_items"]]
            stages["invoiced"] = [0] * len(keys)
            for stage, amounts in stages.items():
                with self.subTest(name=name, stage=stage):
                    at = example["report"][stage]["known_at"]
                    _, applied, _ = verified_cut.applications(example, prior, stage, at)
                    self.assertEqual(applied, {k: v for k, v in zip(keys, amounts, strict=True) if v})

    def test_archived_handoffs_require_an_exact_inventory_even_on_shared_storage(self):
        with check_verified_cut.handoff_dir() as folder:
            root = Path(folder)
            check_verified_cut.restore_handoffs(root)
            for name, count in (("deadline", 4), ("staggered", 6), ("joint", 6)):
                proof = root / name / "proof"
                self.assertEqual(len(list(proof.iterdir())), count)
                (proof / "._closing.receipt").write_bytes(b"metadata")
                trusted = (proof.parent / "trusted.json").read_bytes()
                with self.assertRaisesRegex(ValueError, "incomplete or extra proof files"):
                    fa_scratch.inspect_comparison(trusted, proof)

    def test_unusable_handoff_refuses_before_git_or_cargo(self):
        for name, problem, reason in [
                ("deadline", "absent-stage", "no such certified stage"),
                ("staggered", "missing", "incomplete or extra proof files"),
                ("joint", "changed", "changed closing.receipt"),
                ("joint", "prior", "wrong prior sale or assignment"),
                ("staggered", "closure", "wrong prior sale or assignment"),
                ("staggered", "relabelled", "wrong prior sale or assignment"),
                ("staggered", "statement", "wrong prior sale or assignment"),
                ("staggered", "choice", "wrong prior sale or assignment")]:
            with self.subTest(problem=problem), tempfile.TemporaryDirectory() as folder:
                root = Path(folder)
                saved = check_verified_cut.archives()[name]
                with zipfile.ZipFile(io.BytesIO(base64.b64decode(saved["archive_base64"]))) as archive:
                    for entry in archive.namelist():
                        if problem == "missing" and entry == "proof/closing.receipt":
                            continue
                        target = root / entry
                        target.parent.mkdir(exist_ok=True)
                        data = archive.read(entry)
                        if problem == "changed" and entry == "proof/closing.receipt":
                            data += b"x"
                        target.write_bytes(data)
                if problem == "prior":
                    (root / "prior.json").write_bytes(b"{}")
                choice = "receipt_pv" if problem == "choice" else "nominal"
                if problem in ("closure", "relabelled"):
                    choice = "nominal:A"
                if problem in ("relabelled", "statement"):
                    trusted = root / "trusted.json"
                    doc = json.loads(trusted.read_bytes())
                    if problem == "relabelled":
                        doc["example"]["choice"] = choice
                    else:
                        doc["example"]["checked_sale"]["closed"] = "A"
                    trusted.write_text(json.dumps(doc))
                cmd = [sys.executable, "-BI", E2E / "fa_scratch.py", "--reprice-proof", "trusted.json",
                       "proof", "conditional", "prior.json", choice, *check_verified_cut.TWO]
                result = subprocess.run(cmd, cwd=root, env={"PATH": ""}, text=True, capture_output=True, timeout=10)
                self.assertEqual((result.returncode, result.stdout), (1, ""))
                self.assertIn(reason, result.stderr)

    def test_swapped_postings_preserve_totals_but_change_the_invoice(self):
        for field in ("sale", "receipt", "settlement"):
            with self.subTest(field=field):
                example = self.saved("joint")
                p, q = example["deliveries"][:2]
                self.assertEqual(p["applied_cents"], q["applied_cents"])
                p[field], q[field] = q[field], p[field]
                with self.assertRaisesRegex(ValueError, "posting order"):
                    verified_cut.applications(example, example["checked_sale"], "conditional",
                                              example["report"]["conditional"]["known_at"])

    def test_scheduled_and_early_receipts_cannot_cross_the_advance_cutoff(self):
        # A pays on day 30 at sequence 15. Q advances part of B at 18.
        # Moving A to 16 preserves the amounts and even the order of entries.
        for before, posted in [(15, 16), (14, 15), (0, 15), (18, 15), (15.0, 15)]:
            with self.subTest(before=before, posted=posted):
                example = self.saved("staggered")
                example["early_payment"]["before_at"] = before
                example["deliveries"][0]["receipt"]["recorded_at"] = posted
                with self.assertRaises(ValueError):
                    verified_cut.applications(example, example["checked_sale"], "invoiced", 11)

    def test_every_posting_needs_a_complete_distinct_journal_reference(self):
        for field, value in [("entry", ""), ("entry", "X" * 32), ("certificate", "abc"),
                             ("certificate", self.saved("joint")["deliveries"][1]["sale"]["certificate"])]:
            with self.subTest(field=field, value=value):
                example = self.saved("joint")
                example["deliveries"][0]["settlement"][field] = value
                with self.assertRaises(ValueError):
                    verified_cut.applications(example, example["checked_sale"], "conditional", 27)

    def test_remaining_application_requires_integer_cents_even_at_an_earlier_balance(self):
        for stage in ("invoiced", "conditional", "closing"):
            for value in (240000.0, 239999, True, None, "240000"):
                with self.subTest(stage=stage, value=value):
                    example = self.saved("staggered")
                    link = example["deliveries"][1]
                    self.assertEqual(link["settled_cents"], 240000)
                    link["settled_cents"] = value
                    with self.assertRaisesRegex(ValueError, "remaining application"):
                        verified_cut.applications(example, example["checked_sale"], stage,
                                                  example["report"][stage]["known_at"])

    def test_replay_rejects_a_missing_or_unrelated_example_before_building(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for path in [root / "episode_value", Path(sys.executable), root]:
                with self.subTest(path=path):
                    result = subprocess.run([sys.executable, "-BI", E2E / "check_verified_cut.py",
                                             "--cargo-episode", path], env={"PATH": ""}, cwd=root,
                                            capture_output=True, text=True, timeout=10)
                    self.assertEqual((result.returncode, result.stdout), (2, ""))
                    self.assertIn("expected the episode_value example", result.stderr)
                    self.assertEqual(list(root.iterdir()), [])

    def test_same_mill_cannot_move_tonnes_between_invoices(self):
        example = self.saved("joint")
        sales = [dict(invoice=r["invoice"], mill=r["mill"], tonnes=n, invoiced_cents=n * 300)
                 for r, n in zip(example["deliveries"], [1000, 600, 400, 1200], strict=True)]
        case = dict(shipped_tonnes=3200, stranded_tonnes=0, comparison=dict(sales=sales))
        verified_cut.check_deliveries(example, case)
        for left, right in [(599, 401), (0, 1000), (600.0, 400)]:
            with self.subTest(left=left, right=right):
                first, second = example["deliveries"][1:3]
                first["tonnes"], second["tonnes"] = left, right
                with self.assertRaisesRegex(ValueError, "tonnes"):
                    verified_cut.check_deliveries(example, case)

    def test_regular_sale_uses_receipt_day_then_delivery_order(self):
        items = [{"invoice": key, "scheduled_day": day}
                 for key, day in zip("ABCD", [30, None, 1, 1], strict=True)]
        self.assertEqual(verified_cut.posting_order({}, {"timber_items": items}, None), list("ABCDCDA"))

    def test_advance_preserves_a_missed_bill_and_only_helps_until_due(self):
        funds = {"opening_cents": 100, "floor_cents": 10}
        prior = {"funding": {"harvest": {"outlays_cents": 120, "required_cents": 155}},
                 "calendar": [{"day": 6, "received_cents": 60}],
                 "cash_troughs": [(0, 20), (2, 9), (3, -5), (6, -10), (7, 50)]}
        advance = {"when": {"day": 2}, "offer": {"payments": [{"payment_cents": 20, "scheduled_day": 6}]}}
        for d, cash in [(2, 20), (3, 20), (6, 60), (7, 60)]:
            when = {"day": d, "phase": "after_collections"}
            result = verified_cut.owner_balance(prior, funds, when, cash, advance)
            self.assertEqual(result["first_required_cents"], 101)
            self.assertEqual(result["required_through_cents"], 101)
            self.assertEqual(result["second_opening_cents"], cash - 20)
        prior["cash_troughs"][-1] = (7, 8)
        self.assertEqual(verified_cut.owner_balance(prior, funds, when, cash, advance)["first_required_cents"], 102)

    def test_bad_repricing_requests_fail_without_a_build(self):
        start = ["--reprice-proof", "trusted.json", "proof"]
        bids = ["--mills", "43", "10", "1000", "2", "A:320:10:3200:61"]
        for args, reason in [
                (["forecast", "prior.json", "nominal"], "expected TRUSTED.json"),
                (["invoiced", "prior.json", "nominal", "--by-day", "30"], "without --by-day"),
                (["closing", "prior.json", "nominal", *bids, "--funds", "1", "1"], "supply only bids")]:
            with tempfile.TemporaryDirectory() as folder:
                p = subprocess.run([sys.executable, "-BI", E2E / "fa_scratch.py", *start, *args, *bids],
                                   cwd=folder, env={"PATH": ""}, timeout=10,
                                   text=True, capture_output=True, check=False)
                self.assertEqual((p.returncode, p.stdout), (1, ""))
                self.assertIn(reason, p.stderr)
                self.assertEqual(list(Path(folder).iterdir()), [])


class SettlementTests(unittest.TestCase):
    def test_each_unpaid_cent_settles_at_most_once(self):
        checked = 0
        for a, b, x, y, issue, end in product((1, 2, 3, None), (1, 2, 3, None), range(4), range(4),
                                             (True, False), (1, 2, 3, 730)):
            if not x + y or (not issue and ((a == 1 and x) or (b == 1 and y))):
                continue
            prior, early = shared_buyer((a, b), (x, y), issue)
            before = deepcopy((prior, early))
            result = early_collection.remaining_schedule(prior, early, end)
            self.assertEqual((prior, early), before)
            outstanding = {}
            expected = {}
            days = ahead = 0
            for m, due, prepaid in [("A", a, x), ("B", b, y)]:
                days += prepaid * (min(end, due or end) - 1)
                if due is None or due > end:
                    ahead += prepaid
                    if prepaid < 3:
                        outstanding[m] = 3 - prepaid
                elif (issue or due > 1) and prepaid < 3:
                    expected[due, m] = 3 - prepaid
            actual = {(r["day"], m): cents for r in result["events"] for m, cents in r["by_invoice_cents"].items()}
            self.assertEqual(actual, expected)
            self.assertEqual(result["open_by_invoice_cents"], outstanding)
            self.assertEqual(result["open_cents"] + early["collected_cents"] + x + y
                             + sum(r["received_cents"] for r in result["events"]), 6)
            self.assertEqual(result["room_by_buyer_cents"], {"P": (10 if end < 2 else 15) - sum(outstanding.values())})
            self.assertEqual((result["cash_ahead_cents"], result["cash_ahead_cent_days"]), (ahead, days))
            checked += 1
        self.assertEqual(checked, 1572)

    def test_refuse_changed_payment_and_missing_event(self):
        for field, value in [("debtor", "Q"), ("invoice", "B"), ("mill", "B"), ("payment_cents", True),
                             ("scheduled_day", 2), ("remaining_cents", 3)]:
            prior, early = shared_buyer((3, None), (1, 0))
            early["offer"]["payments"][0][field] = value
            with self.assertRaisesRegex(ValueError, "invalid conditional invoice"):
                early_collection.remaining_schedule(prior, early, 3)
        prior, early = shared_buyer((3, None), (1, 0))
        early["offer"]["payments"] *= 2
        with self.assertRaisesRegex(ValueError, "invalid conditional invoice"):
            early_collection.remaining_schedule(prior, early, 3)
        prior, early = shared_buyer((3, None), (1, 0))
        prior["buyers"][0]["collections"].pop()
        with self.assertRaisesRegex(ValueError, "missing scheduled collection"):
            early_collection.remaining_schedule(prior, early, 3)

    def test_reject_invalid_horizon_before_build(self):
        args = ["--early-payment", "30", "after_collections", "-", "contingency", "prior.json",
                "nominal", "--mills", "43", "10", "1000", "2", "A:320:10:3200:61"]
        for bad, reason in [
                (["0", *args], "expected settlement day"), (["731", *args], "expected settlement day"),
                (["-2", *args], "expected settlement day"), (["29", *args], "settlement before payment"),
                (["30", "--self-test"], "settlement requires a payment selection")]:
            with tempfile.TemporaryDirectory() as folder:
                p = subprocess.run([sys.executable, "-BI", E2E / "fa_scratch.py", "--settle-through", *bad],
                                   cwd=folder, env={**os.environ, "PATH": folder}, timeout=10,
                                   text=True, capture_output=True, check=False)
                self.assertEqual((p.returncode, p.stdout), (1, ""))
                self.assertIn(reason, p.stderr)
                self.assertEqual(list(Path(folder).iterdir()), [])
