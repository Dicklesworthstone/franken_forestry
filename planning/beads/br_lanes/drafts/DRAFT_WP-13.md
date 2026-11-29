# B3 decider draft — WP-13 (honesty loop: first prospective forecast campaign)

This draft decides all 23 open requests in `B3_DECISIONS_WP-13.tsv`. It is planning only. Nothing has been applied
to the plan parts, the beads, br or the register.

Citations are `plan:N` in the frozen `planning/snapshots/plan_final.md`. Every claim and every `old` string was
re-checked against the live parts (`planning/plan_parts/`, read at 13:25 on 2026-11-29) and against
`planning/beads/beads.tsv`. Text that exists only in the live plan, such as the 325 rule, is cited by the decision
that added it.

## Files

| File | Rows | What it holds |
|---|---|---|
| `DRAFT_WP-13.tsv` | 23 | one decision per request |
| `EDITS_WP-13.tsv` | 9 | plan-part edits in file order: P3B ×2, P5B ×4, PH_appendixH_lead ×1, P7_lead ×2 |
| `PATCHES_WP-13.tsv` | 7 | done_when patches: BD-420, BD-431, BD-433, BD-435, BD-437, BD-526, BD-527 |
| `ROUTE_WP-13.tsv` | 121 | description changes: 26 beads, 7 of them outside WP-13 (BD-007, BD-108, BD-281, BD-296, BD-526, BD-527, BD-529) |

