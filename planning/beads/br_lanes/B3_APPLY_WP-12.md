# B3 apply pass: lane WP-12 (2026-11-29)

Marching order `planning/beads/br_lanes/MO_B3_APPLY.md`. Lane beads BD-390 to BD-407, BD-410 to BD-419, BD-541,
BD-581, BD-731, BD-812 and BD-900 (33 beads). Inputs: `b3_route.py --lane WP-12` (117
route rows), `planning/beads/B3_DECISIONS.md` and the assembled plan
(`$BUILD_SSD/tmp/brconv/b3/WP-12/apply/plan_now.md`, sha256
5aba2341d8ef9c406555d641147536293f62bae5cbad0f2a2447127b75e4dbed). Scratch: `$BUILD_SSD/tmp/brconv/b3/WP-12/`.

Each bead was updated with `br update <id> --description-file ... --acceptance-criteria ... --add-label b3
--remove-label open-b3 --no-auto-import --no-auto-flush --json`. Before the push the beads were dumped again and
compared field by field with the baseline dump; none had changed. The acceptance prefix equals br's current done_when
on every bead, and the description quotes it verbatim. Every decided request a bead cited has lost its `OPEN-B3`
line and has a `LEAD DECISION <req_id>` line in Pinned specifics; every route row was applied the same way, with
Scope, Interfaces, Tests and the "Added acceptance (B3)" items updated to match. Every decided refusal code has a
named test, and every decided hook names its trait signature and implementer. All 58 requests folded in this lane
are `accepted`; none is `answered`, so no Provenance plan-line citation for an answered request was needed (each bead
cites the current plan sha and the plan_now lines it relied on).

Dependencies: no `br dep add` was run. The edges the descriptions name (BD-392 → BD-391, BD-393 → BD-391, BD-412 →
BD-402, BD-417 → BD-348) are already in br, and no route row in this lane asks for a new edge.

Labels: every WP-12 bead now has `b3` and no `open-b3`; no request cited by a WP-12 bead is still open.

Finish: `br sync --flush-only --json` succeeded (645 issues, 2,835 dependencies, no errors). `br_check.py --phase B3`
reports 6 problems, none naming a WP-12 bead (`$BUILD_SSD/tmp/brconv/b3/WP-12/check_apply.md`; they
name ff-bd-090, ff-bd-092, ff-bd-297 and ff-bd-847). A first run flagged BD-413 for "per §28.11" (read as a
pointer); the line was reworded and BD-413 re-pushed before the final check.

## Per bead

Requests and route ids are shown without the `B3D-WP-` prefix.

