# DRAFT WP-06: B3 decisions for WP-06

This draft decides `B3_DECISIONS_WP-06a.tsv` (47 rows: B3D-WP-06a-01 to -48, with -19 withdrawn) and `B3_DECISIONS_WP-06b.tsv` (19 rows), covering BD-190 to BD-229, BD-583, BD-701, BD-703, BD-886, BD-887 and BD-907. It follows MO_B3_DECIDER.md. Plan citations are `plan_now:N`: the plan re-assembled from the live parts after the WP-07-FIX batch (patch file x018), saved at `$BUILD_SSD/tmp/brconv/decider/WP-06/plan_now.md`. No plan part, bead or register was edited.

Files in this directory:
- `DRAFT_WP-06.tsv`: the 66 decisions.
- `EDITS_WP-06.tsv` (req_id, part, old, new): every plan edit, primary and companion.
- `PATCHES_WP-06.tsv` (id, field, old, new, reason): the exact bead text patches and `depends±` edges.
- `ROUTE_WP-06.tsv` (bead, req_id, change): every bead change, one row per bead per decision.

In the decision column, companion edits use «old» → «new».

## Counts by scope

| Lane | answered | bead-only | plan+beads | total |
|---|---|---|---|---|
| WP-06a | 0 | 33 | 14 | 47 |
| WP-06b | 0 | 17 | 2 | 19 |
| **all** | 0 | 50 | 16 | 66 |

The apply files hold 27 plan edits (15 primary and 12 companion) in P2.md, P3A.md, P3B.md, P4.md, P5A.md, P6_lead.md; 9 bead patches (0 title, 9 done_when and 0 depends); and 143 route rows.

- New refusal codes: FFOREST-REF-248. 248 InvalidEFactor (exit 3) is in P2's 201–249 sub-block, and ADR-GUARD-02's live range becomes 210–248. It has a §10.8 guard-table row (G-FCST-6), a guard register line, a code register line and a citation in ADR-FCST-06. BD-286, its owner, cites it in done_when and completes its refusals.toml fields; BD-206's fixture expects it (B3D-WP-06a-39).
- New FMT ids: none. New derive-key contexts are sub-contexts of existing formats, in the B3D-WP-02a-02 `<FMT>/<part>` form: FMT-OFFER-1/<TypeName>, FMT-LOT-1/<TypeName>, FMT-MKTOBS-1/<TypeName>, FMT-LOT-1/PlanCut, FMT-OFFER-1/PriceMatrix, FMT-OFFER-1/quota-resource, FMT-CAPPROG-1/plan-cash, FMT-CAPPROG-1/tornado and FMT-CAPPROG-1/timing.
- New registries: none. New types, all in fenced rust blocks: ChannelKind and ChannelCard (§19.9); PlanCut, NetbackInputs, CutStation, StemInput, MatrixCell, PriceMatrix, BuckQuota, PatternArc, BuckPattern, BuckResult and ContractorCondition (§17.9 woodflow block); and the MisspecKind::Contractor variant (§27.4). QtyBand and FixedOutletPrice move from §17.9's contracts block to its market block, and IntendedUseSpec gains retention, penetration, acceptance and supersedes (B3D-WP-06b-12). check_types reports 0 undefined types after the edits.
- New plan rule: §36.1 gains the paragraph 'Unarmed kills and decision entries' (B3D-WP-06b-01), the container that B3D-WP-08-67 and B3D-WP-08-86 wait on.
- New edges: none. No `depends+` is added. The patched graph, with the lanes' br edges, has no cycle.
- Text-neutral patches keep every touched done_when within 800 characters. Longer additions are route text ("Added by B3").

## Lead rulings and accepted entries applied

