#!/usr/bin/env python3
"""Check cross-references in an assembled plan and report them by owning part.

Usage (from anywhere; stdlib only):
    python3 -I planning/tools/assemble_plan.py --out <scratch>/plan.md
    python3 -I planning/tools/check_xrefs.py --plan <scratch>/plan.md [--out REPORT.md] [--note TEXT]
        [--top N] [--strict-registers]

The plan is read, never written. The repo-root plan is never an output. Checks:
  1. Section references. A plan reference is `§N` or `§N.M`, or a range such as `§13.4–13.5` or `§19–§20`. It
     must resolve to a plan heading: a section `## N.` (Part 0 uses `## 0.M`) or a subsection `### N.M`. An
     appendix reference, `App. X`, `Appendix X` or `Appendix X.n`, must resolve to `## Appendix X` or `### X.n`.
     A spine reference, `§Sn` or `§Sn.m`, must resolve to a PLAN_SPINE.md heading `## Sn.` (m being a numbered
     item there). A register row's section column (`ID | text | 13.6`) must resolve too.
     Three kinds of reference are skipped and counted:
       - references into external documents (`B2 §6.12`, `X4 §3.8`, `R6 §1.13`, `arithmetic.py §3`,
         `SN overview §4.7.1`);
       - statutes (`§631(b)`, `16 U.S.C. § 1531`, and any § number of 100 or more without a part prefix);
       - legal references written `§ 2276`, with a space.
  2. Cited IDs. These families are checked: GATE-, KILL-, OPEN-, ADR-, FMT-, INV-, BET-, UA-, FFOREST-REF-nnn,
     KA-n, PX-nn, D-nn and C### (MOR claims).
       - Each cited ID needs a register row (gen_registers.collect on the parts directory). An ID that PLAN_SPINE.md
         defines counts as registered.
       - Investigation-lineage IDs are counted, not checked. That covers a design pass's own IDs (INV-B2-1,
         OPEN-B7-5) when unregistered, IDs cited after a pass or project name (`B3 PX-3`, `mining INV-016`,
         `FM GATE-FREE`), and another project's ID named as an analogue (`KILL-HEAD-1 analogue`).
       - A family-prefix cite (`GATE-AUTH`, `GATE-PROMOTE`) resolves when a registered ID starts with it plus `-`,
         or a template row (`GATE-PROMOTE-<class>`) registers it. These are counted separately.
       - C### must have a record in MOR_CLAIMS.jsonl.
       - KA-n, PX-nn and D-nn have no register rows anywhere. Lead ruling (R2, 2026-11-28): their definition
         sites suffice, because a known answer, a planted exploit and a disagreement entry are each defined once,
         in place, with their values. Each ID resolves against a bold `**KA-n**` or `**PX-nn**` in the plan, or a
         `| D-n |` row in planning/brenner/distillations/disagreement_register.md; an unresolved one is a problem.
         The families are listed as structural notes, not problems. `--strict-registers` instead counts every such
         cite as a problem.
       - Register rows whose ID cell is not an ID (for example `Retired: OPEN-B5-2`) are reported as hygiene
         problems.
  3. Verbs. Every backticked `fforest <verb> <sub>` must be in the verb inventory. §29.11 says the inventory is
     the union of each part's verb rows (GATE-SCOPE-01 reads that union from `registries/verbs.toml`), so it is
     parsed from the plan's own definitions:
       - rows of every table whose first header cell is `Verb`, where a bare sibling span inherits the verb
         (`fforest plan draft` / `check` / `diff` defines plan draft, plan check and plan diff);
       - `**Verbs.**` paragraphs and milestone bullets (`- [M1] …`, `- **M0**: …`) in sections whose heading
         names verbs;
       - lines in those sections that begin with a backticked `fforest` command;
       - bullets that open with a bold command (`- **`fforest brief stand|tract <id>`**`, §29.5 and §29.8);
       - the bare verb names that §29.11 lists (`triage`, `world list|show`, …).
     The key is (verb, sub), with `a|b` alternations expanded; in a definition, word alternatives after a
     placeholder count too (`robot-docs guide|schema <id>|exit-codes`). A bare `fforest <verb>` resolves if the
     verb has any row. Wrapped lines are joined into paragraphs first, so a span broken across lines reads whole;
     fenced code is not read for verbs.
  4. Uncited registered IDs: registered IDs cited nowhere but their own register row and their own definition
     site. A definition site is a bold `**ID**` opening a bullet, or the first cell of a table row, when it sits
     in the section the register row names. Lines of the generated register tables (GEN:ADR, GATES, KILLS, OPEN,
     FMT, REFUSALS) do not count. Every other plan line counts, fenced code and bead tables included, and so does
     every other register row. Ranges (`PX-01…PX-20`, `KA-1…6`) are expanded and refusal codes written short
     (`103 NonAdditiveAggregate`, `| 301/302/303 |`) count as FFOREST-REF cites. Tombstone rows (Retired,
     Closed, Moved, Alias) are listed, not checked.
     Advisory, not a problem: GATE-, KILL- and BET- IDs cited only inside their own register section; the
     same count for every family is printed after it.

Lines map back to part files by exact text, with claim ids canonicalised as assemble_plan does. Ties go to the
part of the previous line, moving forward. Bead-table rows map to the beads_*.tsv file that holds the bead.
Generated register tables are located exactly by regenerating them with assemble_plan.generated(). Unmapped
lines (part headings, bead headers, stale text) are owned by `assembly`.

Exit status: 0 clean; 8 when any problem is found (spine §S10 exit 8 = verification failure); 2 on a usage error.
"""
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOLS = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import assemble_plan  # noqa: E402  (our own module; importing it has no side effects)
import gen_registers  # noqa: E402