| Bead | br id | Requests folded (OPEN-B3 removed) | Route rows applied | OPEN-B3 left | Label | Bytes |
|---|---|---|---|---|---|---|
| BD-390 | ff-bd-390-xzmz | 07a-51, 09-04, 12-04, 12-05, 12-07, 12-11 | 9: 07a-51, 07a-79, 09-04, 12-04, 12-05, 12-07, 12-11, 12-14, 12-17 | none | open-b3 removed | 38,958 |
| BD-391 | ff-bd-391-ikyc | 07a-52, 09-24, 12-06 | 3: 07a-52, 09-12, 12-06 | none | open-b3 removed | 23,132 |
| BD-392 | ff-bd-392-1iwg | 09-62, 12-02, 12-05, 12-12 | 5: 12-02, 12-05, 12-12, 12-14, 12-17 | none | open-b3 removed | 31,335 |
| BD-393 | ff-bd-393-ppzx | 07b-15, 09-70, 12-07, 12-08, 12-09, 12-11 | 7: 02b-26, 12-07, 12-08, 12-09, 12-11, 12-13, 12-23 | none | open-b3 removed | 31,404 |
| BD-394 | ff-bd-394-2wgn | 09-04, 12-02, 12-04, 12-05, 12-08, 12-13, 12-14, 12-15 | 10: 12-02, 12-04, 12-05, 12-07, 12-08, 12-11, 12-12, 12-13, 12-14, 12-15 | none | open-b3 removed | 27,491 |
| BD-395 | ff-bd-395-eptv | 12-04, 12-08, 12-11, 12-16 | 3: 12-08, 12-11, 12-16 | none | open-b3 removed | 21,744 |
| BD-396 | ff-bd-396-qv3h | 12-04, 12-08, 12-11, 12-17 | 8: 11a-59, 11a-65, 12-02, 12-04, 12-11, 12-14, 12-16, 12-17 | none | open-b3 removed | 22,321 |
| BD-397 | ff-bd-397-ybd4 | 09-63, 12-04, 12-08 | 5: 12-02, 12-04, 12-08, 12-15, 12-16 | none | open-b3 removed | 17,424 |
| BD-398 | ff-bd-398-cv94 | 12-05, 12-14, 12-18 | 5: 12-05, 12-08, 12-13, 12-14, 12-18 | none | open-b3 removed | 16,364 |
| BD-399 | ff-bd-399-kuz2 | 02a-08, 07a-53, 12-04, 12-10, 12-19 | 4: 12-04, 12-10, 12-19, 12-20 | none | open-b3 removed | 19,294 |
| BD-400 | ff-bd-400-eby4 | 12-08, 12-20 | 1: 12-20 | none | open-b3 removed | 18,139 |
| BD-401 | ff-bd-401-8wn6 | 08-59, 12-21 | 1: 12-21 | none | open-b3 removed | 14,573 |
| BD-402 | ff-bd-402-3mmf | 03-64, 12-02, 12-03 | 3: 12-02, 12-03, 12-12 | none | open-b3 removed | 15,979 |
| BD-403 | ff-bd-403-ooa5 | 12-03, 12-08 | 1: 12-04 | none | open-b3 removed | 13,510 |
| BD-404 | ff-bd-404-ct2f | 01a-05, 07a-52, 12-11, 12-22 | 11: 09-63, 12-04, 12-07, 12-09, 12-11, 12-13, 12-15, 12-18, 12-22, 12-23, 12-60 | none | open-b3 removed | 23,076 |
| BD-405 | ff-bd-405-dw6h | 09-70, 12-22, 12-23 | 4: 09-14, 12-22, 12-23, 12-54 | none | open-b3 removed | 17,182 |
| BD-406 | ff-bd-406-0zte | 12-02, 12-60 | 2: 12-02, 12-60 | none | open-b3 removed | 15,866 |
| BD-407 | ff-bd-407-nonw | 06b-16, 12-54, 12-58 | 0 | none | open-b3 removed | 14,085 |
| BD-410 | ff-bd-410-zrgt | 12-02, 12-07, 12-09, 12-11, 12-50, 12-51 | 6: 00F-a, 12-02, 12-07, 12-09, 12-50, 12-51 | none | open-b3 removed | 24,519 |
| BD-411 | ff-bd-411-ctz6 | 12-02, 12-04, 12-08, 12-14, 12-50, 12-52 | 4: 00F-a, 12-02, 12-50, 12-52 | none | open-b3 removed | 17,412 |
| BD-412 | ff-bd-412-7v7s | 09-24, 12-03, 12-04, 12-08, 12-50, 12-52 | 4: 12-02, 12-16, 12-50, 12-52 | none | open-b3 removed | 21,123 |
| BD-413 | ff-bd-413-fjht | 12-20, 12-50, 12-53 | 3: 12-20, 12-50, 12-53 | none | open-b3 removed | 19,300 |
| BD-414 | ff-bd-414-mjy0 | 12-10, 12-50 | 2: 12-19, 12-50 | none | open-b3 removed | 12,621 |
| BD-415 | ff-bd-415-rh77 | 06b-01, 12-02, 12-17, 12-55 | 2: 12-17, 12-55 | none | open-b3 removed | 13,876 |
| BD-416 | ff-bd-416-553h | 06b-01, 12-50, 12-58 | 2: 12-50, 12-58 | none | open-b3 removed | 15,300 |
| BD-417 | ff-bd-417-d3hk | 06b-01, 07b-18, 12-10, 12-56 | 3: 07b-18, 12-19, 12-56 | none | open-b3 removed | 14,854 |
| BD-418 | ff-bd-418-2vt2 | 12-10, 12-50, 12-57 | 2: 12-50, 12-57 | none | open-b3 removed | 17,369 |
| BD-419 | ff-bd-419-014u | 09-24, 09-36, 09-70, 12-01, 12-09, 12-50, 12-54 | 1: 12-54 | none | open-b3 removed | 19,546 |
| BD-541 | ff-bd-541-2w2i | 06b-16, 12-59 | 1: 12-59 | none | open-b3 removed | 12,364 |
| BD-581 | ff-bd-581-vqwi | 12-03 | 0 | none | open-b3 removed | 14,043 |
| BD-731 | ff-bd-731-rrs4 | 12-01, 12-04, 12-08, 12-09, 12-50 | 3: 12-01, 12-08, 12-50 | none | open-b3 removed | 22,399 |
| BD-812 | ff-bd-812-b551 | 12-08 | 0 | none | open-b3 removed | 12,441 |
| BD-900 | ff-bd-900-nday | 07a-51, 12-02, 12-11 | 2: 12-02, 12-11 | none | open-b3 removed | 14,705 |

