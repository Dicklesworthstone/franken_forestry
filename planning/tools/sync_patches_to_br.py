#!/usr/bin/env python3
"""Mirror accepted B3 bead patches (patches_R9_zB3D_<batch>.tsv) into br, so br fidelity holds after a decision
batch changes plan done_whens, titles or edges (BR_CONVERSION_PLAN.md §B3, triage tiers).

Usage: python3 -I planning/tools/sync_patches_to_br.py --patches <file.tsv>[,<file.tsv>…] [--apply]

For each row, in order:
  done_when  replace `old` with `new` in the br acceptance and in the description (the Acceptance section quotes the
             done_when verbatim). `old` must occur exactly once in the acceptance; `*` rows need --apply-whole (not
             supported: listed as problems for the lane to apply by hand).
  title      set the br title to the bead's current beads.tsv title.
  depends+   `br dep add <child> <parent>`; depends- `br dep remove`.
Backs up each touched issue's JSON to $BUILD_SSD/tmp/brconv/sync_backup/<file stem>/ first (refuses if a
backup already exists for that issue). Prints `sync_patches: rows=N applied=A skipped=S problems=P mode=…`.
"""
import csv
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# Backups go under $BUILD_SSD (big scratch), or <repo>/.scratch when it is unset.
BK = Path(os.environ.get("BUILD_SSD") or ROOT / ".scratch") / "tmp/brconv/sync_backup"


def rows(p):
    with open(p, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def br(*a, check=True):
    r = subprocess.run(["br", *a, "--json", "--no-auto-import", "--no-auto-flush"], cwd=ROOT, capture_output=True,
                       text=True)
    if check and r.returncode:
        raise RuntimeError(f"br {' '.join(a[:3])}: {r.stderr.strip()[-300:]}")
    return r.stdout


def main(argv):
    arg = lambda k: argv[argv.index(k) + 1] if k in argv else None
    files = (arg("--patches") or "").split(",")
    if not files[0]:
        print(__doc__, file=sys.stderr)
        return 2
    apply = "--apply" in argv
    idmap = {r["plan_id"]: r["br_id"] for r in rows(ROOT / "planning/beads/br_idmap.tsv")}
    titles = {r["id"]: r["title"] for r in rows(ROOT / "planning/beads/beads.tsv")}
    state, probs, done, skipped, n = {}, [], 0, 0, 0
    for fp in files:
        stem = Path(fp).stem
        for p in rows(fp):
            n += 1
            b, field = p["id"], p["field"]
            bid = idmap.get(b)
            if not bid:
                probs.append(f"{b}: no br id")
                continue
            if field in ("depends+", "depends-"):
                parent = idmap.get(p["new"] or p["old"])
                if not parent:
                    probs.append(f"{b} {field} {p['new'] or p['old']}: no br id")
                    continue
                if apply:
                    br("dep", "add" if field == "depends+" else "remove", bid, parent, check=False)
                done += 1
                continue
            if bid not in state:
                d = json.loads(br("show", bid))
                d = d[0] if isinstance(d, list) else d
                state[bid] = {"orig": d, "acc": d.get("acceptance_criteria") or "", "desc": d.get("description") or "",
                              "title": d.get("title") or "", "stem": stem}
            s = state[bid]
            if field == "title":
                s["title"] = titles[b]
            elif field == "done_when":
                if p["old"] == "*":
                    probs.append(f"{b}: whole-value done_when patch; apply by hand")
                    continue
                c = s["acc"].count(p["old"])
                if c != 1:
                    if s["acc"].count(p["new"]) >= 1 and c == 0:
                        skipped += 1  # already applied
                        continue
                    probs.append(f"{b}: patch old occurs {c} times in acceptance: {p['old'][:80]!r}")
                    continue
                s["acc"] = s["acc"].replace(p["old"], p["new"])
                if s["desc"].count(p["old"]) == 1:
                    s["desc"] = s["desc"].replace(p["old"], p["new"])
            else:
                probs.append(f"{b}: field {field} not handled")
                continue
            done += 1
    if apply:
        for bid, s in state.items():
            o = s["orig"]
            if (s["acc"], s["desc"], s["title"]) == (o.get("acceptance_criteria") or "", o.get("description") or "",
                                                     o.get("title") or ""):
                continue
            bd = BK / s["stem"]
            bd.mkdir(parents=True, exist_ok=True)
            bf = bd / f"{bid}.json"
            if bf.exists():
                probs.append(f"{bid}: backup {bf} exists; not updated")
                continue
            bf.write_text(json.dumps(o), encoding="utf-8")
            df = bd / f"{bid}.desc.md"
            df.write_text(s["desc"], encoding="utf-8")
            br("update", bid, "--title", s["title"], "--acceptance-criteria", s["acc"], "--description-file", str(df))
    print("\n".join(probs))
    print(f"sync_patches: rows={n} applied={done} skipped={skipped} problems={len(probs)} "
          f"mode={'applied' if apply else 'dry'}")
    return 1 if probs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
