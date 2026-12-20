"""Exercise the WP-05 release probes on RCH. The worker supplies stdin locally.

The host checks the committed tree receipt, reconstructs the expected requests
and grades the raw answers. Only the worker invokes the built binaries.
"""
from datetime import datetime, timezone
from hashlib import sha256
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


FIT = ("main-dgp", "hurdle-zero", "foil-refused-prod", "foil-bias-testpit", "low-probe",
       "height-probe", "roster-kat", "survival-kat", "cr1-kat", "lineage-717", "truncated-contract-218")
REFUSALS = {"foil-refused-prod": (8, 218), "lineage-717": (3, 717), "truncated-contract-218": (8, 218)}
# Independent b3sum --derive-key FFOREST-SEEDROOT-1 over the §14.8 domain strings.
SEEDS = {
    "main": "40a2e02e1a855d2ff01d6b58e28bddca4afc7ebe56645d0e9fd375641d42aec8",
    "zero": "ba25b37f10eeb91f6b99529e90ae1693549cdd77e088c343646cbcd4164ddcaa",
    "low": "6911f1da2ce75deae85d03b43b2b4c7e1ca3cb9502f6b096825a055befc42b1f",
    "height": "ce2d1756246769941abaf7bb09c92a9d4476b2a8734d588f102dfcd333039b10",
    "mortality": "a6241a51df65501f16b7b90b3c5539f7c3cc8442b279b67f7024acc1bae6bf57",
}
# P-8 of the fixed 60 x 10 x 10 DGP, derived under GATE-GROW-RECOVER-01/v1.
PARAMS = "51e06d5d634b33da57187db01e07696dd7eff53597b6024393b8e4a7690be99d"
ARMS = tuple("arm_" + arm for arm in SEEDS)
REGISTRY = ("register_run_slot", "check_registries")
SUITES = {"fit": FIT, "recover01": ARMS + REGISTRY}
GROUPS = {
    "fit": tuple(s for s in FIT if s != "foil-bias-testpit"),
    "fit_t": ("foil-bias-testpit",),
    "recover01": tuple(s for s in ARMS if s != "arm_zero"),
    "recover01_t": ("arm_zero",),
    "registry": REGISTRY,
}
TARGET = "x86_64-unknown-linux-gnu"
PREFIX = "WP05_RESPONSE "
GATES = Path("registries/gates.toml")
GATE = "GATE-GROW-RECOVER-01"
SEED = """[[gate]]
id = "GATE-GROW-RECOVER-01"
claim = "KnownAnswer"
owner = "14.8"
threshold = "Parameter recovery ≥ 90/100 inside the joint χ²_k 2-SE region, M0"
arms = []
operating_curve = []
""".encode()
ROW = SEED + b'[[gate.runs]]\nmilestone = "M0"\nscope = "fixture-v1"\n'


def require(valid, message):
    if not valid:
        raise ValueError(message)


def parse(text):
    def unique(pairs):
        result = dict(pairs)
        require(len(result) == len(pairs), "duplicate JSON field")
        return result

    def number(value):
        result = float(value)
        require(math.isfinite(result), "non-finite JSON number")
        return result

    return json.loads(text, object_pairs_hook=unique, parse_float=number, parse_constant=number)


def encode(data):
    return json.dumps(data, allow_nan=False, separators=(",", ":"))


def request(step):
    if step == "register_run_slot":
        return ROW
    if step == "check_registries":
        return GATES.read_bytes()
    if step in ARMS:
        return f"--reps 5 --arm {step[4:]}\n".encode()
    return (step + "\n").encode()


def invoke(argv, data=b"", cwd=None):
    proc = subprocess.run(argv, input=data, capture_output=True, cwd=cwd)
    return dict(exit_code=proc.returncode, stdout=proc.stdout.decode(), stderr=proc.stderr.decode())


