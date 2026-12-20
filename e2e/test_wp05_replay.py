"""Mutation checks against the complete retained release experiment."""
import unittest

import wp05_replay as replay


class RecoveryReplay(unittest.TestCase):
    def test_retained_fits(self):
        passed, foil, arms = replay.verify(replay.read())
        self.assertTrue(passed)
        self.assertAlmostEqual(foil, .20741338130196396)
        self.assertEqual([arms[k]["recovered"] for k in replay.SEEDS], [94, 100, 91, 96, 71])
        self.assertEqual(arms["low"]["failed"], [46])

    def test_row_identity_and_integrity(self):
        for key, value in [
            ("rep", 2), ("w", 0), ("w_m", None), ("recovered", True),
            ("mortality_receipt_digest", None), ("growth_receipt_digest", "1"),
            ("per_coef_within_2se", [True]*7),
        ]:
            data = replay.read()
            row = data["controls"]["probe_4_mortality_diagnostic"]["replicates"][5]
            row[key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                replay.verify(data)

    def test_stale_counts_controls_and_thresholds(self):
        faults = [
            lambda d: d["results"]["low"]["replicates"][45].update(converged=True),
            lambda d: d["results"]["main"].update(recovered=100),
            lambda d: d["results"]["zero"]["replicates"].pop(),
            lambda d: d["results"]["height"].update(seed_root="9"*64),
            lambda d: d["thresholds"].update(min_recovered=89),
            lambda d: d["controls"]["positive_only_foil"]["per_replicate"][2].update(foil_mean_ddbh_in=1.),
            lambda d: d["controls"]["positive_only_foil"].update(control_passed=False),
        ]
        for i, edit in enumerate(faults):
            data = replay.read()
            edit(data)
            with self.subTest(fault=i), self.assertRaises(ValueError):
                replay.verify(data)

    def test_below_90_must_fail_even_with_perfect_foil(self):
        data = replay.read()
        arm = data["results"]["zero"]
        for row in arm["replicates"][:11]:
            row.update(predicted_ref_ddbh_in=.051, recovered=False)
        arm["recovered"] = 89
        with self.assertRaisesRegex(ValueError, "stale verdict"):
            replay.verify(data)
        data["results"]["verdict"] = "Fail"
        self.assertFalse(replay.verify(data)[0])
