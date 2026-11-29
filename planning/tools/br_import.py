#!/usr/bin/env python3
"""Import the plan's bead graph (planning/beads/beads.tsv) into a br (beads_rust) workspace: phase B2 of
planning/beads/BR_CONVERSION_PLAN.md.

Usage:
  python3 -I planning/tools/br_import.py --workspace <dir> --idmap <tsv> [--init] [--prefix ff]
      [--beads planning/beads/beads.tsv] [--wps planning/beads/wps.tsv] [--readme planning/beads/README.md]
      [--scratch <dir>] [--limit N] [--dry-run]

Creates one epic per work package and one task per plan bead, then one `blocks` edge per plan dependency, using only
the `br` CLI. Each task is tied to its epic by a `parent-child` edge added after create (`--parent` would replace the
slug id with a hierarchical one). Calls skip the per-call JSONL export; one `br sync --flush-only` runs at the end.
Every created issue carries the plan id as `--external-ref` (BD-nnn or WP-nn) and a slug (`bd-nnn`), so
br ids read `<prefix>-bd-nnn-<hash>`. Labels: the WP, the milestone (m0–m4 from the earliest milestone exit bead whose
ancestor set holds the bead; `unscheduled` otherwise) and kind tags (`milestone-exit`, `wp-exit`, `interface`, `gate`).
Priority follows the milestone: M0 0, M1 1, M2 2, M3 and M4 3, unscheduled 4. The plan's done_when becomes the
acceptance criteria verbatim; the description is a skeleton that phase B3 replaces.

The run is resumable: the id map (bd_id, br_id, wp, milestone) is appended after every create, rows already in it
are skipped, and an edge already present is not added twice. It never deletes or closes an issue.

Exit codes: 0 ok; 2 usage; 3 a br call failed (the message names it); 4 the imported graph differs from the TSV.
"""
import argparse
import csv
import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

MILESTONES = ["M0", "M1", "M2", "M3", "M4"]
PRIORITY = {"M0": 0, "M1": 1, "M2": 2, "M3": 3, "M4": 3, "unscheduled": 4}
CLOSERS = {"M0": "BD-330", "M1": "BD-349", "M2": "BD-348", "M3": "BD-499", "M4": "BD-529"}


def read_tsv(path):
    with open(path, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))  # beads.tsv is csv.DictWriter output: unquote


def deps_of(row):
    d = row["depends"].strip()
    return [] if d in ("", "-") else [x.strip() for x in d.split(",") if x.strip()]


def ancestors(byid, b):
    seen, stack = set(), list(deps_of(byid[b]))
    while stack:
        x = stack.pop()
        if x not in seen and x in byid:
            seen.add(x)
            stack.extend(deps_of(byid[x]))
    return seen


def milestones(byid):
    under = {ms: ancestors(byid, c) | {c} for ms, c in CLOSERS.items()}
    return {b: next((ms for ms in MILESTONES if b in under[ms]), "unscheduled") for b in byid}


def interface_beads(readme):
    s = Path(readme).read_text(encoding="utf-8")
    i = s.find("## Named interface beads")
    block = s[i:].split("\n## ", 1)[0] if i >= 0 else ""
    return set(re.findall(r"^\| (BD-\d{3}) \|", block, re.M))


def br(ws, args, dry):
    cmd = ["br", *args, "--json", "--no-auto-import"] + ([] if args[0] in ("init", "sync") else ["--no-auto-flush"])
    if dry:
        print("DRY", " ".join(cmd)[:200])
        return {"id": "DRY-" + str(abs(hash(tuple(args))) % 10**6)}
    p = subprocess.run(cmd, cwd=ws, capture_output=True, text=True, timeout=120)
    if p.returncode != 0:
        print(f"br failed ({p.returncode}): {' '.join(cmd)[:300]}\n{p.stderr.strip()[:600]}", file=sys.stderr)
        sys.exit(3)
    out = p.stdout.strip()
    try:
        return json.loads(out) if out else {}
    except json.JSONDecodeError:
        return {"raw": out}


