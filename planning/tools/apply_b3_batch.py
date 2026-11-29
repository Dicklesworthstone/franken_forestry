#!/usr/bin/env python3
"""Apply one batch of accepted B3 decisions (planning/beads/BR_CONVERSION_PLAN.md §B3, triage tiers) to the plan
parts, the bead patches and the decision register.

Usage:
  python3 -I planning/tools/apply_b3_batch.py --batch WP-01 --drafts <DRAFT_a.tsv>[,<DRAFT_b.tsv>…]
      [--edits <EDITS.tsv>] [--patches <PATCHES.tsv>] [--apply]

Without --apply it only checks (dry run). With --apply it:
  1. copies every plan part it will touch to $BUILD_SSD/tmp/brconv/parts_backup/<batch>/ (it refuses if that
     directory already exists, so a backup is never overwritten);
  2. applies EDITS rows in file order (`req_id part old new`): each `old` must occur exactly once in the part as it
     stands at that moment;
  3. writes PATCHES rows (`id field old new reason`) to planning/beads/patches_R9_zB3D_x<seq>_<batch>.tsv, which
     sorts after every R9 patch file and every earlier batch (refuses if the file exists);
  4. appends one `### <req_id>` entry per draft row to planning/beads/B3_DECISIONS.md (rows already there are skipped).

Prints `apply_b3_batch: batch=… edits=N patches=P register+=R mode=dry|applied` and exits 0, or 1 on any problem.
"""
import csv
import os
import shutil
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PARTS = ROOT / "planning/plan_parts"
REG = ROOT / "planning/beads/B3_DECISIONS.md"
# Backups go under $BUILD_SSD (big scratch), or <repo>/.scratch when it is unset.
BACKUP = Path(os.environ.get("BUILD_SSD") or ROOT / ".scratch") / "tmp/brconv/parts_backup"


def rows(path):
    with open(path, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main(argv):
    arg = lambda k, d=None: argv[argv.index(k) + 1] if k in argv else d
    batch, drafts = arg("--batch"), arg("--drafts")
    if not batch or not drafts:
        print(__doc__, file=sys.stderr)
        return 2
    apply = "--apply" in argv
    probs = []
    edits = rows(arg("--edits")) if arg("--edits") else []
    patches = rows(arg("--patches")) if arg("--patches") else []
    draft_rows = [r for d in drafts.split(",") for r in rows(d)]

    # 1-2. plan-part edits, simulated in order
    text = {}
    for n, e in enumerate(edits, 2):
        p = PARTS / e["part"]
        if not p.exists():
            probs.append(f"edits:{n} {e['req_id']}: no part {e['part']}")
            continue
        t = text.setdefault(e["part"], p.read_text(encoding="utf-8"))
        c = t.count(e["old"])
        if c != 1:
            probs.append(f"edits:{n} {e['req_id']}: old occurs {c} times in {e['part']}: {e['old'][:90]!r}")
            continue
        text[e["part"]] = t.replace(e["old"], e["new"])
    # 3. patch rows: shape only (assemble_beads.py checks old text when the beads are regenerated)
    for n, p in enumerate(patches, 2):
        if p.get("field") not in ("depends+", "depends-", "depends", "done_when", "title") or not p.get("id"):
            probs.append(f"patches:{n}: bad row {p}")
    # 4. register entries
    have = set()
    if REG.exists():
        have = {l[4:].strip() for l in REG.read_text(encoding="utf-8").splitlines() if l.startswith("### ")}
    new = [r for r in draft_rows if r["req_id"] not in have]
    for r in new:
        if r.get("scope") not in ("answered", "bead-only", "plan+beads"):
            probs.append(f"draft {r['req_id']}: scope {r.get('scope')!r} (undecided rows cannot be registered)")
    # Patch files apply in name order. `x<seq>` sorts after every earlier zB3D file (uppercase batch names) and keeps
    # batches in apply order.
    seq = len(list((ROOT / "planning/beads").glob("patches_R9_zB3D_*.tsv"))) + 1
    pf = ROOT / f"planning/beads/patches_R9_zB3D_x{seq:03d}_{batch}.tsv"
    if apply and patches and pf.exists():
        probs.append(f"{pf.name} exists; refusing to overwrite")
    bk = BACKUP / batch
    if apply and text and bk.exists():
        probs.append(f"backup dir {bk} exists; refusing to overwrite")
    if probs:
        print("\n".join(probs))
        print(f"apply_b3_batch: batch={batch} problems={len(probs)} mode=refused")
        return 1
    if apply:
        if text:
            bk.mkdir(parents=True)
            for part in text:
                shutil.copy2(PARTS / part, bk / part)
            for part, t in text.items():
                (PARTS / part).write_text(t, encoding="utf-8")
        if patches:
            with open(pf, "w", encoding="utf-8", newline="") as f:
                w = csv.writer(f, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_MINIMAL)
                w.writerow(["id", "field", "old", "new", "reason"])
                for p in patches:
                    w.writerow([p["id"], p["field"], p["old"], p["new"], p["reason"]])
        out = [] if REG.exists() and REG.read_text(encoding="utf-8").endswith("\n") else [""]
        for r in new:
            out += [f"### {r['req_id']}", "",
                    f"- status: accepted by the lead {date.today().isoformat()} (batch {batch}); scope {r['scope']}",
                    f"- decision: {r['decision']}", f"- reason: {r['reason']}"]
            if r.get("plan_part"):
                out.append(f"- plan edit: {r['plan_part']} (EDITS_{batch}.tsv)")
            if r.get("beads_changed"):
                out.append(f"- beads changed: {r['beads_changed']}")
            out.append("")
        with open(REG, "a", encoding="utf-8") as f:
            f.write("\n".join(out) + "\n")
    print(f"apply_b3_batch: batch={batch} edits={len(edits)} parts={len(text)} patches={len(patches)} "
          f"register+={len(new)} mode={'applied' if apply else 'dry'}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
