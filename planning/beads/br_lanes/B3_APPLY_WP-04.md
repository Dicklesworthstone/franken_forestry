# B3 apply pass: WP-04 (Landbase compile, geometry, coverage, amendment)

Date: 2026-11-29. Procedure: `planning/beads/br_lanes/MO_B3_APPLY.md` with LANE = WP-04. Planning only: no code was
written, cargo and git were never run, no file was deleted, ROUTED.tsv was not edited and `b3_route.py --done` was
not run. Scratch work is in `$BUILD_SSD/tmp/brconv/b3/WP-04/apply/`.

Inputs:
- Route rows: `python3 -I planning/tools/b3_route.py --lane WP-04`. It gave 202 rows at the start of the pass and
  203 after the lead applied WP-06 and WP-09 (one new row: BD-141, B3D-WP-09-33). The final re-run, after every bead
  was applied, still gives the same 203 WP-04 rows (`route_v3_raw.txt` in the scratch directory). All 203 are
  applied: each has a `LEAD DECISION <req_id>:` line in its bead's Pinned specifics (checked by script).
- Register: `planning/beads/B3_DECISIONS.md`, indexed by req_id (WP-04 extract `decisions_wp04.md` in scratch).
- Current plan text is cited as `plan_now:N`, the plan assembled on 2026-11-29 by `planning/tools/assemble_plan.py`.
  The frozen snapshot `planning/snapshots/plan_final.md` (sha256
  80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523) stays in every Provenance.
- Beads: the 25 beads of the WP-04 row of B3_SCHEDULE.tsv. BD-120 to BD-132 and BD-149 were done in the main pass,
  BD-134 to BD-146 by one fork sub-agent. Before each update, a live `br show` was compared with the pre-pass copy;
  every description was then written through `br update --description-file --acceptance-criteria --add-label b3
  --remove-label open-b3`, read back and compared.

Result: all 25 beads carry their decisions, and no OPEN-B3 line is left on any of them: every cited request had a
register entry. open-b3 was removed from all 25. Every description is between 1.5 and 40 KB; the largest are BD-126
(39,989 B), BD-127 (39,954 B) and BD-130 (39,899 B). Each acceptance starts with the current beads.tsv done_when
(checked again after the final sync), followed by "Added by B3:", and the description's Acceptance section is
identical to it. Every routed `depends+` edge was already in br, so no edge was added (`br dep add` was not needed).

## Per bead

"Requests folded" lists the `LEAD DECISION` ids in Pinned specifics (04-05 = B3D-WP-04-05). "Owner input" lists
the items written as "Owner input required before …" in Considerations.

