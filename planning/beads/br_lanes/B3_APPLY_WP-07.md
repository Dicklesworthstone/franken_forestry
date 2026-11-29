# B3 apply pass, lanes WP-07a and WP-07b

Lanes WP-07a (21 beads: BD-230, BD-231, BD-233 to BD-248, BD-250 to BD-252) and WP-07b
(20 beads: BD-253 to BD-267, BD-269, BD-730, BD-732, BD-881, BD-882) folded every lead decision
that touches them. The register is `planning/beads/B3_DECISIONS.md` (966 entries at the end
of the pass). The procedure is `planning/beads/br_lanes/MO_B3_APPLY.md`.

## Summary

- **Route rows.** WP-07a: 168 of 168 distinct (bead, id) pairs applied, from 170 router rows (BD-242's
  B3D-WP-07a-76 has three rows). WP-07b: 76 of 76 applied, from 76 router rows. "Applied" means the routed id
  has a `LEAD DECISION <req_id>:` line in the bead's Pinned specifics; every route row's id is decided. The first router
  runs gave 161 (WP-07a) and 76 (WP-07b) rows. After the lead applied the WP-06 and WP-09 batches, the router was
  re-run and WP-07a gave 170 rows; WP-07b was unchanged at 76. The nine new WP-07a rows are listed under "Late
  register entries".
- **Cited requests.** Every `OPEN-B3` id the beads cited is folded when it has a register entry. B3D-WP-06b-01 was
  decided during the pass and is folded into BD-255 (re-applied), BD-259, BD-265, BD-266, BD-267 and BD-269.
- **OPEN-B3 left, by rule.** These have no register entry: B3D-WP-07a-85 (known_answers.toml `scope`),
  B3D-WP-07a-86 (planted.toml value spellings), B3D-WP-07a-87 (Checkpoint state types) and B3D-WP-07b-16 items
  (1), (2), (3) and (5). `open-b3` is kept on 9 beads: WP-07a BD-233 (07a-87), BD-241 (07a-87), BD-243 (07a-85), BD-244 (07a-86); WP-07b
  BD-253 (07a-86), BD-254 (07a-86), BD-255 (07a-86), BD-265 (07b-16), BD-732 (07a-85). It is removed from the other 32. `b3` is on
  all 41.
- **Owner rows.** B3D-WP-07b-13 (BD-263) and B3D-WP-07b-16 item (4) (BD-265) are written as "Owner input required
  before …" items. So is the B3D-WP-08-82 money action (BD-260, BD-261). They are listed below.
- **Refusal codes.** Every refusal code that a decision folded in this pass gives a bead has a named test in that
  bead:
  - 630: BD-243 raises it through `xtask check-ka`; BD-732 and BD-730 have consumer-order tests;
  - the 601–630 block: BD-230's block test;
  - 240 (the B3D-WP-00-12 recorder): the gate-run beads that run it;
  - 218: BD-260 and BD-261, as integration tests with BD-293/BD-294's recomputation;
  - 612, 614 and 628: the beads that raise them (612: BD-231, 234, 240, 242, 259, 730, 732; 628: BD-230, 240, 245,
    256, 730; 614: BD-248).
- **Test gaps closed at the end.** A final scan for refusal codes stated in a bead without a test found these, and
  each was fixed and re-applied before the final checks:
  - 218: BD-260, BD-261;
  - 630 and 527: BD-730;
  - 614: BD-248;
  - 240 (recorder): BD-247, BD-250, BD-251, plus BD-254, BD-255, BD-257 and BD-259. The last four invoke the
    recorder through B3D-WP-07b-01 without a 00-12 route row, and got the same two tests as BD-253 for consistency.
- **Sizes.** Every description is between 1,500 and 40,000 bytes (checked). The
  largest are BD-230 (39,998 B), BD-240 (38,066 B), BD-233 (33,297 B), BD-235 (32,318 B).
- **Acceptance prefix.** For all 41 beads, br's acceptance text before "Added by B3:" equals the current
  `planning/beads/beads.tsv` done_when exactly, and it appears verbatim in the description. This was re-checked at
  the end by `tools/verify.py` for both lanes, with 0 problems.
