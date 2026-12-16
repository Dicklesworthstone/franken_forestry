"""Reprice Sim stand payments with the pinned FA library in a separate process.

Run with `rch exec --job -- python3 -I e2e/stand_cash_fa.py`.
Add --contract-controls to check the supplied contract against fa-reference instead.
Uses no account, book, installed FA binary or sibling edits.
"""
from fractions import Fraction
from datetime import datetime, timezone
from math import ceil
from itertools import product
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PIN = "b91345bc593669140b3b748cac98781b3ece8c92"
REMOTE = "https://github.com/Dicklesworthstone/franken_accounting"
TERMS = ROOT / "crates/fforest-cli/examples/forest_stand/stock_terms.json"


def build(root, target, package, example):
    # Keep both Cargo outputs private even on split-storage workers.
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_BUILD_DIR=str(target),
               CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0")
    command = ["cargo", "build", "-j", "2", "--locked", "-p", package, "--example", example]
    if package in ("fa-money", "fa-reference"):
        command += ["--config", 'profile.dev.package."*".opt-level=0']
    subprocess.run(command, cwd=root, env=env, check=True)
    return target / "debug/examples" / example


def export_source(scratch):
    # Fetch the exact Git object. Never build an arbitrary checkout or fall
    # forward to a moving branch if the requested object is unavailable.
    subprocess.run(["git", "init", "-q", "--bare", scratch / "objects"], check=True)
    git = ["git", "--git-dir", scratch / "objects"]
    subprocess.run([*git, "fetch", "--no-tags", "--depth=1", REMOTE, PIN], check=True)
    tree = subprocess.check_output([*git, "rev-parse", PIN + "^{tree}"], text=True).strip()
    if tree != "368682bbdf1024dc279d5e8095302211725dfc11":
        raise ValueError(f"unexpected FA source tree at {PIN}")
    source = scratch / "accounting"
    source.mkdir()
    with tempfile.TemporaryFile() as archive:
        subprocess.run([*git, "archive", PIN], stdout=archive, check=True)
        archive.seek(0)
        subprocess.run(["tar", "-xf", "-"], cwd=source, stdin=archive, check=True)
    for table in ("units.toml", "conversion_laws.toml", "rounding_laws.toml"):
        original = (source / "registries" / table).read_bytes()
        if original != (ROOT / "crates/fforest-core/tests/golden/money" / table).read_bytes():
            raise ValueError(f"FA {table} differs at {PIN}")
    return source, tree


def oracle(scratch, contracts=False):
    export_source(scratch)
    return build_oracle(scratch, contracts)


def build_oracle(scratch, contracts=False):
    source = scratch / "accounting"
    package, example, filename = (("fa-reference", "contract_columns", "columns.rs") if contracts else
                                  ("fa-money", "stand_oracle", "oracle.rs"))
    examples = source / "crates" / package / "examples"
    examples.mkdir(exist_ok=True)
    shutil.copyfile(ROOT / "e2e/stand_cash_fa" / filename, examples / f"{example}.rs")
    return build(source, scratch / "native", package, example)


def price(payment, terms):
    """Exact cents before settlement, derived independently from the activity."""
    item, q = payment["item"], payment["quantity"]
    if item == "Carry":
        return Fraction(-terms["annual_carry_cents_per_acre"])
    if "Removal" in item:
        price = terms["cents_per_ccf"][item["Removal"]["product"]]
        if price != q["cents_per_ccf"]:
            raise ValueError("changed removal quote")
        return Fraction(q["ft3_per_acre"]) * price / 100
    if "Obligation" in item:
        return Fraction(-terms["obligation_cents_per_acre"])
    if item == {"Treatment": "Thin"}:
        return Fraction(-terms["thin_cents_per_acre"])
    if item == {"Treatment": "PlantingDensity"}:
        return -Fraction(q["v"]) * terms["plant_cents_per_tree"]
    raise ValueError(f"unexpected payment {item}")


def verify(binary, terms, payments, opening, report):
    rows = []
    expected = []
    for payment in payments:
        amount = price(payment, terms)
        rows.append(f"{payment['at']} {amount.numerator} {amount.denominator}\n")
        expected.append(f"payment {payment['cents_per_acre']}")
    for row in report["settlements"]:
        expected.append("date " + " ".join(str(row[k]) for k in (
            "at", "outflow_cents", "inflow_cents", "before_receipts_cents", "closing_cents")))
    first = report["first_shortfall_at"]
    need = int(report["required_cents"])
    expected.append(f"end {need} {report['required_if_netted_cents']} {report['ending_cents']} "
                    + ("none" if first is None else str(first)))
    raw = subprocess.check_output([binary, str(opening)], input="".join(rows), text=True)
    if raw.splitlines() != expected or int(report["shortfall_cents"]) != max(0, need - opening):
        raise ValueError(f"FA cash mismatch at reserve {opening}: {raw!r} vs {expected!r}")
    return need


def snapshot(root):
    return {p: hashlib.sha256(p.read_bytes()).digest() for p in root.rglob("*") if p.is_file()}


def fixture_reports(target, case):
    """Run the tiny hand-priced paths through the same library as the CLI."""
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_BUILD_DIR=str(target),
               CARGO_INCREMENTAL="0", CARGO_PROFILE_TEST_DEBUG="0")
    args = (["fforest-cli", "--example", "forest_stand", "--", "a_lost_cent_forces_repair"]
            if case == "held_repair" else ["fforest-market", "--test", case, "--"])
    result = subprocess.check_output(["cargo", "test", "-j", "2", "--locked", "-p", *args,
                                      "--nocapture", "--test-threads=1"], cwd=ROOT, env=env, text=True)
    rows = {}
    for line in result.splitlines():
        if "PROPERTY " in line:
            name, raw = line.split("PROPERTY ", 1)[1].split(" ", 1)
            if name in rows:
                raise ValueError(f"duplicate fixture {name}")
            rows[name] = json.loads(raw)
    if not rows or "0 failed; 0 ignored" not in result:
        raise ValueError(f"no complete {case} test run")
    return rows


def record(log, bead, step, inputs, expected, observed, before, after, exit_code=0, **fields):
    ok = expected == observed and before == after
    row = dict(ts=datetime.now(timezone.utc).isoformat(), bead="ff-wp-05-5uf." + bead,
               step=step, input_sha256=hashlib.sha256(inputs).hexdigest(),
               expected=expected, observed=observed, before=before, after=after,
               verdict="pass" if ok else "fail", exit_code=exit_code,
               reason=None if ok else "cash, assignment or store mismatch", **fields)
    print(json.dumps(row, sort_keys=True), file=log, flush=True)
    if not ok:
        raise ValueError(f"{step} failed, see {log.name}")


def store_digest(root):
    state = snapshot(root)
    return hashlib.sha256(b"".join(str(p.relative_to(root)).encode() + state[p]
                                   for p in sorted(state))).hexdigest()


def compact(doc):
    return json.dumps(doc, sort_keys=True, separators=(",", ":")).encode()


def settlement_cut(exe, root):
    """Independent publication index and two manual historical samples."""
    store = root / "stand"
    subprocess.run([exe, store], check=True, stdout=subprocess.PIPE)
    before = store_digest(store)
    common = dict(scope="Sim", fa_revision=PIN, fa_unit="USD@v0")
    identity = dict(authority="sim-publisher", population="crew-jobs")

    def published(occurrence, visible, amount, previous=None, region="north"):
        row = None if amount is None else dict(id=occurrence, kind="thin", amount=amount, acres=1)
        source = dict(visible_at=visible, effective_at=2, occurrence=occurrence, work="job-"+occurrence,
                      geography=region, previous=previous and previous["sha256"], row=row)
        return dict(source=source, sha256=hashlib.sha256(compact(source)).hexdigest())

    a = published("a", 4, "-70.00 USD")
    b = published("b", 5, "-90.00 USD")
    outside = published("c", 4, "-50.00 USD", region="south")
    change = published("a", 9, "-60.00 USD", a)
    void = published("b", 10, None, b)
    early = [a, b, outside]
    all_rows = early + [change, void]
    snapshot_path, rules_path = root / "snapshot.json", root / "rules.json"
    sample_path = root / "sample.json"
    out = ROOT / "e2e/logs/settlement_cut.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)

    def prepare(rows, cut):
        snapshot_path.write_bytes(compact(dict(**common, **identity, publications=rows)))
        return subprocess.check_output([exe, "--prepare-settlements", snapshot_path, rules_path, str(cut)])

    def feedback(sample):
        sample_path.write_bytes(compact(sample))
        return subprocess.check_output([exe, "--value", store, TERMS, "--settlement-feedback",
                                        sample_path, "6000"])

    history = {}
    with out.open("w") as log:
        for cut, rows, selected, rate, counts in [
                (5, early, [a, b], 8000, dict(included=2, other_geography=1)),
                (10, all_rows, [change], 6000, dict(included=1, void=1, other_geography=1))]:
            index = sorted(r["sha256"] for r in rows)
            rules = dict(**identity, scope="Sim", kind="thin", unit="acres", geography="north",
                         product=None, cutoff=cut, index_sha256=hashlib.sha256(compact(index)).hexdigest())
            rules["from"] = 1
            rules_path.write_bytes(compact(rules))
            raw = prepare(rows, cut)
            if raw != prepare([*reversed(all_rows), a], cut) or raw != prepare(all_rows, cut):
                raise ValueError("later evidence, redelivery or reordering changed a frozen result")
            report = json.loads(raw)
            manual = dict(**common, rows=[r["source"]["row"] for r in selected])
            history[cut] = (dict(**common, **identity, publications=all_rows), rules, manual)
            valued = feedback(report["settlements"])
            if valued != feedback(manual):
                raise ValueError("prepared evidence differs from hand-selected rates or decision")
            expected = [rate, counts, [r["sha256"] for r in selected],
                        hashlib.sha256(compact(manual)).hexdigest(), 3, len(selected)]
            observed = [int(json.loads(valued)["pools"][0]["new_rate_cents"]), report["counts"],
                        [r["revision"] for r in report["coverage"] if r["reason"] == "included"],
                        report["settlements_sha256"], report["occurrences"], report["selected"]]
            record(log, "34", f"cut_{cut}", compact(rules), expected, observed, before,
                   store_digest(store), source_cut=cut, coverage=report["coverage"])
        # Remove one void without changing the independent witness.
        snapshot_path.write_bytes(compact(dict(**common, **identity, publications=all_rows[:-1])))
        refused = subprocess.run([exe, "--prepare-settlements", snapshot_path, rules_path, "10"],
                                 capture_output=True)
        record(log, "34", "missing_void", snapshot_path.read_bytes()+rules_path.read_bytes(),
               [1, True, True], [refused.returncode, not refused.stdout,
               b"incomplete or changed publication index" in refused.stderr], before,
               store_digest(store), source_cut=10, refusal="incomplete publication index",
               exit_code=refused.returncode)
    if len(out.read_text().splitlines()) != 3:
        raise ValueError("incomplete cutoff verification")
    print("SETTLEMENT CUT PASS 3/3, 8000 -> 6000 cents per acre, missing void refused")
    return history


def cost_variance(exe, root):
    """A January sale collected in February can no longer pay a February bill."""
    jan = 1769817600000000  # 2026-01-31 UTC
    day = 86400000000
    feb, paid, updated = jan+day, jan+2*day, jan+3*day
    identity = dict(scope="Sim", authority="sim-publisher", population="work")
    basis = dict(**identity, fa_revision=PIN, fa_unit="USD@v0")

    def payment(key, quantity, amount):
        fields = (dict(kind="thin", acres=quantity) if amount < 0 else
                  dict(kind="stumpage", product="Sawlog", ft3=quantity))
        return dict(id=key, amount=("-" if amount < 0 else "")+f"0.{abs(amount):02d} USD", **fields)

    def revision(when, qty, amount, previous=None):
        key = "bill" if amount < 0 else "sale"
        source = dict(visible_at=when, effective_at=feb if amount < 0 else paid, occurrence=key,
                      work=key, geography="north", previous=previous and previous["sha256"],
                      row=payment(key, qty, amount))
        return dict(source=source, sha256=hashlib.sha256(compact(source)).hexdigest())

    forecast = dict(**basis, geography="north", cutoff=jan-day, opening_cents=0, floor_cents=0,
                    lines=[dict(at=jan, row=payment("logs", 2, 20), occurrences=["sale"]),
                           dict(at=feb, row=payment("crew", 2, -20), occurrences=["bill"])])
    a, b = revision(paid, 2, 20), revision(feb, 2, -20)
    later = [revision(updated, 3, 36, a), revision(updated, 3, -36, b)]
    first, full = [a, b], [a, b, *later]
    f, s, r = [root / (k+".json") for k in ("forecast", "snapshot", "policy")]
    f.write_bytes(compact(forecast))
    out = ROOT / "e2e/logs/cost_variance.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w") as log:
        for cut, rows, amount in [(paid, first, 20), (updated, full, 36)]:
            pin = hashlib.sha256(compact(sorted(p["sha256"] for p in rows))).hexdigest()
            groups = [dict(**identity, geography="north", kind=kind, product=product_name,
                           unit=unit, cutoff=cut, index_sha256=pin, **{"from": jan})
                      for kind, product_name, unit in [("thin", None, "acres"),
                                                       ("stumpage", "Sawlog", "ft3")]]
            r.write_bytes(compact(dict(forecast_sha256=hashlib.sha256(compact(forecast)).hexdigest(),
                                       rules=groups)))
            cmd = [exe, "--settlement-variance", f, s, r, str(cut)]
            s.write_bytes(compact(dict(**basis, publications=rows)))
            raw = subprocess.check_output(cmd)
            s.write_bytes(compact(dict(**basis, publications=full[::-1])))
            before = store_digest(root)
            if raw != subprocess.check_output(cmd) or raw != subprocess.check_output(cmd):
                raise ValueError("later publication changed a forecast replay")
            result = json.loads(raw)
            changes = {}
            for job in result["jobs"]:
                changes[job["forecast_id"]] = [int(job["components"][k+"_cents"]) for k in
                                              ("exposure", "rate", "interaction", "rounding", "change")]
            delta = [10, 4, 2, 0, 16] if amount == 36 else [0]*5
            expected = [True, dict(logs=delta, crew=[-n for n in delta]), 0, 0, 0, amount, feb,
                        [[jan, 20, 0, -amount], [feb, -20, -amount, 0], [paid, 0, amount, amount]]]
            observed = [result["complete"], changes, int(result["total_change_cents"]),
                        int(result["timing_cents"]), int(result["forecast_cash"]["required_cents"]),
                        int(result["observed_cash"]["required_cents"]), result["observed_cash"]["first_gap_at"],
                        [[d["at"], int(d["forecast_cents"]), int(d["actual_cents"]), int(d["timing_cents"])]
                         for d in result["dates"]]]
            record(log, "38", f"amount_{amount}", f.read_bytes()+s.read_bytes()+r.read_bytes(),
                   expected, observed, before, store_digest(root), source_cut=cut,
                   settlements=result["observed_cash"]["settlements"], dates=result["dates"])
    if len(out.read_text().splitlines()) != 2:
        raise ValueError("incomplete cost variance verification")
    print("COST VARIANCE PASS 2/2, opposite 16-cent changes and zero-sum timing across month end")


