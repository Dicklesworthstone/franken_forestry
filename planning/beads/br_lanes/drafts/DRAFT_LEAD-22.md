# B3 DRAFT LEAD-22 (lead-ruling drafts)

Batch files, all in `planning/beads/br_lanes/drafts/`:

| File | Rows | Content |
|---|---|---|
| `DRAFT_LEAD-22.tsv` | 7 | B3D-WP-11a-15 and B3D-LEAD-22b to -22g |
| `EDITS_LEAD-22.tsv` | 10 | 7 in P3A.md, 3 in P2.md |
| `PATCHES_LEAD-22.tsv` | 14 | 11 done_when, 3 depends+ |
| `ROUTE_LEAD-22.tsv` | 45 | description changes per bead |

`plan_now:N` cites the parts as they stood when this batch was checked:
`$BUILD_SSD/tmp/brconv/decider/LEAD-22/plan_now2.md`. The first assembly, `plan_now.md`, predates batches
that landed during this run, so its line numbers are about 50 lower past §10.

Item 6 (the B3D-WP-13-44 residual) is drafted as B3D-LEAD-22f. B3D-WP-13-44 is already in the register, so
`apply_b3_batch.py` would skip a row under that id. Item 1 keeps its own id, B3D-WP-11a-15, which is not yet
registered.

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| plan+beads | 4 | B3D-WP-11a-15, B3D-LEAD-22b, B3D-LEAD-22e, B3D-LEAD-22f |
| bead-only | 3 | B3D-LEAD-22c, B3D-LEAD-22d, B3D-LEAD-22g |
| answered | 0 | |

No new refusal code (no NEWCODE item), FMT id, registry or cross-WP edge. There are two new digest contexts under
existing ids, both following the B3D-WP-02a-02 `<FMT>/<part>` rule: `FMT-PLANCERT-1/plan` and
`FMT-CALPLAN-1/members`. The new edges are all within a WP and acyclic:
- BD-361 → BD-364 and BD-366 → BD-364 (both WP-11);
- BD-261 → BD-882 (both WP-07).

## plan+beads items, ranked by beads unblocked

| Rank | Request | Parts | Beads | The edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-11a-15 | P3A | 10: BD-350, 351, 353, 354, 358, 364, 845, 361, 366, 472 | §16.4 `PlanRef` + `RowCheckReceipt.plan_ref`; §16.7 `--plan <plan-ref>`; H.2 row |
| 2 | B3D-LEAD-22f | P2 | 7: BD-277, 283, 276, 286, 266, 289, 433 | `StudyRecord.purpose: StudyPurpose`; ValidationOnly uses refuse 181; H.2 row |
| 3 | B3D-LEAD-22b | P3A | 5: BD-173, 682, 364, 366, 472 | GATE-GROW-HOLDOUT-01 commits one Claim per model; §16.4 says certify cites it |
| 4 | B3D-LEAD-22e | P2 | 4: BD-882, 292, 261, 260 | §10.9: BD-882 supplies `family` and `members` and makes the freeze |

## The decisions in one line each

