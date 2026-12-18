"""Run the FA CLI on disposable, simulated forestry data only. No registered pin."""
import base64
import errno
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import time
from contextlib import contextmanager
from datetime import date, timedelta
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from stand_cash_fa import PIN, ROOT, build_oracle, export_source, require


def finish_build(cleanup):
    """A stale NFS directory entry can interrupt disposal of the private FA checkout."""
    for attempt in range(4):
        try:
            cleanup()
            return
        except OSError as error:
            if error.errno != errno.ESTALE or attempt == 3:
                raise
            print("Stale build directory entry, retrying cleanup", file=sys.stderr)
            time.sleep(0.1 * 2**attempt)


@contextmanager
def build_space(prefix):
    directory = tempfile.TemporaryDirectory(prefix=prefix)
    path = Path(directory.name)
    try:
        yield path
    finally:
        # Retry only removal, never a failed build, posting or verification.
        finish_build(directory.cleanup)
        try:
            path.lstat()
        except FileNotFoundError:
            pass
        else:
            raise OSError("accounting build directory still present after cleanup")


def sha(path):
    with path.open("rb") as stream:
        digest = hashlib.sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
        return digest.hexdigest()


def build_programs(scratch, source, *, journal):
    target = scratch / "native"
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_BUILD_DIR=str(target),
               CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0")
    cli = ["-p", "fa-cli", "--bin", "fa"] if journal else []
    subprocess.run(["cargo", "build", "-j", "2", "--locked", *cli,
                    "-p", "fa-verify", "--bin", "fa-verify",
                    "--config", 'profile.dev.package."*".opt-level=0'],
                   cwd=source, env=env, check=True)
    return target / "debug"


def binaries(scratch, pinned=None):
    source, tree = pinned if pinned is not None else export_source(scratch)
    built = build_programs(scratch, source, journal=True)
    programs = [built / name for name in ("fa", "fa-verify")]
    tables = [source / "registries" / f"{name}.toml"
              for name in ("units", "conversion_laws", "rounding_laws", "exit_codes")]
    files = [*programs, *tables, source / "Cargo.lock", source / "rust-toolchain.toml"]
    manifest = {"commit": PIN, "tree": tree, "profile": "dev", "sha256": {p.name: sha(p) for p in files},
                    "rustc": subprocess.check_output(["rustc", "-Vv"], cwd=source, text=True),
                    "cargo": subprocess.check_output(["cargo", "-V"], cwd=source, text=True)}
    return (*programs, manifest)


def wire(logical):
    digest = hashlib.sha256(logical.encode("ascii")).digest()
    return "fforest1:" + base64.urlsafe_b64encode(digest).decode().rstrip("=")


def usd(cents):
    require(type(cents) is int and cents >= 0, "expected nonnegative USD cents")
    return f"{cents // 100}.{cents % 100:02} USD"


def journal(date, key, cents, settle=None):
    require(cents > 0, "no zero-value posting")
    debit, credit = ("1000", "1200") if settle else ("1200", "4000")
    legs = [{"account": debit, "side": "debit", "amount": usd(cents)},
            {"account": credit, "side": "credit", "amount": usd(cents)}]
    if settle:
        legs[1]["settles"] = [{"entry": settle, "ordinal": 0, "amount": usd(cents)}]
    return {"effective_date": date, "idempotency_key": key, "legs": legs}


