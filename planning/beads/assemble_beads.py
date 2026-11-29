#!/usr/bin/env python3
"""Assemble planning/beads/beads.tsv from the per-writer beads_*.tsv drafts plus lead_patches.tsv.

Usage: python3 -I planning/beads/assemble_beads.py planning/beads
Writer files are never edited; lead changes are recorded as patches (id, field, old, new, reason). A patch whose
`old` value is not found is an error (exit 8), so a patch cannot silently stop applying after a writer revises a row.
Sub-range files (beads_WP-11a.tsv, beads_WP-11h.tsv, …) map to their parent WP (WP-11). Then run gen_beads.py.
Round-5+ fixers write their own patch files, patches_R<round>_<lane>.tsv (same columns), applied after
lead_patches.tsv in name order, so the bead side of a plan fix lands with it. Field `depends-` removes the listed edges.
"""
import csv, glob, sys
d = sys.argv[1] if len(sys.argv) > 1 else "."
rows, errs = [], []
for f in sorted(glob.glob(f"{d}/beads_*.tsv")):
    for r in csv.DictReader(open(f, newline=""), delimiter="\t"):
        r["wp"] = r["wp"][:5]
        rows.append(r)
byid = {}
for r in rows:
    if r["id"] in byid: errs.append(f"duplicate {r['id']}")
    byid[r["id"]] = r
patch_files = [f"{d}/lead_patches.tsv"] + sorted(glob.glob(f"{d}/patches_R[0-9]*_*.tsv"))
# R8 lead: a headerless file would make DictReader read its first row as the header and drop it silently.
for f in sorted(glob.glob(f"{d}/beads_*.tsv")) + patch_files:
    want = "\t".join(["id", "wp", "title", "depends", "done_when"] if "/beads_" in f
                     else ["id", "field", "old", "new", "reason"])
    got = open(f, newline="").readline().rstrip("\r\n")
    if got != want:
        sys.exit(f"{f}: header is {got[:80]!r}, expected {want!r}")
patches = [p for f in patch_files for p in csv.DictReader(open(f, newline=""), delimiter="\t")]
for p in patches:
    r = byid.get(p["id"])
    if r is None: errs.append(f"patch for missing bead {p['id']}"); continue
    if p["field"] == "depends-":
        drop = {x.strip() for x in p["old"].split(",") if x.strip()}
        deps = [x.strip() for x in r["depends"].split(",") if x.strip()]
        if not drop <= set(deps): errs.append(f"patch {p['id']} depends-: {sorted(drop - set(deps))} not present"); continue
        r["depends"] = ",".join(x for x in deps if x not in drop)
        continue
    if p["field"] == "depends+":
        deps = [x.strip() for x in r["depends"].split(",") if x.strip()]
        r["depends"] = ",".join(dict.fromkeys(deps + [x.strip() for x in p["new"].split(",")]))
        continue
    if p["field"] == "depends":
        deps = [x.strip() for x in r["depends"].split(",") if x.strip()]
        if p["old"] not in deps: errs.append(f"patch {p['id']} depends: {p['old']} not present"); continue
        deps = [p["new"] if x == p["old"] else x for x in deps]
        r["depends"] = ",".join(dict.fromkeys(deps))
    elif p["old"] == "*" or p["old"] in r[p["field"]]:
        r[p["field"]] = p["new"] if p["old"] == "*" else r[p["field"]].replace(p["old"], p["new"])
    else:
        errs.append(f"patch {p['id']} {p['field']}: old text not found")
if errs:
    print("\n".join(errs), file=sys.stderr); sys.exit(8)
rows.sort(key=lambda r: r["id"])
with open(f"{d}/beads.tsv", "w", newline="") as f:
    w = csv.DictWriter(f, fieldnames=["id", "wp", "title", "depends", "done_when"], delimiter="\t", extrasaction="ignore")
    w.writeheader(); w.writerows(rows)
print(f"assembled {len(rows)} beads -> {d}/beads.tsv")
