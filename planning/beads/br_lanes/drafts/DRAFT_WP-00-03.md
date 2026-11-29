# DRAFT WP-00-03: B3 decisions for WP-00 and WP-03

This file joins `DRAFT_WP-00.md` and `DRAFT_WP-03.md`, and `DRAFT_WP-00-03.tsv` holds the rows of `DRAFT_WP-00.tsv` then `DRAFT_WP-03.tsv`, unchanged. The per-lane files are the ones MO_B3_DECIDER names; all five are generated from the same rows. The shared apply files are `EDITS_WP-00-03.tsv`, `PATCHES_WP-00-03.tsv` and `ROUTE_WP-00-03.tsv`.

## DRAFT WP-00: B3 decisions

Lane WP-00 covers CI, xtask, registries and the guard: beads BD-001 to BD-029, plus BD-626 and BD-627. The inputs were:
- `B3_DECISIONS_WP-00.tsv` (35 requests);
- `B3_WP-00.md`;
- the WP-00 context pack;
- `plan_final.md`;
- the live `plan_parts/` and `beads.tsv`, which already include the accepted WP-01, LEAD-01, WP-02 and LEAD-02
  decisions (registered in `B3_DECISIONS.md`).

`DRAFT_WP-00.tsv` has one row per request. WP-03 is drafted alongside it in `DRAFT_WP-03.tsv`/`.md`. The two drafts were
reconciled with each other and share one set of apply files.

### Applying the rows

- `EDITS_WP-00-03.tsv` (req_id, part, old, new) lists every primary and companion plan edit of both drafts, WP-00
  rows first. `verify_apply.py` checks every `old`:
  - it occurs exactly once in the live part when the edits are applied in file order, and in reverse order;
  - it still does so after the nine `EDITS_WP-02.tsv` edits whose old text is still live are applied first;
  - no two edits overlap, counting WP-02's edits as well.
- `PATCHES_WP-00-03.tsv` (id, field, old, new, reason) holds the done_when, title and `depends+` changes. Each `old`
  occurs once in the live `beads.tsv` field, both on its own and after `PATCHES_WP-02.tsv`. The patched dependency
  graph has no cycle.
- `ROUTE_WP-00-03.tsv` (bead, req_id, change) holds the per-bead changes to elaborated text. A change that ends
  "[done_when/title text: PATCHES_WP-00-03.tsv]" also has a patch.
- done_when and title changes go through `lead_patches.tsv`, because §42's table is generated from `beads.tsv`.
- In the decision column, companion edits appear as «old» → «new».

### Lead-flagged rows

- **00-01 (FF-AS-00 and 515).** Lane option (c). The 515 arm "main lacks its required exact id" switches on from the
  FF-AS-00 row's own `admitted` state, so the clean WP-00 tree passes. The §30.6 "Admitted" cell edit
  (`M0 WP-02 (BD-077)`) is B3D-WP-02a-18's in DRAFT_WP-02, and this draft does not repeat it.
- **00-22 (no enforcement for the receipt-only default branch).**
  - Where the branch lives: §28.17's agent-unwritable Git remote, which §28.17 and OPEN-AUTH-10 already require at
    M0.
  - Enforcement: the remote's `pre-receive` hook runs `xtask ci verify-receipt` and refuses 240.
  - Receipt: the receipt is FMT-CIRECEIPT-1, stored as a git note under `refs/notes/fforest-ci`, so it never enters
    the tree it certifies.
  - Hosts: `registries/hosts.toml`.
  - Step order and exit: the step order is written into §31.10, and the run exits with the exit of its first
    failing step.
- **00-23 (nothing wires check-artifacts, the card-convention check or `xtask schedule` into `xtask ci`).** The fix
  is `BD-021 depends+ BD-626` and `BD-021 depends+ BD-022`. cp.py shows that this changes no chain, while the
  lane's BD-626 → BD-021 would add one bead to every milestone chain (M0 39 → 40). `xtask schedule` is a forecast
  report, not a ci step.
- **Command names.** The lane's proposed names are adopted and written into the §31.10 order:
  - `xtask check-stack` (BD-010);
  - `xtask check-deny` (BD-014);
  - `xtask check-crossings` and `xtask check-formats` (BD-016);
  - `xtask check-verbs --static` (BD-018);
  - `xtask planted` (BD-020).
- **Consistency with WP-01.**
  - Rows 00-07, 03-04 and 03-23 apply B3D-WP-01a-13's refusal-field split: BD-006 seeds code, name, exit, owner and
    the retired pointer, and the owner bead completes the rest.
  - New derive_key contexts follow the WP-01 rule, for example `FMT-DRIFT-1/probe` and `FMT-BOOTCHAIN-1/receipt`.
  - Row 00-09 moves 157–159 into the P3A block. Its edit stops before ADR-GUARD-02's "(live: …)" list, which
    B3D-WP-01b-07 and B3D-WP-02a-03 edit.

### Lead items outside the request rows

- **B3D-WP-02b-11 (BD-007 seeds every §36 gate row at commit 1) is followed, but it may be wrong.** Row 00-13 is
  "Same as B3D-WP-02b-11", which the lead accepted in batch WP-02. Two problems with it:
  - Seeding every gate's FMT-GATE-1 row at commit 1 means BD-007 must write a claim, and an alpha and operating curve
    where they apply, for gates whose claim the plan never states. That covers most §36 gates, including the four DATA
    and FSQL gates in B3D-WP-03-51. BD-007 is early on the M0 chain, so it would either wait on later decisions or
    invent values.
  - Its "each run bead freezes … argv" has nothing to attach to, because GateDef has no argv field. Under row 00-12 the
    argv is recorded only in the gate record.

  Suggested re-ruling, for the lead: BD-007 seeds only the rows whose fields the plan states, and each
  other gate's run bead writes its row before its first run. Row 00-14's two-way gates.toml/§36 comparison would then
  run over the registered rows.
- **BD-027 could not reach the gate recorder.** GATE-SUB-02's "provisional gate record" (BD-027) is written by
  `xtask gate record` (BD-007), but BD-027 → BD-019 → {BD-010, BD-018} never reaches BD-007. Row 00-21 adds
  `BD-027 depends+ BD-007`. The edge stays inside WP-00 and changes no chain (cp.py, together with every other edge in
  both drafts).