class Scratch:
    """Each call launches a fresh process. No existing book or external principal."""

    def __init__(self, directory, cli, verifier, periods):
        self.cli, self.verifier = cli, verifier
        self.root = directory.resolve()
        self.root.mkdir(mode=0o700)
        self.book = self.root / "sim"
        self.env = {"HOME": str(self.root), "TMPDIR": str(self.root), "LC_ALL": "C"}
        self.calls = 0
        self.one("book", "create", "--name", "Forestry simulated test", "--base-unit", "USD")
        chart = [{"code": code, "name": label, "type": kind, "unit": "USD"} for code, label, kind in (
            ("1000", "Cash", "Asset"), ("1200", "Receivables", "Asset"),
            ("4000", "Timber sales", "Revenue"))]
        self.one("chart", "import", self.write("chart.json", {"accounts": chart}))
        for year in sorted({period[2:6] for period in periods}):
            self.one("period", "create", "--fiscal-year", year)
        for period in sorted(set(periods)):
            self.one("period", "open", period)
        self.period = max(periods)
        self.sale_period = min(periods)

    def write(self, filename, data):
        path = self.root / filename
        with path.open("x") as out:
            json.dump(data, out, sort_keys=True, separators=(",", ":"), allow_nan=False)
        return path

    def run(self, *args, fail=None):
        self.calls += 1
        result = subprocess.run([self.cli, "--book", self.book, *args, "--json"],
                                env=self.env, cwd=self.root, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=90, check=False)
        lines = result.stdout.splitlines(keepends=True)
        events = [json.loads(line) for line in lines]
        errors = [e["data"] for e in events if e["event"] == "error"]
        if fail:
            code, refusal = fail
            require(result.returncode == code and len(events) == len(errors) == 1
                    and errors[0]["exit"] == code and errors[0]["refusal_id"] == refusal,
                    f"expected {refusal}, got {result.returncode}, {errors[:1]}")
        else:
            require(result.returncode == 0 and events and not errors,
                    f"fa {args[0]} returned {result.returncode}, {str(errors)[:400]}")
        return lines, events

    def one(self, *args, event=None):
        _, events = self.run(*args)
        require(len(events) == 1 and (event is None or events[0]["event"] == event),
                f"unexpected {args[0]} event list {[r['event'] for r in events]}")
        return events[0]["data"]

    def head(self):
        return self.one("tb", "--period", self.period, event="trial_balance")["known_at"]

    def post(self, name, intent, detail, test_refusals=False):
        # Synthetic principals exercise the CLI test contract. No real reviewer.
        source = self.write(name + ".json", {"simulation": True, "detail": detail, "intent": intent})
        doc = self.one("document", "add", source, "--kind", "Invoice", "--grade", "AgentUpload",
                       event="document")
        require(doc["grade"] == "AgentUpload" and doc["self_sourced"] is True, "source grade")
        request = self.write(name + ".intent", intent)
        command = ["post", "--intent", request, "--evidence", doc["oid"]]
        if test_refusals:
            before = self.head()
            self.run(*command, fail=(3, "FA-REF-086"))
            require(self.head() == before, "unreviewed upload moved the book")
        self.one("attest", "review", doc["oid"], "--as", "sim-reviewer")
        plan = self.root / (name + ".plan")
        before = self.head()
        preview = self.one(*command, "--dry-run", "--plan-out", plan, event="plan")
        require(self.head() == before == preview["snapshot_seq"], "dry run moved the book")
        require(bytes.fromhex(preview["idempotency_key"]) == intent["idempotency_key"].encode()
                and plan.read_bytes() == bytes.fromhex(preview["bytes"]), "wrong saved plan")
        [proof] = preview["evidence"]
        require(all(proof[k] == doc[field] for k, field in (
            ("document_oid", "oid"), ("doc_commit", "doc_commit"))), "wrong evidence")
        first = self.one("commit", "--plan", plan, event="plan_committed")
        head = self.head()
        require(first["already_recorded"] is False and head == first["recorded_at"] > before,
                "missing first publication")
        require(all(first[k] == preview[k] for k in ("plan_digest", "certificate_digest")),
                "commit diverged from plan")
        entry = self.one("entry", "show", first["vid"], event="entry")
        require(entry["found"] and entry["effective_date"] == intent["effective_date"]
                and entry["entry_digest"] == first["entry_digest"]
                and entry["proposal_digest"] == preview["proposal_digest"], "wrong journal entry")
        retry = self.one("commit", "--plan", plan, event="plan_committed")
        direct = self.one(*command, event="recorded")
        fields = ("vid", "recorded_at", "entry_digest")
        require(retry["already_recorded"] is True
                and all(retry[k] == first[k] for k in (*fields, "plan_digest", "certificate_digest"))
                and all(direct[k] == first[k] for k in fields)
                and self.one("entry", "show", first["vid"]) == entry and self.head() == head,
                "retry changed the entry or its certificate")
        if test_refusals:
            altered = journal(intent["effective_date"], intent["idempotency_key"], 1)
            self.run("post", "--intent", self.write(name + ".changed", altered),
                     "--evidence", doc["oid"], fail=(6, "FA-REF-032"))
            require(self.head() == head, "conflicting request moved the book")
        return {"entry": first["vid"], "evidence": proof, "certificate": first["certificate_digest"],
                    "recorded_at": first["recorded_at"]}

    def check_sales(self, sales):
        data = self.one("explain", "balance", "4000", "--period", self.sale_period,
                        event="balance_explained")
        rows = data["contributions"]
        require(len(rows) == len(sales) and {r["entry"]: r["evidence"] for r in rows}
                == {s["entry"]: [s["evidence"]] for s in sales}, "missing or duplicate sale")

    def balance(self, invoiced, received, at=None):
        args = ["tb", "--period", self.period]
        if at is not None:
            args.extend(["--as-known-at", str(at)])
        [line], [event] = self.run(*args)
        data = event["data"]
        require(event["event"] == "trial_balance" and data["balanced"] is True
                and (at is None or data["known_at"] == at), "trial balance coordinate")
        rows = data["rows"]
        actual = {r["code"]: (r["debits"], r["credits"]) for r in rows}
        expected = {"1000": (usd(received), usd(0)), "1200": (usd(invoiced), usd(received)),
                    "4000": (usd(0), usd(invoiced))}
        require(len(rows) == len(actual) and actual.keys() <= expected.keys()
                and all(actual.get(k, (usd(0), usd(0))) == v for k, v in expected.items())
                and all(r["debits_pending"] == r["credits_pending"] == usd(0) for r in rows),
                f"ledger differs from simulated movements {actual}")
        return line

    def certificate(self, at):
        lines, events = self.run("tb", "--period", self.period, "--as-known-at", str(at), "--certify")
        require([e["event"] for e in events] == ["trial_balance", "report_certificate"],
                "missing certificate")
        info = events[1]["data"]
        require(info["known_at"] == at and info["recorded_at"] > at
                and info["oid"] == events[0]["certificate"]
                and info["oid"] == info["bytes"][-64:], "wrong report identity")
        return "C:" + info["oid"], lines[0]

    def verify(self, locator, original, conditional=None):
        closing, final = self.certificate(self.head())
        require(locator != closing, "missing later snapshot")
        state = self.one("checkpoint", "create", "--grant", "witness", event="checkpoint_created")
        head = self.head()
        proof = {"public_key": state["public_key"]}
        reports = [("invoiced", locator, original)]
        if conditional is not None:
            require(conditional[0] not in (locator, closing), "missing intermediate receipt")
            reports.append(("conditional", *conditional))
        reports.append(("closing", closing, final))
        for phase, which, expected in reports:
            [replayed], _ = self.run("replay", which)
            require(replayed == expected, "historical certificate output changed")
            bundle = self.root / f"{phase}.fab"
            receipt = self.root / f"{phase}.receipt"
            produced = self.one("bundle", "produce", "--certificate", which, "--state", state["oid"],
                                "--out", bundle, "--receipt-out", receipt, event="bundle_produced")
            require(produced["scope"] == "report"
                    and produced["checkpoint_public_key"] == state["public_key"], "wrong checkpoint")
            proof[phase] = {"certificate": which[2:], "known_at": json.loads(expected)["data"]["known_at"],
                                "report_sha256": hashlib.sha256(expected).hexdigest(),
                                "bundle_sha256": sha(bundle), "receipt_sha256": sha(receipt)}
            verify_report(self.verifier, bundle, receipt, proof["public_key"], which[2:])
            damaged = self.root / f"{phase}.changed"
            damage(bundle, damaged)
            verify_report(self.verifier, damaged, receipt, proof["public_key"], which[2:], refused=True)
        _, events = self.run("verify", "book")
        require(events[-1]["event"] == "book_verification" and events[-1]["data"]["green"] is True
                and self.head() == head, "book verification changed state or failed")
        return dict(**proof, verified_exit=0, modified_exit=8)