| Bead | br id | Desc bytes | Requests folded | Route rows applied | OPEN-B3 left | Label state | Owner input |
|---|---|---|---|---|---|---|---|
| BD-120 | ff-bd-120-mtt | 39813 | 00-28, 04-01, 04-02, 04-03, 04-04, 04-13, 04-20, 04-21, 04-25, 04-73 | 5/5 | none | open-b3 removed; labels b3, m0, wp-04 | none |
| BD-121 | ff-bd-121-c36 | 36735 | 04-01, 04-08, 04-09, 04-21, 04-22, 04-23, 04-24, 04-27, 04-61, 04-64, 04-70, 04-72, 04-91, 04-92 | 11/11 | none | open-b3 removed; labels b3, m0, wp-04 | none |
| BD-122 | ff-bd-122-9ll | 28632 | 04-01, 04-06, 04-08, 04-09, 04-13, 04-22, 04-25, 04-26, 04-27, 04-28, 04-91, 04-93 | 7/7 | none | open-b3 removed; labels b3, m0, wp-04 | none |
| BD-123 | ff-bd-123-pj2 | 28521 | 04-06, 04-09, 04-10, 04-13, 04-14, 04-27, 04-28, 04-29, 04-34, 04-39, 04-93 | 5/5 | none | open-b3 removed; labels b3, m0, wp-04 | 04-29 (TerrainThresholds builder or edge) |
| BD-124 | ff-bd-124-d6l | 36914 | 04-01, 04-08, 04-13, 04-26, 04-30, 04-31, 04-32, 04-51, 04-55, 04-75 | 3/3 | none | open-b3 removed; labels b3, m0, wp-04 | none |
| BD-126 | ff-bd-126-ig2 | 39989 | 04-01, 04-02, 04-03, 04-18, 04-26, 04-27, 04-29, 04-33, 04-34, 04-35, 04-41, 04-69, 04-75, 04-91, 04-96 | 7/7 | none | open-b3 removed; labels b3, m0, wp-04 | none |
| BD-127 | ff-bd-127-ncj | 39954 | 04-01, 04-04, 04-08, 04-10, 04-15, 04-21, 04-23, 04-24, 04-25, 04-26, 04-27, 04-28, 04-36, 04-39, 04-48, 04-68, 04-69, 04-73, 04-91, 04-99 | 12/12 | none | open-b3 removed; labels b3, m0, wp-04 | 04-69 (positional-accuracy key, before BD-138 stage 7) |
| BD-128 | ff-bd-128-wid | 31544 | 04-01, 04-04, 04-08, 04-13, 04-15, 04-18, 04-26, 04-27, 04-37, 04-38, 04-71, 04-83, 04-90, 04-91 | 6/6 | none | open-b3 removed; labels b3, m0, wp-04 | none |
| BD-130 | ff-bd-130-p3l | 39899 | 04-05, 04-07, 04-08, 04-10, 04-15, 04-18, 04-22, 04-23, 04-25, 04-26, 04-27, 04-33, 04-35, 04-36, 04-37, 04-38, 04-39, 04-40, 04-41, 04-42, 04-44, 04-45, 04-50, 04-61, 04-62, 04-64, 04-66, 04-68, 04-69, 04-70, 04-71, 04-75, 04-95, 04-99 | 19/19 | none | open-b3 removed; labels b3, m0, wp-04 | none |
| BD-131 | ff-bd-131-qzj | 29989 | 04-05, 04-06, 04-07, 04-10, 04-15, 04-17, 04-18, 04-25, 04-26, 04-27, 04-40, 04-41, 04-42, 04-44, 04-45, 04-46, 04-47, 04-60, 04-61, 04-99 | 9/9 | none | open-b3 removed; labels b3, m0, wp-04 | 04-15/-40 (wedge file values and path) |
| BD-132 | ff-bd-132-i12 | 38369 | 01a-44, 04-01, 04-04, 04-06, 04-13, 04-16, 04-21, 04-22, 04-24, 04-25, 04-26, 04-27, 04-28, 04-29, 04-30, 04-37, 04-38, 04-47, 04-49, 04-55, 04-69, 04-91, 04-97 | 9/9 | none | open-b3 removed; labels b3, m0, wp-04 | none |
| BD-134 | ff-bd-134-70u | 33211 | 04-17, 04-18, 04-63, 04-65, 04-67, 04-70 | 4/4 | none | open-b3 removed; labels b3, m1, wp-04 | OPEN-GEO-TIFF decision |
| BD-135 | ff-bd-135-qxs | 34826 | 03-25, 04-09, 04-11, 04-12, 04-28, 04-61, 04-63, 04-66, 04-67, 04-92 | 8/8 | none | open-b3 removed; labels b3, m1, wp-04 | none |
| BD-136 | ff-bd-136-lzv | 34431 | 04-09, 04-18, 04-61, 04-62, 04-63, 04-64, 04-65, 04-69, 04-75, 04-92, 04-94, 04-98 | 9/9 | none | open-b3 removed; labels b3, m1, wp-04 | 04-62 (EPSG dataset release mirrored and admitted) |
| BD-137 | ff-bd-137-9gp | 38311 | 04-01, 04-07, 04-08, 04-12, 04-15, 04-18, 04-22, 04-23, 04-25, 04-26, 04-27, 04-50, 04-61, 04-64, 04-66, 04-68, 04-69, 04-75, 04-95 | 10/10 | none | open-b3 removed; labels b3, m1, wp-04 | 04-50 (refusal code for an oracle `--base`) |
| BD-138 | ff-bd-138-dza | 39680 | 04-04, 04-08, 04-10, 04-15, 04-21, 04-24, 04-27, 04-29, 04-33, 04-34, 04-35, 04-36, 04-37, 04-38, 04-41, 04-61, 04-64, 04-65, 04-68, 04-69, 04-70, 04-71, 04-72, 04-73, 04-74, 04-75, 04-85, 04-90, 04-95, 04-99 | 16/16 | none | open-b3 removed; labels b3, m1, wp-04 | 04-71 (dry-month SeasonMask, TIGER/EDW spellings) |
| BD-139 | ff-bd-139-z7v | 25935 | 04-07, 04-15, 04-17, 04-18, 04-26, 04-40, 04-42, 04-60, 04-61, 04-72, 04-74, 04-75, 04-82, 04-89 | 6/6 | none | open-b3 removed; labels b3, m2, wp-04 | 04-42 (FS-1 `timeout_s`) |
| BD-140 | ff-bd-140-6i7 | 39513 | 04-01, 04-06, 04-08, 04-09, 04-14, 04-23, 04-24, 04-31, 04-36, 04-39, 04-48, 04-49, 04-50, 04-51, 04-52, 04-53, 04-56, 04-57, 04-75, 04-88 | 10/10 | none | open-b3 removed; labels b3, m1, wp-04 | 04-50 (refusal code), 04-53 (Real approval path) |
| BD-141 | ff-bd-141-hin | 36859 | 03-40, 04-06, 04-07, 04-09, 04-14, 04-15, 04-16, 04-26, 04-27, 04-28, 04-38, 04-45, 04-47, 04-48, 04-50, 04-51, 04-52, 04-53, 04-54, 04-56, 04-57, 04-61, 04-70, 04-87, 04-93, 04-95, 04-97, 09-33 | 18/18 | none | open-b3 removed; labels b3, m1, wp-04 | none |
| BD-142 | ff-bd-142-78u | 25600 | 04-44, 04-60, 04-80, 00-12, 00-13 | 2/2 | none | open-b3 removed; labels b3, gate, m2, wp-04 | none |
| BD-143 | ff-bd-143-ces | 26490 | 04-44, 04-62, 04-65, 04-81, 08-14 | 4/4 | none | open-b3 removed; labels b3, gate, m2, wp-04 | 04-81 (EPSG:1188 point set) |
| BD-144 | ff-bd-144-btx | 18254 | 04-44, 04-60, 04-66, 04-82 | 3/3 | none | open-b3 removed; labels b3, gate, m2, wp-04 | none |
| BD-145 | ff-bd-145-pw0 | 38872 | 04-44, 04-68, 04-69, 04-70, 04-72, 04-73, 04-83, 04-84, 04-85, 04-90, 08-14 | 10/10 | none | open-b3 removed; labels b3, gate, m2, wp-04 | none |
| BD-146 | ff-bd-146-9rq | 34610 | 04-17, 04-50, 04-60, 04-86, 04-87, 04-88, 04-89 | 7/7 | none | open-b3 removed; labels b3, m2, wp-04 | 04-86, 04-87, 04-17 (gate outcomes, BET-LB-1 run row, disposition fields) |
| BD-149 | ff-bd-149-mrv9 | 21632 | 04-05, 04-06, 04-13, 04-17, 04-20, 04-21, 04-32, 04-42, 04-46, 04-47 | 3/3 | none | open-b3 removed; labels b3, m0, wp-04, wp-exit | none |

