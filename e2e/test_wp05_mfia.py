"""Exercise both the pinned archive and the checks under the digest layer."""
import unittest

import wp05_mfia as replay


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
