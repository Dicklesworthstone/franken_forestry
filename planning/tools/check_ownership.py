#!/usr/bin/env python3
"""Ownership checks the other planning checkers cannot see (VALIDATION_PROBE_R5 §1.4 and §9.1: "whole-plan
deterministic enforcement" of unowned crates, verbs, registries and cross-layer field types).

Usage:
  python3 -I planning/tools/check_ownership.py --plan <assembled plan.md> [--beads planning/beads] [--out <report.md>]
      [--only crate,verb,registry,layer] [--spine planning/PLAN_SPINE.md] [--allow <allow.tsv>]
  python3 -I planning/tools/check_ownership.py --selftest

--beads is the beads directory (beads.tsv, README.md) or a beads.tsv file. A bead's milestone is the earliest
milestone closer (§40.1 "BD-nnn closes M0, …"; else README.md: BD-330 M0, BD-349 M1, BD-348 M2, BD-499 M3,
BD-529 M4) whose ancestry contains it, as gen_beads.py computes it. Every row names the rule that fired.

1. crate. Subjects: every fforest-* crate in the §31.4 atlas, the §31.5 layer table and spine §S9, and every bin
   target (spine §S1 daemon binaries, atlas "bin" rows and notes, §31.5 `crate::fforest-bin`, and a bead title or
   plan line that calls a fforest-* name a binary, bin target or research crate).
   - crate.unlock: no bead creates or unlocks it. Evidence is a sentence of a bead's title or done_when that names
     it with unlock/skeleton/allowlist/crate/bin/binary/daemon/sidecar/workspace/Cargo.toml/move wording and is not a
     negative test (reject/refuse/planted/never/other than). A sentence naming "M0–M1 (main) crates" with
     skeleton/workspace/Cargo.toml wording covers every atlas main-closure crate (crate.unlock group rule).
   - crate.unlock-late: the earliest unlock bead's milestone is later than the earliest milestone of a bead whose
     done_when uses the crate (names it outside a negative-test sentence).
   - crate.layer: no §31.5 table row names it (a crate that §31.5's text says has its own workspace is exempt and
     listed under the report's notes).
   - crate.contract: no CONTRACT.md owner: a bead naming `<crate>/CONTRACT.md`, an unlock bead of the crate that
     mentions CONTRACT or §31.6, or (atlas main/ingest crates only) a bead that instantiates CONTRACT.md at all
     allowed crate roots. A bin target of another crate is exempt (its host crate's CONTRACT.md covers it).
2. verb. Subjects: the (verb, sub) inventory that planning/tools/check_xrefs.py parses. A bead registers a key
   when it has registration wording (verbs.toml, FMT-VERBS-1, "verb rows", "verbs registered/generated",
   "register(s) … verb", "Register") and names the key in that sentence or in its title (`fforest v s`, comma
   continuations, `fforest v *` with an optional (a, b) list, or a backticked bare `v s`), or its title says
   "§X.Y … verbs" (every key defined in §X.Y; here a done_when "registry"/"registered" also suffices), or
   App. H.1's verbs.toml row assigns it ("BD-nnn sub").
   - verb.unregistered-family: no key of the family is registered (subject "v *").
   - verb.unregistered: the family is partly registered and this key is not.
   - verb.late: the earliest registering bead's milestone is later than the first bead that names the key.
   - verb.order (R8): a bead names a registered key but none of the key's registering beads is its ancestor.
   - verb.early: a registering bead's milestone is earlier than the M-tag on the key's definition (a table cell,
     a "- [M2]" bullet, or "(M2" right after the command span); for an untagged key, earlier than its kernel beads
     (beads whose title cites the verb's own top-level § and contains the sub as a word that at most
     KERNEL_MAX_TITLES bead titles contain).
3. registry. Subjects: every App. H.1 registry path and every App. H.2 FMT id (merged when H.1 names the id).
   - registry.schema: no schema. Accepted: a named-field struct or an enum in fenced rust whose lines name it (an
     FMT id anywhere; a path only in the first line's comment, calling it a row or starting with it); a full-line
     rust comment that names it in a sentence also naming a type defined in that block or a `[[table]]`; a single
     comment line naming it directly above a struct/enum; any fenced toml/json block naming it; a "…:" caption line
     directly above a fence that names it; a table with a "Field(s)" header whose row names it; or every CamelCase
     type that H.2's "What it persists" cell names is a fenced struct/enum. Prose alone fails, including an inline
     "uses `[[x]]`: strings a, b" field list (the reason then cites it).
   - registry.owner: no bead title names its path, file name or FMT id.
4. layer. Every struct/enum in fenced rust gets a layer: a `// S0`-style tag that opens its own line's comment;
   else its fence's latest "home" comment (a full-line comment that starts with a layer tag, or with optionally
   DESIGN/a short label/S0 then a fforest-* path, no CamelCase type before it; `→`/`->`/`crate` split targets and
   `+ fforest-x` add readings); else the set of §31.5 layers of every crate its `### N.M` section names (each a
   reading). Type definitions also come from `struct|enum|type|trait X` in prose (S0 when the line says S0, "in
   core" or fforest-core; else the line's crates; else the section) and from "DTO"/"Types" table cells (the
   header's crate, else S0 if the caption says S0, else the section). The report's notes give coverage.
   layer.field fires when a field type's every definition has a known layer and none is allowed by
   §31.5's "May depend on" for the struct's layer (same layer always allowed), under every reading of a split.

The allow file (default planning/tools/check_ownership_allow.tsv) has columns kind, subject, reason, with a
header row; subject is the report's subject cell exactly (e.g. `fforest-hazard#unlock`, `market *`,
`registries/dialects.toml#schema`, `RightsBundle.rights: FootprintRef`). Every row must carry a reason.

Exit codes: 0 no candidates; 4 candidates found (report written); 2 usage or bad allow file; 5 I/O.
--selftest exits 0 when every planted defect is caught and no clean control fires, else 1.
"""
import collections
import csv
import importlib.util
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True   # importing the sibling checkers must not write __pycache__ under planning/
TOOLS = Path(__file__).resolve().parent
ROOT = TOOLS.parents[1]
BEADS_DIR = ROOT / "planning" / "beads"
KINDS = ("crate", "verb", "registry", "layer")
KERNEL_MAX_TITLES = 3   # verb.early kernel heuristic: the sub word must be this distinctive across bead titles
MS = ["M0", "M1", "M2", "M3", "M4"]
CLOSERS_DEFAULT = {"M0": "BD-330", "M1": "BD-349", "M2": "BD-348", "M3": "BD-499", "M4": "BD-529"}
EXIT_BEADS_RX = r"(BD-\d{3}) closes M0, (BD-\d{3}) M1, (BD-\d{3}) M2, (BD-\d{3}) M3\s+and\s+(BD-\d{3})\s+M4"


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


ce = _load("check_edges", BEADS_DIR / "check_edges.py")      # §31.5 layer map, CRATE regex, one_layer
cx = _load("check_xrefs", TOOLS / "check_xrefs.py")          # verb inventory
ct = _load("check_types", TOOLS / "check_types.py")          # rust code-line stripping, STD names

CRATE_NAME = re.compile(r"(?<![\w-])(fforest-[a-z0-9]+(?:-[a-z0-9]+)*)(?![\w-])")
SENT_SPLIT = re.compile(r"(?<=[.;])\s+|\s*\|\|\s*")
UNLOCK_RX = re.compile(r"\b(?:unlock\w*|skeleton|allowlist\w*|scaffold\w*|instantiat\w*|creat(?:e|ed|es|ing)|crate|"
                       r"bin|binary|bin target|daemon|sidecar|workspace|moves?|moved)\b|Cargo\.toml", re.I)