ROOT_PLAN = (ROOT / "COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md").resolve()
SKIP_PARTS = ("GEN_", "MO-", "INTEGRATION")
GEN_REGISTER_KEYS = ("GEN:ADR", "GEN:GATES", "GEN:KILLS", "GEN:OPEN", "GEN:FMT", "GEN:REFUSALS")
TOMBSTONE = re.compile(r"^\s*(Retired|Closed|Moved|Alias)\b")
PART_TOKENS = {"P01", "P1", "P2", "P3A", "P3B", "P3C", "P4", "P5A", "P5B", "P6", "P7", "Part", "PART"}
EXT_TOKEN = re.compile(
    r"^(?:B\d+|X\d+|X-B\d+-\d+|R\d+|P0\d|P|mining|overview|Overview|U\.S\.C\.|USC|C\.F\.R\.|CFR|IRC|ESA|CWA|NEPA|"
    r"Act|Code|Reg\.|ISO|RFC|by_cod|by_agy|IW-\d+|E\d+|[\w.-]+\.(?:py|md|rs|toml|txt|pdf|f|json|jsonl))"
    r"(?:'s|’s)?$")  # no trailing punctuation: in "(E237; §25)" the § ref is the plan's
LINEAGE_TOKEN = re.compile(r"^(?:B\d+|X\d+|X-B\d+-\d+|by_cod|by_agy|IW-\d+|mining|FM|robotics)(?:'s|’s)?$")

SEC_RX = re.compile(r"§(S?\d+(?:\.\d+)*)(?:\s*[–-]\s*§?(S?\d+(?:\.\d+)*))?")
APP_RX = re.compile(r"(?<![A-Za-z])(App\.|Appendix|Appendices)\s+([A-Z])(?:\.(\d+))?(?![A-Za-z0-9])")
HEAD_RX = re.compile(r"^(#{2,4})\s+(?:Appendix\s+)?([A-Z]|\d+)((?:\.\d+)*)\.?(?=[\s·]|$)")
HY = r"(?:GATE|KILL|OPEN|ADR|FMT|INV|BET|UA)"
ID_RXS = {
    "HY": re.compile(r"(?<![A-Za-z0-9_/.-])(" + HY + r"-[A-Z0-9]+(?:-[A-Z0-9]+)*(?:(?<=[0-9])[a-z])?)"
                     r"(?![A-Za-z0-9_]|-[A-Za-z0-9*])"),  # `**INV-X-1**` is a cite; `KILL-SUB-*` is not
    "REF": re.compile(r"(?<![A-Za-z0-9_-])(FFOREST-REF-\d{3})(?!\d)"),
    "KA": re.compile(r"(?<![A-Za-z0-9_-])(KA-\d+[a-z]?)(?![A-Za-z0-9_])"),
    "PX": re.compile(r"(?<![A-Za-z0-9_-])(PX-\d+)(?![0-9])"),
    "D": re.compile(r"(?<![A-Za-z0-9_-])(D-\d+)(?![0-9])"),
    "C": re.compile(r"(?<![A-Za-z0-9_-])(C\d{3})(?![0-9A-Za-z])"),
}
ID_SHAPE = re.compile(r"^[A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+)+$")
BEAD_ROW = re.compile(r"^\| (BD-\d{3}) \|")
CODE_SPAN = re.compile(r"`([^`]+)`")
VERB_RX = re.compile(r"(?<![\w-])fforest\s+([a-z][a-z0-9-]*)(?:\s+([a-z][a-z0-9-]*(?:\|[a-z][a-z0-9-]*)*))?")
BARE_VERB = re.compile(r"^([a-z][a-z0-9-]*)(?:\s+([a-z][a-z0-9-]*(?:\|[a-z][a-z0-9-]*)*))?(?:\s*…)?$")


def die(msg):
    print(msg, file=sys.stderr)
    sys.exit(2)


def arg(argv, name, default=None):
    if name in argv:
        i = argv.index(name)
        if i + 1 >= len(argv):
            die(f"{name} needs a value")
        return argv[i + 1]
    return default


def prev_token(line, start):
    m = re.search(r"(\S*)\s*$", line[:start])
    tok = m.group(1) if m else ""
    return re.sub(r"^.*[(\[`|*/{]", "", tok)


def lineage_token(line, start):
    """The word before an ID, looking through opening backticks, bold and brackets (`mining `INV-007``)."""
    return prev_token(line[:start].rstrip("`*([ "), len(line[:start].rstrip("`*([ ")))


# ---------------------------------------------------------------- provenance

def part_files(parts_dir):
    out = []
    for p in sorted(parts_dir.glob("*.md")):
        if not p.stem.startswith(SKIP_PARTS):
            out.append(p)
    return out


