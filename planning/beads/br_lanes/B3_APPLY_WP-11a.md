# B3 apply pass: lane WP-11a (2026-11-29)

Marching order `planning/beads/br_lanes/MO_B3_APPLY.md`. Lane beads BD-350 to BD-373 (24 beads). Inputs:
`b3_route.py --lane WP-11a` (168 route rows, plus 15 late rows routed after the first push: 183 in all), `planning/beads/B3_DECISIONS.md` and the assembled plan
(`$BUILD_SSD/tmp/brconv/b3/WP-11a/apply/plan_now.md`). Scratch: `$BUILD_SSD/tmp/brconv/b3/WP-11a/`.

Each bead was updated with `br update <id> --description-file ... --acceptance-criteria ... --no-auto-import
--no-auto-flush --json`. The baseline `updated_at` was re-checked before the push, and no bead had changed. The
acceptance prefix equals br's current done_when on every bead. Every route row has a `LEAD DECISION <req_id>` line
in Pinned specifics, and the Scope, Interfaces, Tests and "Added by B3" items were updated to match. No dependency
was added: the one route edge in this lane (BD-366 → BD-139, B3D-WP-11a-84) is already in br.

Finish: `br sync --flush-only --json` succeeded (645 issues, no errors). `br_check.py --phase B3` reports 22 problems,
none naming BD-350 to BD-373 (`$BUILD_SSD/tmp/brconv/b3/WP-11a/check_apply.md`).

## Per bead