def created_id(res):
    if isinstance(res, dict):
        for k in ("id", "issue_id"):
            if k in res:
                return res[k]
        for k in ("issue", "created"):
            if isinstance(res.get(k), dict) and "id" in res[k]:
                return res[k]["id"]
    if isinstance(res, list) and res and isinstance(res[0], dict) and "id" in res[0]:
        return res[0]["id"]
    sys.exit(f"cannot find the created id in br output: {str(res)[:300]}")


def skeleton(row, wp_title, ms, byid):
    deps = deps_of(row)
    lines = [f"> Imported from plan bead {row['id']} ({row['wp']} {wp_title}; milestone {ms}). Phase B3 of",
             "> planning/beads/BR_CONVERSION_PLAN.md replaces this skeleton with a self-contained description.", "",
             f"**Plan title:** {row['title']}", "", f"**Done when (plan, verbatim):** {row['done_when']}", ""]
    refs = sorted(set(re.findall(r"§\s?[0-9A-Z]+(?:\.[0-9]+)*", row["title"] + " " + row["done_when"])))
    if refs:
        lines += ["**Plan sections cited:** " + ", ".join(refs), ""]
    if deps:
        lines += ["**Depends on (plan):**"] + [f"- {d}: {byid[d]['title']}" for d in deps if d in byid] + [""]
    return "\n".join(lines)


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--workspace", required=True)
    ap.add_argument("--idmap", required=True)
    ap.add_argument("--init", action="store_true")
    ap.add_argument("--prefix", default="ff")
    ap.add_argument("--beads", default="planning/beads/beads.tsv")
    ap.add_argument("--wps", default="planning/beads/wps.tsv")
    ap.add_argument("--readme", default="planning/beads/README.md")
    ap.add_argument("--scratch", default=None)
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--dry-run", action="store_true")
    a = ap.parse_args(argv)
    ws = Path(a.workspace)
    rows = [r for r in read_tsv(a.beads) if re.fullmatch(r"BD-\d{3}", r["id"])]
    byid = {r["id"]: r for r in rows}
    wps = {r["wp"]: r for r in read_tsv(a.wps)}
    ms = milestones(byid)
    iface = interface_beads(a.readme)
    wp_exit = {}
    for r in rows:
        if re.match(r"WP-\d\d exit", r["title"]) or re.match(r"M\d exit", r["title"]):
            wp_exit.setdefault(r["wp"], r["id"])
    scratch = Path(a.scratch or (ws / ".br_import_scratch"))
    scratch.mkdir(parents=True, exist_ok=True)
    if a.init and not (ws / ".beads").exists():
        br(ws, ["init", "--prefix", a.prefix], a.dry_run)
    idmap = {}
    mp = Path(a.idmap)
    if mp.exists():
        idmap = {r["plan_id"]: r["br_id"] for r in read_tsv(mp)}
    else:
        mp.write_text("plan_id\tbr_id\twp\tmilestone\n", encoding="utf-8")

    def record(pid, bid, wp, m):
        idmap[pid] = bid
        with open(mp, "a", encoding="utf-8") as f:
            f.write(f"{pid}\t{bid}\t{wp}\t{m}\n")

    for wp, w in sorted(wps.items()):
        if wp in idmap:
            continue
        mine = [r["id"] for r in rows if r["wp"] == wp]
        m = min((ms[b] for b in mine), key=lambda x: PRIORITY[x], default="unscheduled")
        desc = scratch / f"{wp}.md"
        desc.write_text(f"Work package {wp}: {w['title']} (plan milestone {w['milestone']}).\n\n{w['note']}\n\n"
                        f"Children: {len(mine)} plan beads ({', '.join(mine[:3])}, ...).\n", encoding="utf-8")
        res = br(ws, ["create", "--title", f"{wp}: {w['title']}", "-t", "epic", "-p", str(PRIORITY[m]),
                      "--slug", wp.lower(), "-l", f"{wp.lower()},epic", "--external-ref", wp,
                      "--description-file", str(desc)], a.dry_run)
        record(wp, created_id(res), wp, w["milestone"])

    n = 0
    for r in rows:
        if r["id"] in idmap:
            continue
        if a.limit and n >= a.limit:
            break
        b, m = r["id"], ms[r["id"]]
        labels = [r["wp"].lower(), m.lower()]
        if b in CLOSERS.values():
            labels.append("milestone-exit")
        if wp_exit.get(r["wp"]) == b:
            labels.append("wp-exit")
        if b in iface:
            labels.append("interface")
        if re.search(r"\bGATE-[A-Z]", r["title"]):
            labels.append("gate")
        desc = scratch / f"{b}.md"
        desc.write_text(skeleton(r, wps.get(r["wp"], {}).get("title", ""), m, byid), encoding="utf-8")
        args = ["create", "--title", r["title"], "-t", "task", "-p", str(PRIORITY[m]), "--slug", b.lower(),
                "-l", ",".join(labels), "--external-ref", b, "--acceptance-criteria", r["done_when"],
                "--description-file", str(desc)]
        record(b, created_id(br(ws, args, a.dry_run)), r["wp"], m)
        n += 1
    if a.limit and len([r for r in rows if r["id"] not in idmap]):
        print(f"created {n}; stopping at --limit; edges are added only after every bead exists")
        return 0

    # Edges: parent-child to the WP epic (added here, not with --parent, which would replace the slug id), then one
    # blocks edge per plan dependency. edges_done.tsv makes a rerun skip what is already in.
    have = set()
    ep = scratch / "edges_done.tsv"
    if ep.exists():
        have = {tuple(line.split("\t")) for line in ep.read_text(encoding="utf-8").splitlines() if line}
    added = 0
    with open(ep, "a", encoding="utf-8") as f:
        for r in rows:
            want = [(r["wp"], "parent-child")] if r["wp"] in idmap else []
            want += [(d, "blocks") for d in deps_of(r)]
            for d, kind in want:
                if (r["id"], d, kind) in have:
                    continue
                br(ws, ["dep", "add", idmap[r["id"]], idmap[d], "-t", kind], a.dry_run)
                f.write(f"{r['id']}\t{d}\t{kind}\n")
                f.flush()
                have.add((r["id"], d, kind))
                added += 1
    if a.dry_run:
        return 0
    br(ws, ["sync", "--flush-only"], False)
    return verify(ws, rows, idmap, len(wps), ms, added)


