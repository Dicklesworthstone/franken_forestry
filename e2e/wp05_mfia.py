"""Audit four retained P-8 documents from the synthetic M-FIA panel.

Runs without Cargo. Recreate the model identity using b3sum and the
pre-inflation convention. Inspect the selection paths, held rosters and
county covariance in original units. With --console, compare the five
serial Rust release tests against those records and the earlier experiments.
The estimates are not refitted here.
"""
import argparse
import json
import math
from pathlib import Path
import re
import subprocess
import sys

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))
from wp05_probes import count, digest, fields, parse, real, require
from wp05_selection import plan as mortality_trials

ARTIFACTS = Path(__file__).resolve().parents[1]/"docs/delivery/artifacts"
BLOCKS = {
    "receipt": "cbd195475f656208c1fb22b78176a596b7f683e7ffba2c6e0ad27bab82afcd12",
    "cv_nll_path": "73c4a1d9ac1c105e998c196c16fa86fedcfbacd2100819306c5b1497e81e89dc",
    "params": "eb3fb13a87f82917abe7d5ca0f34b39bdee53e59d9b041b457905f471173f1d6",
    "cr1_cov": "456cf95f85e4bba09e21c7e3670914e5d0400b25646dc6ee113ed38e2bc55c17",
}
CANDIDATE = "18dcf662ebf4b1b345c1918a24b9b4760af010ee1daa13f62c22fe830d79a327"
LINEAGES = "c4010df3c9530751b4e687a56782a1cbe6d1c4255cabf21c706a3b1f97c17873"
DIAMETER = "cf96dc15475bd06b6ac0cc8cd16ac548f9f3bb369626ce3feae5f711f5289d95"
PROJECTION = "bf4ddccb19f363ad6c99c185c2d50e73fe97851dee76c4adac95314051338abb"
TRIALS = "ae0ac8833beeaf96e48a3c59b3a1ea2d1f30505b3cc4190d16b8576bdf013ee7"
TREE = {"ln(dbh_in)", "dbh_in^2", "ln(crown_fraction)", "relative_height", "pbal_ft2_ac"}
SITE = ["slope_fraction", "slope_fraction*cos(aspect_rad)", "slope_fraction*sin(aspect_rad)",
        "eco_unit", "water_mm_y"]
CONDITION = set(SITE) | {"ba_ft2_ac", "si_ft"}
TREE |= CONDITION
DOMAINS = {"params": "ParamVector", "cv_nll_path": "CvNllPath", "cr1_cov": "Cr1Covariance"}


def compact(obj):
    # All the preimages reconstructed here contain strings, booleans,
    # null, arrays or objects only. Use original bytes for floating point.
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def b3(data, domain=None):
    args = ["b3sum", "--no-names"]
    if domain is not None:
        args.extend(["--derive-key", domain])
    return digest(subprocess.check_output(args, input=data).decode().strip())


def check_lineages():
    # Synthetic ConditionId::pair_id in fit/mfia/tests.rs.
    ids = {b3((64*i+j).to_bytes(4, "little"), "test.mfia") for i in range(40) for j in range(48)}
    require(len(ids) == 1920 and b3(compact(sorted(ids)), "FMT-FIAPAIR-1/lineage-set") == LINEAGES,
            "changed synthetic training lineage set")


def selection(name, path, equation, observations):
    fields(path, "minimum observations selected steps")
    count(path["observations"], observations, observations)
    steps = path["steps"]
    terms = CONDITION if name == "ingrowth" else TREE
    require(len(steps) == 1+len(terms), "missing selection step")
    for row in steps:
        fields(row, "added mean_nll paired_county_se")
        require(real(row["paired_county_se"]) >= 0, "negative paired error")
        real(row["mean_nll"])
    order = [row["added"] for row in steps]
    require(order[0] is None and set(order[1:]) == terms, "incomplete term path")
    best = min(range(len(steps)), key=lambda i: steps[i]["mean_nll"])
    count(path["minimum"], best, best)
    require(steps[best]["paired_county_se"] == 0, "nonzero self-comparison")
    loss = steps[best]["mean_nll"]
    chosen = next(i for i, row in enumerate(steps) if row["mean_nll"]-loss <= row["paired_county_se"])
    count(path["selected"], chosen, chosen)
    require(equation["terms"] == order[1:chosen+1], "selected model differs from path")
    return chosen, best, steps[chosen]["mean_nll"]


def width(equation):
    fields(equation, "axis coding intercept link offset terms")
    require(equation["intercept"] is True, "missing intercept")
    terms, coding = equation["terms"], equation["coding"]
    if "eco_unit" not in terms:
        require(coding is None, "unused ecology")
        return len(terms)+1
    fields(coding, "reference indicators")
    ref, indicators = coding["reference"], coding["indicators"]
    known = [v for v in indicators if v is not None]
    require(known == sorted(set(known)) and ref not in known, "invalid ecological levels")
    require(indicators in (known, known+[None]), "unknown level must be last")
    return len(terms)+len(indicators)