Route rows: 203 in total, all applied.

## Answered requests

- B3D-WP-04-05 (scope "answered"): month 3 binds, as B3D-WP-03-50 under lead ruling E5; there is no month-2 target.
  It is written into BD-130, BD-131 and BD-149. Their Provenance cites plan_now:2574 (ADR-LB-03 "by month 3"),
  plan_now:11655 (ADR-DATA-07 "by Month 3"), plan_now:12819 (PM-3) and plan_now:12972 (§40.2 "by month 3"). The
  register's own cites (plan_now:11238, 11809, 12555) come from an earlier assembly and are kept beside them.
  The "month 2 target" wording was removed from BD-131's and BD-149's decision-log items.

## Decisions not applied as written, and items for the lead

None of these was improvised; each bead states the gap in Considerations.

Main pass (BD-120 to BD-132, BD-149):
1. BD-121, B3D-WP-04-08: rows are fixed-width with a u8 tag per Option, Known or enum (§12 rule), but the ruling does
   not say how a fixed-width row holds arms of unequal width (`bearing_ddeg` None vs Some(u16), Known<ForestTime> Is
   vs Unknown, `NaturalDisturbance { agent }`), nor whether a table with no rows is present in the root. The golden
   must not freeze until the lead rules; both producers must write identical bytes (GATE-GEO-03).
2. BD-122, BD-130, BD-132, B3D-WP-04-25: the oracle class `Transferred { aoa }` takes aoa = derive_key over the
   LandbaseId, but the `areas` table sits inside the root preimage that defines that id, so storing the aoa is
   circular as written (B3D-WP-04-24 avoided the same self-reference by not storing FootprintRef.landbase). The lead
   must rule the stored encoding before BD-121's golden freezes.