def damage(source, target):
    changed = bytearray(source.read_bytes())
    changed[len(changed) // 2] ^= 1
    with target.open("xb") as out:
        out.write(changed)


def verify_report(verifier, bundle, receipt, key, expected, refused=False):
    from mill_cash_fa import unique

    # The expected digest and public key come from the issuer's independent
    # output, never from the two files submitted for verification.
    result = subprocess.run([verifier, "report", bundle, "--key", key, "--receipt", receipt,
                             "--expect", expected, "--json"], capture_output=True, timeout=90,
                            cwd=bundle.parent, env={"LC_ALL": "C"}, stdin=subprocess.DEVNULL, check=False)
    verdict = json.loads(result.stdout, object_pairs_hook=unique)
    code, status = (8, "failed") if refused else (0, "verified")
    require(result.returncode == code and verdict["verdict"] == status,
            f"expected {status} report, got {result.returncode}")
    if not refused:
        require({"canonical_report", "production_receipt", "report_bundle"}
                <= {c["check"] for c in verdict["checks"]}, "incomplete offline verification")
        return verdict["checks"]


def proof_phases(proof):
    return ("invoiced", "conditional", "closing") if "conditional" in proof else ("invoiced", "closing")


def export_proofs(source, destination, proof):
    # Nothing else from the scratch directory is exportable. In particular,
    # never copy the book directory, a secret, or a plan by walking the tree.
    files = {}
    for phase in proof_phases(proof):
        for suffix, field in [("fab", "bundle_sha256"), ("receipt", "receipt_sha256")]:
            name = f"{phase}.{suffix}"
            data = (source / name).read_bytes()
            require(hashlib.sha256(data).hexdigest() == proof[phase][field], "proof changed")
            files[name] = data
    destination.mkdir(mode=0o700)
    for name, data in files.items():
        with (destination / name).open("xb") as out:
            out.write(data)


def cold_check(verifier, destination, proof, controls=False):
    evidence = {}
    for phase in proof_phases(proof):
        bundle = destination / f"{phase}.fab"
        receipt = destination / f"{phase}.receipt"
        key = proof["public_key"]
        digest = proof[phase]["certificate"]
        evidence[phase] = verify_report(verifier, bundle, receipt, key, digest)
        if controls:
            other = "closing" if phase == "invoiced" else "invoiced"
            verify_report(verifier, bundle, receipt, key, proof[other]["certificate"], refused=True)
            with tempfile.TemporaryDirectory() as tmp:
                damaged = Path(tmp) / "corrupt"
                damage(receipt, damaged)
                verify_report(verifier, bundle, damaged, key, digest, refused=True)
                damaged = Path(tmp) / "corrupt.fab"
                damage(bundle, damaged)
                verify_report(verifier, damaged, receipt, key, digest, refused=True)
    return evidence


def verify_export(comparison, directory, verifier):
    """Check a complete export against a separately retained issuer result."""
    return verify_comparison(comparison.read_bytes(), directory, verifier)


def inspect_comparison(raw, directory):
    """Check the export's inventory and digests. Only fa-verify can verify the balances."""
    from mill_cash_fa import digest, integer, unique

    example = json.loads(raw, object_pairs_hook=unique)["example"]
    require(isinstance(example, dict) and example.get("verified_after_removal") is True
            and isinstance(example.get("report"), dict), "no exported reports")
    proof = example["report"]
    digest(proof["public_key"])
    phases = proof_phases(proof)
    # A partial handoff must never downgrade a three-report run to two.
    later = False
    if "settlement" in example:
        schedule = example["settlement"]
        require(isinstance(schedule["events"], list), "invalid settlement events")
        later = sum(integer(row["received_cents"]) for row in schedule["events"]) > 0
        require(schedule["payment_balance"] == ("conditional" if later else "closing"),
                "inconsistent payment balance")
    require(later == ("conditional" in proof), "incorrect conditional report coverage")
    require(set(proof) == {*phases, "public_key", "verified_exit", "modified_exit"},
            "unexpected report fields")
    expected = {f"{stage}.{suffix}" for stage in phases for suffix in ("fab", "receipt")}
    require({p.name for p in directory.iterdir()} == expected, "incomplete or extra proof files")
    reports = []
    seen = set()
    previous = 0
    for stage in phases:
        record = proof[stage]
        at = integer(record["known_at"], previous + 1)
        certificate = digest(record["certificate"])
        require(certificate not in seen, "repeated balance certificate")
        seen.add(certificate)
        previous = at
        for suffix, field in (("fab", "bundle_sha256"), ("receipt", "receipt_sha256")):
            path = directory / f"{stage}.{suffix}"
            require(not path.is_symlink() and path.is_file() and sha(path) == digest(record[field]),
                    f"changed {stage}.{suffix}")
        reports.append({"stage": stage, "certificate": certificate, "known_at": at})
    require(reports[0]["known_at"] == integer(example["historical_at"]), "wrong invoicing snapshot")
    return example, reports


def verify_comparison(raw, directory, verifier):
    import timber_balance

    example, reports = inspect_comparison(raw, directory)
    proof = example["report"]
    require(verifier.is_file() and os.access(verifier, os.X_OK), "expected an executable fa-verify")
    identity = sha(verifier)
    checks = cold_check(verifier.absolute(), directory.absolute(), proof)
    balances = timber_balance.reconcile(example, checks)
    require(sha(verifier) == identity, "verifier changed")
    return {"status": "verified_sim_reports", "reports": reports, "public_key": proof["public_key"], "balances": balances,
            "comparison_sha256": hashlib.sha256(raw).hexdigest(), "verifier_sha256": identity}


def exercise(cli, verifier, directory):
    book = Scratch(directory, cli, verifier, ["FY2027-P01"])
    path = ROOT / "tests/fa_probe/sale.json"
    require(sha(path) == "7806f753cc0eb9a7c512d879989560a67d6599a80bf924a3aeba9ec275d96756",
            "changed sale fixture")
    intent = json.loads(path.read_bytes())
    key = wire("fforest1:acme:pool:sabine:harvest:2027-01:g0:p0")
    require(len(key) == 52 and intent == journal("2027-01-02", key, 960000), "sale identity")
    sale = book.post("sale", intent, "3200 tonnes at 300 cents per tonne", test_refusals=True)
    book.check_sales([sale])
    at = sale["recorded_at"]
    original = book.balance(960000, 0, at)
    locator, saved = book.certificate(at)
    # Leave exactly one cent on the invoice to expose incorrect gross netting.
    payment = journal("2027-01-20", wire("fforest1:acme:pool:sabine:harvest:2027-01:g0:p1"),
                      959999, sale["entry"])
    receipt = book.post("payment", payment, "partial payment of the simulated timber invoice")
    book.balance(960000, 959999)
    book.check_sales([sale])
    rows = book.one("open-items", "--account", "1200", event="open_items")["items"]
    [invoice] = [r for r in rows if r["entry"] == sale["entry"]]
    [application] = invoice["applications"]
    require(invoice["open"] == "0.01 USD" and invoice["applied"] == "9599.99 USD"
            and application["live"] is True and application["entry"] == receipt["entry"]
            and application["amount"] == "9599.99 USD", "wrong open invoice")
    require(receipt["recorded_at"] > at and book.balance(960000, 0, at) == original,
            "later receipt changed frozen balance")
    verified = book.verify(locator, saved)
    return {"sale": sale, "receipt": receipt, "sale_key": key, "invoice_cents": 960000, "paid_cents": 959999,
                "remaining_cents": 1, "plan_retries": 2, "direct_retries": 2, "journal_sales": 1,
                "refused": ["FA-REF-086", "FA-REF-032"], "historical_at": at, "report": verified,
                "fa_calls": book.calls}


def mill_command(args):
    import next_cut

    if len(args) < 7 or args[1] != "--mills":
        raise ValueError("expected nominal[:MILL]|receipt_pv[:MILL] --mills TRUCKS QUEUE BPS FREIGHT BID...")
    choice, *command = args
    policy, closed = next_cut.assignment(choice)
    start = 1
    if command[1] == "--funds":
        require(len(command) >= 9 and all(s.isascii() and s.isdecimal() for s in command[2:4]),
                "expected opening and floor in cents")
        start = 4
    flags = [a for a in command[start:] if a.startswith("--")]
    require(flags in ([], ["--debtors"], ["--roads"], ["--debtors", "--roads"]),
            "allow only bids, optional debtors and roads")
    end = command.index(flags[0]) if flags else len(command)
    require(closed is None or any(bid.startswith(closed + ":") for bid in command[start+4:end]),
            "first-sale mill missing from bid roster")
    if policy == "receipt_pv":
        command.insert(end, "--receipt-pv")
    return choice, command


def settlement_args(args):
    if args[:1] != ["--settle-through"]:
        return None, args
    require(len(args) > 2 and args[1].isascii() and args[1].isdecimal() and 1 <= int(args[1]) <= 730,
            "expected settlement day from 1 through 730")
    require(args[2] in ("--early-payment", "--least-payment"), "settlement requires a payment selection")
    return int(args[1]), args[2:]


def saved_input(args):
    """Pin the requested episode before fetching FA or building any programs."""
    import mill_cash_fa
    import next_cut

    _, selection = settlement_args(args)
    if selection[:1] == ["--from-sale"]:
        require(len(selection) == 3 and not selection[1].startswith("--"),
                "expected --from-sale PRIOR.json nominal[:MILL]|receipt_pv[:MILL]")
        _, filename, choice = selection
        path = Path(filename)
    else:
        path, choice, _, _ = early_command(selection)[-1]
    next_cut.assignment(choice)
    raw = path.read_bytes()

    def invalid_constant(value):
        raise ValueError(f"non-finite sale value {value}")

    doc = json.loads(raw, object_pairs_hook=mill_cash_fa.unique, parse_constant=invalid_constant)
    require(isinstance(doc, dict) and isinstance(doc.get("inputs"), dict), "expected a saved mill sale")
    mill_cash_fa.digest(doc.get("terms"))
    mill_cash_fa.expect(doc["inputs"], cut_tonnes=3200)
    bids = doc["inputs"].get("bids")
    require(isinstance(bids, list) and 1 <= len(bids) <= 5
            and all(isinstance(bid, dict) and isinstance(bid.get("mill"), str) for bid in bids),
            "invalid saved mill bids")
    case = next_cut.delivery_case(doc, choice)
    require(isinstance(case.get("comparison"), dict) and isinstance(case["comparison"].get("sales"), list),
            "missing prior deliveries")
    # This validates the request only. Native terms, arithmetic and buyer
    # reconciliation still have to succeed for the entire original file.
    return raw


def early_command(args):
    import next_cut

    if args[:1] == ["--least-payment"]:
        require(len(args) >= 5, "expected --least-payment CLOSED|- minimum_harvest|contingency "
                "PRIOR.json nominal[:MILL]|receipt_pv[:MILL] --by-day DAY --mills TRUCKS QUEUE BPS FREIGHT BID...")
        _, closed, target, *rest = args
        require(target in ("minimum_harvest", "contingency"), "expected a funded harvest target")
        require(target != "contingency" or closed == "-", "contingency covers every closure")
        require(rest[2:3] == ["--by-day"], "least payment requires --by-day")
        return None, None if closed == "-" else closed, target, next_cut.parse(rest)

    require(len(args) >= 13, "expected --early-payment DAY PHASE CLOSED|- "
            "complete|harvest|minimum_funded|minimum_harvest|contingency "
            "PRIOR.json nominal[:MILL]|receipt_pv[:MILL] [--by-day DAY] --mills TRUCKS QUEUE BPS FREIGHT BID...")
    _, day, phase, closed, target, *rest = args
    require(day.isascii() and day.isdecimal() and 1 <= int(day) <= 730
            and phase in ("after_invoices", "after_collections")
            and target in ("complete", "harvest", "minimum_funded", "minimum_harvest", "contingency"),
            "invalid early payment selection")
    require(target != "contingency" or closed == "-", "contingency covers every closure")
    when = {"day": int(day), "phase": phase}
    prior = next_cut.parse(rest)
    deadline = prior[-1]
    require(deadline is None or when["day"] <= deadline, "payment after dispatch deadline")
    return when, None if closed == "-" else closed, target, prior


def select_payment(answer, when, closed, target):
    snapshot = next((s for s in answer["snapshots"] if s["when"] == when), None)
    require(snapshot is not None and "owner" in snapshot, "no funded snapshot at this phase")
    if target == "contingency":
        require(closed is None, "contingency covers every closure")
        offer = snapshot["contingency"]
        scheduled = [{"closed": c["closed"], "selected": c["best_complete_now"]} for c in snapshot["cases"]]
    else:
        case = next((c for c in snapshot["cases"] if c["closed"] == closed), None)
        require(case is not None, "unknown mill closure")
        offer = case["early_payment"][target]
        scheduled = case["best_complete_now"]
    require(offer and offer["status"] == "conditional", "no conditional payment for this target")
    return {"when": when, "closed": closed, "target": target, "scheduled": scheduled,
                "collected_cents": snapshot["owner"]["collected_cents"], "offer": offer}


def check_items(book, links):
    rows = book.one("open-items", "--account", "1200", event="open_items")["items"]
    items = {row["entry"]: row for row in rows}
    expected = [record["entry"] for link in links
                for record in (link["sale"], link["receipt"], link.get("settlement")) if record is not None]
    require(len(items) == len(rows) == len(expected) and items.keys() == set(expected),
            "missing or extra receivable leg")
    for link in links:
        invoice, payment = link["sale"], link["receipt"]
        if invoice is None:
            continue
        debit = items[invoice["entry"]]
        gross = link["invoiced_cents"]
        amounts = {}
        if payment:
            amounts[payment["entry"]] = link.get("applied_cents", gross)
        if "settlement" in link:
            amounts[link["settlement"]["entry"]] = link["settled_cents"]
        amount = sum(amounts.values())
        require(debit["original"] == usd(gross) and debit["open"] == usd(gross - amount)
                and debit["applied"] == usd(amount) and debit["side"] == "debit",
                "incorrect amount applied to delivery")
        applied = {a["entry"]: a for a in debit["applications"]}
        require(len(applied) == len(debit["applications"]) and applied.keys() == amounts.keys(),
                "missing or duplicate invoice application")
        for entry, cents in amounts.items():
            credit = items[entry]
            require(applied[entry]["live"] is True and applied[entry]["amount"] == usd(cents)
                    and credit["side"] == "credit" and credit["original"] == usd(cents)
                    and credit["applied_out"] == usd(cents) and credit["open"] == usd(0),
                    "payment applied to wrong invoice")


def deadline_choice(answer, closed, target):
    dates = answer["by_day"]
    if target == "contingency":
        comparison = dates["contingency"]
    else:
        comparison = next((c for c in dates["cases"] if c["closed"] == closed), None)
        require(comparison is not None, "unknown mill closure")
    result = dict(comparison, target=target, closed=closed, deadline=dates["day"],
                  first_missed_bill_day=dates["first_missed_bill_day"])
    best = comparison["least_payment"]
    # The deadline snapshot explains an unavailable choice. Otherwise
    # retain the earliest snapshot at the minimum, including day-one issue.
    when = best["from"] if best else answer["snapshots"][-1]["when"]
    snapshot = next(s for s in answer["snapshots"] if s["when"] == when)
    result.update(when=when, report_sha256=snapshot["report_sha256"], terms=snapshot["terms"])
    if not best:
        if target == "contingency":
            result["at_deadline"] = snapshot["contingency"]
        else:
            result["at_deadline"] = next(c for c in snapshot["cases"] if c["closed"] == closed)
        return result, None
    if not best["payment_cents"]:
        if target == "contingency":
            result["plans"] = snapshot["contingency"]["plans"]
        else:
            case = next(c for c in snapshot["cases"] if c["closed"] == closed)
            result["plans"] = [{"closed": closed, "target": case["early_payment"][target]["target"],
                                "automatic": case["best_complete_now"]}]
        return result, None
    selected = select_payment(answer, when, closed, target)
    require(selected["offer"]["payment_cents"] == best["payment_cents"], "selected payment drift")
    return result, selected


def prepare_mills(native, args, *, exe=None, saved=None):
    from functools import partial
    import early_collection
    import mill_cash_fa as audit

    early = decision = None
    through, args = settlement_args(args)
    if args[:1] in (["--from-sale"], ["--early-payment"], ["--least-payment"]):
        raw = saved_input(args) if saved is None else saved
    if exe is None:
        exe = audit.episode()
    check = partial(audit.audit, exe=exe)
    if args[:1] in (["--early-payment"], ["--least-payment"]):
        when, closed, target, (_, choice, terms, deadline) = early_command(args)
        verified = check(native, raw, carry=choice)
        answer = audit.next_cut.simulate(native, check, exe, verified, choice, terms, deadline)
        if when is None:
            decision, early = deadline_choice(answer, closed, target)
        else:
            early = select_payment(answer, when, closed, target)
    elif args[:1] == ["--from-sale"]:
        choice = args[2]
        verified = check(native, raw)
    else:
        choice, command = mill_command(args)
        raw = subprocess.check_output([exe, *command], timeout=120)
        verified = check(native, raw)
    summary = audit.next_cut.select_sale(verified["cases"], choice)
    case = audit.next_cut.delivery_case(json.loads(raw), choice)
    result = {"choice": choice, "report_sha256": verified["report_sha256"], "terms": verified["terms"],
                  "shipped_tonnes": case["shipped_tonnes"], "stranded_tonnes": case["stranded_tonnes"],
                  "outcome": case["comparison"]["outcome"], "checked_sale": summary, "deliveries": [],
                  "snapshots": [], "report": None, "fa_calls": 0}
    if decision is not None:
        result["collection_choice"] = decision
        if early is None:
            result["status"] = "sim_" + decision["status"]
            return result
    if early:
        result["early_payment"] = early
        if through is not None:
            schedule = early_collection.remaining_schedule(summary, early, through)
            early_collection.verify_schedule(native[1], summary, early, schedule)
            result["settlement"] = schedule
    links = result["deliveries"]
    for row in case["comparison"]["sales"]:
        paid = row["paid_at"]
        day = None if paid is None else (paid - audit.START) // audit.DAY
        links.append({"invoice": row["invoice"], "mill": row["mill"], "tonnes": row["tonnes"],
                          "invoiced_cents": row["invoiced_cents"], "payment_day": day,
                          "sale": None, "receipt": None})
    if not summary["invoiced_cents"]:
        result["status"] = "no_positive_invoice"
    return result


def compare_mills(programs, native, directory, args):
    return post_mills(programs, directory, prepare_mills(native, args))


def post_mills(programs, directory, result):
    if "status" in result:
        return result
    summary = result["checked_sale"]
    early = result.get("early_payment")
    schedule = result.get("settlement")
    later = [r for r in schedule["events"] if r["received_cents"]] if schedule else []
    links, snapshots = result["deliveries"], result["snapshots"]
    epoch = date(2029, 1, 1)

    # Only the first assignment enters the scratch book. Earlier debt,
    # released holds and second-cut invoices never enter timber revenue.
    days = sorted({x["payment_day"] for x in links if x["payment_day"] is not None})
    calendar = summary["calendar"]
    needed = {1, *(row["day"] for row in later)}
    if early:
        day = early["when"]["day"]
        needed.add(day)
        through = day if early["when"]["phase"] == "after_collections" else day - 1
        days = [d for d in days if d <= through]
        calendar = [calendar[0], *(r for r in calendar[1:] if r["day"] <= through)]
    dates = {d: epoch + timedelta(days=d) for d in needed.union(days)}
    periods = [d.strftime("FY%Y-P%m") for d in dates.values()]
    book = Scratch(directory, *programs, periods)
    gross = received = 0

    def record(link, day, part, amount):
        when = dates[day].isoformat()
        key = wire(f"fforest1:sim:txn:{link['invoice']}:harvest:{when[:7]}:g0:p{part}")
        target = link["sale"]["entry"] if part else None
        request = journal(when, key, amount, target)
        detail = {"report": result["report_sha256"], "invoice": link["invoice"], "choice": result["choice"]}
        if part in (2, 3):
            detail.update(conditional=True, when=early["when"], closed=early["closed"],
                          target=early["target"], replay=early["offer"]["replay"]["report_sha256"])
        if part == 3:
            detail.update(earlier_receipt=link["receipt"]["entry"], scheduled_day=day)
        return book.post(f"{link['invoice']}-{part}", request, detail)

    def snapshot(day, issued, collected):
        book.balance(gross, received)
        check_items(book, links)
        snapshots.append({"day": day, "invoiced_cents": issued, "received_cents": collected,
                              "open_cents": gross-received})

    for link in links:
        if link["invoiced_cents"]:
            link["sale"] = record(link, 1, 0, link["invoiced_cents"])
            gross += link["invoiced_cents"]
    snapshot(1, gross, 0)
    at = book.head()
    frozen = book.balance(gross, 0, at)
    locator, original = book.certificate(at)
    for day in days:
        before = received
        for link in links:
            if link["payment_day"] == day:
                link["receipt"] = record(link, day, 1, link["invoiced_cents"])
                received += link["invoiced_cents"]
        snapshot(day, 0, received-before)
    require(snapshots == calendar and gross == summary["invoiced_cents"]
            and received == (early["collected_cents"] if early else summary["received_cents"]),
            "native and independent calendars differ")
    conditional = None
    if early:
        before = book.head()
        scheduled = book.balance(gross, received, before)
        prior_cash = received
        by_id = {link["invoice"]: link for link in links}
        for item in early["offer"]["payments"]:
            link = by_id[item["invoice"]]
            cents = item["payment_cents"]
            require(link["receipt"] is None and link["mill"] == item["mill"]
                    and link["payment_day"] == item["scheduled_day"]
                    and link["invoiced_cents"] == item["open_cents"] == cents + item["remaining_cents"]
                    and 0 < cents <= link["invoiced_cents"], "invalid conditional application")
            link["applied_cents"] = cents
            link["receipt"] = record(link, early["when"]["day"], 2, cents)
            received += cents
        require(received - prior_cash == early["offer"]["payment_cents"]
                and scheduled == book.balance(gross, prior_cash, before), "conditional receipt drift")
        snapshot(early["when"]["day"], 0, received-prior_cash)
        snapshots[-1]["conditional"] = True
        early["before_at"] = before
        if later:
            paid_at = book.head()
            saved = book.balance(gross, received, paid_at)
            conditional = book.certificate(paid_at)
            paid_total = received
            for event in later:
                day, before_day = event["day"], received
                for key, cents in event["by_invoice_cents"].items():
                    link = by_id[key]
                    require(link["payment_day"] == day and "settlement" not in link
                            and cents == link["invoiced_cents"] - link.get("applied_cents", 0) > 0,
                            "incorrect remaining invoice amount")
                    if link["receipt"] is None:
                        link["receipt"] = record(link, day, 1, cents)
                    else:
                        require("applied_cents" in link, "repeated scheduled receipt")
                        link["settled_cents"] = cents
                        link["settlement"] = record(link, day, 3, cents)
                    received += cents
                require(received - before_day == event["received_cents"] and gross - received == event["open_cents"],
                        "scheduled settlement drift")
                snapshot(day, 0, received - before_day)
                snapshots[-1]["conditional"] = True
            require(book.balance(gross, paid_total, paid_at) == saved, "conditional balance drifted")
        if schedule:
            require(gross - received == schedule["open_cents"], "wrong closing receivable")
            schedule["payment_balance"] = "conditional" if later else "closing"
    book.check_sales([x["sale"] for x in links if x["sale"]])
    require(frozen == book.balance(gross, 0, at), "early receivable drifted")
    result.update(report=book.verify(locator, original, conditional),
                  status="verified_sim_early_payment" if early else "verified_sim_sale",
                  historical_at=at, fa_calls=book.calls)
    return result


def native_models(root):
    import buyer_balances
    return build_oracle(root), buyer_balances.reference(root)


def pricing_tools(root):
    source, _ = export_source(root)
    verifier = build_programs(root, source, journal=False) / "fa-verify"
    return native_models(root), verifier


def check_deadlines(programs, native, root):
    import mill_cash_fa as audit

    prior = root / "deferred sale.json"
    raw = subprocess.check_output([audit.episode(), "--mills", "--funds", "1470100", "100",
                                   "43", "10", "1000", "2", "A:320:10:1600:30", "B:320:10:1600:61",
                                   "--debtors", "P:1200000:0:0:0:0:0:A", "Q:1200000:0:0:0:0:0:B"], timeout=120)
    prior.write_bytes(raw)
    terms = ["--mills", "43", "10", "1000", "2", "A:320:10:3200:61", "B:320:10:3200:61"]

    def command(day, closed="-", target="contingency", bids=terms):
        return ["--least-payment", closed, target, str(prior), "nominal", "--by-day", day, *bids]

    result = compare_mills(programs, native, root / "deadline", command("60"))
    choice, payment = result["collection_choice"], result["early_payment"]
    require(choice["status"] == "conditional" and choice["at_issue_cents"] == 480000
            and choice["early_payment_reduction_cents"] == 240000
            and choice["when"] == payment["when"] == {"day": 30, "phase": "after_collections"}
            and choice["least_payment"]["through"]["day"] == 60
            and payment["offer"]["payments"][0]["debtor"] == "Q"
            and [s["open_cents"] for s in result["snapshots"]] == [960000, 480000, 240000]
            and result["snapshots"][-1]["conditional"], "incorrect deadline journal")
    settled = compare_mills(programs, native, root / "settled", ["--settle-through", "61", *command("60")])
    schedule = settled["settlement"]
    [last] = schedule["events"]
    [partial] = [d for d in settled["deliveries"] if "settlement" in d]
    proof = settled["report"]
    require(settled["snapshots"][:-1] == result["snapshots"]
            and settled["snapshots"][-1] == {"day": 61, "received_cents": 240000,
                                             "open_cents": 0, "invoiced_cents": 0, "conditional": True}
            and partial["applied_cents"] == partial["settled_cents"] == 240000
            and last["by_invoice_cents"] == {partial["invoice"]: 240000}
            and last["original_receipt_cents"] == 480000
            and schedule["cash_ahead_cent_days"] == 31 * 240000
            and schedule["cash_ahead_cents"] == schedule["open_cents"] == 0
            and schedule["room_by_buyer_cents"] == {"P": 1200000, "Q": 1200000}
            and proof["invoiced"]["known_at"] < partial["receipt"]["recorded_at"]
            == proof["conditional"]["known_at"] < partial["settlement"]["recorded_at"]
            == proof["closing"]["known_at"], "duplicate receipt or missing conditional balance")
    idle = root / "no-payment"
    for cmd, status in [(command("61"), "wait"), (command("60", "-", "minimum_harvest"), "ready"),
                        (command("60", "B", "minimum_harvest"), "wait"),
                        (command("60", bids=[*terms[:-1], "B:220:10:3200:61"]), "unavailable")]:
        skip = compare_mills(programs, native, idle, cmd)
        require(skip["status"] == "sim_" + status and skip["collection_choice"]["status"] == status
                and not idle.exists() and not skip["report"] and not skip["fa_calls"]
                and not skip["snapshots"] and "early_payment" not in skip, "spurious deadline payment")
    invalid = [
        (command("1", "A"), "contingency covers every closure"),
        (command("60", "-", "complete"), "expected a funded harvest target"),
        (["--least-payment", "-", "contingency", str(prior), "nominal", *terms],
         "least payment requires --by-day"),
        (command("60", "C", "minimum_harvest"), "unknown mill closure"),
    ]
    for cmd, reason in invalid:
        try:
            compare_mills(programs, native, idle, cmd)
        except ValueError as error:
            require(str(error) == reason and not idle.exists(), f"wrong deadline refusal for {reason}")
        else:
            raise ValueError("accepted invalid deadline selection")
    require(prior.read_bytes() == raw, "prior changed during deadline choice")
    return {"selected_day": 30, "payment_cents": 240000, "skipped": 4, "refused": len(invalid),
            "settlement": schedule, "settled_proof": proof,
            "snapshots": result["snapshots"], "proof": result["report"]}


def self_test(programs, native, root):
    import mill_cash_fa as audit

    def run(label, command):
        return compare_mills(programs, native, root / label, command.split())

    split = run("split", "nominal --mills 43 10 0 2 A:370:10:1000:1 B:400:50:3200:61 "
                "--debtors P:1120000:110000:0:110000:0:1:A+B")
    require(split["snapshots"] == [
        {"day": 1, "invoiced_cents": 1010000, "received_cents": 0, "open_cents": 1010000},
        {"day": 1, "invoiced_cents": 0, "received_cents": 350000, "open_cents": 660000},
        {"day": 61, "invoiced_cents": 0, "received_cents": 660000, "open_cents": 0},
    ], "prior principal counted as revenue or dates netted")
    require(sorted(row["tonnes"] for row in split["deliveries"]) == [600, 1000, 1600]
            and split["checked_sale"]["buyers"][0]["collections"][0]["prior_paid_cents"] == 110000,
            "missing split or prior receipt")

    unpaid = run("unpaid", "nominal --mills 43 10 1000 2 A:320:10:3200:open B:370:10:1200:1")
    require(unpaid["snapshots"][-1]["open_cents"] == 600000
            and all((d["receipt"] is None) == (d["mill"] == "A") for d in unpaid["deliveries"]),
            "open delivery treated as cash")
    bids = " --mills 43 10 1000 2 A:320:10:3200:730 B:400:50:3200:61"
    nominal = run("nominal", "nominal" + bids.replace("--mills", "--mills --funds 700100 100"))
    dated = run("dated", "receipt_pv" + bids)
    for report, mill, day in [(nominal, "A", 730), (dated, "B", 61)]:
        require({x["mill"] for x in report["deliveries"]} == {mill}
                and report["snapshots"][-1] == {"day": day, "invoiced_cents": 0,
                    "received_cents": 960000, "open_cents": 0}, "wrong assignment or date")
    empty = run("idle", "nominal --mills 0 10 0 2 A:320:10:3200:1")
    require(empty["status"] == "no_positive_invoice" and empty["stranded_tonnes"] == 3200
            and not (root / "idle").exists(), "idle fleet created a book")
    invalid = ["other" + bids, "nominal" + bids + " --book real",
               "nominal" + bids + " --full-cut", "receipt_pv" + bids + " --receipt-pv"]
    for args in invalid:
        try:
            mill_command(args.split())
        except ValueError:
            continue
        raise ValueError("accepted unsupported options")
    require(nominal["checked_sale"]["funding"]["harvest"]["worst_gap_cents"] == 70000,
            "lost funding terms")
    prior = root / "first cut.json"
    raw = subprocess.check_output([audit.episode(), "--mills", "--funds", "700100", "100",
                                   "43", "10", "1000", "2", "A:320:10:3200:61", "B:320:10:0:61",
                                   "--debtors", "P:1120000:0:0:0:0:0:A+B"], timeout=120)
    prior.write_bytes(raw)
    base = [str(prior), "nominal", "--mills", "43", "10", "1000", "2",
            "A:370:10:3200:61", "B:320:10:3200:730"]
    command = ["--early-payment", "1", "after_invoices", "-", "harvest", *base]
    early = compare_mills(programs, native, root / "early", command)
    amounts = sorted(d["applied_cents"] for d in early["deliveries"])
    require(amounts == [375650, 480000] and early["snapshots"][-1] == {
        "day": 1, "invoiced_cents": 0, "received_cents": 855650, "open_cents": 104350, "conditional": True}
        and early["early_payment"]["offer"]["replay"]["selected"]["funding"]["funded_choice"]
        == "harvest" and prior.read_bytes() == raw, "conditional application or input drift")
    for selection, reason in [
            ("61 after_collections - harvest", "no conditional payment"),
            ("1 after_invoices - contingency", "no conditional payment"),
            ("1 after_invoices A contingency", "contingency covers every closure"),
            ("1 after_invoices A harvest", "no conditional payment"),
            ("7 after_collections - complete", "no funded snapshot"),
            ("1 after_invoices C complete", "unknown mill closure")]:
        try:
            compare_mills(programs, native, root / "refused", ["--early-payment", *selection.split(), *base])
        except ValueError as error:
            require(reason in str(error) and not (root / "refused").exists(), "wrong selection refusal")
        else:
            raise ValueError("accepted unavailable early payment")
    verified = [split, unpaid, nominal, dated]
    return {
        "verified": [{"choice": x["choice"], "source": x["report_sha256"], "calls": x["fa_calls"],
                      "snapshots": x["snapshots"], "proof": x["report"]} for x in verified],
        "skipped_empty": True, "refused": len(invalid),
        "deadline": check_deadlines(programs, native, root),
        "early": {"amounts": amounts, "refused": 6, "snapshots": early["snapshots"],
                  "calls": early["fa_calls"], "proof": early["report"]},
    }


def session(root, programs, args, destination=None, *, prepared=None):
    cli, verifier = programs
    controls = args == ["--self-test"]
    if controls and destination is None:
        destination = root / "proofs"
    with tempfile.TemporaryDirectory(prefix="books-", dir=root) as tmp:
        directory = Path(tmp)
        if not args or controls:
            source = directory / "example"
            result = exercise(cli, verifier, source)
        else:
            source = directory / "sale"
            if prepared is None:
                prepared = prepare_mills(native_models(root), args)
            result = post_mills(programs, source, prepared)
        if controls:
            result["comparisons"] = self_test(programs, native_models(root), directory)
        if destination is not None and result["report"]:
            export_proofs(source, destination, result["report"])
            if controls:
                try:
                    export_proofs(source, destination, result["report"])
                except FileExistsError:
                    pass
                else:
                    raise ValueError("replaced a proof directory")
    if destination is not None and result["report"]:
        require(not directory.exists(), "scratch book still present")
        cold_check(verifier, destination, result["report"], controls)
        result["verified_after_removal"] = True
    return result


def run_session(root, args, destination):
    pinned = prepared = None
    if args[:1] in (["--from-sale"], ["--early-payment"], ["--least-payment"], ["--settle-through"]):
        # Don't compile the journal tools for a refused or empty sale,
        # or when the planner recommends no advance.
        raw = saved_input(args)
        pinned = export_source(root)
        native = native_models(root)
        prepared = prepare_mills(native, args, saved=raw)
        if "status" in prepared:
            build = {"commit": PIN, "tree": pinned[1], "profile": "dev",
                     "sha256": {p.name: sha(p) for p in native}}
            return build, prepared
    cli, verifier, build = binaries(root, pinned)
    return build, session(root, (cli, verifier), args, destination, prepared=prepared)


def main():
    args = sys.argv[1:]
    if args[:1] == ["--reprice-proof"]:
        import verified_cut

        inputs = verified_cut.preflight(args[1:])
        with build_space("forest-reprice-") as root:
            result = verified_cut.reprice(*pricing_tools(root), args[1:], inputs=inputs)
        print(json.dumps(result, sort_keys=True))
        return
    if args[:1] == ["--verify-proof"]:
        require(len(args) == 4, "expected --verify-proof TRUSTED.json PROOF_DIR FA_VERIFY")
        print(json.dumps(verify_export(*map(Path, args[1:])), sort_keys=True))
        return
    destination = None
    if args[:1] == ["--proof-out"]:
        require(len(args) >= 2 and not args[1].startswith("--"), "expected a new proof directory")
        destination = Path(args[1]).absolute()
        require(not destination.exists() and not destination.is_symlink(), "proof path already exists")
        args = args[2:]
    through, selection = settlement_args(args)
    if selection[:1] in (["--early-payment"], ["--least-payment"]):
        when, *_ = early_command(selection)
        if through is not None and when:
            require(through >= when["day"], "settlement before payment")
    elif args and args != ["--self-test"] and args[0] != "--from-sale":
        mill_command(args)
    with build_space("forestry-fa-") as root:
        build, report = run_session(root, args, destination)
    print(json.dumps({"scope": "Sim scratch book with fixture reviewer, no real approvals",
                      "build": build, "example": report}, sort_keys=True))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, TypeError, OSError, subprocess.SubprocessError) as error:
        raise SystemExit(f"scratch comparison failed: {error}") from error