def verify(ws, rows, idmap, n_wps, ms, added):
    """Compare the flushed JSONL with the TSV: every bead present once, and blocks edges equal the plan edges."""
    issues = [json.loads(line) for line in (Path(ws) / ".beads/issues.jsonl").read_text(encoding="utf-8").splitlines()
              if line.strip()]
    by_br = {i["id"]: i for i in issues}
    back = {v: k for k, v in idmap.items()}
    got, missing = set(), [b for b in (r["id"] for r in rows) if idmap.get(b) not in by_br]
    for i in issues:
        for d in i.get("dependencies") or []:
            if d.get("type", d.get("dependency_type")) == "blocks":
                got.add((back.get(i["id"], i["id"]), back.get(d.get("depends_on_id"), d.get("depends_on_id"))))
    want = {(r["id"], d) for r in rows for d in deps_of(r)}
    extra, lost = got - want, want - got
    print(f"import: issues={len(issues)} (beads {len(rows)} + epics {n_wps}); blocks edges {len(got)} of "
          f"{len(want)}; added this run {added}; missing beads {len(missing)}; lost edges {len(lost)}; "
          f"extra edges {len(extra)}; milestones "
          f"{ {k: sum(1 for v in ms.values() if v == k) for k in PRIORITY} }")
    for x in (missing[:5], sorted(lost)[:5], sorted(extra)[:5]):
        if x:
            print("   e.g.", x)
    return 4 if missing or lost or extra else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
