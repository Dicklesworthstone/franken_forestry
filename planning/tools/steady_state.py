#!/usr/bin/env python3
"""Steady-state check: how much did a review round change the plan's prose?

Usage:
  python3 -I planning/tools/steady_state.py --old <snapshot.md> --new <assembled.md> [--out <report.md>]

Both inputs are assembled plans. The §42 bead table is cut from each, at its heading `## 42. Bead table` and up to
the next `## Appendix` heading, because bead churn is measured separately (BEADS_REFRESH_*.md). The rest is
compared line by line with difflib. For each top-level section (`## N.` or `## Appendix X`), the report gives:
  - old and new line counts;
  - lines removed and lines added;
  - the churn ratio, (removed + added) / (old + new).

The verdict (planning-workflow, validation loop step 4) depends on the whole-plan churn ratio:
  - churn ≥ 0.15, or any section ≥ 0.40: STRUCTURAL. Another round is needed.
  - 0.05 ≤ churn < 0.15: CONVERGING. One more round is expected to settle it.
  - churn < 0.05 and every section < 0.15: STEADY.
These thresholds are the lead's (R3_RULES), not a statistical test. They rank rounds; they do not prove quality.

Exit codes: 0 ok; 2 usage; 5 I/O.
"""
import difflib
import re
import sys
from pathlib import Path

HEAD = re.compile(r"^## (\d+\.|Appendix [A-Z])")


def prose(lines):
    out, skip = [], False
    for l in lines:
        if l.startswith("## 42. "):
            skip = True
            continue
        if skip and l.startswith("## Appendix"):
            skip = False
        if not skip:
            out.append(l)
    return out


def sections(lines):
    cur, d = "front", {}
    for l in lines:
        m = HEAD.match(l)
        if m:
            cur = m.group(1).rstrip(".")
        d.setdefault(cur, []).append(l)
    return d


def churn(a, b):
    rem = add = 0
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
        if op in ("replace", "delete"):
            rem += i2 - i1
        if op in ("replace", "insert"):
            add += j2 - j1
    tot = len(a) + len(b)
    return rem, add, (rem + add) / tot if tot else 0.0


def main(argv):
    def arg(n):
        if n in argv and argv.index(n) + 1 < len(argv):
            return argv[argv.index(n) + 1]
        return None
    old, new, out = arg("--old"), arg("--new"), arg("--out")
    if not old or not new:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        a = prose(Path(old).read_text(encoding="utf-8").split("\n"))
        b = prose(Path(new).read_text(encoding="utf-8").split("\n"))
    except OSError as e:
        print(e, file=sys.stderr)
        return 5
    sa, sb = sections(a), sections(b)
    rows, worst = [], 0.0
    for k in list(dict.fromkeys(list(sa) + list(sb))):
        r, ad, c = churn(sa.get(k, []), sb.get(k, []))
        worst = max(worst, c)
        rows.append((k, len(sa.get(k, [])), len(sb.get(k, [])), r, ad, c))
    R, A, C = churn(a, b)
    verdict = ("STRUCTURAL" if C >= 0.15 or worst >= 0.40 else
               "CONVERGING" if C >= 0.05 or worst >= 0.15 else "STEADY")
    lines = [f"# Steady-state check: {Path(old).name} → {Path(new).name}", "",
             f"Prose without §42: {len(a):,} → {len(b):,} lines; removed {R:,}, added {A:,}; churn {C:.3f}; "
             f"worst section {worst:.3f}. **Verdict: {verdict}.**", "",
             "| Section | Old lines | New lines | Removed | Added | Churn |", "|---|---:|---:|---:|---:|---:|"]
    for k, o, n, r, ad, c in rows:
        lines.append(f"| {k} | {o:,} | {n:,} | {r:,} | {ad:,} | {c:.3f} |")
    text = "\n".join(lines) + "\n"
    if out:
        Path(out).write_text(text, encoding="utf-8")
    print(f"churn={C:.3f} worst={worst:.3f} verdict={verdict}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
