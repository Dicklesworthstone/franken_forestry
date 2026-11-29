#!/usr/bin/env python3
"""Assemble COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md from planning/plan_parts and planning/beads.

Usage (from anywhere):
    python3 -I planning/tools/assemble_plan.py [--out FILE] [--check] [--help]
--check builds and checks without writing; --out writes FILE instead of the repo-root plan. Any other argument is
a usage error (exit 2) and nothing is written.

Steps:
  1. Read the parts in outline order (spine §S8). Drop each writer's preface before its first `## ` heading
     (SPINE-CONFLICT notes) and every fenced PART-REGISTERS block from the body.
  2. Split P3B at `## 26.`, so §26 follows P3C's §21–§25. Split P5B at `## Appendix E`, so Appendices E and F sit in
     appendix order.
  3. Insert the Part headings for parts that do not carry their own.
  4. Fill the generated markers from the part registers (gen_registers.py) and the bead graph (gen_beads.py).
     Milestones come from the "**Exit gates.**" blocks of §40; the kill each gate arms and the §40 kill lists
     (GEN:KILLS-M0…M4) come from ARMS. Rewrite raw claim ids (P02-C08) to ledger ids (C062) from MOR_CLAIMS.jsonl.
     From beads.tsv it computes each bead's milestone (the earliest exit bead of §40.1 it sits under), the §41.1
     per-milestone bead counts and the §41.2 critical path (GEN:CRITPATH, by planning/repro/critical_path.py's rule).
     Bead rows are printed tersely: consecutive dependencies as a range (BD-470…BD-498) and without the clauses the
     §42 preamble states once for every close (BOILER).
  5. Check that no marker is unfilled, that no PART-REGISTERS or SPINE-CONFLICT text remains, that section numbers
     increase, that gen_registers.py reports no problems, that ARMS covers every registered kill with registered
     gates, and that every cited `registries/*.toml` path has an Appendix H.1 row. Warn (exit unchanged) on beads
     under no milestone exit bead and on OPEN rows that register no default.
Exit 8 on any failure (spine exit 8 = verification failure); exit 2 on a usage error. Writers' files are inputs
only; this never edits them.
"""
import re
import subprocess
import sys
import textwrap
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PARTS = ROOT / "planning" / "plan_parts"
BEADS = ROOT / "planning" / "beads"
TOOLS = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import gen_registers  # noqa: E402  (our own module in this directory)

