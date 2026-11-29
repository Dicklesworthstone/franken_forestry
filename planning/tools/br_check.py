#!/usr/bin/env python3
"""B4 checks on the br workspace (planning/beads/BR_CONVERSION_PLAN.md §B4).

Usage:
  python3 -I planning/tools/br_check.py --workspace <dir> [--phase B2|B3] [--beads planning/beads/beads.tsv]
      [--removals planning/beads/br_edge_removals.tsv] [--plan <plan_final.md>] [--export-dir <dir>] [--out <md>]

Reads `<workspace>/.beads/issues.jsonl` (run `br sync --flush-only` first) and checks:
  structure  (B3 and later) every task has the nine template headings in order and a non-empty acceptance;
             no "see §" / "per §" / "as in §" pointer outside `## Provenance`; description 1.5–40 KB;
  fidelity   every plan bead (external_ref BD-nnn) exists once, its plan done_when is contained verbatim
             (whitespace-normalised) in its acceptance, and its plan blocks edges are still present unless listed
             in the removals file (child, dep, reason);
  graph      `br dep cycles` is empty; every task has a parent-child edge to an epic; a task no task depends on
             is an exit bead or says why in `## Considerations` (a line containing "no dependents");
  export     with --plan: writes <export-dir>/beads.tsv in the plan TSV shape (split sub-beads fold into their
             plan bead; done_when = acceptance) and runs check_ancestry.py and check_edges.py on it.

Prints one summary line `br_check: problems=N (...)`. Exit 0 when N = 0, else 1; 2 usage; 5 I/O.
"""
import argparse
import csv
import json
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

HEADINGS = ["## Goal", "## Why this matters", "## Scope", "## Interfaces", "## Pinned specifics", "## Tests",
            "## Acceptance", "## Considerations", "## Provenance"]
POINTER = re.compile(r"\b(?:see|per|as in|cf\.)\s+§\s?\d", re.I)
EXIT_TITLE = re.compile(r"^(?:WP-\d\d|M\d) exit\b")


def norm(s):
    return re.sub(r"\s+", " ", s or "").strip()


def read_tsv(path):
    with open(path, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))  # beads.tsv is csv.DictWriter output: unquote


def deps_of(row):
    d = row["depends"].strip()
    return [] if d in ("", "-") else [x.strip() for x in d.split(",") if x.strip()]


