"""Reprice Sim stand payments with the pinned FA library in a separate process.

Run with `rch exec --job -- python3 -I e2e/stand_cash_fa.py`.
Add --contract-controls to check the supplied contract against fa-reference instead.
Uses no account, book, installed FA binary or sibling edits.
"""
from fractions import Fraction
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


def oracle(scratch, contracts=False):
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
    if sys.argv[1:] not in ([], ["--contract-controls"]):
        raise SystemExit("usage: stand_cash_fa.py [--contract-controls]")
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