def saved_property(exe, root):
    store = root / "ownership"
    subprocess.run([exe, store, "--two-stands"], check=True, stdout=subprocess.PIPE)
    before = store_digest(store)
    names = json.loads((store / "example.json").read_bytes())
    thin, hold = names["regime"], names["unthinned"]["regime"]
    terms = json.loads(TERMS.read_bytes())
    terms["cents_per_ccf"] = {k: 2 * n for k, n in terms["cents_per_ccf"].items()}
    terms_file = root / "sale.json"
    terms_file.write_text(json.dumps(terms, sort_keys=True, separators=(",", ":")))
    cmd = [exe, "--compare-ownership", store, terms_file, "2y", thin, hold, "--annual-cap-ft3", "300"]
    plain = json.loads(subprocess.check_output(cmd))
    choices = plain["harvest_plan"]["selected"]["assignments"]
    if [c["regime"] for c in choices] != [thin, hold]:
        raise ValueError("expected a mixed physical plan")
    return store, before, thin, hold, cmd, plain


def property_funding(exe, root):
    """Compare a manual bill with the independently pinned sample on disk."""
    store, before, thin, hold, cmd, plain = saved_property(exe, root)
    snap = TERMS.with_name("crew_snapshot.json")
    rules = TERMS.with_name("crew_rules.json")
    budget = root / "funding.json"
    prepared, manual = root / "prepared.json", root / "manual.json"
    raw = subprocess.check_output([exe, "--prepare-settlements", snap, rules, "5"])
    prepared.write_bytes(raw)
    rows = dict(scope="Sim", fa_revision=PIN, fa_unit="USD@v0",
                rows=[dict(acres=1, amount="-90.00 USD", id="crew-1", kind="thin")])
    manual.write_bytes(compact(rows))
    original = subprocess.check_output(cmd)
    source = ["--settlement-source", snap, rules, "5"]
    funded = ["--property-funding", budget]
    observed = ["--settlement-feedback", prepared, *source]
    witness = dict(mode="prepared", cutoff=5,
                   index_sha256=json.loads(rules.read_bytes())["index_sha256"],
                   rules_sha256=hashlib.sha256(rules.read_bytes().strip()).hexdigest(),
                   settlements_sha256=hashlib.sha256(manual.read_bytes()).hexdigest())
    out = ROOT / "e2e/logs/property_funding.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)

    def run(args, error=None):
        inputs = snapshot(root)
        result = subprocess.run(args, capture_output=True, cwd=root)
        if inputs != snapshot(root):
            raise ValueError("comparison wrote to the fixture directory")
        if error is not None:
            return [result.returncode, not result.stdout, error in result.stderr], result
        result.check_returncode()
        return result.stdout

    def funds(n):
        budget.write_bytes(compact(dict(version=1, scope="Sim property", unit="USD@v0",
                                        opening_cents=n, floor_cents=100)))

    def regimes(plan):
        return [a["regime"] for a in plan["selected"]["assignments"]]

    with out.open("w") as log:
        help_text = run([exe, "--help"])
        syntax = b"--settlement-feedback PREPARED.json --settlement-source SNAPSHOT.json RULES.json CUTOFF_US --annual-cap-ft3 N [--flow-ft3 YEAR PRODUCT MIN MAX]... --property-funding FILE"
        record(log, "37", "help", syntax, [True, True, True],
               [syntax in help_text, help_text == run([exe, "-h"]),
                b"--cash-reserve CENTS_AC" in help_text], before, store_digest(store))
        for opening, status, first, revised in [(3000, "retained", thin, thin),
                                                (1880, "forced_repair", thin, hold),
                                                (1879, "retained", hold, hold)]:
            funds(opening)
            args = [*cmd[:7], *observed, *cmd[7:], *funded]
            direct = [*cmd[:7], "--settlement-feedback", manual, *cmd[7:], *funded]
            bound, hand = run(args), run(direct)
            verified, selected = json.loads(bound), json.loads(hand)
            provenance = verified.pop("settlement_source")
            label = selected.pop("settlement_source")
            change = verified["settlement_feedback"]
            choice = change["updated_funded_harvest"]["plan"]
            held = change["held"]
            expected = [True]*4 + [witness, {"mode": "caller_selected"}, status, [first, hold],
                                   [revised, hold], opening == 1880, None if opening == 1880 else "0"]
            actual = [bound == run(args), hand == run(direct), verified == selected,
                      verified["harvest_plan"] == plain["harvest_plan"], provenance, label,
                      change["status"], regimes(verified["funded_harvest"]["plan"]), regimes(choice),
                      held["cash"]["first_gap_at"] is not None, change["replanning_gain_cents"]]
            record(log, "37", f"crew_{opening}", before.encode()+cmd[3].read_bytes()+raw+budget.read_bytes(),
                   expected, actual, before, store_digest(store), source_cut=verified["evidence_cut"],
                   assignment=choice["selected"]["assignments"], cash=held["cash"],
                   additional_opening_cents=held["additional_opening_cents"])
        bad_flow = ["--flow-ft3", "0", "Sawlog", "1", "200", "--flow-ft3", "0", "ChipNSaw", "0", "300"]
        blocked = json.loads(run([*cmd[:7], *observed, *cmd[7:], *bad_flow, *funded]))
        change = blocked["settlement_feedback"]
        record(log, "37", "impossible_minimum", compact(bad_flow), ["still_blocked", None, None, None],
               [change["status"], blocked["funded_harvest"]["plan"]["selected"],
                change["updated_funded_harvest"]["plan"]["selected"], change["replanning_gain_cents"]],
               before, store_digest(store), source_cut=blocked["evidence_cut"])

        def refuse(step, argv, message):
            actual, result = run(argv, message)
            inputs = compact([str(x) for x in argv[1:]]) + prepared.read_bytes() + budget.read_bytes()
            record(log, "37", step, inputs, [1, True, True], actual, before, store_digest(store),
                   source_cut=plain["evidence_cut"], exit_code=result.returncode,
                   refusal=result.stderr.decode().strip().replace(str(root), "<fixture>"))

        refuse("double_funding", [*args, *funded], b"--flow-ft3")
        refuse("unfunded_source", args[:-2], b"--property-funding")
        refuse("wrong_cut", [*cmd[:7], *observed[:-1], "4", *cmd[7:], *funded], b"cutoff")
        for step in ["forged_index", "forged_coverage", "forged_amount"]:
            forged = json.loads(raw)
            if step == "forged_index":
                forged["index_sha256"] = "0"*64
            elif step == "forged_coverage":
                forged["coverage"] = []
            else:
                forged["settlements"]["rows"][0]["amount"] = "-1.00 USD"
                forged["settlements_sha256"] = hashlib.sha256(compact(forged["settlements"])).hexdigest()
            prepared.write_bytes(compact(forged))
            refuse(step, args, b"prepared report does not match")
        alt_rules = root / "rules.json"
        for step, changes, error in [
                ("no_support", dict(geography="south"), b"no comparable settlements"),
                ("future_cut", dict(cutoff=2208988800000000), b"exceeds the inventory cut")]:
            policy = dict(json.loads(rules.read_bytes()), **changes)
            alt_rules.write_bytes(compact(policy))
            at = str(policy["cutoff"])
            prepared.write_bytes(run([exe, "--prepare-settlements", snap, alt_rules, at]))
            refuse(step, [*cmd[:7], *observed[:-2], alt_rules, at, *cmd[7:], *funded], error)
        prepared.write_bytes(raw)
        budget.write_bytes(budget.read_bytes().replace(b"Sim property", b"Sim per acre"))
        refuse("wrong_scope", args, b"Sim property funding")
        record(log, "37", "remove_funding", original, [True, True],
               [run(cmd) == original, json.loads(run(cmd)) == plain], before, store_digest(store),
               source_cut=plain["evidence_cut"])
    if len(out.read_text().splitlines()) != 15:
        raise ValueError("incomplete property decision verification")
    print("PROPERTY FUNDING PASS 15/15, verified vs manual, binding cent, product constraints and refusals")


def held_repair(exe, root):
    store, before, thin, hold, cmd, _ = saved_property(exe, root)
    outputs = fixture_reports(exe.parents[2], "held_repair")
    out = ROOT / "e2e/logs/held_repair.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)
    steps = {"lost_cent": (0, 99, 0), "restored": (1, 99, 0), "unchanged": (0, 100, 0),
             "no_replacement": (0, 99, 1), "impossible": (0, 99, 160), "tie": (0, 0, 0)}
    if outputs.keys() != steps.keys() | {"same_day", "newly_feasible", "limit"}:
        raise ValueError("incomplete repricing controls")

    def feasible(opening, sale, minimum):
        # Enumerate X, Y, both and idle for the exact one-acre control.
        return [(sale*x + 51*y, x, y) for x, y in product([True, False], repeat=2)
                if opening + sale*x >= 100*y and 151*y >= minimum]

    with out.open("w") as log:
        for step, (opening, sale, minimum) in steps.items():
            old = max(feasible(opening, 100, minimum), default=None)
            revised = feasible(opening, sale, minimum)
            new = max(revised, default=None)
            held = sale+51 if old else None
            if not old:
                status, gain = "still_blocked", None
            elif not new:
                status, gain = "no_funded_replacement", None
            elif opening + sale < 100:
                status, gain = "forced_repair", None
            else:
                status, gain = "retained", 0
            report, prior = outputs[step]["change"], outputs[step]["before"]
            fixed = report["held"]
            choice = report["updated_funded_harvest"]["plan"]["selected"]
            top_up = max(0, 100-sale-opening) if old else None
            at = int(datetime(2028, 1, 1, tzinfo=timezone.utc).timestamp())*1_000_000
            expected = [old and old[0], held, new and new[0], status, gain, top_up,
                        at if top_up else None, new and list(new[1:])]
            g = report["replanning_gain_cents"]
            observed = [int(prior) if prior is not None else None, fixed and int(fixed["pv_cents"]),
                        choice and int(choice["pv_cents"]), report["status"], int(g) if g else None,
                        fixed and int(fixed["additional_opening_cents"]), fixed and fixed["cash"]["first_gap_at"],
                        choice and [a["regime"] == "d9"*32 for a in choice["assignments"]]]
            record(log, "36", step, compact(steps[step]), expected, observed, before, store_digest(store),
                   source_cut="d6"*32, alternatives=revised, held=fixed, assignment=choice and choice["assignments"])
        same = outputs["same_day"]
        newly = outputs["newly_feasible"]
        record(log, "36", "controls", compact([100, 99, 151]), [100, True, "newly_feasible", None, None],
               [int(same["required_cents"]), "search limit" in outputs["limit"], newly["status"],
                newly["held"], newly["replanning_gain_cents"]], before, store_digest(store),
               source_cut=same["source_cut"], settlements=same["settlements"], refusal=outputs["limit"])
        # At a generous budget, the independent physical replan must agree.
        sample = TERMS.with_name("settlements.json")
        budget = TERMS.with_name("funding.json")
        args = [*cmd[:3], TERMS, *cmd[4:7], "--settlement-feedback", sample, *cmd[7:]]
        plain = json.loads(subprocess.check_output(args))["settlement_feedback"]
        raw = subprocess.check_output([*args, "--property-funding", budget])
        doc = json.loads(raw)
        change = doc["settlement_feedback"]
        winner = change["updated_funded_harvest"]["plan"]["selected"]
        if int(plain["effect"]["replanning_gain_cents"]) <= 0:
            raise ValueError("optional improvement control must have a benefit")
        record(log, "36", "optional", sample.read_bytes()+budget.read_bytes()+before.encode(),
               ["optional_change", plain["effect"]["replanning_gain_cents"],
                plain["updated_harvest_plan"]["selected"]["pv_cents"], [thin, hold]],
               [change["status"], change["replanning_gain_cents"], winner["pv_cents"],
                [a["regime"] for a in winner["assignments"]]], before, store_digest(store),
               source_cut=doc["evidence_cut"], held=change["held"], assignment=winner["assignments"])
    if len(out.read_text().splitlines()) != 8:
        raise ValueError("incomplete repricing replay")
    print("HELD REPAIR PASS 8/8, forced, retained, optional, newly feasible, blocked and exhausted")
    return outputs