TITLE = "# COMPREHENSIVE PLAN FOR FRANKENFORESTRY"
# Soft caps (warnings only). Lead ruling 2026-11-28 (R2): the cap applies to the plan without §42, because the bead
# table grows with mandated done_when outcomes (R2_RULES §1) and is converted to `br` beads verbatim. Prose is frozen
# at its post-R2 size (≈ 916 KB), so R3/R4 integrations replace text rather than append it. franken_mining's plan is
# 9,496 lines / 830 KB. §42 is bounded per row instead: a done_when over BEAD_DONE_WHEN_CAP characters is flagged.
SIZE_CAP_LINES = 11_000
SIZE_CAP_BYTES = 1_000_000   # R3_RULES §2: raised for round 3; justification and self-containment outrank size
BEAD_DONE_WHEN_CAP = 800
BEAD_TABLE_HEAD = "## 42. Bead table"
ALIASES = {
    "GATE-GYM-RESTORE-01": "Alias of GATE-CAL-01: one run, one record",
    "GATE-GYM-NULL-01": "Alias of GATE-CAL-02: one run, one record",
    "GATE-GROW-FAMILY-01": "Retired; replaced by GATE-GROW-SKILL-01",
}
# Kill -> (what arms it, the milestone closes that check it). A gate id here is the gate whose failure fires the kill;
# "count:", "date:", "test:", "event:" and "BET-" name a non-gate trigger. Owning parts' §37 rows give the fallback.
ARMS = {
    "KILL-DATA-01": ("GATE-WEDGE-01", "M0 M1; on release"), "KILL-GROW-LIFT": ("GATE-GROW-ORACLE-01", "M0"),
    "KILL-SUB-RUNTIME": ("GATE-SUB-01", "M0"), "KILL-SUB-FSQL": ("GATE-INT-FSQL-02", "M0"),
    "KILL-FCST-2": ("test: WA DNR/BCTS pre-sale information", "M0"),
    "KILL-DATA-03": ("event: licence change or re-identification; GATE-DATA-01, GATE-LEAK-01", "M0 M1 M2 M3 M4; continuous"),
    "KILL-GYM-SEAL": ("GATE-SEAL-01", "M0 M1 M2 M3 M4"),
    "KILL-LEDGER-1": ("GATE-LEDGER-01", "M0 M1"), "KILL-DET-1": ("GATE-DET-01", "M1"),
    "KILL-CAL-1": ("count: control-replay false alarms", "M1"), "KILL-CLAIM-1": ("GATE-AGENT-01", "M1 M3"),
    "KILL-UNIT-1": ("GATE-AGENT-01", "M1 M3"), "KILL-SURF-ERGO": ("GATE-AGENT-01", "M1 M3"),
    "KILL-GROW-FAMILY": ("GATE-GROW-SKILL-01", "M1"), "KILL-FF-GROWTH": ("GATE-GROW-NULL-01", "M1"),
    "KILL-REG-LEGAL": ("GATE-REG-LEGAL-01", "M1"), "KILL-MKT-1": ("GATE-MKT-03", "M1"),
    "KILL-GYM-FAM": ("GATE-GYM-FAM-01", "M1 M2"), "KILL-GYM-1": ("test: oracle vs best schedule", "M1"),  # GYM-FAM M1 M2: B3D-WP-07b-04
    "KILL-GYM-2": ("test: regret SD on the KA battery", "M1"), "KILL-GYM-4": ("BET-GYM-1", "M1"),
    "KILL-GYM-5": ("test: league seed reproducibility", "M1"),
    "KILL-GYM-6": ("test: growth-member distinctness", "M1"),
    "KILL-GROW-COST": ("GATE-GROW-COST-01a, GATE-GYM-COST-01", "M0 M1 M2"),
    "KILL-GEO-1": ("date: GATE-GEO-01, GATE-GEO-02, GATE-GEO-03, GATE-LB-04 by month 9", "M2 (month 9)"),
    "KILL-GROW-CONTRAST": ("GATE-GROW-CONTRAST-01", "M2"), "KILL-SCHED-CHECK": ("GATE-SCHED-CHECK-01", "M2"),
    "KILL-SCHED-SOLVE": ("GATE-SCHED-SOLVE-01", "M2"), "KILL-DEC-1": ("GATE-DEC-01", "M2"),
    "KILL-OBL-1": ("GATE-OBL-03", "M2"), "KILL-RISK-BACKBONE": ("GATE-RISK-BACKBONE-01", "M2"),
    "KILL-VALUE-1": ("GATE-VALUE-01 futility", "M2"), "KILL-WOOD-2": ("test: top-down logging-cost check", "M2"),
    "KILL-GYM-3": ("GATE-GYM-COST-01, BET-GYM-5", "M2"),
    "KILL-GYM-7": ("GATE-GYM-PX-01 after a fix; GATE-GYM-POSCTL-01", "M1 M2"),
    "KILL-AUTH-DEVIATE": ("count: re-ratifications/month; BET-AUTH-2", "M2"),
    "KILL-SUB-CLOSURES": ("count: crossings, CI time", "M2"), "KILL-SUB-CARDS": ("GATE-CARD-01b", "M2"),
    "KILL-SUB-WORKER": ("GATE-WORKER-01", "M2"),
    "KILL-DATA-02": ("event: FIADB halt or lag > 24 months, OPEN-DATA-7", "M2 M3 M4"),
    "KILL-MILL-1": ("GATE-MILL-02", "M3"), "KILL-MILL-2": ("test: public FS-3 mill bounds", "M3"),
    "KILL-WOOD-1": ("test: DP bucking vs sort table", "M3"), "KILL-AUTH-RATIFY": ("GATE-REVIEW-01", "M3"),
    "KILL-AUTH-DECOMP": ("BET-AUTH-3", "M3"), "KILL-CARB-CFBRANCH": ("GATE-CARB-02", "M3"),
    "KILL-CARB-RENDER": ("GATE-CARB-01", "M3"),
    "KILL-RISK-PHYS": ("test: pre-registered contrast table", "M3"),
    "KILL-OPEX-1": ("GATE-OPEX-01", "M3"),
    "KILL-FCST-1": ("GATE-FCST-03, GATE-LIVE-01", "M4"), "KILL-FA-BRIDGE": ("GATE-FA-01", "M4"),
    "KILL-AUTH-MANDATE": ("date: no promotion in 12 months", "M4"), "KILL-VAL-1": ("count: matched comps", "M4"),
    "KILL-FIELD-1": ("date: tenant field data by M4", "M4"),
}
GATE_RX = r"GATE-[A-Z0-9]+(?:-[A-Za-z0-9]+)*"
SUB_BLOCKS = ("Sub-blocks: 201–249 Part II (§7–§12) and 250–299 the P5B data lane (§33, App. F); "
              "501–514 the P3C FA bridge (§25), 515–549 and 560–599 P5A (substrate, worker, oracles, MCP "
              "transport), and 550–559 P5B, where only 553 is live and the rest are retired.")
