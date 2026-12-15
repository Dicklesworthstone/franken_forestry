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
