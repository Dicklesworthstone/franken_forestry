#!/usr/bin/env python3
"""Self-containment check for types: every CamelCase identifier the plan or a bead names in code must be defined in
the plan (VALIDATION_PROBE_R3 §1.4: undefined cross-bead types were the commonest bead gap).

Usage:
  python3 -I planning/tools/check_types.py --plan <assembled plan.md> [--beads planning/beads/beads.tsv]
      [--out <report.md>]

What counts as defined:
  - a Rust item: `struct|enum|type|trait Name` anywhere in the plan;
  - a variant of a Rust enum (top-level names in its braces);
  - an alternative in an algebraic definition written `X = A | B(..) | C`;
  - a refusal name in a refusal table (`| FFOREST-REF-nnn | Name` or `| nnn | Name`);
  - a name defined in prose by a bold lead (`**Name**` or `**`Name`**` at the start of a bullet), or by
    "`Name` is a …", "`Name` (…) is", "`Name`: a …";
  - a name in planning/tools/check_types_allow.txt (external crates and std types, for example `SystemTime`, `HashMap`),
    one per line, each with a reason after a tab.
Identifiers inside a hyphenated or dotted id (`Analog-SabinePine-01`, `fs_qty::QuantitySpec`) are not counted.

What counts as used: a CamelCase identifier (two or more capitalised humps, such as `ForestTime`) inside a backtick
span in the plan's prose (outside fenced code) or in a bead title or done_when; and any capitalised name of two or
more characters (one hump is enough, such as `Money`) inside a fenced ```rust block, after comments, attributes and
string literals are stripped (VALIDATION_PROBE_R4 §1.4: `GeomRef` was used only as a field type). In code, a path
segment after `::` (an enum variant), an all-capitals token (a constant) and the Rust std names in STD are skipped.

The report lists each undefined name with its use count, the first plan line or bead using it, and every bead that
uses it, so the owning part can define it once. The check is a heuristic: a name it misses can still be undefined,
and a reported name can be defined in words the patterns above do not catch. The owner decides which.

Exit codes: 0 no undefined names; 4 undefined names found (report written); 2 usage; 5 I/O.
"""
import collections
import csv
import re
import sys
from pathlib import Path

CAMEL = re.compile(r"(?<![-\w.:/])([A-Z][a-z0-9]+(?:[A-Z][A-Za-z0-9]*)+)(?![-\w])")
SPAN = re.compile(r"`([^`\n]{1,200})`")


def defined(text):
    d = set(re.findall(r"\b(?:struct|enum|type|trait)\s+([A-Z][A-Za-z0-9]+)", text))
    for m in re.finditer(r"\benum\s+[A-Z]\w*(?:<[^>{]*>)?\s*\{", text):
        i = j = m.end()
        depth = 1
        while j < len(text) and depth:
            depth += (text[j] == "{") - (text[j] == "}")
            j += 1
        body = re.sub(r"//[^\n]*", "", text[i:j - 1])
        parts, cur, lvl = [], "", 0
        for c in body:
            lvl += c in "({[<"
            lvl -= c in ")}]>"
            if c == "," and lvl == 0:
                parts.append(cur)
                cur = ""
            else:
                cur += c
        parts.append(cur)
        for p in parts:
            mm = re.match(r"\s*(?:#\[[^\]]*\]\s*)*([A-Z][A-Za-z0-9]*)", p)
            if mm:
                d.add(mm.group(1))
    for m in re.finditer(r"=\s*([A-Z]\w*(?:\([^)]*\))?(?:\s*\|\s*[A-Z]\w*(?:\([^)]*\))?)+)", text):
        d.update(re.findall(r"([A-Z]\w*)", m.group(1)))
    d.update(re.findall(r"FFOREST-REF-\d+\s*\|\s*`?([A-Z][A-Za-z0-9]+)`?", text))
    d.update(re.findall(r"^\|\s*\d{3}\s*\|\s*`?([A-Z][A-Za-z0-9]+)", text, flags=re.M))
    d.update(re.findall(r"^\s*(?:- |\d+\. )?\*\*`?([A-Z][A-Za-z0-9]+)`?", text, flags=re.M))
    d.update(re.findall(r"`([A-Z][A-Za-z0-9]+)`(?: \([^)]*\))? (?:is|are) (?:a|an|the|one)\b", text))
    d.update(re.findall(r"`([A-Z][A-Za-z0-9]+)`: (?:a|an|the|one)\b", text))
    return d


