"""Reprice Sim stand payments with the pinned FA library in a separate process.

Run with `rch exec --job -- python3 -I e2e/stand_cash_fa.py`.
Uses no account, book, installed FA binary or sibling edits.
"""
from fractions import Fraction
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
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
    if package == "fa-money":
        command += ["--config", 'profile.dev.package."*".opt-level=0']
    subprocess.run(command, cwd=root, env=env, check=True)
    return target / "debug/examples" / example


def oracle(scratch):
    # Fetch the exact Git object. Never build an arbitrary checkout or fall
    # forward to a moving branch if the requested object is unavailable.
    subprocess.run(["git", "init", "-q", "--bare", scratch / "objects"], check=True)
    git = ["git", "--git-dir", scratch / "objects"]
    subprocess.run([*git, "fetch", "--no-tags", "--depth=1", REMOTE, PIN], check=True)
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
    examples = source / "crates/fa-money/examples"
    examples.mkdir(exist_ok=True)
    shutil.copyfile(ROOT / "e2e/stand_cash_fa/oracle.rs", examples / "stand_oracle.rs")
    return build(source, scratch / "native", "fa-money", "stand_oracle")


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
    if (report["leader_before"], report["leader_after"]) != ("b", "a"):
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


if __name__ == "__main__":
    # The simulation store uses Forestry's checkout volume. FA has a private
    # temporary tree outside the Forestry workspace and its own toolchain.
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="stand-", dir=target) as tree, \
         tempfile.TemporaryDirectory(prefix="fa-oracle-") as independent:
        native = oracle(Path(independent))
        exe = build(ROOT, Path(tree) / "build", "fforest-cli", "forest_stand")
        check(exe, native, Path(tree))
