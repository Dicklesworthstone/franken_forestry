"""BD-106. Probe the real validator and detached export route without running FVS."""

import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent))
from oracle_haul import INGEST, ROOT, binary

FIX = ROOT / "ingest/crates/fforest-ingest/tests/fixtures/oralic"
DOC = ROOT / "docs/delivery"
REV = "5315d09e24c56b403341e6ced7c5335d50b5e80f"
TEST_REV = "5315d09e00000000000000000000000000000001"
TEST = "leaves::tests::license_check_leaf_blocks_raw_t3_264_and_checks_oralic_526"


def executable(var, *args):
    if var not in os.environ:
        return binary(*args)
    path = shutil.which(os.environ[var])
    if not path:
        raise FileNotFoundError(var)
    return str(Path(path).absolute())


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check(work, fixture, log):
    rider = DOC / "OPEN-SUB-RIDER.md"
    grow = FIX / "OPEN-GROW-13.fixture.md" if fixture else DOC / "OPEN-GROW-13.md"
    sbom = FIX / "oracle-sbom.fixture.toml" if fixture else DOC / "oracle-sbom.toml"
    rev = TEST_REV if fixture else REV
    stub = work / "match.toml"
    stub.write_text((FIX / "fvs-build-match.fixture.toml").read_text().replace(TEST_REV, rev))
    mismatch = FIX / "fvs-build-mismatch.fixture.toml"
    invalid = work / "bad-decision.md"
    invalid.write_text((FIX / "OPEN-GROW-13.fixture.md").read_text().replace(
        'decision = "Pending"', 'decision = "Maybe"'))
    controls = work / "controls"
    corpus, raw = controls / "corpus.json", controls / "raw_nvel.f"
    metadata = FIX / "oracle-sbom.fixture.toml"
    subprocess.run(["cargo", "test", "-j", "2", "--locked", *INGEST, "--lib", TEST, "--", "--exact"],
                   cwd=ROOT, env=dict(os.environ, FFOREST_ORALIC_FIXTURE_DIR=str(controls)),
                   check=True, stdout=subprocess.PIPE)
    assert corpus.is_file() and raw.is_file()
    failures = 0
    tools = {}

    def step(name, inputs, expected, probe, *, records=False):
        nonlocal failures
        observed = {}
        missing = [p.name for p in inputs if not p.is_file()]
        hashes = [(p.name, digest(p) if p.is_file() else None) for p in inputs]
        if records and not fixture and missing:
            verdict = "blocked"
            observed["missing"] = missing
        else:
            try:
                assert not missing, missing
                probe(observed)
                assert all(observed[k] == v for k, v in expected.items()), expected
                verdict = "pass"
            except (AssertionError, OSError, KeyError, TypeError, ValueError,
                    subprocess.SubprocessError) as err:
                verdict = "fail"
                observed["error"] = f"{type(err).__name__} {err}"[:240]
        failures += verdict != "pass"
        line = json.dumps(dict(
            bead="BD-106", ts=datetime.now(timezone.utc).isoformat(), step=name,
            fixture=fixture, source=("delivery" if records and not fixture else "control"),
            input_sha256=hashlib.sha256(json.dumps(hashes).encode()).hexdigest(),
            expected=expected, observed=observed, verdict=verdict,
            exit_code=observed.get("exit", 0 if verdict == "pass" else 8)), separators=(",", ":"))
        print(line, flush=True)
        print(line, file=log, flush=True)

    def invoke(out, args, *, parent=False):
        if "ingest" not in tools:
            tools["ingest"] = executable("FFOREST_INGEST_BIN", *INGEST, "--bin", "fforest-ingest")
        if parent and "main" not in tools:
            tools["main"] = executable("FFOREST_BIN", "-p", "fforest-cli", "--bin", "fforest")
        env = dict(os.environ, FFOREST_DATA_ROOT=str(work), FFOREST_INGEST_BIN=tools["ingest"],
                   FFOREST_STORE=str(work / "store"))
        cmd = ([tools["main"], "data", "license-check", "--json"] if parent else
               [tools["ingest"], "--staging", work, "license-check"])
        proc = subprocess.run([*cmd, *args], cwd=work, env=env, capture_output=True, timeout=30)
        out.update(program=Path(cmd[0]).name, exit=proc.returncode)
        assert proc.stdout.endswith(b"\n") and proc.stdout.count(b"\n") == 1, "expected one P-8 line"
        row = json.loads(proc.stdout)
        if parent:
            # Compare the parent's response with the actual child line kept in
            # the private CAS. This also rules out a refusal in argument parsing.
            child = dict(leaf="license-check", refusal=row, staged=[]) if proc.returncode else row
            saved = [p for p in (work / "store/cas").glob("*/*") if p.is_file()
                     and p.read_bytes().startswith(b'{"leaf":') and json.loads(p.read_bytes()) == child]
            assert len(saved) == 1, "missing matching child result in CAS"
            out["child"] = saved[0].name
            row = child
        assert row["leaf"] == "license-check"
        if proc.returncode:
            assert row["staged"] == []
            out.update(code=row["refusal"]["code"], where=row["refusal"]["where"])
            return
        assert row["refusal"] is None
        ((fmt, root),) = row["staged"]
        assert fmt == "FMT-DATASRC-1" and re.fullmatch("[0-9a-f]{64}", root)
        out["report"] = root
        return json.loads((work / "staging" / fmt / root / "payload.json").read_bytes())

    def review(out, build=None):
        args = ["--oralic-sbom", sbom, "--oralic-decisions", f"{rider},{grow}"]
        if build:
            args.extend(["--oralic-builds", build])
        report = invoke(out, args)
        if build == mismatch:
            assert "source_rev=deadbeef" in out["where"]
            return
        assert {d["open_id"] for d in report["decisions"]} == {"OPEN-GROW-13", "OPEN-SUB-RIDER"}
        assert report["verified_build_revs"] == ([rev] if build else [])
        rows = {c["name"]: c for c in report["components"]}
        assert rows.keys() == {"FVS", "NVEL"}
        assert all(c["source_rev"] == rev and c["version"] == "2027.1.1" for c in rows.values())
        if not fixture:
            assert all(len(set(c["terms_sha256"])) > 1 for c in rows.values()), "placeholder terms"
        out.update(revision=rev, fvs=True, nvel=rows["NVEL"]["disposition"])
        assert rows["FVS"]["disposition"] == "held"
        assert report["defaults"]["nvel_lift_allowed"] is False
        assert report["defaults"]["binary_export_allowed"] is False

    def export(out, member):
        report = invoke(out, ["--corpus", corpus, "--export-path", member], parent=True)
        if member == metadata:
            assert report["corpus_id"] == json.loads(corpus.read_bytes())["corpus_id"]
            assert report["member_digests"] == [[member.name, digest(member)]]

    def bad_decision(out):
        invoke(out, ["--oralic-sbom", metadata, "--oralic-decisions", invalid])
        assert "/line=" in out["where"] and "/key=decision" in out["where"]

    records = [sbom, rider, grow]
    step("check_repo_files", records, dict(exit=0), review, records=True)
    step("stub_receipt_match", records + [stub], dict(exit=0), lambda o: review(o, stub), records=True)
    step("stub_receipt_mismatch", records + [mismatch], dict(exit=6, code="FFOREST-REF-526"),
         lambda o: review(o, mismatch), records=True)
    step("raw_t3_export", [corpus, raw], dict(exit=7, code="FFOREST-REF-264"), lambda o: export(o, raw))
    step("metadata_export", [corpus, metadata], dict(exit=0), lambda o: export(o, metadata))
    step("no_fvs_binary", [], dict(fvs_on_path=False),
         lambda o: o.update(fvs_on_path=any(shutil.which(p) for p in ("FVSsn", "FVS", "fvs"))))
    step("sbom_nvel_held", records, dict(exit=0, fvs=True, nvel="held"), review, records=True)
    step("semantic_error_218", [metadata, invalid], dict(exit=8, code="FFOREST-REF-218"), bad_decision)
    return 8 if failures else 0


if __name__ == "__main__":
    if not __debug__:
        sys.exit("this test requires assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fixture", action="store_true", help="use synthetic source rows in a separate log")
    synthetic = parser.parse_args().fixture
    log_dir = Path(os.environ.get("E2E_LOG_DIR", ROOT / "e2e/logs"))
    log_dir.mkdir(parents=True, exist_ok=True)
    name = "data_oracle_licence.fixture.jsonl" if synthetic else "data_oracle_licence.jsonl"
    with TemporaryDirectory() as directory, (log_dir / name).open("w") as stream:
        sys.exit(check(Path(directory), synthetic, stream))
