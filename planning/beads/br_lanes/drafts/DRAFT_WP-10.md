# B3 decision draft: WP-10 (Analog-SabinePine-01 wedge and milestone closers)

Drafter: B3 decider for lane WP-10, 2026-11-29. Source: `planning/beads/br_lanes/B3_DECISIONS_WP-10.tsv`, 36 open
requests (B3D-WP-10-01…10, -20…30 and -40…54), plus B3D-WP-10-37. I appended -37 to the request file at the
coordinator's direction, after the WP-08 apply pass found BD-292's wedge world unpinned (`B3_APPLY_WP-08.md`, BD-292). Claims were checked against the current parts, assembled to
`$BUILD_SSD/tmp/brconv/decider/WP-10/plan_now.md`. Citations give `plan:N` for the frozen snapshot and
`plan_now:N` for text added since it froze.

| File | Rows |
|---|---|
| `DRAFT_WP-10.tsv` | 37 decisions |
| `EDITS_WP-10.tsv` | 5 plan edits: P7_lead ×2, P2, P01_lead, P5B |
| `PATCHES_WP-10.tsv` | 11 rows: 5 depends+ and 6 done_when |
| `ROUTE_WP-10.tsv` | 85 description routes |

**Dry run.** `apply_b3_batch.py --batch WP-10` reports `edits=5 parts=4 patches=11 register+=37 mode=dry` with no
problems. I also applied the five edits to a scratch copy of the parts (`…/decider/WP-10/sim/`) and ran the checks
there:
- `assemble_plan.py`: problems=0.
- `check_types`: undefined=0.
- `check_ownership`: candidates=0.
- `check_xrefs`: 123 problems against 124 on the unedited plan, so the edits add none.

**Patched done_when lengths after the patches.**

| Bead | Characters |
|---|---|
| BD-331 | 733 (two patches) |
| BD-330 | 508 |
| BD-435 | 415 |
| BD-111 | 546 |
| BD-078 | 501 |