- **B3D-LEAD-09 (4).** BD-007 seeds a gate row only when its register line states the claim type. Row 06a-06 adds `KnownAnswer:` to the GATE-WOOD-01, GATE-VAL-01 and GATE-MKT-03 lines. Run beads freeze their scope strings and manifests before the first run (06b-05, 06b-06, 06b-07 and 06b-08). argv stays in the records.
- **B3D-WP-02a-02.** Every new derive-key context is `<FMT>/<part>` under an existing format, so no FMT id is new.
- **B3D-WP-01a-18.** Id types keep type-name contexts (06a-48: RoadCandidateId = derive_key("RoadCandidateId")).
- **B3D-WP-05b-18, B3D-WP-04-54 and B3D-WP-01b-05.** The FMT-VERBS-1 row pattern fills 06a-05's verb rows.
- **B3D-WP-04-28 and B3D-WP-07a-13.** Roles go in the runtime Refusal's `requires_input`, with prose in fix_hint. RefusalRow is unchanged (06a-29).
- **B3D-WP-01a-13.** The owner bead completes the new code's refusals.toml fields (06a-39: BD-286 for 248).
- **B3D-WP-08-21 and B3D-WP-08-28.** L-02 lifts no inverse normal, so 06a-11 starts from Acklam and takes two Newton steps on det::erfc. Uniforms are V = (k+0.5)/2^32.
- **B3D-WP-04-17, B3D-WP-05b-04, B3D-WP-02a-16 and B3D-WP-04-86.** 06b-01 generalises them into one §36.1 rule. Decision entries are P-8 JSON under docs/delivery/decisions/ (04-17). OPEN-item choices and bet outcomes are docs/adr/<ID>.md (05b-04). Unarmed kills get a KillAssessment with an evidence-object `support` (02a-16) and null optional fields (04-86).
- **B3D-WP-00-14 and B3D-WP-00-15.** Unarmed kills get no gates.toml row, because the two-way gates.toml/§36 check would report it. Entry beads close `output=` and gate beads close `gate=`.
- **B3D-WP-00-16 and B3D-WP-03-20.** Registry spellings use subtables (06b-11 and 06b-12). 218 covers invalid S0 records (06b-11 and 06b-16).
- **B3D-WP-03-46, B3D-WP-05a-35 and B3D-WP-05a-36.** The BD-907 release stays the accession (06b-15). BD-886 uses the REFERENCE-HOST HostId and BD-157's stem set (06b-14).
- **B3D-WP-07a-84 and B3D-WP-07a-83 (WP-07-FIX, applied while this draft was written).** RiskPreference is S0 fforest-core::data_contract (BD-700), and BD-221 registers the decision verbs. 06b-19 is consistent with both.
- **Ownership checker.** No new fence comment starts with a layer tag or a `fforest-*` path, other than the rewritten `// fforest-market::contracts:` comment that already headed that block. check_ownership stays at 0 candidates.
- **Owner scope.** Partner data, real contract terms, launch registry rows, owner-set bands and lead-supplied instance content appear only under Owner action. The TSV decides the technical content around them, and uses labelled ASSUMED or Sim defaults where the plan calls a value a placeholder.

## Plan+beads items ranked by beads unblocked

"Beads" counts the distinct bead ids in beads_changed.

| Rank | req_id | Part (primary) | Companions | Beads | Bead ids |
|---|---|---|---|---|---|
| 1 | B3D-WP-06b-01 | P6_lead.md | 0 | 13 | BD-214, BD-216, BD-225, BD-226, BD-227, BD-270, BD-290, BD-295, BD-330, BD-348, BD-349, BD-499, BD-886 |
| 2 | B3D-WP-06a-06 | P3B.md | 2 (P3B.md) | 4 | BD-007, BD-204, BD-205, BD-206 |
| 3 | B3D-WP-06a-09 | P3B.md | 5 (P3B.md, P5A.md) | 4 | BD-190, BD-191, BD-197, BD-210 |
| 4 | B3D-WP-06a-23 | P3B.md | 0 | 4 | BD-192, BD-204, BD-207, BD-886 |
| 5 | B3D-WP-06a-02 | P3B.md | 0 | 3 | BD-191, BD-194, BD-210 |
| 6 | B3D-WP-06a-39 | P2.md | 4 (P2.md) | 3 | BD-006, BD-206, BD-286 |
| 7 | B3D-WP-06a-03 | P3A.md | 0 | 2 | BD-180, BD-190 |
| 8 | B3D-WP-06a-10 | P3B.md | 0 | 2 | BD-193, BD-197 |
| 9 | B3D-WP-06a-24 | P3B.md | 0 | 2 | BD-193, BD-197 |
| 10 | B3D-WP-06a-27 | P3B.md | 1 (P4.md) | 2 | BD-195, BD-235 |
| 11 | B3D-WP-06a-43 | (edit of a sibling row) | 0 | 2 | BD-208, BD-210 |
| 12 | B3D-WP-06a-44 | P5A.md | 0 | 2 | BD-210, BD-217 |
| 13 | B3D-WP-06a-45 | P3B.md | 0 | 2 | BD-211, BD-350 |
| 14 | B3D-WP-06b-12 | P3B.md | 0 | 2 | BD-196, BD-703 |
| 15 | B3D-WP-06a-08 | P3B.md | 0 | 1 | BD-196 |
| 16 | B3D-WP-06a-13 | P3B.md | 0 | 1 | BD-199 |

