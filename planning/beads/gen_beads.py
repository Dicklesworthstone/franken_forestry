#!/usr/bin/env python3
"""Generate the plan's bead tables (Part VII §42) from planning/beads/beads.tsv and check the graph.

Input: beads.tsv with a header row: id, wp, title, depends, done_when  (depends = comma-separated BD ids or '-');
gate_beads.tsv (milestone, gate, bead, note): the bead that runs each §40 exit gate at each milestone.
Output (stdout): markdown — graph facts, then one table per work package, in the order WPs appear in wps.tsv.
Refuses: duplicate ids, unknown dependencies, self-dependencies, work packages missing from wps.tsv (exit 2);
cycles (exit 3); milestone-closure failures (exit 4, LD-01; P7 §40.1): a §40 exit gate with no run bead, or a run
bead that does not name its gate, is not under its milestone's exit bead, or sits under an earlier one.
Warns on stderr (exit unchanged) when a bead other than a milestone exit bead depends on another WP's internal bead
(P7 §41.2; exit and named interface beads come from README.md).
Run with: python3 -I planning/beads/gen_beads.py planning/beads [--p7 planning/plan_parts/P7_lead.md]
"""
import csv, re, sys
from collections import defaultdict, deque
from pathlib import Path

MILESTONES = ["M0", "M1", "M2", "M3", "M4"]
GATE_RX = r"GATE-[A-Z0-9]+(?:-[A-Za-z0-9]+)*"   # the gate-id pattern of planning/tools/assemble_plan.py
EXIT_BEADS_RX = r"(BD-\d{3}) closes M0, (BD-\d{3}) M1, (BD-\d{3}) M2, (BD-\d{3}) M3\s+and\s+(BD-\d{3})\s+M4"

def load(d):
    wps = []
    with open(f"{d}/wps.tsv", newline="") as f:
        for r in csv.DictReader(f, delimiter="\t"):
            wps.append(r)
    beads = []
    with open(f"{d}/beads.tsv", newline="") as f:
        for r in csv.DictReader(f, delimiter="\t"):
            r["deps"] = [] if r["depends"].strip() in ("", "-") else [x.strip() for x in r["depends"].split(",")]
            beads.append(r)
    return wps, beads

def exit_gates(p7):
    """(milestone, gate) pairs named in §40's "**Exit gates.**" blocks, parsed as assemble_plan.milestones_by_gate."""
    pairs = set()
    for m in re.finditer(r"^### 40\.\d (M\d)\b(.*?)(?=^### 40\.\d|^## 41)", p7, flags=re.M | re.S):
        ex = re.search(r"^\*\*Exit gates\.\*\*(.*?)(?=^\*\*|\Z)", m.group(2), flags=re.M | re.S)
        pairs |= {(m.group(1), g) for g in re.findall(GATE_RX, ex.group(1) if ex else "")}
    return pairs

def ancestors(byid, root):
    seen, stack = set(), [root]
    while stack:
        for x in byid[stack.pop()]["deps"]:
            if x not in seen:
                seen.add(x); stack.append(x)
    return seen

def closure(d, p7, byid):
    """LD-01: each §40 exit gate has one run bead (gate_beads.tsv) that names the gate, or the gate it aliases, and
    sits under its milestone's exit bead and under no earlier milestone's exit bead."""
    m = re.search(EXIT_BEADS_RX, p7)
    if not m:
        return ["P7 §40.1: the sentence 'BD-nnn closes M0, … M4' was not found"], {}, 0
    closer = dict(zip(MILESTONES, m.groups()))
    errs = [f"exit bead {b} ({ms}) is not a bead" for ms, b in closer.items() if b not in byid]
    if errs:
        return errs, closer, 0
    under = {ms: ancestors(byid, b) | {b} for ms, b in closer.items()}
    rows = list(csv.DictReader(open(f"{d}/gate_beads.tsv", newline="", encoding="utf-8"), delimiter="\t"))
    have, runs = set(), defaultdict(set)
    for r in rows:
        if (r["milestone"], r["gate"]) in have:
            errs.append(f"gate_beads.tsv: {r['milestone']} {r['gate']} listed twice")
        have.add((r["milestone"], r["gate"])); runs[r["bead"]].add(r["milestone"])
    want = exit_gates(p7)
    errs += [f"{ms} {g}: §40 exit gate with no run bead in gate_beads.tsv" for ms, g in sorted(want - have)]
    errs += [f"gate_beads.tsv: {ms} {g} is not among §40's {ms} exit gates" for ms, g in sorted(have - want)]
    rank = MILESTONES.index
    for r in rows:
        ms, g, b = r["milestone"], r["gate"], r["bead"]
        if b not in byid:
            errs.append(f"{ms} {g}: run bead {b} is not a bead"); continue
        text = byid[b]["title"] + " " + byid[b]["done_when"]
        named = [g] + re.findall(r"alias of (" + GATE_RX + ")", r.get("note") or "")
        if not any(re.search(re.escape(x) + r"(?![A-Za-z0-9-])", text) for x in named):
            errs.append(f"{ms} {g}: run bead {b} does not name {' or '.join(named)}")
        if b not in under[ms]:
            errs.append(f"{ms} {g}: run bead {b} is not under the {ms} exit bead {closer[ms]}")
        early = [j for j in MILESTONES[:rank(ms)] if b in under[j] and min(rank(x) for x in runs[b]) > rank(j)]
        if early:
            errs.append(f"{ms} {g}: run bead {b} is under the {early[0]} exit bead {closer[early[0]]}, "
                        f"so {early[0]} would wait on an {ms} gate")
        tags = set(re.findall(r"\((M\d)\b", byid[b]["title"]))
        if tags and not tags & runs[b]:
            errs.append(f"{ms} {g}: run bead {b} is titled {', '.join(sorted(tags))}")
    return errs, closer, len(rows)