FA_REGISTRIES = {"exit_codes", "rounding_laws"}   # franken_accounting's own files (App. H.1); sod_policy is ours too
PART_HEADS = {
    "P2": "# PART II — THE EPISTEMIC CORE",
    "P3A": "# PART III — THE FOREST END TO END",
    "P4": "# PART IV — THE GYM, AGENCY AND THE AGENT SURFACE",
    "P5A": "# PART V — SUBSTRATE, SUITE, FRANKENSIM AND DATA",
    "P7": "# PART VII — MILESTONES, WORK PACKAGES AND BEADS",
}


def body(name):
    lines = (PARTS / f"{name}.md").read_text(encoding="utf-8").split("\n")
    if not lines[0].startswith("# "):
        first = next(i for i, l in enumerate(lines) if l.startswith("## "))
        lines = lines[first:]
    out, inside = [], False
    for l in lines:
        if l.strip().startswith("```PART-REGISTERS"):
            inside = True
            continue
        if inside:
            if l.strip().startswith("```"):
                inside = False
            continue
        out.append(l)
    while out and not out[-1].strip():
        out.pop()
    return "\n".join(out)


def split_at(text, pattern):
    m = re.search(pattern, text, flags=re.M)
    if not m:
        raise SystemExit(f"split pattern not found: {pattern}")
    return text[: m.start()].rstrip(), text[m.start():].rstrip()


def esc(s):
    return s.replace("|", "/").strip()


def first_clause(s, n=60):
    """§0.6 index text: the statement up to its first "; " when that fits n characters, else cut at a word."""
    s = s.strip()
    head = s.split("; ")[0]
    if len(s) <= n + 6:
        return s
    if len(head) <= n:
        return head if head == s else head + " …"
    cut = s[:n].rsplit(" ", 1)[0].rstrip(" ,;:(—")
    return cut + " …"


def sec(ref):
    """Section column of a generated table: bare numbers under a "§" header, so "§13.8" and "13.8" agree."""
    return re.sub(r"§\s*(?=\d)", "", ref)


def wrap(text):
    return textwrap.fill(text, 118, break_on_hyphens=False, break_long_words=False)


def table(header, rows):
    out = ["| " + " | ".join(header) + " |", "|" + "---|" * len(header)]
    out += ["| " + " | ".join(esc(c) for c in r) + " |" for r in rows]
    return "\n".join(out)


def milestones_by_gate(p7):
    """Gate -> milestones whose "**Exit gates.**" block (up to the next bold paragraph) names it."""
    found = defaultdict(list)
    for m in re.finditer(r"^### 40\.\d (M\d)\b(.*?)(?=^### 40\.\d|^## 41)", p7, flags=re.M | re.S):
        ex = re.search(r"^\*\*Exit gates\.\*\*(.*?)(?=^\*\*|\Z)", m.group(2), flags=re.M | re.S)
        for g in re.findall(GATE_RX, ex.group(1) if ex else ""):
            if m.group(1) not in found[g]:
                found[g].append(m.group(1))
    return found


def kills_for(gid):
    return [k for k, (arm, _) in ARMS.items() if gid in re.findall(GATE_RX, arm)]