def body_line_numbers(lines):
    """Line numbers (1-based) that assemble_plan.body keeps: after the preface, outside PART-REGISTERS."""
    start = 0
    if lines and not lines[0].startswith("# "):
        start = next((i for i, l in enumerate(lines) if l.startswith("## ")), len(lines))
    keep, inside = [], False
    for i in range(start, len(lines)):
        s = lines[i].strip()
        if s.startswith("```PART-REGISTERS"):
            inside = True
            continue
        if inside:
            if s.startswith("```"):
                inside = False
            continue
        keep.append(i + 1)
    return keep


def build_index(parts_dir):
    idx, idx_strip = defaultdict(list), defaultdict(list)
    for p in part_files(parts_dir):
        text, _ = assemble_plan.canonical_claim_ids(p.read_text(encoding="utf-8"))
        lines = text.split("\n")
        for n in body_line_numbers(lines):
            t = lines[n - 1]
            if t.strip():
                idx[t].append((p.stem, n))
                idx_strip[t.strip()].append((p.stem, n))
    return idx, idx_strip


def bead_owners(beads_dir):
    own = {}
    for f in sorted(beads_dir.glob("beads_*.tsv")):
        for line in f.read_text(encoding="utf-8").split("\n")[1:]:
            if line.strip():
                own[line.split("\t", 1)[0]] = f.name
    return own


def generated_ranges(doc_lines, rows):
    """Line ranges (0-based, [a, b)) of the generated register tables.

    Each table is found by its generated header row (regenerated with assemble_plan.generated) and runs over the
    contiguous `|` lines below it, so a plan assembled slightly before the parts changed still maps.
    """
    gen = assemble_plan.generated(rows, assemble_plan.body("P7_lead"))
    ranges, missing = [], []
    for key in GEN_REGISTER_KEYS:
        header = gen[key].split("\n", 1)[0]
        hits = [i for i, t in enumerate(doc_lines) if t == header]
        if len(hits) != 1:
            missing.append(f"{key} ({len(hits)} header matches)")
            continue
        a = b = hits[0]
        while b < len(doc_lines) and doc_lines[b].startswith("|"):
            b += 1
        ranges.append((key, a, b))
    return ranges, missing


def map_lines(doc_lines, parts_dir, beads_dir, rows):
    idx, idx_strip = build_index(parts_dir)
    beads = bead_owners(beads_dir)
    ranges, missing = generated_ranges(doc_lines, rows)
    gen_of = {}
    for key, a, b in ranges:
        for i in range(a, b):
            gen_of[i] = key
    owner, loc = [None] * len(doc_lines), [None] * len(doc_lines)
    last, prev = defaultdict(int), None
    stats = Counter()
    for i, t in enumerate(doc_lines):
        if i in gen_of:
            owner[i], loc[i] = "generated", gen_of[i]
            stats["generated"] += 1
            continue
        if not t.strip():
            continue
        bm = BEAD_ROW.match(t)
        if bm and bm.group(1) in beads:
            f = beads[bm.group(1)]
            owner[i], loc[i] = "beads:" + f.removeprefix("beads_").removesuffix(".tsv"), f"{f} ({bm.group(1)})"
            stats["beads"] += 1
            continue
        cands = idx.get(t) or idx_strip.get(t.strip())
        if not cands:
            owner[i], loc[i] = "assembly", f"plan:{i + 1}"
            stats["unmapped"] += 1
            continue
        fwd = [c for c in cands if c[1] > last[c[0]]]
        pool = fwd or cands
        same = [c for c in pool if c[0] == prev]
        c = min(same, key=lambda c: c[1]) if same else min(pool, key=lambda c: (c[1] - last[c[0]], c[0]))
        last[c[0]], prev = c[1], c[0]
        owner[i], loc[i] = c[0], f"{c[0]}.md:{c[1]}"
        stats["mapped"] += 1
    return owner, loc, stats, missing


# ---------------------------------------------------------------- headings

def plan_headings(doc_lines):
    keys, sect_of, cur = set(), [None] * len(doc_lines), None
    for i, t in enumerate(doc_lines):
        m = HEAD_RX.match(t)
        if m:
            key = m.group(2) + m.group(3)
            keys.add(key)
            cur = key
        sect_of[i] = cur
    return keys, sect_of


def spine_headings(spine_path):
    secs, items, cur = set(), defaultdict(set), None
    if not spine_path.exists():
        return secs, items
    for t in spine_path.read_text(encoding="utf-8").split("\n"):
        m = re.match(r"^##\s+S(\d+)\.", t)
        if m:
            cur = m.group(1)
            secs.add(cur)
            continue
        m = re.match(r"^(\d+)\.\s", t)
        if m and cur:
            items[cur].add(m.group(1))
    return secs, items


def resolve_plan(ref, keys):
    return ref in keys


def resolve_spine(ref, secs, items):
    s, _, m = ref[1:].partition(".")
    return s in secs and (not m or m in items[s])


# ---------------------------------------------------------------- checks