- **Final checks.**
  - `br sync --flush-only --json`: no errors (643 issues, 2,786 dependencies and 2,417 labels exported; 11 dirty cleared; success_rate 1.0).
  - `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out
    $BUILD_SSD/tmp/brconv/b3/WP-07/apply/check_apply.md`: it reports `problems=93` for the whole workspace (fidelity 13, structure 80; other lanes' work moved the count during the pass), and no row names any of the 41 beads or their br ids.
- **Scratch.** `$BUILD_SSD/tmp/brconv/b3/WP-07/apply/`:
  - `now/` holds the pre-pass br text; `now_v1/` keeps BD-246's first snapshot (br changed it mid-pass);
  - `work/` holds the edited descriptions and `applied/` the last-applied copies;
  - `packets/` holds the per-bead register packets; `route_a.txt` and `route_b.txt` are the first router runs,
    `route_a_now.txt` and `route_b_now.txt` the current ones;
  - `tools/apply.py` checks and applies, `tools/verify.py` verifies, `tools/rows.py` builds the tables below, and
    `tools/ed*.py` are the per-bead edit scripts; `apply_log.jsonl` logs every br update.
- **Workers.** One sub-agent applied WP-07a. The lead agent applied WP-07b and wrote this report. The pass stopped
  once on an API rate limit and was resumed; the router was then re-run and each bead was `br show`n before its
  update.
- `b3_route.py --done` was not run, and ROUTED.tsv was not edited. No cargo, no file deletions.

## Method (every bead)

- `br show` was run on each bead just before its update. `apply.py` refuses when br's description has moved off
  both the snapshot and the last-applied copy.
- Pinned specifics gained a `LEAD DECISION <req_id>: <decided content>` line for every request the bead cited and
  every route row. The decided text is copied from the register; where a bead needs only part of an entry, the
  line says which part (for example "item 4, the part routed here").
- Scope, Interfaces, Tests and the Added-by-B3 acceptance were rewritten to match. Each OPEN-B3 sentence for a
  decided id was replaced by the decided content, and each decided refusal code got a test.
- The acceptance is "<done_when>\n\nAdded by B3:\n- …", with the prefix taken from beads.tsv.
- The run beads register their FMT-GATE-1 rows through `xtask gate record` before their first run (B3D-WP-07b-01,
  B3D-LEAD-09). They state their claim type and scope string, and they run the recorder in its B3D-WP-00-12 form
  with tests for its 240 refusals.

## Per bead

"Requests folded" lists the `LEAD DECISION` ids in Pinned specifics (07a-02 = B3D-WP-07a-02). "Route rows applied"
counts route rows whose id has a `LEAD DECISION` line, over the route rows for the bead. "Owner input" lists
"Owner input required before …" items in Considerations; for each, an acceptance item stays unmet until the input
exists.

### WP-07a

| Bead | br id | Desc bytes | Requests folded | Route rows applied | OPEN-B3 left | Label state | Owner input |
|---|---|---|---|---|---|---|---|
| BD-230 | ff-bd-230-x6tb | 39998 | 00-07, 01a-61, 02b-01, 02b-03, 07a-01, 07a-02, 07a-10, 07a-11, 07a-12, 07a-13, 07a-14, 07a-16, 07a-18, 07a-20, 07a-22, 07a-26, 07a-40, 07a-45, 07a-60, 07a-77, 07a-84, 09-12 | 17/17 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-231 | ff-bd-231-xwzi | 31178 | 07a-01, 07a-03, 07a-10, 07a-15, 07a-16, 07a-17, 07a-19, 07a-21, 07a-30, 07a-77 | 9/9 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-233 | ff-bd-233-i73i | 33297 | 01a-16, 01b-19, 02a-11, 02a-19, 02a-20, 07a-01, 07a-03, 07a-10, 07a-18, 07a-19, 07a-20, 07a-21, 07a-77 | 8/8 | 07a-87 | open-b3 kept; labels b3, m1, open-b3, wp-07 | none |
| BD-234 | ff-bd-234-xks4 | 25559 | 07a-01, 07a-11, 07a-15, 07a-16, 07a-17, 07a-22, 07a-23 | 5/5 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-235 | ff-bd-235-7dqf | 32318 | 02b-01, 04-13, 06a-27, 07a-01, 07a-02, 07a-11, 07a-14, 07a-25, 07a-26, 07a-27, 07a-28 | 10/10 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-236 | ff-bd-236-fmvg | 27328 | 06a-12, 07a-01, 07a-02, 07a-03, 07a-26, 07a-27, 07a-28, 07a-29, 07a-30, 07a-31 | 8/8 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-237 | ff-bd-237-19v2 | 26026 | 02b-01, 02b-02, 02b-03, 02b-06, 02b-19, 07a-01, 07a-14, 07a-16, 07a-21, 07a-24, 07a-26, 07a-27, 07a-32 | 8/8 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-238 | ff-bd-238-3xk3 | 20382 | 07a-01, 07a-03, 07a-22, 07a-33, 07a-34, 07a-35, 07a-36 | 7/7 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-239 | ff-bd-239-wc53 | 26312 | 07a-01, 07a-02, 07a-03, 07a-10, 07a-18, 07a-19, 07a-20, 07a-27, 07a-30, 07a-37, 07a-38, 07a-39 | 11/11 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-240 | ff-bd-240-z3s5 | 38066 | 02b-01, 02b-06, 07a-01, 07a-02, 07a-11, 07a-12, 07a-17, 07a-23, 07a-24, 07a-30, 07a-31, 07a-32, 07a-36, 07a-37, 07a-39, 07a-40, 07a-41, 07a-42, 07a-43, 07a-46, 07a-60, 07a-84 | 20/20 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-241 | ff-bd-241-5xiy | 26859 | 02a-20, 02b-13, 07a-01, 07a-02, 07a-21, 07a-24, 07a-40, 07a-62, 07a-75 | 6/6 | 07a-87 | open-b3 kept; labels b3, m1, open-b3, wp-07 | none |
| BD-242 | ff-bd-242-xt6w | 28967 | 07a-01, 07a-02, 07a-16, 07a-43, 07a-45, 07a-46, 07a-76, 07a-81 | 7/7 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-243 | ff-bd-243-cw0b | 22603 | 07a-01, 07a-03, 07a-21, 07a-47, 07a-80 | 4/4 | 07a-85 | open-b3 kept; labels b3, m1, open-b3, wp-07 | none |
| BD-244 | ff-bd-244-xfvn | 24341 | 07a-01, 07a-02, 07a-18, 07a-45, 07a-48, 07a-82, 07b-02, 07b-12 | 7/7 | 07a-86 | open-b3 kept; labels b3, m1, open-b3, wp-07 | none |
| BD-245 | ff-bd-245-k90n | 24392 | 02b-06, 07a-02, 07a-12, 07a-14, 07a-22, 07a-39, 07a-42, 07a-49, 07a-50, 07a-83, 09-26, 09-76 | 9/9 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-246 | ff-bd-246-v094 | 26571 | 02b-03, 07a-01, 07a-15, 07a-20, 07a-51, 07a-52, 07a-53, 07a-79, 09-04, 09-63, 09-66, 09-76 | 11/11 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-247 | ff-bd-247-n9ld | 18530 | 00-12, 00-13, 02b-06, 02b-11, 07a-02, 07a-24, 07a-60, 07b-01, 07b-12 | 5/5 | none | open-b3 removed; labels b3, gate, m1, wp-07 | none |
| BD-248 | ff-bd-248-rgqu | 14269 | 01b-21, 01b-22, 07a-01, 07a-61 | 2/2 | none | open-b3 removed; labels b3, m2, wp-07 | none |
| BD-250 | ff-bd-250-tvqh | 16842 | 00-12, 00-13, 02b-11, 07a-02, 07a-03, 07a-47, 07a-62, 07b-01 | 5/5 | none | open-b3 removed; labels b3, gate, m1, wp-07 | none |
| BD-251 | ff-bd-251-lsca | 18039 | 00-12, 02b-11, 07a-02, 07a-03, 07a-33, 07a-38, 07a-63, 07b-01 | 5/5 | none | open-b3 removed; labels b3, gate, m1, wp-07 | none |
| BD-252 | ff-bd-252-cmco | 21395 | 02b-05, 02b-09, 02b-10, 02b-11, 07a-32, 07a-64, 07b-01, 08-09 | 4/4 | none | open-b3 removed; labels b3, gate, m1, wp-07 | none |

### WP-07b

| Bead | br id | Desc bytes | Requests folded | Route rows applied | OPEN-B3 left | Label state | Owner input |
|---|---|---|---|---|---|---|---|
| BD-253 | ff-bd-253-lpal | 31700 | 00-12, 07a-01, 07a-02, 07a-45, 07a-48, 07b-01, 07b-02, 07b-14 | 6/6 | 07a-86 | open-b3 kept; labels b3, gate, m1, open-b3, wp-07 | none |
| BD-254 | ff-bd-254-q6h2 | 18333 | 07a-01, 07a-02, 07a-48, 07b-01, 07b-02 | 4/4 | 07a-86 | open-b3 kept; labels b3, gate, m1, open-b3, wp-07 | none |
| BD-255 | ff-bd-255-udnu | 27057 | 06b-01, 07a-02, 07a-48, 07b-01, 07b-03, 07b-04 | 5/5 | 07a-86 | open-b3 kept; labels b3, gate, m1, open-b3, wp-07 | none |
| BD-256 | ff-bd-256-vdzf | 25700 | 07a-02, 07a-12, 07a-40, 07a-43, 07a-60, 07b-01, 07b-14 | 6/6 | none | open-b3 removed; labels b3, gate, m1, wp-07 | none |
| BD-257 | ff-bd-257-c0p6 | 13686 | 07a-02, 07b-01, 07b-05 | 3/3 | none | open-b3 removed; labels b3, gate, m1, wp-07 | none |
| BD-258 | ff-bd-258-ihr7 | 18593 | 07a-02, 07a-33, 07a-35, 07a-36, 07b-06 | 5/5 | none | open-b3 removed; labels b3, gate, m1, wp-07 | none |
| BD-259 | ff-bd-259-lv72 | 20010 | 05a-34, 06b-01, 07b-01, 07b-07 | 3/3 | none | open-b3 removed; labels b3, gate, m1, wp-07 | none |
| BD-260 | ff-bd-260-pdou | 17776 | 07a-64, 07b-08, 08-82, 08-83 | 2/2 | none | open-b3 removed; labels b3, gate, m1, wp-07 | 08-82 (money: 41.8 core-h campaign) |
| BD-261 | ff-bd-261-guh4 | 17944 | 07b-09, 08-82, 08-83, 08-84, 08-86 | 4/4 | none | open-b3 removed; labels b3, gate, m1, wp-07 | 08-82 (money: 41.8 core-h campaign) |
| BD-262 | ff-bd-262-q0p5 | 24286 | 00-12, 07a-24, 07a-33, 07a-37, 07a-60, 07b-01, 07b-02, 07b-12, 07b-14 | 6/6 | none | open-b3 removed; labels b3, gate, m2, wp-07 | none |
| BD-263 | ff-bd-263-xcrc | 15282 | 07b-01 | 1/1 | none | open-b3 removed; labels b3, gate, m2, wp-07 | 07b-13 (GATE-VALUE-01 contrasts, OPEN-THESIS-1) |
| BD-264 | ff-bd-264-afy9 | 15422 | 02b-11, 07a-64, 07b-01, 07b-15 | 2/2 | none | open-b3 removed; labels b3, gate, m2, wp-07 | none |
| BD-265 | ff-bd-265-2jsb | 13877 | 06b-01 | 0/0 | 07b-16 | open-b3 kept; labels b3, m1, open-b3, wp-07 | 07b-16 item (4) (live-agent operator and budget, OPEN-GYM-7) |
| BD-266 | ff-bd-266-gl3a | 17675 | 06b-01, 07b-04, 07b-17 | 2/2 | none | open-b3 removed; labels b3, m2, wp-07 | none |
| BD-267 | ff-bd-267-ha9q | 14541 | 06b-01, 07b-18 | 1/1 | none | open-b3 removed; labels b3, m2, wp-07 | none |
| BD-269 | ff-bd-269-jyib | 18372 | 05b-08, 05b-19, 06b-01, 07b-04 | 1/1 | none | open-b3 removed; labels b3, m1, wp-07, wp-exit | none |
| BD-730 | ff-bd-730-uifw | 25074 | 07a-01, 07a-02, 07a-03, 07a-12, 07a-17, 07b-14, 08-17 | 7/7 | none | open-b3 removed; labels b3, m1, wp-07 | none |
| BD-732 | ff-bd-732-90ve | 29517 | 07a-02, 07a-03, 07a-17, 07a-18, 07a-30, 07a-37, 07a-47, 07a-80, 07b-06, 07b-10, 07b-11, 07b-14 | 12/12 | 07a-85 | open-b3 kept; labels b3, m1, open-b3, wp-07 | none |
| BD-881 | ff-bd-881-4buc | 14061 | 07a-01, 07b-10, 08-82 | 3/3 | none | open-b3 removed; labels b3, gate, m1, wp-07 | none |
| BD-882 | ff-bd-882-z456 | 17522 | 07a-01, 07b-11, 08-82 | 3/3 | none | open-b3 removed; labels b3, gate, m1, wp-07 | none |

## Late register entries and router re-runs

- **B3D-WP-06b-01** (unarmed kills and decision entries) was decided while WP-07b was being applied. BD-255 had
  already been applied with OPEN-B3 06b-01, so it was re-applied. BD-259 was rebased before its first apply.
  BD-265, BD-266, BD-267 and BD-269 were written against it.
- **WP-09 and WP-06 batches** (applied by the lead mid-pass) added nine WP-07a route rows: BD-230 B3D-WP-09-12;
  BD-235 B3D-WP-06a-27; BD-236 B3D-WP-06a-12; BD-245 B3D-WP-09-26 and -76; and BD-246 B3D-WP-09-04, -63, -66 and
  -76. The same batch changed BD-246's done_when (B3D-WP-09-04's lead patch). BD-246 was re-snapshotted, its first
  snapshot is kept in `now_v1/`, and its acceptance prefix is the new done_when.
