#!/usr/bin/env python3
"""Semantic ancestry check: a bead that tests a type, format, refusal or gate built by another bead must depend on
that bead, directly or transitively (VALIDATION_PROBE_R3 §7.3 found 21 such missing edges by hand).

Usage:
  python3 -I planning/beads/check_ancestry.py [--beads planning/beads/beads.tsv] [--plan <assembled plan.md>]
      [--out <report.md>]

Owners. A bead owns a name when its title introduces it:
  - a backticked CamelCase type (`ForestTime`);
  - a format id (FMT-CAS-1);
  - a refusal code written FFOREST-REF-nnn;
  - a gate, when the title is "GATE-X run …" (the run bead owns the gate's record).
A name introduced by two or more titles has no single owner and is reported once under "ambiguous", so the lead can
name one owner.

Uses. A bead uses a name when its done_when mentions it, in the same forms. With --plan, a bead also uses every
type that the fenced code of each `§X.Y` its title cites uses (the code it builds needs those types). A use is satisfied when one of these
holds:
  - the bead is the owner;
  - the owner is an ancestor of the bead;
  - the owner is a descendant of the bead (a closer that checks a later record is not a build dependency).
Every other use is reported as a candidate missing edge: user bead → owner bead.

A reviewed non-dependency is recorded in planning/beads/ancestry_allow.tsv (columns bead, name, reason) and is
not reported again.

This is a heuristic. A reported edge can be wrong (the done_when names a type only in passing); an unreported
edge can still be missing (the type is named in words). The report gives the evidence for each, and the bead
refresh decides.

Exit codes: 0 no candidates; 4 candidates found (report written); 2 usage; 5 I/O.
"""
import collections
import csv
import re
import sys
from pathlib import Path

CAMEL = r"(?<![-\w.:/])([A-Z][a-z0-9]+(?:[A-Z][A-Za-z0-9]*)+)(?![-\w])"
FMT = r"\b(FMT-[A-Z0-9]+-\d+)\b"
REF = r"\b(FFOREST-REF-\d{3})\b"
GATE = r"\b(GATE-[A-Z0-9-]+?-\d+[a-z]?)\b"


def names(text, title=False):
    out = set()
    for span in re.findall(r"`([^`\n]{1,200})`", text or ""):
        out.update(re.findall(CAMEL, span))
    out.update(re.findall(FMT, text or ""))
    out.update(re.findall(REF, text or ""))
    if title:
        m = re.match(r"\s*(GATE-[A-Z0-9-]+?-\d+[a-z]?)\b.*\brun\b", text or "")
        if m:
            out.add(m.group(1))
    else:
        out.update(re.findall(GATE, text or ""))
    return out


def section_types(plan):
    """Types used inside fenced code in each `### X.Y` section of an assembled plan."""
    out, cur, fenced = collections.defaultdict(set), None, False
    for line in Path(plan).read_text(encoding="utf-8").split("\n"):
        m = re.match(r"^### (\d+\.\d+)\b", line)
        if m:
            cur = m.group(1)
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if fenced and cur:
            code = re.sub(r"//[^\n]*", "", line)
            out[cur].update(re.findall(r"(?<![-\w.:/])([A-Z][a-z0-9]+(?:[A-Z][A-Za-z0-9]*)+)(?![-\w])", code))
    return out


def main(argv):
    def arg(n, d=None):
        return argv[argv.index(n) + 1] if n in argv and argv.index(n) + 1 < len(argv) else d
    path, out = arg("--beads", "planning/beads/beads.tsv"), arg("--out")
    try:
        rows = list(csv.DictReader(open(path, newline="", encoding="utf-8"), delimiter="\t"))
    except OSError as e:
        print(e, file=sys.stderr)
        return 5
    if not rows or "done_when" not in rows[0]:
        print("beads.tsv lacks the expected columns", file=sys.stderr)
        return 2
    deps = {r["id"]: {d.strip() for d in (r["depends"] or "").split(",") if d.strip().startswith("BD-")}
            for r in rows}
    anc = {}

    def ancestors(b, stack=()):
        if b in anc:
            return anc[b]
        acc = set()
        for d in deps.get(b, ()):
            if d in stack:
                continue
            acc.add(d)
            acc |= ancestors(d, stack + (b,))
        anc[b] = acc
        return acc
    for b in deps:
        ancestors(b)
    owners = collections.defaultdict(set)
    for r in rows:
        for n in names(r["title"], title=True):
            owners[n].add(r["id"])
    single = {n: next(iter(o)) for n, o in owners.items() if len(o) == 1}
    ambiguous = {n: sorted(o) for n, o in owners.items() if len(o) > 1}
    sec_types = section_types(arg("--plan")) if arg("--plan") else {}
    allow_p = Path(__file__).with_name("ancestry_allow.tsv")
    allowed = set()
    if allow_p.exists():
        for l in allow_p.read_text(encoding="utf-8").split("\n")[1:]:
            c = l.split("\t")
            if len(c) >= 3 and c[0].startswith("BD-"):
                allowed.add((c[0].strip(), c[1].strip()))
    cand = collections.defaultdict(list)
    for r in rows:
        b = r["id"]
        used = names(r["done_when"])
        for ref in re.findall(r"§(\d+\.\d+)", r["title"] or ""):
            used |= sec_types.get(ref, set())
        for n in sorted(used - names(r["title"], title=True)):
            o = single.get(n)
            if not o or o == b or o in anc[b] or b in anc.get(o, set()) or (b, n) in allowed:
                continue
            cand[b].append((n, o))
    total = sum(len(v) for v in cand.values())
    title = {r["id"]: r["title"] for r in rows}
    lines = ["# Semantic ancestry check (planning/beads/check_ancestry.py)", "",
             f"Beads: {len(rows)}. Names with one owning bead: {len(single)}; with several: {len(ambiguous)}. "
             f"**Candidate missing edges: {total}**, on {len(cand)} beads.", "",
             "## Candidate missing edges (user → owner)", "", "| Bead | Needs | Owner | Owner's title |",
             "|---|---|---|---|"]
    for b in sorted(cand):
        for n, o in cand[b]:
            lines.append(f"| {b} | `{n}` | {o} | {title[o][:90]} |")
    lines += ["", "## Names introduced by more than one title (name one owner)", "", "| Name | Beads |", "|---|---|"]
    for n in sorted(ambiguous):
        lines.append(f"| `{n}` | {', '.join(ambiguous[n])} |")
    rep = "\n".join(lines) + "\n"
    if out:
        Path(out).write_text(rep, encoding="utf-8")
    print(f"ancestry: candidates={total} on {len(cand)} beads; ambiguous owners={len(ambiguous)}"
          + (f" -> {out}" if out else ""))
    return 4 if total else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