def cross_wp(d, beads, byid, closers):
    """§41.2: only a milestone exit bead may depend on another WP's internal bead."""
    p = Path(d) / "README.md"
    rd = p.read_text(encoding="utf-8") if p.exists() else ""
    exits = set(re.findall(r"^\| WP-\d\d \| BD-\d+–BD-\d+ \| (BD-\d{3}) ", rd, flags=re.M))
    i = rd.find("## Named interface beads")
    iface = set(re.findall(r"^\| (BD-\d{3}) \|", rd[i:], flags=re.M)) if i >= 0 else set()
    ok = exits | iface | set(closers)
    return [f"{b['id']} ({b['wp']}) depends on {x}, an internal bead of {byid[x]['wp']}"
            for b in beads if b["id"] not in closers for x in b["deps"] if byid[x]["wp"] != b["wp"] and x not in ok]

def main():
    args = sys.argv[1:]
    p7_path = None
    if "--p7" in args:
        k = args.index("--p7"); p7_path = args[k + 1]; del args[k:k + 2]
    d = args[0] if args else "."
    p7_path = p7_path or str(Path(d).resolve().parent / "plan_parts" / "P7_lead.md")
    wps, beads = load(d)
    wp_ids = [w["wp"] for w in wps]
    ids = [b["id"] for b in beads]
    errs = []
    seen = set()
    for i in ids:
        if i in seen: errs.append(f"duplicate id {i}")
        seen.add(i)
    byid = {b["id"]: b for b in beads}
    for b in beads:
        if b["wp"] not in wp_ids: errs.append(f"{b['id']}: unknown WP {b['wp']}")
        for x in b["deps"]:
            if x == b["id"]: errs.append(f"{b['id']}: self-dependency")
            elif x not in byid: errs.append(f"{b['id']}: unknown dependency {x}")
    if errs:
        print("\n".join(errs), file=sys.stderr); sys.exit(2)
    # cycle check (Kahn) and longest chain
    indeg = {i: 0 for i in ids}; out = defaultdict(list)
    for b in beads:
        for x in b["deps"]:
            out[x].append(b["id"]); indeg[b["id"]] += 1
    q = deque([i for i in ids if indeg[i] == 0]); order = []
    roots = list(q)
    while q:
        n = q.popleft(); order.append(n)
        for m in out[n]:
            indeg[m] -= 1
            if indeg[m] == 0: q.append(m)
    if len(order) != len(ids):
        cyc = [i for i in ids if indeg[i] > 0]
        print("cycle among: " + ", ".join(cyc), file=sys.stderr); sys.exit(3)
    try:
        p7 = open(p7_path, encoding="utf-8").read()
        cerrs, closer, nruns = closure(d, p7, byid)
    except OSError as e:
        cerrs, closer, nruns = [f"milestone closure: {e}"], {}, 0
    if cerrs:
        print("milestone closure: " + "; ".join(cerrs), file=sys.stderr); sys.exit(4)
    for w in cross_wp(d, beads, byid, closer.values()):
        print("warning (§41.2): " + w, file=sys.stderr)
    dist = {i: 1 for i in ids}; prev = {i: None for i in ids}
    for n in order:
        for m in out[n]:
            if dist[n] + 1 > dist[m]: dist[m] = dist[n] + 1; prev[m] = n
    end = max(ids, key=lambda i: dist[i]); chain = []
    while end: chain.append(end); end = prev[end]
    chain.reverse()
    # WP graph
    wpdeps = defaultdict(set)
    for b in beads:
        for x in b["deps"]:
            if byid[x]["wp"] != b["wp"]: wpdeps[b["wp"]].add(byid[x]["wp"])
    nedges = sum(len(b["deps"]) for b in beads)
    orphans = [i for i in ids if not out[i] and not any(i in b["deps"] for b in beads) and byid[i]["deps"] == []]
    print("**Graph facts (computed by `planning/beads/gen_beads.py`).**")
    print(f"- {len(ids)} beads; {nedges} dependency edges; 0 cycles; 0 unknown dependencies.")
    print(f"- Milestone closure: {nruns} exit-gate runs (`gate_beads.tsv`) match §40's exit-gate lists; each run bead "
          f"is under its milestone's exit bead ({', '.join(closer[m] for m in MILESTONES)}) and under no earlier one.")
    print(f"- Root beads (no dependencies): {', '.join(roots)}.")
    print(f"- Longest dependency chain: {len(chain)} beads: {' → '.join(chain)}.")
    if orphans: print(f"- Isolated beads (no edges either way): {', '.join(orphans)}.")
    print()
    print("| WP | Title | Milestone | Depends on (derived from bead edges) | Beads |")
    print("|---|---|---|---|---|")
    for w in wps:
        n = sum(1 for b in beads if b["wp"] == w["wp"])
        dep = ", ".join(x for x in wp_ids if x in wpdeps[w["wp"]]) or "—"
        print(f"| {w['wp']} | {w['title']} | {w['milestone']} | {dep} | {n} |")
    for w in wps:
        rows = [b for b in beads if b["wp"] == w["wp"]]
        if not rows: continue
        print(f"\n### {w['wp']} · {w['title']}\n")
        if w.get("note"): print(w["note"] + "\n")
        print("| Bead | Title | Depends on | Done when |")
        print("|---|---|---|---|")
        for b in rows:
            print(f"| {b['id']} | {b['title']} | {', '.join(b['deps']) or '—'} | {b['done_when']} |")

if __name__ == "__main__":
    main()
