# B3 apply pass: lane WP-11b (2026-11-29)

Marching order `planning/beads/br_lanes/MO_B3_APPLY.md`. Lane beads: BD-374 to BD-389, BD-542, BD-580 and BD-800 to
BD-803, plus BD-845 (23 beads). Inputs: `b3_route.py --lane WP-11b` (105 route rows at push time; 102
when the pass began, plus three routed later: BD-845 B3D-WP-11a-15, BD-377 B3D-LEAD-22c and BD-580 B3D-LEAD-22d),
`planning/beads/B3_DECISIONS.md` and the assembled plan (`$BUILD_SSD/tmp/brconv/b3/WP-11b/apply/plan_now.md`).
Scratch: `$BUILD_SSD/tmp/brconv/b3/WP-11b/`.

Each bead was updated with a single `br update <id> --description-file ... --acceptance-criteria ... --remove-label
open-b3 --no-auto-import --no-auto-flush --json`. Before the push, all 23 beads were re-shown
(`show_prepush.json`). Only BD-580 had changed: the lead's B3D-LEAD-22d done_when patch, which drops 402. Every bead
was rebuilt on the current br text, so each acceptance prefix equals br's current done_when. Every route row has a
`LEAD DECISION <req_id>` line in Pinned specifics, and Scope, Interfaces, Tests and the "Added by B3" items were
updated to match. The decided refusal codes have their tests:
- 423 AutomatonWithdrawn, on BD-803's `transition` and `list`: `automaton_withdrawn_423` and the mirror, relief-batch
  and fallbacks_active tests;
- 719 ProbabilityWithoutJointLaw, on BD-845's `propose` row: `schedule_propose_lists_719`.

The B3D-LEAD-20c edge BD-388 → BD-803 was already in br, both before and after the push, so no `br dep add` was run.

Finish: `br sync --flush-only --json` succeeded (645 issues, no errors). `br_check.py --phase B3` reports 4 problems
(BD-092, BD-283 and BD-297, all other lanes), none naming a WP-11b bead
(`$BUILD_SSD/tmp/brconv/b3/WP-11b/check_apply.md`). `check_open_b3.py` lists no WP-11a or WP-11b row.

## Per bead