def check_sections(doc_lines, scan, keys, secs, items):
    found, skipped = [], Counter()
    for i in scan:
        t = doc_lines[i]
        if HEAD_RX.match(t):
            continue
        for m in SEC_RX.finditer(t):
            tok = prev_token(t, m.start())
            ends = [m.group(1)] + ([m.group(2)] if m.group(2) else [])
            if ends[0].startswith("S"):
                for e in ends:
                    e = e if e.startswith("S") else "S" + e
                    if not resolve_spine(e, secs, items):
                        found.append((i, "§" + e))
                continue
            if tok not in PART_TOKENS and EXT_TOKEN.match(tok):
                skipped["external document"] += 1
                continue
            after = t[m.end(1):m.end(1) + 2]
            if re.match(r"\([a-z0-9]", after) or (int(ends[0].split(".")[0]) >= 100 and tok not in PART_TOKENS):
                skipped["statute"] += 1
                continue
            for e in ends:  # a range's second end is read literally: §13–16 is §16, §13.4–13.5 is §13.5
                if not resolve_plan(e, keys):
                    found.append((i, "§" + e))
        for m in APP_RX.finditer(t):
            tok = prev_token(t, m.start())
            if tok not in PART_TOKENS and EXT_TOKEN.match(tok):
                skipped["external appendix"] += 1
                continue
            key = m.group(2) + (f".{m.group(3)}" if m.group(3) else "")
            if key not in keys:
                found.append((i, f"App. {key}"))
    return found, skipped


def check_register_refs(rows, keys):
    found = []
    for part, n, rid, text, ref in rows:
        r = ref.strip().lstrip("§").strip()
        if re.fullmatch(r"\d+(?:\.\d+)*", r):
            if r not in keys:
                found.append((part, n, rid, "§" + r))
        else:
            m = re.fullmatch(r"(?:App\.|Appendix)\s*([A-Z])(?:\.(\d+))?", r)
            if m and (m.group(1) + (f".{m.group(2)}" if m.group(2) else "")) not in keys:
                found.append((part, n, rid, r))
    return found


def cited_ids(text):
    """Yield (family, id, start) for every checked ID token in text."""
    for fam, rx in ID_RXS.items():
        for m in rx.finditer(text):
            yield fam, m.group(1), m.start(1)


def load_claims(path):
    ids = set()
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                ids.add(json.loads(line)["claim_id"])
    return ids


def load_disagreements(path):
    if not path.exists():
        return set()
    return set(re.findall(r"^\|\s*(D-\d+)\s*\|", path.read_text(encoding="utf-8"), flags=re.M))


def check_ids(doc_lines, scan, rows, registered, spine_ids, claims, disagreements, strict):
    defined = {"KA": set(), "PX": set()}
    for t in doc_lines:
        for fam in ("KA", "PX"):
            for m in re.finditer(r"\*\*(" + fam + r"-\d+[a-z]?)\b", t):
                defined[fam].add(m.group(1))
    known = registered | spine_ids
    templates = {re.sub(r"-<.*$", "", r) for r in known if "<" in r}
    found, lineage, structural = [], Counter(), {}
    seen_fam, family_refs = Counter(), Counter()

    def is_family(cid):
        p = cid + "-"
        return cid in templates or any(cid.startswith(t + "-") for t in templates) or any(
            k.startswith(p) for k in known)

    def judge(fam, cid, text, start):
        tok = lineage_token(text, start)
        nxt = text[start + len(cid):start + len(cid) + 40]
        if fam in ("HY", "KA", "PX", "D") and re.match(r"^[`*]*\)?\s+(?:analogue\b|pattern,\s+mining:)", nxt):
            lineage[f"{cid.split('-')[0]}-* … analogue"] += 1  # another project's ID, named as an analogue
            return None
        if fam == "HY":
            seg = cid.split("-")[1]
            if cid in known:  # registered first: BET-B1-2 is a row, not lineage
                return None
            if re.fullmatch(r"[BX]\d+", seg) or LINEAGE_TOKEN.match(tok):
                lineage[(tok + " " if LINEAGE_TOKEN.match(tok) else "") + cid.split("-")[0] + "-*"] += 1
                return None
            if cid in known:
                return None
            if is_family(cid):
                family_refs[cid] += 1
                return None
            return "no register row"
        if fam == "REF":
            return None if cid in registered or cid in spine_ids else "no register row"
        if fam == "C":
            return None if cid in claims else "no MOR_CLAIMS.jsonl record"
        if LINEAGE_TOKEN.match(tok):
            lineage[f"{tok} {fam}-*"] += 1
            return None
        seen_fam[fam] += 1
        if strict:
            return "no register row (strict)"
        if fam in ("KA", "PX"):
            return None if cid in defined[fam] else f"no register row and no **{cid}** definition"
        return None if cid in disagreements else "no register row and not in disagreement_register.md"

    scan_set = set(scan)
    for _, text, offs in logical_blocks(doc_lines, include_code=True):
        for fam, cid, s in cited_ids(text):
            j = line_at(offs, s)
            if j not in scan_set:
                continue
            why = judge(fam, cid, text, s)
            if why:
                found.append(("plan", j, cid, why))
    for part, n, rid, text, ref in rows:
        for fam, cid, s in cited_ids(text):
            why = judge(fam, cid, text, s)
            if why:
                found.append(("reg", (part, n), cid, why))
    for fam, label in (("KA", "known answers (KA-n)"), ("PX", "planted exploits (PX-nn)"),
                       ("D", "disagreement entries (D-nn)")):
        if seen_fam[fam] and not any(r[2].startswith(fam + "-") for r in rows):
            structural[fam] = (label, seen_fam[fam])
    hygiene = [(p, n, rid) for p, n, rid, _, _ in rows if not ID_SHAPE.match(rid) and "<" not in rid]
    return found, lineage, structural, hygiene, family_refs


