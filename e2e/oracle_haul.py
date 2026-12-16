"""Exercise synthetic oracle compilation, seasonal haul pricing and guarded settlement."""

from concurrent.futures import ThreadPoolExecutor
from fractions import Fraction
import hashlib
import json
import os
from pathlib import Path
import shutil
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


def add_outlets(path):
    # M2 lies exactly 10.25 km away. M3 has a path, but only Feb-Dec.
    with (path / "sources.toml").open("a") as sources, \
            (path / "input csv/market_attach.csv").open("a") as attach, \
            (path / "input csv/node_cells.csv").open("a") as cells, \
            (path / "input csv/network.csv").open("a") as roads:
        for i, mm, season in [(2, 10_250_000, 4095), (3, 5_000_000, 4094)]:
            sources.write(f'\n[[market_node]]\nid = "M{i}"\nhaul_cell = [0, 0, 0, {i}]\n')
            attach.write(f"M{i},N{i+1}\n")
            cells.write(f"N{i+1},0,0,0,{i}\n")
            roads.write(f"E{i+1},N1,N{i+1},{mm},GeodesicEllipsoid,Paved,20,{season},"
                        "false,census.tiger.roads.2025\n")


def settlement(exe, path, root):
    artifact = path / "staging/FMT-LB-1" / root / "artifact.lb1"
    cells = [f"M{i}=0,0,0,{i}" for i in (1, 2, 3)]
    roads = ["--roads", str(artifact), root, "0", "GeodesicEllipsoid", "E1", "E1,E2,E3,E4", *cells]

    def run(offers, *, source=roads, shift="43 10 1000 2", refuse=False):
        result = subprocess.run(
            [exe, "--mills", *shift.split(), *offers.split(), *source],
            capture_output=True, timeout=60,
        )
        if refuse:
            assert result.returncode != 0 and result.stdout == b"", (offers, source)
            assert result.stderr and b"panicked" not in result.stderr, result.stderr
            return
        assert result.returncode == 0, (offers, result.stderr)
        assert result.stdout.count(b"\n") == 1
        return json.loads(result.stdout)

    def check(case, loads, prices, paid, outcome):
        assert [m["assigned_tonnes"] for m in case["mills"]] == loads
        assert [m["net_cents_per_tonne"] for m in case["mills"]] == prices
        assert case["shipped_tonnes"] == sum(loads)
        assert case["stranded_tonnes"] == 3200 - sum(loads)
        invoiced = sum(n * p for n, p in zip(loads, prices) if p is not None)
        assert case["invoiced_cents"] == invoiced
        assert case["received_cents"] == paid and case["open_cents"] == invoiced - paid
        assert case["comparison"]["outcome"] == outcome, case["comparison"]["outcome"]

    # Independent exact per-tonne arithmetic, including ties to even.
    def net(bid, mm, freight=2):
        return round(Fraction(bid * 1_000_000 - mm * freight, 1_000_000))

    bids = "M1:397:3200:730 M2:370:3200:61 M3:999:3200:1"
    doc = run(bids)
    assert doc == run(" ".join(reversed(bids.split())),
                      source=[*roads[:6], "E4,E2,E1,E3", *reversed(cells)])
    binding = doc["inputs"]["roads"]
    assert binding["unit"] == 0 and binding["access_node"] == "N1"
    assert binding["month"] == 1 and binding["landbase"] == root
    a, b, c = binding["paths"]
    for row, mm, edge in [(a, 48_280_320, "E1"), (b, 10_250_000, "E3")]:
        assert row["edges"] == [edge] and row["eligible"]
        assert int(row["distance_mm"]) == row["off_property_mm"] == mm
        assert row["basis"] == "GeodesicEllipsoid" and row["route_evidence"]["Transferred"]["aoa"]
    assert c["gap"] == "Closed" and not c["eligible"] and "distance_mm" not in c
    base, no_far, no_near, no_closed = doc["cases"]
    prices = [net(397, 48_280_320), net(370, 10_250_000), None]
    assert prices == [300, 350, None]
    for case in (base, no_far, no_closed):
        check(case, [0, 3200, 0], prices, 1_120_000, "harvest")
    check(no_near, [3200, 0, 0], prices, 960_000, "hold")
    assert no_near["ranking_reversal"]
    assert [r["route"] for r in binding["paths"]] == [m["route"] for m in base["mills"]]
    other = run(bids, source=[*roads[:3], "1", *roads[4:]])
    assert other["terms"] != doc["terms"] and other["cases"][0]["allocation"] != base["allocation"]
    assert other["inputs"]["roads"]["network"] == binding["network"]
    print(f"ROAD SALE PASS root={root} terms={doc['terms']} M2=1120000 harvest M1=960000 hold M3=Closed")

    partial = run("M1:397:3200:open M2:370:1000:61", shift="43 11 1000 2")
    check(partial["cases"][0], [1150, 1000], prices[:2], 350_000, "value_incomplete")
    assert [s["tonnes"] for s in partial["cases"][0]["comparison"]["sales"]] == [1000, 600, 550]
    # Exact netbacks 300.43936 and 299.5 both invoice at 300 cents.
    pv = run(bids.replace("370", "320") + " --receipt-pv")
    check(pv["cases"][0], [3200, 0, 0], [300, 300, None], 960_000, "hold")
    check(pv["receipt_pv"]["cases"][0], [0, 3200, 0], [300, 300, None], 960_000, "harvest")
    assert pv["receipt_pv"]["cases"][0]["receipt_gain_cents"]["lower"] == 151441
    print("ROAD TIMING PASS queue=11 shipped=2150 open=345000 receipt_pv=hold-to-harvest")

    # A single debtor has $9,600 free. An early $1,600 collection
    # permits the higher invoice. Its later settlement cannot fund day 1.
    limits = " --full-cut --debtors P:1120000:160000:0:160000:0:1:M1+M2+M3"
    funded = run(bids + limits)
    full = funded["full_cut"]["cases"][0]
    assert full["minimum_collection"]["additional_day0_cents"] == 0
    assert full["minimum_collection"]["received_cents"] == 960_000
    assert full["highest_pv"]["additional_day0_cents"] == 160_000
    assert full["highest_pv"]["received_cents"] == 1_120_000
    for label in ["highest_pv", "minimum_collection"]:
        assert full[label]["mills"][2]["assigned_tonnes"] == 0
    early = run(bids + limits.replace(":0:1:M1", ":0:0:M1"))
    check(early["cases"][0], [0, 3200, 0], prices, 1_120_000, "harvest")
    print("ROAD CREDIT PASS complete=960000 early_collection=160000 best=1120000")

    # -0.5 and +0.5 round to the same cents. Only the latter can ship.
    boundary = []
    for bid, eligible, sent in [(20, False, 0), (21, True, 3200)]:
        edge = run(f"M2:{bid}:3200:61 --full-cut --debtors P:1:0:0:0:0:0:M2")
        boundary.append(edge)
        assert edge["inputs"]["roads"]["paths"][0]["eligible"] is eligible
        assert net(bid, 10_250_000) == 0
        for report in [edge, edge["receipt_pv"]]:
            first = report["cases"][0]
            assert first["shipped_tonnes"] == sent and first["invoiced_cents"] == 0
            assert first["mills"][0]["net_cents_per_tonne"] == 0
        assert edge["full_cut"]["cases"][0]["status"] == (
            "feasible_now" if eligible else "physical_shortfall")
    blocked = run("M3:999:3200:1 --receipt-pv")
    check(blocked["cases"][0], [0], [None], 0, "value_incomplete")
    print("ROAD BOUNDARY PASS minus_half=0t plus_half=3200t closed=0t")

    capture = run(bids + " --capture 1 7000 800000 300 61")
    fixed = capture["cases"][0]["capture"]
    gain = 3200 * (net(370, 10_250_000, 1) - prices[1])
    assert fixed["total_surplus_cents"] == gain == 32000
    assert fixed["delivered"]["net_change_cents"] == gain - 7000
    assert fixed["pay_as_cut"]["buyer_allocation_cents"] == gain
    assert fixed["lump_sum"]["owner_cash_change_cents"] == 0
    print("ROAD CAPTURE PASS savings=32000 delivered_net=25000 fixed_owner=0")

    invalid = [(2, "0" * 64), (3, "99"), (4, "LocalTangentGround"), (5, "-"),
               (6, "E1,E2,E3"), (7, "M1=0,0,0,2"), (8, cells[0]), (9, "M4=0,0,0,3")]
    for index, value in invalid:
        source = roads.copy()
        source[index] = value
        run(bids, source=source, refuse=True)
    run(bids, source=roads[:-1], refuse=True)
    for bad in ["M4:397:3200:61", "M1:397:48:3200:61", "M1:397:3200:61 M1:390:12:1",
                "M1:0:3200:61", "M1:397:-1:61", "M1:397:3200:0"]:
        run(bad, refuse=True)
    print(f"ROAD REFUSALS PASS {len(invalid) + 7} invalid cases with no output")
    return [doc, partial, pv, funded, early, *boundary, blocked, capture]


def main():
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "oracle fixture"
        fixture(path)
        seasonal_roads(path)
        mills = shutil.copytree(path, Path(tmp) / "mill fixture")
        add_outlets(mills)
        ingest = binary(*INGEST, "--bin", "fforest-ingest")
        root, artifact = staged(ingest, path)
        probe = binary("-p", "fforest-market", "--example", "haul_probe")
        subprocess.run([probe], input=b"", check=True, timeout=30)
        haul(probe, root, artifact)
        mill_root, _ = staged(ingest, mills)
        return settlement(binary("-p", "fforest-cli", "--example", "episode_value"), mills, mill_root)


if __name__ == "__main__":
    main()
