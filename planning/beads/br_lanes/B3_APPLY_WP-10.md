# B3 apply pass: lane WP-10 (2026-11-29)

Marching order `planning/beads/br_lanes/MO_B3_APPLY.md`. Lane beads BD-330 to BD-349 (20 beads), plus BD-292 for the
B3D-WP-10-37 GATE-CAL world only (lane instruction). Inputs: `b3_route.py --lane WP-10`
(`$BUILD_SSD/tmp/brconv/b3/WP-10/route.tsv`), `planning/beads/B3_DECISIONS.md` and the assembled plan
(`$BUILD_SSD/tmp/brconv/b3/WP-10/apply/plan_now_apply.md`, sha256
5aba2341d8ef9c406555d641147536293f62bae5cbad0f2a2447127b75e4dbed). Scratch: `$BUILD_SSD/tmp/brconv/b3/WP-10/`
(patch scripts in `apply/patches/`, built texts in `apply/new/`).

Each bead was updated with `br update <id> --description-file ... --acceptance-criteria "$(cat ...)"`
(`--remove-label open-b3`, or `--add-label open-b3` on BD-292, or no label change on BD-335)
`--no-auto-import --no-auto-flush --json`. Before the push all 21 beads were dumped again and compared with the
baseline dump: only BD-292 had changed (the lead's B3D-LEAD-22e done_when mirror), so every patch was rebuilt against
the current `planning/beads/beads.tsv` done_when. After the push each description and acceptance field was re-read and
matched the built files byte for byte. The acceptance prefix equals br's current done_when on every bead and the
description's Acceptance body equals the acceptance field. Every decided request a bead cited has lost its `OPEN-B3`
line and has a `LEAD DECISION <req_id>` paragraph or line in Pinned specifics (B3D-WP-10-01 sits in the Tests home
sentence on BD-330 and BD-349 to save bytes), and every route row was applied the same way, with Scope, Interfaces,
Tests and the "Added by B3" items updated. All 103 distinct requests folded or routed (158 cited bead-request pairs, plus
B3D-WP-10-37 on BD-292) are `accepted`; none is `answered`.

The milestone closers BD-330, BD-349 and BD-348 now write the closure as the B3D-WP-10-04 §36.1 decision entry
(`docs/delivery/decisions/<date>-<m>-close.json`), close `output=` on its artifacts copy with command
`["xtask","gate","closure","--milestone","<M>"]`, and draft `docs/adr/<M>-close.md` (B3D-WP-10-08). The earlier
FMT-MSCLOSE-1 / `xtask milestone close` recommendation is gone from all three.

BD-330 size: before the pass it was 39,976 bytes. Folding 10 decisions needed trims elsewhere, all wording only: the
24 producer lines in Interfaces moved into the Pinned scope table (br ids and layers kept), long LEAD DECISION quotes
(B3D-WP-00-03, -00-15, -03-58, -05a-34) were condensed with every value kept, duplicate Considerations lines were
merged, the Acceptance test list now says "the 18 `m0_*` tests and the property test listed under Tests" (all names
stay in Tests), and the "Default:" label on each OPEN item line became one header sentence. Result: 39,990 bytes.
BD-348 (39,877) and BD-349 (39,892) are also close to the cap.

Dependencies: no `br dep add` was run. The edges the decisions name are already in br: BD-330 → BD-301
(B3D-LEAD-15a), BD-348 → BD-439 (reaches BD-435, B3D-WP-10-09), BD-292 → BD-149 (B3D-WP-10-37). No bead's edges
changed in the pass.

Labels: `open-b3` removed from 19 beads. BD-335 keeps it (B3D-WP-03-43 has no register entry). BD-292 gains it
(lane instruction; OPEN-B3 B3D-WP-10-37-fam kept).

Finish: `br sync --flush-only --json` succeeded (645 issues, 2,837 dependencies, no errors). `br_check.py --phase B3`
reports 8 problems, none naming a WP-10 bead or BD-292
(`$BUILD_SSD/tmp/brconv/b3/WP-10/check_apply.md`; they name BD-682, ff-bd-090, ff-bd-092, ff-bd-283,
ff-bd-297 and ff-bd-847).

## Per bead

Requests and route ids are shown without the `B3D-WP-` / `B3D-` prefix. "Requests folded" are the ids the bead cited
in an `OPEN-B3` line before the pass.

| Bead | br id | Requests folded (OPEN-B3 removed) | Route rows applied | OPEN-B3 left | Label | Bytes |
|---|---|---|---|---|---|---|
| BD-292 | ff-bd-292-2wfn | none | 1: 10-37 (lane instruction; b3_route.py lists no BD-292 row) | 10-37-fam | open-b3 added | 35,110 |
| BD-330 | ff-bd-330-x0rm | 06b-01, 08-11, 08-12, 08-67, 10-01, 10-03, 10-04, 10-08 | 8: LEAD-15a, 06b-01, 08-11, 08-67, 10-03, 10-04, 10-08, 10-43 | none | open-b3 removed | 39,990 |
| BD-331 | ff-bd-331-qc0p | 08-11, 10-01, 10-40, 10-41, 10-42, 10-43 | 6: 00F-a, 04-40, 10-40, 10-41, 10-42, 10-43 | none | open-b3 removed | 30,720 |
| BD-332 | ff-bd-332-64ra | 04-31, 04-40, 04-47, 07a-11, 07a-14, 10-01, 10-02, 10-43, 10-44, 10-45, 10-46 | 7: 04-31, 04-47, 10-01, 10-43, 10-44, 10-45, 10-46 | none | open-b3 removed | 25,456 |
| BD-333 | ff-bd-333-y7bi | 08-11, 10-01, 10-47, 10-48 | 3: 10-01, 10-47, 10-48 | none | open-b3 removed | 20,826 |
| BD-334 | ff-bd-334-mk44 | 04-31, 10-01, 10-48, 10-49 | 3: 10-01, 10-48, 10-49 | none | open-b3 removed | 23,132 |
| BD-335 | ff-bd-335-kyuc | 03-07, 04-04, 04-37, 04-38, 06a-15, 06b-12, 10-01, 10-43, 10-50, 10-51 | 3: 10-43, 10-50, 10-51 | 03-43 | open-b3 kept | 31,338 |
| BD-336 | ff-bd-336-6dcw | 10-01, 10-52 | 2: 10-01, 10-52 | none | open-b3 removed | 17,592 |
| BD-337 | ff-bd-337-vbjc | 06a-27, 07a-14, 07a-21, 07a-25, 07a-26, 07a-27, 07a-28, 07a-29, 07a-30, 07a-31, 07a-32, 07a-37, 10-01, 10-02, 10-20, 10-21, 10-22 | 4: 10-01, 10-20, 10-21, 10-22 | none | open-b3 removed | 35,444 |
| BD-338 | ff-bd-338-xiht | 07a-33, 07a-34, 07a-35, 07a-36, 07b-01, 07b-06, 10-01, 10-23, 10-24, 10-26 | 7: 00F-a, 07b-01, 07b-06, 10-01, 10-23, 10-24, 10-26 | none | open-b3 removed | 31,736 |
| BD-339 | ff-bd-339-hyt9 | 07a-11, 07a-15, 07a-16, 07a-22, 07a-23, 07a-43, 07a-46, 10-01, 10-02, 10-25 | 2: 10-02, 10-25 | none | open-b3 removed | 22,562 |
| BD-340 | ff-bd-340-5c5k | 10-01, 10-05 | 2: 00F-a, 10-05 | none | open-b3 removed | 22,004 |
| BD-341 | ff-bd-341-917q | 07a-02, 07a-11, 07a-12, 07a-31, 07a-40, 07a-41, 07b-01, 10-01, 10-02, 10-20, 10-26, 10-27 | 7: 07a-11, 07a-12, 10-01, 10-02, 10-20, 10-26, 10-27 | none | open-b3 removed | 29,865 |
| BD-342 | ff-bd-342-jvui | 07a-13, 07a-32, 07a-39, 07a-42, 07a-50, 10-01, 10-02, 10-05, 10-27, 10-28 | 6: 10-01, 10-02, 10-05, 10-21, 10-27, 10-28 | none | open-b3 removed | 31,794 |
| BD-343 | ff-bd-343-jk07 | 10-01, 10-05 | 1: 10-05 | none | open-b3 removed | 15,839 |
| BD-344 | ff-bd-344-3j12 | 06b-01, 07a-45, 07a-48, 07b-01, 07b-02, 07b-14, 08-11, 08-12, 10-01, 10-05, 10-20, 10-24, 10-29, 10-30 | 5: 07b-02, 10-05, 10-20, 10-29, 10-30 | none | open-b3 removed | 28,085 |
| BD-345 | ff-bd-345-qenc | 06a-15, 08-70, 10-01, 10-53, 10-54 | 3: 10-01, 10-53, 10-54 | none | open-b3 removed | 22,854 |
| BD-346 | ff-bd-346-gy9j | 09-36, 09-37, 09-38, 09-39, 09-40, 10-01, 10-02 | 6: LEAD-15b, 09-37, 09-38, 09-39, 10-02, 10-06 | none | open-b3 removed | 25,099 |
| BD-347 | ff-bd-347-ztvj | 04-47, 10-01, 10-02, 10-06, 10-10, 10-28 | 5: 10-01, 10-02, 10-06, 10-10, 10-21 | none | open-b3 removed | 22,798 |
| BD-348 | ff-bd-348-eslr | 06b-01, 08-11, 10-01, 10-04, 10-08, 10-09 | 5: 04-86, 06b-01, 10-04, 10-08, 10-09 | none | open-b3 removed | 39,877 |
| BD-349 | ff-bd-349-osqa | 06a-06, 06a-38, 06b-01, 08-10, 08-11, 08-76, 08-86, 09-19, 10-01, 10-04, 10-07, 10-08 | 9: 06b-01, 08-10, 08-11, 08-86, 09-19, 10-04, 10-05, 10-07, 10-08 | none | open-b3 removed | 39,892 |

## Not applied, or applied with a reading the lead should check

1. **BD-292, B3D-WP-10-37-fam (kept open by instruction).** The lane instruction keeps `OPEN-B3 B3D-WP-10-37-fam`
   and the `open-b3` label because B3D-WP-10-37 leaves CalRunPlan's `family` and `members` outside its scope. Since
   that instruction, B3D-LEAD-22e is accepted in the register and BD-292's done_when already cites it: BD-882
   completes family and members, freezes the plan, and writes B3D-WP-10-37's §36.1 decision entry ("the entry moves
   from BD-292"). B3D-LEAD-22e is not routed to WP-10, so it was not folded. BD-292's text pins the 10-37 world and
   says the entry is written at the freeze, which the done_when gives to BD-882, and the OPEN-B3 line says so. Lead:
   fold B3D-LEAD-22e into BD-292 (WP-08 owns the bead), then drop the line and the label.
2. **Fired data kills: BlockedByData versus ConfirmedHarmful (BD-330, BD-331, BD-348, BD-349).** B3D-WP-03-58 (4)
   and B3D-WP-10-09 record `BlockedByData` when KILL-DATA-01 or KILL-DATA-02 fires. B3D-WP-08-11 defines a fired
   kill as a `dispositions` entry addressing a `ConfirmedHarmful` KillAssessment. Under 08-11 a fired data kill
   never counts as "Fail with a fired kill", so a failing GATE-WEDGE-01 run could not close through its fallback.
   Both decisions are folded as written, with a Considerations note on each bead. Lead: rule which reading the
   closure projection uses.
3. **BD-330, B3D-WP-08-12 versus B3D-WP-06b-01.** 08-12 makes `support` a derive_key over BD-733's `BandEvidence`
   and has BD-270 check that the kill is among the gate's `arms`. 06b-01 makes an unarmed kill's support the
   FMT-CAS-1 root of an evidence object, and an unarmed kill (KILL-FCST-2 at M0) has no gates.toml row to be armed
   in. BD-330 folds both as written. Lead: confirm that the 08-12 arms check skips unarmed kills.
4. **BD-344, B3D-WP-10-29 digest order.** docs/adr/BET-GYM-2.md cites BD-344's record while that record lists the
   ADR in its `inputs`, so neither can carry the other's digest. BD-344 writes the ADR from the re-run's measurement
   document before recording. Lead: confirm or pick another order.
5. **BD-344, B3D-WP-10-05 match record.** Read as a §36.1 decision entry over the build identity, plus a separate
   GATE-GYM-PX-01 wedge re-run record with scope `wedge` (the lane string standing under B3D-LEAD-09 (3)).
6. **BD-341, CampaignId.** B3D-WP-10-02 does not say how the wedge `CampaignId` is derived. The text says BD-240's
   `fforest gym campaign open` assigns it. No value was invented.
7. **BD-349, B3D-WP-08-76.** The live GATE-FCST-02 addendum at first publication is a lead follow-on split
   (split-b3, depending on BD-296 and BD-426) that does not exist yet. BD-349 records the claim disposition as
   Pending until it does. The lead still has to create that bead.
8. **BD-335, B3D-WP-03-43.** There is no register entry (owner queue), so the OPEN-B3 line and `open-b3` stay.