STD = set("""Vec Option Result String Box BTreeMap BTreeSet HashMap HashSet VecDeque Some None Ok Err Self Arc Rc Cow
PhantomData Duration Instant SystemTime Path PathBuf Ordering Range RangeInclusive Fn FnMut FnOnce Iterator IntoIterator
Display Debug Clone Copy Eq PartialEq Ord PartialOrd Hash Hasher Default Send Sync Sized From Into TryFrom TryInto AsRef
Error Mutex RwLock Cell RefCell NonZeroU8 NonZeroU16 NonZeroU32 NonZeroU64 NonZeroUsize Infallible Future Poll Pin
Read Write BufRead File Seek Wrapping Reverse Bound ControlFlow Any TypeId UnwindSafe Deref DerefMut Drop Add Sub Mul
Div Neg Rem""".split())
CODE_TOK = re.compile(r"(?<![\w:])(?<!::)([A-Z][A-Za-z0-9]+)(?![\w])")


def code_lines(text):
    """(line number, code with comments, attributes and string literals blanked) for each line of fenced rust code."""
    rust = False
    in_block_comment = False
    for n, line in enumerate(text.split("\n"), 1):
        s = line.lstrip()
        if s.startswith("```"):
            rust = (not rust) and s.startswith("```rust")
            continue
        if not rust:
            continue
        if in_block_comment:
            if "*/" not in line:
                continue
            line, in_block_comment = line.split("*/", 1)[1], False
        line = re.sub(r"/\*.*?\*/", " ", line)
        if "/*" in line:
            line, in_block_comment = line.split("/*", 1)[0], True
        line = re.sub(r"//.*", "", line)
        line = re.sub(r'"(?:[^"\\]|\\.)*"', '""', line)
        line = re.sub(r"#!?\[[^\]]*\]", " ", line)
        yield n, line


def prose_lines(text):
    """Prose outside fenced code, skipping Appendices E–F: their names are external products and datasets."""
    fenced = external = False
    for n, line in enumerate(text.split("\n"), 1):
        if line.startswith("## Appendix"):
            external = line.startswith(("## Appendix E", "## Appendix F"))
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced and not external:
            yield n, line


def main(argv):
    def arg(name, default=None):
        if name in argv and argv.index(name) + 1 < len(argv):
            return argv[argv.index(name) + 1]
        return default
    plan = arg("--plan")
    beads = arg("--beads", "planning/beads/beads.tsv")
    out = arg("--out")
    if not plan:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        text = Path(plan).read_text(encoding="utf-8")
        allow_p = Path(__file__).with_name("check_types_allow.txt")
        allow = {l.split("\t")[0].strip() for l in allow_p.read_text().split("\n")
                 if l.strip() and not l.startswith("#")} if allow_p.exists() else set()
        rows = list(csv.DictReader(open(beads, newline="", encoding="utf-8"), delimiter="\t")) if beads else []
    except OSError as e:
        print(e, file=sys.stderr)
        return 5
    d = defined(text) | allow
    uses, first, by_bead = collections.Counter(), {}, collections.defaultdict(set)
    sec_at, cur = {}, "front"
    for n, line in enumerate(text.split("\n"), 1):
        m = re.match(r"^#{2,3} (\d+(?:\.\d+)?|Appendix [A-Z](?:\.\d+)?)", line)
        if m:
            cur = m.group(1)
        sec_at[n] = cur
    for n, line in prose_lines(text):
        if line.startswith("| BD-"):  # §42 rows are counted from beads.tsv below
            continue
        for span in SPAN.findall(line):
            for w in CAMEL.findall(span):
                uses[w] += 1
                first.setdefault(w, f"plan:{n} (§{sec_at[n]})")
    code_uses = collections.Counter()
    for n, line in code_lines(text):
        for w in CODE_TOK.findall(line):
            if w in STD or w.isupper():
                continue
            uses[w] += 1
            code_uses[w] += 1
            first.setdefault(w, f"plan:{n} (§{sec_at[n]}, code)")
    for r in rows:
        for field in ("title", "done_when"):
            for span in SPAN.findall(r.get(field) or ""):
                for w in CAMEL.findall(span):
                    uses[w] += 1
                    by_bead[w].add(r["id"])
                    first.setdefault(w, r["id"])
    und = sorted((w for w in uses if w not in d), key=lambda w: (-len(by_bead[w]), -uses[w], w))
    lines = [f"# Undefined-type check ({Path(plan).name})", "",
             f"Defined names found: {len(d):,}. Names used in code spans: {len(uses):,}. **Undefined: {len(und)}**, "
             f"of which {sum(1 for w in und if by_bead[w])} appear in beads.", "",
             "| Name | Uses | First use | Beads using it |", "|---|---:|---|---|"]
    for w in und:
        lines.append(f"| `{w}` | {uses[w]} | {first[w]} | {', '.join(sorted(by_bead[w])) or '—'} |")
    report = "\n".join(lines) + "\n"
    if out:
        Path(out).write_text(report, encoding="utf-8")
    print(f"types: defined={len(d)} used={len(uses)} undefined={len(und)} "
          f"(in beads {sum(1 for w in und if by_bead[w])}; in code {sum(1 for w in und if code_uses[w])})"
          + (f" -> {out}" if out else ""))
    return 4 if und else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