def arms_problems(rows):
    ids = {r[2] for r in rows}
    errs = [f"ARMS: {k} has no entry" for k in sorted(i for i in ids if i.startswith("KILL-") and i not in ARMS)]
    errs += [f"ARMS: {k} is not a registered kill" for k in ARMS if k not in ids]
    return errs + [f"ARMS: {k} cites unregistered {g}" for k, (a, _) in ARMS.items()
                   for g in re.findall(GATE_RX + r"|BET-[A-Z0-9-]*\d", a) if g not in ids]


def registry_problems(doc):
    h1 = doc[doc.find("### H.1"):doc.find("### H.2")]
    listed = set(re.findall(r"^\| `registries/(\w+)\.toml`", h1, flags=re.M))
    cited = set(re.findall(r"(?<!franken_accounting/)registries/(\w+)\.toml", doc)) - FA_REGISTRIES
    return [f"registry registries/{r}.toml cited but not in Appendix H.1" for r in sorted(cited - listed)]


def id_ranges(ids):
    """ADR-LB-01, ADR-LB-02, ADR-LB-03 -> ADR-LB-01…03 (same prefix, three or more consecutive numbers)."""
    parsed = []
    for x in ids:
        m = re.match(r"^(.*-)(\d+)$", x)
        parsed.append((m.group(1), int(m.group(2)), len(m.group(2))) if m else (x, None, 0))
    out, i = [], 0
    while i < len(parsed):
        p, n, w = parsed[i]
        j = i
        while n is not None and j + 1 < len(parsed) and parsed[j + 1][0] == p and parsed[j + 1][1] == parsed[j][1] + 1:
            j += 1
        if n is not None and j - i >= 2:
            out.append(f"{p}{n:0{w}d}…{parsed[j][1]:0{w}d}")
        else:
            out += ids[i:j + 1]
        i = j + 1
    return out


def ids_by_section(rows):
    """R4 compact index (DEDUP_R4 T1/T2): ids under their owning §; the owning section states each in full."""
    d = {}
    for r in rows:
        d.setdefault(sec(r[4]), []).append(r[2])
    return wrap("; ".join(f"§{k} {', '.join(id_ranges(v))}" for k, v in d.items()) + ".")


def generated(rows, p7):
    fam = lambda rx: [r for r in rows if re.match(rx, r[2])]
    gates, kills = fam(r"^GATE-"), fam(r"^KILL-")
    ms = milestones_by_gate(p7)
    def note(gid, text):  # the alias note follows the statement unless the statement already says it
        a = ALIASES.get(gid, "")
        return text if not a or a.split(":")[0].split(";")[0].lower() in text.lower() else f"{text} ({a})"
    g_rows = [(gid, note(gid, text), ", ".join(ms.get(gid, [])) or "—", sec(ref), ", ".join(kills_for(gid)) or "—")
              for _, _, gid, text, ref in gates]
    known = {r[2] for r in kills}
    # R4 (DEDUP_R4 T3): each milestone points at §37's "Checked at" column instead of reprinting ARMS.
    per_m = {f"GEN:KILLS-{mm}": f'§37 lists them (column "Checked at" = {mm}).'
             for mm in ("M0", "M1", "M2", "M3", "M4")}
    ref_rows = []
    for _, _, rid, text, ref in sorted(fam(r"^FFOREST-REF-"), key=lambda r: r[2]):
        em = re.search(r"\(\s*exit\s*([0-9][^)]*)\)", text) or re.search(r"\(\s*(\d)\s*\)", text)
        name = re.sub(r"\s*\(\s*(?:exit\s*)?\d[^)]*\)\s*$", "", text).strip()
        ref_rows.append((rid, name, em.group(1) if em else "?", sec(ref)))
    blocks = wrap("Blocks (spine §S10): " + "; ".join(f"{b[0]}–{b[1]} {b[2]}" for b in gen_registers.BLOCKS) + ". "
                  + SUB_BLOCKS)
    three = lambda rx: [(r[2], r[3], sec(r[4])) for r in fam(rx)]
    # Tombstone rows (Retired, Closed, Moved, Alias) are not open items, so §39.3 does not index them (R6 A12).
    live_open = [r for r in fam(r"^OPEN-") if not re.match(r"^(Alias|Retired|Closed|Moved)\b", r[3], flags=re.I)]
    return {
        "GEN:ADR": ids_by_section(fam(r"^ADR-")),
        "GEN:GATES": table(["Gate", "Threshold / statement", "Milestone", "Arithmetic in §", "Arms kill"], g_rows),
        "GEN:KILLS": table(["Kill", "Trigger → fallback", "Checked at", "§"],
                           [(r[2], r[3], ARMS.get(r[2], ("", "—"))[1], sec(r[4])) for r in kills]),
        "GEN:OPEN": ids_by_section(live_open),
        "GEN:FMT": table(["Format / registry", "What it persists", "§"], three(r"^FMT-")),
        "GEN:REFUSALS": table(["Code", "Name and condition", "Exit", "§"], ref_rows) + "\n\n" + blocks,
        **per_m,
    }


