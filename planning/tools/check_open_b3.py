#!/usr/bin/env python3
"""B3 exit check: no bead may keep an `OPEN-B3 <req_id>` line for a request the lead has decided, and no bead may
keep the `open-b3` label once it has no OPEN-B3 lines.

Reads .beads/issues.jsonl (run `br sync --flush-only` first), planning/beads/br_idmap.tsv and the decision register
planning/beads/B3_DECISIONS.md. Writes one row per problem to --out (default: stdout only).

Usage: python3 -I planning/tools/check_open_b3.py [--lane-of] [--out <file.tsv>]
Prints `check_open_b3: stale=N label_only=L open_undecided=U` and exits 0 only when N and L are 0.
"""
import csv
import json
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OPEN = re.compile(r"OPEN-B3\s+(B3D-[A-Za-z0-9-]+)")


def main(argv):
    out = argv[argv.index("--out") + 1] if "--out" in argv else None
    idmap = {r["br_id"]: r["plan_id"] for r in csv.DictReader(
        open(ROOT / "planning/beads/br_idmap.tsv", encoding="utf-8"), delimiter="\t")}
    lane_of = {}
    for s in csv.DictReader(open(ROOT / "planning/beads/br_lanes/B3_SCHEDULE.tsv", encoding="utf-8"),
                            delimiter="\t"):
        for b in s["beads"].split(","):
            lane_of[b] = s["lane"]
    reg = {l[4:].strip() for l in open(ROOT / "planning/beads/B3_DECISIONS.md", encoding="utf-8")
           if l.startswith("### ")}
    rows, undecided = [], 0
    for line in open(ROOT / ".beads/issues.jsonl", encoding="utf-8"):
        d = json.loads(line)
        b = idmap.get(d["id"])
        if not b:
            continue
        ids = OPEN.findall(d.get("description") or "")
        for rid in ids:
            if rid in reg:
                rows.append((lane_of.get(b, "?"), b, rid, "stale OPEN-B3 line (decided)"))
            else:
                undecided += 1
        if not ids and "open-b3" in (d.get("labels") or []):
            rows.append((lane_of.get(b, "?"), b, "-", "open-b3 label with no OPEN-B3 line"))
    stale = sum(1 for r in rows if r[2] != "-")
    label = len(rows) - stale
    if out:
        with open(out, "w", encoding="utf-8", newline="") as f:
            w = csv.writer(f, delimiter="\t", lineterminator="\n")
            w.writerow(["lane", "bead", "req_id", "problem"])
            w.writerows(sorted(rows))
    print(f"check_open_b3: stale={stale} label_only={label} open_undecided={undecided} "
          f"by_lane={dict(sorted(Counter(r[0] for r in rows).items()))}")
    return 0 if not rows else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
