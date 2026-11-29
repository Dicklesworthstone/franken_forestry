#!/usr/bin/env python3
"""Build the B3 context pack for one work package (planning/beads/BR_CONVERSION_PLAN.md §B3): every plan text the
WP's beads cite, so an elaboration lane can write self-contained br descriptions without guessing.

Usage:
  python3 -I planning/tools/bead_context_pack.py --plan <frozen plan.md> --wp WP-nn --out <pack.md>
      [--beads planning/beads/beads.tsv] [--idmap planning/beads/br_idmap.tsv] [--section-cap 30000]

The pack holds, in order:
  1. the WP's beads (plan id, br id when the id map exists, milestone-independent row text);
  2. each bead's dependencies and dependents with their WP and title (cross-WP neighbours are interfaces);
  3. the full text of every plan section the beads cite (§N.M blocks; a bare §N gives its intro and child
     headings), in plan order, deduplicated;
  4. definitions of every cited identifier not already inside an included section: Rust items (`struct`, `enum`,
     `type`, `trait`), bold-lead bullets, table rows (refusal codes, registries) and headings, for ADR-, FMT-, GATE-,
     INV-, KILL-, BET-, OPEN- ids, FFOREST-REF codes, backticked CamelCase types, `fforest …` verbs and registry
     paths;
  5. identifiers it could not resolve (the lane must find them or raise OPEN-B3).

Exit codes: 0 ok; 2 usage; 8 the WP has no beads.
"""
import argparse
import csv
import hashlib
import re
import sys
from pathlib import Path

HEAD = re.compile(r"^(#{1,5}) (.*)$")
ID_RX = re.compile(r"\b(?:ADR|FMT|GATE|INV|KILL|BET|OPEN)-[A-Z0-9]+(?:-[A-Z0-9]+)*\b|\bFFOREST-REF-\d{3}\b")
SEC_RX = re.compile(r"§\s?((?:[0-9]+|[A-I])(?:\.[0-9]+)*)")
TYPE_RX = re.compile(r"`([A-Z][a-z0-9]+(?:[A-Z][A-Za-z0-9]*)+)(?:<[^`]*>)?`")
VERB_RX = re.compile(r"`(fforest [a-z][a-z-]*(?: [a-z][a-z-]*)?)")
REG_RX = re.compile(r"`(registries/[a-z_]+\.toml)`")


def read_tsv(path):
    with open(path, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))  # beads.tsv is csv.DictWriter output: unquote


def deps_of(row):
    d = row["depends"].strip()
    return [] if d in ("", "-") else [x.strip() for x in d.split(",") if x.strip()]


def heading_index(lines):
    """[(line_no, level, key, text)]; key is the leading section number ('14.8', '23', 'E', 'E.2') or None."""
    out = []
    fence = False
    for i, l in enumerate(lines):
        if l.startswith("```"):
            fence = not fence
        if fence:
            continue
        m = HEAD.match(l)
        if not m:
            continue
        t = m.group(2)
        k = re.match(r"(\d+(?:\.\d+)*)\.?\s", t) or re.match(r"Appendix ([A-I])\b", t) or re.match(r"([A-I]\.\d+)\s", t)
        out.append((i, len(m.group(1)), k.group(1) if k else None, t))
    return out


def block(lines, heads, idx, intro_only=False):
    i, lvl, _, _ = heads[idx]
    end = len(lines)
    for j in range(idx + 1, len(heads)):
        if heads[j][1] <= lvl or (intro_only and heads[j][1] > lvl):
            end = heads[j][0]
            break
    text = "\n".join(lines[i:end]).rstrip()
    if intro_only:
        kids = [h[3] for h in heads[idx + 1:] if h[1] == lvl + 1 and h[0] >= end][:40]
        stop = next((h[0] for h in heads[idx + 1:] if h[1] <= lvl), len(lines))
        kids = [h[3] for h in heads[idx + 1:] if h[1] == lvl + 1 and h[0] < stop]
        if kids:
            text += "\n\n(Child headings: " + "; ".join(kids) + ")"
    return i, text


def find_section(lines, heads, key):
    exact = [n for n, h in enumerate(heads) if h[2] == key]
    if exact:
        n = exact[0]
        return block(lines, heads, n, intro_only=heads[n][1] <= 2 and "." not in key)
    if "." in key:
        return find_section(lines, heads, key.rsplit(".", 1)[0])
    return None


def item_at(lines, i, cap=60):
    """A Rust item or bullet or table row starting at line i, with its leading comment lines."""
    start = i
    while start > 0 and lines[start - 1].lstrip().startswith(("//", "#[")):
        start -= 1
    l = lines[i]
    if l.lstrip().startswith("|"):
        hdr = i
        while hdr > 0 and lines[hdr - 1].lstrip().startswith("|"):
            hdr -= 1
        rows = lines[hdr:hdr + 2] if hdr + 1 < i else []
        return "\n".join(rows + [l])
    if re.search(r"\b(struct|enum|trait)\b", l) and "{" in "".join(lines[i:i + 3]):
        depth, out = 0, []
        for l2 in lines[i:i + cap]:
            out.append(l2)
            depth += l2.count("{") - l2.count("}")
            if depth <= 0 and "{" in "".join(out):
                break
        return "\n".join(lines[start:i] + out)
    ind = len(l) - len(l.lstrip())
    out = [l]
    for l2 in lines[i + 1:i + cap]:
        if not l2.strip() or (len(l2) - len(l2.lstrip())) <= ind and not l2.startswith(" " * (ind + 1)):
            break
        out.append(l2)
    return "\n".join(lines[start:i] + out)


