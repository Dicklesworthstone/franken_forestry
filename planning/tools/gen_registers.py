#!/usr/bin/env python3
"""Consolidate every plan part's PART-REGISTERS block into the plan's generated registers.

Usage: python3 -I planning/tools/gen_registers.py planning/plan_parts [--out planning/plan_parts/GEN_registers.md]

Reads each `*.md` in the parts directory, extracts the fenced ```PART-REGISTERS block (lines `ID | text | §ref`,
`#` lines are comments), and:
  * reports duplicate IDs (same ID defined by two parts, or twice in one part);
  * checks FFOREST-REF codes against the spine §S10 block table and the exit-code table;
  * writes generated markdown: ADR index (§0.3), gate register (§36), kill register (§37), risk register (§38.2),
    OPEN register (§39), refusal catalogue (Appendix I), formats/registries (Appendix H), and the other families.
Exit status: 0 clean, 8 when any duplicate or block/exit violation is found (spine exit code 8 = verification
failure).  It never edits a part.
"""
import re
import sys
from collections import defaultdict
from pathlib import Path

PART_ORDER = ["P01_lead", "P2", "P3A", "P3B", "P3C", "P4", "P5A", "P5B", "P6_lead", "P7_lead",
              "PA_appendixA_lead", "PB_appendixB_lead"]
BLOCKS = [  # (lo, hi, meaning, owner parts)
    (100, 199, "domain law and semantic", {"P2", "P3A", "P3B", "P3C"}),
    (200, 299, "evidence, data, licence, confidentiality, provenance, staleness", {"P2", "P5A", "P5B"}),
    (300, 399, "authority, mandate, walls, SoD, release", {"P4"}),
    (400, 489, "claim limits (risk, carbon, obligations)", {"P3C"}),
    (490, 499, "Part II claim-limit guards", {"P2"}),
    (500, 599, "integration: FA bridge, FrankenSim worker, external oracles, MCP sidecar", {"P3C", "P5A", "P5B"}),
    (600, 699, "gym", {"P4"}),
    (700, 799, "forest state, growth and inventory", {"P3A"}),
]
EXITS = {0, 2, 3, 4, 5, 6, 7, 8, 9}
FAMILIES = [  # (title, regex on ID, target section)
    ("Decision records (ADR)", r"^ADR-", "§0.3"),
    ("Gates", r"^GATE-", "§36"),
    ("Kill criteria", r"^KILL-", "§37"),
    ("Risks and pre-mortem", r"^(RISK|PM)-", "§38.2"),
    ("OPEN items", r"^OPEN-", "§39"),
    ("Program bets", r"^BET-", "§2"),
    ("Invariants", r"^INV-", "parts"),
    ("Guards", r"^G-", "§11"),
    ("Formats and registries (FMT)", r"^FMT-", "App. H"),
    ("Upstream asks (UA)", r"^UA-", "§32/§34"),
    ("Refusal codes", r"^FFOREST-REF-", "App. I"),
]


def blocks_of(path):
    out, inside = [], False
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.strip().startswith("```PART-REGISTERS"):
            inside = True
            continue
        if inside and line.strip().startswith("```"):
            inside = False
            continue
        if inside and line.strip() and not line.lstrip().startswith("#"):
            cells = [c.strip() for c in line.split("|")]
            if len(cells) < 3:
                out.append((n, cells[0], " | ".join(cells[1:]), "", "MALFORMED"))
                continue
            out.append((n, cells[0], " | ".join(cells[1:-1]), cells[-1], ""))
    return out