- **P-4 wording.** P-4 says formats "live in S0/K", but the plan homes FMT-LEDGER-1 and FMT-CAS-1 in S1
  `fforest-ledger` (plan:2005) and FMT-STACK-1 in xtask (plan:10165). Row 00-18 therefore enforces only 520's
  registered sibling-type trigger and tests no placement. The P-4 sentence should be reworded to "each FMT id has one
  owning type"; this draft does not edit it.
- **An extra FF-SIM-00 Lift row.** Row 00-31 adds an (FF-SIM-00, Lift, ingest) FMT-STACK-1 row for L-05, which the
  lane's row list missed.

### New ids in this draft

| Id | Row | What it is |
|---|---|---|
| FMT-VERBPLACE-1 | 00-05 | generated verb placement manifest, `fforest-cli/src/verbs/placement.toml` |
| L-08 | 00-11 | xtask's own BLAKE3 copy (`xtask::blake3`), with L-01's transform |
| FMT-CROSS-1 | 00-18 | `registries/crossings.toml`, the INV-SUB-1 crossing rows |
| FMT-DRIFT-1 | 00-21 | quarterly drift record, `docs/delivery/drift/<quarter>/<probe hex>.json` |
| FMT-CIRECEIPT-1 | 00-22 | `xtask ci` NDJSON run receipt, a git note under `refs/notes/fforest-ci` |
| `registries/hosts.toml` | 00-22 | owner-set host rows (id, kind, os, arch) |
| `registries/schedule.toml` | 00-27 | owner-set schedule constants (BD-627) |
| FMT-LAYERGRAPH-1 | 00-30 | `check-layers --graph` resolved graph (P-8 JSON) |

### Counts by scope

| Scope | Rows |
|---|---|
| answered | 0 |
| bead-only | 14 |
| plan+beads | 21 |
| undecided | 0 |
| total | 35 |

Rows that reuse an accepted decision ("Same as", counted under their scope above): B3D-WP-00-07 (B3D-WP-01a-13), B3D-WP-00-13 (B3D-WP-02b-11).

This lane contributes 40 plan edits (primary and companion), 46 bead patches and 115 route rows to the shared apply files.

### plan+beads items, ranked by beads unblocked

"Beads" counts the distinct bead ids the row changes (beads_changed and routes).

| Rank | Request | Parts | Beads | Edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-00-19 | P5A.md | 9 | Transforms are patch files. Each `[[lift.file]]` `edits` entry is the lowercase SHA-256 hex of a unified-diff file at `registries/lift_patches/<hex>.patch` |
| 2 | B3D-WP-00-12 | P6_lead.md | 7 | §36.1 gains a recorder-protocol paragraph (edit below). (1) The command is `xtask gate record <GATE> [--milestone M --scope S] --bead <BeadId> -- <argv>` |
| 3 | B3D-WP-00-03 | P5A.md | 5 | FMT-ALLOW-1 gains these TOML fields (edit below). (1) A top-level `active = "M0"` names the `[[allow]]` row that check-allowlist enforces |
| 4 | B3D-WP-00-16 | P5A.md | 5 | This is the §30.6 TOML enum spelling, for FMT-STACK-1 and every registry (edit below): A unit variant is its name, for example `"Consume"` or `"Main"` |
| 5 | B3D-WP-00-18 | P5A.md, PH_appendixH_lead.md | 4 | BD-016 builds only the static checks, on synthetic xtask-local fixture workspaces in temp dirs, as two commands |
| 6 | B3D-WP-00-20 | P5A.md, P4.md | 4 | `fforest substrate drift` splits into two leaves: `substrate drift` (read) and `substrate drift record` (prepare) |
| 7 | B3D-WP-00-21 | P5A.md | 4 | Drift records get a new format, FMT-DRIFT-1. Store: `docs/delivery/drift/<quarter>/<probe hex>.json`, one P-8 canonical DriftRecord per file |
| 8 | B3D-WP-00-01 | P5A.md | 3 | Lane option (c). `xtask check-runtime-ids` reads the FF-AS-00 row's own state in franken-stack.lock |
| 9 | B3D-WP-00-05 | P5A.md | 3 | check-allowlist reads a new generated manifest, FMT-VERBPLACE-1, committed at `fforest-cli/src/verbs/placement.toml` (§30.6 TOML) |
| 10 | B3D-WP-00-08 | P2.md | 3 | (1) One `[[refusal]]` array holds every App. I line, live and retired, as App. I and C7 require ("a retired code keeps its line", plan:14258) |
| 11 | B3D-WP-00-14 | P01_lead.md | 3 | (1) Active registries. Each FMT-ALLOW-1 `[[allow]]` row lists, in `registries`, the H.1 paths due by that milestone's close |
| 12 | B3D-WP-00-15 | P2.md | 3 | (1) BeadId is the plan bead id `BD-nnn`, which is the br row's `external_ref` (for example BD-023), never the br id `ff-bd-023-6o1` (edit below) |
| 13 | B3D-WP-00-30 | P5A.md | 3 | `xtask check-layers --graph <path>` writes the resolved graph in a new format, FMT-LAYERGRAPH-1: P-8 canonical JSON `{"edges": [...], "targets": [...]}` |
| 14 | B3D-WP-00-32 | P5A.md | 3 | (1) FMT-STACK-1 v1 rows gain `crates`, a list of strings: exact Cargo.lock package names, or a `name-*` family such as `fsci-*` |
| 15 | B3D-WP-00-11 | P5A.md | 2 | xtask's BLAKE3 gets its own lift row, L-08 (edit below): origin: `fs-blake3/src/lib.rs` at the FF-SIM-00 pin; transform: exactly L-01's (`pub mod identity` removed, and the removal recorded); target: `xtask::blake3`; … |
| 16 | B3D-WP-00-17 | P5B.md, P5A.md | 2 | (1) The entry point is `xtask check-deny` (BD-014), with its C2 name and ci position |
| 17 | B3D-WP-00-22 | P5A.md, PH_appendixH_lead.md | 2 | - Order (§31.10 edit below): first the three §31.10 gate checks, `check-allowlist`, `check-layers` and `check-contracts` |
| 18 | B3D-WP-00-26 | P7_lead.md | 2 | Declarations live in br, the source of truth. Beads declare with labels `produces:<artifact>` and `consumes:<artifact>`, or with the single label `artifacts:none` |
| 19 | B3D-WP-00-27 | P7_lead.md, PH_appendixH_lead.md | 2 | Storage in br: Bead labels `p50:<n>` and `p90:<n>` hold whole agent-days, with 1 ≤ p50 ≤ p90; br labels cannot hold a `.` |
| 20 | B3D-WP-00-04 | P5A.md | 1 | An active crate meets all of these conditions: it is on the active FMT-ALLOW-1 row; it is outside the `experimental` closure; it is not listed in the top-level `implemented` string array; at least one commit touches … |
| 21 | B3D-WP-00-09 | P2.md | 1 | Lane option (a). 157–159 move from Part II into the P3A sub-block, which becomes 130–159 |