| Bead | br id | Requests folded (OPEN-B3 removed) | Route rows applied | OPEN-B3 left | Label | Bytes |
|---|---|---|---|---|---|---|
| BD-350 | ff-bd-350-3wvw | 04-31, 04-34, 05b-12, 06a-26, 06a-45, 11a-01, 11a-02, 11a-03, 11a-04, 11a-05, 11a-06, 11a-07, 11a-10, 11a-16, 11a-17, 11a-24 | 17: 04-13, 04-34, 06a-45, 06a-47, 11a-01, 11a-02, 11a-04, 11a-05, 11a-06, 11a-11, 11a-12, 11a-13, 11a-16, 11a-22, 11a-23, 11a-15 (late), 04-103 (late) | 06a-47-type, 15a-21-conflict | open-b3 kept | 39,813 |
| BD-351 | ff-bd-351-jlwd | 04-13, 04-39, 04-84, 07a-33, 11a-01, 11a-02, 11a-10, 11a-11, 11a-12, 11a-13, 11a-76, 11a-15 | 10: 04-39, 04-99, 11a-01, 11a-02, 11a-10, 11a-11, 11a-12, 11a-13, 15a-04, 11a-15 (late) | none | open-b3 removed | 29,928 |
| BD-352 | ff-bd-352-vgso | 04-39, 05b-12, 11a-02, 11a-10, 11a-11, 11a-12, 11a-14 | 6: 11a-02, 11a-10, 11a-11, 11a-12, 11a-14, 15a-21 | 15a-21-conflict | open-b3 kept | 23,269 |
| BD-353 | ff-bd-353-l3j1 | 04-84, 11a-07, 11a-14, 11a-18, 11a-19, 11a-20, 11a-75, 11a-76, 11a-15 | 7: B3D-LEAD-20a, 11a-07, 11a-14, 11a-18, 11a-19, 11a-75, 11a-15 (late) | 11a-07-builder | open-b3 kept | 21,039 |
| BD-354 | ff-bd-354-7q4o | 06a-10, 11a-07, 11a-09, 11a-21, 11a-22, 11a-15 | 5: B3D-LEAD-20a, 11a-07, 11a-21, 11a-22, 11a-15 (late) | 11a-07-builder | open-b3 kept | 23,890 |
| BD-355 | ff-bd-355-ezto | 11a-14, 11a-17, 11a-18, 11a-23, 11a-73 | 6: 11a-14, 11a-17, 11a-18, 11a-22, 11a-23, 11a-73 | none | open-b3 removed | 19,848 |
| BD-356 | ff-bd-356-bxg9 | 11a-14, 11a-17, 11a-70, 11a-71, 11a-72, 11a-73, 11a-80 | 8: 11a-05, 11a-14, 11a-17, 11a-70, 11a-71, 11a-72, 11a-73, 11a-80 | none | open-b3 removed | 24,834 |
| BD-357 | ff-bd-357-qahf | 11a-14, 11a-18, 11a-19, 11a-20, 11a-23, 11a-70, 11a-74, 11a-75 | 6: 11a-14, 11a-17, 11a-18, 11a-20, 11a-23, 11a-74 | none | open-b3 removed | 18,528 |
| BD-358 | ff-bd-358-ncx6 | 04-31, 06b-05, 07a-33, 11a-01, 11a-08, 11a-16, 11a-22, 11a-23, 11a-24, 11a-15 | 8: 04-31, 11a-01, 11a-08, 11a-21, 11a-22, 11a-23, 11a-75, 11a-15 (late) | 11a-08-producer, 11a-21-edge, 11a-75-code | open-b3 kept | 22,305 |
| BD-359 | ff-bd-359-al6z | 11a-07, 11a-13, 11a-25, 11a-26 | 4: B3D-LEAD-20a, 11a-07, 11a-13, 11a-25 | 11a-07-builder | open-b3 kept | 20,038 |
| BD-360 | ff-bd-360-f7dx | 04-84, 06a-36, 11a-03, 11a-09, 11a-16, 11a-20, 11a-73, 11a-75, 11a-76, 11a-86 | 10: 00F-a, 04-73, 04-84, 11a-09, 11a-11, 11a-16, 11a-20, 11a-73, 11a-75, 11a-86 | none | open-b3 removed | 22,880 |
| BD-361 | ff-bd-361-gc51 | 04-10, 06b-01, 11a-77 | 2: 11a-77, 11a-15 (late) | none | open-b3 removed | 12,257 |
| BD-362 | ff-bd-362-k062 | 11a-14, 11a-70, 11a-71, 11a-72, 11a-78, 11a-80, 11a-86 | 9: 00F-a, 11a-14, 11a-70, 11a-71, 11a-72, 11a-78, 11a-79, 11a-80, 11a-86 | none | open-b3 removed | 16,419 |
| BD-363 | ff-bd-363-4q6b | 06b-01, 11a-14, 11a-70, 11a-71, 11a-72, 11a-78, 11a-79, 11a-80, 11a-86 | 8: 00F-a, 11a-14, 11a-70, 11a-71, 11a-72, 11a-78, 11a-79, 11a-86 | none | open-b3 removed | 17,461 |
| BD-364 | ff-bd-364-1mx3 | 11a-01, 11a-02, 11a-04, 11a-81, 11a-85 | 15: 00F-a, 11a-01, 11a-02, 11a-04, 11a-06, 11a-08, 11a-12, 11a-13, 11a-21, 11a-25, 11a-77, 11a-81, 11b-30, 11a-15 (late), LEAD-22b (late) | none | open-b3 removed | 24,538 |
| BD-365 | ff-bd-365-93zb | 00-03, 06a-26, 11a-01, 11a-05, 11a-82, 11a-83 | 5: 06a-26, 11a-01, 11a-05, 11a-19, 11a-83 | none | open-b3 removed | 15,055 |
| BD-366 | ff-bd-366-apsj | 04-10, 04-60, 11a-04, 11a-23, 11a-71, 11a-74, 11a-84 | 7: 11a-12, 11a-13, 11a-23, 11a-71, 11a-84, 11a-15 (late), LEAD-22b (late) | none | open-b3 removed | 15,721 |
| BD-367 | ff-bd-367-batz | 11a-53, 11a-54, 11a-55, 11a-56 | 6: 11a-53, 11a-54, 11a-55, 11a-56, 11b-03, LEAD-22d (late) | none | open-b3 removed | 27,024 |
| BD-368 | ff-bd-368-e7im | 11a-57, 11a-58, 11a-59, 11a-61, 11a-65 | 6: 11a-58, 11a-59, 11a-61, 11a-65, 11b-03, 11b-33 | none | open-b3 removed | 28,744 |
| BD-369 | ff-bd-369-2zjn | 06b-01, 11a-79, 11a-80, 11a-86 | 2: 00F-a, 11a-86 | none | open-b3 removed | 14,406 |
| BD-370 | ff-bd-370-hou9 | 00-07, 00-08, 06a-09, 06a-29, 11a-40, 11a-41, 11a-60, 11a-62, 11a-63, 11a-82 | 9: 00F-a, 09-12, 11a-40, 11a-41, 11a-45, 11a-48, 11a-60, 11a-62, 11a-63 | none | open-b3 removed | 33,727 |
| BD-371 | ff-bd-371-aopl | 11a-42, 11a-43, 11a-44, 11a-45, 11a-60, 11a-62, 11a-63, 11a-64 | 10: 11a-40, 11a-42, 11a-43, 11a-44, 11a-45, 11a-60, 11a-62, 11a-63, 11a-64, LEAD-22c (late) | none | open-b3 removed | 25,768 |
| BD-372 | ff-bd-372-f9i1 | 11a-45, 11a-46, 11a-47, 11a-48, 11a-62, 11a-64 | 8: 11a-40, 11a-45, 11a-46, 11a-47, 11a-48, 11a-62, 11a-64, LEAD-22c (late) | none | open-b3 removed | 24,357 |
| BD-373 | ff-bd-373-3s1t | 11a-45, 11a-49, 11a-50, 11a-51, 11a-52, 11a-62, 11a-64 | 9: 11a-40, 11a-45, 11a-49, 11a-50, 11a-51, 11a-52, 11a-62, 11a-64, LEAD-22c (late) | none | open-b3 removed | 23,400 |