def verb_keys(cmd_text, bare=False, define=False):
    """(verb, sub) keys in a code span; `a|b` alternations expand.

    With define=True, a definition such as `fforest robot-docs guide|schema <id>|exit-codes|refusals` also yields
    the word alternatives that follow a placeholder (exit-codes, refusals).
    """
    out = []
    rx = BARE_VERB if bare else VERB_RX
    ms = [rx.match(cmd_text.strip())] if bare else list(rx.finditer(cmd_text))
    for m in ms:
        if not m:
            continue
        v, s = m.group(1), m.group(2)
        if bare and v == "fforest":
            continue
        subs = s.split("|") if s else [None]
        if define and s and not bare:
            nxt = cmd_text[m.end():].split()
            if nxt and nxt[0].startswith("<") and "|" in nxt[0]:
                subs += [w for w in nxt[0].split("|") if re.fullmatch(r"[a-z][a-z0-9-]*", w)]
        for sub in subs:
            out.append((v, sub))
    return out


def logical_blocks(doc_lines, include_code=False):
    """Join wrapped markdown lines into blocks, so a code span broken across lines reads whole.

    A block is one table row, one heading, or a paragraph or list item with its continuation lines. Fenced code
    is skipped (backticks there are not spans) unless include_code, when each code line is its own block.
    Returns [(first line index, text, [(offset, line index)])].
    """
    cur, fence = None, False

    def flush():
        if cur:
            text, offs, pos = "", [], 0
            for j in cur:
                piece = doc_lines[j].strip() if text else doc_lines[j]
                offs.append((len(text) + (1 if text else 0), j))
                text = (text + " " + piece) if text else piece
            return (cur[0], text, offs)
        return None

    out = []
    for i, t in enumerate(doc_lines):
        if t.lstrip().startswith("```"):
            b = flush()
            if b:
                out.append(b)
            cur, fence = None, not fence
            continue
        if fence:
            if include_code and t.strip():
                out.append((i, t, [(0, i)]))
            continue
        s = t.strip()
        single = t.startswith("|") or t.startswith("#")
        new = not s or single or re.match(r"^\s*(?:[-*+]|\d+\.)\s", t)
        if new or cur is None:
            b = flush()
            if b:
                out.append(b)
            cur = [i] if s else None
            if single:
                b = flush()
                if b:
                    out.append(b)
                cur = None
        else:
            cur.append(i)
    b = flush()
    if b:
        out.append(b)
    return out


def line_at(offs, pos):
    j = offs[0][1]
    for o, li in offs:
        if o <= pos:
            j = li
    return j


def verb_inventory(doc_lines, sect_title, blocks):
    defs, where = set(), {}
    in_table = False
    for i, text, offs in blocks:
        t = doc_lines[i]
        title = sect_title[i] or ""
        verb_sec = bool(re.search(r"\b[Vv]erbs?\b", title)) or title.startswith("29.11 ")
        if t.startswith("|"):
            cells = [c.strip() for c in re.split(r"(?<!\\)\|", t.strip().strip("|"))]
            if cells and cells[0] == "Verb":
                in_table = True
                continue
            if in_table and not re.fullmatch(r"[-: ]+", cells[0] or "-"):
                verb = None
                for span in CODE_SPAN.findall(cells[0]):
                    keys = verb_keys(span.replace("\\|", "|"), define=True)
                    if keys:
                        verb = keys[0][0]
                    elif verb:  # `fforest plan draft` / `check` / `diff`: a bare sibling inherits the verb
                        keys = [(verb, w) for w in span.split()[0].split("|")
                                if re.fullmatch(r"[a-z][a-z0-9-]*", w)]
                    for k in keys:
                        defs.add(k)
                        where.setdefault(k, i)
            continue
        in_table = False
        if re.match(r"^\s*- \*\*`fforest ", t):  # a bold command bullet defines it (§29.5, §29.8)
            for k in verb_keys(CODE_SPAN.search(text).group(1), define=True):
                defs.add(k)
                where.setdefault(k, i)
            continue
        if not verb_sec:
            continue
        if not re.match(r"^\s*(?:- )?\*\*Verbs\.\*\*|^- \[M\d|^- \*\*M\d|^`fforest ", t):
            continue
        for m in CODE_SPAN.finditer(text):
            keys = verb_keys(m.group(1), define=True)
            if not keys and title.startswith("29.11 "):
                keys = verb_keys(m.group(1), bare=True)
            for k in keys:
                defs.add(k)
                where.setdefault(k, line_at(offs, m.start()))
    return defs, where


def check_verbs(blocks, scan_set, rows, defs):
    verbs = {v for v, _ in defs}
    found = []

    def judge(k):
        v, s = k
        if (v, s) in defs:
            return False
        if s is None and v in verbs:
            return False
        return True

    for i, text, offs in blocks:
        for m in CODE_SPAN.finditer(text):
            j = line_at(offs, m.start())
            if j not in scan_set:
                continue
            for k in verb_keys(m.group(1).replace("\\|", "|")):
                if judge(k):
                    found.append(("plan", j, k))
    for part, n, rid, text, ref in rows:
        for span in CODE_SPAN.findall(text):
            for k in verb_keys(span):
                if judge(k):
                    found.append(("reg", (part, n), k))
    return found


ANY_ID = re.compile(r"(?<![A-Za-z0-9_/.-])([A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+(?:(?<=[0-9])[a-z])?)"
                    r"(?![A-Za-z0-9_]|-[A-Za-z0-9*])")
