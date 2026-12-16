"""Run the FA CLI on disposable, simulated forestry data only. No registered pin."""
import base64
from datetime import date, timedelta
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from stand_cash_fa import PIN, ROOT, build_oracle, export_source, require


def sha(path):
    with path.open("rb") as stream:
        digest = hashlib.sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
        return digest.hexdigest()


def binaries(scratch):
    source, tree = export_source(scratch)
    target = scratch / "native"
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_BUILD_DIR=str(target),
               CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0")
    subprocess.run(["cargo", "build", "-j", "2", "--locked", "-p", "fa-cli", "--bin", "fa",
                    "-p", "fa-verify", "--bin", "fa-verify",
                    "--config", 'profile.dev.package."*".opt-level=0'],
                   cwd=source, env=env, check=True)
    programs = [target / "debug" / name for name in ("fa", "fa-verify")]
    tables = [source / "registries" / f"{name}.toml"
              for name in ("units", "conversion_laws", "rounding_laws", "exit_codes")]
    files = [*programs, *tables, source / "Cargo.lock", source / "rust-toolchain.toml"]
    manifest = dict(commit=PIN, tree=tree, profile="dev", sha256={p.name: sha(p) for p in files},
                    rustc=subprocess.check_output(["rustc", "-Vv"], cwd=source, text=True),
                    cargo=subprocess.check_output(["cargo", "-V"], cwd=source, text=True))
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
    legs = [dict(account=debit, side="debit", amount=usd(cents)),
            dict(account=credit, side="credit", amount=usd(cents))]
    if settle:
        legs[1]["settles"] = [dict(entry=settle, ordinal=0, amount=usd(cents))]
    return dict(effective_date=date, idempotency_key=key, legs=legs)