Dry run: `apply_b3_batch: batch=WP-13 edits=9 parts=4 patches=7 register+=23 mode=dry`, with no problems.

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| bead-only | 16 | 01, 04, 05, 06, 09, 10, 40, 41, 42, 43, 44, 46, 47, 48, 49, 51 |
| plan+beads | 7 | 02, 03, 07, 08, 11, 45, 50 |
| answered | 0 | — |
| Owner action (this file only) | 12 items | see "Owner action" |
| Left for the lead | 4 items | parts of 47 and 44, the 13-04 contingency, and the new bead (creating beads is the lead's step) |

No request needs a new refusal code, so there are no NEWCODE items. Every refusal used is an existing one: 105, 181,
218, 221, 222, 224, 225, 226, 229, 240, 254, 257, 258, 262, 268, 270, 320 and 330. No decision adds a registry, an FMT
id or a cross-WP edge.

## plan+beads items, ranked by beads unblocked

| Rank | Request | Parts | Beads it unblocks | The edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-13-02 | P5B, PH | 12: BD-420, BD-296, BD-424…BD-430, BD-433, BD-434, BD-439 | BD-420 writes the M2 resolver rows and BD-296 the M1 AL/SC/VA FIA rows; H.1 names all three writers |
| 2 | B3D-WP-13-03 | P5B | 12: BD-108, BD-420, BD-422, BD-424…BD-430, BD-433, BD-435 | §33.9 defines "independently evidenced": `published.lo`/`.hi` from mirror evidence; the stated date sets neither |
| 3 | B3D-WP-13-08 | P5B | 12: BD-420, BD-422, BD-424…BD-430, BD-432, BD-433, BD-281 | §33.9 "observation bounds" are the blob's Time cells; the Snapshot has no such field |
| 4 | B3D-WP-13-07 | P5B | 5: BD-435, BD-007, BD-437, BD-424, BD-439 | the GATE-DATA-04 register line says Discipline |
| 5 | B3D-WP-13-11 | P7_lead | 4: BD-437, BD-526, BD-527, BD-529 | §40.6: LIVE carries the one M4 KILL-FCST-1 assessment; GATE-MKT-02 and §37 add none |
| 6 | B3D-WP-13-45 | P3B | 3: BD-427, BD-428, BD-433 | OPEN-MKT-1's default points at OPEN-FCST-3's 5 products, not a §33.9 list that does not exist |
| 7 | B3D-WP-13-50 | P7_lead | 1: BD-430 | §40's annual lanes are LANDFIRE Dist, NBAC and MTBS; the IDS extent is a coverage mask |

## Lead items

### B3D-WP-13-04 against B3D-WP-08-32: Real{public}, not Sim (override)

- **Decision.** BD-431's G-PUBAUTH e2e runs in `WorldKind::Real { tenant: PUBLIC_TENANT }`, as B3D-WP-08-32
  requires, in a scratch FFOREST_HOME. The scratch home is never merged, imported or exported as the campaign
  ledger, and the script fails unless the campaign CELL-FCST head is byte-identical before and after the run. The
  lane's four plants, the 221 control and the transcript path all stand.
- **Why the 325 concern does not bite.** The scratch study is committed through BD-277's StudyRegistration path,
  the same one BD-289 uses for the M0 Real{public} studies.
  - That path is a role-checked Custom record (agent 330, B3D-WP-08-51), not a HumanAct.
  - A StudyRecord has no world.
  - So "a Real-world act refuses 325 until OPEN-AUTH-1 closes" (B3D-WP-02b-26; live P2 §12.4) does not apply.
  - If it did apply, BD-289's M0 studies would hit it first, before M2.
- **Why the Sim exception loses.**
  - It buys no schedule: BD-433 already depends on BD-431, and BD-439 needs both.
  - It changes ForecastId bytes, since world is inside them (plan:1471).
  - It needs a Sim-only key, and it sets a precedent against 08-32.
- **Flag for the lead.** If the study commit is ever made a HumanAct, the 325 rule blocks M0 (BD-289) as well as
  BD-431. That is a WP-08/WP-02 conflict to settle in those lanes. B3D-WP-02b-26's beads list does not include
  BD-277.

### B3D-WP-13-51: 08-34 against 08-66 (lane's direction, narrower)

- **What the register entries say.**
  - B3D-WP-08-66 gives `forecast register` 221 for a question in no open study.
  - B3D-WP-08-34 says an unrostered question "is registered and scored in none".
- **What the live text says.**
  - BD-277's description already builds both rules: `fill_from_study` returns 221 (test `fill_from_study_221`), and
    `studies_for` binds an unrostered full record to no study (test `study_resolution_by_roster`).
  - P2 says 221 is for using an unregistered output (plan:1704) and that "221 tells agent to register now"
    (plan:1713).
  - P3B (`ttpt:<product>:<release>`), P4 (§27.10 "`forecast register/score` on public resolvers") and P5B (§33.7's
    BD-431 sentence) do not contradict either rule.
- **Decision.**
  - On the verb path, `forecast register` refuses 221 and appends nothing. Every WP-13 lane fixture asserts this:
    late lots, issues and releases, and lanes closed by KILL-FCST-2.
  - 08-34's sentence is not struck. It is read narrowly: it covers S1 `register(batch)` full records and BD-289's
    bootstrap import, whose witnessed chain lines must not be refused. Any later score, calibration or gate use of
    such a record refuses 221 (G-FCST-2).
- **Override.** The lane asked to strike the sentence. Doing so would make the bootstrap import refuse a witnessed
  line that no study lists.

### B3D-WP-13-02 and B3D-WP-13-11: owner beads, milestones, edges

- **13-02 (override).**
  - BD-420 (WP-13, M2) writes every M2 FMT-RESOLVER-1 row. It is upstream of all seven lane beads; BD-907 is the
    precedent for a non-BD-108 row writer.
  - BD-296 (WP-08, M1) writes the AL, SC and VA FIA rows for the states it runs. Its GATE-FCST-02 state runs are M1
    (B3D-WP-08-73), so they cannot wait for an M2 bead.
  - The lane proposed seven lane beads each appending to one registry. A single writer keeps every value's source
    citation in one review.
  - No edge is added: BD-420 reaches BD-108 through BD-119, and BD-296 through BD-289.
  - The P5B §33.7 sentence and the H.1 row name the writers.
- **13-11.**
  - BD-437 (WP-13, M4) computes the one KILL-FCST-1 KillAssessment. BD-526 (GATE-MKT-02) records measurements only.
    BD-527 lists the kill by reference.
  - BD-529, the M4 closer, already depends on all three. It binds BD-437's digest and checks that BD-526's
    auction-study raw n and n_req match BD-437's.
  - This overrides the lane's edges. The lane wanted BD-527 → BD-437 and BD-437 → BD-526, and both are cross-WP edges
    to non-exit beads.

### B3D-WP-13-05 and B3D-WP-13-40: missed registrations and "admitted"

- **Admitted** means four things hold:
  - the first-per-key candidate exists (B3D-WP-08-34);
  - it has a same-transaction baseline (INV-FCST-4);
  - its witness is gate-eligible before BD-278's first_publication (BD-068);
  - under the strict rule, the witness is also before valid.lo (INV-FCST-1).
  Admission does not depend on lane power or 226.
- **Missed registration** means no candidate exists when the question's first publication is imported, which is when
  222 starts refusing its registration.
  - It is counted as its own key, `missed_registration`, in BD-423, BD-433 and GATE-DATA-04's per-lane block.
  - It is kept apart from GATE-DATA-04's supply "missing", and it appears in no FMT-SETTLE-2 receipt and no e-process
    unit.
  - GATE-LIVE-01's 16 frozen keys are unchanged; roster_count already counts it.
- **Override (partial).**
  - The lane counted misses inside GATE-DATA-04's "missing", which would mix a forecaster's omission with a
    publisher's.
  - The lane's 223 freeze rule for the CampaignIndex is dropped. The M0 studies already hold registrations, and the
    index is now derived (complete by rule) rather than chosen.
  - Roles use §10.4's permitted-use strings instead of a new enum.
- **13-40.** Lots are keyed by the publisher's lot id as the series, with no `<stream_id>/` prefix (see 13-08).
  - Notices are captured with `data mirror`, not as FMT-SNAP-1, so a notice can never be a first publication.
  - There is one study per notice, following the frozen-at-commit reading that the owner is asked to confirm
    (B3D-WP-08-51).
  - How GATE-FCST-03 combines the notice studies stays with that ruling.

## Overrides of the lane's recommendation

| Request | Lane recommended | This draft | Reason |
|---|---|---|---|
| 13-02 | each lane bead writes its rows | BD-420 writes all M2 rows; BD-296 the M1 FIA rows | one reviewed writer upstream of the lanes; the FIA state runs are M1 |
| 13-03 | stated date raises lo; negative capture's RecordTime.hi; recovery before the due date | stated date sets neither bound; RecordTime.lo; recovery by the expected_available upper bound | INV-FCST-1 needs lo no later than the true posting (plan:1679, 1127); the lane's due-date test precedes any publication |
| 13-04 | Sim scratch home | Real{public} scratch home | above |
| 13-05 | misses inside GATE-DATA-04 "missing"; 223 freeze rule; new role enum | separate `missed_registration`; no freeze refusal; §10.4 strings | above |
| 13-07 | ClaimType Reconciliation | Discipline | GATE-DATA-04 checks supply process with controls and receipts (plan:11616); agreement with outcomes is GATE-LIVE-01's claim |
| 13-08 | stream bound by series = stream_id | stream = the study's resolver row; series is the row key | B3D-WP-08-45 and the FIA form (`fia.slot.<hex>`) already use series as the row key |
| 13-09 | study registration is an entry point; region mismatch gives 262 | a study has one resolver, so it cannot span domains; region mismatch fails BD-433's launch test | a mismatch is a data error, not pooling |
| 13-10 | import inside WP-08's `forecast resolve` and `forecast score` | import in WP-13's settlement driver before each score dispatch | no WP-08 verb changes; §10.7 already routes scoring through the U driver (plan:1641) |
| 13-11 | adds BD-527 → BD-437 and BD-437 → BD-526 | no edges; BD-529 compares | cross-WP edges to non-exit beads are not allowed |
| 13-40 | `<stream_id>/<lot>` series; notices as FMT-SNAP-1 `notice:` releases; GATE-FCST-03 union | lot id as series; notices by `data mirror`; union left to the 08-51 ruling | keeps BD-278's first_publication unchanged |
| 13-44 | forecast side reads BD-201's table inside WP-08 entry points | study values (power None, empty tolerances) plus the CampaignIndex role, checked at launch; 181 at WP-13 entry points | avoids a fforest-verify → fforest-market edge and an FMT-STUDY-1 field |
| 13-49 | pin digest in the NullContract order_and_scope | pin bound in the CampaignIndex | leaves WP-08's NullContract unchanged |
| 13-50 | IDS a lane with no questions until a plan edit | IDS extent a coverage mask; §40 list corrected | plan:1404-1415, 11199, 11445 |
| 13-51 | strike 08-34's last sentence | read it narrowly | above |

Additions that do not override anything:
- 13-42: an empty reference window gives no baseline, so the candidate refuses 224.
- 13-41: the baseline's Dirac basis is the newest results snapshot's CAS root.
- 13-06: the alert record names its recipients.

## Accepted entries amended or read (none contradicted silently)

- **B3D-WP-08-34** is read narrowly, not struck (13-51).
- **B3D-WP-08-45** is refined (13-08). BD-281 picks the resolver row by `ForecastRecord.resolver`, because several
  TTPT streams share one source_key. question.series stays the row key inside the release.
- **B3D-WP-08-76** asked for the split bead to depend on BD-426. The specification below uses BD-439, the WP-13 exit,
  instead, because a cross-WP edge may only go to an exit or interface bead.
- **B3D-WP-08-51.** 13-40 follows the recommended "roster frozen at commit" reading, which is still in the owner
  queue.
- **B3D-LEAD-09 (4).** BD-007's seeding test derives seeded rows from register lines that state a claim, so 13-07's
  edit adds the GATE-DATA-04 row without changing BD-007's done_when. BD-435 adds only the run slot.
- **B3D-WP-03-11** is applied unchanged to the M2 rows (13-02).

## Left for the lead (not guessed)

1. **13-47: how the two macro horizons map to studies.** The estimands, law, baseline and FRED comparison are
   decided. The open part: a target month's question cannot sit in two open studies of one lane, because
   B3D-WP-08-66 resolves one open study per question and B3D-WP-08-34 makes the first per (study, question,
   procedure) the candidate. A 3-ahead forecast would then be the 1-ahead study's candidate. Options:
   - (i) Amend B3D-WP-08-66 and -34 so that, when one lane has several open studies listing a question, a forecast
     binds only to the study whose horizon equals its info-set lead. Then there is one study per (series, lead).
   - (ii) One study per series, with the lead as a property of the registered procedure: two procedures, each with
     its own candidate and baseline. The StudyRecord's single horizon is then the longer lead, and segment.horizon
     no longer equals the procedure's lead.
   The drafter leans to (i), because the StudyRecord already carries one horizon, but it amends two accepted WP-08
   entries.
2. **13-44 residual.** A forecast-side Correction, or a gym-feed read of an LDAF receipt outside WP-13's driver, is
   not covered. Options:
   - a role or purpose field in FMT-STUDY-1 (BD-277, a format change);
   - the WP-08 bead that owns Corrections and the gym feed reads the CampaignIndex role (needs that bead to reach the
     WP-13 exit).
3. **13-04 contingency.** Only if the lead rules that a study commit is a HumanAct; see above.
4. **The live GATE-FCST-02 addendum bead.** The specification is below; creating it is the lead's step.

Not in this batch: B3D-WP-10-09 (is BD-435 the M2 KILL-DATA-02 recorder for BD-348?) stays with WP-10 and the lead.
13-07 gives BD-435 the `kill_data_02_support` measurement either way.

## Owner action (no DRAFT row decides these)

1. **OPEN-FCST-2 (B3D-WP-08-46):** the δ prior and SD[d] per lane. Until then every campaign study has power None and
   stays descriptive (226).
2. **Study commits by the §10 owner (B3D-WP-08-51):**
   - the M2 lane studies;
   - one auction study per mirrored WA DNR sale notice or BCTS posting, before its first auction day (13-40);
   - the ldaf.quarterly study with power None and empty tolerances (13-44);
   - the annual studies, after their pins (13-49).
   Each StudyRecord freezes its Constant CRPS span or interval level (13-46, 13-47, 13-48).
3. **The B3D-WP-08-51 confirmation** that a roster freezes at commit. It is already in the owner queue; 13-40 assumes
   "confirm".
4. **Values for every new resolvers.toml row (13-02)**: region_domain, cluster_unit, unit_basis, lags and cadence,
   each with its source.
   - The pooled lanes must share a region_domain or their pooled studies refuse 262 (13-09): WA DNR with BCTS for
     GATE-FCST-03, and the pooled FIA states with each other.
5. **The ids map** `docs/delivery/campaign/ids.csv` (B3D-WP-03-52's columns: stream_id, ResolverId, LaneId, SeriesId,
   RegionId) for every M2 stream, before BD-433's freeze (13-02).
6. **TTPT and LDAF rosters (13-45).**
   - Five TTPT products. Recommended: the five product rows TTPT prints.
   - The LDAF roster. Recommended: pine sawtimber, pine chip-and-saw and pine pulpwood in all 5 areas, bid column
     (15 cells).
7. **WA DNR sale terms (13-41):** mirror them as an FMT-SNAP-1 if they state that the appraisal is the minimum bid.
   Until then the appraisal is a predictor.
8. **An AnnualLanePin per annual stream (13-49, data lead):** product version and survey scope, recorded before
   the study commit.
9. **The canonical Federal Register endpoint URL (13-46, B3D-WP-03-36 rule).** Until it is verified, the trade
   streams are Pending (268).
10. **The program start instant (B3D-WP-08-70),** which also opens 13-06's PM-6 window.
11. **The GATE-FCST-02 addendum approver and an alternate (B3D-WP-08-75),** used by the split bead below.
12. **A Human principal** to commit BD-431's scratch study (13-04). It needs no new key unless study commits become
    HumanActs.

## New-bead specification: the live GATE-FCST-02 addendum (B3D-WP-08-76; split of BD-296)

| Field | Value |
|---|---|
| Id | lead assigns (free WP-08 ids: BD-297, BD-298) |
| Title | §10.9 GATE-FCST-02 live publication addendum per state (BD-296 split) |
| WP / milestone | WP-08, M4 |
| br | label `split-b3`, external-ref `BD-296.b`, parent-child to the WP-08 epic only; no parent link to BD-296, so BD-296 still closes at M1 and BD-349 is not held |
| Depends on | BD-296 (same WP); BD-439 (WP-13 exit, which reaches BD-426, BD-285 and BD-880) |
| Depended on by | BD-529 (M4 closer; closers may depend on post-exit gate beads) |

**done_when (773 characters):**

> For each GATE-FCST-02 state run <STATECD>:<Y> that BD-296 recorded, at target Y's first publication commit the
> outcome snapshot (release <frame release>/outcome/<Y>, vintage tag the EXPCURR EVALID with END_INVYR = Y, else
> 257), resolve its approved slots through BD-426, and append one FMT-GATEADD-1 addendum with BD-296's tested
> writer: same prior, study, definition and scope, anchored checked_at, approved_by the owner's named approver (not
> the runner). It carries N, R, rate, m_lo/m_hi with unresolved d set to −3/4 then +3/4 via BD-285's scorer, and
> excludes_zero. No new α; a restatement is a separate dated addendum; a detached parent or re-spend refuses 240
> (BD-270). A state unpublished at the M4 cut gets a Pending addendum naming its expected_available interval.

