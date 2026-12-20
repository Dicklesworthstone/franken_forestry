"""Negative and boundary controls for the WP-05 log reader (no remote jobs)."""
import copy
from hashlib import sha256
import json
import math
import unittest

import wp05_probes as wp


def reply(step, output, rc=0, error=""):
    return dict(step=step, input_sha256=sha256(wp.request(step)).hexdigest(),
                exit_code=rc, stdout=output, stderr=error)


def arm(name):
    mortality = name in ("main", "mortality")
    rows = []
    for rep in range(1, 6):
        rows.append(dict(rep=rep, converged=True, growth_receipt_digest=f"{rep:064x}",
                         mortality_receipt_digest=f"{rep + 5:064x}" if mortality else None,
                         per_coef_within_2se=[name != "zero"] * 4 + [mortality] * 3,
                         predicted_ref_ddbh_in=.05, recovered=True, w_g=0 if name == "zero" else 9.7156,
                         w_m=0 if not mortality else 1, w=0 if name == "zero" else 9.7156 + int(mortality)))
    return dict(arm=name, converged=5, recovered=5, reps=5, k=7, replicates=rows,
                per_coef_within_2se_counts=[5 * x for x in rows[0]["per_coef_within_2se"]],
                dgp_params_digest=wp.PARAMS, seed_root=wp.SEEDS[name],
                foil_mean_ddbh_avg=.15 if name == "zero" else None)