# Clauses every close needs, stated once in the §42 preamble. A row's own evidence stays: "unit tests pass,
# including …" and "an e2e script … runs X" are kept; only the bare clause goes.
BOILER = [
    r"[;,] (?:a |the )?`?GateMeasurementRecord`? (?:is )?saved(?: with (?:command repro and )?Cargo\.lock SHA-256)?"
    r"(?: in docs/delivery/)?(?=[.;]|$)",
    r"[;,] (?:Both|both) GateMeasurementRecords saved in docs/delivery/(?=[.;]|$)",
    r"(?:^|(?<=[.;] ))(?:Both )?GateMeasurementRecords? saved(?: with (?:command repro and )?Cargo\.lock SHA-256)?"
    r"(?: in docs/delivery/)?\.(?: |$)",
    r"[;,] (?:all )?unit tests pass(?=[.;]|$)",
    r"[;,] unit tests and (?:an )?e2e script with structured logs pass(?=[.;]|$)",
    r"[;,] (?:an )?e2e script with structured logs(?: passes)?(?=[.;]|$)",
    r"[;,] `xtask check-close-reasons` passes over every (?:WP-\d\d bead close|bead it depends on)(?=[.;]|$)",
]


def terse_done(s):
    for rx in BOILER:
        s = re.sub(rx, "", s)
    return re.sub(r";\s*\.", ".", s).rstrip()


def dep_ranges(deps):
    """Consecutive ids in a dependency list print as one range: BD-470, BD-471, BD-472 → BD-470…BD-472."""
    out, i, nums = [], 0, [int(d[3:]) for d in deps]
    while i < len(nums):
        j = i
        while j + 1 < len(nums) and nums[j + 1] == nums[j] + 1:
            j += 1
        out += [f"BD-{nums[i]:03d}…BD-{nums[j]:03d}"] if j - i >= 2 else [f"BD-{n:03d}" for n in nums[i:j + 1]]
        i = j + 1
    return ", ".join(out)


EXIT_BEADS_RX = r"(BD-\d{3}) closes M0, (BD-\d{3}) M1, (BD-\d{3}) M2, (BD-\d{3}) M3\s+and\s+(BD-\d{3})\s+M4"
MILESTONE_DAY = {"M0": 91, "M1": 182, "M2": 365, "M3": 547, "M4": 730}   # §40.1 calendar, as critical_path.py


def load_beads():
    import csv
    with open(BEADS / "beads.tsv", newline="", encoding="utf-8") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    for r in rows:
        r["deps"] = [d.strip() for d in r["depends"].split(",") if d.strip() not in ("", "-")]
    return {r["id"]: r for r in rows}


def bead_milestones(byid, p7):
    """Bead -> the earliest milestone whose exit bead (§40.1) it sits under, or None; and the exit beads."""
    m = re.search(EXIT_BEADS_RX, p7)
    if not m:
        return {}, {}
    exits = dict(zip(("M0", "M1", "M2", "M3", "M4"), m.groups()))
    under = {}
    for ms, root in exits.items():
        seen, stack = {root}, [root]
        while stack:
            x = stack.pop()
            for d in byid.get(x, {"deps": []})["deps"]:
                if d not in seen:
                    seen.add(d)
                    stack.append(d)
        under[ms] = seen
    return {b: next((ms for ms in exits if b in under[ms]), None) for b in byid}, exits