The quoted text is wrapped for this file. In br it is one line.

Notes for its description:
- **Why M4.** GA FIA evaluations publish 6.8–14.4 months after the inventory year (plan:1408), after BD-296's M1
  close. A state still unpublished at M4 is recorded as Pending, not dropped.
- **Why BD-439 and not BD-426.** BD-426 is a WP-13 lane bead, and a cross-WP edge may only target an exit or
  README interface bead. BD-439 reaches BD-426's approved-slot resolver (13-43).
- **Formulas.** m_lo, m_hi and excludes_zero are BD-296's description formulas (B3D-WP-08-75); the approver is
  B3D-WP-08-75's owner-named PersonId.
- **Scope.** The scope string per run is `<STATECD>:<Y>` (B3D-WP-08-73). AL, SC and VA appear only where BD-296 ran
  them.

## Checks run

- `old` uniqueness. Every EDITS row's `old` occurs once in the live part, simulated in file order. P5B was re-read
  after another batch changed it at 13:25.
- Prose lines. Every line touched by an edit is 118 characters or fewer; table and register rows are exempt.
- Backticks. The only CamelCase name backticked in an edit is `RecordTime` (in `RecordTime.lo` and `RecordTime.hi`),
  and it is defined in a fenced block (plan:1127).
- done_when patches. Each `old` occurs once in the current beads.tsv. The lengths after patching are:

  | Bead | Before → after |
  |---|---|
  | BD-420 | 386 → 478 |
  | BD-431 | 356 → 435 |
  | BD-433 | 359 → 417 |
  | BD-435 | 316 → 336 |
  | BD-437 | 757 → 768 |
  | BD-526 | 650 → 702 |
  | BD-527 | 680 → 632 |

  All are 800 or fewer. BD-529 (742) gets a ROUTE row only. The probed beads (BD-160, 163, 166, 167, 168, 173, 242,
  471, 472, 473) are untouched and all at 800 or fewer.
- Patches and routes. Every patched bead has a ROUTE row for the same request, and every routed bead exists.
- Generator. `scripts/gen.py` and `scripts/rows.py` are in `$BUILD_SSD/tmp/brconv/decider/WP-13/`.