def opening_range(exe, root):
    """Every boundary must survive a fresh point solve with the same saved cut."""
    store, before, thin, hold, cmd, plain = saved_property(exe, root)
    snap, rules = TERMS.with_name("crew_snapshot.json"), TERMS.with_name("crew_rules.json")
    prepared, budget = root / "prepared.json", root / "funding.json"
    prepared.write_bytes(subprocess.check_output([exe, "--prepare-settlements", snap, rules, "5"]))
    source = ["--settlement-feedback", prepared, "--settlement-source", snap, rules, "5"]
    args = [*cmd[:7], *source, *cmd[7:], "--property-funding", budget]
    option = ["--opening-range-cents", "0", "3000"]
    out = ROOT / "e2e/logs/opening_range.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)

    def funds(n):
        budget.write_bytes(compact(dict(version=1, unit="USD@v0", scope="Sim property",
                                        opening_cents=n, floor_cents=100)))

    def run(argv):
        inputs = snapshot(root)
        result = subprocess.run(argv, capture_output=True, cwd=root)
        if inputs != snapshot(root):
            raise ValueError("opening comparison changed a saved input")
        return result

    def reports(doc):
        return doc["funded_harvest"], doc["settlement_feedback"]["updated_funded_harvest"]

    funds(1880)
    raw = run([*args, *option])
    raw.check_returncode()
    doc = json.loads(raw.stdout)
    ranges = [report.pop("opening_range") for report in reports(doc)]
    data = before.encode()+cmd[3].read_bytes()+prepared.read_bytes()+budget.read_bytes()+compact(option)
    with out.open("w") as log:
        def check(step, expected, observed, inputs=data, code=0, **fields):
            record(log, "40", step, inputs, expected, observed, before, store_digest(store),
                   source_cut=plain["evidence_cut"], exit_code=code, **fields)

        original = json.loads(subprocess.check_output(args))
        single = json.loads(subprocess.check_output([*cmd, "--property-funding", budget, *option]))
        repeat = run([*args, *option])
        repeat.check_returncode()
        check("repeat", [True]*3, [doc == original, repeat.stdout == raw.stdout,
                                   single["funded_harvest"]["opening_range"] == ranges[0]])
        for name, bands, need in zip(("original", "crew"), ranges, (1880, 2102)):
            intervals = [[int(b["first_cents"]), int(b["last_cents"]),
                          [a["regime"] for a in b["assignments"]]] for b in bands]
            check(name, [[0, 1167, []], [1168, need-1, [hold, hold]], [need, 3000, [thin, hold]]],
                  intervals, bands=bands)
        for opening in (0, 1167, 1168, 1879, 1880, 2101, 2102, 3000):
            funds(opening)
            point = run(args)
            point.check_returncode()
            expected, observed = [], []
            for report, bands in zip(reports(json.loads(point.stdout)), ranges):
                winner = report["plan"]["selected"]
                expected.append([winner["pv_cents"], winner["assignments"]] if winner else [None, []])
                band, = [b for b in bands if int(b["first_cents"]) <= opening <= int(b["last_cents"])]
                observed.append([band["pv_cents"], band["assignments"]])
            check(f"opening_{opening}", expected, observed, data+budget.read_bytes())
        for name, argv, message in [
                ("reversed", [*args, option[0], "3", "2"], b"above its end"),
                ("negative", [*args, option[0], "-1", "1"], b"invalid opening cents"),
                ("missing_floor", [*cmd, *option], b"--property-funding")]:
            refusal = run(argv)
            check(name, [1, True, True], [refusal.returncode, not refusal.stdout, message in refusal.stderr],
                  data+compact([str(x) for x in argv[1:]]), refusal.returncode)
    if len(out.read_text().splitlines()) != 14:
        raise ValueError("incomplete opening comparison")
    print("OPENING RANGE PASS 14/14, 16 point decisions across original and verified crew terms")


def funded_capacity(exe, root):
    """Check both sides of all physical breakpoints before and after a frozen bill."""
    store, before, thin, hold, cmd, plain = saved_property(exe, root)
    snap, rules = TERMS.with_name("crew_snapshot.json"), TERMS.with_name("crew_rules.json")
    prepared, budget = root / "prepared.json", root / "funding.json"
    prepared.write_bytes(subprocess.check_output([exe, "--prepare-settlements", snap, rules, "5"]))
    source = ["--settlement-feedback", prepared, "--settlement-source", snap, rules, "5"]
    span = ["--capacity-range-ft3", "0", "1000"]
    opening_range = ["--opening-range-cents", "0", "3000"]
    out = ROOT / "e2e/logs/funded_capacity.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)

    def run(options, feedback=source, extra=(), refusal=False):
        saved = snapshot(root)
        result = subprocess.run([*cmd[:7], *feedback, *options, "--property-funding", budget, *extra],
                                cwd=root, capture_output=True)
        if saved != snapshot(root):
            raise ValueError("capacity comparison changed saved inputs")
        if refusal:
            return result
        result.check_returncode()
        return json.loads(result.stdout)

    def reports(doc):
        return doc["funded_harvest"], doc["settlement_feedback"]["updated_funded_harvest"]

    def band_at(rows, n):
        row, = [b for b in rows if int(b["first_ft3"]) <= n <= int(b["last_ft3"])]
        return [row["pv_cents"], row["assignments"], row["required_cents"]]

    with out.open("w") as log:
        def check(step, expected, observed, code=0, **fields):
            data = before.encode()+cmd[3].read_bytes()+prepared.read_bytes()+budget.read_bytes()+step.encode()
            record(log, "41", step, data, expected, observed, before, store_digest(store),
                   source_cut=plain["evidence_cut"], exit_code=code, **fields)

        physical = json.loads(subprocess.check_output([*cmd[:7], *span]))
        for opening in (1880, 10000):
            budget.write_bytes(compact(dict(version=1, unit="USD@v0", scope="Sim property",
                                            opening_cents=opening, floor_cents=100)))
            doc = run(span, extra=opening_range)
            original = doc["funded_harvest"]
            bands = [r["capacity_range"] for r in reports(doc)]
            point = run(["--annual-cap-ft3", "1000"], extra=opening_range)
            check(f"replay_{opening}", [True]*5, [
                doc == run(span, extra=opening_range),
                all(doc[k] == v for k, v in physical.items()),
                original == run(span, feedback=[], extra=opening_range)["funded_harvest"],
                all(all(r[k] == v for k, v in p.items()) for r, p in zip(reports(doc), reports(point))),
                doc["settlement_source"] == point["settlement_source"]], bands=bands)
            for cap in (0, 216, 217, 300, 665, 666, 881, 882, 1000):
                single = run(["--annual-cap-ft3", str(cap)])
                expected = []
                for report in reports(single):
                    winner = report["plan"]["selected"]
                    expected.append([winner["pv_cents"], winner["assignments"],
                                     report["cash"]["required_cents"]] if winner else [None, [], None])
                check(f"opening_{opening}_cap_{cap}", expected, [band_at(rows, cap) for rows in bands])
            if opening == 1880:
                check("crew_shift", [[thin, hold], [hold, hold]],
                      [[a["regime"] for a in band_at(rows, 300)[1]] for rows in bands])
            else:
                check("ample_funds", [(0, 216), (217, 665), (666, 881), (882, 1000)],
                      [(int(b["first_ft3"]), int(b["last_ft3"])) for b in bands[0]])
        blocked = run([*span, "--flow-ft3", "0", "Sawlog", "1", "200"])
        check("product_floor", [[None, [], None]]*2,
              [band_at(r["capacity_range"], 0) for r in reports(blocked)])
        for step, options, why in [
                ("reversed", [span[0], "12", "11"], b"reversed harvest capacity"),
                ("negative", [span[0], "-1", "10"], b"invalid whole cubic feet"),
                ("two_caps", [*span, *cmd[7:]], b"--flow-ft3")]:
            bad = run(options, refusal=True)
            check(step, [1, True, True], [bad.returncode, not bad.stdout, why in bad.stderr], bad.returncode)
    if len(out.read_text().splitlines()) != 26:
        raise ValueError("incomplete funded capacity run")
    print("FUNDED CAPACITY PASS 26/26, 36 point decisions under original and verified crew terms")


def funded_search(exe, root):
    """Enumerate signed prefixes directly. No adjusted capacities in this oracle."""
    store, before, thin, hold, cmd, plain = saved_property(exe, root)
    runs = fixture_reports(exe.parents[2], "funded_search")
    acre = Fraction(316160658, 78125)
    area = Fraction(40468564, 10000) / acre
    out = ROOT / "e2e/logs/funded_search.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)
    main = [(0, 8, 1, 18), (0, 4, 1, 11)]
    cases = {"four": (4, 18, 0, main), "three": (3, 18, 0, main),
             "eight": (8, 18, 0, main), "minimum": (4, 18, 11, main),
             "prior": (4, 20, 0, [(0, 4, 1, 8), (2, 4, 3, 11)]),
             "together": (4, 20, 0, [(0, 4, 2, 8), (2, 4, 3, 11)])}
    if runs.keys() != cases.keys():
        raise ValueError("missing funded search outcome")
    with out.open("w") as log:
        for step, (opening, cap, minimum, paths) in cases.items():
            feasible = []
            for bits in product([True, False], repeat=2):
                cash, valid = opening, True
                for year in range(4):
                    active = [p for p, chosen in zip(paths, bits) if chosen]
                    cash -= sum(n*area for t, n, _, _ in active if t == year)
                    volume = sum(q*area for _, _, t, q in active if t == year)
                    valid &= cash >= 0 and volume <= cap and (year != 1 or volume >= minimum)
                    cash += volume
                if valid:
                    feasible.append((cash-opening, bits))
            expected = None
            if feasible:
                pv, bits = max(feasible)
                expected = [round(pv), list(bits), True]
            got = runs[step]
            observed = None
            if got["assignment"] is not None:
                observed = [int(got["pv"]), [a["regime"] == "d9"*32 for a in got["assignment"]],
                            got["cash"]["funded"]]
            elif got["cash"] is not None or got["pv"] is not None:
                raise ValueError("fabricated infeasible assignment")
            record(log, "35", step, compact(cases[step]), expected, observed, before,
                   store_digest(store), source_cut="d6"*32, search=got,
                   enumerated=[[round(pv), bits] for pv, bits in feasible])
        budget = root / "funding.json"
        for opening, pv in [(99, None), (1879, 121416), (1880, 129591)]:
            budget.write_bytes(compact(dict(version=1, unit="USD@v0", scope="Sim property",
                                            opening_cents=opening, floor_cents=100)))
            args = [*cmd, "--property-funding", budget]
            raw = subprocess.check_output(args)
            if raw != subprocess.check_output(args):
                raise ValueError("funded winner changed across processes")
            doc = json.loads(raw)
            funded = doc.pop("funded_harvest")
            doc.pop("physical_plan_cash")
            if doc != plain:
                raise ValueError("physical baseline changed")
            winner = funded["plan"]["selected"]
            expected = ([pv, [thin if opening == 1880 else hold, hold], True] if pv else
                        ["infeasible_for_offered_pairs", None, True])
            observed = ([int(winner["pv_cents"]), [a["regime"] for a in winner["assignments"]],
                         funded["cash"]["funded"]] if winner else
                        [funded["plan"]["status"], funded["cash"], funded["impossible_at"] is not None])
            record(log, "35", f"saved_{opening}", budget.read_bytes()+before.encode()+cmd[3].read_bytes(),
                   expected, observed, before, store_digest(store), source_cut=doc["evidence_cut"],
                   assignment=winner and winner["assignments"], cash=funded["cash"])
    if len(out.read_text().splitlines()) != 9:
        raise ValueError("incomplete funded search verification")
    print("FUNDED SEARCH PASS 9/9, signed enumeration, product minimum, delayed receipt and saved property")