| Bead | br id | Requests folded (OPEN-B3 removed) | Route rows applied | OPEN-B3 left | Label | Bytes |
|---|---|---|---|---|---|---|
| BD-374 | ff-bd-374-bsyj | 11b-03, 11b-04, 11b-05, 11b-06 | 4: 11b-03, 11b-04, 11b-05, 11b-06 | none | open-b3 removed | 21,960 |
| BD-375 | ff-bd-375-6aoj | 11a-42, 11a-44, 11a-46, 11a-47, 11a-48, 11b-01, 11b-07 | 8: 00F-a, 11a-42, 11a-47, 11a-48, 11a-44, 11a-64, 11b-01, 11b-07 | none | open-b3 removed | 18,228 |
| BD-376 | ff-bd-376-gato | 11a-49, 11a-51, 11a-52, 11b-01, 11b-08 | 6: 00F-a, 11a-51, 11a-52, 11a-49, 11b-01, 11b-08 | none | open-b3 removed | 15,795 |
| BD-377 | ff-bd-377-j6jx | 04-17, 11b-01, 11b-05, 11b-09 | 8: 00F-a, 11b-01, 11b-02, 11b-05, 11b-06, 11b-09, 11b-32, LEAD-22c | none | open-b3 removed | 19,065 |
| BD-378 | ff-bd-378-xotf | 04-17, 11b-10 | 1: 11b-10 | none | open-b3 removed | 12,123 |
| BD-379 | ff-bd-379-54l8 | 11b-01 | 0: - | none | open-b3 removed | 9,158 |
| BD-380 | ff-bd-380-yu12 | 04-13, 07a-28, 11b-03, 11b-11, 11b-12, 11b-13 | 5: 04-13, 11b-03, 11b-11, 11b-12, 11b-13 | none | open-b3 removed | 30,102 |
| BD-381 | ff-bd-381-cclf | 11b-03, 11b-14 | 3: 11b-03, 11b-14, 11b-30 | none | open-b3 removed | 16,681 |
| BD-382 | ff-bd-382-q5k4 | 07a-37, 11a-41, 11b-03, 11b-33, 11b-34, 11b-35, 11b-36 | 7: 11a-58, 11a-61, 11b-03, 11b-33, 11b-34, 11b-35, 11b-40 | none | open-b3 removed | 32,998 |
| BD-383 | ff-bd-383-7g00 | 11b-01, 11b-16 | 3: 00F-a, 11b-01, 11b-16 | none | open-b3 removed | 10,641 |
| BD-384 | ff-bd-384-eld9 | 04-17, 11b-01, 11b-17 | 3: 00F-a, 11b-01, 11b-17 | none | open-b3 removed | 14,106 |
| BD-385 | ff-bd-385-5a9h | 11a-56, 11b-01, 11b-19 | 4: 00F-a, 11a-56, 11b-01, 11b-19 | none | open-b3 removed | 15,820 |
| BD-386 | ff-bd-386-qya6 | 11a-57, 11a-61, 11b-01, 11b-38, 11b-39 | 5: 00F-a, 11a-57, 11a-61, 11b-01, 11b-39 | none | open-b3 removed | 19,601 |
| BD-387 | ff-bd-387-569t | 11b-01, 11b-35, 11b-39 | 4: 00F-a, 11b-01, 11b-35, 11b-39 | none | open-b3 removed | 13,008 |
| BD-388 | ff-bd-388-k7uc | 04-17, 11b-01, 11b-33, 11b-40, 11b-41 | 6: 11b-01, 11b-33, 11b-34, 11b-40, 11b-41, LEAD-20c | none | open-b3 removed | 15,596 |
| BD-389 | ff-bd-389-uq4p | 06a-45, 10-04, 11a-85, 11b-01, 11b-17, 11b-38 | 3: 00F-a, 11b-17, 11b-41 | none | open-b3 removed | 15,312 |
| BD-542 | ff-bd-542-vttk | 11b-42 | 2: 11a-05, 11b-42 | none | open-b3 removed | 17,181 |
| BD-580 | ff-bd-580-srii | 11a-55, 11b-02, 11b-14, 11b-15, 11b-18, 11b-32 | 7: 11a-55, 11b-02, 11b-14, 11b-15, 11b-18, 11b-30, LEAD-22d | none | open-b3 removed | 17,803 |
| BD-800 | ff-bd-800-j8xu | 11b-02, 11b-03, 11b-11, 11b-18 | 4: 14-07, 11b-02, 11b-03, 11b-11 | none | open-b3 removed | 17,315 |
| BD-801 | ff-bd-801-cvvp | 10-08, 11a-65, 11b-02, 11b-03, 11b-43 | 4: 00F-a, 11b-02, 11b-03, 11b-43 | none | open-b3 removed | 24,074 |
| BD-802 | ff-bd-802-a4r5 | 11b-03, 11b-37 | 2: 11b-03, 11b-37 | none | open-b3 removed | 13,351 |
| BD-803 | ff-bd-803-hujc | 09-05, 11a-58, 11a-65, 11b-02, 11b-31, 11b-32, 11b-36 | 9: 11a-57, 11a-58, 11b-02, 11b-31, 11b-35, 11b-36, 11b-37, 11b-41, LEAD-20b | none | open-b3 removed | 24,736 |
| BD-845 | ff-bd-845-x8aw | 09-05, 11a-01, 11a-04, 11a-15, 11a-81, 11b-30, 11b-32 | 7: 11a-04, 11a-06, 11a-07, 11a-81, 11b-30, LEAD-20a, 11a-15 | none | open-b3 removed | 23,507 |

Ids drop the `B3D-WP-` / `B3D-` prefix. Labels: `open-b3` was removed from all 23 beads, and none keeps it.

## Lead instructions carried out

- **B3D-LEAD-20b (BD-803).** AutomatonWithdrawn is FFOREST-REF-423 (exit 3, §23.5), with fix_cmd `fforest obligations
  req list`. `transition` and `list` refuse it while the latest KILL-OBL-1 assessment is other than ConfirmedUseful
  and no later ConfirmedUseful re-entry exists. In that state:
  - the CELL-OBL appender writes no relief batch;
  - envelopes and doctor list the KILL-OBL-1 Fallback in `fallbacks_active`;
  - the read-only mirror (`req list`, `req show`, `req matrix`, `exemption check`, `liability show`) keeps serving.

  BD-803 completes the refusals.toml fields of 408, 409, 413 and 423. BD-801's contract Refusals section cites 423.
- **B3D-LEAD-20a (BD-845).** The `schedule propose` row lists 719, with exit 3 in `exits`.
- **B3D-LEAD-20c.** BD-388 → BD-803 is present (checked in `show_prepush.json` and `show_after.json`).
- **The 11b-30 reading.** A row registered before its library exists stays `["locked-name"]` (322) until its adapter
  lands, and the library bead writes the adapter. Where it was applied:
  - BD-845: all six rows stay locked until BD-364;
  - BD-580: `risk cvar` stays locked until BD-381;
  - BD-381: writes the `risk cvar` adapter.

  BD-804 was not edited (see item 1 below).
- **B3D-WP-11a-15.** The brief said to keep it open on BD-845. The lead then accepted it (batch LEAD-22) and routed it
  to BD-845 in this lane, so it was folded:
  - `--plan <plan-ref>` on `check` and `certify`;
  - next_actions use `<plan-ref>`;
  - `check` and `certify` add 218.

  The same batch's late WP-11a rows were applied in lane WP-11a (see the "Late routes" section of B3_APPLY_WP-11a.md).
