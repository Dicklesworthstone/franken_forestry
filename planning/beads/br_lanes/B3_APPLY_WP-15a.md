# B3 apply pass: lane WP-15a (2026-11-29)

This pass follows the marching order `planning/beads/br_lanes/MO_B3_APPLY.md` for the 18 beads BD-470 to BD-487.

- Inputs: `b3_route.py --lane WP-15a` (97 route rows), `planning/beads/B3_DECISIONS.md`, and the assembled plan
  `$BUILD_SSD/tmp/brconv/b3/WP-12/apply/plan_now.md` (sha256
  5aba2341d8ef9c406555d641147536293f62bae5cbad0f2a2447127b75e4dbed).
- Scratch: `$BUILD_SSD/tmp/brconv/b3/WP-15a/apply/`. Patches are in `patches/`, built files in `new/`,
  the baseline in `cur/`, and the post-push dump in `out/after.json`.

## How the beads were pushed

Each bead was pushed with:

`br update <id> --description-file ... --acceptance-criteria ... --add-label b3 --remove-label open-b3 --no-auto-import --no-auto-flush --json`

BD-471 is the exception: it got `--add-label b3` only, so `open-b3` stays on it.

Before the push, all 18 beads were dumped again and compared field by field with the baseline. Seventeen were
unchanged. BD-472 had gained one new dependent edge, which is noted below. After the push, a third dump confirmed
three things for all 18 beads:
- each description and acceptance is byte-equal to the built file;
- no field other than description, acceptance and labels changed;
- each description is 15,993–39,912 bytes.

## What each bead now contains

- The acceptance prefix equals br's current done_when, and the description quotes it verbatim.
- Every decided request a bead cited has lost its `OPEN-B3` line and has a `LEAD DECISION <req_id>` line in
  Pinned specifics. Every route row was applied the same way.
- Scope, Interfaces, Tests and the "Added by B3" items were updated to match.
- Every decided refusal code has a named test. New codes include 413, 266, 260 for whole-file drift, 109 for
  row-level quarantine, and the 240 repeat-register codes. Every decided hook names its trait signature and its
  implementer.
- Every bead's Provenance cites the current plan_now sha. The gate beads also cite their register line:

  | Bead | Gate | plan_now line |
  |---|---|---|
  | BD-473 | GATE-WOOD-02 | 12835 |
  | BD-482 | GATE-CARB-01 | 12854 |
  | BD-483 | GATE-CARB-02 | 12855 |
  | BD-484 | GATE-CARB-03 | 12856 |
  | BD-486 | GATE-SOV-01 | 12860 |

64 requests were folded in this lane, and all of them are `accepted`. None is `answered`, so no
Provenance citation of an answered plan line was needed.

## Dependencies

No `br dep add` or dep removal was run, because every edge the decisions ask for is already in br.
- **B3D-WP-15a-56.** BD-582 registers the carbon verb and writes its adapters. It depends on BD-476, BD-477,
  BD-478, BD-480 and BD-481, and none of them depends on BD-582. Their descriptions now say they expose library
  entries and close on library-level tests.
- **B3D-WP-15b-20.** BD-804 depends on BD-474 and BD-475, and neither depends on BD-804. BD-805 depends on BD-487,
  and BD-487 does not depend on BD-805. Each of the three beads exposes library entries only.

## Labels

- 17 beads now have `b3` and no `open-b3`.
- BD-471 keeps `open-b3`, because B3D-WP-15a-07 (owner scope) is still open.

## Finish

- `br sync --flush-only --json` succeeded: 645 issues, 2,843 dependencies, no errors.
- `br_check.py --phase B3` reports 4 problems, none naming a WP-15a bead
  (`$BUILD_SSD/tmp/brconv/b3/WP-15a/check_apply.md`). The 4 problems name ff-bd-092, ff-bd-283 and
  ff-bd-297.
- Before the push, a lint of the built files flagged BD-471 for "one per §17.5" (read as a pointer). I reworded it
  to "one for each §17.5" and rebuilt.

## Per bead

Request and route ids are shown without the `B3D-WP-` prefix.

