# B3 decision drafts: WP-07 (gym)

Drafted 2026-11-29 for the lead from `B3_DECISIONS_WP-07a.tsv` (52 requests) and `B3_DECISIONS_WP-07b.tsv` (18). Cites are `plan_now:N` in the current assembly, made after batch LEAD-13c (15,124 lines, from `python3 -I planning/tools/assemble_plan.py`).

Files, all in `planning/beads/br_lanes/drafts/`:
- `DRAFT_WP-07.tsv`: the decided rows.
- `EDITS_WP-07.tsv`: plan edits, in application order.
- `PATCHES_WP-07.tsv`: done_when, title, depends+ and depends- patches.
- `ROUTE_WP-07.tsv`: per-bead changes.

## Counts

| Scope | Rows |
|---|---|
| answered | 2 |
| bead-only | 41 |
| plan+beads | 25 |
| owner (in this file only, not in the TSV) | 2 |
| **total** | **70** |

The files hold 49 EDITS rows, 73 PATCHES rows and 230 ROUTE rows. No request is left undecided apart from the two owner rows and the lead follow-ups listed below.

## Rulings applied from the register

- **B3D-LEAD-09.**
  - Run beads register their own FMT-GATE-1 rows before their first run.
  - Claim types go on register lines, and lane scope strings stand where the plan is silent (07b-01, 07a-62).
  - `peer` stays where LEAD-09 placed it (07a-01).
- **B3D-WP-00-07.** BD-006 seeds code, name, exit and owner, and the WP bead completes the rest. This applies in 07a-03 (630) and 07a-13 (601–628), and the same split applies to 304/329 in 07a-52.
- **B3D-WP-00-20.** Verb-row conventions (07a-50, 07a-53).
- **B3D-WP-01a-14 / -16 / -61.** The retryable rule, the draw-identity tuple and the `<x>` placeholders (07a-13, 07a-27).
- **B3D-WP-01b-19.** FMT-DISCOUNT-1 discount-v1 is the single discount procedure (07a-18).
- **B3D-WP-02a-01 / -02 / -10 / -19 / -20 / -29.**
  - The §12 binary rule and the `<FMT>/<part>` contexts apply.
  - FMT-CERT-1 trace entries carry the env trace root.
  - Seed root and replicate keys are used as accepted.
  - A runtime restart is a rerun (07a-11, -12, -21, -24, -27).
- **B3D-WP-02b-02 / -06 / -09 / -11 / -13 / -14.**
  - Gym module placement and the 629 name form apply.
  - The attack-row and predicate rules apply.
  - KA-01 files two per-target records, and check-det keeps its banned set (07a-01, -13, -62, -64, -75).
- **B3D-WP-05a-34 / -35.** BD-259 reads BD-156, and COST-01 binds the reference HostId (07b-01, 07b-07).
- **Accepted after this draft started, and checked against:**
  - **B3D-WP-08-82 / -83 / -84 / -85.** These make 07b-08 and 07b-09 `answered`, which withdraws this draft's earlier one-target and ratio-of-sums proposal for 07b-09.
    - They move the 07b-10 and 07b-11 fixtures out of BD-292's typed CalRunPlan and into FMT-KA-1 rows.
    - They place 07b-11's MillClosure node in the wedge campaign world's market.
  - **B3D-WP-08-17.** BD-730 cross-checks KA-PROMO-RARE against BD-735 (07b-14).
  - **B3D-LEAD-13.** 247 is now taken, which does not affect 630.
  - **B3D-WP-04-13.** BD-235 reads the Landbase only through the §13.4 trait (07a-02, 07a-15).

## plan+beads items, ranked by beads touched

