#!/usr/bin/env python3
"""Run every plan check in one pass and print one line per check (the lead's post-integration verification).

Usage:
  python3 -I planning/tools/verify_all.py --out-dir <scratch dir>

It assembles the plan to <scratch dir>/plan.md, then runs: assemble --check, gen_registers, check_xrefs (full report
kept at <scratch dir>/xref.txt, with the uncited and unresolved rows printed), every planning/repro/r<round>_*_checks.py
(rounds 4–9) and appendix_d.py, check_types (report at <scratch dir>/types.md), gen_beads (stderr kept at
<scratch dir>/gen.err), check_ancestry (report at <scratch dir>/anc.md) and check_edges (report at
<scratch dir>/edges.md) and check_ownership (report at <scratch dir>/ownership.md; advisory until
REQUIRED_OWNERSHIP is set). It never edits plan or bead sources, except that the assembler regenerates
planning/beads/beads.tsv from the bead sources, as it always does.

Exit codes: 0 every check clean; 8 some check reported problems or drift; 2 usage.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REQUIRED_OWNERSHIP = True  # R7 exit: the structural sweep reached zero candidates; a new one now fails


def run(args, out=None):
    p = subprocess.run([sys.executable, "-I", *args], cwd=ROOT, capture_output=True, text=True)
    if out:
        Path(out).write_text(p.stdout + p.stderr, encoding="utf-8")
    return p


def last(p):
    lines = [l for l in (p.stdout + p.stderr).split("\n") if l.strip()]
    return lines[-1] if lines else f"(no output, exit {p.returncode})"


def main(argv):
    if "--out-dir" not in argv:
        print(__doc__, file=sys.stderr)
        return 2
    d = Path(argv[argv.index("--out-dir") + 1])
    d.mkdir(parents=True, exist_ok=True)
    plan = d / "plan.md"
    bad = 0
    p = run(["planning/tools/assemble_plan.py", "--out", str(plan)])
    print("assemble --out:", last(p)); bad += "problems=0" not in last(p)
    p = run(["planning/tools/assemble_plan.py", "--check"])
    print("assemble --check:", last(p)); bad += "problems=0" not in last(p)
    p = run(["planning/tools/gen_registers.py", "planning/plan_parts", "--out", "/dev/null"])
    print("gen_registers:", last(p)); bad += "problems=0" not in last(p)
    p = run(["planning/tools/check_xrefs.py", "--plan", str(plan)], out=d / "xref.txt")
    m = re.search(r"xref problems=.*", p.stdout + p.stderr)
    print("check_xrefs:", m.group(0) if m else last(p))
    if not m or not m.group(0).startswith("xref problems=0"):
        bad += 1
        txt = (d / "xref.txt").read_text()
        for sec in ("## 1. ", "## 2. ", "## 3. ", "## 4. "):
            if sec in txt:
                part = txt.split(sec, 1)[1].split("\n## ", 1)[0]
                for row in re.findall(r"^\| (?:§|[A-Z]).*\| `.*$", part, flags=re.M):
                    print("   ", row[:150])
    for s in sorted((ROOT / "planning/repro").glob("r[4-9]_*_checks.py")) + [ROOT / "planning/repro/appendix_d.py"]:
        p = run([str(s.relative_to(ROOT))])
        print(f"{s.name}:", last(p)); bad += "drift=0" not in last(p)
    p = run(["planning/tools/check_types.py", "--plan", str(plan), "--out", str(d / "types.md")])
    print("check_types:", last(p)); bad += " undefined=0 " not in last(p) + " "  # R7: an undefined type fails
    p = subprocess.run([sys.executable, "-I", "planning/beads/gen_beads.py", "planning/beads", "--p7",
                        "planning/plan_parts/P7_lead.md"], cwd=ROOT, capture_output=True, text=True)
    (d / "gen.err").write_text(p.stderr, encoding="utf-8")
    facts = re.search(r"(\d+) beads; (\d+) dependency edges; (\d+) cycles", p.stdout)
    warns = len([l for l in p.stderr.split("\n") if "warn" in l.lower()])
    print(f"gen_beads: exit {p.returncode}; " + (f"{facts.group(1)} beads, {facts.group(2)} edges, "
          f"{facts.group(3)} cycles" if facts else "no facts line") + f"; warnings {warns}")
    bad += p.returncode != 0 or warns > 0 or not facts or facts.group(3) != "0"
    p = run(["planning/beads/check_ancestry.py", "--plan", str(plan), "--out", str(d / "anc.md")])
    print("check_ancestry:", last(p)); bad += "candidates=0" not in last(p)
    p = run(["planning/beads/check_edges.py", "--plan", str(plan), "--out", str(d / "edges.md")])
    print("check_edges:", last(p)); bad += "candidates=0" not in last(p)
    # check_ownership (R6): structural classes the probe found invisible to the other checks. Advisory in round 6,
    # whose exit test predates it; round 7 sweeps it to zero and makes it required (set REQUIRED_OWNERSHIP = True).
    p = run(["planning/tools/check_ownership.py", "--plan", str(plan), "--beads", "planning/beads",
             "--out", str(d / "ownership.md")])
    own_clean = "candidates=0" in last(p)
    print("check_ownership:", last(p), "" if REQUIRED_OWNERSHIP else "(advisory)")
    bad += REQUIRED_OWNERSHIP and not own_clean
    print("VERIFY:", "clean" if not bad else f"{bad} check(s) not clean")
    return 0 if not bad else 8


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
