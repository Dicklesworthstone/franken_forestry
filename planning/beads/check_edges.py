#!/usr/bin/env python3
"""Edge checks that check_ancestry.py cannot see (VALIDATION_PROBE_R4 §9.3 rule 3; R5 lead).

Usage:
  python3 -I planning/beads/check_edges.py --plan <assembled plan.md> [--beads planning/beads/beads.tsv]
      [--out <report.md>]

Three checks, each reporting candidates for the bead refresh to decide:
  - cite: a bead's done_when names another bead id that is neither an ancestor nor a descendant. Usually an edge
    is missing, or the text should name a type or gate instead of a bead.
  - ref: a done_when asserts a refusal by bare number ("refuses 627", "627 (exit 6)") and the bead whose title owns
    FFOREST-REF-627 is neither an ancestor nor a descendant.
  - layer: a bead uses a name (as check_ancestry.py counts uses) whose owning bead sits in a higher §31.5 layer
    (order S0 < K0 < K1 < K2 < K3 < K4 < S1 < E < U). A bead's layer comes from the crates its title names, else
    the crates named in the sections its title cites, else its work package (WP_LAYER); beads with no single layer
    are skipped. Layers inferred this way can be wrong: read the report's "source" column.

A reviewed non-dependency is recorded in planning/beads/ancestry_allow.tsv (columns bead, name, reason) with name
`cite:BD-nnn`, `ref:nnn` or `layer:Name`, and is not reported again.

Exit codes: 0 no candidates; 4 candidates found (report written); 2 usage; 5 I/O.
"""
import collections
import csv
import importlib.util
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("check_ancestry", HERE / "check_ancestry.py")
ca = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ca)

ORDER = ["S0", "K0", "K1", "K2", "K3", "K4", "S1", "E", "U"]
WP_LAYER = {"WP-02": "S1", "WP-04": "K0", "WP-05": "K1", "WP-06": "K2", "WP-09": "U"}
CRATE = re.compile(r"\b(fforest-[a-z0-9-]*[a-z0-9])(?:::(\{[^}]*\}|[a-z_]+))?")


def layer_map(text):
    """crate or crate::module -> set of layers, from the §31.5 table."""
    i = text.find("### 31.5 ")
    m = collections.defaultdict(set)
    if i < 0:
        return m
    for line in text[i:i + 8000].split("\n"):
        if not line.startswith("| ") or line.startswith(("| Layer", "|---")):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) < 2:
            continue
        lay = cells[0].split()[0]
        for tok in re.findall(r"`([^`]+)`", cells[1]):
            tok = "fforest" + tok.strip() if tok.strip().startswith("-") else tok.strip()
            mm = CRATE.match(tok)
            if not mm:
                continue
            crate, mod = mm.groups()
            m[crate].add(lay)
            for x in (mod or "").strip("{}").split(","):
                if x.strip():
                    m[f"{crate}::{x.strip()}"].add(lay)
    return m


def one_layer(text, lm):
    lays = set()
    for crate, mod in CRATE.findall(text or ""):
        mods = [x.strip() for x in mod.strip("{}").split(",") if x.strip()]
        if mods and all(f"{crate}::{x}" in lm for x in mods):
            for x in mods:
                lays |= lm[f"{crate}::{x}"]
        elif crate in lm:
            lays |= lm[crate]
    lays &= set(ORDER)
    return next(iter(lays)) if len(lays) == 1 else None