Ids in the table drop the `B3D-WP-` prefix. Labels: 6 beads keep `open-b3` (BD-350, 352, 353, 354, 358, 359);
18 had it removed (BD-351 after the late pass).

## Lead instructions carried out

- B3D-WP-00-07 folded into BD-370: BD-006 seeds the App. I rows, and BD-370 completes retryable, retry_after_s,
  fix_cmd and docs for 170–177, together with B3D-WP-00-08 (`retired_by`), -06a-29, -09-12 and -11a-62.
- B3D-WP-05b-12 folded into BD-350: ExecutableBaseline and AnalyticalComparator come from BD-181 and are not
  redefined.
- B3D-WP-11a-15 was undecided when the brief was written, so the first push kept its OPEN-B3 lines on BD-351,
  BD-353, BD-354 and BD-358. The lead has since accepted it (batch LEAD-22) and routed it to this lane, so the late
  pass below folded it and removed those lines. BD-845 is in WP-11b and was folded there.
- BD-358 keeps `OPEN-B3 B3D-WP-11a-08-producer`, as the lead said.
- The 00F-a gate wording is applied on BD-360 to BD-364, BD-369 and BD-370. YIELD-01 is seeded with runs [], and
  BD-364 adds its slot. SOLVE-01 is not seeded: BD-362 registers the row and BD-363 adds its slot. CHECK-01 is
  registered by BD-360.

## Decisions not applied: flagged for the lead

Each one stays as a synthetic `OPEN-B3` id that is not a register heading, so `check_open_b3.py` counts it as
open_undecided. The bead keeps `open-b3`. No other answer was invented.

1. **B3D-WP-15a-21-conflict** (BD-350, BD-352). B3D-WP-04-34 (5) routes BD-350: "operability class per HarvestUnit
   = union derivation, never max of stands". B3D-WP-15a-21 routes the problem builder BD-352: "most restrictive
   terrain_class over the unit's stands". The two rules disagree for a multi-stand HarvestUnit. BD-350 follows its
   own route (union derivation). BD-352 states both rules and does not choose between them.
2. **B3D-WP-06a-47-type** (BD-350). §16.4 types `ResourceId(pub u32)`, but B3D-WP-06a-47 makes the quota ResourceId
   a derive_key digest (32 bytes). It needs a ruling on how the digest maps to the id type.
3. **B3D-WP-11a-07-builder** (BD-353, BD-354, BD-359). B3D-WP-11a-07 says these three beads share one objective
   function, but it names no bead that builds it. None of the three is an ancestor of another; they share only BD-350
   and BD-351. It needs a named bead and module, and possibly an edge.
4. **B3D-WP-11a-21-edge** (BD-358). Certify recomputes the separability label with BD-354's
   `certify_separability`, but BD-354 is not an ancestor of BD-358 (its parents are BD-269, BD-351 and BD-355). It
   needs the edge BD-358 → BD-354 or another path.
5. **B3D-WP-11a-75-code** (BD-358). Certify blocks executable certificates for a killed rule family, but no refusal
   code is given, and App. I has none for this case.
6. **B3D-WP-11a-08-producer** (BD-358). Kept by the lead's instruction: no bead produces the forecast-error ClaimRef
   that certify requires.
7. **B3D-WP-11a-15**: no longer open. It was folded in the late pass (see below).
8. **B3D-WP-11a-15 enumerator receipt** (BD-353, not an OPEN-B3 line). `EnumResult.receipt` and step 2(b) call
   BD-351's checker, which now takes a PlanRef whose `policy` only BD-364's S1 compile produces. The decision says
   the enumerator returns a selection and mints no PolicyDigest, but not how the K3 search runs the checker on a
   selection before that compile. BD-353 carries a Considerations note; the text of the receipt field is unchanged.
9. **B3D-WP-11a-08-producer** (BD-358) looks answered by B3D-LEAD-22b: BD-173 commits the GATE-GROW-HOLDOUT-01
   claim, and BD-364/BD-366 pass it as forecast_error. LEAD-22b was not routed to BD-358, so the line stays until the
   lead says so.

## Readings applied: please confirm

Each is written into the bead and cites its decision. None changes a decided value.

- **BD-358.** The module path is `regime::slate::certificate`, following B3D-WP-11a-05's module split.
- **BD-365.** The "aliases" in B3D-WP-11a-05, -06a-26 and -11a-83 are layers.toml `[[module]]` row aliases, not
  code re-exports, because K2 never imports K3.
- **BD-368.** The `fforest-runtime::obligations` appender is built in this bead, as B3D-WP-11a-57 says. The 412 row
  takes its other fields from B3D-WP-11b-36: requires_input is the named human role, retry_after_s is null and docs
  is `robot-docs#FFOREST-REF-412`.