# A schedule statement ("fforest-authd ... arrive at M2", "fforestd reserved") names a crate without using it (R7).
SCHEDULE_RX = re.compile(r"\barriv\w* (?:at|in) M[0-4]\b|\breserved\b", re.I)
NEG_RX = re.compile(r"\b(?:reject(?:s|ed)?|refuses?|refused|planted|other than|forbid\w*|never)\b", re.I)
GROUP_UNLOCK_RX = re.compile(r"M0[–-]M1 (?:main )?crates", re.I)
GROUP_WORDS_RX = re.compile(r"skeleton|workspace|Cargo\.toml", re.I)
GROUP_CONTRACT_RX = re.compile(r"CONTRACT\.md at (?:all|each|every) (?:allowed|unlocked) crate roots?", re.I)
BIN_NEAR_RX = re.compile(r"`?(fforest-[a-z0-9]+(?:-[a-z0-9]+)*)`?(?:\s*\(|\s+)(?:research\s+)?(?:bin target|binary|"
                         r"bin\b|research crate|daemon)", re.I)
REG_RX = re.compile(r"verbs\.toml|FMT-VERBS-1|\bverb rows?\b|\bverbs? (?:are |is )?(?:registered|generated)\b|"
                    r"\bregister(?:s|ed)?\b[^.;]{0,60}\bverbs?\b|\bRegister\b")
FMT_RX = re.compile(r"\bFMT-[A-Z0-9]+(?:-[A-Z0-9]+)*-\d+\b")
CAMEL = re.compile(r"(?<![-\w.:/])([A-Z][a-z0-9]+(?:[A-Z][A-Za-z0-9]*)+)(?![-\w])")
CAPWORD = re.compile(r"(?<![-\w.:/])([A-Z][A-Za-z0-9]+)(?![-\w])")
ITEM_RX = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(struct|enum|type|trait|union)\s+([A-Z][A-Za-z0-9]*)")
LAYER_TOK = re.compile(r"\b(S0|S1|K[0-4]|E|U|V|T)\b")
HOME_RX = re.compile(r"^\s*(?:DESIGN\s*[—:-]?\s*)?(?:[A-Za-z][\w ]{0,24}:\s*)?(?:persisted\s+)?(?:S0|S1|K\d)?\s*"
                     r"(?:[A-Z]{2,5}\s+DTOs?\s*\()?(?:types\s+in\s+)?\(?(fforest-[a-z0-9-]*[a-z0-9](?:::[\w{}, ]+)?)")


# ----------------------------------------------------------------------------------------------- plan structure
def sections(lines):
    """Per line (0-based): (subsection id 'N.M' or 'App X.n' or None, top id 'N' or 'App X')."""
    sub, top, out = None, None, []
    for t in lines:
        m = re.match(r"^## (?:(\d+)\.(?:\s|$)|(\d+\.\d+)\s|Appendix ([A-Z]))", t)
        if m:
            top = m.group(1) or (m.group(2).split(".")[0] if m.group(2) else None) or f"App {m.group(3)}"
            sub = m.group(2) if m.group(2) else None
        m = re.match(r"^### (\d+\.\d+|[A-Z]\.\d+)\b", t)
        if m:
            sub = m.group(1)
            if sub[0].isdigit():
                top = sub.split(".")[0]
        out.append((sub, top))
    return out


def fences(lines):
    """[(lang, open index, close index)] for fenced blocks."""
    out, open_i, lang = [], None, ""
    for i, t in enumerate(lines):
        s = t.lstrip()
        if s.startswith("```"):
            if open_i is None:
                open_i, lang = i, s[3:].strip().lower()
            else:
                out.append((lang, open_i, i))
                open_i = None
    return out


def table_at(lines, i):
    """Header cells of the markdown table containing line i (or None)."""
    if not lines[i].startswith("|"):
        return None
    j = i
    while j > 0 and lines[j - 1].startswith("|"):
        j -= 1
    return [c.strip() for c in lines[j].strip().strip("|").split("|")]


def section_block(text, head):
    i = text.find(head)
    if i < 0:
        return ""
    j = text.find("\n### ", i + 1)
    k = text.find("\n## ", i + 1)
    ends = [x for x in (j, k) if x > 0]
    return text[i:min(ends)] if ends else text[i:]


def table_rows(block):
    rows = []
    for line in block.split("\n"):
        if line.startswith("|") and not re.match(r"^\|[-: |]+\|$", line):
            rows.append([c.strip() for c in line.strip().strip("|").split("|")])
    return rows[1:] if rows else []


def expand_tok(tok):
    tok = tok.strip()
    return "fforest" + tok if tok.startswith("-") else tok


def allowed_layers(text):
    """§31.5 "May depend on" column → {layer: allowed set} (same layer always allowed)."""
    rows = table_rows(section_block(text, "### 31.5 "))
    allow = collections.defaultdict(set)
    k_all = {"K0", "K1", "K2", "K3", "K4"}
    every = {"S0", "K0", "K1", "K2", "K3", "K4", "S1", "E", "V", "U", "T"}
    for c in rows:
        if len(c) < 3 or not c[0]:
            continue
        lay = c[0].split()[0]
        dep = re.sub(r"\([^)]*\)", "", c[2])
        s = {lay}
        for clause in dep.split(";"):
            if re.search(r"\b(?:never|no)\b", clause):
                continue
            if "everything" in clause:
                s |= every
            for a, b in re.findall(r"\bK(\d)\s*[–-]\s*K(\d)\b", clause):
                lo, hi = sorted((int(a), int(b)))
                s |= {f"K{x}" for x in range(lo, hi + 1)}
            clause = re.sub(r"\bK\d\s*[–-]\s*K\d\b", " ", clause)
            s |= set(re.findall(r"\b(S0|S1|K[0-4]|E|U|V|T)\b", clause))
            if re.search(r"\bK\b(?![0-9])", clause):
                s |= k_all
        allow[lay] |= s
    return allow


def layer_info(text):
    """crate (and crate::module) → layers; bin targets named as `crate::fforest-bin` in §31.5."""
    lm = ce.layer_map(text)
    bins = {}
    for c in table_rows(section_block(text, "### 31.5 ")):
        if len(c) < 2:
            continue
        lay = c[0].split()[0]
        for tok in re.findall(r"`([^`]+)`", c[1]):
            m = re.match(r"(fforest-[a-z0-9-]*[a-z0-9])::(fforest-[a-z0-9-]*[a-z0-9])$", expand_tok(tok))
            if m:
                lm[m.group(2)].add(lay)
                bins[m.group(2)] = m.group(1)
        for m in re.finditer(r"`(-[a-z0-9-]+|fforest-[a-z0-9-]+)`\s*\(([^)]*)\)", c[1]):
            if re.search(r"\bbin\b", m.group(2)):
                bins.setdefault(expand_tok(m.group(1)), None)
    return lm, bins


def layers_of(fragment, lm):
    """Layer set of one crate path (crate or crate::module or crate::{a,b})."""
    out = set()
    for crate, mod in ce.CRATE.findall(fragment):
        mods = [x.strip() for x in mod.strip("{}").split(",") if x.strip()]
        if mods and all(f"{crate}::{x}" in lm for x in mods):
            for x in mods:
                out |= lm[f"{crate}::{x}"]
        elif crate in lm:
            out |= lm[crate]
    return out


# ----------------------------------------------------------------------------------------------- beads
def load_beads(path):
    p = Path(path)
    tsv = p / "beads.tsv" if p.is_dir() else p
    rows = list(csv.DictReader(open(tsv, newline="", encoding="utf-8"), delimiter="\t"))
    readme = (tsv.parent / "README.md")
    return rows, readme.read_text(encoding="utf-8") if readme.exists() else ""


def milestones(rows, text, readme):
    m = re.search(EXIT_BEADS_RX, text)
    if m:
        closer, src = dict(zip(MS, m.groups())), "§40.1"
    else:
        closer, src = dict(CLOSERS_DEFAULT), "README.md defaults"
    deps = {r["id"]: [d.strip() for d in (r["depends"] or "").split(",") if d.strip().startswith("BD-")]
            for r in rows}
    under = {}
    for ms, b in closer.items():
        seen, stack = {b}, [b]
        while stack:
            for d in deps.get(stack.pop(), ()):
                if d not in seen:
                    seen.add(d)
                    stack.append(d)
        under[ms] = seen
    out = {}
    for r in rows:
        out[r["id"]] = next((ms for ms in MS if r["id"] in under.get(ms, ())), None)
    return out, closer, src


