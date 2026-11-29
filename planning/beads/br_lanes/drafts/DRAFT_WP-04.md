# B3 decision draft: WP-04 (Landbase)

Files (all in planning/beads/br_lanes/drafts/):

- DRAFT_WP-04.tsv: 82 rows, one per request in B3_DECISIONS_WP-04.tsv.
- EDITS_WP-04.tsv: 37 plan edits (P3A 31, P5B 3, PH_appendixH_lead 2, P2 1), net +43 plan lines.
- PATCHES_WP-04.tsv: 85 bead patches (73 done_when, 3 title, 9 depends+).
- ROUTE_WP-04.tsv: 211 route rows over 55 beads.

Citations are to plan_now as re-assembled after batch WP-05 and the 11:38 lead batch (14,999 lines). The fork's
citations were remapped line by line from the 14,892-line copy it used. `apply_b3_batch.py --batch WP-04` dry run:
`edits=37 parts=4 patches=85 register+=82 mode=dry`, exit 0.

## Counts by scope

| Lane | answered | bead-only | plan+beads | total |
|---|---|---|---|---|
| WP-04 | 2 | 57 | 23 | 82 |

Answered: -05 (same as B3D-WP-03-50) and -11 (same as B3D-WP-03-25).

## Lead rulings applied

- **B3D-WP-05a-53 (coordinator instruction).** Its meaning works for every WP-04 bead, so -03 matches it.
  - EcoUnitCode stays the raw ECOMAP07 symbol, and StandSite.eco_unit is the stand's subsection.
  - A new S0 newtype `FvsSnEcoUnit` holds the checked FVS-SN key. Only `EcoCrosswalk::fvs_sn` (BD-126) produces it, and it answers Unknown(NoCrosswalkRow) when there is no admitted row.
  - BD-126's test `stand_site_eco_unit_unknown_without_crosswalk` becomes `fvs_sn_eco_unit_unknown_without_crosswalk`.
  - This is not a lead item. No WP-04 bead text breaks under 05a-53.
- **B3D-WP-03-40.** -07 uses its `fforest-ingest` bin and IngestLeafResult line. C-07's earlier compile-receipt line shape is dropped, and the stage receipts are -61's in-root `receipts` table.
- **B3D-WP-03-47, -49 and -50.** -05 is answered by 03-50. The corpus pin and promotion rules apply in -45 and -47.
- **B3D-WP-00-07, B3D-WP-01a-13 and -14.** The refusal-row split applies in -09. Fix commands for verbs above the build's milestone render null, which -06 relies on.
- **B3D-WP-00-09.** P3A owns 130–159. The fork allocates 158 and 159, which fills the block. Main uses no new code.
- **B3D-WP-00-18 and -22.** These are cited in -32 (522) and -20 (check order).
- **B3D-WP-01a-44, -55, -64 and -73.** These apply to SupportAtoms and AmendmentProof, leaf caps (see the lead items), InputNeed kind None, and 102/ReEstimate/119.
- **B3D-WP-02a-01 and -02.** The §12 binary rule, with declaration-order tags so that Known is 0 = Is, and the "<FMT>/<part>" derive_key contexts.

## Plan+beads items ranked by beads unblocked

Bead counts are distinct beads patched or routed for that row.