## Not applied or applied as a reading: flagged for the lead

Nothing below was improvised into a different answer. Where a decision leaves a value or a name open, the bead says
so in Considerations and keeps it as a named lane choice or owner input.

### Record families (B3D-WP-12-08) missing variants that other decisions need

B3D-WP-12-08 lists the AuthorityRecord and EffectRecord variants exhaustively. Several later decisions put more
records in CELL-EFFECT without adding them to that list. Each bead names the record and leaves the variant name to
the lead:
- BD-393: there is no token-revocation variant. `authority revoke` takes a mandate id, a grant key id or an effect
  digest (veto), and a token simply stops verifying at its `expires_at`.
- BD-396: there is no record for the §28.16 change dispositions (absorbed, escalated, rejected, deferred, late) that
  BD-415 aggregates.
- BD-397: B3D-WP-12-15 says "Revoked carries reason veto", but `StateChanged` has no reason field. The veto is
  recorded as `StateChanged{to: Revoked}`, and the reason's place is left to the lead.
- BD-398: B3D-WP-12-18 makes Charters and EscalationRequests CELL-EFFECT records but names no variants for them.
- BD-399: B3D-WP-12-19 makes the Scorecard a CELL-EFFECT record but names no variant for it.
- BD-400: no variant for FMT-ALLOCRULE-1 editions, the AccessEvents of B3D-WP-12-20, or the G-RELEASE HumanAct.

### Values or names a decision does not set (kept as named lane choices or owner inputs)

- BD-391: B3D-WP-12-06 says "BD-391's 27 rows". After B3D-WP-07a-52 moved 304 and 329 to BD-040, this bead writes
  25 rows, and the 12-06 values were applied to those 25.
- BD-393: B3D-WP-12-09 does not cover how code reads OPEN-AUTH-1's closing decision entry. Nothing at M2 waits on it,
  because every Real release refuses 325 while OPEN-AUTH-1 is open.
- BD-395 and BD-396: B3D-WP-12-04 names no context for the guards digest or the conformance cert. Both use
  FMT-EFFECT-1/guards and FMT-EFFECT-1/conformance under the B3D-WP-02a-02 `<FMT>/<part>` rule.
- BD-396: mapping a subject outside `plan.body.scope` to 310 is a reading of B3D-WP-12-11's "terms … that differ from
  the ratified line".
- BD-399: B3D-WP-12-19 does not set the ScoreCounts invariant code (101) or Indeterminate on a zero denominator.
- BD-401: BD-401 has no direct br edge to BD-063 (`humanact::verify`, B3D-WP-02b-26). It reaches BD-063 through the
  BD-119 (WP-03 exit) ancestry. The lead should confirm whether a direct edge is wanted. None was added.