def ms_rank(ms):
    return MS.index(ms) if ms in MS else None


def sentences(s):
    """Split at '.'/';' + whitespace and at '||', but never inside parentheses or brackets: a parenthetical such as
    "(M0 xtask; M2 fforest-authd ...)" stays in the sentence whose verb (for example "rejects") governs it (R7)."""
    out, depth, start, s = [], 0, 0, s or ""
    i = 0
    while i < len(s):
        c = s[i]
        if c in "([":
            depth += 1
        elif c in ")]":
            depth = max(depth - 1, 0)
        elif depth == 0 and c in ".;" and i + 1 < len(s) and s[i + 1].isspace():
            out.append(s[start:i + 1]); start = i + 1
        elif depth == 0 and s.startswith("||", i):
            out.append(s[start:i]); start = i + 2; i += 1
        i += 1
    out.append(s[start:])
    return [x.strip() for x in out if x.strip()]


def names_crate(sent, crate):
    return re.search(r"(?<![\w-])" + re.escape(crate) + r"(?![\w-])", sent) is not None


# ----------------------------------------------------------------------------------------------- 1. crate
def crate_subjects(text, spine, rows):
    """name → dict(src set, atlas closure, bin host or None, is_bin)."""
    subj = collections.defaultdict(lambda: {"src": set(), "closure": None, "host": None, "bin": False})
    for c in table_rows(section_block(text, "### 31.4 ")):
        if len(c) < 2:
            continue
        closure = c[0]
        for m in re.finditer(r"`(-[a-z0-9-]+|fforest-[a-z0-9-]+)`(\s*\([^)]*\))?", c[1]):
            n = expand_tok(m.group(1))
            subj[n]["src"].add("§31.4")
            subj[n]["closure"] = subj[n]["closure"] or closure
            if "bin" in closure.split() or re.search(r"\bbin\b", m.group(2) or ""):
                subj[n]["bin"] = True
        if "bin" in closure.split():
            hm = re.search(r"bin (?:target )?of `(fforest-[a-z0-9-]+)`", c[2] if len(c) > 2 else "")
            for n in re.findall(r"`(fforest-[a-z0-9-]+)`", c[1]):
                subj[n]["host"] = hm.group(1) if hm else None
    lm, bins31 = layer_info(text)
    for k in lm:
        n = k.split("::")[0]
        if CRATE_NAME.fullmatch(n):
            subj[n]["src"].add("§31.5")
    for n, host in bins31.items():
        subj[n]["src"].add("§31.5")
        subj[n]["bin"] = True
        subj[n]["host"] = subj[n]["host"] or host
    s9 = re.search(r"^## S9\..*?(?=^## S10\.|\Z)", spine, flags=re.M | re.S)
    for line in (s9.group(0) if s9 else "").split("\n"):
        if line.startswith("|"):
            c = [x.strip() for x in line.strip().strip("|").split("|")]
            if len(c) > 1:
                for n in CRATE_NAME.findall(c[1].replace("`-", "`fforest-")):
                    subj[n]["src"].add("spine §S9")
                    if "bin" in c[0]:
                        subj[n]["bin"] = True
                        hm = re.search(r"bin target of `(fforest-[a-z0-9-]+)`", c[2] if len(c) > 2 else "")
                        subj[n]["host"] = subj[n]["host"] or (hm.group(1) if hm else None)
    s1 = re.search(r"daemon binaries(.*?)(?:Refusal codes|\n\n)", spine, flags=re.S)
    if s1:
        for n in CRATE_NAME.findall(s1.group(1)):
            subj[n]["src"].add("spine §S1")
            subj[n]["bin"] = True
            hm = re.search(re.escape(n) + r"`?\s*\([^)]*bin target of `(fforest-[a-z0-9-]+)`", s1.group(1))
            if hm:
                subj[n]["host"] = subj[n]["host"] or hm.group(1)
    plan_lines = [l for l in text.split("\n") if not l.startswith("| BD-")]
    for where, src in (("\n".join(plan_lines), "plan bin/crate wording"),
                       ("\n".join(r["title"] for r in rows), "bead title bin/crate wording")):
        for m in BIN_NEAR_RX.finditer(where):
            n = m.group(1)
            if n in subj or src.startswith("bead"):
                subj[n]["src"].add(src)
                if re.search(r"bin|binary|daemon", m.group(0), re.I) and "research crate" not in m.group(0):
                    subj[n]["bin"] = subj[n]["bin"] or n not in subj or not subj[n]["closure"]
    return subj, lm


def check_crate(text, spine, rows, bms):
    subj, lm = crate_subjects(text, spine, rows)
    s315 = section_block(text, "### 31.5 ")
    s315_rows = "\n".join(l for l in s315.split("\n") if l.startswith("|"))
    hits, notes = [], []
    main_atlas = {n for n, d in subj.items() if d["closure"] in ("main", "ingest")}
    unlock, contract_owner, uses = collections.defaultdict(list), collections.defaultdict(list), \
        collections.defaultdict(list)
    for r in rows:
        b = r["id"]
        ttl, dw = r["title"] or "", r["done_when"] or ""
        for field, s in (("title", ttl), ("done_when", dw)):
            for sent in sentences(s):
                neg = NEG_RX.search(sent)
                if GROUP_UNLOCK_RX.search(sent) and GROUP_WORDS_RX.search(sent) and not neg:
                    for n in main_atlas:
                        unlock[n].append((b, "group"))
                if GROUP_CONTRACT_RX.search(sent):
                    for n in main_atlas:
                        contract_owner[n].append((b, "group"))
                for n in set(CRATE_NAME.findall(sent)):
                    if n not in subj:
                        continue
                    if f"{n}/CONTRACT.md" in sent:
                        contract_owner[n].append((b, "path"))
                    if not neg and UNLOCK_RX.search(sent):
                        unlock[n].append((b, "sentence"))
                    if field == "done_when" and not neg and not SCHEDULE_RX.search(sent):
                        uses[n].append(b)
    for n in subj:
        for b, _ in unlock[n]:
            r = next(x for x in rows if x["id"] == b)
            if re.search(r"\bCONTRACT(?:\.md)?\b|§31\.6", (r["title"] or "") + " " + (r["done_when"] or "")):
                contract_owner[n].append((b, "unlock-bead"))

    def first(bs):
        ranked = sorted({b for b in bs if bms.get(b)}, key=lambda b: (ms_rank(bms[b]), b))
        return ranked
    for n in sorted(subj):
        d = subj[n]
        src = ", ".join(sorted(d["src"]))
        ub = first(b for b, _ in unlock[n])
        ux = first(uses[n])
        line = plan_line(text, n)
        if not unlock[n]:
            hits.append(("crate", f"{n}#unlock", line, ", ".join(ux[:4]) or "—", "crate.unlock",
                         f"named in {src}; no bead title/done_when sentence creates or unlocks it"
                         + (f"; first use {ux[0]} ({bms[ux[0]]})" if ux else "")))
        elif ub and ux and ms_rank(bms[ub[0]]) > ms_rank(bms[ux[0]]):
            hits.append(("crate", f"{n}#unlock-late", line, f"{ub[0]}, {ux[0]}", "crate.unlock-late",
                         f"earliest unlock {ub[0]} ({bms[ub[0]]}) is after first use {ux[0]} ({bms[ux[0]]})"))
        if n not in lm and not names_crate(s315_rows, n):
            sent = next((s for s in re.split(r"(?<=\.)\s+", s315) if names_crate(s, n)), "")
            if re.search(r"own workspace", sent):
                notes.append(f"`{n}`: no §31.5 row; §31.5 says it has its own workspace (crate.layer exempt)")
            else:
                hits.append(("crate", f"{n}#layer", line, ", ".join(ub[:2]) or "—", "crate.layer",
                             f"named in {src}{' (bin target)' if d['bin'] else ''}; no §31.5 layer-table row "
                             f"(registries/layers.toml)"))
        hosted = d["bin"] and d["host"]
        if hosted:
            if not contract_owner[n]:
                notes.append(f"`{n}`: bin target of `{d['host']}`; crate.contract exempt")
        elif not contract_owner[n]:
            hits.append(("crate", f"{n}#contract", line, ", ".join(ub[:2]) or "—", "crate.contract",
                         f"no bead names {n}/CONTRACT.md, no unlock bead mentions CONTRACT/§31.6"
                         + ("" if d["closure"] in ("main", "ingest") else
                            "; not an atlas M0–M1 main/ingest crate, so the all-crate-roots rule does not apply")))
    return hits, notes, subj


