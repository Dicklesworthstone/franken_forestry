"""Longest dependency chain to each milestone exit bead, from planning/beads/beads.tsv (§41.2).

Run: python3 -I planning/repro/critical_path.py [beads.tsv]   (stdlib only)
Prints, per exit bead, the chain length in beads and in work beads (exit beads only aggregate), the pace in
agent-days per sequential work bead that meets the milestone's day, and the chain. The bead graph governs.
"""
import csv
import re
import sys
from functools import lru_cache
from pathlib import Path

path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / "beads" / "beads.tsv"
deps, agg = {}, set()
with open(path, newline="", encoding="utf-8") as f:
    for r in csv.DictReader(f, delimiter="\t"):
        deps[r["id"]] = [d.strip() for d in r["depends"].split(",") if d.strip() not in ("", "-")]
        if re.match(r"(WP-\d\d|M\d) exit\b", r["title"]) or "M0 freeze" in r["title"]:
            agg.add(r["id"])


@lru_cache(maxsize=None)
def chain(b):
    best = max((chain(d) for d in deps.get(b, []) if d in deps), key=len, default=())
    return best + (b,)


sys.setrecursionlimit(10000)
for m, b, day in (("M0", "BD-330", 91), ("M1", "BD-349", 182), ("M2", "BD-348", 365), ("M3", "BD-499", 547),
                  ("M4", "BD-529", 730), ("WP-03/04 start", "BD-030", 0)):
    if b not in deps:
        print(f"{m} {b}: missing")
        continue
    c = chain(b)
    w = sum(1 for x in c if x not in agg)
    pace = f"; <= {day / w:.2f} agent-days per work bead by day {day}" if day else ""
    print(f"{m} {b}: {len(c)} beads ({w} work), day {3 * w} at 3 agent-days per work bead{pace}")
    print("  " + " ".join(c))