## Overrides of the lane recommendation

- **B3D-WP-06a-05**: Lane (a) proposed idempotency 'pure', `.in.v1` schema ids, 30 s timeouts and kind plan for reconcile. The accepted row pattern uses "", `.input`/`.output` and 10 s/120 s. reconcile only reports a gap, so it is kind read.
- **B3D-WP-06a-06**: Lane (a) gave GATE-MKT-03 RobustValue. RobustValue is a policy-versus-slate claim under α (plan_now:12395), and GATE-MKT-03 has no policy or slate.
- **B3D-WP-06a-08**: Lane (a) left channels to WP-07 with no market type. That drops §19.1's ownership, so this adds the minimal type.
- **B3D-WP-06a-11**: Lane (a) assumed an L-02 inverse normal CDF, which does not exist.
- **B3D-WP-06a-12**: Lane (a) had BD-198 read BD-732's frozen bytes, which needs a cross-WP edge to a non-interface bead.
- **B3D-WP-06a-24**: The lane classed legs by kind. HaulLeg carries `per` (plan_now:5160), so a leg's basis decides where it enters.
- **B3D-WP-06a-29**: Lane (a) added a RefusalRow field, which the precedents rejected.
- **B3D-WP-06a-33**: Lane (a) allocated FMT-TIMING-1. A part context of the existing value format is smaller.
- **B3D-WP-06a-38**: Lane (a) made the gate Pending when the live run is thin, which would hold M1 open on data availability.
- **B3D-WP-06a-44**: Lane (a) kept the stale path behind an FMT-LAYER-1 alias. Naming the live crate is smaller and cannot drift.
- **B3D-WP-06a-45**: Lane (a)'s post-BD-389 addendum would be an expanded scope, which §36.1 refuses with 240.
- **B3D-WP-06b-03**: Lane (a) defined appreciation as price_land_reval only; here it includes biological_growth (mark change, as in timberland index appreciation). Lane (a) listed exposure/tenure/mix/terms as recorded-only but kept Access/Easements as adjustments; §20.3 adjusts only four attributes.
- **B3D-WP-06b-04**: Lane (a) read $119.66 as a typo for the closed form. It is the 1,024-point prior's exact value (p3a_r3_integration.py:117), so the engine is tested against its own estimand and the closed form is reported beside it.
- **B3D-WP-06b-07**: Lane (a) also froze a PracticallyEquivalent band. The $1/t threshold is the material band, so an extra owner-set band is not needed.
- **B3D-WP-06b-11**: Lane (a) spelled formula as an inline table, which refuses 527; subtables per B3D-WP-00-16 replace it.
- **B3D-WP-06b-15**: prior_rho is absent rather than lane (a)'s 0, since BD-907 has no §10.4 lane. The restatement link is at the fact level, so release stays the accession (B3D-WP-03-46).
- **B3D-WP-06b-17**: operator_params is empty instead of lane (a)'s [("test_load_t", …)], because the plan gives no load size and Design::Scale takes none.

## Undecided or open items (for the lead or the owner; not guessed)