All are under the 800-character cap.

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| answered | 0 | none (10-45's seed half is answered by §27.6 but its refusal half needs a decision, so it is bead-only) |
| bead-only | 33 | all others, including the added 10-37 |
| plan+beads | 4 | 10-04, 10-07, 10-08, 10-42 |

## plan+beads items, ranked by beads unblocked

| Rank | Req | Edit | Beads unblocked |
|---|---|---|---|
| 1 | B3D-WP-10-04 | P7_lead §40.1 Closure: the milestone closure is one §36.1 decision entry | 5: BD-330, BD-349, BD-348, BD-499, BD-529 |
| 2 | B3D-WP-10-08 | P7_lead §40.1, new "Close ADR" bullet: each closer drafts `docs/adr/<M>-close.md` and fills the next allowlist row's approval fields | 4: BD-330, BD-349, BD-348, BD-499 |
| 3 | B3D-WP-10-07 | P2 §12.6 KILL-LEDGER-1: BD-088 runs GATE-LEDGER-01's registered M1 slot | 4: BD-078, BD-088, BD-111, BD-349 |
| 4 | B3D-WP-10-42 | P01 GATE-WEDGE-01 register line, plus the companion P5B KILL-DATA-01 row: the gate's TTPT leg equals the kill's trigger, and the denominator is defined | 3: BD-331, BD-112, BD-434 |

The two P7_lead edits touch different lines of §40.1 (the Closure bullet's second line, and the line ending "checks
both directions."), so they apply in either order.

## Accepted entries reused, and consistency

- **B3D-WP-09-37 (c), the edge BD-346 → BD-186.** The WP-09 draft left it to the lead, together with 10-02 and
  10-06. 10-06 now proposes it with BD-186 as a README interface bead (patch row 3).
- **10-02 matches what WP-09 cites:** `fs1-thin`, MicroBasket, Stand, and a ledger separate from mb-confirm.
- **B3D-LEAD-09 (4), with the pending B3D-WP-00F-a sweep.**
  - GATE-WEDGE-01 is not seeded, so BD-331 registers its row (10-43).
  - BD-078 registers its run slots before its first run, and a row can never change after that run. This is why
    10-07 registers both the M0 and M1 slots up front.
  - BD-338 adds its BASE-01 slot (10-23).
  - No GateDef argv anywhere. B3D-WP-02b-11's argv rule is not cited.
- **B3D-WP-06b-01** (the §36.1 unarmed-kill paragraph, plan_now:12777) is the record form behind:
  - 10-07: KILL-DATA-03 at M1;
  - 10-09: KILL-DATA-02 at M2;
  - 10-29 and 10-43: bets go to `docs/adr/<ID>.md`;
  - 10-04, 10-05, 10-20, 10-25, 10-48 and 10-49: decision entries in place of new formats.
- **WP-13 lane report, line ~124.** BD-435 writes `kill_data_02_support` from BD-434's alert. 10-09 accepts the
  KillAssessment the report made conditional.
- **B3D-WP-07a-02 (mb-confirm)** sets the structure, g, horizons, rate and continuation for 10-26. Also reused:
  - B3D-WP-07a-11 and -12 (task columns, witnesses);
  - B3D-WP-07a-30 (the probe), -35 (GridSpec), -37 (no M1 automaton), -40 (g), -48 (FMT-PLANTED-1);
  - B3D-WP-07b-01 (BASE-01 is KnownAnswer, and its record is BD-338's) and -02 (FOIL-7 is an M3 exclusion).
- **Other entries reused:**
  - B3D-WP-03-58: the LA thresholds, Pending/268 counting as neither, and BlockedByData;
  - B3D-WP-03-11: the resolver rows;
  - B3D-WP-04-47: the MVC-0 pin, plus 267 for an absent or unpromoted Landbase;
  - B3D-WP-02b-04: the runtime clock;
  - B3D-WP-02b-06 (d): CONTRACT.md;
  - B3D-WP-06a-27: MisspecKind::Contractor;
  - B3D-WP-08-94: T-linking tests.

## Overrides of the lane's recommendation

| Req | Lane | Draft | Why |
|---|---|---|---|
| 10-03 | (a): BD-330 evaluates a non-checkpoint KILL-DATA-02 assessment on the Week-1 mirrors | No M0 KillAssessment and no closer evaluation. BD-330 cites BD-119's drill record, and its done_when is patched to match | A closer must not produce evidence, and BD-119 already records the drill (plan:12659) |
| 10-04 | New FMT-MSCLOSE-1 and `xtask milestone close` | One §36.1 decision entry plus the existing `xtask gate closure` listing | §36.1 already has the entry, ADR and output= forms, so a new FMT and verb would duplicate them |
| 10-05 | New FMT-BUILDMATCH-1 | A §36.1 decision entry with the same fields | Same reason; no new FMT id is needed |
| 10-07 | (b): two new M1 beads | Existing M1 beads: BD-088 (WP-02) and BD-111 (WP-03) | Both are already M1 ancestors of BD-349 in the right WPs. KILL-DATA-03 is unarmed at M1 |
| 10-08 | `docs/adr/ADR-SCOPE-<M>-CLOSE.md`; BD-330, 349, 348 | `docs/adr/<M>-close.md`; BD-499 added | Avoids colliding with the registered ADR-SCOPE-01…05 ids; the M4 row also needs an M3 close ADR |
| 10-09 | Attach to the gate record's dispositions | §36.1 unarmed-kill KillAssessment | GATE-DATA-04 arms no kill, and dispositions are keyed by arming runs |
| 10-20 | MarketStructure includes Stress(MillClosure); 11 kinds | MillClosure excluded; Contractor listed inapplicable; GrowthFamily classes stay under KILL-GROW-FAMILY | MillClosure is a BD-882 calibration challenge (plan:8191-8193), as the lane itself argues for MortalityHazard and HaulCost. Contractor was added by B3D-WP-06a-27. Plan:3704 keeps the families as classes |
| 10-26 | J = 8; min_effect and ni_margin set by the gym lead | J derived from the 10-20 roster; min_effect and ni_margin are an owner action | The lane's (a) contradicts its own 10-20 roster. Promotion needs one BL-2 NI bound per non-CS condition (plan:8328-8332). Value thresholds are owner scope |
| 10-29 | A dispositions item, re-evaluated at M2 | `docs/adr/BET-GYM-2.md`; M1 only | §36.1 records a bet's outcome as an ADR, and BET-GYM-2 is an M1 bet |
| 10-43 | Scope 'M0 wedge'; BET-5 as a decision-log entry | Scope `wedge`; `docs/adr/BET-5.md` | The milestone is its own GateRun field; this is the §36.1 bet form |
| 10-44 | Add an excluded-capability list to the FMT-TASK-1 row | No new field: 606, 612, 611 and usage errors from what the world offers; the list lives in BD-332's decision entry | B3D-WP-07a-11 fixed the `[[task]]` columns |
| 10-45 | Mismatch refuses 258 | Mismatch refuses 218 (exit 8); absent or unpromoted refuses 267 | 258 is for unpinned resolution, FIA snapshots and vintage tags. A value that differs from its pin is 218 |
| 10-48 | New derive_key context "FMT-BELIEF-1/wedge-binding" | §36.1 decision entry | Keeps FMT-BELIEF-1 unchanged |
| 10-49 | seed_root is the sealer-held wedge commitment | `derive_key("FFOREST-SEEDROOT-1")` over "Analog-SabinePine-01/belief/v1" | The campaign σ exists only at campaign open, after BD-334, and the bitwise regeneration test needs a public seed |
| 10-50 | Each check at a 90% interval | Family-wise level 1 − 0.10/k | Nine checks at 90% each would fail a correct member about 61% of the time |
| 10-51 | Filed as BD-105's production run | BD-131's post-promotion MVC-0 rebuild (`corpus build --tier mvc0`) | BD-105 is M0 and precedes the Landbase whose cells haul_cell names. BD-131's rebuild is the pinned manifest |
| 10-52 | Synthetic test dialects; real stream id `wa.dnr.auction` | BD-104's real dialects, synthetic provenance and synthetic stream ids | §5.2 asks for dialect-native rows, and fixtures must stay out of real lanes |

## Undecided (left for the lead)

None of the 37 is left without a technical answer. These parts wait on others:
- **10-20, sealed-class content.** The gym lead chooses it under OPEN-GYM-8 (default: allowed, existence and
  commitment disclosed).
- **10-26, min_effect and ni_margin.** These are owner values; see below.
- **10-47, the fallback bead.** It needs the lead to file it; see below.

## Owner action

| Item | Recommendation | Waits on it |
|---|---|---|
| Ratify each milestone-close ADR, `docs/adr/<M>-close.md` (10-08) | Ratify each closer's draft at its exit | Moving `active` to the next FMT-ALLOW-1 row. The M1 close ADR is also the §40.4 preauthorization of both M2 waves. Closers BD-330, BD-349, BD-348 and BD-499 close only after ratification |
| fs1-thin `min_effect` and `ni_margin` (10-26) | 0 and 14.747 $/ac PV, the mb-confirm values (B3D-WP-07a-02) | BD-341's freeze, and so BD-342, BD-344, BD-346 and BD-347 |
| Complete `tx.ttpt.pine_cns` and `tx.ttpt.pine_pulp` resolver rows (10-53; B3D-WP-03-11 form, §10 owner) | Supply region_domain, cluster_unit, unit_basis and expected_lag_days, each with its source | BD-345 registering chip-and-saw and pulpwood. Until then it registers pine_saw only and records BlockedByData |
| OPEN-GYM-1, OPEN-GYM-2 and OPEN-GYM-3 defaults used by 10-26 | Keep the fail-closed defaults: minimax; 5% real effective; {30, 40} ± 3 | BD-341's freeze, if the owner or gym lead wants other values |
| LA thresholds (Data Lead; B3D-WP-03-58 (1), existing) | As already filed | 10-41's LA-only branch |

## Lead actions

1. **README interface beads.**
   - BD-141 (Landbase verbs) and BD-186 (inventory, growth and regime verbs), for 10-06.
   - BD-179 (M0 FIADB fact receipts), for 10-40.
   - The PATCHES rows carry the edges: BD-347 → BD-141, BD-347 → BD-186, BD-346 → BD-186 and BD-331 → BD-179.
     A fifth edge, BD-292 → BD-149 (10-37), goes to the WP-04 exit and needs no README change.
   - An ancestry check over beads.tsv, plus br's BD-342 → BD-343 and BD-342 → BD-344 edges, found no cycle.
   - BD-179 must close inside BD-331's two-week window after BD-114.
2. **File one WP-05 bead (10-47).**
   - Title: "§14.8 KILL-FF-GROWTH fallback: interval-bounded empirical FIA yield-table family (Estimated only)".
   - Depends on BD-166, BD-167 and BD-169.
   - Add BD-189 depends+ the new bead. I cannot write that patch because the bead has no id yet.
3. **BD-088's done_when is already 846 characters**, over the 800 cap. 10-07 therefore changes BD-088 by ROUTE only,
   with no patch. The lead may want to trim it.
4. **BD-330's description is about 24 bytes under the 40,000-byte cap.**
   - The BD-330 routes (10-03, 10-04, 10-08, 10-43) are short, but the apply pass may still have to trim the
     description.
   - The done_when patch (10-03) shortens nothing.
5. **No KILL-DATA-02 recorders at M3 and M4 (10-09).** None is decided here; they are outside this request.
6. **BD-292's `family` and `members` fields (10-37).** 10-37 pins the GATE-CAL world's stands, mills and
   horizon only. These two fields name the CorrectlySpecified truth family (growth member, price process) and its
   members. They cannot be BD-337's analog-sabinepine-01 row, because BD-337 descends from BD-292 (checked on
   beads.tsv). B3D-WP-08-82 calls them "its CorrectlySpecified family as an S0 FamilyDigest" without
   naming the producer. The lead should assign it: a WP-07 bead that BD-260 already reaches (BD-882 reaches
   BD-189 and BD-131) is the natural home.

## Notes per request (one line each)

- **01** Tests live in fforest-cli integration targets; T-linking checks stay in fforest-verify; other records are
  §36.1 decision entries.
- **02** `fs1-thin`, MicroBasket, Stand, its own α ledger.
- **03** KILL-DATA-02 has no M0 checkpoint.
- **04** Closure is one decision entry.
- **05** The release build is BD-342's CI receipt; match records are decision entries.
- **06** Three CLI-verb edges.
- **07** BD-088 runs LEDGER-01's M1 slot; BD-111 writes the unarmed KILL-DATA-03 assessment.
- **08** Close ADRs come from the closers.
- **09** BD-435 writes the unarmed KILL-DATA-02 assessment.
- **10, 21, 28** Sibling planted-ordinal campaigns; the wedge flow stays at i = 1.
- **20** The roster.
- **22** Analyst read manifest plus a truth-swap test.
- **23** BASE-01 design entry and sizing.
- **24** NC-1 is harness-only on separable PriceTaker worlds.
- **25** thin_v3.pol and the discovery entry.
- **26** Contract values, with J from the roster.
- **27** Quotes last 24 h.
- **29** BET-GYM-2 is recorded in an ADR.
- **30** Reuse or re-run is decided by the FMT-PLANTED-1 class.
- **37** The GATE-CAL world:
  - stands: the pinned MVC-0 Landbase's Stand units;
  - mills: the wedge AnalogMillUniverse, whose Sawlog nodes are the sawtimber nodes;
  - horizon: 24 annual GrowthCalendar periods from horizon_start;
  - binding: BD-292 depends+ BD-149, plus a binding decision entry; BD-260 and BD-261 refuse 218 on a mismatch.
- **40** BD-179 becomes an interface bead.
- **41** The FIA counting predicate.
- **42** The TTPT leg equals the kill trigger.
- **43** GATE-WEDGE-01's row, scope document and BET-5 ADR.
- **44** Exclusion through capabilities.
- **45** The seed via ClusterKey; 218 or 267.
- **46** The area_gis band rule.
- **47** A new WP-05 fallback bead.
- **48** The growth binding entry.
- **49** The BeliefSpec pins.
- **50** The family-wise TTPT admission check.
- **51** The BD-131 rebuild builds the mill universe.
- **52** The tabular KAT pins.
- **53** Quantile forecasts; the owner's resolver rows.
- **54** The n_eff label rule.
