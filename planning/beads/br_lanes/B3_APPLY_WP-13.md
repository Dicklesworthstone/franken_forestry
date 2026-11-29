# B3 apply pass: lane WP-13 (2026-11-29)

Marching order `planning/beads/br_lanes/MO_B3_APPLY.md`. Lane beads BD-420 to BD-437 and BD-439 (19 beads). BD-297
(WP-08) was not touched. Inputs: `b3_route.py --lane WP-13` (`$BUILD_SSD/tmp/brconv/b3/WP-13/route.tsv`,
116 rows), `planning/beads/B3_DECISIONS.md` and the assembled plan
(`$BUILD_SSD/tmp/brconv/b3/WP-13/apply/plan_now.md`, sha256
7faa9d27aeb766787271e4dff941c17d922ea69e98a9f12f453d4403429e7b96). Scratch: `$BUILD_SSD/tmp/brconv/b3/WP-13/`
(patch scripts in `apply/patches/`, shared texts in `apply/lib13.py`, built texts in `apply/new/`).

Each bead was updated with `br update <id> --description-file ... --acceptance-criteria "$(cat ...)" --remove-label
open-b3 --no-auto-import --no-auto-flush --json`. Before the push all 19 beads were dumped again and compared with the
baseline dump; none had changed, so every patch stands on br's current done_when. After the push each description and
acceptance field was re-read and matched the built files byte for byte, the acceptance prefix equals br's current
done_when, and the description's Acceptance body equals the acceptance field. Every decided request a bead cited has
lost its `OPEN-B3` line and has a `LEAD DECISION <req_id>: ...` line in Pinned specifics with the exact values, and
every route row was applied the same way, with Scope, Interfaces, Tests and the "Added by B3" items updated (each
decided refusal has a named test). All 31 distinct requests folded or routed (132 cited bead-request pairs, 116 route
rows) are `accepted` in the register. B3D-LEAD-19b has scope `answered`; BD-431's Provenance cites the plan answer
(plan_now.md:2258-2264, the HumanAct definition with its 325 rule; plan_now.md:1563 and 1571, the StudyRecord's
"one Human-committed record per StudyId"). No request is still open, so no `OPEN-B3` line is left in the lane.

Lane-wide folds:
- B3D-WP-13-01: every "B3 sketch ... OPEN-B3 B3D-WP-13-01 (a)" home line now reads as a decided home (a B3
  implementation note, not plan text), and each bead pins its unit-test, fixture, e2e and evidence paths.
- B3D-WP-13-51: the B3D-WP-08-34 conflict note in every lane bead now reads "is read narrowly under B3D-WP-13-51: on
  the `forecast register` path a question in no open study refuses 221", and each lane has a `*_unrostered_221` test.
- B3D-WP-13-02: BD-420 is the one M2 row writer; lane beads read their rows and write none. us.ids.extent and FRED
  HOUST get no resolver row (BD-429, BD-430, BD-439 text corrected).
- B3D-WP-13-11 and B3D-LEAD-19d: BD-437 computes the one M4 KILL-FCST-1 KillAssessment in its GATE-LIVE-01 M4
  record's dispositions, files docs/adr/BET-4.md, and carries the README interface row text
  ("BD-437 | §2 GATE-LIVE-01 M4 re-run and record, holding the one KILL-FCST-1 assessment (M4)").
- B3D-WP-13-04 and B3D-LEAD-19b: BD-431's e2e runs in Real{public} in a scratch home; the Sim exception is gone; the
  scratch study is committed through BD-277's StudyRegistration path, so 325 does not apply.