class Scratch:
    """Each call launches a fresh process. No existing book or external principal."""

    def __init__(self, directory, cli, verifier, periods):
        self.cli, self.verifier = cli, verifier
        self.root = directory.resolve()
        self.root.mkdir(mode=0o700)
        self.book = self.root / "sim"
        self.env = dict(HOME=str(self.root), TMPDIR=str(self.root), LC_ALL="C")
        self.calls = 0
        self.one("book", "create", "--name", "Forestry simulated test", "--base-unit", "USD")
        chart = [dict(code=code, name=label, type=kind, unit="USD") for code, label, kind in (
            ("1000", "Cash", "Asset"), ("1200", "Receivables", "Asset"),
            ("4000", "Timber sales", "Revenue"))]
        self.one("chart", "import", self.write("chart.json", dict(accounts=chart)))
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
                                capture_output=True, timeout=90)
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
        source = self.write(name + ".json", dict(simulation=True, detail=detail, intent=intent))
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
        return dict(entry=first["vid"], evidence=proof, certificate=first["certificate_digest"],
                    recorded_at=first["recorded_at"])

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

    def verify(self, locator, original):
        [replayed], _ = self.run("replay", locator)
        require(replayed == original, "historical certificate output changed")
        state = self.one("checkpoint", "create", "--grant", "witness", event="checkpoint_created")
        bundle, receipt = self.root / "report.fab", self.root / "report.receipt"
        head = self.head()
        produced = self.one("bundle", "produce", "--certificate", locator, "--state", state["oid"],
                            "--out", bundle, "--receipt-out", receipt, event="bundle_produced")
        require(produced["scope"] == "report"
                and produced["checkpoint_public_key"] == state["public_key"], "wrong checkpoint")
        changed = bytearray(bundle.read_bytes())
        changed[len(changed) // 2] ^= 1
        bad = self.root / "altered.fab"
        bad.write_bytes(changed)
        for path, code, status in [(bundle, 0, "verified"), (bad, 8, "failed")]:
            result = subprocess.run([self.verifier, "report", path, "--key", state["public_key"],
                                     "--receipt", receipt, "--expect", locator[2:], "--json"],
                                    cwd=self.root, env=self.env, capture_output=True, timeout=90)
            verdict = json.loads(result.stdout)
            require(result.returncode == code and verdict["verdict"] == status,
                    f"bundle verification {status} expected, got {result.returncode}")
            if not code:
                require({"canonical_report", "production_receipt", "report_bundle"}
                        <= {c["check"] for c in verdict["checks"]}, "incomplete offline verification")
        _, events = self.run("verify", "book")
        require(events[-1]["event"] == "book_verification" and events[-1]["data"]["green"] is True
                and self.head() == head, "book verification changed state or failed")
        return dict(report_sha256=hashlib.sha256(original).hexdigest(),
                    bundle_sha256=sha(bundle), receipt_sha256=sha(receipt),
                    verified_exit=0, modified_exit=8)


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
    return dict(sale=sale, receipt=receipt, sale_key=key, invoice_cents=960000, paid_cents=959999,
                remaining_cents=1, plan_retries=2, direct_retries=2, journal_sales=1,
                refused=["FA-REF-086", "FA-REF-032"], historical_at=at, report=verified,
                fa_calls=book.calls)


def mill_command(args):
    if len(args) < 7 or args[0] not in ("nominal", "receipt_pv") or args[1] != "--mills":
        raise ValueError("expected nominal|receipt_pv --mills TRUCKS QUEUE BPS FREIGHT BID...")
    choice, *command = args
    flags = [a for a in command[1:] if a.startswith("--")]
    require(flags in ([], ["--debtors"], ["--roads"], ["--debtors", "--roads"]),
            "allow only bids, optional debtors and roads")
    if choice == "receipt_pv":
        command.insert(next((i for i, a in enumerate(command) if a in flags), len(command)),
                       "--receipt-pv")
    return choice, command


def check_items(book, links):
    rows = book.one("open-items", "--account", "1200", event="open_items")["items"]
    items = {row["entry"]: row for row in rows}
    expected = {record["entry"] for link in links for record in (link["sale"], link["receipt"])
                if record is not None}
    require(len(items) == len(rows) == len(expected) and items.keys() == expected,
            "missing or extra receivable leg")
    for link in links:
        invoice, payment = link["sale"], link["receipt"]
        if invoice is None:
            continue
        debit = items[invoice["entry"]]
        gross = link["invoiced_cents"]
        amount = gross if payment else 0
        require(debit["original"] == usd(gross) and debit["open"] == usd(gross - amount)
                and debit["applied"] == usd(amount) and debit["side"] == "debit",
                "incorrect amount applied to delivery")
        if not payment:
            require(not debit["applications"], "unexplained application")
            continue
        [applied] = debit["applications"]
        credit = items[payment["entry"]]
        require(applied["live"] is True and applied["entry"] == payment["entry"]
                and applied["amount"] == usd(amount) and credit["side"] == "credit"
                and credit["applied_out"] == usd(amount) and credit["open"] == usd(0),
                "payment applied to wrong invoice")


def compare_mills(programs, native, directory, args):
    import mill_cash_fa as audit

    choice, command = mill_command(args)
    raw = subprocess.check_output([audit.episode(), *command], timeout=120)
    verified = audit.audit(native, raw)
    summary = next(c for c in verified["cases"] if c["closed"] is None and c["choice"] == choice)
    doc = json.loads(raw)
    case = (doc if choice == "nominal" else doc[choice])["cases"][0]
    require(case["closed"] is None, "expected the all-open assignment")
    result = dict(choice=choice, report_sha256=verified["report_sha256"], terms=verified["terms"],
                  shipped_tonnes=case["shipped_tonnes"], stranded_tonnes=case["stranded_tonnes"],
                  outcome=case["comparison"]["outcome"], checked_sale=summary, deliveries=[],
                  snapshots=[], report=None, fa_calls=0)
    links, snapshots = result["deliveries"], result["snapshots"]
    epoch = date(2029, 1, 1)
    for row in case["comparison"]["sales"]:
        paid = row["paid_at"]
        day = None if paid is None else (paid - audit.START) // audit.DAY
        links.append(dict(invoice=row["invoice"], mill=row["mill"], tonnes=row["tonnes"],
                          invoiced_cents=row["invoiced_cents"], payment_day=day,
                          sale=None, receipt=None))
    if not summary["invoiced_cents"]:
        result["status"] = "no_positive_invoice"
        return result

    # One book covers only the new money in this assignment. Outstanding
    # prior debt and hypothetical collections never enter sales or cash.
    days = sorted({x["payment_day"] for x in links if x["payment_day"] is not None})
    dates = {d: epoch + timedelta(days=d) for d in [1, *days]}
    periods = [d.strftime("FY%Y-P%m") for d in dates.values()]
    book = Scratch(directory, *programs, periods)
    gross = received = 0

    def record(link, day, payment):
        part = int(payment)
        when = dates[day].isoformat()
        key = wire(f"fforest1:sim:txn:{link['invoice']}:harvest:{when[:7]}:g0:p{part}")
        target = link["sale"]["entry"] if payment else None
        request = journal(when, key, link["invoiced_cents"], target)
        detail = dict(report=verified["report_sha256"], invoice=link["invoice"], choice=choice)
        return book.post(f"{link['invoice']}-{part}", request, detail)

    def snapshot(day, issued, collected):
        book.balance(gross, received)
        check_items(book, links)
        snapshots.append(dict(day=day, invoiced_cents=issued, received_cents=collected,
                              open_cents=gross-received))

    for link in links:
        if link["invoiced_cents"]:
            link["sale"] = record(link, 1, False)
            gross += link["invoiced_cents"]
    snapshot(1, gross, 0)
    at = book.head()
    frozen = book.balance(gross, 0, at)
    locator, original = book.certificate(at)
    for day in days:
        before = received
        for link in links:
            if link["payment_day"] == day:
                link["receipt"] = record(link, day, True)
                received += link["invoiced_cents"]
        snapshot(day, 0, received-before)
    book.check_sales([x["sale"] for x in links if x["sale"]])
    require(snapshots == summary["calendar"] and received == summary["received_cents"]
            and gross - received == summary["open_cents"], "native and independent calendars differ")
    require(frozen == book.balance(gross, 0, at), "early receivable drifted")
    result.update(report=book.verify(locator, original), status="verified_sim_sale",
                  historical_at=at, fa_calls=book.calls)
    return result


def native_models(root):
    import buyer_balances
    return build_oracle(root), buyer_balances.reference(root)


def self_test(programs, native, root):
    def run(label, command):
        return compare_mills(programs, native, root / label, command.split())

    split = run("split", "nominal --mills 43 10 0 2 A:370:10:1000:1 B:400:50:3200:61 "
                "--debtors P:1120000:110000:0:110000:0:1:A+B")
    require(split["snapshots"] == [
        dict(day=1, invoiced_cents=1010000, received_cents=0, open_cents=1010000),
        dict(day=1, invoiced_cents=0, received_cents=350000, open_cents=660000),
        dict(day=61, invoiced_cents=0, received_cents=660000, open_cents=0),
    ], "prior principal counted as revenue or dates netted")
    require(sorted(row["tonnes"] for row in split["deliveries"]) == [600, 1000, 1600]
            and split["checked_sale"]["buyers"][0]["collections"][0]["prior_paid_cents"] == 110000,
            "missing split or prior receipt")

    unpaid = run("unpaid", "nominal --mills 43 10 1000 2 A:320:10:3200:open B:370:10:1200:1")
    require(unpaid["snapshots"][-1]["open_cents"] == 600000
            and all((d["receipt"] is None) == (d["mill"] == "A") for d in unpaid["deliveries"]),
            "open delivery treated as cash")
    bids = " --mills 43 10 1000 2 A:320:10:3200:730 B:400:50:3200:61"
    nominal = run("nominal", "nominal" + bids)
    dated = run("dated", "receipt_pv" + bids)
    for report, mill, day in [(nominal, "A", 730), (dated, "B", 61)]:
        require({x["mill"] for x in report["deliveries"]} == {mill}
                and report["snapshots"][-1] == dict(day=day, invoiced_cents=0,
                    received_cents=960000, open_cents=0), "wrong assignment or date")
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
    verified = [split, unpaid, nominal, dated]
    return dict(verified=[dict(choice=x["choice"], source=x["report_sha256"],
                               calls=x["fa_calls"], snapshots=x["snapshots"], proof=x["report"])
                          for x in verified], skipped_empty=True, refused=len(invalid))


def main():
    args = sys.argv[1:]
    if args and args != ["--self-test"]:
        mill_command(args)
    with tempfile.TemporaryDirectory(prefix="forestry-fa-") as tmp:
        root = Path(tmp)
        cli, verifier, build = binaries(root)
        if args == ["--self-test"]:
            report = exercise(cli, verifier, root / "example")
            report["comparisons"] = self_test((cli, verifier), native_models(root), root)
        elif args:
            report = compare_mills((cli, verifier), native_models(root), root / "sale", args)
        else:
            report = exercise(cli, verifier, root / "example")
    print(json.dumps(dict(scope="Sim scratch book with fixture reviewer, no real approvals",
                          build=build, example=report), sort_keys=True))


if __name__ == "__main__":
    main()