3. BD-123 and BD-126, B3D-WP-04-29: `terrain_class` takes `Option<&TerrainThresholds>`, the §33.4 struct BD-090
   (WP-03, not a named interface bead) builds. BD-090 is not an ancestor of BD-123 or BD-126, and no route row adds an
   edge. An edge to the WP-03 exit BD-119 needs a cycle check (BD-119 reaches BD-108 and BD-117, which touch Landbase
   outputs); the alternative is to move the struct to BD-030, as B3D-WP-04-02 did for EcoUnitCode. Written as "Owner
   input required before this bead is claimed".
4. BD-126 (and BD-132), B3D-WP-04-34 (5): the HarvestUnit class is to be "keyed by UnitId through
   LandbaseView::harvest_unit and terrain_class", but the frozen `terrain_class(u: UnitRef, ..)` takes a UnitRef, which
   has no HarvestUnit variant, and HarvestUnit has no terrain field. BD-126 ships the pure `harvest_unit_terrain`;
   BD-132's scheduler path reads `terrain_class` per stand. The lead must rule whether the class is stored or computed
   by the view, and how it is keyed.
5. BD-127 (for BD-138), B3D-WP-04-69: stage 7 needs each source's declared positional accuracy, but the
   B3D-WP-04-15 `[[source]]` keys hold none. Owner input required before BD-138 implements stage 7: name the key.
6. BD-131, B3D-WP-04-15/-40: no ruling or fence example gives the wedge FMT-LBSRC-1 file's `synthetic` and
   `horizon_start` values, its `[tolerances]` and `[metric]` bounds, or its repository path. (`synthetic` matters:
   `sim_assumed_fvs_sn_eco_unit` is allowed only when it is true, and the 259 row refuses a `synthetic: true` corpus at
   a real-data gate.) Written as "Owner input required before this bead's compile step runs".
7. BD-132, B3D-WP-04-13: the frozen method set has no `unit_footprint`, which the pre-B3 draft gave regime (BD-181)
   for a whole-stand `OpeningEvent` footprint. The regime path now reads existing opening footprints only. A new-cut
   FootprintRef read needs a lead ruling before BD-181 is claimed.
8. BD-132 (and BD-122), B3D-WP-04-25: adding `fforest-landbase::coverage` to B3D-WP-01a-55's leaf-cap modules
   (BD-013 check-caps) for `area_gis_claim` is the decision's own lead item; it is carried, not resolved.
9. Plan residue for B3D-WP-04-05: the §42 WP-04 header (plan_now:13478) still reads "external preprocessing by month
   2", although the answer says the §42 WP-04 header reads month 3. The beads follow month 3; the plan line needs the
   lead's edit.

Fork (BD-134 to BD-146), owner input written into the beads:
10. BD-137, B3D-WP-04-50: no refusal code for `--base` naming an oracle base.
11. BD-139: the wedge `timeout_s = 14,400` (B3D-WP-04-42) puts the 4–10× larger FS-1 oracle run at risk of 553; and
    no bead owns the fforest-geo stage-1 `admit` receipt row (B3D-WP-04-61 gives an `admit` row only to the oracle).
12. BD-140, B3D-WP-04-50: no code for missing or other-producer replacement tables.
13. BD-143, B3D-WP-04-81: no point set for EPSG:1188.
14. BD-146: B3D-WP-04-86 gives no outcome for a gate with no record or with a NotApplicable record; B3D-WP-04-87 runs
    BET-LB-1 under `xtask gate record`, but no BET-LB-1 gate run row exists; B3D-WP-04-17 says a bet outcome files a
    FMT-GATEREC-1 disposition, but no decision gives its field values for BET-LB-1.

Fork, decisions that conflict with each other (the fork applied the reading shown):
15. FFOREST-REF-158's completing owner: B3D-WP-04-09 says BD-122, while B3D-WP-04-67 and the done_when say BD-134.
    BD-134 was followed (BD-122 records 158 as completed by BD-134, and 159 by BD-141).
16. BD-138: for `openings_known_from`, B3D-WP-04-68 (start of the earliest complete event year) and B3D-WP-04-27
    (1984-01-01 for record-only units) give different rules; both are stated.
17. BD-140: B3D-WP-04-23's idx allocation sits against B3D-WP-04-75's rule that a per-tile splice gives the same bytes
    as a full recompile; the test covers only AddTerrainTile and ReplaceSource. B3D-WP-04-08 puts the amendment
    trailer outside the root, so `amend_compose` was revised; successor claims were removed because of -25 and -52.