def longest_chains(byid):
    """Longest chain (by beads) ending at each bead; gen_beads.py has already rejected cycles."""
    memo = {}
    for root in byid:
        stack = [(root, False)]
        while stack:
            x, ready = stack.pop()
            if x in memo:
                continue
            ds = [d for d in byid[x]["deps"] if d in byid]
            if ready:
                memo[x] = max((memo[d] for d in ds), key=len, default=()) + (x,)
            else:
                stack.append((x, True))
                stack += [(d, False) for d in ds if d not in memo]
    return memo


def critical_path(byid, exits):
    """The §41.2 line, by planning/repro/critical_path.py's rule: work beads exclude exit and aggregate beads."""
    agg = {b for b, r in byid.items() if re.match(r"(WP-\d\d|M\d) exit\b", r["title"]) or "M0 freeze" in r["title"]}
    memo = longest_chains(byid)
    work = lambda c: sum(1 for x in c if x not in agg)
    parts = []
    for ms, b in exits.items():
        w, day = work(memo[b]), MILESTONE_DAY[ms]
        late = f"; day {day} needs ≤ {day / w:.2f} per bead" if 3 * w > day else ""
        parts.append(f"{ms} {w} (day {3 * w}{late})")
    wps = []
    for x in memo[exits["M0"]]:
        if not wps or wps[-1] != byid[x]["wp"]:
            wps.append(byid[x]["wp"])
    return wrap(f"Longest chains in work beads (exit and aggregate beads excluded), and the day each closes at 3 "
                f"agent-days per bead: {', '.join(parts)}. This excludes unlock waits, calendar evidence and resource "
                f"queues. The M0 chain runs {' → '.join(wps)}; BD-030 (`fforest-core::ids`) is about day "
                f"{3 * work(memo['BD-030'])} on that work-only model.")


def bead_sections(wp_table, bead_tables, byid, p7):
    """§41.1 per-milestone counts from exit ancestry and a short chain line; terse §42 rows; the §41.2 line."""
    ms, exits = bead_milestones(byid, p7)
    if not exits:
        return wp_table, bead_tables, ["P7 §40.1: the sentence 'BD-nnn closes M0, … M4' was not found"], ""
    cnt = defaultdict(lambda: defaultdict(int))
    for b, r in byid.items():
        cnt[r["wp"]][ms[b] or "none"] += 1
    out = []
    for line in wp_table.split("\n"):
        line = line.replace("| WP | Title | Milestone |", "| WP | Title | Beads by milestone (exit ancestry) |")
        m = re.match(r"^\| (WP-\d\d) \| (.*?) \| [^|]* \| (.*) \| (\d+) \|$", line)
        if m:
            c = cnt[m.group(1)]
            per = " · ".join(f"{k} {c[k]}" for k in ("M0", "M1", "M2", "M3", "M4", "none") if c.get(k))
            line = f"| {m.group(1)} | {m.group(2)} | {per} | {m.group(3)} | {m.group(4)} |"
        m = re.match(r"^- Longest dependency chain: (\d+) beads: (BD-\d{3}) → .* → (BD-\d{3})\.$", line)
        if m:
            line = (f"- Longest dependency chain: {m.group(1)} beads, {m.group(2)} → … → {m.group(3)} "
                    f"(`python3 -I planning/repro/critical_path.py` prints it).")
        out.append(line)
    none = sorted(b for b in byid if ms[b] is None)
    if none:
        k = next((i for i, l in enumerate(out) if l.startswith("- Root beads")), len(out) - 1)
        out.insert(k + 1, f"- Under no milestone exit bead (\"none\" below): {', '.join(none)}.")
    rows = []
    for line in bead_tables.split("\n"):
        m = re.match(r"^\| (BD-\d{3}) \| ", line)
        if m and m.group(1) in byid:
            b = byid[m.group(1)]
            dep = dep_ranges(b["deps"]) or "—"
            line = f"| {b['id']} | {esc(b['title'])} | {dep} | {esc(terse_done(b['done_when']))} |"
        rows.append(line)
    warn = [f"{len(none)} beads under no milestone exit bead: {', '.join(none)}"] if none else []
    return "\n".join(out), "\n".join(rows), warn, critical_path(byid, exits)


