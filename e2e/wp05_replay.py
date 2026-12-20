"""Offline audit of the 500 synthetic WP-05 recovery trials.

Check the individual statistics and receipts before consulting the flags.
This does not re-estimate any model or confer a gate. Use --input for the
single P-8 block from a different run with the same design and thresholds.
"""
import argparse
from hashlib import sha256
from pathlib import Path
import sys

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))
from wp05_probes import PARAMS, SEEDS, count, digest, fields, parse, real, require

BLOCK = Path(__file__).resolve().parents[1] / "docs/delivery/artifacts/dfd3a9699470c7b215eec16961e4d24eb69abb35d7e9bc0693a43c1fbb214ead"
SHA = "ff2ed31866b7db2fb8884f8e868eee434663100ef781ecd1abd204f83941b9de"
THRESHOLDS = dict(chi2_3_crit=8.0249, chi2_4_crit=9.7156, chi2_7_crit=14.3371,
                  dgp_params_digest=PARAMS, fit_receipt_domain="FMT-FITREC-1", k=7,
                  min_recovered=90, probe_zero_ddbh_max_in=.05, probe_zero_foil_min_in=.15,
                  reps_per_arm=100, seed_root_domain="GATE-GROW-RECOVER-01/v1",
                  seed_root_hex=SEEDS["main"])


def score(name, row, index):
    fields(row, "rep converged recovered growth_receipt_digest mortality_receipt_digest "
           "predicted_ref_ddbh_in w w_g w_m per_coef_within_2se")
    count(row["rep"], index, index)
    require(type(row["converged"]) is bool, "untyped convergence")
    joint = name in ("main", "mortality")
    digest(row["growth_receipt_digest"])
    if joint:
        digest(row["mortality_receipt_digest"])
    else:
        require(row["mortality_receipt_digest"] is None, "unexpected mortality receipt")
    hits = row["per_coef_within_2se"]
    require(isinstance(hits, list) and len(hits) == 7 and all(type(x) is bool for x in hits),
            "invalid coefficient flags")
    require(joint or not any(hits[4:]), "unfitted mortality coefficients")
    require(name != "zero" or not any(hits), "unfitted hurdle coefficients")
    w, g, m = (row[k] for k in ("w", "w_g", "w_m"))
    require(joint or m == 0 and type(m) is int, "unexpected mortality statistic")
    require(all(x is None or real(x) >= 0 for x in (w, g, m)), "negative Wald statistic")
    if g is None or m is None:
        require(w is None and not row["converged"], "missing component in a joint score")
    else:
        require(w == g + m, "joint score does not add up")
    pred = real(row["predicted_ref_ddbh_in"])
    if not row["converged"]:
        return False
    if name == "zero":
        require(g == 0, "unexpected hurdle statistic")
        return pred <= .05
    if joint:
        return w <= 14.3371
    return g <= 9.7156


def verify_arm(name, arm):
    fields(arm, "total probe recovered converged per_coef_within_2se_counts replicates seed_root")
    require(arm["probe"] == name and arm["seed_root"] == SEEDS[name], "wrong probe or seed")
    count(arm["total"], 100, 100)
    rows = arm["replicates"]
    require(type(rows) is list and len(rows) == 100, "expected 100 replicates")
    failed, recovered, flags = [], 0, [0] * 7
    for i, row in enumerate(rows, 1):
        passed = score(name, row, i)
        require(passed is row["recovered"], f"{name} replicate {i} flag mismatch")
        recovered += passed
        if not row["converged"]:
            failed.append(i)
        flags = [n + x for n, x in zip(flags, row["per_coef_within_2se"])]
    for axis in ("growth", "mortality"):
        if axis == "growth" or name in ("main", "mortality"):
            require(len({r[axis + "_receipt_digest"] for r in rows}) == 100, "repeated fit receipt")
    count(arm["recovered"], recovered, recovered)
    count(arm["converged"], 100-len(failed), 100-len(failed))
    counts = arm["per_coef_within_2se_counts"]
    require(flags == counts and all(type(x) is int for x in counts), "coefficient totals")
    return dict(recovered=recovered, converged=100-len(failed), failed=failed, counts=flags)


def verify(data):
    fields(data, "results controls thresholds")
    require(data["thresholds"] == THRESHOLDS and all(
        type(data["thresholds"][k]) is type(v) for k, v in THRESHOLDS.items()), "thresholds")
    results, controls = data["results"], data["controls"]
    fields(results, "k verdict main low height zero")
    count(results["k"], 7, 7)
    fields(controls, "positive_only_foil probe_4_mortality_diagnostic")
    foil = controls["positive_only_foil"]
    fields(foil, "mean_ddbh_in min_threshold_in control_passed per_replicate")
    require(real(foil["min_threshold_in"]) == .15, "foil threshold")
    runs = foil["per_replicate"]
    require(type(runs) is list and len(runs) == 100, "missing foil exposure")
    total = 0.
    for i, run in enumerate(runs, 1):
        fields(run, "rep foil_mean_ddbh_in")
        count(run["rep"], i, i)
        total += real(run["foil_mean_ddbh_in"])
    require(total / 100 == foil["mean_ddbh_in"], "incorrect foil average")
    passed = real(foil["mean_ddbh_in"]) >= .15
    require(foil["control_passed"] is passed, "foil flag")
    summaries = {}
    for name in SEEDS:
        arm = controls["probe_4_mortality_diagnostic"] if name == "mortality" else results[name]
        summaries[name] = verify_arm(name, arm)
        if name != "mortality":
            passed &= summaries[name]["recovered"] >= 90
    require(results["verdict"] == ("Pass" if passed else "Fail"), "stale verdict")
    return passed, foil["mean_ddbh_in"], summaries


def read(path=None):
    raw = (path or BLOCK).read_bytes()
    require(path is not None or sha256(raw).hexdigest() == SHA, "archived block changed")
    return parse(raw.decode("utf8"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", type=Path)
    args = parser.parse_args()
    passed, foil, arms = verify(read(args.input))
    for name, a in arms.items():
        print(name, "scored" if name != "mortality" else "diagnostic", "recovered",
              a["recovered"], "/ 100", "converged", a["converged"], "nonconverged", a["failed"],
              "within 2 SE", a["counts"])
    print("Positive-only foil in inches", foil, "synthetic recovery only", "Pass" if passed else "Fail")
    sys.exit(0 if passed else 1)