| Rank | req_id | Part (primary) | Companions | Beads | Bead ids |
|---|---|---|---|---|---|
| 1 | 04-13 | P3A.md | 0 | 7 | BD-132, BD-149, BD-161, BD-193, BD-235, BD-350, BD-380 |
| 2 | 04-04 | P3A.md | 1 | 5 | BD-120, BD-127, BD-128, BD-138, BD-193 |
| 3 | 04-25 | P3A.md | 0 | 5 | BD-013, BD-122, BD-127, BD-130, BD-132 |
| 4 | 04-69 | P3A.md | 0 | 5 | BD-127, BD-130, BD-132, BD-138, BD-145 |
| 5 | 04-03 | P3A.md | 1 | 4 | BD-120, BD-126, BD-154, BD-846 |
| 6 | 04-15 | P3A.md | 0 | 4 | BD-130, BD-137, BD-139, BD-141 |
| 7 | 04-62 | P3A.md | 2 | 4 | BD-008, BD-130, BD-136, BD-143 |
| 8 | 04-65 | P3A.md | 1 | 4 | BD-134, BD-136, BD-138, BD-143 |
| 9 | 04-72 | P5B.md | 1 | 4 | BD-121, BD-138, BD-139, BD-145 |
| 10 | 04-73 | P3A.md | 1 | 4 | BD-127, BD-138, BD-145, BD-360 |
| 11 | 04-87 | P3A.md | 2 | 4 | BD-006, BD-141, BD-146, BD-309 |
| 12 | 04-10 | P3A.md | 1 | 3 | BD-127, BD-130, BD-131 |
| 13 | 04-16 | P2.md | 0 | 3 | BD-132, BD-141, BD-303 |
| 14 | 04-33 | PH_appendixH_lead.md | 0 | 3 | BD-126, BD-154, BD-846 |
| 15 | 04-45 | P5B.md | 0 | 3 | BD-107, BD-108, BD-131 |
| 16 | 04-64 | P3A.md | 0 | 3 | BD-121, BD-130, BD-136 |
| 17 | 04-67 | P3A.md | 3 | 3 | BD-006, BD-134, BD-135 |
| 18 | 04-06 | P3A.md | 0 | 2 | BD-123, BD-141 |
| 19 | 04-14 | P3A.md | 1 | 2 | BD-140, BD-141 |
| 20 | 04-21 | P3A.md | 0 | 2 | BD-127, BD-138 |
| 21 | 04-74 | P3A.md | 0 | 2 | BD-138, BD-139 |
| 22 | 04-81 | P3A.md | 0 | 2 | BD-007, BD-143 |
| 23 | 04-88 | P3A.md | 0 | 2 | BD-146, BD-470 |

New format ids, each with a P3A PART-REGISTERS row:
- FMT-LBSRC-1 (-15, compile sources), owned by BD-130.
- FMT-LBAMEND-1 (-14, ordered AmendOp file), owned by BD-140.
- FMT-CRS-1 (-62, `registries/crs.toml`), owned by BD-136.

New registries, each with an App. H.1 row: `registries/ecounit_crosswalk.toml` (-33) and `registries/crs.toml` (-62).

New refusal codes (fork): FFOREST-REF-158 UnsupportedSourceEncoding (-67) and 159 ProducerFrozen (-87), both exit 3.

## Overrides of the lane recommendation

Main rows:
- **-03.** The lane made EcoUnitCode the checked FVS-SN key. The draft keeps it as the ECOMAP07 symbol and adds FvsSnEcoUnit, to agree with the accepted B3D-WP-05a-53 and OPEN-LB-6 ("M-FVS-SN refuses 700, M-FIA runs").
- **-05.** The lane recommended (b), a separate month-2 target. Accepted B3D-WP-03-50 chose month 3 everywhere, so the row is answered.
- **-06.** The lane recommended (a), M0 labels with a later "switch". The draft takes (c) and relabels compile, verify and inspect as M1. No M0 bead registers a landbase verb, and the null-below-milestone rule of B3D-WP-01a-14 already covers the fix commands, so no switch step is needed.
- **-08 and -27.** The lane's Known tag order (0 Unknown, 1 Is) contradicts B3D-WP-02a-01's declaration order, so Known is 0 = Is.
- **-18.** The lane allowed GeoPackage or CSV intermediates. The draft uses CSV only, because the M0 converter cannot use fforest-geo::gpkg, which is on the M1 track.
- **-25.**
  - The lane stored Claim bodies. The draft stores no Claim bodies in FMT-LB-1, because a Claim fixes world, origin and label, and a stored body would fail G-WORLD (114) in every other world.
  - Areas are sealed AreaGis facts. A per-world leaf claim is minted at read time, which is a lead item.