def slot(binary, data):
    # Set both the process directory and --repo to the disposable fixture.
    with tempfile.TemporaryDirectory(prefix="wp05-slot-") as tmp:
        root = Path(tmp)
        gates = root / GATES
        gates.parent.mkdir()
        header = GATES.read_bytes().split(b"[[gate]]", 1)[0]
        gates.write_bytes(header + SEED)
        row = root / "row.toml"
        row.write_bytes(data)
        cmd = [binary, "gate", "record", GATE, "--register", row, "--repo", root]
        first = invoke(cmd, cwd=root)
        saved = gates.read_bytes()
        repeat = invoke(cmd, cwd=root)
        return dict(**first, repeat=repeat, appended=saved == header + data,
                    unchanged=gates.read_bytes() == saved)


def worker(group, binary):
    binary = Path(binary).resolve(strict=True)
    before = GATES.read_bytes()
    for step in GROUPS[group]:
        payload = request(step)
        if step == "register_run_slot":
            value = slot(binary, payload)
        elif step == "check_registries":
            value = invoke([binary, "check-registries"])
        else:
            value = invoke([binary], payload)
        print(PREFIX + encode(dict(step=step, input_sha256=sha256(payload).hexdigest(), **value)), flush=True)
    require(GATES.read_bytes() == before, "repository registry changed")


def fields(obj, expected):
    require(isinstance(obj, dict) and obj.keys() == set(expected.split()), "wrong response fields")


def real(x):
    require(type(x) in (int, float) and math.isfinite(x), "expected finite number")
    return x


def count(n, lo, hi):
    require(type(n) is int and lo <= n <= hi, f"expected a count in [{lo}, {hi}]")


def check_fit(step, body):
    require(isinstance(body, dict) and body.get("step") == step, "wrong fit step")
    if step == "main-dgp":
        fields(body, "step wg_ok wm_ok w_ok")
        count(body["wg_ok"], 9, 10)
        count(body["wm_ok"], 9, 10)
        count(body["w_ok"], 0, 10)
    elif step in ("low-probe", "height-probe"):
        fields(body, "step recovered")
        count(body["recovered"], 9, 10)
    elif step == "hurdle-zero":
        fields(body, "step pi_hat ddbh_in recovered")
        require(body["recovered"] is True and 0 <= real(body["ddbh_in"]) <= .05, "zero growth recovery")
        require(0 <= real(body["pi_hat"]) <= 1, "hurdle probability")
    elif step == "foil-bias-testpit":
        fields(body, "step mean_positive_ddbh_in")
        require(real(body["mean_positive_ddbh_in"]) >= .15, "positive-only control")
    else:
        expected = {
            "roster-kat": {"T": 50, "V": 3125},
            "survival-kat": {"S": round(.9 ** 7.1, 6)},
            "cr1-kat": {"var": round(4 / 3, 6), "se": round(math.sqrt(4 / 3), 6)},
        }[step]
        fields(body, "step " + " ".join(expected))
        for key, val in expected.items():
            require(real(body[key]) == val, f"wrong {key}")


def digest(s):
    require(isinstance(s, str) and re.fullmatch("[0-9a-f]{64}", s) and int(s, 16), "invalid digest")
    return s