class Checks(unittest.TestCase):
    def test_command_pins_revision_and_isolates_foil(self):
        self.assertEqual((len(wp.FIT), len(wp.ARMS + wp.REGISTRY)), (11, 7))
        for suite, expected in wp.SUITES.items():
            grouped = [s for g, steps in wp.GROUPS.items()
                       if g.startswith(suite) or (suite == "recover01" and g == "registry")
                       for s in steps]
            self.assertCountEqual(grouped, expected)
        for group, steps in wp.GROUPS.items():
            cmd = wp.command(group, "revision")
            self.assertEqual(cmd[:7], ["rch", "exec", "--require-remote", "--base", "revision",
                                       "--clean-overlay", "--no-overlay"])
            self.assertIn("-j", cmd)
            self.assertEqual(cmd[cmd.index("-j") + 1], "2")
            self.assertEqual("--release" in cmd, group != "registry")
            self.assertEqual("t-layer" in cmd, steps in [("foil-bias-testpit",), ("arm_zero",)])

    def test_strict_json(self):
        for text in ['{"k":7,"k":8}', '{"val":NaN}', '[1e500]', '[]noise', '[Infinity]']:
            with self.assertRaises(ValueError):
                wp.parse(text)

    def test_registry_pending_gates_precede_the_single_success_line(self):
        first = "pending GATE-WEDGE-01 M0\n"
        second = "pending GATE-PROMOTE-<class> —\n"
        summary = ("check-registries: ok: 53 App. H.1 rows, 1348 register lines, "
                   "107 gate rows (2 §36 gates pending)")
        asks = "; asks: 34 expected, 34 present, 0 omitted, 0 extra\n"
        text = first + second + summary + asks
        step = "check_registries"
        wp.validate(step, reply(step, text))
        wp.validate(step, reply(step, summary.replace("(2 ", "(0 ") + "\n"))
        for bad in [first, summary + asks, text + "trailing\n", text + text,
                    text.replace(second, first), text.replace("34 present", "29 present"),
                    text.replace(first, "some log\n"), text.replace("ok:", "failed:")]:
            with self.assertRaises(ValueError):
                wp.validate(step, reply(step, bad))

    def test_console_needs_receipt_and_exact_sequence(self):
        proof = "[RCH] clean-overlay receipt: base=A overlay-fingerprint=" + "a" * 64 + " tree=B"
        rows = [wp.PREFIX + wp.encode({"step": s}) for s in wp.GROUPS["fit"]]
        read = lambda lines: wp.responses("fit", "\n".join(lines), "A", "B")
        self.assertEqual(len(read(rows + [proof])), len(rows))
        for bad in (rows, rows + [proof] * 2, rows + [proof[:-1] + "C"], rows + [rows[0], proof],
                    rows[1:] + [proof], list(reversed(rows)) + [proof]):
            with self.assertRaises(ValueError):
                read(bad)

    def test_refusals_bind_request_exit_and_code(self):
        for step, (rc, code) in wp.REFUSALS.items():
            good = reply(step, "", rc, f"FFOREST-REF-{code} expected refusal\n")
            wp.validate(step, good)
            for change in (dict(exit_code=0), dict(stderr="prefix " + good["stderr"]),
                           dict(stdout="success"), dict(input_sha256="0" * 64), dict(step="other")):
                with self.assertRaises(ValueError):
                    wp.validate(step, {**good, **change})

    def test_known_answers_check_every_field(self):
        for step, values in {
            "main-dgp": dict(wg_ok=9, wm_ok=10, w_ok=8),
            "hurdle-zero": dict(recovered=True, pi_hat=1, ddbh_in=.05),
            "foil-bias-testpit": dict(mean_positive_ddbh_in=.15),
            "height-probe": dict(recovered=9), "low-probe": dict(recovered=10),
            "roster-kat": dict(T=50, V=3125), "survival-kat": dict(S=.473284),
            "cr1-kat": dict(var=1.333333, se=1.154701),
        }.items():
            body = dict(step=step, **values)
            wp.validate(step, reply(step, json.dumps(body)))
            for key in body:
                with self.subTest(step=step, field=key), self.assertRaises(ValueError):
                    wp.check_fit(step, {**body, key: None})
        with self.assertRaises(ValueError):
            wp.check_fit("height-probe", dict(step="height-probe", recovered=8))

    def test_replay_counts_statistic_and_order(self):
        for name in wp.SEEDS:
            data = arm(name)
            wp.check_arm(name, data)
            for change in (dict(rep=2), dict(converged=False), dict(w=12), dict(recovered=False),
                           dict(growth_receipt_digest="0" * 64), dict(per_coef_within_2se=[1] * 7),
                           dict(mortality_receipt_digest="unbound")):
                bad = copy.deepcopy(data)
                bad["replicates"][0].update(change)
                with self.assertRaises(ValueError):
                    wp.check_arm(name, bad)
            for change in (dict(k=8), dict(reps=4), dict(recovered=4), dict(seed_root="a" * 64),
                           dict(converged=4), dict(dgp_params_digest="b" * 64), dict(replicates=[]),
                           dict(per_coef_within_2se_counts=[1] * 7), dict(foil_mean_ddbh_avg=.149)):
                with self.assertRaises(ValueError):
                    wp.check_arm(name, {**data, **change})

    def test_threshold_equality_and_one_ulp_above(self):
        for name in wp.SEEDS:
            data = arm(name)
            row = data["replicates"][0]
            for above in (False, True):
                def value(limit):
                    return math.nextafter(limit, math.inf) if above else limit
                if name == "zero":
                    row["predicted_ref_ddbh_in"] = value(.05)
                elif name in ("main", "mortality"):
                    row.update(w=value(14.3371), w_g=0, w_m=value(14.3371))
                else:
                    row.update(w=value(9.7156), w_g=value(9.7156))
                row["recovered"] = not above
                data["recovered"] = 5 - int(above)
                wp.check_arm(name, data)
                row["recovered"] = above
                with self.assertRaises(ValueError):
                    wp.check_arm(name, data)

    def test_registration_checks_repeat_and_resulting_file(self):
        step = "register_run_slot"
        data = reply(step, f"gate register: {wp.GATE} slots appended: (M0, fixture-v1)")
        repeat = dict(exit_code=8, stdout="", stderr="FFOREST-REF-240 duplicate slot")
        data.update(appended=True, unchanged=True, repeat=repeat)
        wp.validate(step, data)
        for bad in (dict(appended=False), dict(unchanged=False), dict(repeat={**repeat, "exit_code": 0}),
                    dict(repeat={**repeat, "stderr": "FFOREST-REF-2401 other"})):
            with self.assertRaises(ValueError):
                wp.validate(step, {**data, **bad})


if __name__ == "__main__":
    unittest.main()