- **-28.** Following B3D-WP-01a-64, `kind` is None, not IdPrefix('lbamend'). 131's role verb is `data mirror`.
- **-30.** The guards live in the `coverage` module, keeping §S9's five modules, not a new `guard` module. refuse_plot_recovery takes only the target, and the caller names the plot in `what`.
- **-33.**
  - The lane gave StandSite Unknown(NoCrosswalkRow) when the crosswalk has no row. Under -03 the stand keeps its subsection, and only the FVS-SN lookup is Unknown.
  - The Sim key is renamed `sim_assumed_fvs_sn_eco_unit`.
- **-39.** An inferred kind also counts when the edition lists all four cause kinds. That gap was left Indeterminate in the lane's rule.
- **-45.** The lane's single entry point is kept, but `data corpus build` compiles no Landbase. An FMT-LBSRC-1 file names the promoted corpus it draws from, so corpus build cannot also compile from itself. §33.7 is edited to match.
- **-48.** The lane asked for a new code. The draft uses the existing P5B 256 ModelPriorAsObservation: promoting an LCMS or LANDFIRE inference to a verified harvest is that trigger, and the P3A block is full.
- **-52.** Diff areas are Option<AreaGis>, not ClaimRefs, following -25. BD-141 computes the claims superseded in the caller's world.
- **-55.** A refused resolution is Unknown(NoEvidence), not NoCrosswalkRow, because it is not a crosswalk gap.

Fork rows (fork notes, one line each):
- **-11.** Answered by B3D-WP-03-25, which postdates the lane.
- **-60.** BD-139, not a WP-10 bead, builds the FS-1 basket.
- **-61.** The receipts are an in-root `receipts` table, not a new format.
- **-63.** CRS evidence is checked by exact parameter equality against crs.toml, not by ESRI-WKT text.
- **-64.** The operation receipt is the TransformCap.transform; no separate Claim is minted.
- **-68.** OPEN-LB-4's Unknown applies before the source window, not before horizon_start.
- **-70.** edge.wind is included, stream and road crossings are one process, and fuel.connectivity is defined here.
- **-71.** The road crosswalk is in FMT-LBSRC-1 `[[road_class]]` rows.
- **-72.** NHDPlus HR is admitted at MVC-1, not MVC-0.
- **-73.** A zero vector gives a `None` bearing, not 0.
- **-74.** Lidar goes through the oracle lane, with no new M2 bead or L-09 lift.
- **-85.** The verdict turns on exposure, not on convergence.
- **-86.** A Pending scope at the deadline follows §40.1, and there is no forced Fail run.
- **-89.** No new WP-03 bead; BD-139 runs the §33 verbs.

## Undecided or open items

None. All 82 rows are decided.

## Owner action

None. The rows closest to owner territory set only Sim or synthetic values with no compliance claim, which a lead may pin:
- -10, the `wedge-txla-assumed-v1` edition;
- -40, the synthetic AOI, stands and parcel.

The real TX/LA editions stay the owner's under OPEN-SCHED-4. -86's date-change ADR at the deadline is existing §40.1 policy, not a new decision.

## Lead items

1. **README interface beads.** Four new cross-WP edges in PATCHES go to beads that are not yet named interfaces. The lead adds their README rows with or before this batch:
   - BD-131 → BD-117 (-46): promote the MVC-0 FMT-LB-1, with the same rationale as BD-114.
   - BD-131 → BD-331 (-40): the frozen wedge scope bounds the AOI.
   - BD-135 → BD-444 and BD-137 → BD-444 (fork -12): the L-05 fs-ivl lift.

   Without those rows the edges break the exit-or-interface rule. The other new edges are within WP-04 or go to BD-149 or BD-271.
2. **-25 amends B3D-WP-01a-55.** `area_gis_claim` mints `TransformCap::leaf(transform, AreaGis.class, false)` in fforest-landbase::coverage.
   - The transform is the layer source's `transforms` receipt digest (-64).
   - This adds a third leaf-cap module to check-caps (BD-013, routed).
   - The alternative, Assertion-only area claims, loses the Derived class that INV-LB-2 requires.