def plan_line(text, needle, skip_beads=True):
    for i, t in enumerate(text.split("\n"), 1):
        if skip_beads and t.startswith("| BD-"):
            continue
        if needle in t:
            return f"plan:{i}"
    return "—"


# ----------------------------------------------------------------------------------------------- 2. verb
def verb_inventory(lines):
    st, cur = [None] * len(lines), None
    for i, t in enumerate(lines):
        m = cx.HEAD_RX.match(t)
        if m:
            cur = (m.group(2) + m.group(3)) + " " + re.sub(r"^#+\s+", "", t).split(" ", 1)[-1]
        st[i] = cur
    defs, where = cx.verb_inventory(lines, st, cx.logical_blocks(lines))
    return defs, where


def keys_in(text, defs, fam):
    """(verb, sub) keys a free text names; sub None = family-level mention; star → all subs."""
    out = set()
    for m in re.finditer(r"(?<![\w-])fforest\s+([a-z][a-z0-9-]*)\s+\*(?:\s*(?:rows?|verbs?)?\s*\(([^)]*)\))?", text):
        v = m.group(1)
        if v in fam:
            out |= {(v, s) for s in fam[v]}
    for m in cx.VERB_RX.finditer(text):
        v, s = m.group(1), m.group(2)
        if v not in fam:
            continue
        subs = s.split("|") if s else []
        known = [x for x in subs if x in fam[v]]
        if known:
            out |= {(v, x) for x in known}
            pos, cont = m.end(), re.compile(r"(?:,\s*|\s+and\s+|/)([a-z][a-z0-9-]*)")
            while True:
                w = cont.match(text, pos)
                if not w or w.group(1) not in fam[v]:
                    break
                out.add((v, w.group(1)))
                pos = w.end()
        else:
            out.add((v, None))
    for span in re.findall(r"`([^`\n]{1,80})`", text):
        m = re.match(r"^([a-z][a-z0-9-]*)\s+([a-z][a-z0-9-]*(?:\|[a-z][a-z0-9-]*)*)", span.strip())
        if m and m.group(1) in fam:
            out |= {(m.group(1), x) for x in m.group(2).split("|") if x in fam[m.group(1)]}
    return out


def check_verb(text, rows, bms):
    lines = text.split("\n")
    secs = sections(lines)
    defs, where = verb_inventory(lines)
    fam = collections.defaultdict(set)
    for v, s in defs:
        if s:
            fam[v].add(s)
        else:
            fam.setdefault(v, set())
    key_sec = {k: secs[where[k]][0] for k in defs}
    key_top = {k: secs[where[k]][1] for k in defs}
    key_tag = {}
    for k in defs:
        t = lines[where[k]]
        m = re.search(r"\|\s*(M\d)\s*\|", t) or re.match(r"^\s*- (?:\[|\*\*)(M\d)", t)
        if not m:
            sp = re.search(r"`fforest " + re.escape(k[0]) + (r"\s+[^`]*\b" + re.escape(k[1]) if k[1] else "")
                           + r"\b[^`]*`\**\s*\((M\d)\b", t)
            m = sp
        if m:
            key_tag[k] = m.group(m.lastindex)
    h1 = section_block(text, "### H.1 ")
    h1_assign = []
    for line in h1.split("\n"):
        if "verbs.toml" in line and line.startswith("|"):
            c = [x.strip() for x in line.strip().strip("|").split("|")]
            h1_assign = re.findall(r"(BD-\d{3}) ([a-z][a-z0-9-]*)", c[1] if len(c) > 1 else "")
    reg = collections.defaultdict(dict)   # key -> {bead: rule}

    def section_rule(b, ttl, label):
        """Title "§X.Y … verbs": every key defined in §X.Y."""
        for clause in ttl.split(";"):
            mm = re.search(r"\bverbs?\b", clause)
            if not mm:
                continue
            for sref in re.findall(r"§(\d+\.\d+)", clause[:mm.start()]):
                for k in defs:
                    if key_sec[k] == sref and k[1]:
                        reg[k].setdefault(b, f"{label} §{sref}")
    use = collections.defaultdict(set)    # key or (v, None) -> beads
    for r in rows:
        b, ttl, dw = r["id"], r["title"] or "", r["done_when"] or ""
        full = ttl + " || " + dw
        for sent in sentences(dw) + sentences(ttl):
            if NEG_RX.search(sent):
                continue
            for k in keys_in(sent, defs, fam):
                use[k].add(b)
                if k[1]:
                    use[(k[0], None)].add(b)
        if not REG_RX.search(full):
            if re.search(r"\bregist\w*", dw):
                section_rule(b, ttl, "reg.section+registry")
            continue
        for sent in sentences(full):
            if REG_RX.search(sent) and not NEG_RX.search(sent):
                for k in keys_in(sent, defs, fam):
                    if k[1]:
                        reg[k].setdefault(b, "reg.sentence")
                # A bare verb (no sub-key) registers only by its literal `fforest <verb>` spelling in a registration
                # sentence, since the bare word ("next", "explain") is ordinary prose (R7 lead).
                for k in defs:
                    if not k[1] and re.search(r"`fforest " + re.escape(k[0]) + r"`", sent):
                        reg[k].setdefault(b, "reg.sentence.bare")
        for k in keys_in(ttl, defs, fam):
            if k[1]:
                reg[k].setdefault(b, "reg.title")
        section_rule(b, ttl, "reg.section")
    byid = {r["id"]: r for r in rows}
    for b, word in h1_assign:
        if b not in byid:
            continue
        txt = byid[b]["title"] + " " + byid[b]["done_when"]
        cands = [k for k in defs if k[1] == word and re.search(rf"\b{re.escape(k[0])} {re.escape(word)}\b", txt)]
        if not cands:
            cands = [k for k in defs if k[1] == word]
            cands = cands if len(cands) == 1 else []
        for k in cands:
            reg[k].setdefault(b, "reg.appH1")

    def first(bs):
        return sorted({x for x in bs if bms.get(x)}, key=lambda x: (ms_rank(bms[x]), x))
    deps = {r["id"]: [d for d in re.findall(r"BD-\d{3}", r.get("depends") or "")] for r in rows}
    memo = {}

    def anc(b):
        if b not in memo:
            seen, stack = set(), list(deps.get(b, []))
            while stack:
                x = stack.pop()
                if x not in seen:
                    seen.add(x)
                    stack.extend(deps.get(x, []))
            memo[b] = seen
        return memo[b]
    hits = []
    for v in sorted(fam):
        keys = sorted((k for k in defs if k[0] == v), key=lambda k: k[1] or "")
        subs = [k for k in keys if k[1]] or keys
        registered = [k for k in subs if reg.get(k)]
        fu = first(set().union(*(use.get(k, set()) for k in keys)) | use.get((v, None), set()))
        if not registered:
            k0 = min(subs, key=lambda k: where[k])
            hits.append(("verb", f"{v} *", f"plan:{where[k0] + 1}", ", ".join(fu[:4]) or "—",
                         "verb.unregistered-family",
                         f"0 of {len(subs)} keys ({', '.join(str(k[1] or '(bare)') for k in subs[:8])}"
                         f"{', …' if len(subs) > 8 else ''}) registered in verbs.toml by any bead"
                         + (f"; first use {fu[0]} ({bms[fu[0]]})" if fu else "; no bead names it")))
            continue
        for k in subs:
            name = f"{k[0]} {k[1]}" if k[1] else k[0]
            fuk = first(use.get(k, set()))
            if not reg.get(k):
                hits.append(("verb", name, f"plan:{where[k] + 1}", ", ".join(fuk[:4]) or "—", "verb.unregistered",
                             f"family partly registered ({len(registered)}/{len(subs)}), this key is not"
                             + (f"; first use {fuk[0]} ({bms[fuk[0]]})" if fuk else "; no bead names it")))
                continue
            rb = first(reg[k])
            if rb and fuk and ms_rank(bms[rb[0]]) > ms_rank(bms[fuk[0]]):
                hits.append(("verb", f"{name}#late", f"plan:{where[k] + 1}", f"{rb[0]}, {fuk[0]}", "verb.late",
                             f"earliest registration {rb[0]} ({bms[rb[0]]}, {reg[k][rb[0]]}) is after first use "
                             f"{fuk[0]} ({bms[fuk[0]]})"))
            for u in sorted(use.get(k, set())):  # R8 (probe R7 9.3 class 1): order, not only milestone
                if u not in reg[k] and not (anc(u) & set(reg[k])):
                    hits.append(("verb", f"{name}#order:{u}", f"plan:{where[k] + 1}", f"{u}, {rb[0] if rb else '-'}",
                                 "verb.order", f"{u} ({bms.get(u, '?')}) names it but no registering bead "
                                 f"({', '.join(sorted(reg[k])[:3])}) is its ancestor"))
            distinct = k[1] and sum(1 for r in rows if re.search(rf"(?<![\w-]){re.escape(k[1])}(?![\w-])",
                                                                 r["title"] or "", re.I)) <= KERNEL_MAX_TITLES
            if k[1]:
                kern = [] if k in key_tag or not distinct else [r["id"] for r in rows if r["id"] not in reg[k]
                        and any(x.split(".")[0] == key_top[k] for x in re.findall(r"§(\d+)(?:\.\d+)?", r["title"]))
                        and re.search(rf"(?<![\w-]){re.escape(k[1])}(?![\w-])", r["title"], re.I)]
                kf = first(kern)
                for rbx in rb:
                    why = []
                    if kf and ms_rank(bms[rbx]) < ms_rank(bms[kf[0]]):
                        why.append(f"kernel bead {kf[0]} ({bms[kf[0]]}; title cites §{key_top[k]} and names "
                                   f"'{k[1]}')")
                    if k in key_tag and ms_rank(bms[rbx]) < ms_rank(key_tag[k]):
                        why.append(f"definition row tags it {key_tag[k]}")
                    if why:
                        hits.append(("verb", f"{name}#early", f"plan:{where[k] + 1}",
                                     ", ".join([rbx] + kf[:2]), "verb.early",
                                     f"{rbx} ({bms[rbx]}, {reg[k][rbx]}) registers it before " + " and ".join(why)))
    return hits, defs, reg