RANGE_ID = re.compile(r"(?<![A-Za-z0-9_/.-])([A-Z][A-Z0-9]*(?:-[A-Z0-9]+)*-)(\d+)\s*(?:…|\.\.\.)\s*(?:\1)?(\d+)\b")
SHORT_REF = re.compile(r"(?<![\d$.,§-])(\d{3})(?= [A-Z][a-z]+[A-Z])")


def citations(text, table_row=False):
    """Every ID a line cites: plain tokens, expanded `X-1…5` / `X-01…X-20` ranges (≤ 20 wide), and refusal codes
    written short (`103 NonAdditiveAggregate`, or `301/302/303` in a table's first cell)."""
    out = [m.group(1) for m in ANY_ID.finditer(text)]
    for m in RANGE_ID.finditer(text):
        a, b = int(m.group(2)), int(m.group(3))
        if 0 < b - a <= 20:
            # The start ID is already a plain token; the end may be written short (`X-6…8`), so include b.
            out += [m.group(1) + str(k).zfill(len(m.group(2))) for k in range(a + 1, b + 1)]
    out += ["FFOREST-REF-" + c for c in SHORT_REF.findall(text)]
    if table_row:
        first = text.strip().strip("|").split("|", 1)[0]
        out += ["FFOREST-REF-" + c for c in re.findall(r"(?<![\d.])(\d{3})(?![\d.])", first)
                if re.fullmatch(r"[\d/, ]+", first.strip())]
    return out


def check_uncited(doc_lines, scan, rows, sect_of):
    cites = defaultdict(list)
    scan_set = set(scan)
    for i, text, offs in logical_blocks(doc_lines, include_code=True):
        lines_in = [li for _, li in offs if li in scan_set]
        if not lines_in:
            continue
        table = doc_lines[i].startswith("|")
        # Definition sites: the bold ID that opens a bullet or line, or the first cell of a table row.
        m = re.match(r"^\s*(?:[-*] )?\*\*([A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+)+)\*\*", text)
        defs = {m.group(1)} if m else set()
        if table:
            defs |= set(citations(text.strip().strip("|").split("|", 1)[0] + " |", True))
        for cid in citations(text, table):
            cites[cid].append(("plan", lines_in[0], cid in defs))
    for part, n, rid, text, ref in rows:
        for cid in citations(text):
            if cid != rid:
                cites[cid].append(("reg", (part, n), False))

    def in_own(x, own):
        return x[0] == "plan" and bool(sect_of[x[1]]) and (sect_of[x[1]] == own or sect_of[x[1]].startswith(own + "."))

    own_only = Counter()
    uncited, tomb, advisory = [], [], []
    for part, n, rid, text, ref in rows:
        if not ID_SHAPE.match(rid):
            continue
        if TOMBSTONE.match(text):
            tomb.append((part, rid))
            continue
        own = ref.strip().lstrip("§")
        c = [x for x in cites.get(rid, []) if not (x[2] and in_own(x, own))]
        if not c:
            uncited.append((part, n, rid, text))
            continue
        if all(in_own(x, own) for x in c):
            own_only[re.match(r"^(FFOREST-REF|[A-Z]+)", rid).group(1) + "-"] += 1
        if re.match(r"^(GATE|KILL|BET)-", rid):
            own = ref.strip().lstrip("§")
            outside = [x for x in c if x[0] == "reg" or not (
                sect_of[x[1]] and (sect_of[x[1]] == own or sect_of[x[1]].startswith(own + ".")))]
            if not outside:
                advisory.append((part, n, rid, own))
    return uncited, tomb, advisory, own_only


# ---------------------------------------------------------------- report

def fmt_locs(locs, k=3):
    s = ", ".join(f"`{x}`" for x in locs[:k])
    return s + (f" (+{len(locs) - k})" if len(locs) > k else "")


def grouped_table(items, top, label):
    """items: list of (owner, key, loc). Returns markdown lines grouped by owner."""
    by_owner = defaultdict(lambda: defaultdict(list))
    for owner, key, loc in items:
        by_owner[owner][key].append(loc)
    out = []
    for owner in sorted(by_owner, key=lambda o: (-sum(len(v) for v in by_owner[o].values()), o)):
        keys = by_owner[owner]
        n = sum(len(v) for v in keys.values())
        out += [f"#### {owner} — {n} in {len(keys)} distinct", "", f"| {label} | Count | First locations |",
                "|---|---|---|"]
        ranked = sorted(keys.items(), key=lambda kv: (-len(kv[1]), kv[0]))
        for key, locs in ranked[:top]:
            out.append(f"| {key} | {len(locs)} | {fmt_locs(locs)} |")
        if len(ranked) > top:
            out.append(f"| … {len(ranked) - top} more | {sum(len(v) for _, v in ranked[top:])} | |")
        out.append("")
    return out, by_owner


def top_overall(items, top, label):
    c = Counter(key for _, key, _ in items)
    own = defaultdict(set)
    for o, key, _ in items:
        own[key].add(o)
    lines = [f"| {label} | Count | Owners |", "|---|---|---|"]
    for key, n in c.most_common(top):
        lines.append(f"| {key} | {n} | {', '.join(sorted(own[key]))} |")
    return lines