- BD-402: B3D-WP-12-03 does not set the OutboxDocument field names, and B3D-WP-03-64 does not set the code for an
  import-report conservation failure. The bead treats that failure as an internal error (exit 8).
- BD-404: B3D-WP-12-22 says dry_run is "available on derive, issue and request". "request" is read as `world mandate
  request`, which leaves `effect request-authority` and `plan request-ratification` at n/a. Charters have no
  FMT-IDS-1 prefix in B3D-WP-01a-05, so `world charter show` takes the bare CharterId. B3D-WP-12-22's plan
  id_discovery `plan list` is a §26 (WP-10) row, not BD-404's.
- BD-405: B3D-WP-12-23 does not set the refusal code for a reused idempotency key (110 used).
- BD-406: B3D-WP-12-60 names the PilotDesign fields but not their types (Duration, Money and String used) or the
  verdict and reason spellings.
- BD-410: the sale-splitting attack runs on `information_purchase`. B3D-WP-12-02 makes that the only mandatable Sim
  class, and `sale_award` is token-per-effect.
- BD-411: the purpose keys of the two `$7k` intents are a lane choice. They fix the losing intent's expected code at
  305 (one basket each; under B3D-WP-12-14's purpose key the same basket would give 312).
- BD-412: B3D-WP-12-16 does not say where the live `RequirementSource` implementation sits. It is placed in the
  T-layer harness.
- BD-413: "one row per label kind" (B3D-WP-12-53) is read as one row for each restriction field of the §28.11 Label.
- BD-415: B3D-WP-12-55 does not name the world count, which is frozen with the shock list. A 313 (in-band, over
  headroom) change fits none of the five classes and is reported separately; no sixth class was invented.
- BD-417: B3D-WP-12-56 does not say which registered known-worse candidate is the bad agent for each switch. They are
  registered and frozen with the inputs before the run.
- BD-418: B3D-WP-12-57 gives the rate card's form but not its fields or file name. The bead names four owner inputs
  (compute, token, owner-minute and ratifier-minute rates, each with unit and MoneyBasis) and sets no values.
- BD-900: B3D-WP-12-02 gives no rows for the TIMO allocation and cross-fund classes. Their ids, risk tier and ceiling
  are to be picked in the 12-02 format; the clock rule, header comment, intent_schema form and `independence =
  "human"` sod rows are applied. Also, adding `coi` to `Release` (as §28.6 says) changes the M1 golden that BD-246
  freezes under B3D-WP-07a-51. The regenerated golden is recorded in BD-900's evidence.

### Gate registration wording (B3D-WP-00F-a vs B3D-WP-12-50)

- BD-410, BD-411, BD-412, BD-413, BD-414, BD-416, BD-418 and BD-731: the 00F-a sweep row says these gates' rows are
  "not seeded". B3D-WP-12-50 puts each claim on its register line, so BD-007 seeds them. Each bead calls `xtask gate
  record <GATE> --register <row.toml>`, which works either way (Inserted, or RunsAppended on the seeded row). The
  lead should reconcile the 00F-a wording.

### Owner actions (named as owner inputs; no values invented)

- B3D-WP-12-57 (BD-418): the rate card's rates, the quarterly and annual task list, the auditor and the OPEN-THESIS-2
  approval. Until OPEN-THESIS-2 is approved and the rate card exists, the GATE-OPEX-01 verdict is Indeterminate and
  KILL-OPEX-1 is BlockedByData.
- B3D-WP-12-58 (BD-416): which humans hold the ratifier role in `config/authd_principals.toml`.

### Lead actions this lane relies on (verified, not changed)

- B3D-WP-12-01: `planning/beads/gate_beads.tsv` has `M2 GATE-AUTH-RECOVERY-01 BD-731` (line 77). The §36 register
  (plan_now:12886) and the §40.4 Authority row (plan_now:13396) show the gate at M2.
