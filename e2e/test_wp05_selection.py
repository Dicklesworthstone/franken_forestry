"""Malformed evidence, failure denominators and independent reconstruction."""
from copy import deepcopy
import importlib.util
import json
from pathlib import Path
import shutil
import unittest

import wp05_selection as check


def panel():
    # A structural test only. The numerical replay uses the retained seed below.
    order = check.FIXED + [t for t in check.TERMS if t not in check.FIXED]
    steps = [[None, 2, .05], *[[t, 1.25 if i == 0 else 1, .01] for i, t in enumerate(order)]]
    steps[2][2] = 0
    path = {"minimum": 2, "selected": 2, "steps": steps}
    model = dict(terms=check.FIXED.copy(), indicators=[], beta=[-4, .004, .01], se=[.5, .001, .001],
                 bins=[[1920, 192, 192, 0]] + [[0]*4 for _ in range(4)])
    return dict(train_seed=78000, eval_seed=79000, case="Null",
                selection=dict(path=path, model=model), fixed=deepcopy(model))


def verify(row):
    check.verify(row, 78000, "Null")


class Evidence(unittest.TestCase):
    def test_identical_and_failed_fits(self):
        row = panel()
        verify(row)
        first = check.summary([row], "Null")
        self.assertEqual((first["exact"], first["pairs"], first["ties"]), (1, 1, 1))
        self.assertIsNone(first["selected"]["bins"][4]["true"])
        row["selection"] = {"failure": "nonconvergence"}
        verify(row)
        second = check.summary([row], "Null")
        self.assertEqual((second["panels"], second["pairs"], second["fitted"]), (1, 0, 0))
        self.assertEqual(second["failed"]["selection"], {78000: "nonconvergence"})
        row["selection"]["failure"] = ""
        with self.assertRaises(ValueError):
            verify(row)

    def test_crown_index_after_two_indicators(self):
        m = dict(terms=["EcoUnit", "LogCrown"], indicators=["231Ec", None],
                 beta=[1., .4, .6, -.5], se=[.2, .3, .4, .05])
        self.assertEqual(check.crown_term(m), (-.5, .05))

    def test_wrong_winner_and_loss(self):
        for key, value in (("selected", 4), ("minimum", 4), ("selected", True)):
            row = panel()
            row["selection"]["path"][key] = value
            with self.assertRaises(ValueError):
                verify(row)
        for i, j, value in [(1, 0, "Slope"), (0, 1, -1), (1, 2, .26), (2, 2, .1)]:
            row = panel()
            row["selection"]["path"]["steps"][i][j] = value
            with self.assertRaises(ValueError):
                verify(row)

    def test_impossible_counts_risks_and_variances(self):
        for j, value in [(0, True), (0, 1921), (1, 400), (2, 201), (3, -1)]:
            row = panel()
            row["fixed"]["bins"][0][j] = value
            with self.assertRaises(ValueError):
                verify(row)
        for key, value in [("se", [.1, -.01, .01]), ("beta", [1, 2]), ("indicators", ["231Ea", None])]:
            row = panel()
            row["selection"]["model"][key] = value
            with self.assertRaises(ValueError):
                verify(row)

    def test_chunk_reassembly_and_separated_seeds(self):
        packets = []
        for seed, case in check.plan():
            data = json.dumps(dict(panel(), train_seed=seed, eval_seed=seed+1000, case=case)).encode()
            for n, i in enumerate(range(0, len(data), 256)):
                packets.append(f"MFIA_TRIAL {seed} {case} {n} ".encode()+data[i:i+256])
        raw = check.reconstruct(b"test ... "+b"\n".join(packets))
        self.assertEqual(len(check.read(raw)), 300)
        with self.assertRaises(ValueError):
            check.reconstruct(b"\n".join(packets[1:]))
        # The first two trials each have valid chunk numbers in isolation.
        # Moving the start of the second into the first must break the run.
        split = next(i for i, p in enumerate(packets) if p.startswith(b"MFIA_TRIAL 78000 Crown 0 "))
        interleaved = packets.copy()
        interleaved[split-1], interleaved[split] = packets[split], packets[split-1]
        with self.assertRaises(ValueError):
            check.reconstruct(b"\n".join(interleaved))
        for alias in (b"+78000", b"078000", b"78_000"):
            with self.subTest(seed=alias), self.assertRaises(ValueError):
                check.reconstruct(b"\n".join(packets).replace(b"78000", alias, 1))
        for invalid in (raw.replace(b"79000", b"78000", 1), raw+raw, raw[:-1]):
            with self.assertRaises(ValueError):
                check.read(invalid)

    @unittest.skipUnless(importlib.util.find_spec("numpy") and shutil.which("b3sum"),
                         "optional numerical audit needs NumPy and b3sum")
    def test_original_panel_reselects_spurious_crown(self):
        import wp05_selection_fit as fit

        path = Path(__file__).resolve().parents[1]/"docs/delivery/artifacts"
        trial = path/"73c4a1d9ac1c105e998c196c16fa86fedcfbacd2100819306c5b1497e81e89dc"
        held_path = json.loads(trial.read_bytes())["mortality"]
        names = dict(zip(("ln(dbh_in)", "dbh_in^2", "ln(crown_fraction)", "relative_height",
                          "ba_ft2_ac", "pbal_ft2_ac", "si_ft", "slope_fraction",
                          "slope_fraction*cos(aspect_rad)", "slope_fraction*sin(aspect_rad)",
                          "eco_unit", "water_mm_y"), check.TERMS, strict=True))
        names[None] = None
        held_path["steps"] = [[names[s["added"]], s["mean_nll"], s["paired_county_se"]]
                              for s in held_path["steps"]]
        training = fit.observations(fit.panel(124), "Null")
        self.assertEqual(fit.refit_path(training, held_path), (13, 79))
        self.assertEqual(held_path["steps"][held_path["selected"]][0], "LogCrown")
        held_path["steps"][2][1] += .001
        with self.assertRaises(AssertionError):
            fit.refit_path(training, held_path)


if __name__ == "__main__":
    unittest.main()
