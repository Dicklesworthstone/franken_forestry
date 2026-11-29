#!/usr/bin/env python3
"""Cut an assembled plan into review-round extracts.

Usage:
  python3 -I planning/tools/extract_chunks.py --plan <assembled plan.md> --out-dir <dir> [--round R3]

Each chunk is a list of [start, end) heading spans. A span starts at its heading line, and ends at the next heading
that begins another chunk span, or at end of file. Headings are matched by prefix: `# PART II`,
`## 17. ` or `## Appendix E`. Every extract opens with a provenance comment: round, plan file, sha256, line counts.

The chunk table below is the R3 split (planning/STATE.md, 2026-11-28). The §42 bead table never goes in a chunk;
each reviewer reads planning/beads/beads.tsv directly and checks the beads whose done_when cites its sections.

Exit codes: 0 ok; 2 usage; 5 I/O; 8 a heading in the chunk table was not found in the plan.
"""
import hashlib
import sys
from pathlib import Path

CHUNKS = {
    "lead": [("# PART 0", "# PART II"), ("# PART VI", "## 42. "), ("## Appendix A", "## Appendix E"),
             ("## Appendix G", None)],
    "P2": [("# PART II", "# PART III")],
    "P3A": [("# PART III", "## 17. ")],
    "P3B": [("## 17. ", "## 21. "), ("## 26. ", "# PART IV")],
    "P3C": [("## 21. ", "## 26. ")],
    "P4": [("# PART IV", "# PART V")],
    "PartV": [("# PART V", "# PART VI"), ("## Appendix E", "## Appendix G")],
}


def find(lines, prefix, start=0):
    for i in range(start, len(lines)):
        if lines[i].startswith(prefix):
            return i
    return -1


def main(argv):
    def arg(name):
        if name in argv:
            i = argv.index(name)
            if i + 1 < len(argv):
                return argv[i + 1]
            print(f"{name} needs a value", file=sys.stderr)
            sys.exit(2)
        return None

    plan, out_dir, rnd = arg("--plan"), arg("--out-dir"), arg("--round") or "R3"
    if not plan or not out_dir:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        raw = Path(plan).read_bytes()
    except OSError as e:
        print(f"read {plan}: {e}", file=sys.stderr)
        return 5
    lines = raw.decode("utf-8").split("\n")
    digest = hashlib.sha256(raw).hexdigest()
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    missing = []
    for name, spans in CHUNKS.items():
        body = []
        for a, b in spans:
            i = find(lines, a)
            if i < 0:
                missing.append(a)
                continue
            j = len(lines) if b is None else find(lines, b, i + 1)
            if j < 0:
                missing.append(b)
                continue
            body.append("\n".join(lines[i:j]).rstrip())
        text = "\n\n".join(body) + "\n"
        head = (f"<!-- {rnd} extract '{name}' from {Path(plan).name} (sha256 {digest[:16]}); "
                f"{text.count(chr(10))} lines. The §42 bead table is not included: read planning/beads/beads.tsv. -->\n\n")
        p = out / f"{rnd}_{name}.md"
        p.write_text(head + text, encoding="utf-8")
        print(f"{p}\t{text.count(chr(10))} lines\t{len(text.encode('utf-8')):,} B")
    if missing:
        print("headings not found: " + ", ".join(missing), file=sys.stderr)
        return 8
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