# ----------------------------------------------------------------------------------------------- 3. registry
def rust_items(lines, fz):
    """[(name, kind, first line, last line)] for items in fenced rust blocks."""
    out = []
    for lang, a, z in fz:
        if not lang.startswith("rust"):
            continue
        i = a + 1
        while i < z:
            m = ITEM_RX.match(lines[i])
            if not m:
                i += 1
                continue
            kind, name = m.groups()
            depth, j, started = 0, i, False
            while j < z:
                code = re.sub(r"//.*", "", re.sub(r'"(?:[^"\\]|\\.)*"', '""', lines[j]))
                code = re.sub(r"/\*.*?\*/", "", code)
                if j == i:
                    code = code[m.end():]
                for ch in code:
                    if ch in "{(":
                        depth += 1
                        started = True
                    elif ch in "})":
                        depth -= 1
                if (started and depth <= 0) or (not started and ";" in code):
                    break
                if not started and j > i and ITEM_RX.match(lines[j + 1] if j + 1 < z else ""):
                    break
                j += 1
            out.append((name, kind, i, min(j, z - 1), a, z))
            i = j + 1 if j > i else i + 1
    return out


def registry_subjects(text):
    subj = {}
    for c in table_rows(section_block(text, "### H.1 ")):
        if not c or "`" not in c[0]:
            continue
        path = re.search(r"`([^`]+)`", c[0]).group(1)
        f = FMT_RX.findall(c[0])
        subj[path] = {"keys": {path, path.split("/")[-1]} | set(f), "fmt": f, "persists": "", "sec": c[2]
                      if len(c) > 2 else ""}
    in_h1 = {f for d in subj.values() for f in d["fmt"]}
    for c in table_rows(section_block(text, "### H.2 ")):
        if not c or not FMT_RX.match(c[0]):
            continue
        fid = c[0]
        if fid in in_h1:
            for d in subj.values():
                if fid in d["fmt"]:
                    d["persists"] = c[1] if len(c) > 1 else ""
            continue
        keys = {fid}
        for p in re.findall(r"registries/[a-z0-9_]+\.toml", c[1] if len(c) > 1 else ""):
            keys |= {p, p.split("/")[-1]}
        subj[fid] = {"keys": keys, "fmt": [fid], "persists": c[1] if len(c) > 1 else "",
                     "sec": c[2] if len(c) > 2 else ""}
    return subj


def has_key(s, keys):
    for k in keys:
        if k.endswith(".toml") or k.endswith(".lock"):
            if re.search(r"(?<![\w/.-])(?:registries/)?" + re.escape(k.split("/")[-1]) + r"(?![\w-])", s) and \
                    (("/" not in k) or k in s or re.search(r"(?<![\w/])" + re.escape(k.split("/")[-1]), s)):
                return True
        elif re.search(r"(?<![\w-])" + re.escape(k) + r"(?![\w-])", s):
            return True
    return False


def code_line_names(line, keys, first):
    """A struct/enum line names the subject: an FMT id anywhere in the item; a registry path or file name only in
    the trailing comment of the item's first line, calling it a row or starting with it
    (`pub struct X { // registries/x.toml (FMT-X-1)`). A field line that mentions a path is a reference."""
    if any(FMT_RX.fullmatch(k) and re.search(r"(?<![\w-])" + re.escape(k) + r"(?![\w-])", line) for k in keys):
        return True
    if not first:
        return False
    c = line.split("//", 1)[1].replace("`", "") if "//" in line else ""
    for k in keys:
        if FMT_RX.fullmatch(k):
            continue
        base = re.escape(k.split("/")[-1])
        if re.search(r"(?<![\w/.-])(?:registries/)?" + base, c) and \
                (re.search(r"\brows?\b", c) or re.match(r"\s*(?:registries/)?" + base + r"\s*(?:[(;,:]|$)", c)):
            return True
    return False