- **B3D-WP-06b-05**: GATE-DEC-03: the DecisionCard's fifth anchored field and PolicyArtifact's five fields. The decision lead names them in BD-224's frozen manifest before the M2 run; until then the run cannot start.
- **B3D-WP-06b-13**: BD-701's six coupled fixtures (loads, trucks, slots, times) and their expected outcomes: the woodflow lead writes them in the test file before code.
- **B3D-WP-06b-16**: `plan draft --from-policy`: how a PolicyArtifact compiles into OperatingPlan lines, tolerances and triggers. This is the decision lead's call, due before BD-222's M2 close.
- **B3D-WP-06b-03** (lead, technical content; not an owner item): BD-213 return known answers. Value lead: numbers for the flat-price, capital-call, partial-sale and multi-root KAs of wealth_attribution_and_irr_split. Recommendation: multi-root CF [-100, 230, -132] (IRR roots 10% and 20% → MultiRootUnattributable, irr None); flat-price = constant prices so price_land_reval = 0; capital call = external_capital excluded from both yields; partial sale = proceeds as operating cash with the sold acres leaving V0's comparison. Until then: BD-213 does not start.
- **B3D-WP-06b-06** (lead, technical content; not an owner item): GATE-DEC-01 instance manifest. Decision lead: the 36 configurations, the 4 disruption patterns and BET-DEC-1's pre-registered stress conditions. Recommendation: 9 stand mixes × 4 outlet-shock settings; disruptions = mill closure, road closure, crew shortage and compound mill+road; stress conditions = the 3 shocked settings. Until then: month 9; without the frozen manifest the M2 run cannot start and GATE-DEC-01 stays Pending.

## Flags for the lead

- **B3D-WP-06b-01**: B3D-WP-04-17 has the close reason cite 'the entry's path and its SHA-256', while B3D-WP-00-15 makes output= a BLAKE3 prefix of a file under docs/delivery/artifacts/. This row makes output= the checked token and leaves the SHA-256 as text. The lead should confirm, or amend 04-17's sentence for the WP-04 beads (BD-131, BD-139, BD-146, BD-149).
- **B3D-WP-06b-03**: 105 BasisMismatch is the generic P2 basis refusal (its G-UNIT-1 use is mass/moisture). Lane mixing reuses it because the 160–199 block is full; the lead may prefer a dedicated code.
- **B3D-WP-06b-08**: The §28 owner should confirm the crash-point mapping to the Reservation CAS before BD-218's run.
- **B3D-WP-06b-12**: The IntendedUseSpec type change (§17.9) alters FMT-PRODUCT-1 and FMT-MKTOBS-1 consumers before their M1 goldens freeze; the §17/§19 owners should see it.
- **B3D-WP-06b-14**: If KILL-GROW-COST fires at M1, the lead must add the H-B2-C fallback bead (WP-05) and the BD-262 edge before M2; this row adds neither in advance.
- **B3D-WP-06b-16**: 218 (DigestMismatch, used for invalid S0 records under B3D-WP-03-20) is reused for an unregistered trigger key in a K2 plan. The 160–199 block is full, so the lead may prefer 249 in the Part II sub-block (248 is taken by B3D-WP-06a-39).
- **B3D-WP-06b-16**: The §28 owner should review the salt custody and reveal path before BD-222 closes.
- **B3D-WP-06b-19**: B3D-WP-07a-49 (RiskPreference needs one S0 or K2 home): settled while this draft was written. Accepted B3D-WP-07a-84 (WP-07-FIX, applied as patch file x018) homes it in S0 fforest-core::data_contract (§20.8, BD-700), which is this row's recommendation. BD-220's DecisionCard and TailField read the S0 type and BD-220 already descends from BD-700, so this row adds no edge or text.
- **Done_when caps.** BD-191 (799), BD-212 (800), BD-217 (800) and BD-907 (800) are at or near the 800 cap, so their additions are route text only ('Added by B3'). Every patched done_when stays within 800 characters. BD-220 was 820 characters before WP-07-FIX and is now 724, and this batch does not touch it.
- **Interface rows.** None are needed. This batch adds no `depends+`, so no cross-WP edge needs a README interface row.
- **Patch file name.** WP-07-FIX landed as x018 during drafting, so `apply_b3_batch.py --apply` would write `patches_R9_zB3D_x019_WP-06.tsv`. Verification used that name.

## Owner action

Each item below is scope `owner`. It is listed here with a recommendation and is not a TSV decision. The row that names it is decided without it and fails closed, or runs on its ASSUMED or Sim default, until the owner acts.

