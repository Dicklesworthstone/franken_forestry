"""Compile a synthetic oracle landbase and independently price its seasonal routes."""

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


def check_options(ingest, path):
    # None of these modes can honor every requested flag. Refuse before
    # even trying to open the deliberately absent source or tool files.
    csv = ["--csv-dir", "input csv", "--oracle-version", "synthetic", "--oracle-sha256", PIN]
    cases = [
        [*csv, "--terrain-subgrid", "smz"],
        [*csv, "--base", "0" * 64, "--ops", "ops.toml"],
        [*csv, "--work-dir", "work"],
        [*csv, "--recipe", "recipe"],
        [*csv, "--tools", "tools.toml"],
        ["--base-producer", "oracle"],
        ["--oracle-version", "synthetic"],
        ["--oracle-sha256", PIN],
        ["--csv-dir", "input csv", "--oracle-version", "synthetic"],
    ]
    for args in cases:
        result = subprocess.run(
            [ingest, "landbase", "compile", "--producer", "oracle", "--sources", "missing", *args],
            cwd=path, capture_output=True, timeout=30,
        )
        assert result.returncode == 2, (args, result.stdout, result.stderr)
        row = json.loads(result.stdout)
        assert row["staged"] == [] and row["refusal"]["code"] == "FFOREST-REF-110"
    assert not (path / "staging").exists() and not (path / "work").exists()
    print(f"OPTIONS PASS {len(cases)} conflicting or unused options refused before input reads")


def staged(ingest, path):
    check_options(ingest, path)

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


def seasonal_roads(path):
    # Six months via E1, five via E2, then neither road is available.
    network = path / "input csv/network.csv"
    header = network.read_text().splitlines()[0]
    network.write_text(
        header + "\n"
        "E1,N1,N2,48280320,GeodesicEllipsoid,Paved,20,63,true,census.tiger.roads.2025\n"
        "E2,N1,N2,96560640,GeodesicEllipsoid,AllWeather,10,1984,false,census.tiger.roads.2025\n"
    )


def haul(probe, root, artifact):
    header = f"oracle {root} 0 M1 4000 GeodesicEllipsoid E1 E1,E2 M1=0,0,0,1"

    def run(line, data=artifact, *, refuse=False):
        result = subprocess.run(
            [probe], input=line.encode() + b"\n" + data, capture_output=True, timeout=30,
        )
        if refuse:
            assert result.returncode != 0 and result.stdout == b"", (line, result.stdout)
            assert result.stderr and b"panicked" not in result.stderr, result.stderr
            return None
        assert result.returncode == 0, (line, result.stderr)
        assert result.stdout.count(b"\n") == 1
        return json.loads(result.stdout)

    base = run(header)
    assert base == run(header.replace("E1,E2", "E2,E1"))
    higher = run(header.replace("4000", "4300"))
    assert base["network"] == higher["network"]
    assert base["route_inputs"] == higher["route_inputs"]
    assert base["assessment"] != higher["assessment"]
    for report, price in [(base, 4000), (higher, 4300)]:
        assert report["landbase"] == root and int(report["mill_cents"]) == price
        assert report["unit"] == 0 and report["market"] == "M1"
        assert len(report["months"]) == 12
        feasible = 0
        for month, row in enumerate(report["months"], 1):
            assert row["month"] == month
            if month == 12:
                assert row == {"month": 12, "gap": "Closed"}, row
                continue
            miles, edge = (30, "E1") if month <= 6 else (60, "E2")
            assert row["edges"] == [edge]
            assert int(row["distance_mm"]) == row["off_property_mm"] == 1_609_344 * miles
            assert row["route_evidence"]["Transferred"]["aoa"] and row["evidence"] == "Assumed"
            # Cents per green short ton. Credit the backhaul once.
            freight = 100 + 50 + 50 + miles * (20 + 4 - 2)
            remaining = price - 1500 - 1000 - 100 - 100 - freight
            assert int(row["freight_cents"]) == freight
            assert int(row["remaining_cents"]) == remaining
            assert row["reach"] == ("WithinRadius" if remaining >= 0 else "BeyondRadius")
            if remaining >= 0:
                feasible |= 1 << (month - 1)
        assert report["feasible_months"] == feasible
        print(f"HAUL PASS price={price} feasible={feasible:#05x} "
              f"short={report['months'][0]['remaining_cents']} "
              f"long={report['months'][6]['remaining_cents']} december=Closed "
              f"assessment={report['assessment']}")

    cases = [
        (root, "0" * 64), (" 0 M1 ", " 99 M1 "), (" E1 ", " - "),
        ("E1,E2", "E1"), ("M1=0,0,0,1", "M1=0,0,0,0"),
        ("GeodesicEllipsoid", "LocalTangentGround"), ("4000", "-1"),
        ("M1=0,0,0,1", "M1=0,0,0,1 M1=0,0,0,1"),
    ]
    for old, new in cases:
        run(header.replace(old, new), refuse=True)
    run(header, artifact[:-1], refuse=True)
    print(f"HAUL REFUSALS PASS {len(cases) + 1} invalid cases with no output")


def main():
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "oracle fixture"
        fixture(path)
        seasonal_roads(path)
        root, artifact = staged(binary(*INGEST, "--bin", "fforest-ingest"), path)
        probe = binary("-p", "fforest-market", "--example", "haul_probe")
        subprocess.run([probe], input=b"", check=True, timeout=30)
        haul(probe, root, artifact)


if __name__ == "__main__":
    main()
