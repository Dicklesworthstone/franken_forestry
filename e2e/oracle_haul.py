"""Exercise the real ingest CLI with one synthetic oracle input and concurrent retries."""

from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
INGEST = ["--manifest-path", "ingest/Cargo.toml", "-p", "fforest-ingest"]
PIN = hashlib.sha256(b"synthetic oracle fixture").hexdigest()


def binary(*args):
    result = subprocess.run(
        ["cargo", "build", "-j", "2", "--locked", "--message-format=json-render-diagnostics", *args],
        cwd=ROOT, check=True, stdout=subprocess.PIPE,
    )
    paths = [event["executable"] for event in map(json.loads, result.stdout.splitlines())
             if event.get("executable") and event["target"]["name"] == args[-1]]
    assert len(paths) == 1, paths
    return paths[0]


def fixture(path):
    subprocess.run(
        ["cargo", "test", "-j", "2", "--locked", *INGEST, "--test", "oracle_lane",
         "staging_cli_keeps_first_capture_and_refuses_partial_retry", "--", "--exact"],
        env=dict(os.environ, FFOREST_ORACLE_FIXTURE_DIR=str(path)), cwd=ROOT, check=True,
    )
    assert (path / "sources.toml").is_file()


def staged(ingest, path):
    def run(operator, pin=PIN, exit_code=0):
        process = subprocess.run(
            [ingest, "--staging", ".", "landbase", "compile", "--sources", "sources.toml",
             "--producer", "oracle", "--corpus-manifest", "manifest.json",
             "--csv-dir", "input csv", "--oracle-version", "synthetic",
             "--oracle-sha256", pin, "--captured-by", operator],
            cwd=path, capture_output=True, timeout=30,
        )
        assert process.returncode == exit_code, (process.returncode, process.stdout, process.stderr)
        assert process.stdout.count(b"\n") == 1 and process.stdout.endswith(b"\n")
        result = json.loads(process.stdout)
        assert result["leaf"] == "landbase compile"
        if exit_code:
            assert result["staged"] == []
            return result["refusal"]["code"]
        assert result["refusal"] is None
        ((fmt, root),) = result["staged"]
        assert fmt == "FMT-LB-1" and len(root) == 64
        return root

    with ThreadPoolExecutor(8) as pool:
        roots = list(pool.map(run, [f"operator-{i}" for i in range(8)]))
    root = roots[0]
    assert roots == [root] * 8
    parent = path / "staging/FMT-LB-1"
    directory = parent / root
    assert list(parent.iterdir()) == [directory]
    files = {p.name: p.read_bytes() for p in directory.iterdir()}
    assert set(files) == {"artifact.lb1", "manifest.json", "oracle_capture.json",
                          "receipts.json", "table_roots.json"}
    first = json.loads(files["oracle_capture.json"])
    assert first["outputs"] == root and "--captured-by operator-" in first["command"]
    assert run("repeat") == root
    assert run("other", "0" * 64, 8) == "FFOREST-REF-218"
    receipts = directory / "receipts.json"
    saved = path / "saved-receipts.json"
    receipts.rename(saved)
    assert run("repeat", exit_code=5) == "FFOREST-REF-553"
    assert not receipts.exists()
    saved.rename(receipts)
    assert files == {p.name: p.read_bytes() for p in directory.iterdir()}
    assert not (path / "exchange").exists()
    print(f"STAGING PASS root={root} writers=8 retry=identical pin=218 missing=553")
    return root, files["artifact.lb1"]


def main():
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "oracle fixture"
        fixture(path)
        staged(binary(*INGEST, "--bin", "fforest-ingest"), path)


if __name__ == "__main__":
    main()