def edges(issue):
    for d in issue.get("dependencies") or []:
        yield d.get("depends_on_id"), d.get("type", d.get("dependency_type"))


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--workspace", required=True)
    ap.add_argument("--phase", default="B3")
    ap.add_argument("--beads", default="planning/beads/beads.tsv")
    ap.add_argument("--removals", default="planning/beads/br_edge_removals.tsv")
    ap.add_argument("--plan")
    ap.add_argument("--export-dir")
    ap.add_argument("--out")
    a = ap.parse_args(argv)
    jl = Path(a.workspace) / ".beads/issues.jsonl"
    try:
        issues = [json.loads(l) for l in jl.read_text(encoding="utf-8").splitlines() if l.strip()]
    except OSError as e:
        print(f"cannot read {jl}: {e}", file=sys.stderr)
        return 5
    issues = [i for i in issues if i.get("status") != "tombstone"]
    by = {i["id"]: i for i in issues}
    plan_rows = [r for r in read_tsv(a.beads) if re.fullmatch(r"BD-\d{3}", r["id"])]
    plan = {r["id"]: r for r in plan_rows}
    removed = set()
    if Path(a.removals).exists():
        removed = {(r["child"], r["dep"]) for r in read_tsv(a.removals)}
    probs = Counter()
    notes = []

    def bad(kind, msg):
        probs[kind] += 1
        if sum(probs.values()) <= 400:
            notes.append(f"- [{kind}] {msg}")

    ref = {}
    for i in issues:
        x = i.get("external_ref") or ""
        if re.fullmatch(r"BD-\d{3}", x):
            if x in ref:
                bad("fidelity", f"{x} imported twice ({ref[x]}, {i['id']})")
            ref[x] = i["id"]
    plan_of = {v: k for k, v in ref.items()}
    for i in issues:  # split sub-beads (BD-nnn.a) fold into their plan bead for the export
        x = i.get("external_ref") or ""
        m = re.fullmatch(r"(BD-\d{3})\.[a-z]", x)
        if m:
            plan_of.setdefault(i["id"], m.group(1))
    for b, r in plan.items():
        if b not in ref:
            bad("fidelity", f"{b} missing from br")
            continue
        iss = by[ref[b]]
        if norm(r["done_when"]) not in norm(iss.get("acceptance_criteria")):
            bad("fidelity", f"{b} ({ref[b]}): plan done_when is not contained verbatim in the acceptance")
        have = {plan_of.get(t) for t, k in edges(iss) if k == "blocks"}
        kids = [j for j in issues if plan_of.get(j["id"]) == b and j["id"] != ref[b]]
        for j in kids:
            have |= {plan_of.get(t) for t, k in edges(j) if k == "blocks"}
        for d in deps_of(r):
            if d not in have and (b, d) not in removed:
                bad("fidelity", f"{b} lost its plan edge to {d} (no removal recorded)")

    tasks = [i for i in issues if i.get("issue_type") != "epic"]
    needed = Counter(t for i in issues for t, k in edges(i) if k == "blocks")
    for i in tasks:
        if not any(k == "parent-child" and by.get(t, {}).get("issue_type") == "epic" for t, k in edges(i)):
            bad("graph", f"{i['id']} has no parent epic")
        desc = i.get("description") or ""
        if not needed[i["id"]] and not EXIT_TITLE.match(i.get("title", "")) and "no dependents" not in desc:
            if a.phase != "B2":
                bad("graph", f"{i['id']} ({plan_of.get(i['id'])}): nothing depends on it and no reason is given")
        if a.phase == "B2":
            continue
        pos = [desc.find("\n" + h + "\n") if not desc.startswith(h + "\n") else 0 for h in HEADINGS]
        miss = [h for h, p in zip(HEADINGS, pos) if p < 0]
        if miss:
            bad("structure", f"{i['id']}: missing {', '.join(miss)}")
        elif pos != sorted(pos):
            bad("structure", f"{i['id']}: headings out of order")
        if not norm(i.get("acceptance_criteria")):
            bad("structure", f"{i['id']}: empty acceptance")
        prov = desc.find("\n## Provenance\n")
        body = desc if prov < 0 else desc[:prov]
        # The plan done_when must appear verbatim (fidelity), and some contain "per §x": that quote is not a pointer.
        pb = plan.get(plan_of.get(i["id"], ""), {})
        if pb.get("done_when", "").strip():
            body = body.replace(pb["done_when"].strip(), "")
        for m in POINTER.finditer(body):
            bad("structure", f"{i['id']}: pointer instead of content: '{body[max(0, m.start() - 30):m.end() + 20]}'")
        if not 1500 <= len(desc.encode()) <= 40000:
            bad("structure", f"{i['id']}: description is {len(desc.encode())} bytes (bounds 1,500–40,000)")

    p = subprocess.run(["br", "dep", "cycles", "--json", "--no-auto-import", "--no-auto-flush"], cwd=a.workspace,
                       capture_output=True, text=True)
    cyc = p.stdout.strip()
    try:
        cj = json.loads(cyc) if cyc else []
        n_cyc = len(cj.get("cycles", cj)) if isinstance(cj, (dict, list)) else 0
    except json.JSONDecodeError:
        n_cyc = 0 if not cyc or "no cycle" in cyc.lower() else 1
    if p.returncode != 0 or n_cyc:
        bad("graph", f"br dep cycles reported {n_cyc} cycle(s) (exit {p.returncode}): {cyc[:300]}")

    if a.plan and a.export_dir:
        ed = Path(a.export_dir)
        ed.mkdir(parents=True, exist_ok=True)
        rows = []
        for b in sorted(plan):
            if b not in ref:
                continue
            group = [ref[b]] + [j["id"] for j in issues if plan_of.get(j["id"]) == b and j["id"] != ref[b]]
            ds = sorted({plan_of[t] for g in group for t, k in edges(by[g]) if k == "blocks" and t in plan_of}
                        - {b})
            acc = " ".join(norm(by[g].get("acceptance_criteria")) for g in group)
            title = by[ref[b]].get("title", "").replace("\t", " ")
            rows.append([b, plan[b]["wp"], title, ",".join(ds) or "-", acc.replace("\t", " ")])
        with open(ed / "beads.tsv", "w", encoding="utf-8", newline="") as f:
            f.write("id\twp\ttitle\tdepends\tdone_when\n")
            for r in rows:
                f.write("\t".join(r) + "\n")
        for tool in ("check_ancestry", "check_edges"):
            q = subprocess.run([sys.executable, "-I", f"planning/beads/{tool}.py", "--plan", a.plan, "--beads",
                                str(ed / "beads.tsv"), "--out", str(ed / f"{tool}.md")], capture_output=True,
                               text=True)
            last = (q.stdout.strip().splitlines() or ["(no output)"])[-1]
            print(f"{tool} on br export: {last}")
            if "candidates=0" not in last:
                bad("export", f"{tool}: {last}")

    summary = (f"br_check: problems={sum(probs.values())} ({', '.join(f'{k} {v}' for k, v in sorted(probs.items()))}"
               f"{'' if probs else 'none'}); issues={len(issues)} tasks={len(tasks)} plan_beads={len(plan)} "
               f"phase={a.phase}")
    if a.out:
        Path(a.out).write_text(summary + "\n\n" + "\n".join(notes) + "\n", encoding="utf-8")
    else:
        print("\n".join(notes[:40]))
    print(summary)
    return 0 if not probs else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