def covariance(matrix, n):
    fields(matrix, "clusters dim entries")
    count(matrix["clusters"], 40, 40)
    count(matrix["dim"], n, n)
    entries = matrix["entries"]
    require(len(entries) == n*n, "incorrect covariance order")
    v = list(map(real, entries))
    for i in range(n):
        require(v[i*n+i] >= 0, "negative variance")
        for j in range(i):
            require(v[i*n+j] == v[j*n+i], "asymmetric covariance")
            limit = math.sqrt(v[i*n+i])*math.sqrt(v[j*n+j])
            require(abs(v[i*n+j]) <= (1+1e-10)*limit, "impossible pairwise covariance")
    return [math.sqrt(v[i*n+i]) for i in range(n)]


def read():
    return {name: (ARTIFACTS/filename).read_bytes() for name, filename in BLOCKS.items()}


def pinned_lines(filename):
    data = (ARTIFACTS/filename).read_bytes()
    require(b3(data) == filename, f"changed reference {filename}")
    return data.splitlines()


def chunks(label, data):
    # Compare the emitter's order and boundaries as well as the payload.
    for i in range(0, len(data), 256):
        yield f"{label} {i//256} ".encode() + data[i:i+256]


def reference_cases(raw):
    """Recreate the serial test diagnostics from the pre-change experiments."""
    diameter = pinned_lines(DIAMETER)
    projects = [line for line in pinned_lines(PROJECTION) if line.startswith(b"MFIA_PROJECT ")]

    def records(*tags):
        return [line for line in diameter if line.startswith(tags)]

    documents = [part for name in BLOCKS for part in chunks(f"MFIA_P8 {name}", raw[name])]
    trials = [part for (seed, case), row in zip(mortality_trials(), pinned_lines(TRIALS), strict=True)
              for part in chunks(f"MFIA_TRIAL {seed} {case}", row)]
    prediction = (f"M-FIA {CANDIDATE} matched 4 documents, 859 survivors, 1920 risks, "
                  "320 height pairs and 320 counts").encode()
    return {
        "diameter::tests::mfia_diameter_single_term_fold_scores":
            records(b"MFIA_SINGLE ", b"MFIA_SADDLE "),
        "diameter::tests::mfia_same_endpoint_likelihood_as_four_coefficient_solver":
            records(b"MFIA_SHARED_EIV "),
        "tests::mfia_selection_per_submodel": [
            *records(b"MFIA_HELD ", b"MFIA_RECORD "), *documents,
            *records(b"MFIA_CALIBRATION ", b"MFIA_JOINT "), *projects,
            *records(b"MFIA_FORM ", b"MFIA_GROWTH "),
        ],
        "tests::predictions::fitted_predictions_in_recorded_units": [*projects, prediction],
        "tests::selection::mfia_mortality_selection_stress": trials,
    }


def check_console(data, raw):
    """Require one complete libtest run. Cargo and RCH can add unrelated progress lines."""
    # Do not let a second copy disappear just because it has a prefix.
    # Keep each original line for the byte comparison below.
    tags = (b"running ", b"test ", b"FAILED")
    lines = ((n, line) for n, line in enumerate(data.splitlines(), 1)
             if line.lstrip().startswith(tags) or line.strip() == b"ok"
             or b"MFIA_" in line or b"M-FIA " in line)

    def expect(expected, label):
        n, line = next(lines, (None, None))
        require(n is not None, f"missing {label}")
        require(line == expected, f"line {n} differs from {label}")

    cases = reference_cases(raw)
    expect(f"running {len(cases)} tests".encode(), "test count")
    for name, rows in cases.items():
        prefix = f"test fit::mfia::{name} ... ".encode()
        for i, row in enumerate(rows):
            label = row.split(b" ", 1)[0].decode()
            expect(prefix + row if i == 0 else row, f"{name} record {i+1} ({label})")
        expect(b"ok", f"{name} result")
    _, summary = next(lines, (None, b""))
    require(re.fullmatch(rb"test result: ok\. 5 passed; 0 failed; 0 ignored; 0 measured; "
                         rb"[0-9]+ filtered out; finished in [0-9]+(?:\.[0-9]+)?s", summary),
            "missing or unsuccessful five-test summary")
    require(next(lines, None) is None, "unexpected records after test summary")
    return sum(map(len, cases.values()))