def main(argv):
    if "-h" in argv or "--help" in argv:
        print(__doc__)
        return 0
    plan_arg = arg(argv, "--plan")
    if not plan_arg:
        die("usage: check_xrefs.py --plan <assembled plan.md> [--out REPORT.md] [--note TEXT] [--top N] "
            "[--strict-registers]   (assemble first: assemble_plan.py --out <scratch>/plan.md)")
    plan = Path(plan_arg)
    if not plan.exists():
        die(f"plan not found: {plan}")
    out_path = Path(arg(argv, "--out")) if arg(argv, "--out") else None
    if out_path and out_path.resolve() == ROOT_PLAN:
        die("refusing to write the repo-root plan")
    parts_dir = Path(arg(argv, "--parts", str(ROOT / "planning" / "plan_parts")))
    beads_dir = Path(arg(argv, "--beads", str(ROOT / "planning" / "beads")))
    spine = Path(arg(argv, "--spine", str(ROOT / "planning" / "PLAN_SPINE.md")))
    claims_path = Path(arg(argv, "--claims", str(ROOT / "MOR_CLAIMS.jsonl")))
    dis_path = Path(arg(argv, "--disagreements",
                        str(ROOT / "planning" / "brenner" / "distillations" / "disagreement_register.md")))
    top = int(arg(argv, "--top", "12"))
    note = arg(argv, "--note")
    strict = "--strict-registers" in argv

    doc_lines = plan.read_text(encoding="utf-8").split("\n")
    rows, reg_problems = gen_registers.collect(parts_dir)
    registered = set()
    for _, _, rid, _, _ in rows:
        registered.add(re.sub(r"^\s*Retired:\s*", "", rid))
    spine_ids = set()
    if spine.exists():
        st = spine.read_text(encoding="utf-8")
        spine_ids = {cid for _, cid, _ in cited_ids(st)}
    owner, loc, stats, missing_gen = map_lines(doc_lines, parts_dir, beads_dir, rows)
    keys, sect_of = plan_headings(doc_lines)
    sect_title, cur = [None] * len(doc_lines), None
    for i, t in enumerate(doc_lines):
        m = HEAD_RX.match(t)
        if m:
            cur = (m.group(2) + m.group(3)) + " " + re.sub(r"^#+\s+", "", t).split(" ", 1)[-1]
        sect_title[i] = cur
    secs, items = spine_headings(spine)
    scan = [i for i in range(len(doc_lines)) if owner[i] != "generated"]

    def rowloc(pn):
        return f"{pn[0]}.md:{pn[1]}"

    # 1
    sec_found, sec_skipped = check_sections(doc_lines, scan, keys, secs, items)
    reg_ref_found = check_register_refs(rows, keys)
    c1 = [(owner[i], ref, loc[i]) for i, ref in sec_found]
    c1 += [(p, f"{ref} (register row {rid})", f"{p}.md:{n}") for p, n, rid, ref in reg_ref_found]
    # 2
    claims = load_claims(claims_path)
    disagreements = load_disagreements(dis_path)
    id_found, lineage, structural, hygiene, family_refs = check_ids(doc_lines, scan, rows, registered, spine_ids,
                                                                    claims, disagreements, strict)
    c2 = []
    for kind, where, cid, why in id_found:
        if kind == "plan":
            c2.append((owner[where], f"{cid} — {why}", loc[where]))
        else:
            c2.append((where[0], f"{cid} — {why} (in a register row)", rowloc(where)))
    c2 += [(p, f"`{rid}` — register ID cell is not an ID", f"{p}.md:{n}") for p, n, rid in hygiene]
    # 3
    blocks = logical_blocks(doc_lines)
    defs, _ = verb_inventory(doc_lines, sect_title, blocks)
    verb_found = check_verbs(blocks, set(scan), rows, defs)
    c3 = []
    for kind, where, (v, s) in verb_found:
        key = f"`fforest {v}{' ' + s if s else ''}`"
        if kind == "plan":
            c3.append((owner[where], key, loc[where]))
        else:
            c3.append((where[0], key + " (in a register row)", rowloc(where)))
    # 4
    uncited, tomb, advisory, own_only = check_uncited(doc_lines, scan, rows, sect_of)
    c4 = [(p, rid, f"{p}.md:{n}") for p, n, rid, _ in uncited]
    c4b = [(p, f"{rid} (§{own})", f"{p}.md:{n}") for p, n, rid, own in advisory]

    n_struct = len(structural)
    totals = {"1": len(c1), "2": len(c2), "3": len(c3), "4": len(c4)}
    problems = sum(totals.values())

    owners = sorted({o for o, _, _ in c1 + c2 + c3 + c4}, key=lambda o: (o.startswith(("beads", "assembly")), o))
    L = ["# Cross-reference report", ""]
    L.append(f"Generated by `planning/tools/check_xrefs.py` from `{plan.name}` ({len(doc_lines):,} lines), assembled "
             f"by `planning/tools/assemble_plan.py` from `{parts_dir.relative_to(ROOT) if parts_dir.is_relative_to(ROOT) else parts_dir}`.")
    L.append("")
    if note:
        L += [f"> {note}", ""]
    L += ["## Summary", "", "| Check | Problems | Also counted, not problems |", "|---|---|---|",
          f"| 1. § and appendix references that do not resolve | {totals['1']} | skipped: "
          + ", ".join(f"{k} {v}" for k, v in sorted(sec_skipped.items())) + " |",
          f"| 2. Cited IDs without a register row (C###: without a MOR record) | {totals['2']} | "
          f"investigation-lineage cites {sum(lineage.values())}; family-prefix cites {sum(family_refs.values())}; "
          f"structural families {n_struct} (definition sites suffice; lead ruling R2) |",
          f"| 3. `fforest` verbs not in the verb inventory | {totals['3']} | inventory {len(defs)} (verb, sub) keys |",
          f"| 4. Registered IDs cited nowhere but their register row and own definition site | {totals['4']} | tombstones {len(tomb)}; "
          f"advisory own-section-only GATE/KILL/BET {len(c4b)} |",
          f"| **Total** | **{problems}** | |", "",
          f"Exit status: {'8 (problems found)' if problems else '0 (clean)'}.", ""]
    L += ["Line mapping: "
          f"{stats['mapped']:,} plan lines mapped to part files by text, {stats['beads']:,} bead rows to bead files, "
          f"{stats['generated']:,} lines in generated register tables (excluded from checks 1–4 as citation sites), "
          f"{stats['unmapped']:,} unmapped (`assembly`: part headings, bead headers, generated bead text)."
          + (f" Generated tables not found (plan stale?): {', '.join(missing_gen)}." if missing_gen else ""), ""]
    if reg_problems:
        L += ["Register problems reported by gen_registers.collect: " + "; ".join(reg_problems), ""]
    L += ["## Problems by owning part", "", "| Part | 1. § refs | 2. IDs | 3. Verbs | 4. Uncited | Total |",
          "|---|---|---|---|---|---|"]
    cnt = {k: Counter(o for o, _, _ in v) for k, v in (("1", c1), ("2", c2), ("3", c3), ("4", c4))}
    for o in owners:
        row = [cnt[k][o] for k in "1234"]
        L.append(f"| {o} | " + " | ".join(str(x) for x in row) + f" | {sum(row)} |")
    L.append("")
    if structural:
        L += ["### Structural: families with no register rows", "",
              "| Family | Cites | Resolution used |", "|---|---|---|"]
        for fam, (label, n) in structural.items():
            how = ("bold `**ID**` definitions in the plan" if fam in ("KA", "PX")
                   else "`| D-n |` rows of planning/brenner/distillations/disagreement_register.md")
            L.append(f"| {label} | {n} | {how}{' (strict mode: every cite counted)' if strict else ''} |")
        L += ["", "Lead ruling (R2): definition sites suffice for these families, so they are not counted as problems; "
              "each cite must still resolve to its definition.", ""]

    for num, title, items_, label in (
            ("1", "Unresolved § and appendix references", c1, "Reference"),
            ("2", "Cited IDs without a register row or claim record", c2, "ID — reason"),
            ("3", "`fforest` verbs not in the verb inventory", c3, "Command (verb, sub)"),
            ("4", "Registered IDs cited nowhere but their register row and own definition site", c4, "ID")):
        L += [f"## {num}. {title} ({len(items_)})", ""]
        if not items_:
            L += ["None.", ""]
            continue
        if num == "4":
            fam_items = [(o, re.match(r"^(FFOREST-REF|[A-Z]+)", key).group(1) + "-", lc) for o, key, lc in items_]
            L += ["### Top offenders (by ID family, all parts)", ""] + top_overall(fam_items, top, "Family") + [""]
        else:
            L += ["### Top offenders (all parts)", ""] + top_overall(items_, top, label) + [""]
        L += ["### By owning part", ""]
        g, _ = grouped_table(items_, top if num != "4" else 10 ** 6, label)
        L += g
    if family_refs:
        L += ["## Family-prefix cites (resolved as families, not problems)", "",
              "A cite such as `GATE-AUTH` or `GATE-PROMOTE` that names the prefix of registered IDs "
              "(`GATE-AUTH-01`, the template `GATE-PROMOTE-<class>`).", "", "| Prefix | Cites |", "|---|---|"]
        L += [f"| {k} | {v} |" for k, v in family_refs.most_common(top)] + [""]
    if lineage:
        L += ["## Investigation-lineage cites (counted, not checked)", "",
              "IDs from a design pass (a B/X second segment, or cited after a pass name such as `B7`, `X4` or "
              "`mining`).", "", "| Pattern | Cites |", "|---|---|"]
        L += [f"| {k} | {v} |" for k, v in lineage.most_common(top)] + [""]
    if c4b:
        L += [f"## Advisory: GATE/KILL/BET IDs cited only inside their own section ({len(c4b)})", "",
              "These have no citation from a milestone, bead, other section or other register row. They are not "
              "counted as problems.", ""]
        g, _ = grouped_table(c4b, top, "ID (own section)")
        L += g
    if own_only:
        L += ["Registered IDs whose only citations are in their own section (all families, counted, not problems): "
              + ", ".join(f"{k} {v}" for k, v in own_only.most_common()) + ".", ""]
    if tomb:
        L += [f"Tombstone rows not checked for citations: {len(tomb)} "
              f"({', '.join(sorted(r for _, r in tomb)[:20])}{' …' if len(tomb) > 20 else ''}).", ""]
    report = "\n".join(L).rstrip() + "\n"
    if out_path:
        out_path.write_text(report, encoding="utf-8")
    print(f"xref problems={problems} (refs={totals['1']} ids={totals['2']} verbs={totals['3']} "
          f"uncited={totals['4']}) -> {out_path or '(stdout only)'}")
    if not out_path:
        print(report)
    return 8 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
