#!/usr/bin/env python3
"""Merge decided bead changes (drafts/ROUTE_<batch>.tsv: bead req_id change) into the central routing table
planning/beads/br_lanes/ROUTED.tsv (bead wp lane req_id change status), keyed by (bead, req_id, change).

Usage: python3 -I planning/tools/b3_route.py --add <ROUTE.tsv>[,…] [--drop <bead>:<req_id>,…]
       python3 -I planning/tools/b3_route.py --lane <LANE>          # print that lane's pending rows
       python3 -I planning/tools/b3_route.py --done <LANE>          # mark that lane's pending rows applied

A lane is found from B3_SCHEDULE.tsv. Prints `b3_route: rows=N pending=P lanes={…}`.
"""
import csv
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
L = ROOT / "planning/beads/br_lanes"
OUT = L / "ROUTED.tsv"
HEAD = ["bead", "wp", "lane", "req_id", "change", "status"]


def rows(p):
    with open(p, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main(argv):
    arg = lambda k: argv[argv.index(k) + 1] if k in argv else None
    lane_of, wp_of = {}, {}
    for s in rows(L / "B3_SCHEDULE.tsv"):
        for b in s["beads"].split(","):
            lane_of[b] = s["lane"]
    for r in rows(ROOT / "planning/beads/beads.tsv"):
        wp_of[r["id"]] = r["wp"]
    cur = rows(OUT) if OUT.exists() else []
    key = {(r["bead"], r["req_id"], r["change"]) for r in cur}
    drop = set(tuple(x.split(":", 1)) for x in (arg("--drop") or "").split(",") if x)
    for f in (arg("--add") or "").split(","):
        if not f:
            continue
        for r in rows(f):
            k = (r["bead"], r["req_id"], r["change"])
            if k in key or (r["bead"], r["req_id"]) in drop:
                continue
            key.add(k)
            cur.append({"bead": r["bead"], "wp": wp_of.get(r["bead"], "?"), "lane": lane_of.get(r["bead"], "?"),
                        "req_id": r["req_id"], "change": r["change"], "status": "pending"})
    if arg("--done"):
        for r in cur:
            if r["lane"] == arg("--done") and r["status"] == "pending":
                r["status"] = "applied"
    if arg("--lane"):
        for r in cur:
            if r["lane"] == arg("--lane") and r["status"] == "pending":
                print(f"{r['bead']}\t{r['req_id']}\t{r['change']}")
    if arg("--add") or arg("--done"):
        with open(OUT, "w", encoding="utf-8", newline="") as f:
            w = csv.DictWriter(f, fieldnames=HEAD, delimiter="\t", lineterminator="\n")
            w.writeheader()
            w.writerows(cur)
    pend = Counter(r["lane"] for r in cur if r["status"] == "pending")
    print(f"b3_route: rows={len(cur)} pending={sum(pend.values())} lanes={dict(sorted(pend.items()))}",
          file=sys.stderr if arg("--lane") else sys.stdout)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