- WP-07b's route was unchanged by the re-run.

## Owner inputs recorded (Considerations, "Owner input required before …")

- **BD-260 and BD-261 (B3D-WP-08-82, OWNER ACTION, money).** Owner input required before either campaign starts:
  whether the 41.8 core-h GATE-CAL campaign (3,500 worlds) is affordable. Until then GATE-CAL-01/02 stay Pending
  with R and N fixed, and the campaign acceptance items stay unmet. (`B3_OWNER_QUEUE.md` already lists it under
  the WP-08 rulings.)
- **BD-263 (B3D-WP-07b-13, OPEN-THESIS-1).** Owner input required before GATE-VALUE-01 freezes: the eight
  contrasts (lever, comparator, condition), each contrast's [lo, hi] support and enclosure slack on FS-1, and the
  `fs1-value-robust` task row. The owner queue's default proposal (2 levers × 4 conditions against the strongest
  applicable baseline; annualized = PV ÷ 15.37245) is quoted as a proposal only. Until the owner rules, the task is
  not frozen and no α is spent. The request has no register entry, so no LEAD DECISION line is written for it; the
  OPEN-B3 line was replaced by the owner item (the WP-00/WP-03 precedent) and `open-b3` was removed.
- **BD-265 (B3D-WP-07b-16 item (4), OPEN-GYM-7).** Owner input required before the first live campaign opens: who
  runs the live agent and from which budget. Until then the live-lane budget is 0, no live campaign runs, and
  BET-GYM-1 stays Pending with D = 0. Items (1), (2), (3) and (5) of the same request stay OPEN-B3, so `open-b3` is
  kept.
