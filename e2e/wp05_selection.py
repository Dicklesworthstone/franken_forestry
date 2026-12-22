"""Audit 300 paired synthetic mortality selections. No fit or card admission.

Each JSON line is a whole trial. A named optimization failure stays in
the denominator. The optional numerical replay independently regenerates
both panels and can repeat the entire greedy search.
"""
import argparse
from collections import Counter
from hashlib import sha256
import json
import math
from pathlib import Path
from statistics import fmean, median
import sys

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))
from wp05_probes import count, fields, parse, real, require

CASES = ("Null", "Crown", "County")
TERMS = ("LogDiameter", "DiameterSquared", "LogCrown", "RelativeHeight",
         "BasalArea", "LargerBasalArea", "SiteIndex", "Slope", "SlopeCosAspect",
         "SlopeSinAspect", "EcoUnit", "Water")
FIXED = ["DiameterSquared", "LargerBasalArea"]
PANEL = 1920


def plan():
    for seed in range(78000, 78100):
        for case in CASES:
            yield seed, case


def reconstruct(data):
    """Assemble numbered chunks in emission order, even after a test-name prefix."""
    expected = ((str(seed).encode(), case.encode()) for seed, case in plan())
    current = None
    groups = []
    for line in data.splitlines():
        if b"MFIA_TRIAL " not in line:
            continue
        _, tail = line.split(b"MFIA_TRIAL ", 1)
        seed, case, index, payload = tail.split(b" ", 3)
        if (seed, case) != current:
            # The serial emitter never returns to a previous trial. Compare
            # the actual labels before any numeric conversion can hide edits.
            current = next(expected, None)
            require((seed, case) == current, "unexpected trial or chunk out of order")
            groups.append([])
        parts = groups[-1]
        require(index == str(len(parts)).encode() and 0 < len(payload) <= 256, "broken chunk")
        require(not parts or len(parts[-1]) == 256, "short interior chunk")
        parts.append(payload)
    require(next(expected, None) is None, "missing trial")
    return b"".join(b"".join(chunks)+b"\n" for chunks in groups)


def failure(record):
    if "failure" not in record:
        return False
    fields(record, "failure")
    require(isinstance(record["failure"], str) and record["failure"].strip(), "unnamed failure")
    return True


def selection(path):
    fields(path, "steps selected minimum")
    steps = path["steps"]
    require(isinstance(steps, list) and len(steps) == 13, "incomplete path")
    terms, losses, errors = [], [], []
    for step in steps:
        require(isinstance(step, list) and len(step) == 3, "invalid step")
        term, nll, se = step
        require(real(nll) >= 0 and real(se) >= 0, "negative loss or SE")
        terms.append(term)
        losses.append(nll)
        errors.append(se)
    require(terms[0] is None and set(terms[1:]) == set(TERMS), "incorrect candidate roster")
    best = losses.index(min(losses))
    require(errors[best] == 0, "nonzero paired SE at minimum")
    chosen = next(i for i in range(13) if losses[i]-losses[best] <= errors[i])
    count(path["minimum"], best, best)
    count(path["selected"], chosen, chosen)
    return terms[1:chosen+1]


def bins(rows):
    require(isinstance(rows, list) and len(rows) == 5, "incorrect bin count")
    total = 0
    for i, row in enumerate(rows):
        require(isinstance(row, list) and len(row) == 4, "invalid probability bin")
        n, p, q, error = map(real, row)
        count(n, 0, PANEL)
        total += n
        require(0 <= q <= n and 0 <= error <= n, "bad risk or error")
        require(n*i/5-1e-10 <= p <= n*(i+1)/5+1e-10, "wrong prediction range")
        require((p-q)**2 <= error*n+1e-8, "impossible squared error")
        if n == 0:
            require(p == 0, "empty bin with predictions")
    require(total == PANEL, "changed evaluation population")


def model(body, terms):
    fields(body, "terms indicators beta se bins")
    require(body["terms"] == terms, "fit does not match selection")
    coding = body["indicators"]
    if "EcoUnit" in terms:
        require(coding in (["231Ea", None], ["231Ec", None]), "invalid eco levels")
    else:
        require(coding == [], "unexpected eco levels")
    width = 1 + len(terms) + int(bool(coding))
    for name in ("beta", "se"):
        values = body[name]
        require(isinstance(values, list) and len(values) == width, "incorrect fit width")
        for v in values:
            require(real(v) >= 0 or name == "beta", "negative SE")
    bins(body["bins"])


