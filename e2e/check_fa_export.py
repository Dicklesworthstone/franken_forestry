"""Check a real saved Sim handoff. Supply TRUSTED.json PROOF_DIR FA_VERIFY."""
import hashlib
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CLI = Path(__file__).with_name("fa_scratch.py").resolve()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def check(comparison, directory, verifier):
    raw = comparison.read_bytes()
    files = {p.name: p.read_bytes() for p in directory.iterdir()}
    executable = verifier.resolve(strict=True)
    binary = sha(executable.read_bytes())
    report = json.loads(raw)["example"]["report"]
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
    if "conditional" in report:
        doc = json.loads(raw)
        del doc["example"]["report"]["conditional"]
        run("downgrade", "incorrect conditional report coverage", document=json.dumps(doc).encode(),
            contents={k: v for k, v in files.items() if not k.startswith("conditional.")})
    for field in ("public_key", "certificate"):
        doc = json.loads(raw)
        proof = doc["example"]["report"]
        row = proof if field == "public_key" else proof["closing"]
        row[field] = ("0" if row[field][0] != "0" else "1") + row[field][1:]
        run(field, "expected verified report", document=json.dumps(doc).encode())
    assert sha(executable.read_bytes()) == binary
    print(json.dumps({"stages": phases, "comparison_sha256": sha(raw), "verifier_sha256": binary,
                      "refused": refused}, sort_keys=True))


if __name__ == "__main__":
    if len(sys.argv) != 4 or not __debug__:
        raise SystemExit(__doc__)
    check(*map(Path, sys.argv[1:]))
