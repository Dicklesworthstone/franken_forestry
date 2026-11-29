#!/usr/bin/env python3
"""Collect B3/B5 decision requests (planning/beads/br_lanes/B3_DECISIONS_<LANE>.tsv) for the lead's batched resolution.

Usage: python3 -I planning/tools/b3_decisions.py [--dir planning/beads/br_lanes] [--register planning/beads/B3_DECISIONS.md]
          [--out <md>] [--tsv <open requests with tier>]

Reads every lane TSV (header: req_id wp beads kind plan_lines question options recommended why) and the lead's register
(`B3_DECISIONS.md`, one `### <req_id>` heading per decided request). Groups the open requests by plan section cited in
plan_lines/question (first §N.N), then by kind, so one plan edit can settle a whole seam. Prints
`b3_decisions: requests=N open=O decided=D bad_rows=B` and writes the grouped list to --out.
"""
import csv, re, sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEAD = ["req_id", "wp", "beads", "kind", "plan_lines", "question", "options", "recommended", "why"]
KINDS = {"unowned", "contradiction", "layer", "milestone", "producer", "unpinned"}


def main(argv):
    arg = lambda k, d=None: argv[argv.index(k) + 1] if k in argv else d
    d = Path(arg("--dir", str(ROOT / "planning/beads/br_lanes")))
    reg = Path(arg("--register", str(ROOT / "planning/beads/B3_DECISIONS.md")))
    decided = set(re.findall(r"^### (B3D-[\w-]+)", reg.read_text(encoding="utf-8"), re.M)) if reg.exists() else set()
    reqs, bad = [], []
    for f in sorted(d.glob("B3_DECISIONS_*.tsv")):
        lines = f.read_text(encoding="utf-8").splitlines()
        if not lines or lines[0].split("\t") != HEAD:
            bad.append(f"{f.name}: header {lines[0][:80] if lines else '(empty)'!r}")
            continue
        for n, r in enumerate(csv.DictReader(lines, delimiter="\t"), 2):
            if not r.get("req_id") or r.get("kind") not in KINDS:
                bad.append(f"{f.name}:{n}: req_id={r.get('req_id')!r} kind={r.get('kind')!r}")
                continue
            r["_file"] = f.name
            reqs.append(r)
    ids = [r["req_id"] for r in reqs]
    dup = sorted({i for i in ids if ids.count(i) > 1})
    bad += [f"duplicate req_id {i}" for i in dup]
    sched = {}
    sp = d / "B3_SCHEDULE.tsv"
    if sp.exists():
        for x in csv.DictReader(open(sp, encoding="utf-8"), delimiter="\t"):
            sched[x["lane"]] = set(x["beads"].split(","))
    xwp = re.compile(r"FMT-|FFOREST-REF-|\bGATE-|registries/|\bverb|\bINV-|App\. H|interface|milestone|\bM[0-4]\b")
    for r in reqs:
        lane = r["_file"][len("B3_DECISIONS_"):-4]
        mine = sched.get(lane)
        beads = set(re.findall(r"BD-\d{3}", r["beads"] or ""))
        local = mine is not None and beads and beads <= mine
        text = " ".join(r.get(k) or "" for k in ("question", "options", "recommended"))
        r["_tier"] = 1 if r["kind"] == "unpinned" and local and not xwp.search(text) else 2
    open_ = [r for r in reqs if r["req_id"] not in decided]
    groups = defaultdict(list)
    for r in open_:
        m = re.search(r"§(\d+(?:\.\d+)?)", (r["plan_lines"] or "") + " " + (r["question"] or ""))
        groups[m.group(1) if m else "?"].append(r)
    out = ["# Open B3 decision requests, grouped by plan section", "",
           f"requests {len(reqs)}, open {len(open_)}, decided {len(reqs) - len(open_)}", ""]
    for sec in sorted(groups, key=lambda s: [int(x) if x.isdigit() else 999 for x in s.split(".")]):
        out += [f"## §{sec} ({len(groups[sec])})", ""]
        for r in sorted(groups[sec], key=lambda r: (r["kind"], r["req_id"])):
            out += [f"- **{r['req_id']}** [{r['kind']}, tier {r['_tier']}] {r['beads']} ({r['plan_lines']}): {r['question']}",
                    f"  - options: {r['options']}", f"  - recommended: {r['recommended']} ({r['why']})"]
        out.append("")
    if bad:
        out += ["## Bad rows", ""] + [f"- {b}" for b in bad]
    tsv = arg("--tsv")
    if tsv:
        with open(tsv, "w", encoding="utf-8", newline="") as f:
            w = csv.writer(f, delimiter="\t", lineterminator="\n")
            w.writerow(["tier", "lane_file"] + HEAD)
            for r in open_:
                w.writerow([r["_tier"], r["_file"]] + [r.get(k, "") for k in HEAD])
    t1 = sum(r["_tier"] == 1 for r in open_)
    o = arg("--out")
    if o:
        Path(o).write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"b3_decisions: requests={len(reqs)} open={len(open_)} (tier1 {t1}, tier2 {len(open_) - t1}) "
          f"decided={len(reqs) - len(open_)} bad_rows={len(bad)}"
          + (f" -> {o}" if o else ""))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