- **B3D-WP-11a-15 (lane's (a)).**
  - The S1 caller is BD-364's schedule verb driver (WP-11, M2), which already appends to CELL-PLAN
    (B3D-WP-11a-01).
  - `propose` compiles the selection into a FMT-POLICY-1 PolicyArtifact, which must pass BD-234's check (612, 624),
    stores it in CAS and appends the PlanRef.
  - `check` and `certify` take `--plan <plan-ref>`. An absent PlanRef or artifact refuses 110, and a recompile
    mismatch refuses 218.
  - The K3 checker reads only the selection (218 on a missing, repeated or unoffered column), and its receipt binds
    both `plan` and `plan_ref`.
  - B3D-WP-06b-16 (4) stays open and is untouched.
- **B3D-LEAD-22b.**
  - Nothing produces the forecast_error claim today. BD-173 now commits one Claim per evaluated model with its
    pooled holdout coverage, in Real{public}, citing the gate record. BD-682 does the same at M3.
  - Certify cites the claim and never joins its value.
  - No edge is needed: BD-366 reaches BD-173, and BD-472 reaches BD-682.
- **B3D-LEAD-22c.**
  - woodflow → ops.
  - mill, market and value → finance. This covers the inherited rows: 11a-45's four mill leaves and 11b-09 (3)'s
    kiln run.
  - BD-300 now rejects an unknown profile (218).
- **B3D-LEAD-22d.**
  - 402 is on no M2 row. BD-580's done_when drops it, and the 11a-55 BD-580 route is superseded.
  - BD-367 keeps the M2 library guard. The M3 `risk contrast` row (BD-804, with BD-474's kernel) is where 402 first
    fires.
- **B3D-LEAD-22e.**
  - BD-882 registers the `gate-cal-sabinepine-01` family row and computes `members` as
    `FMT-CALPLAN-1/members` over the (Axis, MemberId) roster.
  - BD-882 calls BD-292's `design_v1` and `freeze`, and writes 10-37's decision entry.
  - BD-261 depends+ BD-882.
- **B3D-LEAD-22f (lead's lean (a), confirmed).**
  - StudyRecord gains `purpose`. On a ValidationOnly study, BD-283 (certificate), BD-276 (Recalibrated → Correction),
    BD-286 (gym weights and pruning) and BD-266 (BET-GYM-3 pruning) refuse 181.
  - BD-433's launch check also compares `purpose`.
- **B3D-LEAD-22g.**
  - BD-088's done_when goes from 846 characters to 794, keeping every gate, code, check, platform and bead.
  - The prior full text is kept in a ROUTE row.
  - The brief said 847 characters; beads.tsv has 846.

## Why the options that lost, lost

- **B3D-LEAD-22f, option (b) (WP-08 reads the CampaignIndex role).**
  - It is a cycle, not only a milestone inversion. BD-439 → BD-431 → BD-299 → BD-276 and BD-286 (checked on
    beads.tsv).
  - BD-266, the BET-GYM-3 bead that §27.20 already makes refuse 181 for ldaf.quarterly (plan_now:9619), does not
    reach BD-439 either.
  - Option (a) gives every one of these beads a record it already reaches through BD-277 (M0).
- **B3D-LEAD-22e, BD-292 as producer.**
  - Every WP-07 bead that could write the family descends from BD-292:
    - BD-235 → BD-229 → BD-201 → BD-299 → BD-292;
    - BD-882 → BD-299 → BD-292.
  - BD-337 descends from BD-292 too, as the WP-10 drafter found.
  - So the producer must be a descendant that runs before BD-260 and BD-261. BD-260 already depends on BD-882.
- **B3D-LEAD-22b, a new forecast-error bead.**
  - GATE-GROW-HOLDOUT-01 already measures the M1 family posterior's holdout coverage (plan_now:4111-4132).
  - Committing its result as Claims is the smallest addition.
- **B3D-WP-11a-15, options (b) and (c) (not taken; the lead's direction was (a)).**
  - (b) would make §27 accept a non-artifact digest as a PolicyArtifact id.
  - (c) moves a K4 type to S0.

## Accepted entries amended or read (none contradicted silently)

- **B3D-WP-10-37.** Its §36.1 decision entry moves from BD-292 to BD-882, because the plan digest exists only once
  BD-882 adds `family` and `members`. Its inputs and its BD-292 → BD-149 edge are unchanged.
- **B3D-WP-08-82.** `members` is defined as the lane's "shared roster digest": `FMT-CALPLAN-1/members` over the
  family's (Axis, MemberId) rows in (axis, id) order.
- **B3D-WP-13-44.** The decision stands: power None, empty tolerances, CampaignIndex role, BD-428's 181 and
  BD-432's routing. Its reason ("avoids an FMT-STUDY-1 field") no longer holds. The fforest-market edge is still
  avoided, because StudyPurpose is a K4 forecast enum.
- **B3D-WP-11a-55.** "BD-580: rows raise them" is read as 403 only, consistent with B3D-WP-11b-15 and -11b-18.
- **B3D-WP-06a-05, B3D-WP-11a-45 and B3D-WP-11b-09 (3).** Their profile values change from cluster names to role
  profiles. Every other field stands.
- **B3D-WP-11a-08.** forecast_error stays required (110). This batch names the claim that fills it.
- **B3D-WP-06b-16 (4).** Unchanged and still open. A PlanRef's selection is the natural future source for
  `plan draft --from-policy` lines, but that is not decided here.

## Left for the lead (not guessed)

1. **FS-1 compiled-plan size against OPEN-GYM-13 (B3D-WP-11a-15).**
   - The compiled plan artifact must pass `gym policy check`. The OPEN-GYM-13 defaults are 4,096 nodes, depth 64,
     16,384 steps per epoch and 64 KiB (plan_now:9641).
   - A plan over about 2,500 FS-1 stands needs at least one Emit per scheduled action, so it likely exceeds 4,096
     nodes. Check would then refuse 624, and BD-366 (M2) could not certify.
   - OPEN-GYM-13 belongs to the gym lead (M1). Recommendation: register a compiled-plan limit row sized from FS-1
     before BD-366 starts. BD-366's route records the blocker rather than shrinking the problem.
2. **The compile rule's merge semantics (B3D-WP-11a-15).**
   - Fixed by this batch: the required properties. The compile is pure, emits only the selected columns' actions,
     passes the policy check, and BD-364 documents it in CONTRACT.md with a golden.
   - Left open: how per-column domains, hooks and state slots merge into one artifact. A `Refuse` inside one unit's
     subgraph must not end every other unit's entry.
   - That is BD-364's CONTRACT work, to be reviewed by BD-234's owner. The lead may prefer to rule on it.
3. **The G-WORLD reading for forecast_error (B3D-LEAD-22b).**
   - The draft treats certify's ClaimRef as a citation, not a join, as truth-family member rows cite Real
     AdmissionRecord claims (plan_now:8880). So a Sim FS-1 certificate may cite BD-173's Real{public} claim.
   - If the lead reads G-WORLD's "verb scope" as covering citations, a Sim certificate would refuse 114 and FS-1
     could not certify. The fallback would amend B3D-WP-11a-08: forecast_error becomes optional in Sim, with an
     Omission.
4. **B3D-WP-00-20's `substrate` profile (BD-018).**
   - This profile is not a §29.9 profile either. It did not come from 06a-05, so it is not routed here.
   - Options: core (the six reads are introspection, like `capabilities`) or steward.
   - Recommendation: core for the reads; the lead decides whether `drift record` gets mcp.excluded.
   - Once BD-300's new profile check (22c) lands, BD-018's rows fail until this is settled.
5. **The ≤ 40-per-profile caps.** Rough leaf counts from plan prose:
   - finance: risk 10, value 6, mill 7, market 4, brief company 1 and the 2 meta-tools, which is 30. Adding acct
     (13) and carbon (8) would make 51.
   - ops has a similar load: landbase, schedule, obligations, woodflow, plan, effect, field and forest.
   - BD-312's check will fail at the first overflow. Assigning acct, carbon and the core verbs is a later
     profile-level call.

## Owner action (no DRAFT row decides these)

- **§10 owner, study commit (B3D-LEAD-22f).** Commit the ldaf.quarterly study with purpose ValidationOnly, together
  with B3D-WP-13-44's power None and empty tolerances. Every other study is committed with purpose Calibration.
  Recommendation: as stated. BD-433's launch freeze waits on it.

## Plan line evidence (plan_now = plan_now2.md)

| Claim | plan_now |
|---|---|
| ADR-SCHED-05: certificate over a PolicyArtifact digest in §26.3's chain | 4715-4720, 8182-8185 |
| ScheduleProblem.columns, UnitColumn.policy | 4738, 4768 |
| PlanCertificate.forecast_error: ClaimRef | 4786 |
| RowCheckReceipt, Persisted, Caller inputs | 4808-4809, 4814, 4817-4818 |
| §16.7 check --plan <policy-digest>, certify --plan <digest> | 4921-4924 |
| PolicyArtifact (FMT-POLICY-1), Interpreter IR, ADR-GYM-03 limits, OPEN-GYM-13 | 8668-8671, 8793, 8549-8552, 9641 |
| K3 never K4; S1 may depend on K0–K4 | 11340, 11342 |
| GATE-GROW-HOLDOUT-01 evaluated models and pass rule | 4111-4132 |
| G-WORLD join table and refusal | 833-840, 861 |
| OPEN-CLAIM-2 fail-closed default | 892 |
| FMT-TRUTHFAM-1 rows, member claim, exactly one CorrectlySpecified, 620 | 8877-8893 |
| §29.9 role profiles; §3.1 operating agent and analyst | 10649-10650, 279-282 |
| 402 fix_cmd names `risk contrast` | 6807 |
| CalRunPlan family/members; §10.9 freeze sentence; challenges applied by BD-882 | 1887-1889, 1875, 1901-1905 |
| StudyRecord (no purpose); 181 only in the market consumer | 1563-1570, 6129-6131 |
| ADR-DATA-02; §27.20 ldaf.quarterly pruning refuses 181 | 11943, 9619 |
| MisspecKind MortalityHazard, HaulCost | 8640-8644 |

Reachability, checked on beads.tsv with a scratch walker:
- **New edges are acyclic.**
  - BD-364 reaches neither BD-361 nor BD-366.
  - Neither BD-261 nor BD-882 reaches the other.
- **No new edge is needed for the other paths.**
  - BD-364 → BD-359 → BD-358 → BD-269 reaches BD-230 and BD-234.
  - BD-366 → BD-349 → BD-333 → BD-189 → BD-173.
  - BD-472 → BD-689 → BD-682.
  - BD-882 → BD-235 reaches BD-149, BD-189, BD-229 and BD-131.
  - BD-266 → BD-269 → BD-250 → BD-299 → BD-277.
- **br read only.** `br show` confirms BD-261's live dependencies are BD-299, BD-237 and BD-235, and BD-882's only
  dependent is BD-260.

## Checks

- **Dry run:** `python3 -I planning/tools/apply_b3_batch.py --batch LEAD-22 --drafts …/DRAFT_LEAD-22.tsv --edits
  …/EDITS_LEAD-22.tsv --patches …/PATCHES_LEAD-22.tsv` printed
  `apply_b3_batch: batch=LEAD-22 edits=10 parts=2 patches=14 register+=7 mode=dry`.
- **Scratch tree:** `$BUILD_SSD/tmp/brconv/decider/LEAD-22/tree2`, a copy of tools, parts, repro and the
  beads sources with the edits applied and the patches as the next zB3D file.
  - `assemble_beads.py`: 624 beads, every patch `old` found.
  - Patched done_when lengths: BD-088 794, BD-350 789, BD-283 755, BD-292 735, BD-277 724, BD-364 605, BD-358 543,
    BD-682 522, BD-580 457, BD-261 367.
  - The probed beads (BD-160, 163, 166, 167, 168, 173, 242, 471, 472, 473) are unpatched and still ≤ 800. The
    count of beads over 800 falls from 77 to 76.
- **Line lengths:** every new plan line is ≤ 118. The longest are the PlanRef fence line and the H.2 rows.
- **verify_all on the scratch tree:**
  - assemble problems=0, gen_registers problems=0, every r4–r9 repro check drift=0 and appendix_d drift=0;
  - check_types undefined=0 (3,467 defined); gen_beads 624 beads, 0 cycles, 0 warnings;
  - check_ancestry, check_edges and check_ownership candidates=0.
  - Two items were not clean in the tree, and neither comes from this batch:
    - r5_A needs the asupersync sibling checkout, which is absent from the scratch tree.
    - check_xrefs reported 33 ids only because the review registers were not copied. The repo's check_xrefs on the
      edited plan reports xref problems=0.
- **Crate names:** no edit names a §31.5 crate. Every backticked CamelCase name in the edits (`PlanRef`,
  `UnitColumnRef`, `PolicyDigest`, `PolicyArtifact`, `RowCheckReceipt`, `VoiProblem`, `QuoteHorizon`) is defined in
  a fence.