3. **-16 against INV-ENV-2 and BD-303 ("numeric data carries Claim/ClaimCard").** LandbaseSummary carries unit tallies (u32) and vintage years as plain integers.
   - The draft reads INV-ENV-2 as forbidding untyped measurand values, not counts or calendar fields.
   - WP-09 should confirm this in BD-303's acceptance. It overlaps WP-09's own envelope request (WP-09-34).
   - WP-09-34 also asks for more `Data` variants (Brief, claim why/trace). If its batch edits the same P2 `pub enum Data` line first, this batch's -16 EDITS row must be re-anchored. Whichever batch applies second adds its variant to the line as it then stands.
4. **-17's decision-log record form.** This is one P-8 record per file at docs/delivery/decisions/<date>-<slug>.json. It is bound only for WP-04 beads, and it is the same family as B3D-WP-05b-04 and B3D-WP-06b-01. The lead may generalise it.
5. **BD-360 (WP-11) → BD-145 (fork -84).** GATE-SCHED-CHECK-01 cites the GATE-LB-04 fixture digests, and no edge was added. The lead either names BD-145 an interface bead or routes the dependency through the WP-04 exit BD-149.

## Application order and coupling

EDITS are sorted by request number, and each old was checked to occur exactly once at its turn against the live parts. These pairs touch the same or adjacent text and must stay in file order:
- **-04 before -21.** Both edit the ExternalOpening line: -04 changes the area to ExactQty, and -21 adds the footprint.
- **-14 before -15.** Both insert after the `FMT-LB-1 | … | 13.4` register line. The final order is FMT-LB-1, FMT-LBSRC-1, FMT-LBAMEND-1.
- **-13 before -69.** -13 writes the LandbaseView body, and -69 adds the `TerrainRead` line after the following "// Empty known adjacency…" line.
- **-67 before -87.** -67 makes the §13.6 heading "157, 158)" and -87 makes it "157…159)". The 159 entry and register row anchor on 158's.
- **-03.** It edits two separate P3A sites: the EcoUnitCode line, which gains a FvsSnEcoUnit line, and stage 8.

PATCHES are sorted by request number. Each old was checked to occur exactly once in the live field, the olds on one field do not overlap, and the patches also apply cleanly in sequence.
- **BD-141.** It carries six done_when patches: -54 (which includes -06), -16, -07, -57, -56 and -87.
- **BD-130 and BD-140.** They carry seven each. Their anchors were chosen so that none overlaps another.

Cycle check: the whole graph has no cycle with all nine new edges.

## Relation to other drafts

- **WP-05.** The draft agrees with B3D-WP-05a-01 (BD-030 builds the S0 newtypes; see -02) and with 05a-53.
  - BD-154 and BD-846 are routed to use FvsSnEcoUnit.
  - BD-150, BD-166 and BD-169 are unchanged.
  - BD-159 implements BindsLandbase, with the edge BD-159 → BD-149.
- **WP-03.** BD-101 (title and done_when, -41), BD-108 (-45) and BD-111 (-44) are patched.
  - BD-117 becomes an interface (lead item 1), and BD-107 is routed.
  - The draft relies on B3D-WP-03-25, -40, -47, -48, -49 and -50.
- **WP-00.**
  - BD-006 seeds 158 and 159.
  - BD-007 seeds GATE-GEO-02 as Parity (-81).
  - BD-008 sees the new H.1 rows.
  - BD-013's check-caps is lead item 2.
- **WP-09.**
  - BD-303 adds Data::Landbase, with the edge BD-303 → BD-149 (lead item 3).
  - BD-309 doctor shows the KILL-GEO-1 fallback.
- **Other WPs (routed only).**
  - WP-06: BD-193.
  - WP-10: BD-331 and BD-332.
  - WP-11: BD-350, BD-351, BD-358 and BD-360.
  - WP-14: BD-444.
  - WP-15: BD-470.
  - LandbaseView consumers: BD-161, BD-235 and BD-380.