def schema_evidence(lines, keys, items, fz, persists, defined_in_fence):
    skip = {i for i, t in enumerate(lines) if t.startswith("| BD-")}
    by_block = collections.defaultdict(list)
    for it in items:
        by_block[it[4]].append(it)
    for lang, a, z in fz:
        body = lines[a + 1:z]
        if lang.startswith(("toml", "json")):
            if any(has_key(t, keys) for t in body):
                return f"fence-{lang.split()[0]} plan:{a + 1}"
        if lang.startswith(("rust", "toml", "json")):
            k = a - 1
            while k >= 0 and not lines[k].strip():
                k -= 1
            if k >= 0 and lines[k].rstrip().endswith(":") and has_key(lines[k], keys):
                return f"fence-leadin plan:{k + 1}"
        if not lang.startswith("rust"):
            continue
        its = by_block[a]
        names = {it[0] for it in its}
        spans = [(it[2], it[3]) for it in its if it[1] == "enum" or
                 (it[1] == "struct" and re.match(r"\s*(?:<[^>]*>)?\s*(?:where\b[^{]*)?\{",
                                                 lines[it[2]][ITEM_RX.match(lines[it[2]]).end():]))]
        for i in range(a + 1, z):
            t = lines[i]
            if not has_key(t, keys):
                continue
            is_comment = t.lstrip().startswith("//")
            if not is_comment and any(s <= i <= e and code_line_names(t, keys, i == s) for s, e in spans):
                return f"fence-item plan:{i + 1}"
            if is_comment:
                s0 = i
                while s0 - 1 > a and lines[s0 - 1].lstrip().startswith("//"):
                    s0 -= 1
                e0 = i
                while e0 + 1 < z and lines[e0 + 1].lstrip().startswith("//"):
                    e0 += 1
                run = " ".join(re.sub(r"^\s*//\s?", "", lines[x]) for x in range(s0, e0 + 1))
                for sent in re.split(r"(?<=[.;])\s+", run):
                    if has_key(sent, keys) and (re.search(r"\[\[[a-z_.]+\]\]", sent) or
                                                set(CAPWORD.findall(sent)) & names):
                        return f"fence-comment plan:{i + 1}"
                nxt = lines[i + 1] if i + 1 < z else ""
                m = ITEM_RX.match(nxt)
                if s0 == e0 and m and m.group(1) in ("struct", "enum"):
                    return f"fence-caption plan:{i + 1}"
    for i, t in enumerate(lines):
        if i in skip or not t.startswith("|") or not has_key(t, keys):
            continue
        hdr = table_at(lines, i)
        is_header = i == 0 or not lines[i - 1].startswith("|")
        if hdr and not is_header and any(re.match(r"^fields?\b", h, re.I) or re.search(r"\bFields\b", h)
                                         for h in hdr):
            return f"field-table plan:{i + 1}"
    types = set(CAMEL.findall(persists))
    if types and all(t in defined_in_fence for t in types):
        return "persisted-types " + ",".join(sorted(types))
    return None


def prose_fields(lines, keys):
    blocks = cx.logical_blocks(lines)
    for i, t, _ in blocks:
        if lines[i].startswith(("| BD-", "|")):
            continue
        for sent in re.split(r"(?<=[.;])\s+", t):
            if has_key(sent, keys) and re.search(r"\[\[[a-z_.]+\]\]", sent):
                return f"plan:{i + 1}"
    return None


def check_registry(text, rows):
    lines = text.split("\n")
    fz = fences(lines)
    items = rust_items(lines, fz)
    defined_in_fence = {it[0] for it in items if it[1] in ("struct", "enum")}
    hits = []
    subj = registry_subjects(text)
    for name in subj:
        d = subj[name]
        keys = d["keys"]
        first = plan_line(text, name)
        owners = [r["id"] for r in rows if has_key(r["title"] or "", keys)]
        users = [r["id"] for r in rows if has_key((r["done_when"] or ""), keys) and r["id"] not in owners]
        ev = schema_evidence(lines, keys, items, fz, d["persists"], defined_in_fence)
        if not ev:
            pf = prose_fields(lines, keys)
            hits.append(("registry", f"{name}#schema", first, ", ".join((owners + users)[:4]) or "—",
                         "registry.schema",
                         f"keys {', '.join(sorted(keys))}: no fenced rust/toml/json schema or field table names it"
                         + (f"; prose-only `[[table]]` field list at {pf}" if pf else "; prose only")))
        if not owners:
            hits.append(("registry", f"{name}#owner", first, ", ".join(users[:4]) or "—", "registry.owner",
                         f"no bead title names {' / '.join(sorted(keys))}"
                         + (f"; {len(users)} done_when(s) use it" if users else "")))
    return hits, subj


# ----------------------------------------------------------------------------------------------- 4. layer
def field_types(lines, it):
    name, kind, s, e = it[0], it[1], it[2], it[3]
    code = []
    for i in range(s, e + 1):
        t = re.sub(r'"(?:[^"\\]|\\.)*"', '""', lines[i])
        t = re.sub(r"/\*.*?\*/", " ", t)
        t = re.sub(r"//.*", "", t)
        t = re.sub(r"#!?\[[^\]]*\]", " ", t)
        code.append(t)
    src = " ".join(code)
    m = re.search(r"\b(?:struct|enum|union)\s+" + re.escape(name) + r"\s*(<[^>{(]*>)?", src)
    if not m:
        return []
    generics = set(re.findall(r"\b([A-Z]\w*)\b", m.group(1) or ""))
    body = src[m.end():]
    body = re.sub(r"^\s*where\b[^{(]*", "", body)
    out = []

    def split_top(s):
        parts, cur, lvl = [], "", 0
        for ch in s:
            lvl += ch in "({[<"
            lvl -= ch in ")}]>"
            if ch == "," and lvl == 0:
                parts.append(cur)
                cur = ""
            else:
                cur += ch
        parts.append(cur)
        return parts

    def inner(s, o, c):
        i = s.find(o)
        if i < 0:
            return None
        lvl = 0
        for j in range(i, len(s)):
            lvl += s[j] == o
            lvl -= s[j] == c
            if lvl == 0:
                return s[i + 1:j]
        return s[i + 1:]

    def named_fields(s, prefix):
        for p in split_top(s):
            mm = re.match(r"\s*(?:pub(?:\([^)]*\))?\s+)?([a-z_][a-z0-9_]*)\s*:(?!:)(.*)", p, re.S)
            if mm:
                out.append((prefix + mm.group(1), mm.group(2)))

    b = body.lstrip()
    if kind == "struct":
        if b.startswith("{"):
            named_fields(inner(b, "{", "}") or "", "")
        elif b.startswith("("):
            for n, p in enumerate(split_top(inner(b, "(", ")") or "")):
                out.append((str(n), re.sub(r"^\s*pub(?:\([^)]*\))?\s+", "", p)))
    elif kind == "enum" and b.startswith("{"):
        for p in split_top(inner(b, "{", "}") or ""):
            mm = re.match(r"\s*([A-Z]\w*)\s*(.*)", p, re.S)
            if not mm:
                continue
            rest = mm.group(2).strip()
            if rest.startswith("("):
                for n, q in enumerate(split_top(inner(rest, "(", ")") or "")):
                    out.append((f"{mm.group(1)}.{n}", q))
            elif rest.startswith("{"):
                named_fields(inner(rest, "{", "}") or "", mm.group(1) + ".")
    res = []
    for f, ty in out:
        for tok in re.findall(r"(?<![\w])([A-Z][A-Za-z0-9]*)(?![\w])", ty):
            if tok in ct.STD or tok in generics or tok.isupper() or tok == name or len(tok) < 2:
                continue
            res.append((f, tok))
    return res


