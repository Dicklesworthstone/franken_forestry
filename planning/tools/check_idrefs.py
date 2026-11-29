#!/usr/bin/env python3
"""Advisory (probe R8 §7.3 rule 1): done_when text that names a DESCENDANT bead id.

A bead may name a later bead as a consumer ("consumed by BD-x", "BD-x uses it"), which is fine, or as a producer
("runs the fixture BD-x builds"), which is an inverted edge: the named work does not exist yet when this bead runs.
Prose cannot tell the two apart reliably, so this is advisory, not a verify_all failure. Every hit is classified by
the words around the id; `producer?` rows go to the B3 lane of the bead's WP as named items.

Usage: python3 -I planning/tools/check_idrefs.py [--beads planning/beads/beads.tsv] [--out <tsv>]
Prints `idrefs: descendant refs=N (producer? P, consumer C, forward-note F, other O)`.
"""
import csv, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONSUMER = re.compile(r"(consum|used by|feeds?|for |unblock|downstream|later|until|before|reused by|read by|"
                      r"hands? (?:off|to)|→\s*$|->\s*$|then |gates? |closes? at|extended by|replaced by|moves? to)",
                      re.I)

def main(argv):
    arg = lambda k, d=None: argv[argv.index(k) + 1] if k in argv else d
    beads = Path(arg("--beads", str(ROOT / "planning/beads/beads.tsv")))
    rows = list(csv.DictReader(open(beads, encoding="utf-8", newline=""), delimiter="\t"))
    deps = {r["id"]: re.findall(r"BD-\d{3}", r["depends"] or "") for r in rows}
    kids = {}
    for b, ds in deps.items():
        for d in ds:
            kids.setdefault(d, set()).add(b)
    memo = {}
    def desc(b):
        if b not in memo:
            memo[b] = set()
            out, stack = set(), list(kids.get(b, ()))
            while stack:
                x = stack.pop()
                if x not in out:
                    out.add(x); stack.extend(kids.get(x, ()))
            memo[b] = out
        return memo[b]
    hits = []
    for r in rows:
        b, dw = r["id"], r["done_when"] or ""
        for m in re.finditer(r"BD-\d{3}", dw):
            x = m.group(0)
            if x != b and x in desc(b):
                before = dw[max(0, m.start() - 40):m.start()]
                after = dw[m.end():m.end() + 25]
                lead = before.rstrip()
                if not lead or lead.endswith((".", ";", ":")) or re.search(r"(?:Descendants?|and)\s*$", lead):
                    kind = "forward-note"          # "BD-x does Y" / "Descendants BD-x and BD-y back ..."
                elif CONSUMER.search(before[-25:] + " " + after):
                    kind = "consumer"
                elif re.search(r"(?:\(|\bfrom|\bon|\buses?|\bvia|\bof|\bwith|\bby|\bin|\bis|\bat)\s*\(?$", lead):
                    kind = "producer?"             # "... (BD-x)", "the fixture from BD-x", "Material TSV is BD-x"
                else:
                    kind = "other"
                hits.append((b, r["wp"], x, kind, (before + "[" + x + "]" + after).replace("\t", " ")))
    out = arg("--out")
    if out:
        with open(out, "w", encoding="utf-8", newline="") as f:
            w = csv.writer(f, delimiter="\t", lineterminator="\n")
            w.writerow(["bead", "wp", "names_descendant", "kind", "context"])
            w.writerows(hits)
    c = {k: sum(h[3] == k for h in hits) for k in ("producer?", "consumer", "forward-note", "other")}
    print(f"idrefs: descendant refs={len(hits)} (" + ", ".join(f"{k} {v}" for k, v in c.items()) + ")"
          + (f" -> {out}" if out else ""))
    return 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