def collect(d):
    """Return (rows, problems) for the parts directory d; rows are (part, line, id, text, ref)."""
    d = Path(d)
    parts = sorted(d.glob("*.md"), key=lambda p: (PART_ORDER.index(p.stem) if p.stem in PART_ORDER else 99, p.stem))
    rows, problems, seen = [], [], defaultdict(list)
    for p in parts:
        if p.stem.startswith(("GEN_", "MO-", "INTEGRATION")):
            continue
        for n, rid, text, ref, flag in blocks_of(p):
            if flag:
                problems.append(f"MALFORMED {p.name}:{n}: {rid}")
            rows.append((p.stem, n, rid, text, ref))
            seen[rid].append((p.stem, n, text))
    for rid, defs in sorted(seen.items()):
        if len(defs) > 1:
            problems.append(f"DUPLICATE {rid}: " + "; ".join(f"{s}:{n} '{t[:60]}'" for s, n, t in defs))
    return rows, problems


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    d = Path(argv[1])
    out_path = Path(argv[argv.index("--out") + 1]) if "--out" in argv else d / "GEN_registers.md"
    parts = sorted(d.glob("*.md"), key=lambda p: (PART_ORDER.index(p.stem) if p.stem in PART_ORDER else 99, p.stem))
    rows, problems = [], []
    seen = defaultdict(list)
    for p in parts:
        if p.stem.startswith(("GEN_", "MO-", "INTEGRATION")):
            continue
        for n, rid, text, ref, flag in blocks_of(p):
            if flag:
                problems.append(f"MALFORMED {p.name}:{n}: {rid}")
            rows.append((p.stem, n, rid, text, ref))
            seen[rid].append((p.stem, n, text))
    for rid, defs in sorted(seen.items()):
        if len(defs) > 1:
            where = "; ".join(f"{s}:{n} '{t[:60]}'" for s, n, t in defs)
            problems.append(f"DUPLICATE {rid}: {where}")
    for part, n, rid, text, ref in rows:
        m = re.match(r"^FFOREST-REF-(\d{3})$", rid)
        if not m:
            continue
        code = int(m.group(1))
        blk = next((b for b in BLOCKS if b[0] <= code <= b[1]), None)
        if blk is None:
            problems.append(f"NOBLOCK {rid} ({part}:{n})")
        elif part not in blk[3]:
            problems.append(f"BLOCK {rid} ({part}:{n}) is in {blk[0]}-{blk[1]} '{blk[2]}' owned by {sorted(blk[3])}")
        em = re.search(r"\(\s*(?:exit\s*)?(\d)\s*\)", text) or re.search(r"\bexit\s+(\d)\b", text)
        if not em:
            problems.append(f"NOEXIT {rid} ({part}:{n}): '{text[:70]}'")
        elif int(em.group(1)) not in EXITS:
            problems.append(f"BADEXIT {rid} ({part}:{n}): exit {em.group(1)}")
    lines = ["<!-- GENERATED by planning/tools/gen_registers.py from PART-REGISTERS blocks; do not edit by hand -->", ""]
    used = set()
    for title, rx, target in FAMILIES:
        fam = [r for r in rows if re.match(rx, r[2])]
        used.update(id(r) for r in fam)
        if not fam:
            continue
        if title == "Refusal codes":
            fam.sort(key=lambda r: r[2])
        lines += [f"### {title} ({len(fam)}; consolidated in {target})", "", "| ID | Statement | Defined in | Part |",
                  "|---|---|---|---|"]
        lines += [f"| {rid} | {text.replace('|', '/')} | {ref} | {part} |" for part, n, rid, text, ref in fam]
        lines.append("")
    rest = [r for r in rows if id(r) not in used]
    if rest:
        lines += [f"### Other IDs ({len(rest)})", "", "| ID | Statement | Defined in | Part |", "|---|---|---|---|"]
        lines += [f"| {rid} | {text.replace('|', '/')} | {ref} | {part} |" for part, n, rid, text, ref in rest]
        lines.append("")
    out_path.write_text("\n".join(lines), encoding="utf-8")
    fams = defaultdict(int)
    for r in rows:
        fams[re.sub(r"[-_]?\d.*$", "", r[2]).split("-")[0]] += 1
    print(f"parts={len(parts)} ids={len(rows)} unique={len(seen)} -> {out_path}")
    print("by family: " + ", ".join(f"{k}={v}" for k, v in sorted(fams.items(), key=lambda kv: -kv[1])))
    print(f"problems={len(problems)}")
    for p in problems:
        print("  " + p)
    return 8 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