| Item | Row | Scope | What the owner decides | Recommendation | Until then |
|---|---|---|---|---|---|
| Real channel terms | B3D-WP-06a-08 | owner | Credit days, rebates and lead times for real channels are partner data. | Supply them per partner under §40.8 registries/partners.toml before any Real-anchored channel card. | Sim ChannelCards only; credit_days 0 and rebate None in fixtures. |
| Suspension terms | B3D-WP-06a-22 | owner | Whether Weather or ForceMajeure suspensions toll the contract period, consume an extension or stop fees in real contracts. | State them in each real SaleContract's remedies. The Sim default stays as decided. | The ASSUMED Sim default applies. |
| KILL-WOOD-2 bridge inputs | B3D-WP-06b-02 | owner | Woodflow lead (OPEN-WOOD-2): the 10-K product label → ProductClass map, the logging system per product for the bridge prior, and the elicited wider band for the ASSUMED fallback prior | Map WY/RYN/PCH 'sawlogs' → sawtimber, 'chip-n-saw' → chip-and-saw and 'pulpwood' → pulpwood; use feller-buncher/skidder for all three (the §17.5 KA system); elicit the band before the run, not after a fire | BD-214's M2 run; with any input missing, BD-214 records BlockedByData and does not fire |
| kpis.toml launch rows | B3D-WP-06b-11 | owner | §25/§26 owners: the launch [[kpi]] rows (FFO, AFFO, drain/growth, outlet, recovery, cost) and [[rule_edition]] rows with effective windows | File FFO/AFFO with Nareit-defined rule editions and dated windows; the §26.6 KPIs rule-free | M4 (BD-515/BD-524); M1–M3 use fixture rows only |
| products.toml launch rows | B3D-WP-06b-12 | owner | §17 owner with mill partners: the wedge pulpwood, chip-and-saw and sawtimber [[product_spec]] rows (buyer specs, editions, scale rules) | One row per product from the partner mills' current written specs, each citing its edition; no treating rows until a treating outlet exists | BD-229's M1 exit; until then fixture rows labelled Assumed |

## Application order and coupling

- Apply EDITS_WP-06.tsv as one unit. Each old occurs exactly once in its live part in TSV order, and applying the rows in reverse order gives identical parts.
- 06a-09's five P3B edits and one P5A edit move QtyBand and FixedOutletPrice and restate the K2 order `market < contracts < woodflow`. They must land together: a partial apply leaves FixedOutletPrice in both blocks or in neither.
- 06a-39's five P2 edits are the guard row, the guard register line, the code register line, the ADR-GUARD-02 range and the ADR-FCST-06 citation. They land together with the BD-286 and BD-206 patches.
- 06a-43 has no edit of its own and cites 06a-44's P5A FF-NX-00 row edit.
- 06b-12 edits the second IntendedUseSpec line in §17.9. No 06a edit uses that line.
- 06b-01 inserts one paragraph in P6 §36.1 after the recorder protocol. It names no bead ids.
- PATCHES_WP-06.tsv holds 9 done_when patches and no depends±, all on WP-06 beads or BD-286 (WP-08).

## Bead changes outside WP-06

These beads belong to other WPs. Only their text changes (route rows, and patches where stated); no edge is added.

