#!/usr/bin/env python3
"""Re-derive the Lane B wire dimensions, fixture outcomes and graph assertions."""

import argparse
import csv
from datetime import date
from fractions import Fraction as Q
import json
import random
import re
import sqlite3
import struct
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SEED = 20261128


def anchors(order):
    return struct.pack("<I", len(order)) + b"".join(
        struct.pack("<HQ32s", cell, seq, head) for cell, seq, head in sorted(order)
    )


def decode_anchor(blob):
    count, = struct.unpack_from("<I", blob)
    form = struct.Struct("<HQ32s")
    rows = list(form.iter_unpack(blob[struct.calcsize("<I"):]))
    cells = [row[0] for row in rows]
    if len(cells) != count or cells != sorted(set(cells)):
        raise ValueError("anchor count or order")
    return rows


def refuses_anchor(blob):
    try:
        decode_anchor(blob)
    except (ValueError, struct.error):
        return True
    return False


def monitor_bytes(rows):
    def key_bytes(row):
        return json.dumps(row[0], sort_keys=True, separators=(",", ":")).encode()

    keys = [key_bytes(row) for row in rows]
    if len(keys) != len(set(keys)):
        raise ValueError("duplicate monitor key")
    return json.dumps(sorted(rows, key=key_bytes), sort_keys=True, separators=(",", ":")).encode()


def fixture_results():
    rng = random.Random(SEED)
    rows = [(2, 8, rng.randbytes(32)), (1, 5, rng.randbytes(32))]
    shuffled = rows[:]
    rng.shuffle(shuffled)
    leaf_limit = 4 * 1024**2
    good_leaves = lambda sizes: all(0 < n <= leaf_limit for n in sizes) and all(
        n == leaf_limit for n in sizes[:-1]
    )
    with sqlite3.connect(":memory:") as db:
        db.execute("create table plot(state, cycle, subcycle, invyr, status, chron)")
        db.executemany("insert into plot values(?,?,?,?,?,?)", [
            ("GA", 7, 2, 2018, 1, "a"), ("GA", 7, 2, 2018, 2, "b"),
            ("GA", 8, 1, 2022, 1, "c"), ("AL", 7, 2, 2018, 1, "d"),
        ])
        due = db.execute(
            "select chron from plot where state=? and cycle=? and subcycle=? and invyr=? and status=1",
            ("GA", 7, 2, 2018),
        ).fetchall()
    season = date(2023, 1, 1)
    strict = [d for d in (date(2022, 12, 30), season, date(2023, 1, 2)) if d < season]
    brier = lambda p, y: (p - y) ** 2
    differences = [brier(Q(1, 2), y) - brier(p, y)
                   for p in (Q(0), Q(1, 2), Q(1)) for y in (0, 1)]
    span = max(map(abs, differences))
    monitor_rows = [({"monitor": "Race", "segment": "a", "epoch": 1}, 0),
                    ({"monitor": "Coverage", "segment": "a", "epoch": 1}, 1)]
    band = [1 + delta for delta in (Q(-1, 10), Q(1, 10))]
    two_rows = anchors(rows)
    first, second = two_rows[4:46], two_rows[46:]
    return {
        "anchor_empty_bytes": len(anchors([])),
        "anchor_row_bytes": struct.calcsize("<HQ32s"),
        "anchor_pair": len(anchors(rows)) == 88 and anchors(rows) == anchors(shuffled),
        "anchor_first_cell": struct.unpack_from("<H", anchors(rows), 4)[0],
        "anchor_round_trip": decode_anchor(two_rows) == sorted(rows),
        "anchor_negatives": [refuses_anchor(blob) for blob in
                             (two_rows[:4] + second + first, anchors(rows + rows[:1]),
                              two_rows[:-1], two_rows + b"\x00")],
        "damage_bits": sum(struct.calcsize(fmt) * 8 for fmt in ("B", "B", "H")),
        "fips_bytes": len(b"01001"),
        "nonce_bytes": 256 // 8,
        "leaf_cap_bytes": leaf_limit,
        "leaf_validation": [good_leaves(sizes) for sizes in ([0], [leaf_limit + 1], [1, 2], [leaf_limit, 1])],
        "due": due,
        "strict_before_cut_count": len(strict),
        "brier_difference_bound": span,
        "fia_missing_bounds": ((Q(1, 4) - span) / 2, (Q(1, 4) + span) / 2),
        "treatment_band": band,
        "settlement_version": int.from_bytes(b"\x01\x00", "little"),
        "monitor_order": monitor_bytes(monitor_rows) == monitor_bytes(monitor_rows[::-1]),
    }


