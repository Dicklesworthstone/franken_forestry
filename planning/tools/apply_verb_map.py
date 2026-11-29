#!/usr/bin/env python3
"""Apply the ERGO-08 verb map (planning/reviews/R2_VERB_MAP.tsv) to every plan part and bead table in one pass.

Usage:
  python3 -I planning/tools/apply_verb_map.py [--map planning/reviews/R2_VERB_MAP.tsv] [--parts-only|--beads-only]
      [--write]

Without --write it only reports what it would change (per file, per verb), and the exit code is 0. With --write it
rewrites files in place and prints the same report.

Map format: tab-separated with a header row, columns old_spelling, new_spelling, owning_section. Spellings omit
the leading `fforest ` (for example `landbase amend`). Rows whose old and new spellings are equal are inventory and
are skipped.

What is rewritten:
  - `fforest <old>` anywhere in prose, tables and bead text, when the match ends at a word boundary: it is
    followed by a space, a backtick, `|`, `)`, punctuation or the end of the line, never by more letters, digits
    or `-`.
  - A backticked span that starts with a bare multi-word `<old>` (for example `` `effect reconcile --x` ``), but only
    for spellings of two or more words. Single-word bare spans are too ambiguous to rewrite.
Longer old spellings are applied first, so `plan status` is matched before `plan`.

What is not rewritten:
  - fenced code blocks;
  - lines that already state an alias (they contain `alias` and both spellings), so a retired-spelling note
    survives the pass.

Exit codes: 0 ok; 2 usage (missing or malformed map); 5 file I/O; 6 conflict (one old spelling maps to two new
spellings, or a new spelling is also some other row's old spelling, which would make the result order-dependent).
"""
import csv
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PART_TARGETS = sorted((ROOT / "plan_parts").glob("P*.md"))
BEAD_TARGETS = sorted((ROOT / "beads").glob("*.tsv"))


def die(code, msg):
    print(msg, file=sys.stderr)
    sys.exit(code)


def load_map(path):
    if not path.exists():
        die(2, f"map not found: {path}")
    rows = []
    with path.open(newline="") as f:
        rd = csv.reader(f, delimiter="\t")
        head = next(rd, None)
        if not head or [h.strip() for h in head[:3]] != ["old_spelling", "new_spelling", "owning_section"]:
            die(2, f"bad header in {path}: {head}")
        for n, r in enumerate(rd, 2):
            if not r or not r[0].strip() or r[0].lstrip().startswith("#"):
                continue
            if len(r) < 2:
                die(2, f"{path}:{n}: fewer than two columns")
            old = re.sub(r"^fforest\s+", "", r[0].strip())
            new = re.sub(r"^fforest\s+", "", r[1].strip())
            if old != new:
                rows.append((old, new))
    seen = {}
    for old, new in rows:
        if old in seen and seen[old] != new:
            die(6, f"conflict: `{old}` maps to both `{seen[old]}` and `{new}`")
        seen[old] = new
    olds = set(seen)
    chained = [n for n in seen.values() if n in olds and seen[n] != n]
    if chained:
        die(6, f"conflict: new spellings are also old spellings (order-dependent): {sorted(set(chained))}")
    return sorted(seen.items(), key=lambda kv: (-len(kv[0]), kv[0]))


def compile_rules(pairs):
    rules = []
    for old, new in pairs:
        esc = r"\s+".join(re.escape(w) for w in old.split())
        tail = r"(?![\w-])"
        rules.append((old, new, re.compile(r"(?<![\w-])fforest\s+" + esc + tail), "fforest " + new))
        if len(old.split()) >= 2:
            rules.append((old, new, re.compile(r"(?<=`)" + esc + tail), new))
    return rules


def rewrite(text, rules, counts, fname):
    out, fenced = [], False
    for line in text.split("\n"):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            out.append(line)
            continue
        if fenced:
            out.append(line)
            continue
        for old, new, rx, rep in rules:
            if "alias" in line.lower() and old in line and new in line:
                continue
            line, k = rx.subn(rep, line)
            if k:
                counts[(fname, old, new)] = counts.get((fname, old, new), 0) + k
        out.append(line)
    return "\n".join(out)


def main(argv):
    write = "--write" in argv
    mp = ROOT / "reviews" / "R2_VERB_MAP.tsv"
    if "--map" in argv:
        i = argv.index("--map")
        if i + 1 >= len(argv):
            die(2, "--map needs a path")
        mp = Path(argv[i + 1])
    rules = compile_rules(load_map(mp))
    if "--parts-only" in argv:
        targets = PART_TARGETS
    elif "--beads-only" in argv:
        targets = BEAD_TARGETS
    else:
        targets = PART_TARGETS + BEAD_TARGETS
    counts = {}
    for p in targets:
        try:
            src = p.read_text()
        except OSError as e:
            die(5, f"read {p}: {e}")
        dst = rewrite(src, rules, counts, p.name)
        if write and dst != src:
            try:
                p.write_text(dst)
            except OSError as e:
                die(5, f"write {p}: {e}")
    total = 0
    for (fname, old, new), k in sorted(counts.items()):
        print(f"{fname}\t{old} -> {new}\t{k}")
        total += k
    print(f"{'rewrote' if write else 'would rewrite'} {total} occurrences in "
          f"{len({f for f, _, _ in counts})} files; rules={len(rules)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