def find_def(lines, heads, tok, in_sections):
    """(line_no, excerpt) of the most definition-like occurrence of tok, or None."""
    esc = re.escape(tok)
    pats = [rf"\b(?:struct|enum|type|trait)\s+{esc}\b", rf"^\s*(?:- |\d+\. )?\*\*`?{esc}`?\*?\*?", rf"^\|\s*`?{esc}`?\s*\|",
            rf"^#{{1,5}} .*\b{esc}\b", rf"`{esc}`(?: \([^)]*\))? (?:is|are) (?:a|an|the|one)\b", rf"`{esc}`: ",
            rf"\b{esc}\b"]
    for p in pats:
        rx = re.compile(p)
        for i, l in enumerate(lines):
            if rx.search(l):
                if any(a <= i < b for a, b in in_sections):
                    return i, None
                if p.startswith("^#"):
                    # a `# …` line inside a code fence is not a heading (not in `heads`): treat it as an item
                    n = next((n for n, h in enumerate(heads) if h[0] == i), None)
                    if n is not None:
                        return i, block(lines, heads, n)[1][:8000]
                return i, item_at(lines, i)
    return None


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--plan", required=True)
    ap.add_argument("--wp", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--beads", default="planning/beads/beads.tsv")
    ap.add_argument("--idmap", default="planning/beads/br_idmap.tsv")
    ap.add_argument("--section-cap", type=int, default=30000)
    a = ap.parse_args(argv)
    raw = Path(a.plan).read_bytes()
    lines = raw.decode("utf-8").split("\n")
    heads = heading_index(lines)
    rows = [r for r in read_tsv(a.beads) if re.fullmatch(r"BD-\d{3}", r["id"])]
    byid = {r["id"]: r for r in rows}
    mine = [r for r in rows if r["wp"] == a.wp]
    if not mine:
        print(f"no beads for {a.wp}", file=sys.stderr)
        return 8
    brid = {r["plan_id"]: r["br_id"] for r in read_tsv(a.idmap)} if Path(a.idmap).exists() else {}
    dependents = {}
    for r in rows:
        for d in deps_of(r):
            dependents.setdefault(d, []).append(r["id"])
    text = " ".join(r["title"] + " " + r["done_when"] for r in mine)

    out = [f"# Context pack {a.wp} (B3)", "",
           f"Plan: `{a.plan}` sha256 `{hashlib.sha256(raw).hexdigest()}`; {len(mine)} beads.", "",
           "## 1. Beads", ""]
    for r in mine:
        out += [f"### {r['id']}" + (f" ({brid[r['id']]})" if r["id"] in brid else "") + f": {r['title']}", "",
                f"- depends: {r['depends']}", f"- done_when: {r['done_when']}", ""]
    out += ["## 2. Neighbours", ""]
    for r in mine:
        ds = [f"{d} [{byid[d]['wp']}] {byid[d]['title']}" for d in deps_of(r) if d in byid]
        us = [f"{u} [{byid[u]['wp']}] {byid[u]['title']}" for u in dependents.get(r["id"], [])]
        out += [f"- **{r['id']}** needs: " + ("; ".join(ds) or "none"),
                f"  - needed by: " + ("; ".join(us) or "none (check it is an exit bead or has a reason)")]
    keys = sorted(set(SEC_RX.findall(text)), key=lambda k: [int(x) if x.isdigit() else ord(x) for x in k.split(".")])
    got, spans, missing = {}, [], []
    for k in keys:
        f = find_section(lines, heads, k)
        if not f:
            missing.append("§" + k)
            continue
        i, t = f
        if i in got:
            continue
        if len(t) > a.section_cap:
            t = t[:a.section_cap] + f"\n\n[... section truncated at {a.section_cap} chars; read plan line {i + 1} on]"
        got[i] = (k, t)
        spans.append((i, i + t.count("\n") + 1))
    out += ["", "## 3. Cited plan sections", ""]
    for i in sorted(got):
        k, t = got[i]
        out += [f"<!-- §{k}: plan line {i + 1} -->", t, ""]
    toks = sorted(set(ID_RX.findall(text)) | set(TYPE_RX.findall(text)) | set(VERB_RX.findall(text))
                  | set(REG_RX.findall(text)))
    out += ["## 4. Definitions of cited identifiers (outside the sections above)", ""]
    unresolved, inside = [], 0
    for t in toks:
        d = find_def(lines, heads, t, spans)
        if d is None:
            unresolved.append(t)
        elif d[1] is None:
            inside += 1
        else:
            out += [f"### `{t}` (plan line {d[0] + 1})", "", d[1], ""]
    out += ["## 5. Unresolved", "", "Sections not found: " + (", ".join(missing) or "none"),
            "Identifiers not found in the plan: " + (", ".join(unresolved) or "none"), ""]
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text("\n".join(out), encoding="utf-8")
    size = Path(a.out).stat().st_size
    print(f"pack {a.wp}: beads={len(mine)} sections={len(got)} defs={len(toks) - len(unresolved) - inside} "
          f"(+{inside} inside sections) unresolved={len(unresolved)} missing_sections={len(missing)} "
          f"bytes={size} -> {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