def main(argv):
    def arg(n, d=None):
        return argv[argv.index(n) + 1] if n in argv and argv.index(n) + 1 < len(argv) else d
    plan, path, out = arg("--plan"), arg("--beads", "planning/beads/beads.tsv"), arg("--out")
    if not plan:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        text = Path(plan).read_text(encoding="utf-8")
        rows = list(csv.DictReader(open(path, newline="", encoding="utf-8"), delimiter="\t"))
        allow_p = HERE / "ancestry_allow.tsv"
        allow_lines = allow_p.read_text(encoding="utf-8").split("\n")[1:] if allow_p.exists() else []
    except OSError as e:
        print(e, file=sys.stderr)
        return 5
    allowed = {(c[0].strip(), c[1].strip()) for c in (l.split("\t") for l in allow_lines) if len(c) >= 3}
    byid = {r["id"]: r for r in rows}
    deps = {r["id"]: {d.strip() for d in (r["depends"] or "").split(",") if d.strip().startswith("BD-")}
            for r in rows}
    anc = {}

    def ancestors(b, stack=()):
        if b in anc:
            return anc[b]
        acc = set()
        for d in deps.get(b, ()):
            if d not in stack:
                acc.add(d)
                acc |= ancestors(d, stack + (b,))
        anc[b] = acc
        return acc
    for b in deps:
        ancestors(b)

    def related(a, b):
        return a == b or b in anc[a] or a in anc.get(b, set())
    owners = collections.defaultdict(set)
    for r in rows:
        for n in ca.names(r["title"], title=True):
            owners[n].add(r["id"])
    single = {n: next(iter(o)) for n, o in owners.items() if len(o) == 1}
    hits = []  # (kind, bead, name, owner, note)
    for r in rows:
        b = r["id"]
        for c in sorted(set(re.findall(r"\bBD-\d{3}\b", r["done_when"] or ""))):
            if c in byid and not related(b, c) and (b, f"cite:{c}") not in allowed:
                hits.append(("cite", b, c, c, byid[c]["title"][:80]))
    ref_owner = {n[-3:]: o for n, o in single.items() if n.startswith("FFOREST-REF-")}
    for r in rows:
        b, dw = r["id"], r["done_when"] or ""
        nums = set(re.findall(r"(?:refus\w*|rejects?|fails? closed with)\s+(?:with\s+)?(\d{3})\b", dw))
        nums |= set(re.findall(r"\b(\d{3})\s*\(exit \d\)", dw))
        for n in sorted(nums):
            o = ref_owner.get(n)
            if o and not related(b, o) and (b, f"ref:{n}") not in allowed:
                hits.append(("ref", b, n, o, byid[o]["title"][:80]))
    lm = layer_map(text)
    sec_text = {}
    for chunk in re.split(r"(?m)^(?=### \d+\.\d+ )", text)[1:]:
        sec_text[re.match(r"### (\d+\.\d+)", chunk).group(1)] = chunk

    def infer(r):
        v = one_layer(r["title"], lm)
        if v:
            return v, "title"
        v = one_layer(" ".join(sec_text.get(x, "") for x in re.findall(r"§(\d+\.\d+)", r["title"] or "")), lm)
        if v:
            return v, "section"
        return (WP_LAYER[r["wp"]], "wp") if r["wp"] in WP_LAYER else (None, None)
    lay = {r["id"]: infer(r) for r in rows}
    sec_types = ca.section_types(plan)
    for r in rows:
        b = r["id"]
        if not lay[b][0]:
            continue
        used = ca.names(r["done_when"])
        for ref in re.findall(r"§(\d+\.\d+)", r["title"] or ""):
            used |= sec_types.get(ref, set())
        for n in sorted(used - ca.names(r["title"], title=True)):
            o = single.get(n)
            if not o or o == b or not lay[o][0] or (b, f"layer:{n}") in allowed:
                continue
            if ORDER.index(lay[o][0]) > ORDER.index(lay[b][0]):
                hits.append(("layer", b, n, o, f"{lay[b][0]} ({lay[b][1]}) uses {lay[o][0]} ({lay[o][1]})"))
    counts = collections.Counter(h[0] for h in hits)
    lines = ["# Edge checks (planning/beads/check_edges.py)", "",
             f"Beads: {len(rows)}; with an inferred layer: {sum(1 for v in lay.values() if v[0])}. "
             f"**Candidates: {len(hits)}** (cite {counts['cite']}, ref {counts['ref']}, layer {counts['layer']}).", "",
             "| Kind | Bead | Name | Owner | Note |", "|---|---|---|---|---|"]
    lines += [f"| {k} | {b} | `{n}` | {o} | {note} |" for k, b, n, o, note in hits]
    if out:
        Path(out).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"edges: candidates={len(hits)} (cite {counts['cite']}, ref {counts['ref']}, layer {counts['layer']})"
          + (f" -> {out}" if out else ""))
    return 4 if hits else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