def pooled_cash(exe, root):
    """Reconstruct the same plan from the unmodified per-acre command output."""
    store, before, thin, hold, cmd, plain = saved_property(exe, root)
    terms_file = cmd[3]
    choices = plain["harvest_plan"]["selected"]["assignments"]
    # Independent acre ratio from the exact SI definition in registries/units.toml.
    acre = Fraction(316160658, 78125)
    flows = {}
    for stand, choice in zip(plain["stands"], choices, strict=True):
        arm = stand["a" if choice["regime"] == thin else "b"]
        if stand["gis_area_cm2"] != 9_000_000 or stand["stand"] != choice["stand"]:
            raise ValueError("unexpected stand or polygon")
        for p in arm["payments"]:
            cents = int(p["cents_per_acre"])
            value = cents * Fraction(900, 1) / acre
            flows.setdefault(p["at"], []).append((choice, p["item"], value))
    low = net_low = balance = 0
    checkpoints = {}
    for at, rows in sorted(flows.items()):
        before_in = balance + sum(min(v, 0) for _, _, v in rows)
        balance = before_in + sum(max(v, 0) for _, _, v in rows)
        low, net_low = min(low, before_in), min(net_low, balance)
        checkpoints[at] = before_in, balance
    floor = 100
    need, net = ceil(floor - low), ceil(floor - net_low)
    if not floor <= net < need:
        raise ValueError("fixture must distinguish intraday ordering")
    budget = root / "funding.json"
    out = ROOT / "e2e/logs/pooled_cash.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)
    def write_spec(n):
        spec = dict(version=1, unit="USD@v0", scope="Sim property", floor_cents=floor, opening_cents=n)
        budget.write_text(json.dumps(spec, sort_keys=True, separators=(",", ":")))
    args = [*cmd, "--property-funding", budget]
    with out.open("w") as log:
        for step, opening in [("netting", net), ("short", need-1), ("funded", need)]:
            write_spec(opening)
            raw = subprocess.check_output(args)
            if raw != subprocess.check_output(args):
                raise ValueError("replay changed across processes")
            replay = json.loads(raw)
            cash = replay.pop("physical_plan_cash")
            funded = replay.pop("funded_harvest")
            if cash["funded"] and (funded["cash"] != cash or
                                   funded["plan"]["selected"]["assignments"] != choices):
                raise ValueError("funded search lost a feasible physical winner")
            if plain != replay or cash["fa_revision"] != PIN or cash["fa_unit"] != "USD@v0":
                raise ValueError("legacy output or cash basis changed")
            den = int(cash["units_per_cent"])
            if den <= 0 or not checkpoints:
                raise ValueError("missing exact funding rows")
            first = next((t for t, (v, _) in checkpoints.items() if opening + v < floor), None)
            expected = [need, net, opening >= need, first, round(opening + balance)]
            observed = [int(cash["required_cents"]), int(cash["required_if_netted_cents"]),
                        cash["funded"], cash["first_gap_at"], int(cash["ending_cents"])]
            for row, (at, (trough, close)) in zip(cash["settlements"], checkpoints.items(), strict=True):
                if (row["at"] != at or int(row["before_receipts_units"]) != (opening + trough)*den
                        or int(row["closing_units"]) != (opening + close)*den):
                    raise ValueError(f"wrong cash prefix at {at}")
                ordered = sorted(flows[at], key=lambda r: r[2] > 0)
                for src, (choice, item, v) in zip(row["sources"], ordered, strict=True):
                    if (any(src[k] != choice[k] for k in choice) or src["item"] != item
                            or int(src["signed_units"]) != v * den):
                        raise ValueError(f"wrong source at {at}")
            record(log, "33", step, terms_file.read_bytes() + budget.read_bytes() + before.encode(),
                   expected, observed, before, store_digest(store), assignment=choices,
                   source_cut=plain["evidence_cut"], opening_cents=opening,
                   settlements=cash["settlements"])
        # The saved treatment fixes its date. For an isolated timing change
        # use two hand-priced paths, each with a four-cent outlay and sale.
        rows = fixture_reports(exe.parents[2], "pooled_cash")
        if set(rows) != {"early", "same_day"}:
            raise ValueError("missing receipt-timing control")
        for step, year, required in [("early", 2027, 5), ("same_day", 2028, 9)]:
            cash = rows[step]
            inputs = dict(opening=5, floor=1, area_cm2=40468564, flows=[
                [2026, -4], [year, 4], [2028, -4], [2029, 4]])
            expected = [required, 5, year == 2027, 5]
            observed = [int(cash["required_cents"]), int(cash["required_if_netted_cents"]),
                        cash["funded"], int(cash["ending_cents"])]
            sources = [s for r in cash["settlements"] for s in r["sources"]]
            ids = sorted({(s["stand"], s["regime"], s["column"]) for s in sources})
            record(log, "33", step, json.dumps(inputs, sort_keys=True).encode(),
                   expected, observed, before, store_digest(store), assignment=ids,
                   source_cut=cash["source_cut"], settlements=cash["settlements"])
    if len(out.read_text().splitlines()) != 5:
        raise ValueError("incomplete property replay")
    print(f"POOLED CASH PASS 5/5, costs first {need}, netted {net}, floor {floor} cents")


def property_plan(exe, root, observed, revised):
    """Apply the same FA amounts to shared physical harvest limits."""
    store = root / "property"
    subprocess.run([exe, store, "--two-stands"], check=True, stdout=subprocess.DEVNULL,
                   env=dict(os.environ, FFOREST_LEDGER_CLOCK_US="1767225601000000",
                            FFOREST_STORAGE_EVIDENCE="ee" * 32))
    before = snapshot(store)
    names = json.loads((store / "example.json").read_bytes())
    thin, hold = names["regime"], names["unthinned"]["regime"]

    def run(file, cap, *limits, sample=None):
        args = [exe, "--compare-ownership", store, file, "2y", thin, hold]
        if sample is not None:
            args += ["--settlement-feedback", sample]
        return json.loads(subprocess.check_output([*args, "--annual-cap-ft3", str(cap), *limits]))

    for cap, limits in [(300, []), (0, []), (300, ["--flow-ft3", "0", "Sawlog", "1", "200"])]:
        baseline = run(TERMS, cap, *limits, sample=observed)
        change = baseline.pop("settlement_feedback")
        new = run(revised, cap, *limits)
        if baseline != run(TERMS, cap, *limits) or change["updated_harvest_plan"] != new["harvest_plan"]:
            raise ValueError("property plan differs from direct comparison")
        old = baseline["harvest_plan"]["selected"]
        chosen = new["harvest_plan"]["selected"]
        effect = change["effect"]
        if limits:
            if not (old is None and chosen is None and effect is None):
                raise ValueError("claimed a benefit from infeasible plans")
        else:
            # The original schedule holds both stands. At 300 ft³ S1 fits
            # and S2 does not. A zero cap must keep both holds.
            desired = [thin if cap else hold, hold]
            gain = int(chosen["pv_cents"]) - int(new["b_pv_cents"])
            if ([r["regime"] for r in old["assignments"]] != [hold, hold]
                    or [r["regime"] for r in chosen["assignments"]] != desired
                    or effect["changed_stands"] != (["S1"] if cap else [])
                    or effect["original_plan_updated_pv_cents"] != new["b_pv_cents"]
                    or effect["rate_change_cents"] != "0"
                    or int(effect["replanning_gain_cents"]) != gain
                    or (gain > 0) != bool(cap)):
                raise ValueError(f"wrong assignment or gain at {cap}: {effect}")
        print("FA-PROPERTY", cap, limits, "before", old and old["pv_cents"],
              "after", chosen and chosen["pv_cents"], "effect", effect)
    if snapshot(store) != before:
        raise ValueError("property store changed")
    print("FA-PROPERTY PASS 3 capacity and product cases, unchanged store")


def feedback(exe, native, store, root, terms):
    """Native FA render -> grouped rates -> both Sim arms -> native cash."""
    samples = dict(scope="Sim", fa_revision=PIN, fa_unit="USD@v0", rows=[])
    expected = {}

    def pool(kind, unit, term, entries, **extra):
        rows = "".join(f"{amount} {qty}\n" for _, amount, qty in entries)
        scale = 100 if unit == "ft3" else 1
        output = subprocess.check_output([native, "--pool", str(scale)], input=rows, text=True)
        *renderings, summary = output.splitlines()
        for (key, _, qty), rendered in zip(entries, renderings, strict=True):
            samples["rows"].append(dict(id=key, kind=kind, amount=rendered, **{unit: qty}, **extra))
        total, rate = summary.split()
        expected[term] = (total, int(rate))

    pool("thin", "acres", "thin_cents_per_acre", [("crew-1", -16000, 2), ("crew-2", -44000, 8)])
    pool("stumpage", "ft3", "cents_per_ccf.ChipNSaw",
         [("load-1", 10000, 100), ("load-2", 45000, 900)], product="ChipNSaw")
    if samples != json.loads(TERMS.with_name("settlements.json").read_bytes()):
        raise ValueError("example settlements differ from FA rendering")
    observed, revised = root / "observed.json", root / "revised.json"
    args = [exe, "--value", store]

    def compare(opening):
        observed.write_text(json.dumps(samples, sort_keys=True, separators=(",", ":")))
        result = json.loads(subprocess.check_output(
            [*args, TERMS, "--settlement-feedback", observed, str(opening)]))
        actual = {p["term"]: (p["settled_cents"], p["new_rate_cents"]) for p in result["pools"]}
        if actual != expected or result["original_terms"] != terms:
            raise ValueError(f"pool mismatch {actual} vs {expected}")
        new = result["updated_terms"]
        revised.write_text(json.dumps(new, sort_keys=True, separators=(",", ":")))
        if new["terminal_stock"] != terms["terminal_stock"]:
            raise ValueError("sale changed stock quotes")
        for scenario, file, prices in (("baseline", TERMS, terms), ("repriced", revised, new)):
            report = result[scenario]
            direct = subprocess.check_output([*args, file, "--cash-reserve", str(opening)])
            if report != json.loads(direct):
                raise ValueError(f"{scenario} replay changed")
            for arm in ("a", "b"):
                verify(native, prices, report[arm]["payments"], opening, report["cash_reserve"][arm])
        return result

    report = compare(6000)
    if (report["leader_before"], report["leader_after"], int(report["before_cents"]),
            int(report["after_cents"])) != ("b", "a", -7079, 4662):
        raise ValueError("expected the observed rates to reverse the PV ranking")
    gaps = [report[s]["cash_reserve"]["a"]["shortfall_cents"] for s in ("baseline", "repriced")]
    # Changing the common terms also changes B's DCF provenance digest.
    held = ("column", "payments", "operating_pv_cents_per_acre", "terminal_pv_cents_per_acre",
            "total_pv_cents_per_acre")
    if gaps != ["2000", "0"] or any(report["baseline"]["b"][k] != report["repriced"]["b"][k]
                                     for k in held):
        raise ValueError("unexpected change to funding or hold")
    print("FA-FEEDBACK", json.dumps(report["pools"], sort_keys=True))
    print("FA-FEEDBACK pv", report["before_cents"], report["after_cents"],
          "change", report["change_cents"], "gaps", *gaps)
    property_plan(exe, root, observed, revised)
    # Half cents in opposite directions. Verify the actual rates and the
    # effect on B's two years of carry using the independent native process.
    pool("carry", "acre_years", "annual_carry_cents_per_acre", [("tax-1", -201, 2)])
    pool("plant", "trees", "plant_cents_per_tree", [("trees-1", -203, 2)])
    tied = compare(199)
    hold = tied["repriced"]["cash_reserve"]["b"]
    if hold["required_cents"] != "200" or hold["shortfall_cents"] != "1":
        raise ValueError("carry was not repriced at the one-cent boundary")
    print("FA-FEEDBACK PASS", PIN, "6 observations, 4 pools, 2 ties, 4 replays, 8 arms", expected)


def check(exe, native, root):
    store = root / "sim"
    subprocess.run([exe, store], check=True, stdout=subprocess.DEVNULL,
                   env=dict(os.environ, FFOREST_LEDGER_CLOCK_US="1767225601000000",
                            FFOREST_STORAGE_EVIDENCE="ee" * 32))
    before = snapshot(store)
    args = [exe, "--value", store, TERMS]
    plain = json.loads(subprocess.check_output(args))
    terms = json.loads(TERMS.read_bytes())
    counts = dict(arms=0, payments=0, dates=0)

    def run(opening):
        result = json.loads(subprocess.check_output([*args, "--cash-reserve", str(opening)]))
        reserve = result.pop("cash_reserve")
        if (result != plain or reserve["fa_revision"] != PIN or reserve["fa_unit"] != "USD@v0"
                or int(reserve["opening_cents"]) != opening):
            raise ValueError("changed base valuation, unit, pin or opening reserve")
        needs = []
        for arm in ("a", "b"):
            rows = plain[arm]["payments"]
            need = verify(native, terms, rows, opening, reserve[arm])
            needs.append(need)
            counts["arms"] += 1
            counts["payments"] += len(rows)
            counts["dates"] += len(reserve[arm]["settlements"])
            print("FA-CASH", opening, arm, "need", need, "netted", reserve[arm]["required_if_netted_cents"],
                  "first_gap", reserve[arm]["first_shortfall_at"], "ending", reserve[arm]["ending_cents"])
        return needs

    needs = run(0)
    if not any(needs) or not any("Removal" in p["item"] for arm in ("a", "b") for p in plain[arm]["payments"]):
        raise ValueError("expected nonzero costs and a harvest")
    for amount in sorted({n + d for n in needs for d in (-1, 0, 1) if n + d > 0}):
        if run(amount) != needs:
            raise ValueError("required reserve depends on supplied cash")
    changed = json.loads(subprocess.check_output([*args, "--cash-reserve", "0"]))["cash_reserve"]["a"]
    changed["ending_cents"] = str(int(changed["ending_cents"]) + 1)
    try:
        verify(native, terms, plain["a"]["payments"], 0, changed)
    except ValueError as exc:
        if not str(exc).startswith("FA cash mismatch"):
            raise
        print("FA-CASH rejected one-cent discrepancy")
    else:
        raise ValueError("accepted a changed balance")
    feedback(exe, native, store, root, terms)
    if snapshot(store) != before:
        raise ValueError("stand store changed during comparison")
    print("FA-CASH PASS", PIN, json.dumps(counts, sort_keys=True))