Dependencies: no `br dep add` was run. The edges the decisions name are already in br: BD-526 → BD-437 and BD-527 →
BD-437 (B3D-LEAD-19d), BD-437 → BD-499 (B3D-WP-13-11 reads BD-495's study digest through it). B3D-WP-13-11 adds no
edge. No bead's dependencies or dependents changed in the pass.

Labels: `open-b3` removed from all 19 beads.

Finish: `br sync --flush-only --json` succeeded (645 issues, 2,843 dependencies, no errors). `br_check.py --phase B3`
reports 4 problems, none naming a WP-13 bead (`$BUILD_SSD/tmp/brconv/b3/WP-13/check_apply.md`; they name
ff-bd-092, ff-bd-283 at 40,069 bytes, and ff-bd-297 twice).

## Per bead

Requests and route ids are shown without the `B3D-WP-` / `B3D-` prefix. "Requests folded" are the request ids the
bead cited in an `OPEN-B3` line before the pass (ids that were already LEAD DECISIONs in the bead and appeared only as
context are not counted).

| Bead | br id | Requests folded (OPEN-B3 removed) | Route rows applied | OPEN-B3 left | Label | Bytes |
|---|---|---|---|---|---|---|
| BD-420 | ff-bd-420-clqt | 13-01, 13-02, 13-03, 13-08 | 4: 13-01, 13-02, 13-03, 13-08 | none | open-b3 removed | 32,332 |
| BD-421 | ff-bd-421-ttnf | 13-01, 13-09 | 2: 13-01, 13-09 | none | open-b3 removed | 17,983 |
| BD-422 | ff-bd-422-mpzj | 13-01, 13-03, 13-08, 13-10 | 4: 13-01, 13-03, 13-08, 13-10 | none | open-b3 removed | 27,040 |
| BD-423 | ff-bd-423-n0bv | 13-01, 13-05, 13-09 | 3: 13-01, 13-05, 13-09 | none | open-b3 removed | 19,253 |
| BD-424 | ff-bd-424-vovg | 06a-15, 13-01, 13-02, 13-03, 13-07, 13-08, 13-09, 13-10, 13-40, 13-41, 13-42, 13-51 | 10: 13-01, 13-02, 13-03, 13-07, 13-08, 13-10, 13-40, 13-41, 13-42, 13-51 | none | open-b3 removed | 39,558 |
| BD-425 | ff-bd-425-d8zj | 06a-15, 13-01, 13-02, 13-03, 13-08, 13-09, 13-10, 13-40, 13-42, 13-51 | 8: 13-01, 13-02, 13-03, 13-08, 13-10, 13-40, 13-42, 13-51 | none | open-b3 removed | 34,104 |
| BD-426 | ff-bd-426-wi6c | 13-01, 13-02, 13-03, 13-08, 13-09, 13-10, 13-43, 13-51 | 7: 13-01, 13-02, 13-03, 13-08, 13-10, 13-43, 13-51 | none | open-b3 removed | 34,296 |
| BD-427 | ff-bd-427-2lia | 06a-15, 10-42, 10-54, 13-01, 13-02, 13-03, 13-06, 13-08, 13-09, 13-10, 13-45, 13-51 | 8: 13-01, 13-02, 13-03, 13-06, 13-08, 13-10, 13-45, 13-51 | none | open-b3 removed | 36,221 |
| BD-428 | ff-bd-428-p7vc | 06a-15, 10-54, 13-01, 13-02, 13-03, 13-08, 13-10, 13-44, 13-45, 13-51 | 8: 13-01, 13-02, 13-03, 13-08, 13-10, 13-44, 13-45, 13-51 | none | open-b3 removed | 28,972 |
| BD-429 | ff-bd-429-yo4b | 13-01, 13-02, 13-03, 13-08, 13-09, 13-10, 13-46, 13-47, 13-51 | 8: 13-01, 13-02, 13-03, 13-08, 13-10, 13-46, 13-47, 13-51 | none | open-b3 removed | 32,808 |
| BD-430 | ff-bd-430-9j8t | 13-01, 13-02, 13-03, 13-08, 13-09, 13-10, 13-48, 13-49, 13-50, 13-51 | 9: 13-01, 13-02, 13-03, 13-08, 13-10, 13-48, 13-49, 13-50, 13-51 | none | open-b3 removed | 30,175 |
| BD-431 | ff-bd-431-30uk | 13-01, 13-04, 13-51 | 3: LEAD-19b, 13-04, 13-51 | none | open-b3 removed | 20,909 |
| BD-432 | ff-bd-432-quni | 13-01, 13-08, 13-09, 13-10 | 4: 13-08, 13-09, 13-10, 13-44 | none | open-b3 removed | 26,710 |
| BD-433 | ff-bd-433-nr21 | 13-01, 13-02, 13-03, 13-05, 13-10, 13-40, 13-44, 13-45, 13-51 | 12: 13-01, 13-02, 13-03, 13-05, 13-08, 13-09, 13-10, 13-40, 13-44, 13-45, 13-49, 13-51 | none | open-b3 removed | 36,742 |
| BD-434 | ff-bd-434-chy5 | 06b-01, 10-09, 10-42, 13-01, 13-02, 13-06, 13-10 | 5: 10-42, 13-01, 13-02, 13-06, 13-10 | none | open-b3 removed | 25,775 |
| BD-435 | ff-bd-435-oifb | 06b-01, 10-09, 13-01, 13-03, 13-05, 13-07, 13-09, 13-10 | 8: 10-09, 13-01, 13-03, 13-05, 13-06, 13-07, 13-09, 13-10 | none | open-b3 removed | 24,760 |
| BD-436 | ff-bd-436-z033 | 06b-01, 13-01, 13-05, 13-09 | 3: 13-01, 13-05, 13-09 | none | open-b3 removed | 22,651 |
| BD-437 | ff-bd-437-8few | 06b-01, 09-71, 13-01, 13-07, 13-09, 13-11 | 4: 13-01, 13-07, 13-09, 13-11 + LEAD-19d (lane instruction) | none | open-b3 removed | 25,188 |
| BD-439 | ff-bd-439-oyv4 | 10-09, 13-01, 13-02, 13-04, 13-05, 13-07, 13-09 | 6: 13-01, 13-02, 13-04, 13-05, 13-07, 13-09 | none | open-b3 removed | 16,925 |

## Applied with a reading the lead should check, or left for the lead

1. **BD-427, B3D-WP-13-45 Redacted prints.** The decision says a product an issue "prints Redacted, stays Missing in
   the frozen denominator". BD-427 keeps the plan's Redacted slot state: a Redacted print stays in the frozen
   denominator as slot kind `redacted` (unscored, race ratio −1), and B3D-WP-10-42 counts it in the share. Neither
   reading lets it leave the denominator or become 0 (254). Lead: confirm `redacted` rather than `missing` as the slot
   kind.
2. **BD-428 and BD-432, B3D-WP-13-44 gap.** The decision leaves with the lead a WP-08-side Correction, or a gym-feed
   read of an LDAF receipt outside WP-13's driver, which this 181 rule does not check. BD-428's Considerations say so.
   BD-432's driver routes Validation only receipts to descriptive reports only, and refuses nothing itself; the 181 is
   BD-428's `check_val_only`.
3. **BD-429, B3D-WP-13-47 horizon structure.** How the 1-ahead and 3-ahead horizons map to studies is left to the lead
   (one reference-month question cannot sit in two open studies of one lane under B3D-WP-08-66 and B3D-WP-08-34).
   BD-429 pins this in its LEAD DECISION line and Considerations; its fixtures keep the two horizons on distinct
   reference months.
4. **BD-426, B3D-WP-08-76 live addendum.** The lead's follow-on split bead for the live GATE-FCST-02 addendum at first
   publication still does not exist. BD-426's existing text was kept.
5. **BD-431, B3D-WP-13-04 lead note.** Recorded in BD-431's LEAD DECISION line: if a study commit is ever made a
   HumanAct, the 325 rule blocks BD-289's M0 Real{public} studies first (a WP-08/WP-02 conflict, since B3D-WP-02b-26
   lists no forecast bead).
