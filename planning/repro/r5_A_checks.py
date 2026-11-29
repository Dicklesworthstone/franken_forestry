#!/usr/bin/env python3
"""Re-derive the R5 A numbers and exercise the planned delivery contracts with stdlib fixtures."""

import bisect
import csv
import json
import re
import subprocess
import sys
import tomllib
from fractions import Fraction
from hashlib import sha256
from math import comb
from pathlib import Path
from random import Random


ROOT = Path(__file__).resolve().parents[2]
PARTS = ROOT / "planning/plan_parts"
PINS = {
    "asupersync": "v0.7.0",
    "frankensim": "f2cc89fb85",
    "frankensqlite": "v0.5.1",
    "frankenscipy": "v0.5.1",
    "franken_networkx": "v0.4.1",
    "fastmcp_rust": "v0.14.0",
    "franken_accounting": "b91345bc",
    "franken_mining": "4cf651d639",
    "frankentui": "v0.11.1",
}


def check(label, actual, expected):
    print(f"{label}: {actual}")
    if actual == expected:
        return 0
    print(f"  expected: {expected}")
    return 1


def part(name):
    return (PARTS / f"{name}.md").read_text(encoding="utf-8")


def p8(value):
    # The fixtures use integers, ASCII keys and only strings representable with these JSON escapes.
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()


def contract_and_rider():
    delivery = part("P5A")
    _, _, contract = delivery.partition("### 31.6 ")
    contract = contract.split("### 31.7 ", 1)[0]
    rows = [x for x in contract.splitlines() if x.startswith("| `fforest-")]
    boundaries = [re.findall(r"`([^\x60]+)`", row.split("|")[2].split("(", 1)[0]) for row in rows]
    headings = re.findall(r"`([^\x60]+)`", contract.split("headings in order: ", 1)[1].split(". State", 1)[0])
    rng = Random(20261128)
    changed = headings.copy()
    first, second = sorted(rng.sample(range(len(changed)), 2))
    changed[first], changed[second] = changed[second], changed[first]
    pins = {
        repo: subprocess.check_output(
            ["git", "-C", str(ROOT.parent / repo), "show", f"{pin}:LICENSE"]
        )
        for repo, pin in PINS.items()
    }
    licence = pins["asupersync"]
    lines = licence.splitlines(keepends=True)
    # Use the body markers as independent boundaries, then compare their inclusive line coordinates.
    first = next(i for i, row in enumerate(lines) if row.startswith(b"ADDITIONAL RIDER"))
    following = next(i for i, row in enumerate(lines) if row.startswith(b"The above copyright notice"))
    last = following - 1
    while lines[last].strip() == b"":
        last -= 1
    rider = b"".join(lines[first:last + 1])
    recorded = re.findall(r"`([a-f0-9]{64})`", delivery.split("### 30.7 ", 1)[1].split("### 30.8 ", 1)[0])
    allowlist = tomllib.loads("version = 1\n")
    return sum((
        check("contract paths", sum(map(len, boundaries)), 7),
        check("contract headings with seeded reorder rejected", (len(headings), changed == headings), (9, False)),
        check("matching pinned LICENSE blobs", sum(blob == licence for blob in pins.values()), 9),
        check("full licence lines / rider bounds / rider lines", (len(lines), first + 1, last + 1, last - first + 1),
              (73, 12, 62, 51)),
        check("full licence bytes and rider bytes SHA-256", [sha256(x).hexdigest() for x in (licence, rider)], recorded),
        check("M0 empty distribution registry rejects any target", ("fixture" in allowlist.get("target", ())), False),
    ))


def gate_and_review():
    p4 = part("P4")
    seal = p4.split("**GATE-SEAL-01 (M0 onward", 1)[1].split("**GATE-GYM-KA-01", 1)[0]
    # table rows only: prose may name a range such as "T01–T20" (B3D-WP-02b-07 added one)
    rows = "\n".join(l for l in seal.splitlines() if l.lstrip().startswith("|"))
    fixture_ids = [int(x) for x in re.findall(r"\bT(\d\d)\b", rows)[:20]]
    parsed_budget = int(re.search(r"(\d+)-minute session", seal)[1]) * 60
    rng = Random(20261128)
    sha = sha256(rng.randbytes(128)).hexdigest()
    uid, gid = rng.sample(range(1000, 3000), 2)
    scope = ["m0-fixture", sha, [uid, gid, 0o700]]
    changed = [scope[0], scope[1], [uid, gid, 0o750]]
    review = p4.split("**GATE-REVIEW-01 (Discipline", 1)[1].split("**GATE-PROMOTE", 1)[0]
    defect_counts = tuple(map(int, re.findall(r"\((\d+) SMZ, (\d+) low reserve, (\d+) duplicate settlement, "
                                             r"(\d+) split\)", review)[0]))

    def tail(n, k, p):
        return sum(comb(n, j) * p**j * (1 - p)**(n - j) for j in range(k, n + 1))

    def reference(detect, approve, escalate):
        return tail(29, 29, detect) * tail(29, 27, approve) * tail(10, 8, escalate)

    pass_rate = reference(Fraction("0.995"), Fraction("0.98"), Fraction("0.95"))
    return sum((
        check("toy fixture sequence", fixture_ids, list(range(1, 21))),
        check("manual-review budget and per-card time, seconds", (parsed_budget, "120 s per card" in review),
              (1800, True)),
        check("sealer scope type and exact-byte disposition",
              (json.loads(p8(scope))[2][-1], p8(scope) == p8(changed)), (448, False)),
        check("toy gate rate illustration, if IID only", round(1 - 0.05**(1 / len(fixture_ids)), 4), 0.1391),
        check("four defect strata / corpus", (sum(defect_counts), sum(defect_counts) + 29 + 2 * 5), (29, 68)),
        check("exact reference OC", round(float(pass_rate), 3), 0.838),
        check("reject-all and approve-all controls", (reference(1, 0, 0), reference(0, 1, 0)), (0, 0)),
        check("perfect defect detection one-sided 95% lower bound", round(0.05**(1 / sum(defect_counts)), 3),
              0.902),
    ))