def funded_survey(exe, root, native):
    """Rebuild carry rates and the cash needed after testing with native fa-money."""
    store = root / "stocked"
    subprocess.run([exe, store, "--posterior-pair", "--with-regimes", "--stocked"],
                   check=True, stdout=subprocess.DEVNULL,
                   env=dict(os.environ, FFOREST_LEDGER_CLOCK_US="1767225601000000",
                            FFOREST_STORAGE_EVIDENCE="ee" * 32))
    before = store_digest(store)
    ids = json.loads((store / "regimes.json").read_bytes())
    original = {"annual_carry_cents_per_acre": 100, "cents_per_ccf": {"ChipNSaw": 2800, "Sawlog": 6500},
                "obligation_cents_per_acre": 0, "plant_cents_per_tree": 0, "rate_bps": 500,
                "terminal_stock": {"cents_per_ccf": {"ChipNSaw": 3300, "Sawlog": 6100},
                                   "non_timber_cents_per_acre": 0}, "thin_cents_per_acre": 0}
    terms, revised = root / "terms.json", root / "updated.json"
    terms.write_bytes(compact(original))
    snap, rules, report, manual = [root / (k + ".json") for k in ("snapshot", "rules", "prepared", "manual")]
    identity = {"scope": "Sim", "authority": "sim-publisher", "population": "stand-carry"}
    opening = 1798761600000000  # The first January after the retained observation.
    screen = ["--check-volume", "Sawlog", "1000", "950000", "700000", "100"]
    confirm = ["--check-volume", "Sawlog", "1000", "1000000", "1000000", "1600"]
    pair = ["--check-budget", "1700", *screen, *confirm]
    coin = ["--check-volume", "Sawlog", "1000", "500000", "500000", "0"]
    adaptive = "one_then_two_if_positive"
    out = ROOT / "e2e/logs/funded_survey.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)

    def prepare(cents, when):
        amount = f"-{cents // 100}.{cents % 100:02d} USD"
        row = {"id": "annual", "kind": "carry", "amount": amount, "acre_years": 10}
        source = {"occurrence": "annual", "work": "annual-1", "geography": "north", "previous": None,
                  "visible_at": opening, "effective_at": opening-1, "row": row}
        pin = hashlib.sha256(compact(source)).hexdigest()
        snap.write_bytes(compact(dict(**identity, fa_revision=PIN, fa_unit="USD@v0",
                                      publications=[{"source": source, "sha256": pin}])))
        policy = dict(**identity, geography="north", kind="carry", product=None, unit="acre_years",
                      cutoff=when, index_sha256=hashlib.sha256(compact([pin])).hexdigest())
        policy["from"] = 1
        rules.write_bytes(compact(policy))
        raw = subprocess.check_output([exe, "--prepare-settlements", snap, rules, str(when)])
        report.write_bytes(raw)
        manual.write_bytes(compact({"scope": "Sim", "fa_revision": PIN, "fa_unit": "USD@v0", "rows": [row]}))
        native_amount, total = subprocess.check_output(
            [native, "--read", "1", "out"], input=f"10 {amount}\n", text=True).splitlines()
        if native_amount != amount or int(total.split()[0]) != -cents:
            raise ValueError("native carry did not round trip")
        rate = int(total.split()[1])
        revised.write_bytes(compact(dict(original, annual_carry_cents_per_acre=rate)))
        return rate, ["--settlement-source", snap, rules, str(when)]

    def run(file, options, refusal=None):
        cmd = [exe, "--compare-posterior", store, file, "--stand", "S1", "2y",
               ids["harvest"], ids["hold"], *options]
        saved = snapshot(root)
        result = subprocess.run(cmd, capture_output=True, check=False)
        if saved != snapshot(root):
            raise ValueError("survey changed its inputs")
        if refusal:
            if not result.returncode or result.stdout or refusal not in result.stderr.decode():
                raise ValueError(f"expected {refusal}, got {result.stderr!r}")
            return result
        result.check_returncode()
        return json.loads(result.stdout)

    with out.open("w") as log:
        for name, cents, cash, checks, old, new in [
                ("switch", 1010, 1900, pair, [adaptive], ["two"]),
                ("exact", 1010, 1902, pair, [adaptive], [adaptive]),
                ("blocked", 1010, 200, pair, ["none"], []),
                ("recovered", 990, 199, pair, [], ["none"]),
                ("one", 1010, 1800, confirm, ["one"], ["none"]),
                ("tied", 1005, 200, coin, ["none", "one"], ["none", "one"])]:
            rate, evidence = prepare(cents, opening)
            funding = ["--settlement-feedback", report, str(cash)]
            result = run(terms, [*funding, *evidence, *checks])
            selected = run(terms, ["--settlement-feedback", manual, str(cash), *checks])
            if (result["settlement_source"]["mode"], selected["settlement_source"]["mode"]) != (
                    "prepared", "caller_selected"):
                raise ValueError("missing settlement source distinction")
            for key, file in [("baseline", terms), ("repriced", revised)]:
                direct = run(file, ["--cash-reserve", str(cash), *checks])
                if result[key] != direct or selected[key] != direct:
                    raise ValueError(f"{key} differs from direct pricing at native rates")
            if selected["survey_change"] != result["survey_change"]:
                raise ValueError("purchase changed between equivalent samples")
            held = []
            for purchase in old:
                fee = {adaptive: 1700, "one": int(checks[-1]), "none": 0}[purchase]
                # Both prescriptions pay two years of carry. Even a large
                # same-date sale cannot cover the second cost in advance.
                lines = f"0 {-fee} 1\n1 {-rate} 1\n2 {-rate} 1\n2 100000 1\n"
                end = subprocess.check_output([native, str(cash)], text=True, input=lines).splitlines()[-1]
                need = int(end.split()[1])
                held.append({"policy": purchase, "funded": need <= cash, "still_optimal": purchase in new,
                             "additional_opening_cents": str(max(0, need-cash))})
            expected = {"original_best": old, "revised_best": new, "original_purchases_at_revised_rates": held}
            record(log, "48", name, compact([cash, checks, json.loads(report.read_bytes())]), expected,
                   result["survey_change"], before, store_digest(store), pin=PIN, rate=rate, opening=cash,
                   pv_change_cents=result["change_cents"], source=result["settlement_source"])
            if name in ("switch", "exact"):
                paid = [*checks, "--observed", "one", "positive"]
                observed = run(terms, [*funding, *evidence, *paid])
                manual_run = run(terms, ["--settlement-feedback", manual, str(cash), *paid])
                decision = {}
                for key, label, file, carry in [
                        ("baseline", "original", terms, original["annual_carry_cents_per_acre"]),
                        ("repriced", "revised", revised, rate)]:
                    direct = run(file, ["--cash-reserve", str(cash), *paid])
                    if observed[key] != direct or manual_run[key] != direct:
                        raise ValueError("paid survey differs from direct pricing")
                    # On this stand confirmation is worth more than the full
                    # remaining budget. Its binding limit is cash or budget.
                    lines = f"0 -100 1\n1 {-carry} 1\n2 {-carry} 1\n2 100000 1\n"
                    end = subprocess.check_output([native, str(cash)], text=True, input=lines).splitlines()[-1]
                    cap = min(1600, cash - int(end.split()[1]))
                    decision[label] = {"action": "buy" if cap >= 1600 else "stop", "stop_choice": "a",
                                       "check": "two", "maximum_fee_cents": str(cap)}
                if manual_run["followup_change"] != observed["followup_change"]:
                    raise ValueError("settlement source changed the paid decision")
                record(log, "49", name, compact([cash, paid, json.loads(report.read_bytes())]), decision,
                       observed["followup_change"], before, store_digest(store), pin=PIN, rate=rate)
        for name, at, reason in [("late", opening+1, "exceeds the inventory cut"),
                                 ("altered", opening, "does not match the settlement source")]:
            _, evidence = prepare(1010, at)
            if name == "altered":
                changed = json.loads(report.read_bytes())
                changed["settlements"]["rows"][0]["amount"] = "-1.00 USD"
                report.write_bytes(compact(changed))
            refused = run(terms, ["--settlement-feedback", report, "1900", *evidence, *pair], reason)
            record(log, "48", name, report.read_bytes(), True, reason in refused.stderr.decode(),
                   before, store_digest(store),
                   exit_code=refused.returncode, stderr=refused.stderr.decode().strip())
    print("FUNDED SURVEY PASS", PIN, "6 native comparisons, 12 direct replays, 2 source refusals")
    print("PAID SURVEY PASS", PIN, "2 native comparisons, 4 direct replays")


def native_prices(native, terms, sample):
    """Read the signed strings with fa-money. Only these two fixture rates change."""
    if (sample["scope"], sample["fa_revision"], sample["fa_unit"]) != ("Sim", PIN, "USD@v0"):
        raise ValueError("wrong native basis")
    revised = json.loads(compact(terms))
    groups = {}
    for row in sample["rows"]:
        groups.setdefault((row["kind"], row.get("product")), []).append(row)
    if not groups or groups.keys() - {("thin", None), ("stumpage", "ChipNSaw")}:
        raise ValueError("unexpected native sample")
    for (kind, name), rows in groups.items():
        unit, scale, direction = ("ft3", 100, "in") if name else ("acres", 1, "out")
        data = "".join(f"{row[unit]} {row['amount']}\n" for row in rows)
        output = subprocess.check_output([native, "--read", str(scale), direction], input=data, text=True)
        *strings, result = output.splitlines()
        if strings != [row["amount"] for row in rows]:
            raise ValueError("native amount did not round trip")
        total, rate = map(int, result.split())
        if rate != round(Fraction(abs(total)*scale, sum(row[unit] for row in rows))):
            raise ValueError("native rate rounding mismatch")
        if name:
            revised["cents_per_ccf"][name] = rate
        else:
            revised["thin_cents_per_acre"] = rate
    return revised