def check_layer(text, rows):
    lines = text.split("\n")
    secs = sections(lines)
    fz = fences(lines)
    lm, _ = layer_info(text)
    allow = allowed_layers(text)
    sec_lay = {}
    for chunk in re.split(r"(?m)^(?=### \d+\.\d+ )", text)[1:]:
        sid = re.match(r"### (\d+\.\d+)", chunk).group(1)
        lays = set()
        for crate, mod in ce.CRATE.findall(chunk):
            lays |= layers_of(crate + ("::" + mod if mod else ""), lm)
        sec_lay[sid] = lays & {"S0", "S1", "K0", "K1", "K2", "K3", "K4", "E", "U", "V", "T"}
    items = rust_items(lines, fz)
    ctx_at = {}
    for lang, a, z in fz:
        if not lang.startswith("rust"):
            continue
        ctx = None
        for i in range(a + 1, z):
            t = lines[i]
            if t.lstrip().startswith("//"):
                c = re.sub(r"^\s*//\s?", "", t)
                m = HOME_RX.match(c)
                lead = re.match(r"\s*(?:DESIGN\s*[—:-]?\s*)?(S0|S1|K[0-4])\b", c)
                if lead and not (m and m.start(1) <= 48):
                    ctx = (frozenset({lead.group(1)}), f"plan:{i + 1} leading layer tag")
                elif m and m.start(1) <= 48 and not CAMEL.search(c[:m.start(1)]):
                    lays = layers_of(m.group(1), lm)
                    for alt in re.findall(r"(?:→|->|\bcrate\b)\s*(fforest-[a-z0-9-]*[a-z0-9](?:::\w+)?)",
                                          c[m.end(1):]):
                        lays |= layers_of(alt, lm)
                    plus = re.match(r"\s*\+\s*(fforest-[a-z0-9-]*[a-z0-9])", c[m.end(1):])
                    if plus:
                        lays |= layers_of(plus.group(1), lm)
                    if lays:
                        ctx = (frozenset(lays), f"plan:{i + 1} home comment")
            ctx_at[i] = ctx
    defs = collections.defaultdict(list)   # type -> [(layerset, line, source)]
    item_layer = {}
    for it in items:
        name, kind, s = it[0], it[1], it[2]
        trail = re.search(r"//\s*(S0|S1|K[0-4])\b", lines[s])
        if trail:
            lay, src = frozenset({trail.group(1)}), f"plan:{s + 1} trailing layer tag"
        elif ctx_at.get(s):
            lay, src = ctx_at[s]
        else:
            sec = secs[s][0]
            lay, src = frozenset(sec_lay.get(sec, set())), f"§{sec} crates"
        item_layer[(name, s)] = (lay, src)
        defs[name].append((lay, s, src))
    in_fence = set()
    for _, a, z in fz:
        in_fence |= set(range(a, z + 1))
    for i, t in enumerate(lines):
        if i in in_fence or t.startswith("| BD-"):
            continue
        sec = secs[i][0]
        pnames = re.findall(r"\b(?:struct|enum|type|trait)\s+([A-Z][A-Za-z0-9]+)", t)
        if pnames:
            own = {"S0"} if re.search(r"\bS0\b|\bin core\b|fforest-core\b", t) else layers_of(t, lm)
            lay, how = (frozenset(own), "prose line") if own else (frozenset(sec_lay.get(sec, set())), "prose")
            for name in pnames:
                defs[name].append((lay, i, f"§{sec} {how}"))
        hdr = table_at(lines, i)
        dto_col = [n for n, h in enumerate(hdr or []) if re.search(r"\bDTOs?\b", h) or h == "Types"]
        if dto_col and i > 0 and lines[i - 1].startswith("|"):
            col = dto_col[0]
            cells = [c.strip() for c in t.strip().strip("|").split("|")]
            if col < len(cells) and not re.match(r"^[-: ]+$", cells[col]):
                j = i
                while j > 0 and lines[j - 1].startswith("|"):
                    j -= 1
                cap = " ".join(lines[max(0, j - 3):j])
                hl = layers_of(" ".join(hdr), lm)
                lay = frozenset(hl) if hl else frozenset({"S0"}) if re.search(r"\bS0\b", cap) else \
                    frozenset(sec_lay.get(sec, set()))
                for name in re.findall(r"`([A-Z][A-Za-z0-9]+)`", cells[col]):
                    defs[name].append((lay, i, f"§{sec} DTO/Types table"))
    title_by_sec = collections.defaultdict(list)
    for r in rows:
        for sref in set(re.findall(r"§(\d+\.\d+)", r["title"] or "")):
            title_by_sec[sref].append(r["id"])
    hits, seen = [], set()
    for it in items:
        if it[1] not in ("struct", "enum"):
            continue
        name, s = it[0], it[2]
        ulay, usrc = item_layer[(name, s)]
        if not ulay:
            continue
        for fld, tok in field_types(lines, it):
            ds = defs.get(tok)
            if not ds or any(not d[0] for d in ds):
                continue
            ok = False
            for u in ulay:
                a = allow.get(u, {u}) | {u}
                if any(any(x in a for x in d[0]) for d in ds):
                    ok = True
            if ok:
                continue
            key = (name, fld, tok)
            if key in seen:
                continue
            seen.add(key)
            dl = sorted({x for d in ds for x in d[0]})
            dsec = sorted({secs[d[1]][0] or "?" for d in ds})
            usec = secs[s][0]
            bs = title_by_sec.get(usec, [])[:2] + [b for x in dsec for b in title_by_sec.get(x, [])[:1]]
            rule = "; ".join(f"§31.5: {u} may depend on {', '.join(sorted(allow.get(u, {u})))}" for u in sorted(ulay))
            hits.append(("layer", f"{name}.{fld}: {tok}", f"plan:{s + 1}", ", ".join(dict.fromkeys(bs)) or "—",
                         "layer.field",
                         f"{name} is {'/'.join(sorted(ulay))} ({usrc}); {tok} is defined only in "
                         f"{'/'.join(dl)} (§{', §'.join(dsec)}: {ds[0][2]}); {rule}"))
    se = [v for (n, s), v in item_layer.items() if any(it[0] == n and it[2] == s and it[1] in ("struct", "enum")
                                                         for it in items)]
    how = collections.Counter("none" if not lay else re.sub(r"^(?:plan:\d+|§[\w.]+) ", "", src) for lay, src in se)
    note = (f"layer coverage: {len(se)} fenced struct/enum items; with a layer {sum(1 for l, _ in se if l)} ("
            + ", ".join(f"{k} {v}" for k, v in sorted(how.items())) + "); items without one are not checked")
    return hits, note


# ----------------------------------------------------------------------------------------------- driver
def read_allow(path):
    allowed, bad = set(), []
    p = Path(path)
    if not p.exists():
        return allowed, bad
    for n, line in enumerate(p.read_text(encoding="utf-8").split("\n")[1:], 2):
        if not line.strip() or line.startswith("#"):
            continue
        c = line.split("\t")
        if len(c) < 3 or not c[2].strip():
            bad.append(f"{p.name}:{n}: row lacks a reason")
            continue
        allowed.add((c[0].strip(), c[1].strip()))
    return allowed, bad


def analyze(text, rows, readme, spine, only):
    bms, closer, src = milestones(rows, text, readme)
    out, notes = [], []
    if "crate" in only:
        h, n, _ = check_crate(text, spine, rows, bms)
        out += h
        notes += n
    if "verb" in only:
        out += check_verb(text, rows, bms)[0]
    if "registry" in only:
        out += check_registry(text, rows)[0]
    if "layer" in only:
        h, n = check_layer(text, rows)
        out += h
        notes.append(n)
    return out, notes, bms, closer, src


def report(hits, notes, rows, bms, closer, src, only, allowed_n, plan):
    counts = collections.Counter(h[0] for h in hits)
    rules = collections.Counter(h[4] for h in hits)
    dist = collections.Counter(v or "none" for v in bms.values())
    lines = ["# Ownership checks (planning/tools/check_ownership.py)", "",
             f"Plan: `{plan}`. Beads: {len(rows)} (milestones from {src}: "
             + ", ".join(f"{closer[m]} {m}" for m in MS) + "; per milestone "
             + ", ".join(f"{m} {dist.get(m, 0)}" for m in MS) + f", none {dist.get('none', 0)}).",
             f"Checks run: {', '.join(k for k in KINDS if k in only)}. Allow-file rows applied: {allowed_n}.", "",
             f"**Candidates: {len(hits)}** (" + ", ".join(f"{k} {counts.get(k, 0)}" for k in KINDS) + ").", "",
             "| Rule | Rows |", "|---|---:|"]
    lines += [f"| `{r}` | {n} |" for r, n in sorted(rules.items())]
    for k in KINDS:
        if k not in only:
            continue
        hk = [h for h in hits if h[0] == k]
        lines += ["", f"## {k} ({len(hk)})", "", "| Kind | Subject | Plan line | Beads | Rule | Reason |",
                  "|---|---|---|---|---|---|"]
        for h in hk:
            lines.append("| " + " | ".join([h[0], f"`{h[1]}`", h[2], h[3], f"`{h[4]}`",
                                            h[5].replace("|", "\\|")]) + " |")
    if notes:
        lines += ["", "## Notes (exemptions applied, not candidates)", ""] + [f"- {n}" for n in notes]
    return "\n".join(lines) + "\n", counts