def verify(raw):
    require(raw.keys() == BLOCKS.keys(), "incomplete archive")
    receipt, cv, params, cov = [parse(raw[f]) for f in ("receipt", "cv_nll_path", "params", "cr1_cov")]
    for name, domain in DOMAINS.items():
        require(b3(raw[name], domain) == receipt[name], f"invalid {domain} reference")
    fit = b3(raw["receipt"], "FMT-FITREC-1")
    form = b3(compact(cv["form"]), "FormSpecHash")
    require(form == receipt["form"], "different functional form")
    preimage = dict(fit_receipt=fit, form=form, inflation=b3(b"null", "FMT-BELIEF-1/inflation"),
                    lineage_set=LINEAGES)
    require(b3(compact(preimage), "ModelCandidateId") == CANDIDATE, "different provisional ID")
    for name, filename in BLOCKS.items():
        require(b3(raw[name]) == filename, "changed archive")
    for name in ("design", "holdout", "qa_source", "bark_source"):
        digest(cv[name])
    require(receipt["recovery"] is None and receipt["converged"] is True, "unexpected fit status")
    require(cv["volume_edition"] == "invented", "unexpected volume edition")
    count(receipt["counties"], 40, 40)
    count(receipt["stems"], 1920, 1920)
    count(receipt["pairs"], 1920, 1920)
    support = cv["support"]
    require(support["initial_loblolly"] == receipt["stems"] + support["excluded_mortality"]
            + support["missing_status"] == 1928, "missingness changed")
    count(support["nonpositive_increments"], 36, 36)
    contract = receipt["contract"]
    protocol = contract["estimator"]["LatentEndpointEiv"]
    require(contract["includes_nonpositive"] is True and contract["estimand"] == "SurvivorConditional"
            and protocol["meas_sd"] == dict(v=.12, unit=7, bases=[])
            and protocol["rounding"] == dict(v=.1, unit=7, bases=[]), "incorrect endpoint settings")
    require(cv["d0_min_in"] == 4.8 and cv["d0_max_in"] == 22.2
            and cv["median_entrant_dbh_in"] == 5.75, "different prediction range or entrant diameter")
    require(cv["form"]["partial_cycle"] == "CompoundSurvivalLinearIncrements", "incorrect period law")
    equations = cv["form"]["equations"]
    require([e["axis"] for e in equations] ==
            ["DiameterGrowth", "HeightGrowth", "BackgroundMortality", "Ingrowth"], "wrong axis order")
    require([e["link"] for e in equations] ==
            ["ln(DDS_5_inside_bark)", "ln(height_ft-4.5)", "cloglog", "Poisson log"], "different link")
    require([e["offset"] for e in equations] ==
            [None, None, "ln(at_risk_y)", "ln(remper_y*condprop)"], "incorrect exposure")
    require(equations[1]["terms"] == SITE+["1/(dbh_in+1)"], "height regression")
    count(cv["height_observations"], 320, 320)
    widths = [width(e) for e in equations]
    widths[0] += 1  # log residual SD
    require(sum(widths) == len(params) and widths == [5, 8, 4, 2], "wrong parameter layout")
    selection_rows = {}
    for name, i, n in [("diameter", 0, 859), ("mortality", 2, 1920), ("ingrowth", 3, 320)]:
        selection_rows[name] = selection(name, cv[name], equations[i], n)
    for v in params:
        real(v)
    se = covariance(cov, len(params))
    mortality = widths[0]+widths[1]
    cross = cov["entries"][mortality]
    require(cross != 0, "county cross-products missing")
    exact = [4.4, -.9, .3, -.2, .14, -.08, .00011, -4.7]
    require(all(abs(x-y) < 1e-11 for x, y in zip(params[5:13], exact, strict=True)), "height target")
    # The paired count means are one and four at BA=40 and 100.
    for level, rate in ((40, 1), (100, 4)):
        require(abs(math.exp(params[-2]+level*params[-1])-rate) < 1e-9, "ingrowth target")
    targets = [("ln diameter", 1, 1.45), ("basal area", 2, -.012), ("site index", 3, .022),
               ("log residual SD", 4, math.log(.33)), ("diameter squared", 14, .007),
               ("larger-tree BA", 15, .028), ("log crown", 16, 0.)]
    estimates = [(label, target, params[i], se[i]) for label, i, target in targets]
    return selection_rows, cross, estimates


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lineages", action="store_true", help="Recompute all 1,920 synthetic IDs")
    parser.add_argument("--console", type=Path, help="Serial --ignored --nocapture fit::mfia:: output")
    opts = parser.parse_args()
    if opts.lineages:
        check_lineages()
        print("Synthetic training lineages", 1920, LINEAGES)
    raw = read()
    scores, cross, estimates = verify(raw)
    if opts.console:
        try:
            checked = check_console(opts.console.read_bytes(), raw)
        except (OSError, ValueError) as exc:
            parser.error(str(exc))
        print("Five release tests matched", checked, "records including both projections and 300 trials.")
    print("Four verified P-8 documents. Provisional ID", CANDIDATE)
    for name, (choice, minimum, loss) in scores.items():
        print(name, "selected", choice, "minimum", minimum, "loss per held row", loss)
    print("Joint CR1, 40 counties by 19 parameters. Diameter and mortality intercept covariance", cross)
    for label, target, beta, se in estimates:
        print(label, "planted", target, "estimate", beta, "county SE", se)
    print("Synthetic panel only. Selection-conditional uncertainty. No registered fit or withheld skill.")