def verify(row, seed, case):
    fields(row, "train_seed eval_seed case selection fixed")
    count(row["train_seed"], seed, seed)
    count(row["eval_seed"], seed+1000, seed+1000)
    require(row["case"] == case, "wrong mechanism")
    fixed, chosen = row["fixed"], row["selection"]
    require(isinstance(fixed, dict) and isinstance(chosen, dict), "missing fit")
    if not failure(fixed):
        model(fixed, FIXED)
    if not failure(chosen):
        fields(chosen, "path model")
        model(chosen["model"], selection(chosen["path"]))
        if "failure" not in fixed:
            require(abs(total(chosen["model"], 2)-total(fixed, 2)) < 2e-9, "changed true risks")
            if chosen["model"]["terms"] == FIXED:
                require(chosen["model"] == fixed, "different fit on the same ordered terms")


def read(data):
    require(data.endswith(b"\n"), "unterminated trial")
    rows = [parse(line) for line in data.splitlines()]
    for row, (seed, case) in zip(rows, plan(), strict=True):
        verify(row, seed, case)
    return rows


def total(m, column):
    return math.fsum(b[column] for b in m["bins"])


def crown_term(m):
    index = 1
    for term in m["terms"]:
        if term == "LogCrown":
            return m["beta"][index], m["se"][index]
        index += len(m["indicators"]) if term == "EcoUnit" else 1
    return None


def calibration(models):
    if not models:
        return None
    aggregate = []
    for j in range(5):
        n, p, q, e = (math.fsum(m["bins"][j][k] for m in models) for k in range(4))
        aggregate.append(dict(n=int(n), predicted=p/n if n else None, true=q/n if n else None,
                              excess_brier=e/n if n else None))
    n = len(models)*PANEL
    return dict(n=n, bins=aggregate,
                bias=math.fsum(total(m, 1)-total(m, 2) for m in models)/n,
                excess_brier=math.fsum(total(m, 3) for m in models)/n)


def summary(rows, case):
    case_rows = [row for row in rows if row["case"] == case]
    failures = {key: {row["train_seed"]: row[key]["failure"] for row in case_rows if "failure" in row[key]}
                for key in ("selection", "fixed")}
    selected = [row["selection"]["model"] for row in case_rows if "model" in row["selection"]]
    pairs = [(row["selection"]["model"], row["fixed"]) for row in case_rows
             if "model" in row["selection"] and "failure" not in row["fixed"]]
    signal = set(FIXED + (["LogCrown"] if case == "Crown" else []))
    sets = [set(m["terms"]) for m in selected]
    crown = [v for m in selected if (v := crown_term(m)) is not None]
    differences = [(total(m, 3)-total(f, 3))/PANEL for m, f in pairs]
    return dict(panels=len(case_rows), failed=failures, fitted=len(selected),
                chosen=Counter(s for m in selected for s in m["terms"]),
                terms_per_fit=Counter(len(s) for s in sets),
                exact=sum(s == signal for s in sets),
                missing=sum(bool(signal-s) for s in sets),
                extras=sum(bool(s-signal) for s in sets),
                crown_nonzero=sum(abs(b) > 1.96*se for b, se in crown),
                crown_mean=fmean(b for b, se in crown) if crown else None,
                crown_median_se=median(se for b, se in crown) if crown else None,
                pairs=len(pairs), wins=sum(d < -1e-12 for d in differences),
                ties=sum(abs(d) <= 1e-12 for d in differences),
                losses=sum(d > 1e-12 for d in differences),
                excess_brier_change=fmean(differences) if pairs else None,
                selected=calibration([m for m, _ in pairs]), fixed=calibration([f for _, f in pairs]))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    src = p.add_mutually_exclusive_group(required=True)
    src.add_argument("--input", type=Path, help="one JSON line per panel")
    src.add_argument("--console", type=Path, help="named test run with --nocapture")
    p.add_argument("--regenerate", action="store_true", help="check the score, covariance and predictions")
    p.add_argument("--refit-path", action="store_true", help="also refit all candidate models")
    args = p.parse_args()
    data = reconstruct(args.console.read_bytes()) if args.console else args.input.read_bytes()
    rows = read(data)
    print("paired synthetic panels", len(rows), "SHA-256", sha256(data).hexdigest())
    if args.regenerate or args.refit_path:
        from wp05_selection_fit import regenerate
        regenerate(rows, args.refit_path)
    for case in CASES:
        print(case, json.dumps(summary(rows, case), sort_keys=True, allow_nan=False))
    print("Synthetic selection diagnostic. No card, calibration or gate admission.")


if __name__ == "__main__":
    main()