| Rank | Request | Beads | Plan parts | Decision |
|---|---|---|---|---|
| 1 | B3D-WP-07a-01 | 18 | P5A.md | The lane's (a). fforest-gym modules: |
| 2 | B3D-WP-07b-01 | 14 | P01_lead.md, P4.md | Claim types go on the register lines in the 'GATE-SEAL-01 / Security:' form (edits below; B3D-WP-02b-11 form): |
| 3 | B3D-WP-07a-03 | 11 | P4.md, PH_appendixH_lead.md | The lane's (a), with these fixes: |
| 4 | B3D-WP-07a-11 | 5 | P4.md | The lane's (a) (edit below): |
| 5 | B3D-WP-07a-12 | 5 | P4.md | The lane's (a), extended to the whole sealed-detail record (edits below): |
| 6 | B3D-WP-07a-24 | 5 | P4.md | The lane's (a): |
| 7 | B3D-WP-07b-02 | 5 | P4.md | The lane's (a), resolved by milestone. FOIL-7 (cut-then-stop for carbon) is committed in BD-244's foil library now and runs from M3 with PX-10. At M1 and M2 … |
| 8 | B3D-WP-07a-10 | 4 | P4.md | The lane's (a), narrowed. BD-230 defines, in §27.4 (edit below): `Settlement { at: ForestTime, kind: AbsorbingKind, proceeds: Vec<DatedCash>, liabilities: … |
| 9 | B3D-WP-07a-14 | 4 | P4.md | The lane's (a): two codecs (edit below). |
| 10 | B3D-WP-07a-21 | 4 | P4.md | The lane's (a), with checkpointing removed from evaluation (edits below): |
| 11 | B3D-WP-07a-22 | 4 | P4.md | The lane's (a), pinned in P4 §27.4: PolicyArtifact gains `dag: Vec<Node>`; Node = Const(Scalar), Obs(ChannelId), State(u16), Cmp(CmpOp,u32,u32), And, Or, … |
| 12 | B3D-WP-07a-26 | 4 | P4.md | The lane's (a): BD-230 adds `scenario: ScenarioIndexRef` (sealed; its roster is one draw of weight 1 per cluster and binds the RatePathId and the other … |
| 13 | B3D-WP-07a-27 | 4 | P4.md | The lane's (a) with the accepted key path instead of keyed_hash: per-campaign 32-byte σ from the sealer OS CSPRNG (discovery publishes σ = … |
| 14 | B3D-WP-07a-40 | 4 | P4.md | The lane's (a): BD-230 adds `alternative: Money` to ContrastTest, hashed into the contract; g = alternative − threshold (mb-confirm: threshold + 14.747, … |
| 15 | B3D-WP-07a-45 | 4 | P4.md, PH_appendixH_lead.md | The lane's (a): statistic = paired mean difference against the slate comparator with the largest discovery mean; with base ≤ 0 only a strict sign change … |
| 16 | B3D-WP-07a-48 | 4 | P4.md, PH_appendixH_lead.md | The lane's (a) with two changes: new `registries/planted.toml` (FMT-PLANTED-1, B3 name) owned and frozen by BD-244, `[[planted]]` rows {id, revision, kind … |
| 17 | B3D-WP-07a-60 | 4 | P4.md | The lane's (a) plus (c) for n: TaskEquivKey gains `planted: Option<u32>`, allowed only when TaskContract.planted (else 614), so the 20 POSCTL rows (ordinals … |
| 18 | B3D-WP-07a-33 | 3 | P4.md | The lane's (a), since mb-1 has an Ownership tier (B3D-WP-07a-02): at M1 BL-6 is an exhaustive enumerator in fforest-gym::baselines on micro-basket … |
| 19 | B3D-WP-07a-36 | 3 | P4.md | The lane's (a), pinned in P4 §27.8: role slugs bracket, stress, ni-comparator, textbook, open-loop, adaptive, ownership, regret-diagnostic, … |
| 20 | B3D-WP-07a-52 | 3 | P4.md | The lane's (a): BD-040's bootstrap rows (already 308 and 330) add 304 (exit 7) and 329 (exit 7), completed per WP-00-07 like 308/330; BD-391 consumes them. … |
| 21 | B3D-WP-07b-04 | 3 | P4.md | The lane's (a), resolved by milestone (edit below). When FAM-01 fires at M1: |
| 22 | B3D-WP-07a-13 | 2 | P4.md | Row values for 601–628. BD-230 completes them; BD-006 seeds code, name, exit and owner (B3D-WP-00-07). |
| 23 | B3D-WP-07a-25 | 2 | P4.md | The lane's (b) with (a)'s spelling and context: 'ModelId scope' in BD-235 is a typo for MemberId scope (every member id resolves within the family's slate … |
| 24 | B3D-WP-07a-51 | 2 | P4.md | The lane's (a), subset listed: BD-246 adds to S0 fforest-core::authz, additively, OccurrenceId, MandateId, ConformanceCert, HumanAuthorityToken, … |
| 25 | B3D-WP-07a-53 | 1 | P4.md | The lane's (a) with the denominator chosen: authority load = human signatures per $1m of the world's opening asset value at the harness reference price, per … |

## Overrides of the lane's recommendation

- **B3D-WP-07a-02.** The lane recommended the §27.1 toy (KA-1a stand replicated, toy SD) for the statistical gates plus (a) for cost. This uses one 8-stand mb-1 world for both, since one task row must serve every M1 gate on one α ledger, and the bounded test sizes n from the witnessed span, not the toy SD.
- **B3D-WP-07a-03.** The lane's frozen_commit field is dropped (self-referential); the freezing commit comes from history. A new code, 630, replaces the lane's unnamed ancestry failure.
- **B3D-WP-07a-10.** Drops the lane's `Other(CodeId)` variant: no other absorbing kind is in the plan.
- **B3D-WP-07a-13.** Lane names kept except 611 RequestOffContract (not InvalidRequest, which reads like 110 UsageError), 617 OracleOutsideKnownAnswer, 622 SnapshotInEvaluation (covers checkpoint and restore), 627 QuoteInvalid (stale, expired, reused or mismatched) and 628 WitnessUnsupported. retryable is true only for 610: 626 and 627 need another act, not a retry. Every placeholder is runtime-held.
- **B3D-WP-07a-15.** Unit failures use the §8.6 codes rather than 606, and authority uses the existing 305. The lane's WorldSpec-fixture constraints are replaced by limits read from the Landbase, rule edition and market, so WorldSpec gains no fields.
- **B3D-WP-07a-18.** The lane allowed det::exp in discovery. This uses FMT-DISCOUNT-1 everywhere so the two lanes cannot disagree.
- **B3D-WP-07a-20.** Obligation-due checks are phase 4, after decisions and settlement, not before decisions as in the lane's list.
- **B3D-WP-07a-21.** In evaluation, checkpoint also refuses 622; the lane let the runtime checkpoint env state there. Runtime restart is a rerun (B3D-WP-02a-20).
- **B3D-WP-07a-22.** Adds Seq(Vec<u32>) to the lane's opcode list, so one entry can emit several actions in a fixed order; Emit takes a TierActionKind plus operand nodes rather than a literal Action.
- **B3D-WP-07a-23.** The BL-4 artifact replaces the BL-5 artifact in the coverage report: BL-5 is a native controller, not an FMT-POLICY-1 artifact (B3D-WP-07a-36).
- **B3D-WP-07a-27.** Mixes σ through the §12.4 seed root and replicate key rather than the lane's keyed_hash(S, tuple ‖ label), so the accepted B3D-WP-02a-19/-29 and 01a-16 derivations are reused unchanged.
- **B3D-WP-07a-29.** BL-3 replaces BL-5 among the frozen sellers: LeagueSpec.policies are PolicyDigests and BL-5 is a native controller (B3D-WP-07a-36); BL-5 plays the focal seat instead.
- **B3D-WP-07a-30.** The lane gave independent +5%/+5% biases 'to confirm'. These are constructed to be exactly observationally equal at the first cruise.
- **B3D-WP-07a-36.** 218 DigestMismatch (exit 8) replaces the lane's new 52x xtask code.
- **B3D-WP-07a-38.** Monte Carlo corners are uncertified at M1 instead of the lane's Hoeffding option (stricter).
- **B3D-WP-07a-39.** No new FMT id: the record is B3D-WP-07a-12's SealedDetail under FMT-RECEIPT-1/sealed-detail, not the lane's FMT-RECEIPT-1/detail.
- **B3D-WP-07a-40.** Because B3D-WP-07a-24 makes BD-241 upstream of BD-240, quotes cite BD-241's measured table from the first campaign; the lane's planning-value quotes are not issued.
- **B3D-WP-07a-42.** The plan has no xtask check-deps; the no-LLM rule is tested with a planted hook instead.
- **B3D-WP-07a-43.** Construction-time requirement replaces the lane's fail-closed 612 at screening: no service exists without the predicate.
- **B3D-WP-07a-46.** No public ReceiptCore field (the lane's option): ReceiptCore stays frozen, and statuses go in SealedDetail.detectors (B3D-WP-07a-12).
- **B3D-WP-07a-48.** Tolerance lives in the planted row, not a TaskContract field, and BD-244 rather than BD-732's manifest freezes the registry (F4: one registry per freezing bead).
- **B3D-WP-07a-50.** No exit 9 on qualify (the lane suggested one): no reachable code exits 9.
- **B3D-WP-07a-61.** J = one superiority test per frozen condition, not the number of levers.
- **B3D-WP-07b-01.** PX-01 is Discipline, not the lane's KnownAnswer: refusing planted exploits is a control check, not recovery of seeded truth (§35.1).
- **B3D-WP-07b-03.** 'Loses' counts a paired point mean ≤ 0, not the lane's upper bound < 0. The kill must not be harder to fire than its curve says (fail-closed).
- **B3D-WP-07b-06.** Infinite-horizon discounted rather than the lane's finite horizon, so the 64-policy slate provably contains the optimum.
- **B3D-WP-07b-07.** The lane's (a) (add a contingent WP-05 bead now) is deferred: a bead can only be added when KILL-GROW-LIFT fires and OPEN-GYM-11 closes.
- **B3D-WP-07b-10.** The lane recommended (b) (fixture in BD-292's plan). B3D-WP-08-82 since typed that plan without a fixture field, so the fixture goes in the KA manifest with the lane's (a) values.
- **B3D-WP-07b-14.** The lane listed this as a lead/owner decision. It has no money, legal, partner-data or value-contrast content, so it is decided here as the lead's technical fixture choice.
- **B3D-WP-07b-15.** The lane recommended (a), new M2 rows. The plan implies none, so the done_when is narrowed instead, as the brief directs.
- **B3D-WP-07b-17.** Span ±ln((1+10f)/f), not the lane's ln(1/f): a log-score difference of floored, renormalized probabilities ranges over ±ln(1/p′_min).

## Owner rows (not in the TSV; the lead puts them to the owner)

### B3D-WP-07b-13

- scope: `owner`
- recommended: (c), with (a) as the default proposal

GATE-VALUE-01 is the program's value claim (BET-6) and its contrast list is bound to OPEN-THESIS-1, which the owner closes 'before GATE-VALUE-01 freezes'. Which levers, comparators and conditions make up the eight contrasts is a value-contrast decision, so it is the owner's. The default to put in front of the owner is: 2 levers (logging/haul, rotation) × 4 conditions (CorrectlySpecified, NearRandomWalk, Misspecified growth, Misspecified market), each against the strongest applicable BL via IUT legs counted once per lever-condition; 'annualized' = PV ÷ 15.37245; supports from the §27.9 witness on FS-1. The claim type (RobustValue) and scope (FS-1) are already set by B3D-WP-07b-01, so BD-263 can be built up to the freeze.

### B3D-WP-07b-16

- scope: `owner`
- recommended: (a)

Item (4), who runs the live agent and from which budget, is OPEN-GYM-7, an owner money-policy item (live-lane LLM budget, default 0 in confirmation). The rest can follow the owner's ruling as the lane's (a): artifact value = the artifact's mean score minus BL-2's on the same clusters (avoids absolute-dollar scale artefacts); LB = bounded Hoeffding at α .05 under the task's witness (PairedT may not certify, §27.9); campaigns ordered by open time in the transcript. KILL-GYM-4's '≤ 2 campaigns/quarter' cap is enforced at live campaign open. No existing code fits, so when the owner rules, the lead allocates the next free 6xx code after 630 (exit 6, retry_after_s to the next quarter). Until then BD-265 stays Pending at zero live campaigns, which is the OPEN-GYM-7 fail-closed default.

## Left for the lead

- **B3D-WP-07a-34.** The gym lead may replace these placeholder values under OPEN-GYM-5 (M1) before the slate freezes; a later change is a new slate under IW-02.
- **B3D-WP-07a-35.** Pending gym-lead confirmation before the slate freezes.
- **B3D-WP-07a-41.** OPEN-GYM-1 owner and gym lead define the grant format (principal, task, family, allowed amount and unit, expiry, signer) when OPEN-GYM-1 closes.
- **B3D-WP-07a-49.** Lead to confirm: RiskPreference is declared in the gym (§27.9, K4) but used by DecisionCard in K2 market::value (plan_now:7938, 8434); it needs one S0 or K2 home. Also confirm BD-220 needs no other M1 WP-06 producer beyond BD-203's ancestry. depends- row: old = the dropped id (assemble_beads.py drops ids in old); new repeats it.
- **B3D-WP-07a-61.** The gym lead sets the single-bidder discount under OPEN-GYM-15 (M2).
- **B3D-WP-07a-64.** The OPEN-DATA-9 owner (§27/§28 lead) confirms the Linux and macOS confinement mechanism by month 6.
- **B3D-WP-07a-75.** This moves the scanner's build from BD-088 to BD-066; B3D-WP-02b-13's banned set, scope, code, roster and record form are unchanged. Lead to confirm.
- **B3D-WP-07b-07.** Lead: if KILL-GROW-LIFT fires and the growth lead closes OPEN-GYM-11, add a WP-05 surrogate-fit bead between BD-156 and BD-259.
- **Tool follow-up (07b-04).** `planning/tools/assemble_plan.py` ARMS line 70 reads `"KILL-GYM-FAM": ("GATE-GYM-FAM-01", "M1")`. With the provisional-M1 rule, the §37 'Checked at' cell could read `M1 M2`. This is a tool change, not a plan-part edit, so it is not in EDITS.
- **Lane-listed lead/owner rows decided here.**
  - 07b-14 (PX-14 null laws) and 07b-01/-02/-04 (claims, the FOIL-7 milestone, the KILL-GYM-FAM milestone) were listed by the lane as lead or owner calls.
  - None of them touches money policy, legal commitments, partner data or value contrasts. Each is decided as a lead technical call that can be reversed alone.
- **Placeholder values (ASSUMED, gym lead may replace before freeze):**
  - mb-1 and mb-confirm (07a-02);
  - the probe construction (07a-30);
  - the BL-2 card (07a-34) and baseline tuning (07a-35);
  - mb-req-1 (07a-37);
  - the BL-NIPF discount (07a-61).

## New ids and fields

- **Refusal code.** FFOREST-REF-630 KnownAnswerNotIndependent (exit 8, §27.18).
  - 07a-03 adds the §27.18 row and the P4 register line, and App. I renders it from PART-REGISTERS. BD-006 seeds it and BD-243 completes it.
  - The fork allocated no code. 631 onwards stays free, and 07b-16's cap code waits for the owner.
- **Formats** (P4 PART-REGISTERS lines): FMT-DETECTOR-1, FMT-GYMTRACE-1, FMT-KA-1, FMT-PLANTED-1.
- **Registries.** Each has an App. H.1 row in this batch, as GATE-REG-01 requires:
  - `registries/known_answers.toml` (BD-732);
  - `registries/detectors.toml` (BD-242);
  - `registries/planted.toml` (BD-244).
  - Contract sidecars sit in `registries/tasks/<hex>.bin` under the existing tasks.toml row.
- **New §27.4 types:**
  - Settlement and AbsorbingKind (07a-10);
  - WitnessDomain, WitnessProof and the SealedDetail family (07a-12);
  - Node, Scalar and CmpOp (07a-22).
- **New §27.4 fields:**
  - `PolicyArtifact.dag` and `BoundedState.slots` (07a-22);
  - `WorldSpec.scenario` (sealed) and `seed_commit` (public) (07a-26);
  - `ContrastTest.alternative` (07a-40);
  - `TaskContract.detectors` (07a-45);
  - `TaskEquivKey.planted` (07a-60);
  - the tasks.toml `status`, `slate` and `supersedes` columns (07a-11, 07a-36).
- FMT-RECEIPT-1 v1 (BD-865) is unchanged, and SealedDetail sits behind its existing `sealed_detail` digest.

## Application order and coupling

- EDITS rows are in request order (07a-01 … 07b-18). Each `old` occurs exactly once at its turn, which was checked by simulating every row in order against the live parts.
  - Several rows share a paragraph or block, and their edits are disjoint:
    - the §27.4 persisted paragraph: 07a-11, then 07a-12;
    - the §27.4 struct block: 07a-10, -11, -12, -22, -26, -40, -45 and -60;
    - the P4 register block: 07a-03, 07a-13, 07a-21, 07a-45 and 07a-48, then 07b-01.
  - Over-long lines were rewrapped so that no new prose line exceeds the part's width.
- Verification:
  - `apply_b3_batch.py --batch WP-07` dry run prints `edits=49 parts=4 patches=73 register+=68 mode=dry`.
  - A scratch mirror of planning/ with these EDITS and PATCHES applied assembles with `problems=0`.
  - In that mirror, App. I renders 601–630 with their names, and §36 renders the gym claim types.
- PATCHES: same-field patches on one bead were checked for overlap and for in-order application.
  - These beads carry more than one: BD-235, 238, 239, 240, 241, 242, 244, 245, 246, 251 and 732.
- Dependency changes. All were checked acyclic on the patched graph, and none adds a cross-WP edge to a non-interface bead:
  - BD-241 depends+ BD-235 (07a-02)
  - BD-240 depends+ BD-241 (07a-24)
  - BD-256 depends+ BD-242 (07a-43)
  - BD-220 depends- BD-210 (07a-49)
  - BD-220 depends+ BD-203 (07a-49)
  - BD-220 depends+ BD-189 (07a-49)
  - BD-229 depends+ BD-220 (07a-49)
  - BD-221 depends+ BD-210 (07a-49)
  - BD-222 depends+ BD-210 (07a-49)
  - BD-881 depends+ BD-732 (07b-10)
  - BD-882 depends+ BD-732 (07b-11)
  - 07a-49's BD-220 changes restructure WP-06 edges. BD-220 now depends only on WP-06 beads and on BD-189, the WP-05 exit.
  - The `depends-` row puts the dropped id in `old`, which is what assemble_beads.py reads.
- Coupled rows. Accept or reject each group together:
  - 07a-12 with 07a-24, -39 and -46: one SealedDetail record.
  - 07a-15 with 07a-16, -21, -22 and -30: TierAction and TierActionKind, Channel and Leak, TraceEntry, and Measure/Abstain.
  - 07a-11 with 07a-36: the tasks.toml `slate` column.
  - 07a-14 with 07a-26: the WorldSpec sealed/public split.
  - 07a-24 with 07a-40: BD-240 depends+ BD-241, so quotes cite BD-241's measured table.
  - 07a-02 with 07a-29, -30, -37 and -60: mb-1 and mb-confirm.
  - 07a-03 with 07a-37, -47, 07b-06, -10, -11 and -14: BD-732's FMT-KA-1 rows.
  - 07b-02 with 07b-12: FOIL-7 stays excluded at M2.
  - 07b-04 with 07b-03: FAM-01 is the M1 leg of the provisional kill.

## Relation to other drafts

- Every batch in the register up to LEAD-13c is accepted and applied. That covers WP-00…05, WP-00-03-FIX, WP-04, WP-08 and LEAD-01…13c.
  - Every `old` and every patch here was re-verified against the live parts and beads.tsv after them.
  - Cites were remapped to the current assembly.
- No pending draft edits any `old` used here.
- Cross-WP patches (done_when, title or edges):
  - BD-040 (WP-01), BD-066 (WP-02) and BD-088 (WP-02);
  - BD-220, BD-221, BD-222 and BD-229 (WP-06);
  - BD-344 (WP-10);
  - BD-390 and BD-391 (WP-12).
  - Each one's `old` occurs once in the live text.