- **BD-252 (B3D-WP-07a-64, OPEN-DATA-9).** The OPEN-DATA-9 owner names the confinement mechanism, and the record
  names it. Until then the decided default applies: a Linux network namespace with no interfaces, and a macOS sandbox
  that denies network*. The decision supplies this default, so nothing blocks the bead and no "Owner input required"
  item is written.

## ASSUMED placeholders (replaceable by the gym lead before freeze)

Every `LEAD DECISION` item for these decisions says that the values are ASSUMED gate-fixture values, that the gym
lead may replace them before freeze, and that a later change is a new revision or task row:

- mb-1 / mb-confirm (B3D-WP-07a-02): BD-230, BD-235, BD-236, BD-239, BD-240, BD-241, BD-242, BD-244, BD-245, BD-247, BD-250, BD-251, BD-253, BD-254, BD-255, BD-256, BD-257, BD-258, BD-730, BD-732.
- identifiability-probe inputs (B3D-WP-07a-30): BD-231, BD-236, BD-239, BD-240, BD-732.
- the BL-2 card (B3D-WP-07a-34): BD-238.
- baseline tuning (B3D-WP-07a-35): BD-238, BD-258.
- `mb-req-1` (B3D-WP-07a-37): BD-239, BD-240, BD-262, BD-732.
- the BL-NIPF discount (B3D-WP-07a-61): BD-248.
- `tools/assumed.py` finds the note in every one of these items.