- **B3D-LEAD-22c (BD-377).** `mill kiln run` uses `[verb.mcp]` profile finance. **B3D-LEAD-22d (BD-580).** No M2 row lists
  402. The earlier flag that the done_when still listed 402 is resolved by the lead's done_when patch.
- **00F-a gate wording.** Applied on the gate beads BD-375 to BD-377 and BD-383 to BD-388, on the
  sub-exit BD-379, on BD-389 and on BD-801 (contract gate citations), in the 11b-01 form: BD-007 seeds the nine WP-11b gate rows at commit 1, and each run bead adds its slot with `xtask gate
  record <GATE> --register <row.toml>` before its first run (240/8 for a malformed, duplicate or after-first-run row).
  BD-389 lists the slot owners:
  - SCHED-CHECK-01: BD-360 registers it;
  - SCHED-SOLVE-01: BD-362 registers the row and BD-363 the slot;
  - SCHED-YIELD-01: seeded with runs [], and BD-364 adds the slot.

## Decisions not applied, or readings to confirm: flagged for the lead

1. **BD-804 (lane WP-15b) not edited.** B3D-WP-11b-30's text names BD-474 (`risk contrast`) and BD-475 (insurance,
   transmission) as the M3 risk adapter writers. B3D-WP-15b-20 reverses the order: BD-804 depends on BD-474 and BD-475
   (edges already in br), and its patched done_when says BD-804 writes the three adapters. The two decisions disagree
   on who writes the M3 risk adapters, so no 11b-30 note was added. BD-804's own WP-11b rows (11b-02, -15, -18, -32)
   are routed to lane WP-15b and are still pending there. BD-804 was last updated in br at 19:41Z, after this pass's
   baseline, so editing it here would also have raced the WP-15b work.
2. **00F-a sweep vs B3D-WP-11b-01 (BD-377 and BD-389).** The 00F-a route row for BD-377 says "GATE-MILL-02 is not
   seeded, so this bead registers the row". B3D-WP-11b-01 says BD-007 seeds the nine WP-11b gate rows, GATE-MILL-02
   included. The bead follows 11b-01 (seeded row; the bead adds its slot). BD-389's 00F-a row has the same split for
   its gate list.
3. **BD-375 / B3D-WP-11b-07.** 11b-07 names the B3D-WP-11a-48 triggers for 175. The planted copies follow
   B3D-WP-11a-47's three decision-basis mixes, which is what 11b-07's "three decision-basis mixes" lists.
4. **BD-384 alpha.** B3D-WP-11b-01 makes GATE-RISK-BACKBONE-01's row `alpha` null, with the per-check level in the
   threshold. The bead keeps `alpha_run 0.05` for run 1 and the re-run α/[(j−1)j] rule from its own text. Confirm
   that the two can coexist.
5. **BD-388 KillAssessment outcome.** A fired KILL-OBL-1 is recorded as `ConfirmedHarmful`. This is my reading of the
   B3D-WP-04-86 precedence, and support, nulls, disposition and reentry follow it.
6. **BD-380 cover class.** The B3D-WP-04-13 LandbaseView has no cover-class method. The bead reads `stand_site`,
   and says a lead ruling is needed if `stand_site` does not carry the class.
7. **BD-542 confined_to.** The value is `fforest-market::regime::slate::milp` before BD-365's move and
   `fforest-schedule::milp` after it. Neither B3D-WP-11b-42 nor B3D-WP-11a-05 says who rewrites the FF-SCI-00 row at
   the move.
8. **BD-845 input_schema id.** B3D-WP-11a-04 and -11b-30 say "the p.toml schema" but give no schema id string. The row
   text cites the schema that BD-364 documents in the regime CONTRACT.md, and no id was invented.
9. **BD-802 window.** The legal meaning of the indemnity window stays an Owner action. Until the owner rules, the
   default is `[closing, closing + min(duration, survival)]`, as B3D-WP-11b-37 says.
10. **Cross-lane (BD-353, WP-11a).** BD-353's Considerations note says "flagged for the lead (B3_APPLY_WP-11b.md)". The
    full flag is item 8 of B3_APPLY_WP-11a.md. Under B3D-WP-11a-15 the K3 enumerator returns a selection, but its
    `receipt` field and its checker calls need a PlanRef whose `policy` only BD-364's S1 compile produces. How the K3
    search runs the checker before that compile is not stated.

## Scratch

- Specs: `$BUILD_SSD/tmp/brconv/b3/WP-11b/apply/spec_*.py`. Outputs: `.../apply/out/BD-*.md` and
  `.acc.txt`.
- Snapshots: `.../apply/show_before.json`, `show_prepush.json` and `show_after.json`. Routes: `route.tsv` (start)
  and `route_now.tsv` (push time).
- `check_open_b3.py` output: `$BUILD_SSD/tmp/brconv/b3/WP-11b/open_b3.tsv`.