- **BD-370.** Rows 175 and 176 keep a null fix_cmd with the role text as fix_hint. They set no `requires_input`,
  because the plan names no verb for the role, and B3D-WP-06a-29 sets requires_input only where it does.
- **BD-371.** The redry stage maps to `StageOp::Dry` (marked as a B3 implementation note). B3D-WP-11a-63 lists no
  redry variant.
- **BD-372 and BD-373.** The verb `refusals` lists hold the B3D-WP-11a-45 codes (110, 308 and the leaf codes). They
  also add the P2 codes the guards raise, under the B3D-WP-09-02 rule "every code the handler and its guards can
  raise": 115, 117, 107, 109 and 121, plus 189 for option compare and 121 for balance.
- **BD-372.** A missing option-card horizon record refuses 218, the FMT-MILLCARD-1 decode code from B3D-WP-11a-40.

## Late routes (applied after the first report)

`b3_route.py --lane WP-11a` grew from 168 to 183 pending rows after the first push. The 15 new rows come from
B3D-WP-11a-15 and B3D-LEAD-22b/c/d (batch LEAD-22) and B3D-WP-04-103 (batch WP-04H). I applied them so that
`--done WP-11a` marks only applied rows. Each bead was re-shown just before its update, and none had changed. The
lead's done_when patches on BD-350, BD-358 and BD-364 were already in br, and the acceptance prefix follows them.
The two edges the rows name (BD-361 → BD-364 and BD-366 → BD-364) were already in br; no `br dep add` was run.

| Bead | Late rows | What changed |
|---|---|---|
| BD-350 | 11a-15, 04-103 | K3 `PlanRef { policy, selection }`, digest FMT-PLANCERT-1/plan, canonical selection, `RowCheckReceipt.plan_ref`, the CELL-PLAN Custom(n) in the regime CONTRACT.md, and goldens. Operability is read through `LandbaseView::harvest_unit_class`. To stay under 40,000 bytes, five passages were shortened without dropping a value: an example in Why, the adapter forms (now in Pinned), the pre-M2 home line, the test-group header and the Provenance section list. |
| BD-351 | 11a-15 | The checker takes (ScheduleProblem, PlanRef). It refuses 218 for a missing, repeated, out-of-order or unoffered selection entry before reading any row. The receipt binds plan = PlanRef.policy and plan_ref. Test `plan_ref_unoffered_column_refused`. Label removed. |
| BD-353 | 11a-15 | `best` is a selection; no PolicyDigest is minted. Item 8 above is flagged. |
| BD-354 | 11a-15 | `RankResult.plan` is a selection; no PolicyDigest is minted. |
| BD-358 | 11a-15 | `PlanCertificate.policy` = `PlanRef.policy`. 155 also compares `plan_ref`. |
| BD-361 | 11a-15 | Each plan-year's ranking is checked as a PlanRef through BD-364's driver (`--plan <plan-ref>`). This needs BD-364's adapters. |
| BD-364 | 11a-15, LEAD-22b | The S1 PlanRef compile: pure, BD-234's gym check with 612/624, CAS store and CELL-PLAN append. `--plan <plan-ref>` refuses 110 when absent and 218 on a recompile mismatch. The compile rule and golden `compile_two_unit_golden` go in the regime CONTRACT.md. `--forecast-error` is the HOLDOUT claim, cited and never joined (no 114). |
| BD-366 | 11a-15, LEAD-22b | The FS-1 certificate is over BD-364's PlanRef. A 624 from the OPEN-GYM-13 limits is recorded as a blocker (DRAFT_LEAD-22.md), and the problem is never shrunk. forecast_error is BD-173's GATE-GROW-HOLDOUT-01 claim. |
| BD-367 | LEAD-22d | `guard_contrast_only` is an M2 library guard, and no M2 row lists 402. |
| BD-371, BD-372, BD-373 | LEAD-22c | The mill rows' `[verb.mcp]` profile is `finance`. |

Late scratch: `$BUILD_SSD/tmp/brconv/b3/WP-11a/apply/late/` (`route_late.tsv`, `specs_late.py`, `show_before.json`,
`show_prepush.json`, `show_after.json`, `out/`). After the late push, `br sync --flush-only --json` succeeded, and
`br_check.py --phase B3` reports 4 problems, none naming a WP-11a bead
(`$BUILD_SSD/tmp/brconv/b3/WP-11a/check_apply_late.md`).

## Scratch

- Specs: `$BUILD_SSD/tmp/brconv/b3/WP-11a/apply/spec_*.py`. Outputs: `.../apply/out/BD-*.md` and `.acc.txt`.
- Snapshots: `.../apply/show_before.json`, `show_prepush.json` and `show_after.json`.