def enumerate_property(native, stands, terms, cap, minimum, opening, floor, *, sawlog_max=200):
    """Two annual intervals. Use raw ft³/ac and dates, never the solver rows or PV."""
    acre = Fraction(316160658, 78125)
    discount = Fraction(10000, 10000+terms["rate_bps"])
    offers = []
    for stand in stands:
        area = Fraction(stand["gis_area_cm2"], 10000) / acre
        if area != 900 / acre:
            raise ValueError("wrong fixture polygon")
        choices = []
        for label in ("a", "b"):
            arm = stand[label]
            stock = terms["terminal_stock"]
            mark = stock["non_timber_cents_per_acre"]
            for row in stand["terminal_stock"]["columns"][arm["column"]]["by_product"]:
                mark += round(Fraction(row["ft3_per_acre"])*stock["cents_per_ccf"][row["product"]]/100)
            pv = mark * discount**2
            payments, volume, lines = [], {}, []
            for p in arm["payments"]:
                at = p["at"]
                date = datetime.fromtimestamp(at // 1_000_000, timezone.utc)
                if (date.month, date.day) != (1, 1) or not 2026 <= date.year <= 2028:
                    raise ValueError("expected the annual 2026-28 example")
                if "Removal" in p["item"]:
                    name = p["item"]["Removal"]["product"]
                    qty = Fraction(p["quantity"]["ft3_per_acre"])
                    volume[at, name] = volume.get((at, name), 0) + qty*area
                    amount = qty*terms["cents_per_ccf"][name]/100
                else:
                    amount = price(p, terms)
                lines.append(f"{at} {amount.numerator} {amount.denominator}\n")
                payments.append((at, date.year-2026, round(amount)))
            raw = subprocess.check_output([native, "0"], input="".join(lines), text=True)
            cents = [int(s.split()[1]) for s in raw.splitlines() if s.startswith("payment ")]
            if not cents or cents != [p[2] for p in payments]:
                raise ValueError("native per-payment rounding mismatch")
            pv += sum(value * discount**year for (_, year, _), value in zip(payments, cents, strict=True))
            identity = dict(stand=stand["stand"], regime=arm["regime"], column=arm["column"].removeprefix("COL-"))
            choices.append((pv*area, identity, volume, [(at, amount*area) for at, _, amount in payments]))
        # Rank each stand by exact value, preserving offered order on ties.
        offers.append(sorted(choices, key=lambda offer: offer[0], reverse=True))
    candidates = {}
    for choices in product(*offers):
        cash, use = {}, {}
        sawlog = 0
        for _, _, volume, payments in choices:
            for (at, name), qty in volume.items():
                use[at] = use.get(at, 0) + qty
                if name == "Sawlog" and at == 1767225600000000:
                    sawlog += qty
            for at, amount in payments:
                cash.setdefault(at, []).append(amount)
        if max(use.values(), default=0) > cap or sawlog < minimum or (minimum and sawlog > sawlog_max):
            continue
        low = balance = opening
        trace = []
        for at, amounts in sorted(cash.items()):
            trough = balance + sum(min(0, n) for n in amounts)
            balance = trough + sum(max(0, n) for n in amounts)
            low = min(low, trough)
            trace.append([at, str(trough), str(balance)])
        ids = [c[1] for c in choices]
        key = tuple(i["column"] for i in ids)
        candidates[key] = dict(value=sum(c[0] for c in choices), assignments=ids,
                               required=ceil(opening + floor - low), trace=trace)
    eligible = [k for k, c in candidates.items() if c["required"] <= opening]
    winner = max(eligible, key=lambda k: candidates[k]["value"], default=None)
    return candidates, eligible, winner


def compare_funded(doc, prior, revised, opening):
    """Return the earliest divergent checkpoint, including a signed cash residual."""
    old, eligible, key = prior
    new, affordable, best = revised
    change = doc["settlement_feedback"]
    def check_plan(name, view, option):
        plan = view["plan"]
        if option is None:
            if (plan["status"], plan["selected"], view["cash"]) != ("infeasible_for_offered_pairs", None, None):
                raise ValueError(f"{name} false winner")
            return
        if plan["status"] != "optimal_for_offered_pairs":
            raise ValueError(f"{name} incomplete search")
        check_choice(name, plan["selected"], view["cash"], option)

    def check_choice(name, actual, cash, option):
        if actual["assignments"] != option["assignments"]:
            raise ValueError(f"{name} assignment")
        delta = int(actual["pv_cents"]) - round(option["value"])
        if delta:
            raise ValueError(f"{name} PV residual {delta}")
        if int(cash["required_cents"]) != option["required"] or cash["funded"] != (option["required"] <= opening):
            raise ValueError(f"{name} funding")
        den = int(cash["units_per_cent"])
        if den <= 0 or cash["fa_revision"] != PIN or cash["fa_unit"] != "USD@v0":
            raise ValueError(f"{name} basis")
        first = None
        for row, (at, trough, close) in zip(cash["settlements"], option["trace"], strict=True):
            if row["at"] != at:
                raise ValueError(f"{name} date")
            for field, amount in (("before_receipts_units", trough), ("closing_units", close)):
                residual = Fraction(int(row[field]), den) - Fraction(amount)
                if residual:
                    raise ValueError(f"{name} at {at} {field} residual {residual}")
            if first is None and Fraction(trough) < 100:
                first = at
        if cash["first_gap_at"] != first:
            raise ValueError(f"{name} first breach")

    check_plan("original", doc["funded_harvest"], old.get(key))
    check_plan("revised", change["updated_funded_harvest"], new.get(best))
    held = change["held"]
    if key is not None:
        check_choice("held", held, held["cash"], new[key])
        if (int(held["additional_opening_cents"]) != max(0, new[key]["required"] - opening)
                or int(held["rate_change_cents"]) != round(new[key]["value"])-round(old[key]["value"])):
            raise ValueError("held top-up or rate effect")
    elif held is not None:
        raise ValueError("invented held choice")
    gain = changed = None
    if key is None:
        status = "still_blocked" if best is None else "newly_feasible"
    elif best is None:
        status = "no_funded_replacement"
    else:
        changed = [row["stand"] for row, i, j in zip(old[key]["assignments"], key, best, strict=True) if i != j]
        if key in affordable:
            status = "optional_change" if changed else "retained"
            gain = str(round(new[best]["value"])-round(new[key]["value"]))
        else:
            status = "forced_repair"
    if (change["status"], change["replanning_gain_cents"], change["changed_stands"]) != (status, gain, changed):
        raise ValueError("wrong change attribution")
    return [status, gain], [eligible, affordable]


def funded_oracle(exe, root, native):
    check(exe, native, root)
    compare_native_choices(exe, native, root)


def capacity_upgrade(exe, root, native):
    """Compare exact pre-fee choices and every allowable fee with native-priced flows."""
    store, before, _, _, cmd, plain = saved_property(exe, root)
    snap, rules = TERMS.with_name("crew_snapshot.json"), TERMS.with_name("crew_rules.json")
    prepared, budget = root / "prepared.json", root / "funding.json"
    prepared.write_bytes(subprocess.check_output([exe, "--prepare-settlements", snap, rules, "5"]))
    source = ["--settlement-feedback", prepared, "--settlement-source", snap, rules, "5"]
    original = json.loads(cmd[3].read_bytes())
    out = ROOT / "e2e/logs/capacity_upgrade.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)

    def run(opening, *args):
        budget.write_bytes(compact(dict(version=1, unit="USD@v0", scope="Sim property",
                                        opening_cents=opening, floor_cents=100)))
        saved = snapshot(root)
        doc = json.loads(subprocess.check_output([*cmd[:7], *source, *args, "--property-funding", budget]))
        if saved != snapshot(root) or doc["settlement_feedback"]["updated_terms"] != revised:
            raise ValueError("changed input or rates differ from native sample")
        return doc["funded_harvest"], doc["settlement_feedback"]["updated_funded_harvest"]

    with out.open("w") as log:
        revised = native_prices(native, original, json.loads(prepared.read_bytes())["settlements"])
        cases = [("blocked", 0, 1000, 1167), ("no_gain", 300, 500, 4000),
                 ("same", 300, 300, 4000), ("binding", 0, 300, 1880),
                 ("switch", 0, 1000, 4000), ("discounted", 300, 1000, 100000)]
        for case, low, high, opening in cases:
            reports = run(opening, "--capacity-range-ft3", str(low), str(high))
            for i, terms in enumerate((original, revised)):
                baseline, _, key = enumerate_property(native, plain["stands"], terms, low, 0, opening, 100)
                offers, _, free = enumerate_property(native, plain["stands"], terms, high, 0, opening, 100)
                expected, points = None, []
                if key is not None:
                    base = baseline[key]["value"]
                    # Direct bound per assignment, independent of the solver's
                    # order, cash shifts or treatment changes at intermediate fees.
                    fee = max(min(opening-c["required"], (c["value"]-base)//1)
                              for c in offers.values())
                    if fee < 0:
                        raise ValueError("feasible baseline missing at higher capacity")
                    for paid in (fee, fee+1):
                        left = opening-paid
                        best = max((c for c in offers.values() if c["required"] <= left),
                                   key=lambda c: c["value"], default=None)
                        point = run(left, "--annual-cap-ft3", str(high))[i]
                        actual = point["plan"]["selected"]
                        if ((best is None) != (actual is None)
                                or (best and (best["assignments"] != actual["assignments"]
                                    or best["required"] != int(point["cash"]["required_cents"])
                                    or round(best["value"]) != int(actual["pv_cents"])))):
                            raise ValueError(f"point mismatch at {case} fee {paid}")
                        if (best is not None and best["value"]-paid >= base) != (paid == fee):
                            raise ValueError("next cent fails to separate affordable and worthwhile choices")
                        points.append(dict(fee=paid, net=None if best is None else str(best["value"]-paid-base)))
                        if paid == fee:
                            expected = dict(max_upfront_cents=str(fee), remaining_opening_cents=str(left),
                                            assignments=best["assignments"], required_cents=str(best["required"]),
                                            net_gain_cents=str(round(best["value"]-paid-base)))
                    if case == "switch" and i == 0 and expected["assignments"] == offers[free]["assignments"]:
                        raise ValueError("fee failed to displace the pre-fee choice")
                inputs = compact([terms, low, high, opening, 100]) + prepared.read_bytes() + before.encode()
                record(log, "42", case+("_crew" if i else "_original"), inputs, expected,
                       reports[i]["capacity_upgrade"], before, store_digest(store),
                       pin=PIN, opening=opening, low=low, high=high, points=points)
    if len(out.read_text().splitlines()) != 12:
        raise ValueError("incomplete capacity fee run")
    print("CAPACITY UPGRADE PASS", PIN, "12/12, 20 point decisions at the fee and one cent higher")


def capacity_offers(exe, root, native):
    """Price all four assignments independently at every bid and both rate sets."""
    store, before, _, _, cmd, plain = saved_property(exe, root)
    snap, rules = TERMS.with_name("crew_snapshot.json"), TERMS.with_name("crew_rules.json")
    prepared, budget = root / "prepared.json", root / "funding.json"
    prepared.write_bytes(subprocess.check_output([exe, "--prepare-settlements", snap, rules, "5"]))
    source = ["--settlement-feedback", prepared, "--settlement-source", snap, rules, "5"]
    original = json.loads(cmd[3].read_bytes())
    out = ROOT / "e2e/logs/capacity_offers.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)
    flag = "--capacity-offer"

    def run(args, refuse=False):
        saved = snapshot(root)
        result = subprocess.run([*cmd[:7], *args], cwd=root, capture_output=True)
        if snapshot(root) != saved:
            raise ValueError("capacity offers changed saved inputs")
        if refuse:
            return result
        result.check_returncode()
        return json.loads(result.stdout)

    def expected_menu(terms, base, minimum, maximum, opening, bids):
        alternatives, selected, baseline, best = [], None, None, None
        for cap, fee in [(base, 0), *sorted(bids, key=lambda pair: pair[::-1])]:
            row = dict(annual_capacity_ft3=cap, upfront_cents=str(fee))
            alternatives.append(row)
            left = opening - fee
            if left < 100:
                row.update(status="below_floor_after_fee")
                continue
            plans, _, key = enumerate_property(native, plain["stands"], terms, cap, minimum, left, 100,
                                               sawlog_max=maximum)
            if key is None:
                row.update(status="no_funded_schedule")
                continue
            plan = plans[key]
            net = plan["value"] - fee
            if cap == base:
                baseline = net
            row.update(status="funded", required_cents=str(plan["required"]), net_pv_cents=str(round(net)),
                       gain_vs_base_cents=None if baseline is None else str(round(net - baseline)))
            if best is None or net > best:
                best = net
                selected = dict(annual_capacity_ft3=cap, upfront_cents=str(fee), opening=left,
                                required=plan["required"], assignments=plan["assignments"], trace=plan["trace"])
        return dict(alternatives=alternatives, selected=selected), best

    def expected_commitment(first, original_net, revised_net, terms, minimum, maximum):
        if first is None:
            return None
        cap, fee, left = first["annual_capacity_ft3"], int(first["upfront_cents"]), first["opening"]
        plans, _, best = enumerate_property(native, plain["stands"], terms, cap, minimum, left, 100,
                                            sawlog_max=maximum)
        old = tuple(a["column"] for a in first["assignments"])
        held = plans[old]
        gap = max(0, held["required"] - left)

        def schedule(key):
            plan = plans[key]
            breach = next((at for at, low, _ in plan["trace"] if Fraction(low) < 100), None)
            return dict(assignments=plan["assignments"], net_pv_cents=str(round(plan["value"] - fee)),
                        required=plan["required"], opening=left, trace=plan["trace"],
                        funded=breach is None, first_gap_at=breach)

        if best is None:
            status = "no_funded_replacement"
        elif gap:
            status = "forced_repair"
        else:
            status = "retained" if best == old else "optional_change"
        return dict(annual_capacity_ft3=cap, upfront_cents=str(fee), held=schedule(old),
                    additional_opening_cents=str(gap), status=status,
                    rate_change_cents=str(round(held["value"] - fee - original_net)),
                    replanned=schedule(best) if best else None,
                    replanning_gain_cents=None if gap else str(round(plans[best]["value"] - held["value"])),
                    flexibility_value_cents=None if not best else str(round(revised_net - plans[best]["value"] + fee)))

    def expected_bands(terms, base, minimum, maximum, bids, low, high):
        # Enumerate every physical assignment once per limit. Price each
        # cash balance independently, including plans initially unfunded.
        choices = []
        for cap, fee in [(base, 0), *sorted(bids, key=lambda pair: pair[::-1])]:
            plans, _, _ = enumerate_property(native, plain["stands"], terms, cap, minimum, high, 100,
                                             sawlog_max=maximum)
            for plan in plans.values():
                net = plan["value"] - fee
                need = plan["required"] + fee
                selected = dict(annual_capacity_ft3=cap, upfront_cents=str(fee), required_opening_cents=str(need),
                                net_pv_cents=str(round(net)), assignments=plan["assignments"])
                choices.append((net, need, selected))
        rows = []
        for cash in range(low, high + 1):
            best = max((c for c in choices if c[1] <= cash), key=lambda c: c[0], default=None)
            selected = best[2] if best else None
            if not rows or rows[-1]["selected"] != selected:
                rows.append(dict(first_cents=str(cash), selected=selected))
            rows[-1]["last_cents"] = str(cash)
        return rows

    def read_cash(choice):
        cash = choice.pop("cash")
        if cash["fa_revision"] != PIN or cash["fa_unit"] != "USD@v0" or int(cash["floor_cents"]) != 100:
            raise ValueError("wrong offer cash basis")
        den = int(cash["units_per_cent"])
        trace = [[row["at"], str(Fraction(int(row["before_receipts_units"]), den)),
                  str(Fraction(int(row["closing_units"]), den))] for row in cash["settlements"]]
        choice.update(opening=int(cash["opening_cents"]), required=int(cash["required_cents"]), trace=trace)
        return cash

    def observed_commitment(doc):
        paid = doc["settlement_feedback"].pop("capacity_commitment")
        if paid:
            for choice in (paid["held"], paid["replanned"]):
                if choice:
                    cash = read_cash(choice)
                    choice.update(funded=cash["funded"], first_gap_at=cash["first_gap_at"])
        return paid

    def observed_menu(report):
        menu = report.pop("capacity_offers")
        choice = menu["selected"]
        if choice:
            cash = read_cash(choice)
            if not cash["funded"] or cash["first_gap_at"] is not None:
                raise ValueError("invalid funded offer witness")
        return menu

    paid_out = out.with_name("capacity_commitment.ndjson")
    bands_out = out.with_name("offer_opening.ndjson")
    with out.open("w") as log, paid_out.open("w") as commitments, bands_out.open("w") as bands:
        revised = native_prices(native, original, json.loads(prepared.read_bytes())["settlements"])
        funded = ["--property-funding", budget]
        cases = [
            ("switch", 0, 0, 4000, [(1000, 2000), (300, 100), (500, 100), (1000, 4001)]),
            ("keep", 300, 0, 4000, [(500, 0), (1000, 2500)]),
            ("minimum", 0, 1000, 10000, [(300, 100), (1000, 700)]),
            ("tight_band", 0, 200, 10000, [(300, 100), (1000, 700)]),
            ("blocked", 0, 0, 100, [(300, 0), (1000, 1)]),
            ("threshold", 0, 0, 4000, [(1000, 2121), (1000, 2120), (1000, 1898)]),
            ("discounted", 300, 0, 100000, [(700, 0), (1000, 8000), (999, 8000)]),
        ]
        for name, base, maximum, opening, bids in cases:
            minimum = int(maximum > 0)
            budget.write_bytes(compact(dict(version=1, unit="USD@v0", scope="Sim property",
                                            opening_cents=opening, floor_cents=100)))
            limits = ["--annual-cap-ft3", str(base)]
            if minimum:
                limits.extend(["--flow-ft3", "0", "Sawlog", str(minimum), str(maximum)])
            span = {"switch": (0, 6500), "minimum": (0, 5000), "keep": (2105, 2106),
                    "tight_band": (1800, 4102), "threshold": (3777, 4001)}.get(name)
            extra = ["--opening-range-cents", *map(str, span)] if span else []

            def args(prices):
                return [*limits, *(a for cap, fee in prices for a in (flag, str(cap), str(fee))), *funded, *extra]

            doc = run([*source, *args(bids)])
            if (doc != run([*source, *args(reversed(bids))])
                    or doc["funded_harvest"] != run(args(bids))["funded_harvest"]
                    or doc["settlement_feedback"]["updated_terms"] != revised):
                raise ValueError(f"{name} offer order or rate mismatch")
            reports = doc["funded_harvest"], doc["settlement_feedback"]["updated_funded_harvest"]
            winners, values = [], []
            for i, terms in enumerate((original, revised)):
                expected, value = expected_menu(terms, base, minimum, maximum, opening, bids)
                values.append(value)
                if span:
                    expected_rows = expected_bands(terms, base, minimum, maximum, bids, *span)
                    rows = reports[i]["capacity_offers"].pop("opening_range")
                    data = compact([terms, base, minimum, maximum, bids, span]) + prepared.read_bytes() + before.encode()
                    record(bands, "46", name+("_crew" if i else "_original"), data, expected_rows, rows,
                           before, store_digest(store), pin=PIN, base=base, minimum=minimum, maximum=maximum,
                           balances=span[1]-span[0]+1)
                actual = observed_menu(reports[i])
                inputs = compact([terms, base, minimum, maximum, opening, bids]) + prepared.read_bytes() + before.encode()
                record(log, "43", name+("_crew" if i else "_original"), inputs, expected, actual,
                       before, store_digest(store), pin=PIN, base=base, opening=opening, minimum=minimum, maximum=maximum)
                winners.append(expected["selected"])
            expected = expected_commitment(winners[0], *values, revised, minimum, maximum)
            observed = observed_commitment(doc)
            record(commitments, "45", name, compact(original)+inputs, expected, observed,
                   before, store_digest(store), pin=PIN, base=base, opening=opening)
            if doc != run([*source, *args([])]):
                raise ValueError(f"{name} offer comparison changed base reports")
            if name == "switch" and [w["annual_capacity_ft3"] for w in winners] != [1000, 300]:
                raise ValueError("expected the higher crew cost to switch the selected offer")
            if name == "minimum" and not all(winners):
                raise ValueError("minimum should require an upgrade")

        manual = root / "manual.json"
        for name, opening, maximum, amount, status, gap in [
                ("one_short", 4101, 0, "-90.00 USD", "forced_repair", 1),
                ("restored", 4102, 0, "-90.00 USD", "retained", 0),
                ("no_repair", 4000, 1000, "-90.00 USD", "no_funded_replacement", 102),
                ("optional", 100000, 0, "-500.00 USD", "optional_change", 0)]:
            sample = json.loads(prepared.read_bytes())["settlements"]
            sample["rows"][0]["amount"] = amount
            manual.write_bytes(compact(sample))
            terms = native_prices(native, original, sample)
            budget.write_bytes(compact(dict(version=1, unit="USD@v0", scope="Sim property",
                                            opening_cents=opening, floor_cents=100)))
            minimum = int(maximum > 0)
            limits = ["--annual-cap-ft3", "0"]
            if minimum:
                limits.extend(["--flow-ft3", "0", "Sawlog", "1", str(maximum)])
            doc = run(["--settlement-feedback", manual, *limits, flag, "1000", "2000", *funded])
            first, old = expected_menu(original, 0, minimum, maximum, opening, [(1000, 2000)])
            _, best = expected_menu(terms, 0, minimum, maximum, opening, [(1000, 2000)])
            expected = expected_commitment(first["selected"], old, best, terms, minimum, maximum)
            if (expected["status"], int(expected["additional_opening_cents"])) != (status, gap):
                raise ValueError(f"{name} did not exercise the intended commitment boundary")
            record(commitments, "45", name, compact([original, sample, limits, opening, 1000, 2000])+before.encode(),
                   expected, observed_commitment(doc), before, store_digest(store), pin=PIN, opening=opening)

        limits = ["--annual-cap-ft3", "300"]
        bid = [flag, "400", "1"]
        for name, options, reason in [
                ("unfunded", [*limits, *bid], b"requires --property-funding"),
                ("range", ["--capacity-range-ft3", "0", "300", *bid, *funded], b"requires --annual-cap"),
                ("partial", [*limits, flag, "400", *funded], b"expected --capacity-offer"),
                ("bad_fee", [*limits, flag, "400", "-1", *funded], b"invalid upfront cents"),
                ("overflow", [*limits, flag, "400", str(2**64), *funded], b"invalid upfront cents"),
                ("base", [*limits, flag, "300", "0", *funded], b"above base capacity"),
                ("duplicate", [*limits, *bid, *bid, *funded], b"distinct offers"),
                ("too_many", [*limits, *(a for n in range(17) for a in (flag, "400", str(n))), *funded],
                 b"1 to 16 capacity offers")]:
            bad = run(options, refuse=True)
            record(log, "43", name, compact([str(a) if a != budget else "funding" for a in options]),
                   [1, True, True], [bad.returncode, not bad.stdout, reason in bad.stderr],
                   before, store_digest(store), exit_code=bad.returncode)
    if len(out.read_text().splitlines()) != 22:
        raise ValueError("incomplete capacity offer run")
    print("CAPACITY OFFERS PASS", PIN, "22/22, 14 menu comparisons and 8 refusals")
    if len(paid_out.read_text().splitlines()) != 11:
        raise ValueError("incomplete paid capacity run")
    print("CAPACITY COMMITMENT PASS", PIN, "11/11, 7 verified and 4 manual rate updates")
    if len(bands_out.read_text().splitlines()) != 10:
        raise ValueError("incomplete capacity opening ranges")
    print("OFFER OPENING PASS", PIN, "10/10 sweeps, every balance checked against native-priced schedules")


def compare_native_choices(exe, native, root):
    # check() created the two legacy stores and verified their contents.
    single, store = root / "sim", root / "property"
    names = json.loads((store / "example.json").read_bytes())
    prefix = [exe, "--compare-ownership", store]
    regimes = ["2y", names["regime"], names["unthinned"]["regime"]]
    budget, sample = root / "funds.json", root / "observations.json"
    base = json.loads(TERMS.read_bytes())
    sale = json.loads(TERMS.read_bytes())
    sale["cents_per_ccf"] = {k: 2*n for k, n in sale["cents_per_ccf"].items()}
    sale_path = root / "sale.json"
    sale_path.write_bytes(compact(sale))
    manual = json.loads(TERMS.with_name("settlements.json").read_bytes())
    original = dict(base=base, sale=sale)
    out = ROOT / "e2e/logs/funded_oracle.ndjson"
    out.parent.mkdir(parents=True, exist_ok=True)

    def state():
        return {s.name: store_digest(s) for s in (single, store)}

    def repeat(args):
        first = subprocess.check_output(args)
        if not first or first != subprocess.check_output(args):
            raise ValueError("cold replay changed")
        return first

    before = state()
    history = root / "history"
    history.mkdir()
    cuts = settlement_cut(exe, history)
    # The frozen crew bill is more expensive than the operating assumption.
    crew = json.loads(TERMS.with_name("crew_snapshot.json").read_bytes())
    cuts["crew"] = (crew, json.loads(TERMS.with_name("crew_rules.json").read_bytes()),
                    dict(scope="Sim", fa_unit="USD@v0", fa_revision=PIN,
                         rows=[crew["publications"][0]["source"]["row"]]))
    cases = [
        ("zero", "base", None, 0, 0, 2000, "retained"),
        ("capacity", "base", None, 300, 0, 2000, "optional_change"),
        ("sawlog", "base", None, 300, 1, 2000, "still_blocked"),
        ("prior_cut", "sale", 5, 300, 0, 1879, "retained"),
        ("corrected_void", "sale", 10, 300, 0, 1879, "optional_change"),
        ("forced", "sale", "crew", 300, 0, 1880, "forced_repair"),
        ("restored", "sale", "crew", 300, 0, 2102, "retained"),
    ]
    steps = set()
    with out.open("w") as log:
        def retain(step, inputs, expected, actual, **evidence):
            if step in steps:
                raise ValueError("duplicate funded oracle control")
            steps.add(step)
            record(log, "39", step, compact(inputs), expected, actual, before, state(),
                   pin=PIN, case_inputs=inputs, **evidence)

        for step, price_set, cut, cap, minimum, opening, expected in cases:
            terms = original[price_set]
            file = TERMS if price_set == "base" else sale_path
            options = ["--annual-cap-ft3", str(cap)]
            if minimum:
                options += ["--flow-ft3", "0", "Sawlog", "1", "200"]
            cmd = [*prefix, file, *regimes]
            baseline = json.loads(repeat([*cmd, *options]))
            funds = dict(version=1, scope="Sim property", unit="USD@v0", opening_cents=opening, floor_cents=100)
            budget.write_bytes(compact(funds))
            rows = manual
            source = []
            if cut is not None:
                snapshot_doc, policy, rows = cuts[cut]
                snap, rules = root / "source.json", root / "rules.json"
                snap.write_bytes(compact(snapshot_doc))
                rules.write_bytes(compact(policy))
                src = [snap, rules, str(policy["cutoff"])]
                frozen = repeat([exe, "--prepare-settlements", *src])
                if json.loads(frozen)["settlements"] != rows:
                    raise ValueError("selection differs from manually reconstructed sample")
                sample.write_bytes(frozen)
                source = ["--settlement-source", *src]
            else:
                sample.write_bytes(compact(rows))
            prices = native_prices(native, terms, rows)
            args = [*cmd, "--settlement-feedback", sample, *source, *options, "--property-funding", budget]
            raw = repeat(args)
            doc = json.loads(raw)
            if (any(doc[k] != v for k, v in baseline.items())
                    or doc["settlement_feedback"]["updated_terms"] != prices):
                raise ValueError("legacy comparison or native rates differ")
            old = enumerate_property(native, baseline["stands"], terms, cap, minimum, opening, 100)
            new = enumerate_property(native, baseline["stands"], prices, cap, minimum, opening, 100)
            inputs = dict(terms=terms, rows=rows, opening=opening, floor=100, cap=cap, minimum=minimum,
                          source=doc["settlement_source"], legacy_sha256=hashlib.sha256(compact(baseline)).hexdigest())
            try:
                result, feasible = compare_funded(doc, old, new, opening)
            except ValueError as exc:
                retain(step, inputs, "exact match", str(exc), checkpoint=str(exc))
                raise
            selected = doc["settlement_feedback"]["updated_funded_harvest"]
            cash = selected["cash"]
            retain(step, inputs, [expected, "1037" if step == "capacity" else result[1]],
                   [doc["settlement_feedback"]["status"], doc["settlement_feedback"]["replanning_gain_cents"]],
                   source_cut=doc["evidence_cut"], feasible=feasible, assignment=selected["plan"]["selected"],
                   settlements=cash and cash["settlements"], residual=0, checkpoint=None,
                   output_sha256=hashlib.sha256(raw).hexdigest())
            if step == "capacity":
                # A one-cent mutation must trip the first affected date.
                cash["settlements"][0]["closing_units"] = str(
                    int(cash["settlements"][0]["closing_units"]) + int(cash["units_per_cent"]))
                try:
                    compare_funded(doc, old, new, opening)
                except ValueError as exc:
                    retain("cent_mutation", dict(case=step, delta=1), True,
                           "closing_units residual 1" in str(exc), checkpoint=str(exc), residual=1)
                else:
                    raise ValueError("missed one-cent defect")
        for step, text, reason in [
                ("unit", "1 -1.00 XYZ", "invalid native amount"),
                ("sign", "1 1.00 USD", "wrong cash direction"),
                ("overflow", f"{2**128-1} -1.00 USD\n1 -1.00 USD", "exposure overflow")]:
            refusal = subprocess.run([native, "--read", "1", "out"], input=text+"\n",
                                     capture_output=True, text=True)
            retain(step, text, [True, True], [refusal.returncode != 0, reason in refusal.stderr],
                   refusal=reason, exit_code=refusal.returncode)
        sample.write_bytes(compact(dict(json.loads(frozen), index_sha256="0"*64)))
        refusal = subprocess.run(args, capture_output=True)
        retain("digest", dict(index="0"*64), [1, True, True],
               [refusal.returncode, not refusal.stdout, b"prepared report does not match" in refusal.stderr],
               refusal="forged index", exit_code=refusal.returncode)
        # The saved demo cannot express a one-cent loss in a prior year's
        # receipts. Exercise the injected annual paths with native rates.
        injected = root / "injected"
        injected.mkdir()
        reports = held_repair(exe, injected)
        if reports != fixture_reports(exe.parents[2], "held_repair"):
            raise ValueError("injected replay changed")
        for step, opening in [("lost_cent", 0), ("restored", 1)]:
            receipt = subprocess.check_output([native, "--read", "100", "in"], input="100 0.99 USD\n", text=True)
            rate = int(receipt.splitlines()[-1].split()[1])
            change = reports[step]["change"]
            wanted = ["retained", "0", 150] if opening else ["forced_repair", None, 99]
            winner = change["updated_funded_harvest"]["plan"]["selected"]
            retain("injected_"+step, dict(opening=opening, receipt=rate, due=100, subsequent=151),
                   [99, *wanted], [rate, change["status"], change["replanning_gain_cents"], int(winner["pv_cents"])],
                   assignment=winner["assignments"], source_cut=change["held"]["cash"]["source_cut"],
                   settlements=change["held"]["cash"]["settlements"])
        retain("injected_limits", dict(nodes=0, same_day=True), [True, 100, "still_blocked"],
               ["search limit" in reports["limit"], int(reports["same_day"]["required_cents"]),
                reports["impossible"]["change"]["status"]], refusal=reports["limit"])
    if len(steps) != 15 or len(out.read_text().splitlines()) != len(steps):
        raise ValueError("incomplete native qualification")
    print("FUNDED ORACLE PASS 7 mapped decisions, 5 negative controls and 3 injected controls", PIN)


# Synthetic reconciliation buckets, not a chart of accounts or posting policy.
CASH, ADVANCE, PRINCIPAL, HELD, BILLED = range(1, 6)
DAY = 86_400_000_000


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def contract_detail(report):
    """Join the six declared example events to outputs before any aggregation."""
    data = report["input_data"]
    coordinate = data["money"]
    require(report["certification"] == "NotCertified" and "Sim" in report["world"]
            and report["world"] == data["terms"]["world"] and report["money"] == coordinate
            and coordinate["unit"] == {"code": "USD", "version": 0}
            and coordinate["scale"] == 2, "unexpected scope or currency")

    def cents(money):
        require(money["unit"] == coordinate["unit"] and money["basis"] == coordinate["basis"],
                "incompatible money")
        return int(money["mantissa"])

    # Expected day offsets, allocations and amounts are from the example's
    # supplied scenario, independent of the emitted invoices and payment legs.
    events = data["events"]
    expected = [(0, "Advance"), (1, "IssueInvoice"), (1, "Recognize"),
                (2, "IssueInvoice"), (2, "Recognize"), (30, "Payment")]
    start = data["terms"]["valid_from"]
    require(len(events) == len(expected) and len({e["id"] for e in events}) == len(events)
            and len({e["source_id"] for e in events}) == len(events), "source population")
    for event, (day, action) in zip(events, expected, strict=True):
        require(event["at"] == start + DAY * day and list(event["action"]) == [action],
                "unexpected source event")
    advance, first, rec1, second, rec2, payment = events
    invoices = {i["event"]: i for i in report["invoices"]}
    require(len(invoices) == len(report["invoices"]) == len(report["cash_receipts"])
            == len(report["recognitions"]) == 2, "missing or duplicate occurrence")
    detail = []

    def leg(event, invoice, account, side, amount):
        # Each digest binds one side of one source, including event time.
        source = [report["contract"], event["source_id"], event["id"], event["at"],
                  invoice, account, side, "USD@v0", str(amount)]
        key = hashlib.sha256(json.dumps(source, separators=(",", ":")).encode()).hexdigest()
        detail.append((key, account, 0, side, amount))  # USD@v0 is unit 0 at PIN.

    for event, recognition, posted, gross, offset in (
            (first, rec1, report["recognitions"][0], 10_000_000, 2_000_000),
            (second, rec2, report["recognitions"][1], 5_000_000, 1_000_000)):
        issue = event["action"]["IssueInvoice"]
        invoice = issue["invoice"]
        row = invoices[event["id"]]
        require(row["invoice"] == invoice and row["issued_at"] == event["at"]
                and row["operational_source"] == event["source_id"]
                and row["basis"] == issue["basis"]
                and cents(row["gross"]) == gross and cents(row["holdback"]) == gross // 10
                and cents(row["advance_offset"]) == cents(issue["advance_offset"]) == offset,
                "invoice mismatch")
        instruction = recognition["action"]["Recognize"]
        require(posted["invoice"] == instruction["invoice"] == invoice
                and posted["event"] == recognition["id"] and posted["at"] == recognition["at"]
                and posted["source_id"] == recognition["source_id"]
                and cents(posted["amount"]) == cents(instruction["amount"]) == gross,
                "recognition mismatch")
        # Recognition has no cash leg. Keep billed amounts separate from revenue.
        held = cents(row["holdback"])
        leg(event, invoice, PRINCIPAL, "D", gross - held - offset)
        leg(event, invoice, HELD, "D", held)
        leg(event, invoice, ADVANCE, "D", offset)
        leg(event, invoice, BILLED, "C", gross)

    deposit, receipt = report["cash_receipts"]
    for event, row in ((advance, deposit), (payment, receipt)):
        require(row["event"] == event["id"] and row["source_id"] == event["source_id"]
                and row["paid_at"] == event["at"], "receipt date or identity")
        leg(event, row["invoice"], CASH, "D", cents(row["cash"]))
    require(deposit["kind"] == "Advance" and deposit["invoice"] is None
            and cents(deposit["cash"]) == cents(advance["action"]["Advance"]["cash"]) == 3_000_000,
            "advance mismatch")
    leg(advance, None, ADVANCE, "C", cents(deposit["cash"]))
    paid = payment["action"]["Payment"]
    invoice = first["action"]["IssueInvoice"]["invoice"]
    require(receipt["kind"] == "InvoicePayment" and receipt["invoice"] == paid["invoice"] == invoice
            and receipt["operational_source"] == first["source_id"], "payment allocation")
    require(cents(receipt["principal"]) == cents(paid["principal"]) == 2_000_000
            and cents(receipt["holdback_release"]) == cents(paid["holdback_release"]) == 500_000
            and cents(receipt["cash"]) == 2_500_000, "payment amount")
    leg(payment, invoice, PRINCIPAL, "C", cents(receipt["principal"]))
    leg(payment, invoice, HELD, "C", cents(receipt["holdback_release"]))
    for event, principal, held in ((first, 5_000_000, 500_000), (second, 3_500_000, 500_000)):
        row = invoices[event["id"]]
        require((cents(row["open_principal"]), cents(row["held"])) == (principal, held),
                "invoice residual")
    return sorted(detail), {k: cents(v) for k, v in report["totals"].items()}


def check_contracts(exe, console, native):
    import copy

    raw = subprocess.check_output([exe])
    require(raw == subprocess.check_output([exe]), "unstable replay")
    require(b"$85,000 principal + $10,000 held" in subprocess.check_output([console]), "legacy output")
    report = json.loads(raw)
    detail, totals = contract_detail(report)
    require(len(detail) == 13, "source leg count")
    expected = {(CASH, "D"): 5_500_000, (ADVANCE, "C"): 3_000_000, (ADVANCE, "D"): 3_000_000,
                (PRINCIPAL, "D"): 10_500_000, (PRINCIPAL, "C"): 2_000_000,
                (HELD, "D"): 1_500_000, (HELD, "C"): 500_000, (BILLED, "C"): 15_000_000}

    def record(case, want, got):
        print(json.dumps(dict(case=case, expected=want, observed=got, pin=PIN,
                              input_sha256=hashlib.sha256(raw).hexdigest(), scope="Sim, not booked",
                              verdict="pass" if want == got else "fail"), sort_keys=True))
        require(want == got, case)

    def fold(rows, refusal=None):
        wire = "".join(" ".join(map(str, row)) + "\n" for row in rows)
        result = subprocess.run([native], input=wire, capture_output=True, text=True)
        if refusal:
            require(result.returncode == 2 and not result.stdout, "unexpected oracle response")
            record(refusal, "noncanonical source row", result.stderr.strip())
            return
        result.check_returncode()
        columns = {}
        for line in result.stdout.splitlines():
            account, unit, side, amount = line.split()
            key = (int(account), side)
            require(unit == "0" and key not in columns, "unexpected or duplicate FA column")
            columns[key] = int(amount)
        return columns

    def gross(columns):
        return sorted([account, side, n] for (account, side), n in columns.items())

    columns = fold(detail)
    record("gross-sides", gross(expected), gross(columns))
    for account, name, sign in ((CASH, "actual_cash", 1), (PRINCIPAL, "open_principal", 1),
                                (HELD, "held", 1), (BILLED, "invoiced_gross", -1),
                                (ADVANCE, "unapplied_advance", -1)):
        net = columns.get((account, "D"), 0) - columns.get((account, "C"), 0)
        record(name, totals[name], sign * net)
    record("recognition-separate", 15_000_000, totals["recognized"])
    fold([detail[0], *detail], "duplicate-source")
    fold(detail[::-1], "unordered")
    fold([(*detail[0][:-1], 0), *detail[1:]], "zero-amount")
    netted = fold([row for row in detail if row[1] != ADVANCE])
    record("missing-zero-net-sides", [ADVANCE, ADVANCE],
           sorted(k[0] for k in set(expected) - set(netted)))
    for case, reason in (("missing", "missing or duplicate occurrence"),
                         ("mistimed", "receipt date or identity"), ("substituted", "payment allocation"),
                         ("one-cent", "payment amount"), ("currency", "incompatible money")):
        changed = copy.deepcopy(report)
        receipts = changed["cash_receipts"]
        if case == "missing":
            receipts.pop()
        elif case == "mistimed":
            receipts[1]["paid_at"] += DAY
        elif case == "substituted":
            receipts[1]["invoice"] = changed["input_data"]["events"][3]["action"]["IssueInvoice"]["invoice"]
        elif case == "one-cent":
            receipts[1]["cash"]["mantissa"] = "2500001"
        else:
            receipts[1]["cash"]["unit"]["version"] = 1
        try:
            contract_detail(changed)
        except ValueError as error:
            record(case, reason, str(error))
        else:
            raise ValueError(f"missed negative control: {case}")
    print("FA-CONTRACT PASS", PIN, "13 detail rows, 8 gross columns, 5 balances, 9 planted discrepancies")


if __name__ == "__main__":
    cases = {"pooled_cash": pooled_cash, "settlement_cut": settlement_cut,
             "funded_search": funded_search, "cost_variance": cost_variance,
             "held_repair": held_repair, "property_funding": property_funding,
             "opening_range": opening_range, "funded_capacity": funded_capacity}
    money_cases = {"funded_oracle": funded_oracle, "capacity_upgrade": capacity_upgrade,
                   "capacity_offers": capacity_offers, "funded_survey": funded_survey}
    names = (*cases, *money_cases)
    if len(sys.argv) >= 3 and sys.argv[1] == "--case":
        selected = sys.argv[2:]
        if any(name not in names for name in selected) or len(set(selected)) != len(selected):
            raise SystemExit("expected distinct case names from " + ", ".join(names))
        (ROOT / "target").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="pooled-", dir=ROOT / "target") as tree, \
             tempfile.TemporaryDirectory(prefix="fa-oracle-") as independent:
            root = Path(tree)
            exe = build(ROOT, root / "build", "fforest-cli", "forest_stand")
            # Only the stateless native executable is shared. Keep its
            # checkout outside Forestry and build on the first use.
            native = None
            for name in selected:
                (root / name).mkdir()
                if name in money_cases:
                    if native is None:
                        native = oracle(Path(independent))
                    money_cases[name](exe, root / name, native)
                else:
                    cases[name](exe, root / name)
        sys.exit(0)
    if sys.argv[1:] not in ([], ["--contract-controls"]):
        raise SystemExit("usage: stand_cash_fa.py [--contract-controls | --case " + "|".join(names) + "]")
    # The simulation store uses Forestry's checkout volume. FA has a private
    # temporary tree outside the Forestry workspace and its own toolchain.
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="stand-", dir=target) as tree, \
         tempfile.TemporaryDirectory(prefix="fa-oracle-") as independent:
        if sys.argv[1:]:
            native = oracle(Path(independent), contracts=True)
            console = build(ROOT, Path(tree) / "build", "fforest-market", "contract_cash_probe")
            exe = build(ROOT, Path(tree) / "build", "fforest-market", "contract_cash_json")
            check_contracts(exe, console, native)
        else:
            native = oracle(Path(independent))
            exe = build(ROOT, Path(tree) / "build", "fforest-cli", "forest_stand")
            check(exe, native, Path(tree))