def solver_and_terrain():
    # Relax max 3x+2y with x+y≤1 and x,y∈[0,1]. Negate the LP's -3 marginal.
    dual = max(0, -Fraction(-3))
    bound = dual + sum(max(0, objective - dual) for objective in (3, 2))
    feasible = [3 * x + 2 * y for x in range(2) for y in range(2) if x + y <= 1]
    rows, cols = 10, 25
    rook_pairs = (rows - 1) * cols + rows * (cols - 1)
    basis_rows = rows * cols + 90 + 8 * rook_pairs
    cfg = part("P3A").split("**OPEN-LB-3**", 1)[1].split("**OPEN-LB-4**", 1)[0]
    thresholds = tuple(map(int, re.search(r"(\d+)/(\d+)/(\d+) slope permille", cfg).groups()))
    # Weighted p90 reaches its rank at 500 slope permille exactly, before the high-slope tail.
    slopes = [(350, 60), (500, 30), (701, 10)]
    cumulative_area = 0
    for p90, area in slopes:
        cumulative_area += area
        if 10 * cumulative_area >= 9 * sum(weight for _, weight in slopes):
            break
    return sum((
        check("maximization upper bound", (bound, max(feasible)), (3, 3)),
        check("250-block fixture basis rows and GiB", (basis_rows, round(8 * basis_rows**2 / 2**30, 3)),
              (4060, 0.123)),
        check("configured cap reduction and S1 budgets", (250 // 50, 2 * 60, 2 * 1024**3),
              (5, 120, 2147483648)),
        check("synthetic FS-2 total area / synthetic sub-grid ratios", (2 * 10_000, (30 // 10)**2), (20_000, 9)),
        check("terrain default edge classes",
              [bisect.bisect_left(thresholds, x) for x in [350, 351, 500, 501, 700, 701, p90]],
              [0, 1, 1, 2, 2, 3, 1]),
    ))


def graph_contracts():
    with (ROOT / "planning/beads/beads.tsv").open(newline="", encoding="utf-8") as stream:
        graph = {row["id"]: row["depends"].split(",") for row in csv.DictReader(stream, delimiter="\t")}

    def ancestors(bead):
        seen, todo = set(), list(graph[bead])
        while todo:
            item = todo.pop()
            if item.startswith("BD-") and item not in seen:
                seen.add(item)
                todo.extend(graph[item])
        return seen

    requirements = {
        "BD-025": {"BD-003", "BD-006", "BD-007"},
        "BD-087": {"BD-083", "BD-086", "BD-540"},
        "BD-153": {"BD-106", "BD-058"},
        "BD-356": {"BD-271", "BD-299", "BD-542"},
        "BD-362": {"BD-357"},
        "BD-416": {"BD-220", "BD-222", "BD-226", "BD-389", "BD-397", "BD-541"},
        "BD-470": {"BD-139", "BD-142", "BD-143", "BD-144", "BD-145", "BD-146", "BD-348", "BD-543", "BD-544"},
        "BD-499": {"BD-470", "BD-543", "BD-544"},
    }
    exclusions = {
        "BD-025": {"BD-030", "BD-058", "BD-060", "BD-440"},
        "BD-087": {"BD-237", "BD-240", "BD-309"},
        "BD-106": {"BD-153", "BD-271"},
        "BD-330": {"BD-272"},
        "BD-348": {"BD-416", "BD-541", "BD-543", "BD-544"},
    }
    return sum((
        check("missing lane interface reachability",
              {b: sorted(missing) for b, want in requirements.items() if (missing := want - ancestors(b))}, {}),
        check("premature lane interface reachability",
              {b: sorted(early) for b, forbidden in exclusions.items() if (early := forbidden & ancestors(b))}, {}),
    ))


def main():
    drift = 0
    for verify in (contract_and_rider, gate_and_review, solver_and_terrain, graph_contracts):
        try:
            drift += verify()
        except (OSError, ValueError, AttributeError, KeyError, IndexError, subprocess.CalledProcessError) as exc:
            print(f"{verify.__name__}: {exc}")
            drift += 1
    print(f"drift={drift}")
    return 8 if drift else 0


if __name__ == "__main__":
    sys.exit(main())