def main(argv):
    if "--selftest" in argv:
        return selftest()

    def arg(n, d=None):
        return argv[argv.index(n) + 1] if n in argv and argv.index(n) + 1 < len(argv) else d
    plan, beads, out = arg("--plan"), arg("--beads", str(BEADS_DIR)), arg("--out")
    spine_p = arg("--spine", str(ROOT / "planning" / "PLAN_SPINE.md"))
    allow_p = arg("--allow", str(TOOLS / "check_ownership_allow.tsv"))
    only = set((arg("--only") or ",".join(KINDS)).split(","))
    if not plan or not only <= set(KINDS):
        print(__doc__, file=sys.stderr)
        return 2
    try:
        text = Path(plan).read_text(encoding="utf-8")
        rows, readme = load_beads(beads)
        spine = Path(spine_p).read_text(encoding="utf-8") if Path(spine_p).exists() else ""
        allowed, bad = read_allow(allow_p)
    except OSError as e:
        print(e, file=sys.stderr)
        return 5
    if bad:
        print("\n".join(bad), file=sys.stderr)
        return 2
    hits, notes, bms, closer, src = analyze(text, rows, readme, spine, only)
    kept = [h for h in hits if (h[0], h[1]) not in allowed]
    rep, counts = report(kept, notes, rows, bms, closer, src, only, len(hits) - len(kept), plan)
    if out:
        Path(out).write_text(rep, encoding="utf-8")
    print(f"ownership: candidates={len(kept)} (" + ", ".join(f"{k} {counts.get(k, 0)}" for k in KINDS) + ")"
          + (f" -> {out}" if out else ""))
    return 4 if kept else 0


# ----------------------------------------------------------------------------------------------- selftest
FIX_PLAN = """# PLAN

### 8.4 Core types

Cross-part S0 DTOs (WP-01):

| Module | DTO | Fields and constraints |
|---|---|---|
| `ids` | `CoreId` | `u64` |

```rust
// DESIGN — fforest-core (S0)
pub struct Wrapper { pub a: CoreId, pub b: KThing } // planted: S0 uses K0
pub struct Fine { pub a: CoreId }
```

### 13.4 Landbase types

```rust
// fforest-alpha (main, std-only)
pub struct KThing { pub id: CoreId } // registries/good.toml (FMT-GOOD-1)
```

### 13.7 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest alpha run` | `--x` | M0 |

### 14.7 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest beta go` | `--y` | M1 |

**Bad registry.** FMT-BAD-1 in `registries/bad.toml` uses `[[row]]`: strings id, name.

### 31.4 The atlas

| Closure | Crate (M0–M1) | Modules | Owns |
|---|---|---|---|
| main | `fforest-core` | — | S0 |
| main | `fforest-alpha` | — | landbase |
| M2 unlock | `fforest-beta`, `-gamma` | | |

### 31.5 Layers

| Layer | Crates | May depend on |
|---|---|---|
| S0 core | `fforest-core` | std only |
| K0 data | `fforest-alpha`, `-beta`, `-gamma` | S0 and earlier K0 |

## 40. Milestones

BD-330 closes M0, BD-349 M1, BD-348 M2, BD-499 M3 and BD-529 M4.

## Appendix H. Registries

### H.1 Registries

| Registry | Rows are | Owner | Checked |
|---|---|---|---|
| `registries/verbs.toml` (FMT-VERBS-1) | verbs | §29.4 | parity |
| `registries/good.toml` (FMT-GOOD-1) | good rows | §13.4 | x |
| `registries/bad.toml` (FMT-BAD-1) | bad rows | §13.4 | x |

### H.2 Persisted formats

| Format / registry | What it persists | § |
|---|---|---|
| FMT-GOOD-1 | good rows | 13.4 |
| FMT-BAD-1 | bad rows | 13.4 |
"""
FIX_BEADS = [
    ("BD-001", "WP-00", "§31.4 Workspace skeleton with the M0–M1 crates", "-",
     "Root `Cargo.toml` lists the M0–M1 main crates."),
    ("BD-003", "WP-00", "§31.6 CONTRACT.md template", "BD-001",
     "Instantiate docs/templates/CONTRACT.md at all allowed crate roots."),
    ("BD-010", "WP-00", "§13.7 verbs `fforest alpha run` and FMT-VERBS-1 rows", "BD-001",
     "`fforest alpha run` registered in `registries/verbs.toml`; FMT-GOOD-1 golden round-trips."),
    ("BD-011", "WP-00", "§29.4 FMT-VERBS-1 registry `registries/verbs.toml`", "BD-001", "Schema frozen."),
    ("BD-012", "WP-00", "§13.4 `registries/good.toml` (FMT-GOOD-1) rows", "BD-001", "Rows round-trip."),
    ("BD-020", "WP-01", "§14.7 beta go flow", "BD-010", "`fforest beta go` prints rows; uses fforest-beta."),
    ("BD-021", "WP-01", "§31.4 `fforest-gamma` crate unlock and CONTRACT.md", "BD-001",
     "fforest-gamma unlocked in allowlist with fforest-gamma/CONTRACT.md."),
    ("BD-330", "WP-10", "M0 exit", "BD-003,BD-010,BD-011,BD-012", "closes M0"),
    ("BD-349", "WP-10", "M1 exit", "BD-330,BD-020,BD-021", "closes M1"),
    ("BD-348", "WP-10", "M2 exit", "BD-349", "closes M2"),
    ("BD-499", "WP-10", "M3 exit", "BD-348", "closes M3"),
    ("BD-529", "WP-10", "M4 exit", "BD-499", "closes M4"),
]
FIX_VERBS_TOML = """
```toml
[[verb]]
id = "alpha run"   # registries/verbs.toml FMT-VERBS-1
```
"""


def selftest():
    rows = [dict(zip(("id", "wp", "title", "depends", "done_when"), r)) for r in FIX_BEADS]
    text = FIX_PLAN.replace("### 31.4", FIX_VERBS_TOML + "\n### 31.4")
    spine = ""
    hits, notes, bms, _, _ = analyze(text, rows, "", spine, set(KINDS))
    got = {(h[0], h[1]) for h in hits}
    want = {("crate", "fforest-beta#unlock"), ("verb", "beta *"), ("registry", "registries/bad.toml#schema"),
            ("registry", "registries/bad.toml#owner"), ("layer", "Wrapper.b: KThing")}
    clean = {("crate", "fforest-alpha#unlock"), ("crate", "fforest-gamma#unlock"), ("crate", "fforest-gamma#contract"),
             ("crate", "fforest-alpha#contract"), ("verb", "alpha *"), ("registry", "registries/good.toml#schema"),
             ("registry", "registries/good.toml#owner"), ("layer", "Wrapper.a: CoreId"), ("layer", "Fine.a: CoreId")}
    ok = True
    for w in sorted(want):
        hit = w in got
        ok &= hit
        print(f"selftest planted {w[0]:<8} {w[1]:<32} {'caught' if hit else 'MISSED'}")
    for c in sorted(clean):
        fired = c in got
        ok &= not fired
        print(f"selftest control {c[0]:<8} {c[1]:<32} {'FIRED (false positive)' if fired else 'quiet'}")
    bad_reason = [h for h in hits if h[1] == "registries/bad.toml#schema"]
    if bad_reason and "prose-only" not in bad_reason[0][5]:
        ok = False
        print("selftest registry.schema reason does not cite the prose-only [[row]] list")
    print("selftest:", "pass" if ok else "FAIL", f"({len(hits)} rows: " +
          ", ".join(sorted(f"{h[0]}:{h[1]}" for h in hits)) + ")")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