| Bead | br id | Requests folded (OPEN-B3 removed) | Route rows applied | OPEN-B3 left | Label | Bytes |
|---|---|---|---|---|---|---|
| BD-470 | ff-bd-470-6zgz | 15a-02, 15a-03, 15a-04, 15a-05, 15a-06 | 7: 15a-02, 15a-03, 15a-04, 15a-05, 15a-06, 15b-14, 15b-15 | none | open-b3 removed | 39,912 |
| BD-471 | ff-bd-471-g9eb | 06a-25, 11a-10, 15a-08 | 1: 15a-08 | 15a-07 | open-b3 kept | 18,697 |
| BD-472 | ff-bd-472-wbb3 | 11a-02, 11a-10, 11a-11, 11a-12, 15a-04, 15a-08, 15a-09, 15a-21 | 6: 11a-02, 11a-11, 15a-04, 15a-08, 15a-09, 15a-21 | none | open-b3 removed | 27,587 |
| BD-473 | ff-bd-473-w4z0 | 15a-01, 15a-10 | 2: 15a-01, 15a-10 | none | open-b3 removed | 17,785 |
| BD-474 | ff-bd-474-ntx5 | 11a-53, 11a-55, 11b-03, 11b-11, 11b-12, 15a-11, 15a-12, 15a-13 | 8: 11a-53, 11a-55, 11b-30, 15a-11, 15a-12, 15a-13, 15b-03, 15b-20 | none | open-b3 removed | 26,678 |
| BD-475 | ff-bd-475-hjhp | 06a-30, 11b-03, 15a-14, 15a-15 | 4: 11b-30, 15a-14, 15a-15, 15b-20 | none | open-b3 removed | 25,611 |
| BD-476 | ff-bd-476-iuvx | 11b-02, 15a-50, 15a-51, 15a-52, 15a-57 | 4: 15a-50, 15a-51, 15a-52, 15a-57 | none | open-b3 removed | 34,488 |
| BD-477 | ff-bd-477-f5s8 | 15a-50, 15a-53, 15a-54, 15a-56, 15a-66 | 6: 15a-50, 15a-52, 15a-53, 15a-54, 15a-56, 15a-66 | none | open-b3 removed | 24,389 |
| BD-478 | ff-bd-478-s30u | 15a-54, 15a-55, 15a-56, 15a-66 | 9: 15a-50, 15a-51, 15a-52, 15a-53, 15a-54, 15a-55, 15a-56, 15a-65, 15a-66 | none | open-b3 removed | 22,725 |
| BD-479 | ff-bd-479-d3en | 15a-57, 15a-58, 15a-67 | 6: 15a-50, 15a-51, 15a-57, 15a-58, 15a-67, 15b-17 | none | open-b3 removed | 24,155 |
| BD-480 | ff-bd-480-5xzb | 15a-53, 15a-56, 15a-59, 15a-60, 15a-65, 15a-68 | 9: 15a-50, 15a-51, 15a-52, 15a-53, 15a-56, 15a-59, 15a-60, 15a-65, 15a-68 | none | open-b3 removed | 29,432 |
| BD-481 | ff-bd-481-2fif | 15a-56, 15a-61, 15a-62, 15a-63, 15a-69 | 7: 15a-50, 15a-52, 15a-56, 15a-61, 15a-62, 15a-63, 15a-69 | none | open-b3 removed | 30,579 |
| BD-482 | ff-bd-482-ciko | 15a-54, 15a-55, 15a-64 | 4: 15a-54, 15a-55, 15a-64, 15b-11 | none | open-b3 removed | 20,956 |
| BD-483 | ff-bd-483-i4g4 | 15a-57, 15a-58, 15a-64, 15a-67, 15a-70 | 7: 15a-57, 15a-58, 15a-64, 15a-67, 15a-70, 15b-11, 15b-17 | none | open-b3 removed | 21,162 |
| BD-484 | ff-bd-484-s5x7 | 15a-61, 15a-62, 15a-64, 15a-71 | 4: 15a-61, 15a-62, 15a-64, 15a-71 | none | open-b3 removed | 20,215 |
| BD-485 | ff-bd-485-3q15 | 11b-02, 11b-03, 15a-16, 15a-17 | 6: 11b-02, 11b-03, 11b-32, 11b-36, 15a-16, 15a-17 | none | open-b3 removed | 22,742 |
| BD-486 | ff-bd-486-13o6 | 15a-01, 15a-16, 15a-18 | 3: 15a-01, 15a-16, 15a-18 | none | open-b3 removed | 15,993 |
| BD-487 | ff-bd-487-xobx | 12-03, 15a-19, 15a-20 | 4: 12-03, 15a-19, 15a-20, 15b-20 | none | open-b3 removed | 23,136 |

## Not applied or applied as a reading: flagged for the lead

Nothing below was improvised into a different answer. Where a decision leaves a value or a name open, the bead says
so in Considerations, and the value stays a named lane choice or owner input.

