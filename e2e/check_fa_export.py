"""Check a real saved Sim handoff. Supply TRUSTED.json PROOF_DIR FA_VERIFY."""
import hashlib
import json
import subprocess
import sys
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory

CLI = Path(__file__).with_name("fa_scratch.py").resolve()
sys.path.insert(0, str(CLI.parent))
import fa_scratch
import timber_balance


def sha(data):
    return hashlib.sha256(data).hexdigest()


def check(comparison, directory, verifier):
    raw = comparison.read_bytes()
    files = {p.name: p.read_bytes() for p in directory.iterdir()}
    executable = verifier.resolve(strict=True)
    binary = sha(executable.read_bytes())
    example = json.loads(raw)["example"]
    report = example["report"]
    phases = ["invoiced", "conditional", "closing"] if "conditional" in report else ["invoiced", "closing"]
    refused = []

    def run(label, reason=None, *, document=raw, contents=files, program=executable):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            saved, folder = root / "trusted.json", root / "proof"
            saved.write_bytes(document)
            folder.mkdir()
            for filename, data in contents.items():
                (folder / filename).write_bytes(data)
            result = subprocess.run(
                [sys.executable, "-BI", CLI, "--verify-proof", saved.name, folder.name, program],
                cwd=root, env={"PATH": ""}, capture_output=True, text=True, timeout=60, check=False)
            assert {p.name for p in root.iterdir()} == {saved.name, folder.name}
            assert saved.read_bytes() == document
            assert {p.name: p.read_bytes() for p in folder.iterdir()} == contents
            if reason is not None:
                assert result.returncode == 1 and not result.stdout and reason in result.stderr, (label, result)
                refused.append(label)
                return
            assert result.returncode == 0, result.stderr
            answer = json.loads(result.stdout)
            assert answer["status"] == "verified_sim_reports"
            assert answer["comparison_sha256"] == sha(raw) and answer["verifier_sha256"] == binary
            assert answer["public_key"] == report["public_key"]
            assert answer["reports"] == [
                {"stage": p, "certificate": report[p]["certificate"], "known_at": report[p]["known_at"]}
                for p in phases]
            if "snapshots" in example:
                gross = example["snapshots"][0]["invoiced_cents"]
                total = gross - example["snapshots"][-1]["open_cents"]
            else:
                gross, total = example["invoice_cents"], example["paid_cents"]
            amounts = {"invoiced": 0, "closing": total}
            if "conditional" in phases:
                amounts["conditional"] = gross - next(s["open_cents"] for s in example["snapshots"]
                                                      if s.get("conditional"))
            previous = 0
            for stage in phases:
                cash = amounts[stage]
                assert answer["balances"][stage] == {
                    "invoiced_cents": gross, "cash_cents": cash,
                    "new_cash_cents": cash-previous, "open_cents": gross-cash}
                previous = cash

    run("original")
    run("extra", "extra proof files", contents={**files, "other.fab": b""})
    run("swapped", "changed invoiced.fab", contents={**files, "invoiced.fab": files["closing.fab"]})
    for filename, data in sorted(files.items()):
        run("missing-" + filename, "incomplete", contents={k: v for k, v in files.items() if k != filename})
        run("damaged-" + filename, "changed " + filename, contents={**files, filename: data[:-1]})
    run("duplicate", "duplicate JSON field", document=b'{"example":null,' + raw.lstrip()[1:])
    run("skipped", "no exported reports", document=b'{"example":{"report":null}}')
    run("no-verifier", "expected an executable fa-verify", program="./absent")
    doc = json.loads(raw)
    proof = doc["example"]["report"]
    proof["closing"]["known_at"] = proof["invoiced"]["known_at"]
    run("order", "invalid integer", document=json.dumps(doc).encode())
    proof["closing"]["known_at"] = report["closing"]["known_at"] + 1
    run("false-sequence", "identity or sequence", document=json.dumps(doc).encode())
    doc = json.loads(raw)
    edited = doc["example"]
    if "snapshots" in edited:
        last = edited["snapshots"][-1]
        last["received_cents"] -= 1
        last["open_cents"] += 1
        run("false-cash", "incorrect timber snapshots", document=json.dumps(doc).encode())
    else:
        edited["paid_cents"] -= 1
        edited["remaining_cents"] += 1
        run("false-cash", "FA differs from closing", document=json.dumps(doc).encode())
    if "conditional" in report:
        doc = json.loads(raw)
        del doc["example"]["report"]["conditional"]
        run("downgrade", "incorrect conditional report coverage", document=json.dumps(doc).encode(),
            contents={k: v for k, v in files.items() if not k.startswith("conditional.")})
        doc = json.loads(raw)
        doc["example"]["settlement"]["open_cents"] += 1
        run("false-remainder", "incorrect remaining settlement", document=json.dumps(doc).encode())
    for field in ("public_key", "certificate"):
        doc = json.loads(raw)
        proof = doc["example"]["report"]
        row = proof if field == "public_key" else proof["closing"]
        row[field] = ("0" if row[field][0] != "0" else "1") + row[field][1:]
        run(field, "expected verified report", document=json.dumps(doc).encode())
    # Probe parsing of recomputed rows separately from actual proof failures.
    original = fa_scratch.cold_check(executable, directory.absolute(), report)["closing"]
    faults = []
    for field, value in [("unit", 1), ("code", "9999"), ("debits_pending", "1"),
                         ("credits", "01"), ("debits", "0"), ("duplicate", None)]:
        checks = deepcopy(original)
        ar = next(c for c in checks if c["check"] == "trial_balance_row" and c["detail"]["code"] == "1200")
        if field == "duplicate":
            checks.append(ar)
        else:
            ar["detail"][field] = value
        try:
            timber_balance.stock(checks, report["closing"])
        except ValueError:
            faults.append(field)
        else:
            raise AssertionError(field)
    assert sha(executable.read_bytes()) == binary
    print(json.dumps({"stages": phases, "comparison_sha256": sha(raw), "verifier_sha256": binary,
                      "refused": refused, "row_refusals": faults}, sort_keys=True))


if __name__ == "__main__":
    if len(sys.argv) != 4 or not __debug__:
        raise SystemExit(__doc__)
    check(*map(Path, sys.argv[1:]))
