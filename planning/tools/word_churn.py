#!/usr/bin/env python3
"""Word-level churn per top-level section (wrap-insensitive companion to planning/tools/steady_state.py).

Usage: word_churn.py <old plan> <new plan>
Same section split and §42 exclusion as steady_state.py; tokens are whitespace-separated words, so re-wrapping a
paragraph costs nothing and only changed words count. Generated sections (§0.6 index, §36, §37, §39.3) are included,
as in the line metric.
"""
import difflib
import re
import sys

HEAD = re.compile(r"^## (\d+\.|Appendix [A-Z])")


def sections(path):
    cur, d, skip = "front", {}, False
    for l in open(path, encoding="utf-8").read().split("\n"):
        if l.startswith("## 42. "):
            skip = True
            continue
        if skip and l.startswith("## Appendix"):
            skip = False
        if skip:
            continue
        m = HEAD.match(l)
        if m:
            cur = m.group(1).rstrip(".")
        d.setdefault(cur, []).extend(l.split())
    return d


def churn(a, b):
    rem = add = 0
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
        if op in ("replace", "delete"):
            rem += i2 - i1
        if op in ("replace", "insert"):
            add += j2 - j1
    t = len(a) + len(b)
    return rem, add, (rem + add) / t if t else 0.0


a, b = sections(sys.argv[1]), sections(sys.argv[2])
R = A = T = 0
rows = []
for k in dict.fromkeys(list(a) + list(b)):
    r, ad, c = churn(a.get(k, []), b.get(k, []))
    R += r; A += ad; T += len(a.get(k, [])) + len(b.get(k, []))
    rows.append((k, c))
print(f"word churn overall {(R + A) / T:.3f}; worst {max(c for _, c in rows):.3f}")
print("≥0.40:", [(k, round(c, 2)) for k, c in rows if c >= 0.40])
print("0.15–0.40:", [(k, round(c, 2)) for k, c in rows if 0.15 <= c < 0.40])
print("<0.15:", sum(1 for _, c in rows if c < 0.15), "of", len(rows))