def check_arm(arm, body):
    fields(body, "arm converged dgp_params_digest foil_mean_ddbh_avg k per_coef_within_2se_counts "
           "recovered replicates reps seed_root")
    require(body["arm"] == arm and body["seed_root"] == SEEDS[arm], "arm or seed changed")
    require(body["dgp_params_digest"] == PARAMS, "DGP parameters changed")
    count(body["k"], 7, 7)
    count(body["reps"], 5, 5)
    count(body["converged"], 5, 5)
    foil = body["foil_mean_ddbh_avg"]
    require(real(foil) >= .15 if arm == "zero" else foil is None, "foil in wrong arm or below threshold")
    rows = body["replicates"]
    require(type(rows) is list and len(rows) == 5, "incomplete replicates")
    recovered, totals = 0, [0] * 7
    with_mortality = arm in ("main", "mortality")
    for i, row in enumerate(rows, 1):
        fields(row, "converged growth_receipt_digest mortality_receipt_digest per_coef_within_2se "
              "predicted_ref_ddbh_in recovered rep w w_g w_m")
        count(row["rep"], i, i)
        require(row["converged"] is True, "non-converged replicate")
        digest(row["growth_receipt_digest"])
        if with_mortality:
            digest(row["mortality_receipt_digest"])
        else:
            require(row["mortality_receipt_digest"] is None, "unexpected mortality receipt")
        w, g, m = (real(row[k]) for k in ("w", "w_g", "w_m"))
        require(g >= 0 and m >= 0 and w == g + m, "inconsistent joint statistic")
        require(with_mortality or m == 0, "unexpected mortality statistic")
        predicted = real(row["predicted_ref_ddbh_in"])
        if arm == "zero":
            require(g == 0, "unexpected hurdle statistic")
            success = predicted <= .05
        elif with_mortality:
            success = w <= 14.3371  # For mortality this is diagnostic only.
        else:
            success = g <= 9.7156
        require(row["recovered"] is success, "recovery rule mismatch")
        recovered += success
        hits = row["per_coef_within_2se"]
        require(isinstance(hits, list) and len(hits) == 7 and all(type(x) is bool for x in hits),
                "coefficient flags")
        require(with_mortality or not any(hits[4:]), "unfitted mortality coefficients")
        require(arm != "zero" or not any(hits), "unfitted hurdle coefficients")
        totals = [n + x for n, x in zip(totals, hits)]
    count(body["recovered"], recovered, recovered)
    counts = body["per_coef_within_2se_counts"]
    require(counts == totals and all(type(x) is int for x in counts), "coefficient totals")


def check_registries(out):
    """Match xtask::registries::report, including any pending §36 gates."""
    lines = out.splitlines()
    require(lines and out.endswith("\n"), "missing registry summary")
    gates = set()
    for line in lines[:-1]:
        row = re.fullmatch(r"pending (GATE-[A-Za-z0-9<>_-]+) (?:M[0-9]+|—)", line)
        require(row and row[1] not in gates, "unexpected or duplicate pending gate")
        gates.add(row[1])
    result = re.fullmatch(
        r"check-registries: ok: [0-9]+ App\. H\.1 rows, [0-9]+ register lines, "
        r"[0-9]+ gate rows \(([0-9]+) §36 gates pending\)"
        r"(?:; asks: ([0-9]+) expected, ([0-9]+) present, ([0-9]+) omitted, ([0-9]+) extra)?",
        lines[-1])
    require(result and int(result[1]) == len(gates), "registry summary or pending count mismatch")
    if result[2] is not None:
        expected, present, omitted, extra = map(int, result.groups()[1:])
        require(expected + extra == present + omitted, "registry ask totals disagree")


def validate(step, response):
    extra = " repeat appended unchanged" if step == "register_run_slot" else ""
    fields(response, "step input_sha256 exit_code stdout stderr" + extra)
    require(response["step"] == step, "wrong step")
    require(response["input_sha256"] == sha256(request(step)).hexdigest(), "wrong input")
    rc = response["exit_code"]
    out, err = response["stdout"], response["stderr"]
    require(type(rc) is int and isinstance(out, str) and isinstance(err, str), "malformed process result")
    if step in REFUSALS:
        code, refusal = REFUSALS[step]
        require(rc == code and not out and re.fullmatch(rf"FFOREST-REF-{refusal} [^\n]+\n?", err),
                "wrong refusal or exit")
        return
    require(rc == 0 and not err, f"unexpected exit or stderr for {step}")
    if step == "register_run_slot":
        require(f"{GATE} slots appended: (M0, fixture-v1)" in out and response["appended"] is True,
                "slot not appended")
        repeat = response["repeat"]
        fields(repeat, "exit_code stdout stderr")
        require(repeat["exit_code"] == 8 and not repeat["stdout"] and
                re.search(r"\bFFOREST-REF-240\b", repeat["stderr"]) and response["unchanged"] is True,
                "duplicate slot was not refused cleanly")
    elif step == "check_registries":
        check_registries(out)
    elif step in FIT:
        check_fit(step, parse(out))
    else:
        check_arm(step[4:], parse(out))


