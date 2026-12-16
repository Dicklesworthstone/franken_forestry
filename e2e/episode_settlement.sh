#!/usr/bin/env bash
# Run on RCH. Synthetic data only.
set -euo pipefail
if [[ "$#" != 2 || "$1" != --case || ( "$2" != buyer_room && "$2" != source_coverage && "$2" != receipt_pv && "$2" != full_cut ) ]]; then
    echo "usage: episode_settlement.sh --case buyer_room|source_coverage|receipt_pv|full_cut" >&2
    exit 2
fi
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target/episode-settlement"
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR/build"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
args=(-j 2 --locked -p fforest-cli --example episode_value)
cargo test "${args[@]}"
cargo build "${args[@]}"
if [[ "$2" == source_coverage ]]; then
    exec python3 -I e2e/source_coverage.py "$CARGO_TARGET_DIR/debug/examples/episode_value"
fi
if [[ "$2" == receipt_pv ]]; then
    exec python3 -I e2e/receipt_pv.py "$CARGO_TARGET_DIR/debug/examples/episode_value"
fi
if [[ "$2" == full_cut ]]; then
    exec python3 -I e2e/full_cut.py "$CARGO_TARGET_DIR/debug/examples/episode_value"
fi
python3 -I - "$CARGO_TARGET_DIR/debug/examples/episode_value" <<'PY'
import hashlib
import json
import subprocess
import sys

exe = sys.argv[1]
base = [exe, "--mills", "43", "10", "0", "2",
        "A:370:10:1600:61", "B:400:50:1600:61", "C:200:25:1600:61"]


def reference(room):
    # Enumerate every full-shipment mix independently of the Rust search.
    # Also check that no partial shipment can beat it by relaxing the
    # 3,200-tonne equality and filling C up to the remaining capacity.
    best, ties, full, visited = -1, 0, 0, 0
    for a in range(1601):
        for b in range(1601):
            visited += 1
            full += a + b >= 1600
            p = 350*a + 300*b
            if p > room:
                continue
            c = min(1600, 3200 - a - b)
            value = p + 150*c
            if value > best:
                best, choices, ties = value, [a, b, c], 1
            elif value == best:
                ties += 1
    if (visited, full, ties) != (2563201, 1282401, 1):
        raise ValueError("unexpected enumeration or nonunique optimum")
    return [best, choices]


def verify(case, expected, observed, digest):
    ok = expected == observed
    print(json.dumps(dict(case=case, expected=expected, observed=observed,
                          output_sha256=digest, scope="Sim, not booked", verdict="pass" if ok else "fail")))
    if not ok:
        raise SystemExit(1)


for case, args, room in [
    ("physical", [], 1040000),
    ("shared", ["P:1040000:480000:0:0:0:0:A+B", "Q:240000:0:0:0:0:0:C"], 560000),
    ("prior", ["P:1040000:480000:0:480000:0:0:A+B", "Q:240000:0:0:0:0:0:C"], 1040000),
    ("late", ["P:1040000:480000:0:480000:0:1:A+B", "Q:240000:0:0:0:0:0:C"], 560000),
    ("separate", ["P:1040000:480000:0:0:0:0:A", "R:480000:0:0:0:0:0:B",
                  "Q:240000:0:0:0:0:0:C"], 1040000),
]:
    command = base + (["--debtors", *args] if args else [])
    raw = subprocess.check_output(command)
    if raw != subprocess.check_output(command):
        raise ValueError("nondeterministic comparison")
    response = json.loads(raw)
    baseline, *closures = response["cases"]
    if baseline["closed"] is not None or len(closures) != 3:
        raise ValueError("expected all open and three closures")
    digest = hashlib.sha256(raw).hexdigest()
    observed = [baseline["received_cents"], [m["assigned_tonnes"] for m in baseline["mills"]]]
    verify(case, reference(room), observed, digest)
    verify(case + "-choice", "hold" if room == 560000 else "harvest",
           baseline["comparison"]["outcome"], digest)
    if args:
        for row in response["cases"]:
            if sum(m["assigned_tonnes"] for m in row["mills"]) + row["stranded_tonnes"] != 3200:
                raise ValueError("lost tonnes")
            if sum(b["new_invoice_cents"] for b in row["exposure"]["buyers"]) != row["invoiced_cents"]:
                raise ValueError("misallocated invoice")
            if any(b["room_after_delivery_cents"] < 0 for b in row["exposure"]["buyers"]):
                raise ValueError("buyer capacity exceeded")
print("BUYER-ROOM PASS 5 comparisons, 15 closures, 1282401 full-shipment mixes per comparison")
PY