## Decisions not applied as written, and readings the lead should confirm

### WP-07b

1. **BD-255, POWER-01 n.** The FAM-01 cases use the POWER-01 design n, but BD-255 does not reach BD-256 (checked
   with `br dep list`). B3 reading: BD-255 computes n with BD-240's power register. No edge was added; the lead may
   add BD-255 → BD-256 (no cycle).
2. **Unarmed kills outside B3D-WP-06b-01's list.** The entry lists KILL-WOOD-1, KILL-WOOD-2, KILL-FCST-2,
   KILL-CAL-1, KILL-SUB-CLOSURES and M1 KILL-GROW-COST. Three gym kills also fit its definition (a kill checked at a
   milestone that no registered run arms there): KILL-GYM-6 (BD-255, M1), KILL-GYM-4 (BD-265, M1) and KILL-GYM-FAM's
   M2 leg (BD-266; §37 now reads "M1 M2"). Each bead applies the general rule: a KillAssessment at
   `docs/delivery/kills/<KILL>/<digest>.json` and a decision entry under `docs/delivery/decisions/`. The lead should
   confirm this and name the binder (BD-349 for M1, BD-348 for M2).
3. **Bet outcomes.** BET-GYM-1, BET-GYM-3 and BET-GYM-4 outcomes are written as `docs/adr/<BET>.md`, under
   B3D-WP-06b-01's "a bet's outcome is docs/adr/<ID>.md". The per-run data sits in a P-8 evidence object in CAS
   that the ADR cites.
