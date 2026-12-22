"""Exercise both the pinned archive and the checks under the digest layer."""
from hashlib import sha256
import unittest

import wp05_mfia as replay


class MfiaConsole(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw = replay.read()
        # Reconstruct the fixture without keeping another copy of the 300
        # trials. Pin it independently to the five real test blocks below.
        rows = []
        for name, records in replay.reference_cases(cls.raw).items():
            rows.append(f"test fit::mfia::{name} ... ".encode() + records[0])
            rows.extend(records[1:])
            rows.append(b"ok")
        cls.body = b"\n".join(rows) + b"\n"
        cls.summary = (b"test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; "
                       b"334 filtered out; finished in 462.96s\n")
        cls.log = b"running 5 tests\n" + cls.body + b"\n" + cls.summary

    def test_serial_release(self):
        # RCH 30162926291650838 at 75ccecb8, first test name through final ok, LF inclusive.
        self.assertEqual(sha256(self.body).hexdigest(),
                         "a88dd9ea43c954bf6d4ac52feee88287993db93cffa676ef61e4e3ab09af9811")
        log = self.log.replace(b"462.96s", b"10.1s").replace(b"334 filtered", b"338 filtered")
        log = log.replace(b"running 5 tests\n", b"running 5 tests\n    Finished release\n")
        self.assertEqual(replay.check_console(log.replace(b"\n", b"\r\n"), self.raw), 2539)

    def test_missing_duplicate_and_reordered_chunks(self):
        rows = self.log.splitlines(keepends=True)
        for tag in (b"MFIA_P8 receipt ", b"MFIA_TRIAL 78000 Null ", b"MFIA_TRIAL 78099 County "):
            i = next(i for i, row in enumerate(rows) if row.startswith(tag))
            for pair in ([rows[i]], [rows[i], rows[i], rows[i+1]], [rows[i+1], rows[i]]):
                log = b"".join(rows[:i] + pair + rows[i+2:])
                with self.subTest(tag=tag, length=len(pair)), self.assertRaisesRegex(ValueError, "record"):
                    replay.check_console(log, self.raw)

    def test_changed_fit_or_prediction(self):
        for needle in (b"MFIA_SINGLE fold=0", b"MFIA_SADDLE ", b"MFIA_P8 params 1 ",
                       b"MFIA_HELD axis=mortality", b"MFIA_PROJECT invalid_shares=3",
                       b"859 survivors", b"MFIA_TRIAL 78001 County 1 "):
            changed = self.log.replace(needle, needle + b"0", 1)
            self.assertNotEqual(changed, self.log)
            with self.subTest(needle=needle), self.assertRaisesRegex(ValueError, "record"):
                replay.check_console(changed, self.raw)

    def test_incomplete_or_failed_run(self):
        for log in (self.body, self.log.removesuffix(self.summary), self.log + self.summary,
                    self.log + b"MFIA_PROJECT duplicate\n", self.log.replace(b"\nok\n", b"\nFAILED\n", 1),
                    self.log.replace(b"0 failed", b"1 failed"), self.log.replace(b"5 passed", b"4 passed"),
                    self.log.replace(b"fitted_predictions_in_recorded_units", b"other_test")):
            with self.subTest(size=len(log)), self.assertRaises(ValueError):
                replay.check_console(log, self.raw)

    def test_prefixed_duplicate(self):
        row = next(line for line in self.log.splitlines() if line.startswith(b"MFIA_TRIAL "))
        for extra in (b"  "+row, b"test-copy: "+row, b"  "+self.summary, b"  ok"):
            with self.subTest(prefix=extra[:25]), self.assertRaises(ValueError):
                replay.check_console(self.log + extra + b"\n", self.raw)


class MfiaArchive(unittest.TestCase):
    def test_saved_panel(self):
        scores, cross, estimates = replay.verify(replay.read())
        self.assertEqual([row[:2] for row in scores.values()], [(3, 6), (3, 5), (1, 1)])
        self.assertGreater(cross, 0)
        # A non-planted term can look convincing after selection.
        _, truth, fitted, se = estimates[-1]
        self.assertEqual(truth, 0.)
        self.assertGreater(fitted, 2*se)

    def test_invalid_paths(self):
        for key in ("order", "missing", "negative", "choice", "self", "observations", "formula"):
            cv = replay.parse(replay.read()["cv_nll_path"])
            path = cv["diameter"]
            eq = cv["form"]["equations"][0]
            if key == "order":
                path["steps"][1]["added"] = path["steps"][2]["added"]
            elif key == "missing":
                path["steps"].pop()
            elif key == "negative":
                path["steps"][1]["paired_county_se"] = -1
            elif key == "choice":
                path["selected"] = path["minimum"]
            elif key == "self":
                path["steps"][path["minimum"]]["paired_county_se"] = 1e-30
            elif key == "observations":
                path["observations"] -= 1
            else:
                eq["terms"].reverse()
            with self.subTest(key=key), self.assertRaises(ValueError):
                replay.selection("diameter", path, eq, 859)

    def test_covariance(self):
        row = dict(dim=2, clusters=40, entries=[1, -1, -1, 1])
        self.assertEqual(replay.covariance(row, 2), [1., 1.])
        for entries in ([1, 0, 0], [1, 2, 2, 1], [-1, 0, 0, 1], [1, 1, 0, 1], [1, 0, 0, True]):
            with self.assertRaises(ValueError):
                replay.covariance({**row, "entries": entries}, 2)

    def test_equivalent_json_bytes_do_not_pass(self):
        for name in replay.BLOCKS:
            raw = replay.read()
            raw[name] += b"\n"
            with self.subTest(block=name), self.assertRaises(ValueError):
                replay.verify(raw)

    def test_changed_parameter_and_updated_reference(self):
        raw = replay.read()
        receipt = replay.parse(raw["receipt"])
        raw["params"] = replay.compact(replay.parse(raw["params"])[::-1])
        receipt["params"] = replay.b3(raw["params"], "ParamVector")
        raw["receipt"] = replay.compact(receipt)
        with self.assertRaisesRegex(ValueError, "different provisional ID"):
            replay.verify(raw)