EXPECTED = {
    "anchor_empty_bytes": 4, "anchor_row_bytes": 42, "anchor_pair": True, "anchor_first_cell": 1,
    "anchor_round_trip": True, "anchor_negatives": [True] * 4,
    "damage_bits": 32, "fips_bytes": 5, "nonce_bytes": 32, "leaf_cap_bytes": 4_194_304,
    "leaf_validation": [False, False, False, True], "due": [("a",)], "strict_before_cut_count": 1,
    "brier_difference_bound": Q(3, 4), "fia_missing_bounds": (Q(-1, 4), Q(1, 2)),
    "treatment_band": [Q(9, 10), Q(11, 10)], "settlement_version": 1,
    "monitor_order": True,
}


def plan_results(path, beads_path):
    plan = path.read_text()
    routing = (ROOT / "planning/reviews/R5_inputs/R5_undefined_code_names.md").read_text()
    ids = set(re.findall(r"^\| B \| id \| .*?\| `(\w+)`", routing, flags=re.M))
    types = set(re.findall(r"^\| B \| type \| .*?\| `(\w+)`", routing, flags=re.M))
    id_table = re.findall(r"^\| `(?:Digest32|String|u32)` \| (.*)$", plan, flags=re.M)
    typed_keys = re.findall(r"`type (\w+)`", "\n".join(id_table))
    typed_structs = set(re.findall(r"\b(?:struct|enum) (\w+)\b", plan))
    with beads_path.open(newline="") as handle:
        deeds = {row["id"]: row["depends"].split(",") for row in csv.DictReader(handle, delimiter="\t")}

    def ancestors(bead):
        found = set()
        pending = list(deeds[bead])
        while pending:
            parent = pending.pop()
            if parent.startswith("BD-") and parent not in found:
                found.add(parent)
                pending.extend(deeds[parent])
        return found

    obligations = {
        "BD-061": {"BD-040"}, "BD-108": {"BD-018", "BD-040"},
        "BD-235": {"BD-030", "BD-229", "BD-300"},
        "BD-296": {"BD-560", "BD-285"}, "BD-400": {"BD-391"},
        "BD-432": {"BD-285", "BD-329"},
        "BD-478": {"BD-030", "BD-031"}, "BD-489": {"BD-030", "BD-031"},
    }
    return {
        "new_id_coverage": all(typed_keys.count(name) == 1 and name not in typed_structs
                               for name in ids - {"GeomRef", "MillId"}),
        "types_routed": types - typed_structs,
        "retired_in_rust_fields": set(re.findall(r":\s*(GeomRef|MillId)\b", plan)),
        "interface_reachability": all(needs <= ancestors(bead) for bead, needs in obligations.items()),
        "m0_resolver_avoids_m2": {"BD-329", "BD-391", "BD-420"}.isdisjoint(ancestors("BD-108")),
        "m1_world_avoids_m2_fits": "BD-380" not in ancestors("BD-235"),
        "wp08_registrar_avoids_cli": "BD-186" not in ancestors("BD-560"),
        "wire_number_citations": all(term in plan for term in
                                     ("1..=4,194,304", "32-byte nonce", "[9/10,11/10]",
                                      "LossSpan = 3/4", "version 1", "four zero bytes")),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--beads", type=Path, default=ROOT / "planning/beads/beads.tsv")
    args = parser.parse_args()
    got = fixture_results()
    expected_results = EXPECTED.copy()
    if args.plan:
        got.update(plan_results(args.plan, args.beads))
        expected_results.update(
            new_id_coverage=True, types_routed={"Url"}, retired_in_rust_fields=set(), interface_reachability=True,
            m0_resolver_avoids_m2=True, m1_world_avoids_m2_fits=True,
            wp08_registrar_avoids_cli=True, wire_number_citations=True,
        )
    problems = [f"{name}: expected {expected}, got {got[name]}" for name, expected in expected_results.items()
                if got[name] != expected]
    for problem in problems:
        print(problem)
    print(f"r5_B: {len(got)} checks; seed={SEED}; drift={len(problems)}")
    return 8 if problems else 0


if __name__ == "__main__":
    raise SystemExit(main())