6. **BD-435, B3D-WP-13-07 row seeding.** BD-435 used to register GATE-DATA-04's row under B3D-LEAD-09 (4). Under
   B3D-WP-13-07, BD-007's seeding test seeds the row from the edited register line (Discipline, owner 33.10, arms
   none) and BD-435 adds only its M2 run slot. BD-007 is WP-00's; lead: confirm BD-007 carries the seed.
7. **BD-435, B3D-WP-13-06 alert digests.** The decision says BD-435 "lists the alert digests among its
   measurements" but names no key. BD-435 puts the Pm6Alert digest list beside the lane blocks as a top-level
   measurement, so the keys.json per-lane keys stay exactly B3D-WP-13-07's nine.
8. **BD-436, B3D-WP-06b-01 BET-DATA-2 M2 entry.** 06b-01 makes a bet's outcome `docs/adr/<ID>.md` and defines the
   decision entry. The M2 BET-DATA-2 entry is an interim status, not the outcome, so BD-436 writes it as a decision
   entry (`docs/delivery/decisions/<date>-bet-data-2-m2.json`, citing the GateRecordId and the GATE-DATA-04 digest)
   and writes no `docs/adr/BET-DATA-2.md`. No bead is named for the M4 `docs/adr/BET-DATA-2.md`. Lead: confirm the
   form, and name the M4 filer (BD-437 files only BET-4.md).
9. **BD-433, launch-test failures.** B3D-WP-13-05, -08, -09, -44 and -49 say BD-433's launch test fails; no refusal
   code is given, and B3D-WP-13-09 calls one case "a data error, not a pooling refusal". BD-433 types them as a
   `LaunchFailure` enum with no code, and the freeze as `Pending` (no file written) until ids.csv and the TTPT/LDAF
   rosters are complete. No refusal code was invented. The old 223 freeze refusal is gone (B3D-WP-13-05 (4)).
10. **Consistency edits outside the routed ids.** BD-433's "Human commit in Real" note now cites B3D-LEAD-19b (the
    fixture no longer needs Sim keys), and BD-437's scope string now uses B3D-WP-13-05's `campaign-1:<digest>` form
    (it was `campaign-1:<CampaignIndex digest>:M4`; milestone M4 is in the run slot). Neither id is routed to those
    beads, and neither gets a LEAD DECISION line there.
11. **BD-297 (WP-08) not touched.** br_check still reports it (no headings, 1,310 bytes).