18. BD-141: B3D-WP-04-54's compile row lists neither 526 nor exit 6, despite -18's "526 on mismatch". The fork dropped
    `compile_tool_unpinned_526`; an unpinned tool surfaces as the leaf's 553.
19. BD-146: B3D-WP-04-88 counts MergeStands as recompiling, but -50 applies it in-process; its latency is read as the
    in-process amend and reseal.

## Recorded readings (where a decision was silent; each is marked in its bead)

- BD-120 defines AreaGis (type only) and folds B3D-WP-04-73's `Option<u16>` bearings.
- BD-122: "a missing bound" is checked as a bound that differs from the B3D-WP-04-25 formula; requires_input for
  135/136/138 stays with BD-122 (B3D-WP-04-93 moves only the fix_cmd templates to BD-141).
- BD-123 and BD-126: at err_permille 0 an exact bound keeps its inclusive class (350 → Ground); a literal
  "|p90 − t_k| ≤ err_permille" would make it Indeterminate at err 0. The lead confirms or rules otherwise.
- BD-126: a duplicate crosswalk symbol refuses 218.
- BD-127: the wedge edition's `min_positional_accuracy_mm` is None; `ExternalOpeningId` spelling ("EXT-" + ordinal)
  stays an implementation note.
- BD-130: B3D-WP-04-75's cross-host rule is met by the integer, libm-free converter; a root that differs across
  registered hosts is reported as a failure. The converter refuses a non-member source with 258 (B3D-WP-04-15),
  replacing the pre-B3 "267 or 218".
- BD-131 and BD-149: decision-log slugs `mvc0-landbase` and `wp04-m0-exit`; B3D-WP-04-17 gives only id, date, bead,
  subject, inputs, outcome, author and supersedes, so the other recorded values sit in `outcome`.
- BD-132: `resolve_support` returns BD-043's 102 when the guard admits a support whose atoms are Unknown (reading of
  B3D-WP-04-13 "120 or 102" with B3D-WP-01a-73); layerless SupportAtoms supports answer Unknown(NoEvidence), per the
  B3D-WP-04-27 UnknownWhy mapping; `fvs_sn_eco_unit` takes the Sim default from the stage-8 receipt's Assumed record;
  the frozen `atoms` name is kept despite the clash with `SupportAtoms::atoms` (fully-qualified calls).
- Fork: BD-134/135 (158's requires_input follows -28; -17's form as written; the fsqlite API in fforest-geo::gpkg
  left neutral); BD-138 (cell slope and elevation round half away from zero, -35); BD-139 (decision-log slug; host
  field dropped, -17 has none); BD-140 (`is_boundary_or_legal_area` takes a `base` parameter); BD-141 (an ops `base`
  differing from `<id>` refuses 218, not 110; 159's row fields retryable false, retry_after_s null, docs anchor,
  fix_cmd null with the hint, no requires_input; B3D-WP-09-33 names the `id_kind` key but gives it no value);
  BD-142 (FS-1 LandbaseIds as `results` rows, `synthetic` true, a re-run draws the next replicate index); BD-143
  (EPSG:1188 errors use the GRS80 ECEF chord distance; `synthetic` false); BD-144 (the oracle run receipt is a
  `results` row; `synthetic` true; the property test uses a test-only SeedRoot domain "GATE-GEO-03/v1"); BD-145 (the
  stream names "pairs" and "planes"); BD-146 (decision-log slugs kill-geo-1 and bet-lb-1-fs1).
- Lead-accepted specifics followed: area claims are minted per world at read time in `fforest-landbase::coverage`
  (B3D-WP-04-25, a third leaf-cap module); the Landbase summary carries typed values only (B3D-WP-04-16). The BD-108
  respelling to "promoted Landbase roots" concerns a WP-03 bead outside this row and was not touched here.

## Finish checks

- `br sync --flush-only --json`: 643 issues, 2,784 dependencies and 2,416 labels exported, no errors.
- `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out
  $BUILD_SSD/tmp/brconv/b3/WP-04/check_apply.md`: 80 structure problems in the workspace, none of which
  names a WP-04 bead (checked by plan id and br id).
- Final dump (`final/` in scratch): 25 of 25 beads have the nine headings, size within 1.5–40 KB, the done_when
  prefix, an Acceptance section equal to the acceptance, label b3 and no open-b3 label, and no OPEN-B3 text.