### Overrides of the lane recommendation

- **B3D-WP-00-02** (lane recommended: (b) plus an explicit exemption for docs/adr/ADR-NAME-01.md: names that ship are the ones t…). This takes the lane's scan list (b) without its separate ADR exemption, which is redundant because docs/adr is outside the set. The string arm reuses 523 instead of a new code.
- **B3D-WP-00-03** (lane recommended: (1) explicit `active` key; (2) `[[allow.contract]]` rows; (3) `unlock_gate` on each later-…). There is no `unlock_gate` GateRecordId (lane option 3). No plan gate run records that a milestone is unlocked, and the plan unlocks by owner-ratified ADR, so the row binds that ADR's bytes instead.
- **B3D-WP-00-05** (lane recommended: (a) with the manifest format frozen in BD-018 and produced by WP-09's generator.…). BD-004 owns the format, not BD-018 as the lane proposed, because BD-018 depends on BD-004 and BD-004's own fixtures need the format first.
- **B3D-WP-00-08** (lane recommended: (b): tombstones as their own array make the live/tombstone collision a structural check; `…). Tombstones stay in the one `[[refusal]]` array, with a `retired_by` pointer, rather than in a separate `[[tombstone]]` array (lane option b). C7 and B3D-WP-01a-13 make the retired pointer a field of every App. I row, and App. I keeps one line per code.
- **B3D-WP-00-10** (lane recommended: (a) with the edges, and BD-626 proving xtask consumes only ancestor-produced artifacts.…). This takes an own copy (lane option b) instead of linking fforest-core (option a), because linking would break §36.1's standalone rule. The lane's edges are kept, pointing to BD-028 as the owner of both readers.
- **B3D-WP-00-11** (lane recommended: (b) with a planted drift test in BD-017, keeping BD-007 early.…). As the lane's option (b), but the copy gets a new id, L-08, in the §31.7 table rather than a second row under L-01, because lift ids are unique and each row has one target (plan:10418-10431).
- **B3D-WP-00-13** (lane recommended: (a): the run bead owns its definition (lesson L8: frozen before the run).…). The GATE-SUB-02 run scope is `quarterly` instead of the lane's `quarter-1`, so later quarters need no new run slot after the definition freezes.
- **B3D-WP-00-14** (lane recommended: (a) with (iii): an explicit column is checkable both ways, and checking both App. I source…). The milestone goes in FMT-ALLOW-1's `registries` list instead of a new H.1 column (lane option a). This avoids a 40-row table edit and matches §0.5's "for the active allowlist".
- **B3D-WP-00-15** (lane recommended: (a): §40.8 already uses the plan id as the bead id, and an unverified digest re-creates le…). No new refusal code (lane option a): §0.4 asks only for exit 8 and the rows, and the gate arm already has 240.
- **B3D-WP-00-17** (lane recommended: (a): xtask owns the FFOREST refusals and proofs; cargo-deny is admitted as an Oracle tool…). This is xtask only (lane option b), without also running a pinned cargo-deny. One FF-ORA Tool sum cannot pin a binary that differs by host platform, and cargo-deny's advisory and source checks fetch network state, so local and build-host receipts would stop agreeing (C2). Every property the plan requires is checked from Cargo.lock.
- **B3D-WP-00-18** (lane recommended: (a) with registries/crossings.toml and FMT-tagged doc comments.…). The lane's FMT-doc-comment rule is kept, but check-formats enforces only 520's registered sibling-type trigger. It does not test placement: the plan homes FMT-LEDGER-1/FMT-CAS-1 in S1 `fforest-ledger` (plan:2005) and FMT-STACK-1 in xtask (plan:10165).
- **B3D-WP-00-19** (lane recommended: (b): a patch file is exact, replayable with std code and reviewable. Plus: BD-017 seeds th…). No new FF-SIM-00 path field (the lane's alternative): a local path is not retrievable evidence under P-10, so a local clone is only a `--origin` flag, and its result stays candidate.
- **B3D-WP-00-20** (lane recommended: (a) plus (c): the rows are frozen wire data and need explicit values; static checks as `xt…). The values go into BD-018, not as §30.10 table rows as the lane proposed: they are verbs.toml data that BD-300 validates. The plan gains only the split and the subtable spelling.
- **B3D-WP-00-22** (lane recommended: (a): one written order makes local and remote receipts comparable field by field.…). The lane's (a) stored receipts at docs/delivery/ci/<commit>/<host>.ndjson and ordered the remaining checks by §31.10's prose. A committed file cannot certify the commit that contains it, so receipts become git notes. The prose names no order for the remaining checks, so they follow their registering beads' order.
- **B3D-WP-00-23** (lane recommended: (a): keeps the BD-021 interface bead (needed by BD-030 in WP-01) off a longer chain.…). The lane recommended (a), BD-626 → BD-021. cp.py shows that (a) adds one bead to the critical path of every milestone (M0 39 → 40) and of BD-030. Option (b) adds none, so it is the option that keeps the BD-021 interface bead early.
- **B3D-WP-00-26** (lane recommended: (b): the declaration lives with the bead and survives br as source of truth; dep metadata…). Undeclared open beads are reported, as the lane proposed, but a closed bead must carry a declaration (exit 8). That keeps 'each bead declares' true at close without blocking WP-00 on later lanes.
- **B3D-WP-00-31** (lane recommended: (a): keeps the done_when's refusals in BD-010, makes every unknown explicit and candidate.…). The lane's STACK-AMEND note with the clone path is dropped, because P-10 never relies on a local path. An (FF-SIM-00, Lift, ingest) row is added for L-05, which the lane's row list missed.
- **B3D-WP-00-33** (lane recommended: (a): every arm becomes a decidable syntactic rule with a fixture.…). This is stricter than the lane on build scripts: S0/K crates may have none, instead of build scripts being exempt from the env ban, because a build script that may not touch the filesystem has no use and the plan specifies none.

### Not decided (left for the lead)

None.

### Owner actions and open sub-points inside decided rows

- **B3D-WP-00-27**. OWNER INPUT before the first report: the schedule.toml values for the agent and specialist caps, rework_q, default_p90 and seed. The plan gives none of them, and they set the P10/P50/P90.
- **B3D-WP-00-31**. OWNER INPUT, given with B3D-WP-02a-28's action: the tree ids of f2cc89fb856c8a187c5ff93f786ab399ffb9fa87 (FF-SIM-00) and b91345bc593669140b3b748cac98781b3ece8c92 (FF-FA-00).

### Check against WP-02

Each overlap below was decided against DRAFT_WP-02 and re-checked against the accepted, registered WP-02 decisions and the live files.

- **B3D-WP-00-01**: B3D-WP-02a-18 (same §30.6 'Admitted' cell; DRAFT_WP-02 makes that edit and this row does not)
- **B3D-WP-00-12**: B3D-WP-02b-14 names the blobs, and this row adds only their directory; B3D-WP-00-22 owns hosts.toml, its H.1 row and how a host learns its id (this row reads FFOREST_HOST).
- **B3D-WP-00-13**: B3D-WP-02b-11 (gates.toml writer), reused here.
- **B3D-WP-00-14**: B3D-WP-02b-11: gates.toml is seeded at commit 1, so it is compared with §36 both ways.
- **B3D-WP-00-16**: B3D-WP-02b-18 uses the same `FMT-STACK-1/<role>` naming (probe-features, probe-binary).
- **B3D-WP-00-31**: B3D-WP-02a-28: item (2) reuses its owner action, which also supplies the two tree ids
- **B3D-WP-00-32**: B3D-WP-02a-28: an owner bundle is also placed at docs/delivery/bundles/<sha256>.bundle for check-pins
- **B3D-WP-00-35**: B3D-WP-02a-17: the forbidden-feature fixture uses its allowed set (slim-runtime-profile at =0.7.0)

### Beads outside this lane that decisions touch (for routing)

| Bead | Requests |
|---|---|
| BD-040 | B3D-WP-00-07, B3D-WP-00-08 |
| BD-077 | B3D-WP-00-01, B3D-WP-00-18, B3D-WP-00-32, B3D-WP-00-35 |
| BD-080 | B3D-WP-00-28 |
| BD-091 | B3D-WP-00-28 |
| BD-092 | B3D-WP-00-07, B3D-WP-00-08 |
| BD-117 | B3D-WP-00-18, B3D-WP-00-35 |
| BD-120 | B3D-WP-00-28 |
| BD-150 | B3D-WP-00-28 |
| BD-188 | B3D-WP-00-19 |
| BD-190 | B3D-WP-00-07, B3D-WP-00-28 |
| BD-230 | B3D-WP-00-07 |
| BD-300 | B3D-WP-00-20 |
| BD-301 | B3D-WP-00-28 |
| BD-302 | B3D-WP-00-05, B3D-WP-00-07 |
| BD-312 | B3D-WP-00-20 |
| BD-370 | B3D-WP-00-07 |
| BD-391 | B3D-WP-00-07 |
| BD-440 | B3D-WP-00-19 |
| BD-441 | B3D-WP-00-19 |
| BD-442 | B3D-WP-00-19 |
| BD-443 | B3D-WP-00-19 |
| BD-444 | B3D-WP-00-19 |
| BD-445 | B3D-WP-00-19 |
| BD-446 | B3D-WP-00-19 |
| BD-449 | B3D-WP-00-16, B3D-WP-00-24 |
| BD-502 | B3D-WP-00-16 |
| BD-540 | B3D-WP-00-12, B3D-WP-00-15, B3D-WP-00-30 |
| BD-542 | B3D-WP-00-17 |
| BD-750 | B3D-WP-00-35 |

### Dependency edges added

- `BD-017 depends+ BD-003` (B3D-WP-00-06)
- `BD-004 depends+ BD-028` (B3D-WP-00-10)
- `BD-006 depends+ BD-028` (B3D-WP-00-10)
- `BD-027 depends+ BD-007` (B3D-WP-00-21)
- `BD-021 depends+ BD-626` (B3D-WP-00-23)
- `BD-021 depends+ BD-022` (B3D-WP-00-23)

### Process notes

- **Scratch.** Scratch lives in `$BUILD_SSD/tmp/brconv/decider/WP-00_03/`. It holds:
  - the row files `rows_*.py`;
  - `verify_rows.py`, which checks the rows against the live parts and beads, simulating WP-02 applied first;
  - `assemble.py`, which writes the drafts and apply files;
  - `verify_apply.py`, which checks the written apply files;
  - the helpers `pl.py`, `pf.py`, `bd.py`, `reach.py` and `cp.py`.
- **A misplaced scratch file.** Early in the session one scratch file, the WP-03 request dump, was written one level
  up, at `$BUILD_SSD/tmp/brconv/decider_wp03_req.txt`. It was moved into the scratch directory as
  `wp03_req.txt`. Nothing was deleted.
- **A stray scratch duplicate.** `rows_C.new.py` is an unused duplicate left by a sub-agent. It was not deleted (the
  no-delete rule), and nothing reads it.
- **Sub-agents.** Rows were drafted in parallel by forked sub-agents, never more than two at a time after the lead's
  cap. Fork A wrote WP-00 rows 02–06, 08 and 10–17; fork B wrote WP-00 rows 18–21 and 25–35; fork C wrote WP-03 rows
  02, 03 and 05; fork E wrote WP-03 rows 46, 47 and 49–64. The coordinator wrote the lead-flagged rows and the other
  WP-03 rows (01, 06–20, 22 and 27–45). It then reconciled every row against the others and against the accepted
  WP-02. Fork E was stopped once by an API rate limit and resumed.
- **Reconciliation changes made by the coordinator:**
  - row 00-18's FMT-CROSS-1 register line was moved after FMT-DISTTGT-1, because it overlapped row 00-05's line after
    FMT-CARDPARITY-1;
  - row 00-21 gained `BD-027 depends+ BD-007`;
  - row 00-22 now reads the host id from `FFOREST_HOST`, as row 00-12 does;
  - the BD-006 and BD-092 ranges in rows 00-07 and 03-04 now take in 275 and 276;
  - row 03-61 gained the F.4 ownership-range companion and a BD-006 route.

## DRAFT WP-03: B3 decisions

Lane WP-03 covers the data lane: mirrors, the licence and confidentiality firewall, and the ingest closure. Its beads
are BD-090 to BD-119 and BD-905. The inputs were:
- `B3_DECISIONS_WP-03.tsv` (62 requests: B3D-WP-03-01…37 and 40…64);
- `B3_WP-03.md`;
- the WP-03 context pack;
- `plan_final.md`;
- the live `plan_parts/`.

`DRAFT_WP-03.tsv` has one row per request. It was drafted together with `DRAFT_WP-00`, and the two share
`EDITS_WP-00-03.tsv`, `PATCHES_WP-00-03.tsv` and `ROUTE_WP-00-03.tsv`. DRAFT_WP-00.md, under "Applying the rows",
describes these files and how they were checked.

### Lead-flagged rows

- **03-21 (WP-01 types for BD-090).** Answered with no new edge. BD-090 → BD-061 → BD-059 (the WP-01 exit) already
  puts the whole WP-01 freeze before BD-090. The lane-added BD-097 → BD-059 edge is redundant.
- **03-24 (fforest-core::sha256).** Answered: the same as B3D-WP-01a-06, which is already applied (BD-030 builds it).
- **03-04 and 03-23 (refusal rows 251–274, 553 and 410).** These follow B3D-WP-01a-13: BD-006 seeds each row and
  BD-092 completes it. 410's values come from the P3C register.
- **03-12 (verbs.toml rows).** BD-108 writes all ten §33.7 leaves and BD-117 writes `data exchange promote`.
- **03-40 (how the `fforest data` leaves reach ingest code).**
  - A new M0 bin, `fforest-ingest`, is admitted in the ingest closure. fforest-cli spawns it through
    fforest-runtime.
  - The bin stages INV-SUB-1 artifacts and prints one S0 `IngestLeafResult` line. That line is kept in CAS and gets
    its own INV-SUB-1 row.
  - `fforest landbase compile` uses the same bin.
- **03-48 (how the CLI knows the caller is the mirror role).** The `fforest-mirror` role is the OS account
  `fforest-mirror`, checked by effective uid. The owner provisions it in M0 week 1 (Host setup row).
- **03-31 (where protected raw bytes live).** Protected raw bytes live only in `custody/`, which `fforest-mirror` owns
  and agents cannot read. `mirror/` holds T1/T2 payloads, and only receipts and locators for protected objects.
- **03-25 (who owns the GeoPackage reader).** Lane option (b). FF-SQL-00 is confined to `fforest-geo::gpkg` and
  `fforest-ingest::sources`. At M0, GATE-INT-FSQL-02 reads GeoPackage tables through `sources`.
- **03-26 (who admits FF-SQL-00).** BD-113 admits FF-SQL-00 behind `BD-113 depends+ BD-089`, the WP-02 exit; cp.py
  shows no chain change.
  - The lane's BD-077 → BD-091 edge is forbidden: it is a cross-WP edge to a bead that is neither exit nor
    interface.
  - BD-091 → BD-089 would lengthen M0 from 39 to 49 work beads.

### Lead items outside the request rows

- **BD-118 has no M2 parent.** Added `BD-118 depends+ BD-419`, the WP-12 exit (M2), which contains GATE-LEAK-01
  (BD-413). The edge is acyclic and changes no chain; it is carried on row 03-57. It replaces fork C's proposed
  BD-118 → BD-413, which points at a bead that is neither exit nor interface.
- **BD-109's extra planted negatives (254, 255, 256, 259, 260, 261 and 264).** Kept. The plan requires them:
  GATE-DATA-01 says "All planted controls return their specific §33.6 refusals" (plan:11453), and its §36 row names
  "planted negative controls" and conservation (plan:11823). BD-109's done_when already says "including", so no patch
  is needed.
- **Row 03-51 (ClaimType of the data gates) may need a lead ruling.**
  - The row follows B3D-WP-02b-11: BD-007 seeds each data gate's FMT-GATE-1 row, with these claims: GATE-DATA-01
    Security, GATE-DATA-02 Discipline, GATE-DATA-03 Discipline and GATE-INT-FSQL-02 Parity.
  - The lane proposed Reconciliation for DATA-02 and DATA-03, so that BD-270's synthetic-Reconciliation backstop (259)
    would apply to them. §35.1 defines Reconciliation as forecasts against outcomes, which these gates do not do.
  - Synthetic input still refuses 259 through G-DATA-SYNTH at the gates themselves. If the lead wants BD-270's
    backstop on the data gates as well, this is the row to overrule.
- **New refusal codes, 275 and 276.**
  - FFOREST-REF-275 SourceRevoked (row 57) and FFOREST-REF-276 ConflictingSourceObligation (row 61) are both exit 7.
    Both fit the P5B block 250–299 (ADR-GUARD-02).
  - Each gets a §33.6 table row and a register line. BD-006 seeds both and BD-092 completes them (B3D-WP-03-04), and
    BD-092's title and done_when range becomes 251–276.
  - Row 61 also corrects the stale F.4 ownership line, from "refusals 251..272, 553" to "251..276, 553".

### New ids in this draft

| Id | Row | What it is |
|---|---|---|
| FMT-COVMASK-1 | 03-19 | coverage mask, P-8 JSON in FMT-CAS-1 |
| FMT-DATATOMB-1 | 03-57 | KILL-DATA-03 tombstone journal, `mirror/tombstones.ndjson` |
| FMT-FSQL02-1 | 03-59 | GATE-INT-FSQL-02 framed cell encoding and table hash, shared by BD-113 and BD-905 |
| FFOREST-REF-275 SourceRevoked | 03-57 | input closure holds a tombstoned source or digest (exit 7) |
| FFOREST-REF-276 ConflictingSourceObligation | 03-61 | LicenceSet join of unequal obligations for one source id (exit 7) |
| `fforest-ingest` bin | 03-40 | M0 ingest bin for the §33.7 data leaves and `landbase compile` |
| `fforest data exchange withdraw` | 03-57 | mirror-role verb that tombstones and withdraws an exchange entry |
| `IngestLeafResult` | 03-40 | S0 result line of a data leaf, with its own INV-SUB-1 row |
| `FF-ORA-SQLITE3` | 03-59 | FF-ORA row id for sqlite3 |

### Counts by scope

| Scope | Rows |
|---|---|
| answered | 2 |
| bead-only | 30 |
| plan+beads | 28 |
| undecided | 2 |
| total | 62 |

Rows that reuse an accepted decision ("Same as", counted under their scope above): B3D-WP-03-03 (B3D-WP-01a-04), B3D-WP-03-04 (B3D-WP-01a-13), B3D-WP-03-24 (B3D-WP-01a-06), B3D-WP-03-51 (B3D-WP-02b-11).

This lane contributes 63 plan edits (primary and companion), 66 bead patches and 184 route rows to the shared apply files.

### plan+beads items, ranked by beads unblocked

"Beads" counts the distinct bead ids the row changes (beads_changed and routes).

| Rank | Request | Parts | Beads | Edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-03-40 | P5A.md, P5B.md | 11 | Lane option (a), with a named bin: FMT-ALLOW-1 admits a new M0 bin `fforest-ingest`, the bin target of crate fforest-ingest in the ingest closure |
| 2 | B3D-WP-03-31 | P5B.md | 10 | Lane option (a), with the access rules it implies: Protected raw bytes live only in `custody/`, owned by the `fforest-mirror` OS account, mode 0700, and unreadable by agent accounts |
| 3 | B3D-WP-03-01 | P5B.md | 8 | Lane option (a). `registries/sources.toml` holds one `[[source]]` row per catalog source, a `SourceRow` in FMT-DATASRC-1 (struct below) |
| 4 | B3D-WP-03-06 | P5B.md | 6 | - Custody: the dictionary stays in `custody/` (B3D-WP-03-31), and only the `fforest-mirror` role scans with it |
| 5 | B3D-WP-03-19 | P5B.md | 5 | Lane option (a), with a new FMT id. A coverage mask is FMT-COVMASK-1, the P-8 JSON of an S0 `CoverageMask { source_id, product_id, crs, covered }` stored in FMT-CAS-1, and coverage_mask_ref is its root |
| 6 | B3D-WP-03-25 | P5A.md | 5 | Lane option (b). FF-SQL-00's confined_to becomes `fforest-geo::gpkg`, `fforest-ingest::sources` |
| 7 | B3D-WP-03-57 | P5B.md, P5A.md | 5 | (1) A data-lane journal, FMT-DATATOMB-1. It is append-only P-8 NDJSON at `mirror/tombstones.ndjson`, written only by fforest-mirror |
| 8 | B3D-WP-03-45 | P5B.md | 4 | All three are decided from existing rules, so none needs an owner |
| 9 | B3D-WP-03-48 | P5B.md, P6_lead.md | 4 | Lane option (a), pinned: At M0 and M1 the `fforest-mirror` role is the OS account `fforest-mirror` |
| 10 | B3D-WP-03-55 | P5B.md | 4 | (1a) EmittedCell gains `Real(u64)` and `Bytes(Vec<u8>)`. `Real(u64)` holds the IEEE-754 binary64 bits of a sqlite-literal REAL in a qty column |
| 11 | B3D-WP-03-61 | P5B.md | 4 | Reuse B3D-WP-01a-04's join. Obligations for one source id merge only when terms_sha256, terms_version, tier, isolation, notice and entitlement are equal |
| 12 | B3D-WP-03-62 | P5B.md | 4 | Lane option (a). notice_bundle_sha256 and notice_digest are both the SHA-256 of the P-8 NoticeBundle JSON, which is B3D-WP-03-18's JSON map |
| 13 | B3D-WP-03-02 | PH_appendixH_lead.md, P5B.md | 3 | ADR-DATA-06 wins. registries/sources.toml carries no per-source observation flag: each `[[source]]` entry lists its products, and each product carries its own `EvidenceMethod` (ProductRecord.method) |
| 14 | B3D-WP-03-09 | P2.md | 3 | Lane option (c): the token is B3D-WP-02a-13's GitReceive token, as BD-068 pins it |
| 15 | B3D-WP-03-17 | P5B.md | 3 | Lane option (a). BanReason gains `RestrictedProvincialLicence` for provincial inventories released under terms that bar redistribution and public use, which fits SK SFVI (F.2) |
| 16 | B3D-WP-03-20 | P5B.md | 3 | - TerrainThresholds are strictly ascending (ground < steep < cable), giving three distinct classes |
| 17 | B3D-WP-03-30 | P5B.md | 3 | - Lane option (a): two optional keys on FMT-MIRROR-ID-1 rows |
| 18 | B3D-WP-03-46 | P5B.md | 3 | (1) `fforest data resolver list --domain` takes exactly one registered region_domain |
| 19 | B3D-WP-03-59 | P5A.md | 3 | (1) Same as B3D-WP-03-32. The GeoPackage is the wedge SSURGO GeoPackage that BD-101 captures if NRCS publishes one |
| 20 | B3D-WP-03-15 | P5A.md | 2 | Lane option (a). The 8 GiB bound is the peak resident set size of the reader process, sqlite3 or fsqlite |
| 21 | B3D-WP-03-16 | P5B.md | 2 | Lane option (a), with the keys required rather than optional |
| 22 | B3D-WP-03-29 | P5B.md | 2 | Lane options (a) and (c) together. An Entitlement is valid on civil day d iff from ≤ d ≤ until; both ends are inclusive, and an absent until is open-ended |
| 23 | B3D-WP-03-47 | P5B.md | 2 | (1) Lane option, as stated. BD-107's M0 manifest may have empty compiled_landbase_digests and pair_corpora |
| 24 | B3D-WP-03-49 | P5A.md, P5B.md | 2 | (1) and (2) Lane options. Promote installs `staging/<format-id>/<blake3>/` at `exchange/<format-id>/<digest>/`, using the same root digest |
| 25 | B3D-WP-03-50 | P5B.md | 2 | Lane option (a): month 3, following lead ruling E5. Lead ruling E5 (INTEGRATION_NOTES item 30) supersedes ADJ X4 #7's month 2, and §40.2, ADR-LB-03, BD-131 and BD-149 already say month 3 |
| 26 | B3D-WP-03-53 | P5B.md | 2 | Lane options (a) and (b). (a) `fforest data verify` takes exactly one of `--corpus <id>` or `--manifest <toml>` |
| 27 | B3D-WP-03-56 | P5B.md | 2 | Lane option (a). The GATE-DATA-02 record is Pass when no row is 267 or 218, the perturbation controls observe 218 and 267, and every non-Verified row is Pending/268 with its pending event and affected consumers … |
| 28 | B3D-WP-03-18 | P5B.md | 1 | Lane option (a). NOTICE.txt has one block per sorted, unique NoticeLine, in this order: `Source: <source_id>` `Licence: <licence_id> <licence_url>` `Terms-SHA256: <lowercase hex>` the attribution text `Changes: … |

### Overrides of the lane recommendation

- **B3D-WP-03-04** (lane recommended: (a): matches the per-part ownership rule ('the part that owns the subject keeps the code')…). The lane recommended (a), with BD-092 writing every data-lane row. That would make BD-006's App. I round-trip and BD-092 two writers of the same rows, so the accepted B3D-WP-01a-13 split is used instead.
- **B3D-WP-03-06** (lane recommended: (a), with the Data Lead owning the dictionary content and the format frozen by BD-095.…). The lane's (a) put an edit-distance-1 hit in 'uncertain'. That depends on tokenization details and makes the residual count unstable, so 'uncertain' here means a partial multiword match only.
- **B3D-WP-03-13** (lane recommended: (a), with (b) for the wedge county list since GATE-WEDGE-01 depends on it.…). The lane also asked the lead to pin the wedge county list now. That list is the output of OPEN-DATA-1's week-3 query, so it cannot be pinned before capture.
- **B3D-WP-03-20** (lane recommended: (a) strictly ascending (three distinct classes); 527 for TOML registry rows (resolvers.tom…). The lane recommended 527 for TOML registry rows. 527's App. I definition covers only constructs outside the subset, so semantic errors in TOML rows refuse 218, the same as P-8 bytes.
- **B3D-WP-03-21** (lane recommended: (a) for BD-090. For BD-097 the lane added BD-097 -> BD-059 (exit edge, allowed), since its…). The lane recommended (a), naming BD-058, BD-037 and BD-033 interface beads. The existing BD-090 → BD-061 → BD-059 path already orders them, so (a) would add edges for nothing.
- **B3D-WP-03-23** (lane recommended: (a).…). This is the lane's (a) under B3D-WP-01a-13's split: BD-006 seeds the row and BD-092 completes it, rather than BD-092 writing all of it.
- **B3D-WP-03-26** (lane recommended: (a): BD-077 already records 'each other configured closure <=1'; add BD-077 -> BD-091 if t…). The lane recommended (a): BD-077 flips the row, with an added BD-077 → BD-091 edge. That is a cross-WP edge to a bead that is neither exit nor interface, and BD-077 runs before fsqlite enters the ingest lock. Option (b), BD-091 → BD-089, would lengthen M0 from 39 to 49 work beads. The admission therefore moves to BD-113, behind a zero-cost exit edge.
- **B3D-WP-03-45** (lane recommended: Owner decision; any choice must be fixed before BD-058/BD-016 goldens freeze the FMT-MILLU…). The lane left all three to the owner and offered the postal-code string for (1). The P-8 rule already fixes (1), and (2) and (3) follow from the UTC and Sha256/Digest32 rules.
- **B3D-WP-03-47** (lane recommended: (1) yes, as stated; (2) and (3) owner decision.…). The lane left (2) and (3) to the owner. Both follow from existing rules (CAS identity, ADR-DATA-07 tiers, B3D-WP-03-20), so they are decided here.
- **B3D-WP-03-49** (lane recommended: (1), (2) and (4) as stated; (3) owner decision.…). The lane left (3) to the owner. 218 follows from G-XCHG's own split (bytes 218, listed format 522).
- **B3D-WP-03-51** (lane recommended: (a), with each gate bead writing and freezing its own row before its first run.…). The lane proposed Reconciliation for GATE-DATA-02 and GATE-DATA-03 so that BD-270's synthetic Reconciliation check (259) would apply to them. That would mislabel the claim under §35.1. They are Discipline, and 259 still fires through G-DATA-SYNTH.
- **B3D-WP-03-57** (lane recommended: (1) the reused §28 tombstone journal; (2) the union; (3) a new mirror-role withdraw verb;…). The lane proposed (1) reusing the §28 tombstone journal. That journal has no M0 builder, while KILL-DATA-03 is continuous from M0, so a data-lane journal (the lane's own alternative) is used instead.
- **B3D-WP-03-61** (lane recommended: (a) refuse; a new terms snapshot should be a new versioned source_id.…). The lane suggested making a new terms snapshot a new versioned source_id. Under B3D-WP-03-34 the owner re-pins terms on the same row, so the fix is a rebuild instead.
- **B3D-WP-03-64** (lane recommended: (a).…). The lane proposed 260 for (ii). B3D-WP-03-20 makes semantic row errors 218, and 260 stays for a missing dialect and the plan's shared-token case.

### Not decided (left for the lead)

- **B3D-WP-03-07**. BD-105 step 5 needs the sealer-held rank key inside an ingest process, which no allowed crossing provides. Each fix changes INV-P1 secret custody, which is the §27.7 owner's to decide, as the lane also notes. The §27.7 owner and the lead must choose one of two options. (b): a new INV-SUB-1 row and FMT id 'mill rank key, sealer → ingest', readable only by the fforest-mirror account, with BD-105's keyed step running only as fforest-mirror (330 otherwise). (c): the sealer runs the keyed selection itself over an ingest-produced pre-alias universe that crosses only to the sealer account. Either choice adds a plan row in §30.5 and an edge decision for BD-105.
- **B3D-WP-03-43**. The owner, with the §19.3 owner, must pick the rule and its parameters. (a) A straight-line radius r km from any wedge haul cell needs r. (b) Network distance on TIGER/Line + EDW roads needs a maximum and the road-network edition. (c) Reachability as a sealed basket-spec input list needs the list's owner. Because the haul cells are sealed (INV-DATA-7), the answer must be settled together with B3D-WP-03-07.

### Owner actions and open sub-points inside decided rows

- **B3D-WP-03-06**. OWNER ACTION: the Data Lead supplies the entries and field names.
- **B3D-WP-03-11**. OWNER ACTION (§10 owner, before BD-289's import): every other value, recorded with its source.
- **B3D-WP-03-13**. OWNER ACTION: the Data Lead names each `registries/m0_week1_mirror.toml` row with a one-line rationale in `docs/delivery/m0_week1_selection.md`, and the owner reviews and records the list before capture.
- **B3D-WP-03-30**. OWNER ACTION: the owner sets each publisher's redirect_hosts (and any rate other than the default).
- **B3D-WP-03-32**. OWNER ACTION: the Data Lead names a published GeoPackage in a Week-1 manifest row that BD-101 captures.
- **B3D-WP-03-34**. OWNER ACTION per source: the owner records a normalization or a stable terms document before the row is used.
- **B3D-WP-03-36**. OWNER ACTION: before capture, the Data Lead records each canonical publisher URL, with its verification date, in the manifest row.
- **B3D-WP-03-37**. OWNER ACTION: the Data Lead lists the expected issues in the manifest.
- **B3D-WP-03-52**. OWNER ACTION: the Data Lead transcribes each lane's archived outcomes from the BD-115 raw captures into `docs/delivery/archive_drill/<stream_id>.csv`.
- **B3D-WP-03-57**. OWNER ACTION: the owner or counsel records the excluded-terms decision at `docs/delivery/data/terms/<source key>/<terms_sha256>.md`, naming the excluded uses.
- **B3D-WP-03-58**. OWNER ACTION: the Data Lead sets the two LA thresholds in OPEN-DATA-1's query log (plan:11474).
- **B3D-WP-03-59**. OWNER ACTION, only if NRCS publishes none: the Data Lead names a published GeoPackage in a Week-1 manifest row, and BD-101 captures it.

### Check against WP-02

Each overlap below was decided against DRAFT_WP-02 and re-checked against the accepted, registered WP-02 decisions and the live files.

- **B3D-WP-03-09**: B3D-WP-02a-13 (GitReceive token bytes and signature); this row adds only the BootReceipt manifest
- **B3D-WP-03-26**: BD-077's registered GATE-SUB-01 command and BD-750's admit-probe are reused unchanged; no WP-02 text changes, but WP-02 should know that FF-SQL-00 is admitted in WP-03

### Beads outside this lane that decisions touch (for routing)

| Bead | Requests |
|---|---|
| BD-002 | B3D-WP-03-40 |
| BD-004 | B3D-WP-03-40 |
| BD-006 | B3D-WP-03-04, B3D-WP-03-05, B3D-WP-03-23, B3D-WP-03-61 |
| BD-007 | B3D-WP-03-51 |
| BD-010 | B3D-WP-03-25 |
| BD-013 | B3D-WP-03-25 |
| BD-016 | B3D-WP-03-40, B3D-WP-03-45, B3D-WP-03-49 |
| BD-030 | B3D-WP-03-03 |
| BD-058 | B3D-WP-03-45 |
| BD-068 | B3D-WP-03-09 |
| BD-089 | B3D-WP-03-26 |
| BD-135 | B3D-WP-03-25 |
| BD-141 | B3D-WP-03-40 |
| BD-153 | B3D-WP-03-44 |
| BD-155 | B3D-WP-03-44 |
| BD-179 | B3D-WP-03-14 |
| BD-196 | B3D-WP-03-41 |
| BD-199 | B3D-WP-03-41, B3D-WP-03-45 |
| BD-289 | B3D-WP-03-09, B3D-WP-03-10 |
| BD-331 | B3D-WP-03-14 |
| BD-419 | B3D-WP-03-57 |
| BD-420 | B3D-WP-03-46 |
| BD-485 | B3D-WP-03-23 |
| BD-675 | B3D-WP-03-44 |
| BD-907 | B3D-WP-03-46 |

### Dependency edges added

- `BD-113 depends+ BD-089` (B3D-WP-03-26)
- `BD-105 depends+ BD-104` (B3D-WP-03-42)
- `BD-905 depends+ BD-100` (B3D-WP-03-55)
- `BD-118 depends+ BD-419` (B3D-WP-03-57)
- `BD-112 depends+ BD-117` (B3D-WP-03-57)

### Process notes

Scratch, the checking scripts and the sub-agent split are described in DRAFT_WP-00.md under "Process notes". Both
drafts were checked together: every plan edit and bead patch of WP-00 and WP-03 is in one set of apply files, and
`verify_apply.py` checks them as one sequence.