def command(group, base):
    runner = f'target.{TARGET}.runner="python3 -BI e2e/wp05_probes.py worker {group}"'
    cargo = ["cargo", "run", "-q", "-j", "2", "--locked", "--target", TARGET, "--config", runner]
    if group == "registry":
        cargo += ["-p", "xtask", "--config", "profile.dev.debug=0", "--config", "profile.dev.incremental=false"]
    else:
        cargo += ["--release", "-p", "fforest-growth", "--example", group.split("_")[0] + "_probe"]
        if group.endswith("_t"):
            cargo += ["--features", "t-layer"]
    return ["rch", "exec", "--require-remote", "--base", base, "--clean-overlay", "--no-overlay", "--", *cargo]


def responses(group, console, base, tree):
    receipts = [line for line in console.splitlines() if line.startswith("[RCH] clean-overlay receipt:")]
    require(len(receipts) == 1 and re.fullmatch(
        rf"\[RCH\] clean-overlay receipt: base={base} overlay-fingerprint=[a-f0-9]{{64}} tree={tree}",
        receipts[0]), "missing or incorrect RCH receipt")
    batch = [parse(line[len(PREFIX):]) for line in console.splitlines() if line.startswith(PREFIX)]
    require(tuple(r["step"] for r in batch) == GROUPS[group], "missing, reordered or extra responses")
    return batch


def git(*args):
    return subprocess.check_output(["git", *args])


def host(suite):
    base = git("rev-parse", "HEAD").decode().strip()
    tree = git("rev-parse", base + "^{tree}").decode().strip()
    for name in ("e2e/wp05_probes.py", str(GATES)):
        require(Path(name).read_bytes() == git("show", base + ":" + name), f"uncommitted changes to {name}")
    path = Path(os.environ.get("E2E_LOG", f"target/e2e/wp05_{suite}.ndjson"))
    path.parent.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(dir=path.parent, prefix=f"wp05-{suite}-"))
    print(f"{base} diagnostics in {root}", file=sys.stderr, flush=True)
    env = dict(os.environ, RCH_REQUIRE_REMOTE="1", RCH_VISIBILITY="summary", RCH_QUEUE_WHEN_BUSY="1")
    rows = {}
    for group in (suite, suite + "_t") + (("registry",) if suite == "recover01" else ()):
        cmd = command(group, base)
        (root / (group + ".argv")).write_text(encode(cmd) + "\n")
        console = root / (group + ".log")
        print(f"Running {group} on RCH", file=sys.stderr, flush=True)
        with console.open("xb") as log:
            proc = subprocess.run(cmd, env=env, stdout=log, stderr=subprocess.STDOUT)
        require(proc.returncode == 0, f"RCH exit {proc.returncode}, see {console}")
        for answer in responses(group, console.read_text(), base, tree):
            step = answer["step"]
            expected = f"exit 0, {step} checks"
            if step in REFUSALS:
                code, refusal = REFUSALS[step]
                expected = f"exit {code}, FFOREST-REF-{refusal}"
            elif step in ARMS:
                expected = "5 converged, per-replicate rule and coefficient counts"
            elif step == "register_run_slot":
                expected = "append M0 fixture-v1, repeat exit 8 FFOREST-REF-240"
            row = dict(ts=datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                       bead="BD-167" if suite == "fit" else "BD-168", base=base, step=step, group=group,
                       input_sha256=sha256(request(step)).hexdigest(), expected=expected,
                       observed=answer, exit_code=answer.get("exit_code"), verdict="pass")
            try:
                validate(step, answer)
            except (KeyError, ValueError, TypeError, OverflowError) as err:
                row.update(verdict="fail", reason=str(err))
                print(step, err, file=sys.stderr)
            rows[step] = row
    report = root / "steps.ndjson"
    report.write_text("".join(encode(rows[s]) + "\n" for s in SUITES[suite]))
    report.replace(path)
    passed = sum(r["verdict"] == "pass" for r in rows.values())
    print(f"{passed}/{len(rows)} passed in {path}", file=sys.stderr)
    return int(passed != len(rows))


if __name__ == "__main__":
    if sys.argv[1:2] == ["worker"] and len(sys.argv) == 4:
        worker(sys.argv[2], sys.argv[3])
    elif len(sys.argv) == 2 and sys.argv[1] in SUITES:
        sys.exit(host(sys.argv[1]))
    else:
        sys.exit("Usage: python3 -BI e2e/wp05_probes.py fit|recover01")