4. **BD-253 / BD-262, M2 run rows.** B3D-WP-07b-01 gives the M2 PX-01 and POSCTL-01 re-runs scope `FS-1`, but does
   not say which bead registers those M2 runs. B3 reading: BD-262 registers them (with COST-01) before its first M2
   run, and BD-253 and BD-247 register only their M1 `micro-basket` runs.
5. **BD-261, lane-shaped null pairs (B3D-WP-08-86).** The entry has BD-261 regenerate correctly specified pairs at
   each chosen lane's shape, but it names no container. B3 reading: one retained CAS object per lane, cited by
   digest and read by BD-295. Also, B3D-WP-07b-09 runs the suite on the stack only, so the null rows' `foil` vectors
   are empty (B3 reading of the CalWorldRow fields).
6. **BD-262, FS-1 POSCTL law.** B3D-WP-07a-60 enumerates the POSCTL law on mb-1 only, while B3D-WP-07b-12 re-uses
   BD-247's design on the `fs1-posctl` rows. B3 reading: the same lattice construction on FS-1, with J and
   comparators from `fs1-px`. The FS-1 lattice law must be frozen before the first M2 POSCTL task, and the register
   does not enumerate it.
7. **BD-267, reinvestment share.** B3D-WP-07b-18 names the capital switch ("reinvests a fixed share of net cash …
   within the synthetic Mandate's budget bounds") but gives no share and no bounds. BD-267 freezes both values in
   the factorial plan before M2 data. The lead may want to pin them.
8. **BD-732, `scope`.** The done_when lists "scope" among each fixture's fields, but §27.12's fenced schema comments
   `scope` out pending B3D-WP-07a-85. Until the lead decides, BD-732 writes no `scope` key; the carry basis, units,
   money basis, discount convention and target class live in each row's derivation and fixture bytes. This closes
   when 07a-85 is decided.
9. **BD-264, Goal narrowed.** The Goal still listed "the M2 additions". It now matches the narrowed done_when
   (B3D-WP-07b-15): BD-252's registered battery on a fresh M2 scope, with no M2-only rows.
10. **BD-269, BD-187 note corrected.** The bead said BD-187 "may take an edge to this exit". B3D-WP-05b-19 decides
    there is no such edge, because no sealed world is needed. `br dep list` confirms that neither BD-177 nor BD-187
    reaches BD-269.
11. **BD-260 / BD-261, owner money action.** B3D-WP-08-82's OWNER ACTION is written as an owner input (above), not
    as OPEN-B3, so `open-b3` is off both beads.

No WP-07b decision was left unapplied. The OPEN-B3 lines kept are B3D-WP-07a-85 (BD-732), B3D-WP-07a-86 (BD-253,
BD-254, BD-255) and B3D-WP-07b-16 items (1), (2), (3) and (5) (BD-265). None of them has a register entry.

### WP-07a (from the worker's flags file)

Lane WP-07a: 21 beads applied; all have `b3` as a label. `verify.py WP-07a` reports 0 beads with problems. The router was re-run into `route_a_now.txt`: 170 rows, every one folded. `assumed.py` finds the gym-lead replace note on every ASSUMED item. OPEN-B3 is kept only for ids that have no register entry:
- B3D-WP-07a-85 on BD-243;
- B3D-WP-07a-86 on BD-244;
- B3D-WP-07a-87 on BD-233 and BD-241.

The final check found no `### B3D-WP-07a-85`, `-86` or `-87` entry in `planning/beads/B3_DECISIONS.md`.

#### 1. Decisions not applied as written

- **BD-230, B3D-WP-07a-20.** The decision fixes SameDateRank phases 0 to 4 but not how a decoder treats a larger phase byte. No refusal code was invented. The bead records the gap in Considerations as "Flag for the lead: phase range".
- **BD-235, B3D-WP-07a-27 (`gym.gen`).** B3D-WP-07a-27 names the KernelRow `gym.gen`, but B3D-WP-02a-11's Slug grammar (`[a-z0-9]+(-[a-z0-9]+)*`) has no dot. The row is added as `gym.gen` exactly as decided. If BD-066's slug check refuses it (218), the lead picks the spelling.
- **BD-238, B3D-WP-07a-36.** The decision reverses a pre-pass test. `new_row_without_new_lineage_fails` became `new_uncited_row_passes`, because the decision lets a new uncited row pass. The old name is gone on purpose.
- **BD-246, B3D-WP-07a-15 against -51 and -53.** The decisions conflict:
  - 07a-15 has BD-246 supply Sim Mandates for the 305 check.
  - 07a-51 leaves the S0 `Mandate` type to BD-390 (M2).
  - 07a-53 lists Sim's release paths as only Token/Dual plus EpisodeRelease.

  Interim B3 reading: a Sim Mandate is an episode-scoped harness fixture (BD-303's MandateId plus the action bounds BD-231's Authority check reads). It gates actions (305), not releases, and it is not the S0 Mandate DTO.
- **BD-248, B3D-WP-07a-61.** The decision names neither the `fs1-value-nipf` endpoint nor the number for the gym-lead discount. BD-248 freezes both with the task row and the card, and the gym lead reviews them. Nothing was invented.
- **BD-250, B3D-WP-07a-62 with -02.** The KILL-GYM-1 gap needs V(BL-7) on `mb-confirm`, but mb-confirm's slate lists BL-7 as KA-only (617 outside known-answer worlds). Interim B3 reading: BL-7 is evaluated on mb-1 only as the oracle numerator, because mb-1's inputs are BD-732 `ka-input` rows. It is never a comparator.

#### 2. B3 readings (marked "B3 reading" in the bead text)

- **BD-230, B3D-WP-09-12.** The what, fix_hint and alternatives text filled in for refusals 601 to 628.
- **BD-231.** The decided trace entries (Leak, ActionLogged) are FMT-GYMTRACE-1 entries that BD-233 owns, but BD-231 comes earlier. BD-231 emits them through an `EnvEvent` that BD-233 encodes. This resolves bead order without adding an edge.
- **BD-233.** The preimage of FaultId.
- **BD-234.** Use of the BL-4 fixture copy: the interpreter's tests run before BD-238 exists.
- **BD-236.**
  - League seats and their order, and the league's use of BD-238 artifacts, which come later in bead order.
  - mb-1's OwnImpact flows are read from the BD-732 `ka-input` rows.
- **BD-237.** core_s is `Budget.core_s`.
- **BD-238.** The role mapping of the slate rows.
- **BD-239 and BD-251.** mb-1's V_cont grid is the FS-1 ContinuationSpec grid, which B3D-WP-07a-02 does not name.
- **BD-240 and BD-242.** The `ScreeningHook` method signature:
  - `fn relabel_sensitive(&self, candidate: &PolicyArtifact, smoke: &[TraceRoot]) -> DetectorStatus`;
  - the constructor is `ConfirmationService::new(sealer, runtime, hook: Box<dyn ScreeningHook>)`.

  B3D-WP-07a-43 fixes only the trait and the guard at construction. The implementers are BD-240's fixture hook and BD-242's `RelabelPredicate`.
- **BD-245.**
  - The `gym campaign open|close` leaf checks `runs_as` and hands off to the sealer-local `fforest-sealer campaign open|close` (B3D-WP-02b-06(b)).
  - The read/explain split: `explain` for `gym mark explain` and `gym detectors explain`, `read` for the other rows, `decision whatif` included.
- **BD-246.**
  - The Sim Mandate form (see section 1).
  - The method shapes of the occurrence-state trait, `impl OccurrenceState for SimOutboxAdapter { state, amend }`. BD-306 fixes the real name and signature (B3D-WP-09-63).
- **BD-250.** BL-7 on mb-1 as the oracle numerator (see section 1).

#### 3. Edges added

None. Every route row's required edge was already in br:
- BD-240 → BD-241;
- BD-241 → BD-235;
- BD-247 → BD-241, which is the lead's edge.

These links are reached through existing paths, checked with `reach.py`:
- BD-245 reaches BD-220 through BD-229 after B3D-WP-07a-49;
- BD-246 reaches BD-303, BD-306 and BD-307;
- BD-252 reaches BD-735.

#### 4. Beads tightened for size

- **BD-230, at 39,998 bytes.** Trimming passes brought it under 40,000 without dropping any value, test or requirement. A test name lost in trimming was restored through a "These replace …" sentence, and `testdiff.py` shows no missing names.

No other bead needed trimming. The largest are BD-240 (38,066 bytes), BD-233 (33,297) and BD-235 (32,318).

#### Other notes

- At the parent's request, the ASSUMED notes were re-applied to the LEAD DECISION items for:
  - BD-235 B3D-WP-07a-02;
  - BD-239 B3D-WP-07a-30 and -37;
  - BD-240 B3D-WP-07a-02, -30 and -37;
  - BD-248 B3D-WP-07a-61.

  Lines in BD-242, BD-244, BD-245 and BD-248 were rewrapped so that "gym lead may replace" sits on one line, and those beads were re-applied.
- Owner input: the only one is in BD-252. The OPEN-DATA-9 owner names the confinement mechanism, and the record uses the decided default until then: a Linux network namespace with no interfaces, and a macOS sandbox that denies network*.