def beads_md():
    a = subprocess.run([sys.executable, "-I", str(BEADS / "assemble_beads.py"), str(BEADS)], capture_output=True,
                       text=True)
    if a.returncode != 0:
        return None, None, a.stderr.strip() or a.stdout.strip()
    r = subprocess.run([sys.executable, "-I", str(BEADS / "gen_beads.py"), str(BEADS)], capture_output=True,
                       text=True)
    if r.returncode != 0:
        return None, None, r.stderr.strip()
    head, _, rest = r.stdout.partition("\n### ")
    return head.strip(), ("### " + rest).strip() if rest else "", None


RAW_CLAIM = re.compile(r"(?:MOR )?\b(P0[0-9])[- ](C[0-9]{2})\b")


def canonical_claim_ids(doc):
    """Rewrite raw MOR pass-claim citations (P02-C08, "MOR P01 C14") to canonical ledger ids (C062).

    The design investigation's canonical ledger is MOR_CLAIMS.jsonl; each record lists the raw ids it came from in
    source_claim_ids. A raw id that maps to several canonical claims becomes "C014/C064". An unmapped raw id is a
    problem: the plan would cite a claim that no audit graded.
    """
    import json
    ledger = ROOT / "MOR_CLAIMS.jsonl"
    if not ledger.exists():
        return doc, ["MOR ledger missing: MOR_CLAIMS.jsonl"]
    m = defaultdict(list)
    for line in ledger.read_text(encoding="utf-8").splitlines():
        if line.strip():
            c = json.loads(line)
            for s in c.get("source_claim_ids", []):
                m[s].append(c["claim_id"])
    missing = set()

    def sub(mm):
        key = f"{mm.group(1)}-{mm.group(2)}"
        if key not in m:
            missing.add(key)
            return mm.group(0)
        return "/".join(sorted(m[key]))

    doc = RAW_CLAIM.sub(sub, doc)
    return doc, [f"unmapped MOR claim id {k}" for k in sorted(missing)]


def parse_args(argv):
    """--out FILE and --check only; --help prints the usage; anything else is a usage error (exit 2)."""
    opts, i = {"out": None, "check": False}, 0
    while i < len(argv):
        x = argv[i]
        if x in ("-h", "--help"):
            print(__doc__.strip())
            return None, 0
        if x == "--check":
            opts["check"] = True
        elif x == "--out" and i + 1 < len(argv) and not argv[i + 1].startswith("--"):
            opts["out"] = Path(argv[i + 1])
            i += 1
        elif x.startswith("--out="):
            opts["out"] = Path(x[len("--out="):])
        else:
            what = "--out needs a FILE" if x == "--out" else f"unknown argument {x!r}"
            print(f"usage error: {what}\nusage: python3 -I planning/tools/assemble_plan.py [--out FILE] [--check] "
                  f"[--help]", file=sys.stderr)
            return None, 2
        i += 1
    return opts, None