### Still open (kept open; nothing invented)

- BD-471: B3D-WP-15a-07 is owner scope and has no lead decision in `planning/beads/B3_DECISIONS.md`. It covers the
  cost-card sources, the $ levels, the RefClass row and its epsilon, and the region codes. The bead keeps its
  `OPEN-B3 B3D-WP-15a-07` line and the `open-b3` label. Every value field it covers is a named owner input, and no
  number was written. Separately, B3D-WP-06a-25 (applied) fixes the cost prior as Claims but does not fix how the
  CurveRef encodes its axis and interpolation. The bead names that as unset and does not choose an encoding.

### Decisions that conflict (later or routed decision applied; lead to confirm)

- BD-474 and BD-475: B3D-WP-11b-30 names these beads as the writers of their verb adapters. The later
  B3D-WP-15b-20 moves the adapters to BD-804, which depends on both beads (the edge is already in br). I applied
  B3D-WP-15b-20: both beads expose library entries and close on library-level tests.
- BD-475: B3D-WP-06a-30 places the salvage and degrade fixtures in fforest-market, but B3D-WP-15a-15 says
  fforest-woodflow owns DegradeRule. The bead records both. Which crate holds the fixtures is left to the lead.
- BD-485: B3D-WP-03-23 says BD-092 completes FFOREST-REF-410 at M0 and BD-485 reuses the row unchanged.
  B3D-WP-11b-36 says BD-485 completes 410, with the same retryable, retry_after_s, fix_cmd and fix_hint values,
  plus docs `robot-docs#FFOREST-REF-410`.
  - Because the values agree, the bead adds no refusal row. It writes only the docs field, which only 11b-36 names.
  - The test `refusal_410_row_unchanged` is now `refusal_410_row_values`.
  - The lead settles which bead is the writer of record.

### Values a decision leaves to the owner (named owner inputs, no numbers written)

- BD-472: the price-deck values under B3D-WP-15a-09.
- BD-474: the contrast-card values belong to the OPEN-RISK-7 owner.
- BD-475: the M3 salvage, transmission and insurance fixture values are set by the owner.

### Names, fields or modules a decision does not set (applied as a reading; lead to confirm)

- BD-473: B3D-WP-15a-01 put KnownAnswer on the GATE-WOOD-02 register line (plan_now:12835). Under B3D-LEAD-09 (4),
  BD-007 may now seed that row itself, because the plan states its claim, owner and threshold. The bead runs
  `xtask gate record GATE-WOOD-02 --register`, which inserts the row only if it is missing, so it works either way.
  Who seeds the row is left to the lead.
- BD-476: B3D-WP-11b-02 names the hazard and obligations crates, not carbon. I applied its CONTRACT.md rule to
  fforest-carbon (BD-476 and BD-582) as a lane reading. The B3D-WP-15a-50 module map has no `noclaim` module, so
  the carbon no-claim tests sit in `measurand::tests`.
- BD-480: the B3D-WP-15a-50 module map has no `reversal` or `clocks` module, so those tests sit in `ledger`.
- BD-481: B3D-WP-15a-62 names no CompatibilityRow field for an instrument's HumanActId. The B3D-WP-15a-50 module
  map has no `income` module, so the income-class tests sit in `rights`.
- BD-483: B3D-WP-15a-57 fixes sealer call tag 5 but not the argv string of the registered campaign command. The
  bead names the argv as unset.
- BD-484 and BD-486: B3D-WP-15a-71 and B3D-WP-15a-18 say the generator law, counts and digests are "frozen in the
  gate row". Neither names the GateDef field that holds them, and B3D-LEAD-09 adds no argv field to GateDef. Both
  beads say the field is unnamed.
- BD-485: B3D-WP-15a-17 puts 413 (RequirementInputUnknown, exit 3) on the consult row but names no consult-specific
  trigger. The bead tests only that the row lists 413.
- BD-487: the done_when says INV-FIELD-2 "quarantines format drift". B3D-WP-15a-19 makes drift a whole-file 260
  with nothing staged. I applied 15a-19 and left the done_when text alone. Aligning the wording is the lead's call.

### Observed during the pass (not changed by this pass)

- BD-472 (ff-bd-472-wbb3): between the baseline dump and the push, its dependents gained ff-bd-610-c16p (blocks).
  This pass did not make that change. The description, acceptance and labels were unchanged from the baseline, so
  the push went ahead and left the edge as it is.