| Bead | WP | Rows | Change |
|---|---|---|---|
| BD-006 | WP-00 | WP-06a-39 | seeds the 248 row from the new register line |
| BD-007 | WP-00 | WP-06a-06 | seeds GATE-WOOD-01, GATE-VAL-01 and GATE-MKT-03 rows (KnownAnswer; arms as stated; no alpha) |
| BD-180 | WP-05 | WP-06a-03 | fills fforest-market::regime at M1 (unchanged milestone) |
| BD-235 | WP-07 | WP-06a-27 | MisspecKind::Contractor instantiated in WorldSpec generation; FMT-TRUTHFAM-1 tag |
| BD-236 | WP-07 | WP-06a-12 | checks BD-198's KA-12 quadrature bytes equal BD-732's frozen copy |
| BD-270 | WP-08 | WP-06b-01 | revalidates exported unarmed-kill KillAssessments under docs/delivery/kills/ (support and disposition roots resolve) like gate-record dispositions |
| BD-286 | WP-08 | WP-06a-39 | constructor refuses 248 InvalidEFactor when E_p0[f] > 1; completes 248's refusals.toml fields [bead text: PATCHES_WP-06.tsv] |
| BD-290 | WP-08 | WP-06b-01 | KILL-FCST-2 (WP-08): its decision entry and KillAssessment take the §36.1 unarmed-kill form (B3D-WP-08-67's container) |
| BD-295 | WP-08 | WP-06b-01 | KILL-CAL-1 (WP-08): its decision entry and KillAssessment take the §36.1 unarmed-kill form (B3D-WP-08-86's container) |
| BD-330 | WP-10 | WP-06b-01 | binds BD-290's KILL-FCST-2 KillAssessment in the M0 closure |
| BD-348 | WP-10 | WP-06b-01 | binds BD-214's KILL-WOOD-2 KillAssessment, the BET-DEC-1 entry and BD-071's KILL-SUB-CLOSURES assessment in the §36.1 unarmed-kill form |
| BD-349 | WP-10 | WP-06b-01 | binds BD-886's KILL-GROW-COST (M1) and BD-295's KILL-CAL-1 KillAssessments |
| BD-350 | WP-11 | WP-06a-45, WP-06a-47 | quota_adapter projects committed LumpSumStanding/PayAsCut/Delivered quotas at M2; same rule for the M1 forms |
| BD-365 | WP-11 | WP-06a-26 | swaps slate/rows rows for fforest-schedule with aliases at M2 |
| BD-499 | WP-15 | WP-06b-01 | binds BD-227's KILL-WOOD-1 KillAssessment |

## Relation to other drafts

- **B3D-WP-08-55** (waited on 06a-39): the code is FFOREST-REF-248 InvalidEFactor. BD-286's and BD-206's done_when now cite it. This closes DRAFT_WP-08's open item for row 55.
- **B3D-WP-08-67 and B3D-WP-08-86** (waited on 06b-01): KILL-FCST-2 (BD-290) and KILL-CAL-1 (BD-295) use the §36.1 unarmed-kill container. BD-330 and BD-349 bind them (route rows only).
- **B3D-WP-05b-04 and B3D-WP-04-17**: 06b-01 keeps both homes, docs/adr for OPEN items and bets and docs/delivery/decisions for decision entries. It flags 04-17's SHA-256 wording against 00-15's `output=` token.
- **B3D-WP-07a-49**: the lead's WP-07-FIX settled the RiskPreference home as this draft recommends (06b-19). There is nothing further for WP-06.
- **WP-11**: BD-350 (06a-45 and 06a-47: quota_adapter projects the M1 forms' quotas) and BD-365 (06a-26: the slate/rows layers rows) get route rows. **WP-08**: BD-270, BD-286, BD-290 and BD-295 get route rows, and BD-286 also gets a patch. **WP-00**: BD-006 seeds the 248 row and BD-007 seeds the three KnownAnswer gate rows. **WP-05**: BD-180 fills fforest-market::regime at M1. **WP-07**: BD-235 instantiates MisspecKind::Contractor, and BD-236 checks BD-198's quadrature bytes against BD-732's (06a-12). **Closers**: BD-330, BD-348, BD-349 and BD-499 bind the assessments. Apart from the BD-286 patch, each of these is a route row only.

## Verification

- **build.py (scratch).**
  - Edits: every EDITS old occurs once in its live part, applied in order and in reverse, and every new prose line is at most 118 characters.
  - Patches: every PATCHES old occurs once in its live beads.tsv field, and no touched done_when passes 800.
  - Graph: the patched graph, with the lanes' br edges, has no cycle.
  - New ids: the new code has a code-table row, a register line inside its block and an owner bead patch.
- **verify_all.** The run compared a fresh copy of planning/ (after WP-07-FIX, x018) with the same copy plus the 27 edits and patches_R9_zB3D_x019_WP-06.tsv. The two outputs are identical except for check_types' counts.
  - check_types: defined 3335 → 3360 and used 2770 → 2794, with 0 undefined in both.
  - Both copies report 1 check not clean, r5_A drift=1, with byte-identical r5_A output in both.
  - check_xrefs, check_ancestry, check_edges and check_ownership are all 0.
  - gen_beads: 618 beads, 2035 edges, 0 cycles.
- **Fix made during verification.** An intermediate run found G-FCST-6 and 248 uncited. The ADR-FCST-06 citation fixes this. The code was also renamed from EFactorNullInvalid to InvalidEFactor so that check_xrefs' short-reference pattern reads '248 InvalidEFactor'.
- **apply_b3_batch.py dry run** from the live root (`--batch WP-06 --drafts … --edits … --patches …`, no --apply): `batch=WP-06 edits=27 parts=6 patches=9 register+=66 mode=dry`, exit 0.
- **Untouched.** No plan part, bead file, register or br state was written. Only drafts/ and $BUILD_SSD/tmp/brconv/decider/WP-06/ were.