def main(argv):
    opts, code = parse_args(argv[1:])
    if opts is None:
        return code
    out_path = opts["out"] or ROOT / "COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md"
    p3b_main, p3b_26 = split_at(body("P3B"), r"^## 26\.")
    p5b_33, p5b_app = split_at(body("P5B"), r"^## Appendix E")
    p5a_main, p5a_34 = split_at(body("P5A"), r"^## 34\.")
    p7 = body("P7_lead")
    seq = [body("P01_lead"), PART_HEADS["P2"], body("P2"), PART_HEADS["P3A"], body("P3A"), p3b_main, body("P3C"),
           p3b_26, PART_HEADS["P4"], body("P4"), PART_HEADS["P5A"], p5a_main, p5b_33, p5a_34, body("P6_lead"), p7,
           "# APPENDICES", body("PA_appendixA_lead"), body("PB_appendixB_lead")]
    seq += [body(o) for o in ("PC_appendixC_lead", "PD_appendixD_lead") if (PARTS / f"{o}.md").exists()]
    seq += [p5b_app, body("PG_glossary_lead")]
    seq += [body(o) for o in ("PH_appendixH_lead", "PI_appendixI_lead") if (PARTS / f"{o}.md").exists()]
    doc = "\n\n".join(s.strip() for s in seq) + "\n"
    rows, _ = gen_registers.collect(PARTS)
    gen = generated(rows, p7)
    wp_table, bead_tables, bead_err = beads_md()
    warns = []
    if wp_table is not None:
        wp_table, bead_tables, w, gen["GEN:CRITPATH"] = bead_sections(wp_table, bead_tables, load_beads(), p7)
        warns += w
    gen["GEN:WP-TABLE"] = wp_table or f"(bead graph not generated: {bead_err})"
    gen["GEN:BEADS"] = bead_tables or "(bead tables not generated)"
    gen.setdefault("GEN:CRITPATH", "(critical path not generated)")
    for k, v in gen.items():
        doc = doc.replace(f"<!-- {k} -->", v)
    doc, mor_errs = canonical_claim_ids(doc)
    chk = subprocess.run([sys.executable, "-I", str(TOOLS / "gen_registers.py"), str(PARTS), "--out", "/dev/null"],
                         capture_output=True, text=True)
    errs = [f"register: {l.strip()}" for l in chk.stdout.splitlines() if l.startswith("  ")]
    errs += [f"unfilled marker {m}" for m in re.findall(r"<!-- (GEN:[A-Z0-9-]+) -->", doc)]
    errs += mor_errs + arms_problems(rows) + registry_problems(doc)
    if bead_err:
        errs.append("beads: " + bead_err.splitlines()[0])
    for bad in ("```PART-REGISTERS", "SPINE-CONFLICT"):
        if bad in doc:
            errs.append(f"leftover text: {bad}")
    last = 0
    for m in re.finditer(r"^## (\d+)\. ", doc, flags=re.M):
        n = int(m.group(1))
        if n <= last:
            errs.append(f"section number out of order: §{n} after §{last}")
        last = n
    nodef = [r[2] for r in rows if r[2].startswith("OPEN-") and not re.search(r"\bdefaults?\b", r[3], flags=re.I)]
    if nodef:
        warns.append(f"{len(nodef)} OPEN rows register no default (§39.1 asks for one), e.g. {', '.join(nodef[:4])}")
    if not opts["check"]:
        out_path.write_text(TITLE + "\n\n" + doc, encoding="utf-8")
    print(f"plan lines={doc.count(chr(10)) + 3} -> {'(check only)' if opts['check'] else out_path}")
    nbytes = len(doc.encode("utf-8"))
    i42 = doc.find("\n" + BEAD_TABLE_HEAD)
    j42 = doc.find("\n## ", i42 + 1) if i42 >= 0 else -1
    bead_part = doc[i42:j42 if j42 >= 0 else len(doc)] if i42 >= 0 else ""
    prose = doc.replace(bead_part, "", 1) if bead_part else doc
    pbytes, plines = len(prose.encode("utf-8")), prose.count("\n")
    print(f"size: {nbytes:,} bytes total; prose without §42 {plines:,} lines, {pbytes:,} bytes; "
          f"§42 {len(bead_part.encode('utf-8')):,} bytes")
    if plines > SIZE_CAP_LINES or pbytes > SIZE_CAP_BYTES:
        print(f"size warning: prose {plines:,} lines, {pbytes:,} bytes; caps {SIZE_CAP_LINES:,} lines and "
              f"{SIZE_CAP_BYTES:,} bytes (review integrations replace text, they do not append it)")
    try:
        import csv as _csv
        with open(ROOT / "planning" / "beads" / "beads.tsv", newline="", encoding="utf-8") as f:
            long_dw = [r["id"] for r in _csv.DictReader(f, delimiter="\t")
                       if len(r.get("done_when") or "") > BEAD_DONE_WHEN_CAP]
    except OSError:
        long_dw = []
    if long_dw:
        warns.append(f"{len(long_dw)} bead done_when fields exceed {BEAD_DONE_WHEN_CAP} chars, e.g. {', '.join(long_dw[:5])}")
    for w in warns:
        print("warning: " + w)
    print(f"problems={len(errs)}")
    for e in errs:
        print("  " + e)
    return 8 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
