# B3 batch WP-04H + WP-07H (follow-ups to the WP-04 and WP-07 apply passes)

Drafter: B3 decision drafter, 2026-11-29. Inputs: `B3_APPLY_WP-04.md` (19 items), `B3_APPLY_WP-07.md` (WP-07b items
1–11 and the WP-07a worker flags), and the open requests B3D-WP-07a-85, -86 and -87. Planning only: no git, cargo or
br writes, and no `--apply`.

## Summary

- **Requests filed** (appended with Python's csv module; no existing row was rewritten):
  - B3D-WP-04-100 … -116 (17 rows) in `B3_DECISIONS_WP-04.tsv`;
  - B3D-WP-07a-100 … -103 (4 rows) in `B3_DECISIONS_WP-07a.tsv`;
  - B3D-WP-07b-100 … -104 (5 rows) in `B3_DECISIONS_WP-07b.tsv`.
  - `python3 -I planning/tools/b3_decisions.py`: requests 1211 → 1237, bad_rows 12 before and after (the 12 are
    the existing WP-03 rows).
- **Drafts.** WP-04H: 17 rows (4 plan+beads, 13 bead-only).
  WP-07H: 12 rows (5 plan+beads, 7 bead-only), including
  07a-85, -86 and -87.
- **Batch files.** WP-04H: 5 edits (P3A), 1 patch, 52 route rows. WP-07H: 10 edits
  (P4 9, P6_lead 1), 2 patches, 29 route rows.
- **Patches.** BD-123 done_when (841 → 795 characters, B3D-WP-04-113). BD-255 depends+ BD-256 (inside WP-07).
  BD-417 depends+ BD-348 (the M2 exit; B3D-WP-07b-104). Neither edge makes a cycle (checked on beads.tsv).
- **No NEWCODE.** Every refusal reuses a code: 110, 119, 130, 134, 136, 218, 267 and 526 in WP-04; 218, 305, 617
  and 622 in WP-07.
- **Checks.** Both dry runs are clean (Verification below). Every EDITS `old` occurs once in its part at that
  moment, every changed plan line is ≤ 118 characters, and check_types on the assembled plan with these edits
  reports 0 undefined names before and after.
- **Line cites.** The request rows cite the 14:07 assembly (`plan_now`). The DRAFT reasons cite the 14:40 assembly
  (`plan_now2`), taken after batch WP-15b changed P3A. Section numbers are the same in both.

## Answered by existing entries (no request filed)

WP-04:
- **FFOREST-REF-158's completing owner** (item 15): answered by B3D-WP-04-67 (BD-134), and 159 by B3D-WP-04-87
  (BD-141). B3D-WP-04-09's last sentence is superseded. The beads already follow this, so nothing is routed.
- **fforest-landbase::coverage as a leaf-cap module** (item 8): answered by B3D-WP-00F-3, whose §7.4 text is in
  the plan. ROUTE drops the carried lead item from BD-132 and BD-122.
- **The err-0 reading** (Recorded readings, BD-123 and BD-126): answered by B3D-WP-04-29 and B3D-WP-04-69, and by
  the plan's TerrainRead comment (plan_now2:2806). A read is Indeterminate iff |p90 − t_k| ≤ err_permille for the
  deciding bound, err 0 included. At err 0 a p90 exactly on a bound is Indeterminate. Inclusive bounds still govern
  the stored nominal class and every read outside the band. This overrides the apply pass's reading; ROUTE fixes
  BD-123 and BD-126 under B3D-WP-04-29. The rule is fail-closed, and err 0 occurs only in synthetic fixtures.
- **The §42 WP-04 header "month 2"** (item 9): answered by B3D-WP-04-05. Lead hand edit below, because the header
  text comes from `planning/beads/wps.tsv`, which EDITS cannot reach.

WP-07:
- **BD-230 phase byte above 4**: answered by B3D-WP-02a-01's §12 binary rule, "Unknown versions and short,
  trailing or noncanonical bytes refuse 218" (plan_now2:2433), with B3D-WP-07a-20's closed set 0–4. ROUTE adds the
  test `same_date_rank_phase_5_refuses_218` to BD-230.
- **BD-238's reversed test**: answered by B3D-WP-07a-36, which lets a new uncited row pass. The rename is intended.
- **WP-07b item 3, bet outcomes as docs/adr/<BET>.md**: answered by B3D-WP-06b-01.
- **WP-07b item 4, who registers the M2 PX-01 and POSCTL-01 runs**: answered by B3D-LEAD-09 with
  `gate_beads.tsv`, which names BD-262 as the M2 run bead of both. ROUTE confirms the reading on BD-262.
- **WP-07b item 8, BD-732's scope**: this is B3D-WP-07a-85, drafted below.
- **WP-07b item 9 (BD-264's goal)**: answered by B3D-WP-07b-15.
- **WP-07b item 10 (BD-269 and BD-187)**: answered by B3D-WP-05b-19.
- **WP-07b item 11 (money for BD-260 and BD-261)**: B3D-WP-08-82's owner action, already recorded on both beads.
- B3D-WP-07b-13 and -16 stay with the owner by the lead's ruling; they are not drafted here.

## Plan+beads items, ranked by beads unblocked

| Rank | Request | Part | Beads that change or lose a flag |
|---:|---|---|---|
| 1 | B3D-WP-04-106 `stand_footprint` | P3A §13.4 | 7: BD-132, BD-127, BD-121, BD-130, BD-137, BD-140, BD-181 |
| 2 | B3D-WP-07b-101 unarmed gym kills | P6_lead §36.1 | 5: BD-255, BD-265, BD-266, BD-349, BD-348 |
| 3 | B3D-WP-04-103 `harvest_unit_class` | P3A §13.4 | 4: BD-132, BD-126, BD-149, BD-350 |
| 4 | B3D-WP-04-104 positional_accuracy_mm | P3A §13.7 | 4: BD-130, BD-137, BD-138, BD-127 |
| 5 | B3D-WP-07a-86 planted.toml spellings | P4 §27.13 | 4: BD-244, BD-253, BD-254, BD-255 |
| 6 | B3D-WP-07a-85 known_answers.toml scope | P4 §27.12 | 2: BD-732, BD-243 |
| 7 | B3D-WP-07a-87 Checkpoint | P4 §27.5 | 2: BD-233, BD-241 |
| 8 | B3D-WP-04-116 MergeStands latency | P3A §13.8 | 2: BD-146, BD-470 |
| 9 | B3D-WP-07a-100 gym-gen | P4 §27.6 | 1: BD-235 |

## Overrides of lane or apply-pass readings

- **err 0** (BD-123, BD-126): the apply pass kept the inclusive class at err 0; the register and plan make it
  Indeterminate (answered above).
- **B3D-WP-04-27's 1984-01-01** is superseded by B3D-WP-04-68's source-window rule (B3D-WP-04-113). MVC-0 gives
  1985-01-01, because LCMS 1984 is A0.
- **B3D-WP-04-87's "BET-LB-1 research runs … under xtask gate record"** is replaced: BET-LB-1 has no gate row, so
  its runs call the ingest bin directly and its outcome takes B3D-WP-06b-01's bet form (B3D-WP-04-112).
- **B3D-WP-04-54's verb rows** gain 526 and exit 6 on compile (B3D-WP-04-115) and 119 on amend (B3D-WP-04-108).
  The fork's dropped test `compile_tool_unpinned_526` comes back.
- **B3D-WP-07a-85**: the lane's (a) is replaced by an array of §36 GateIds. A ka row is consumed by both
  GATE-GYM-KA-01 runs, whose scopes differ, and run scopes are frozen after the manifest.
- **B3D-WP-07a-86**: the lane's (a) adds a key, expected_sha256, to the §27.13 key list.
- Confirmed as written by the apply passes: the Sim Mandate reading (B3D-WP-07a-101), BL-7 on mb-1 (B3D-WP-07a-103)
  and the FS-1 POSCTL reading (B3D-WP-07b-103).

## Lead items

1. **wps.tsv WP-04 summary** (B3D-WP-04-05): line 6 reads "external preprocessing by month 2". Change it to "by
   month 3". P7_lead.md:88 already says month 3, and the beads follow it.
2. **BD-235's done_when** (B3D-WP-07a-100) is 1,212 characters, so this batch cannot patch it under the 800 rule.
   When it is next trimmed, replace "`gym.gen`" with "`gym-gen`". The ROUTE row tells the apply pass in the
   meantime.
3. **Wedge FMT-LBSRC-1 snapping_mm** (B3D-WP-04-105). One value serves three uses: node snapping of shared vertices
   and TIGER/EDW dedup (both B3D-WP-04-71, `tolerances[1]`), and the UnitAccess snap from a HarvestUnit to the
   network (B3D-WP-04-37). They need different sizes. Vertex snapping and dedup want a distance close to the road
   sources' published horizontal accuracy, a few metres at most. The UnitAccess snap wants hundreds of metres,
   because most synthetic stands do not touch a road node; at a few metres most units get RouteGap Unattached, and
   their routes are Unknown (fail-closed, but most of the wedge would have no route).
   - Recommendation: add a fourth tolerance, access_mm, used only by UnitAccess, and set snapping_mm to the road
     sources' published accuracy, rounded up.
   - Cost: LandbaseManifest.tolerances becomes [u32; 4] (plan_now2:2741) and BD-121's golden changes. This must land
     before BD-121 freezes.
   - If one value is kept: snapping_mm = 1,000 (1 m), with the Unattached consequence stated in BD-131's
     Considerations.
4. **Wedge [metric] bounds** (B3D-WP-04-105). These are spherical-approximation figures for the CRSs that reuse
   the wedge values (EPSG:5070 at the wedge and FS-1 latitudes, 31–33.5°N; 3005 at 49.5–50.5°N; 26910 near its
   central meridian):
   - max_scale_anisotropy_ppm. 5070 has |k − 1| of about 3,055–6,927 ppm there, and as an equal-area projection
     its anisotropy is about 2(k − 1): 6,138–13,999 ppm. 3005 is ≤ about 2,600 ppm, and UTM, being conformal, is 0.
     **Recommend 20,000.**
   - max_tile_convergence_var_ddeg. The convergence change across a 30.72 km tile is about 0.19° for 5070, 0.35°
     for 3005 and 0.28° for 26910, that is 1.9, 3.5 and 2.8 ddeg. **Recommend 5.**
   - slope_err_permille. By B3D-WP-04-69, a tile's value is ⌈1000 · 2 · (√3/4) · σ_z / Δ⌉ + ⌈r⌉.
     - At Δ = 10 m, each 0.1 m of published vertical RMSE adds about 8.7‰. At Δ = 30 m it adds about 2.9‰.
     - r is the local-metric residual in ‰. It is at most about 14 here, if bounded by the anisotropy.
     - A bound below the computed value makes the tile's terrain Unknown. A loose bound leaves more units
       Indeterminate near 350, 500 and 700‰.
     - **Recommend 120**, which holds if the 10 m DEM's published RMSE is ≤ 1.1 m: 96 + 14 = 110. Check the
       admitted DEM metadata (BD-101's mirror) before freezing.
5. **README**: no new interface row is needed. BD-417's new edge goes to the M2 exit BD-348, which already depends
   on BD-267. If the lead prefers a direct edge, the row to add would be: BD-267, "§27.15 frozen BET-GYM-4 factorial
   plan (five switches, capital share and bound), re-used by BD-417 (WP-12) at M3 (B3D-WP-07b-18, -104)", and
   PATCHES' BD-348 would change to BD-267.

## Owner action

- **BL-NIPF's single-bidder discount d** (B3D-WP-07a-102). The technical part is decided: the endpoint is
  pv-per-ac, and d is an exact rational on the card row. The value of d sets the size of fs1-value-nipf's "value
  against a typical family owner" contrast.
  - Recommendation: accept d = 1/5 as the labelled ASSUMED value, or name the owner's figure before BD-248 freezes
    the card (M2).
  - BD-248's freeze waits on this. Nothing else does.
- No other item here is owner scope. The wedge values, tolerances, the reinvestment share (a scripted Sim arm) and
  the Sim Mandate's cash cap are gym or Landbase fixture values.

# WP-04H decisions

## B3D-WP-04-100 (bead-only)

Option (a).
- A tagged field (Option, Known or enum) is 1 byte of tag plus the widest arm's payload. A shorter arm's payload is zero-filled. A non-zero pad byte refuses 130 at load, like any other encoding error.
- Known's Unknown arm writes its u8 UnknownWhy and then zero-fills to the Is payload's width.
- Every table key of the version's list is in the root, even with zero rows. An empty table is u16le version, u32le 0 and one terminal u32le offset (0) per variable column. A missing or extra key refuses 130.
- BD-121's golden freezes one short-arm row per tagged field and one empty table.

Reason: Request B3D-WP-04-100 (B3_APPLY_WP-04 item 1). B3D-WP-04-08 makes rows fixed-width and sorted, so every row of a table must have one width, and both producers must write identical bytes for GATE-GEO-03 (plan_now2:3100). A fixed key list keeps an absent table apart from an empty one, the distinction INV-LB-7 needs (plan_now2:2962). 130 is already the load refusal for encoding errors (B3D-WP-04-08, -23).

Beads: BD-121: pad and empty-table layout in the golden; BD-122: load checks pads and the key list (130); BD-130, BD-137: both producers write them (all routed; BD-121's done_when is over 800 characters, so no text is added)
## B3D-WP-04-101 (bead-only)

Option (a).
- The areas and harvest_units rows store AreaGis.class as a u8 tag, 0 Derived and 1 Transferred. The aoa is not stored.
- load(bytes, &expected) fills aoa = derive_key("FMT-LB-1/aoa") over the expected LandbaseId bytes, the same value B3D-WP-04-25 defines, as B3D-WP-04-24 fills FootprintRef.landbase.
- A tag that does not match the manifest's producer (1 for ExternalOracle, 0 for FforestGeo) refuses 134 at load, as -25 already rules for a class mismatch.

Reason: Request B3D-WP-04-101 (B3_APPLY_WP-04 item 2). The areas table is inside the root preimage that defines the LandbaseId (B3D-WP-04-08), so a stored aoa derived from that id is circular. B3D-WP-04-24 solved the same self-reference by filling the field at load from `expected`.

Beads: BD-121: class tag in areas and harvest_units; BD-122: load fills aoa and checks the tag (134); BD-130: writes tag 1; BD-137: writes tag 0; BD-132: area_gis returns the filled class (all routed)
## B3D-WP-04-102 (bead-only)

Option (a). BD-030 builds TerrainThresholds { region, edition, max_slope_permille: [u16; 3] } in fforest-core::data_contract with the other S0 data_contract DTOs. BD-090 (WP-03) uses it and keeps its own checks; BD-123 and BD-126 import it from fforest-core. No edge is added, and the 'Owner input required' note leaves BD-123 and BD-126.

Reason: Request B3D-WP-04-102 (B3_APPLY_WP-04 item 3). §33.4 already places the type in the S0 data_contract (plan_now2:12130), and B3D-WP-04-02 moved EcoUnitCode to BD-030 for the same reason. BD-030 is an ancestor of BD-090, BD-123 and BD-126 (checked on beads.tsv). An edge to the WP-03 exit BD-119 would make no cycle but would hold WP-04's terrain work behind WP-03.

Beads: BD-030: builds TerrainThresholds; BD-090: uses it, never defines it; BD-123, BD-126: import it and drop the owner-input note (all routed)
## B3D-WP-04-103 (plan+beads)

Option (a). The HarvestUnit class is computed at read time and never stored.
- §13.4 LandbaseView gains harvest_unit_class(id: UnitId, w: &WorldKind, t: Option<&TerrainThresholds>) -> Known<TerrainRead> (edit below).
- BD-132 implements it. It takes the unit's stands from harvest_unit, computes the unit's nominal p90 with BD-126's pure harvest_unit_terrain over the union of their coverage, and classifies it with BD-123's terrain_class at the largest slope_err_permille of the tiles the unit touches.
- It returns Unknown(NoEvidence) when the unit is absent, or when any stand's coverage or terrain is Unknown.
- HarvestUnit and UnitRef are unchanged, so no table changes.

Reason: Request B3D-WP-04-103 (B3_APPLY_WP-04 item 4). terrain_class takes a UnitRef, which has no HarvestUnit variant (plan_now2:2745), and HarvestUnit has no terrain field (plan_now2:2782). B3D-WP-04-69 decides terrain at read time so that one artifact serves many editions. A UnitRef variant would change every UnitRef-keyed table.

Beads: BD-132: implements harvest_unit_class; BD-126: harvest_unit_terrain is its pure helper; BD-149: the frozen trait includes it; BD-350 (WP-11): reads it through BD-149 (all routed)

Plan edit: P3A.md (see the EDITS file; the first edit's new text is shown).
```text
fn harvest_unit(&self, id: UnitId) -> Known<HarvestUnit>;
    fn harvest_unit_class(&self, id: UnitId, w: &WorldKind, t: Option<&TerrainThresholds>) -> Known<TerrainRead>;
    // over the unit's stands by terrain_class's rule; Unknown(NoEvidence) if the unit or any stand's coverage
    // or terrain is Unknown; computed at read time, never stored (B3D-WP-04-103)
```
## B3D-WP-04-104 (plan+beads)

Option (a).
- FMT-LBSRC-1 [[source]] gains the optional key positional_accuracy_mm: u32, the source's published horizontal accuracy in mm, rounded up (edit below).
- When the edition sets min_positional_accuracy_mm, stage 7 marks topology Unknown (136) for every unit whose adjacency rows rest on a source that lacks the key or whose value is larger.
- The wedge edition sets no minimum (B3D-WP-04-69), so the wedge compile reads no accuracy.

Reason: Request B3D-WP-04-104 (B3_APPLY_WP-04 item 5). B3D-WP-04-69 compares a declared accuracy that no B3D-WP-04-15 key carries. The key sits beside vertical_rmse_mm in the one file both producers read, and a missing value fails closed.

Beads: BD-130: parser, golden and oracle rule; BD-137: reads it; BD-138: stage-7 rule; BD-127: edition semantics (all routed)

Plan edit: P3A.md (see the EDITS file; the first edit's new text is shown).
```text
# vertical_rmse_mm = <u32>         # dem sources: published vertical RMSE in mm, rounded up (B3D-WP-04-69)
# positional_accuracy_mm = <u32>   # optional: published horizontal accuracy in mm, rounded up (B3D-WP-04-104)
```
## B3D-WP-04-105 (bead-only)

Option (a), with two values left to the lead:
- Path: oracles/landbase/sources/analog-sabinepine-01.toml. BD-139's FS-1 file is oracles/landbase/sources/analog-sabinepine-fs1.toml.
- synthetic = true. The AOI, stands and parcel are synthetic (B3D-WP-04-40), so sim_assumed_fvs_sn_eco_unit is allowed and a real-data gate refuses the corpus (259).
- horizon_start = "2026-01-01T00:00:00Z" (ForestTime 1767225600000000), as FS-2 (B3D-WP-15a-03). LCMS loss years through 2024 (dated 2025-01-01 by B3D-WP-04-68) enter the base compile; the partial 2025 year does not.
- [tolerances] segmentation_mm = 1, the mm ring quantum (B3D-WP-04-75).
- [tolerances] projection_ppm = 400. It is p in B3D-WP-04-25's area bound and -83's route tolerance. FS-1 and FS-2 reuse it (B3D-WP-04-60, -15a-03); Albers EPSG:5070 and 3005 are equal-area, and UTM 26910's worst scale error is k0 = 0.9996, 400 ppm.
- snapping_mm and the three [metric] bounds: lead items (see the .md). BD-131 does not compile until they are pinned.

Reason: Request B3D-WP-04-105 (B3_APPLY_WP-04 item 6). The values follow from accepted entries, except snapping_mm, which serves three uses (vertex snapping, TIGER/EDW dedup and UnitAccess), and the [metric] bounds, which set how much terrain fails closed.

Beads: BD-131: writes the wedge file at that path with these values; BD-139: FS-1 file path (both routed)
## B3D-WP-04-106 (plan+beads)

Option (a).
- §13.4 LandbaseView gains stand_footprint(s: StandId) -> Known<FootprintRef> (edit below).
- The compile writes one ExactFaces footprints row per Stand, keyed by the B3D-WP-04-24 atoms digest of the stand's coverage atoms, so footprint_atoms resolves the returned FootprintRef. Both producers write them through BD-127's stage.
- A stand without coverage is Unknown(NoEvidence). A SplitStand amendment writes rows for the new stands.
- BD-181 (WP-05) reads a whole-stand OpeningEvent footprint through it; BD-181 reaches BD-132 through the WP-04 exit BD-149.

Reason: Request B3D-WP-04-106 (B3_APPLY_WP-04 item 7). The frozen method set has no stand footprint (plan_now2:2789-2805). Building it in BD-181 would copy -24's digest preimage into WP-05, and footprint_atoms could not resolve a footprint that has no row.

Beads: BD-132: stand_footprint; BD-127: per-Stand footprints rows; BD-121: golden includes them; BD-130, BD-137: write them; BD-140: SplitStand writes new rows; BD-181 (WP-05): reads it (all routed)

Plan edit: P3A.md (see the EDITS file; the first edit's new text is shown).
```text
fn stand_footprint(&self, s: StandId) -> Known<FootprintRef>; // its ExactFaces footprints row;
    // Unknown(NoEvidence) for a stand without coverage (B3D-WP-04-106)
    fn stand_site(&self, s: StandId) -> Known<StandSite>;
```
## B3D-WP-04-107 (bead-only)

Option (a). fforest-ingest landbase compile with --producer fforest-geo and a --base whose producer is ExternalOracle refuses 110 UsageError (exit 2) before reading any input. `what` names the base's producer; the fix is to drop --base for a fresh compile, or to pass the base's producer. Test `geo_recompile_of_oracle_base_refuses_110`.

Reason: Request B3D-WP-04-107 (B3_APPLY_WP-04 item 10). B3D-WP-04-50 refuses the combination but names no code. It is a flag error, which is 110's case (plan_now2:15546), and 159 was P3A's last free code (B3D-WP-04-87).

Beads: BD-137: the check and test; BD-130: the leaf's flag parsing (both routed)
## B3D-WP-04-108 (bead-only)

Option (a).
- A touched TileId with no promoted replacement tables refuses 267 MissingRegisteredArtifact (exit 8), as B3D-WP-04-47 rules for an absent or unpromoted id.
- Replacement tables built from another base LandbaseId, or by a producer other than the base's, refuse 119 LandbaseVersionMismatch (exit 3, G-LB).
- BD-141 adds 119 to the amend row's refusals (exit 3 is already listed). Tests `splice_missing_tile_tables_267` and `splice_foreign_tables_119`.

Reason: Request B3D-WP-04-108 (B3_APPLY_WP-04 item 12). 267 already means an absent registered artifact (plan_now2:12298) and 119 Landbase ids mixed without a map (plan_now2:15554); INV-LB-8 forbids mixing producers. No new code is needed.

Beads: BD-140: both refusals and tests; BD-141: 119 in the amend row (both routed)
## B3D-WP-04-109 (bead-only)

Option (a).
- recipe.toml keeps timeout_s = 14,400 as the default (B3D-WP-04-42).
- It gains optional [[run]] rows: sources (the repo path of an FMT-LBSRC-1 file) and timeout_s (u32). A run whose --sources path matches a row uses that row's timeout; any other run uses the default.
- BD-139 adds the FS-1 row with timeout_s = 144,000 (14,400 × 100,000 ac ÷ 10,000 ac). A timeout is still 553.

Reason: Request B3D-WP-04-109 (B3_APPLY_WP-04 item 11). The FS-1 AOI is 100,000 ac (B3D-WP-04-60), 4–10 times the wedge, so the wedge cap would turn a correct FS-1 run into a 553. A global rise would let a hung wedge run hold a host for 40 hours.

Beads: BD-130: the [[run]] schema and lookup; BD-139: the FS-1 row (both routed)
## B3D-WP-04-110 (bead-only)

Option (a). BD-137 writes fforest-geo's stage-1 admit receipt row after it reads the FMT-LBSRC-1 file and checks corpus membership (258): inputs = the sorted FMT-CAS-1 roots of the admitted source bytes, outputs = [], counts = [("sources_admitted", n)], tolerances copied from the manifest (B3D-WP-04-61's fields).

Reason: Request B3D-WP-04-110 (B3_APPLY_WP-04 item 11). B3D-WP-04-61 assigns every fforest-geo stage row except stage 1. BD-137 already reads the sources file (B3D-WP-04-15) and writes stages 5 and 10.

Beads: BD-137: writes the admit row (routed)
## B3D-WP-04-111 (bead-only)

Option (a).
- 10⁴ points uniform in (lon, lat) over the area of use of the EPSG:4269 registries/crs.toml row, from SeedRoot 'GATE-GEO-02/v1' with stream "EPSG:1188".
- Forward (4269 → 4326) and inverse (4326 → 4269) errors are both GRS80 ECEF chord distances at zero height, each ≤ 1 mm; the round trip is ≤ 1 µm.
- The oracle is a PROJ FMT-ORACLE-1 fixture captured once at B3D-WP-04-18's PROJ pin.

Reason: Request B3D-WP-04-111 (B3_APPLY_WP-04 item 13). §13.8 requires EPSG:1188 forward and inverse within 1 mm (plan_now2:3096). It is B3D-WP-04-81's form with the projected-distance metric replaced, because both sides of a datum operation are geographic.

Beads: BD-143: point set, metric and fixture (routed; done_when unchanged)
## B3D-WP-04-112 (bead-only)

Option (a).
- A gate with no M2-scope record at month 9 counts as Pending in B3D-WP-04-86's order, so the outcome is BlockedByData unless another record is Fail.
- A NotApplicable record cannot exist: none of the four runs predeclares applicability, so the recorder refuses 240 (B3D-WP-00-12).
- BET-LB-1 has no gates.toml row (B3D-WP-06b-01). BD-146 runs its replay through the ingest bin directly, not under xtask gate record, and its outputs stay in staging. It writes a P-8 evidence object in CAS (amendment counts, per-tile latency, the hosts.toml HostId) and files docs/adr/BET-LB-1.md citing it. This replaces B3D-WP-04-87's 'under xtask gate record' for BET-LB-1 runs; re-entry runs stay gate runs.

Reason: Request B3D-WP-04-112 (B3_APPLY_WP-04 item 14). Counting a missing run as Fail would relabel it, which §37 forbids (B3D-WP-04-86's reason). §36.1 files a bet's outcome as docs/adr/<ID>.md (plan_now2:13078-13090).

Beads: BD-146: missing-record and NotApplicable rules, BET-LB-1 run form and ADR (routed; done_when at 786 characters, so no text is added)
## B3D-WP-04-113 (bead-only)

Option (a). B3D-WP-04-68 supersedes B3D-WP-04-27's literal date.
- openings_known_from is 00:00 UTC on 1 January of the earliest complete year the admitted event sources cover. Where owner records cover the unit from an earlier date, it is that earlier date (-27 kept).
- MVC-0 gives 1985-01-01T00:00:00Z (ForestTime 473385600000000): LCMS v2025-11's 1984 cells are A0, so 1985 is its first complete year.
- BD-123's done_when is patched (below), which also brings it under 800 characters.

Reason: Request B3D-WP-04-113 (B3_APPLY_WP-04 item 16). -68 is the source-driven rule (plan_now2:3143, OPEN-LB-4), and LCMS 1984 is A0 (plan_now2:6614). A 1984 start would claim a year of history the record lacks.

Beads: BD-123: done_when patch; BD-138, BD-130: compute it by this rule; BD-127: fills the knownness table (routed)
## B3D-WP-04-114 (bead-only)

Option (a).
- B3D-WP-04-75's byte equality applies to SplitStand, AddTerrainTile and ReplaceSource, whose replacement tables are canonical recompiles of the touched tiles.
- RefineFace keeps B3D-WP-04-23's numbering. Its test checks that the spliced tables equal a fresh compile after canonical renumbering through the AmendmentFaceMap.
- The two LandbaseIds differ by design. GATE-GEO-03 compares fresh compiles only.

Reason: Request B3D-WP-04-114 (B3_APPLY_WP-04 item 17). Canonical renumbering on RefineFace would break the parent-to-children map that -23 keeps stable.

Beads: BD-140: splits its equality test by op (routed)
## B3D-WP-04-115 (bead-only)

Option (a). BD-141's compile row adds 526 OracleToolUnpinned to its refusals and exit 6 to its exits, and restores the test `compile_tool_unpinned_526`. The leaf raises 526 when a FF-ORA-GDAL or FF-ORA-PROJ pin differs (B3D-WP-04-18), before the recipe runs. 553 stays for subprocess failures (B3D-WP-04-42).

Reason: Request B3D-WP-04-115 (B3_APPLY_WP-04 item 18). 526's row is the Oracle-tool pin refusal (plan_now2:11159), and -42 keeps 553 for real subprocess failures, so an unpinned tool is not a 553.

Beads: BD-141: compile row and test; BD-130: the pin check raises 526 (both routed)
## B3D-WP-04-116 (plan+beads)

Option (a). MergeStands still counts toward BET-LB-1's rate (B3D-WP-04-88). Its latency term is the in-process amend and reseal (B3D-WP-04-50), stated in §13.8 (edit below).

Reason: Request B3D-WP-04-116 (B3_APPLY_WP-04 item 19). -88's count is kept, so the falsifier is unchanged, and the latency measures what the op does (plan_now2:3127).

Beads: BD-146: times MergeStands as amend and reseal; BD-470 (WP-15): same reading at M3 (both routed)

Plan edit: P3A.md (see the EDITS file; the first edit's new text is shown).
```text
latency = max
  wall-clock per-tile recompile (for `MergeStands`, its in-process amend) and reseal on the registered build
  host. *Falsifier:* >1 amendment per simulated year per 10,000 ac, or >60 s per tile [TARGET]. *Fallback:*
  incremental per-tile recompilation behind the same `LandbaseId` supersession rule.
```

# WP-07H decisions

## B3D-WP-07a-85 (plan+beads)

Not the lane's (a) as written: a row cannot carry one run scope. ka-1a…ka-12 are consumed by both GATE-GYM-KA-01 runs (scopes x86_64-linux and aarch64-darwin), and the rows are frozen before any run bead freezes its scope string (B3D-LEAD-09). The checkable form is the gate id:
- `scope` is required on every row: a non-empty, sorted, duplicate-free array of §36 GateIds whose records may cite the row, e.g. ["GATE-GYM-KA-01"] for ka-1a, ["GATE-GYM-BASE-01"] for base-01-mdp (edit below).
- BD-243's xtask check-ka refuses 218 for a missing, empty, unsorted or malformed scope. It also scans the committed FMT-GATEREC-1 records: a record whose `inputs` hold a row digest while its `gate` is not in that row's scope refuses 218. A record that cites only the manifest digest is checked for manifest equality, not per row.
- The carry basis, units, money basis, discount convention and target class stay in each row's derivation and fixture bytes, where the apply pass put them.
- A row that later needs another gate appends a revision (B3D-WP-07a-03's supersedes rule).

Reason: Request B3D-WP-07a-85 (REQUESTS_WP-07-FIX). The record has one `scope` string and the gate id (plan_now2:13005-13006), and KA-01 files two records with different scopes (B3D-WP-07a-62). GateIds are fixed by §36 before BD-732 freezes the manifest, so they can be written at freeze time and checked later. Free text (b) cannot be checked, and dropping the key (c) contradicts BD-732's done_when.

Beads: BD-732: writes scope on every row and drops the OPEN-B3 note; BD-243: check-ka scope checks and record scan (both routed; BD-732's done_when already lists scope)

Plan edit: P4.md (see the EDITS file; the first edit's new text is shown).
```text
scope = ["GATE-GYM-KA-01"]           # sorted §36 GateIds whose records may cite the row (B3D-WP-07a-85);
                                     # check-ka: a record of another gate whose inputs hold this row digest, 218
```
## B3D-WP-07a-86 (plan+beads)

The lane's (a) (edits below):
- revision: u32 from 1; a fix appends the next.
- input_sha256: 64 lowercase hex characters.
- expected: the repo-relative path of the expected-outcome bytes. A new key, expected_sha256, holds their SHA-256 as 64 lowercase hex; a mismatch refuses 218. For a mechanism row the bytes are the expected P-8 refusal or record.
- tolerance: a decimal string read as an exact rational multiplier of the paired SE ("0" for a deterministic scorer). A non-decimal string refuses 218.
- seeds: on foil rows only, an array of exactly 20 u64 integers; on px and nc rows the key is absent. A wrong count or a seeds key on another kind refuses 218.
- The §27.13 key list gains expected_sha256.

Reason: Request B3D-WP-07a-86 (REQUESTS_WP-07-FIX). The spellings mirror FMT-KA-1's accepted ones (B3D-WP-07a-03) and keep expected bytes hashed like every other fixture. A decimal string avoids float parsing in a §30.6 file. GATE-GYM-FOIL-01 scores foils on the registered seeds only (plan_now2:9546).

Beads: BD-244: writes the spellings and drops the OPEN-B3 note; BD-253, BD-254, BD-255: read them (all routed)

Plan edit: P4.md (see the EDITS file; the first edit's new text is shown).
```text
BD-244: id, revision, kind `px`|`nc`|`foil`,
milestone, class `statistical`|`mechanism`, input_sha256, defeat, expected, expected_sha256, tolerance, seeds;
```
## B3D-WP-07a-87 (plan+beads)

The lane's (a). §27.5's FMT-GYMTRACE-1 fence gains (edit below):
pub struct Checkpoint { version: u16, epoch: DecisionEpoch, world_state: Digest32, controller_state: Digest32, pending_reservations: Vec<ReservationId>, open_obligations: Vec<ObligationRef>, trace_root: Digest32 }
- world_state is the FMT-CAS-1 root of the env's §12 world-state bytes. controller_state is the root of the interpreter's slot values, or of a native controller's own §12 state bytes.
- The checkpoint's digest is derive_key("FMT-GYMTRACE-1/checkpoint") over its §12 bytes. version is 1.
- Restore stays discovery-only: an evaluation env refuses checkpoint and restore with 622.

Reason: Request B3D-WP-07a-87 (REQUESTS_WP-07-FIX). §27.5 lists the checkpoint's contents (plan_now2:8822-8828) and StepView fixes the reservation and obligation types (plan_now2:8753-8754). CAS digests keep a checkpoint small and comparable, and no evaluation path reads them.

Beads: BD-233: builds Checkpoint and its digest; BD-241: tile-boundary checkpoints still record only replicate ids, drop the OPEN-B3 note (both routed)

Plan edit: P4.md (see the EDITS file; the first edit's new text is shown).
```text
pub enum GymObligationState { Open, Satisfied, Breached }
// FMT-GYMTRACE-1/checkpoint (B3D-WP-07a-87): §12 bytes, digest derive_key("FMT-GYMTRACE-1/checkpoint");
// world_state and controller_state are FMT-CAS-1 roots of the env's §12 world-state bytes and of the controller
// state (interpreter slot values, or a native controller's own §12 bytes). Restore is discovery-only (622).
pub struct Checkpoint { version: u16, epoch: DecisionEpoch, world_state: Digest32, controller_state: Digest32,
    pending_reservations: Vec<ReservationId>, open_obligations: Vec<ObligationRef>, trace_root: Digest32 }
```
## B3D-WP-07a-100 (plan+beads)

Option (a). The KernelRow is `gym-gen`, in §27.6 (edit below) and in BD-235. BD-066's slug check is unchanged.

Reason: Request B3D-WP-07a-100. KernelRow ids are Slugs (plan_now2:2238-2239), and the Slug grammar has no dot (plan_now2:2474). Every registry shares that grammar.

Beads: BD-235: adds the gym-gen KernelRow (routed; its done_when is 1,212 characters, so the `gym.gen` in it is a lead hand edit, listed in the .md)

Plan edit: P4.md (see the EDITS file; the first edit's new text is shown).
```text
`kernel` from the `gym-gen`
```
## B3D-WP-07a-101 (bead-only)

Option (a), confirming the apply pass's reading.
- A Sim Mandate is an episode-scoped fixture that the task's episode declares and the Sim harness holds. It is a MandateId (BD-303) plus the bounds BD-231's Authority check reads: the allowed TierActionKind set, the stand set (empty means every stand of the episode's ownership) and an episode cash cap in Money.
- An action outside the bounds refuses 305 (exit 7). With no Sim Mandate declared, the check passes (BD-231).
- It authorizes no release. Sim's release paths stay Token/Dual plus EpisodeRelease (B3D-WP-07a-53).
- It is neither FMT-MANDATE-1 nor the S0 Mandate, which BD-390 builds at M2 (B3D-WP-07a-51). Sim keeps its fixture at M2.
- BET-GYM-4's capital arm is bounded by this cash cap (B3D-WP-07b-104).

Reason: Request B3D-WP-07a-101. Waiting for BD-390 would leave the M1 305 path untestable, and the fixture changes neither -51's owner nor -53's release paths. The S0 Mandate's fields (plan_now2:9846) include classes and a budget, so the Sim bounds are a subset of the same ideas.

Beads: BD-246: the fixture form, drop the flag; BD-231: the Authority check reads these bounds; BD-267: capital cap (all routed)
## B3D-WP-07a-102 (bead-only)

Option (a), with the discount value under Owner action.
- fs1-value-nipf's endpoint is pv-per-ac (§27.9 S, $/ac PV), as mb-confirm's.
- BL-NIPF's single bid is the harness reference price × (1 − d). d is an exact rational on the BL-NIPF card row, ASSUMED d = 1/5 and labelled, until the gym lead replaces it before BD-248 freezes the card.

Reason: Request B3D-WP-07a-102. One endpoint keeps the task comparable with mb-confirm, and an ASSUMED labelled card is OPEN-GYM-15's fail-closed default (plan_now2:9635). The value of d sizes the 'value against a typical family owner' contrast (plan_now2:9032-9033), so the owner is asked to confirm it.

Beads: BD-248: endpoint, card field d, ASSUMED value and label; drop the flag (routed)
## B3D-WP-07a-103 (bead-only)

Option (a).
- A known-answer world is one whose WorldSpec inputs are all rows (kind ka or ka-input) of the FMT-KA-1 manifest that the run cites. mb-1 is one, because B3D-WP-07a-02 freezes its inputs as ka-input rows.
- BL-7 runs on mb-1 inside the harness only as KILL-GYM-1's numerator. It runs on mb-confirm's CorrectlySpecified worlds with the same CRN pairs as BL-4 and BL-6, and it enters no test, receipt or comparator.
- 617 still refuses BL-7 on any world with a non-manifest input. BD-238's 617 test uses this definition.

Reason: Request B3D-WP-07a-103. §27.8 limits BL-7 to known-answer worlds as a regret diagnostic, never a comparator (plan_now2:9028), and KILL-GYM-1 needs its value in every adopted task (plan_now2:9589). Measuring it on KA-1a…KA-12 only would test worlds that no task adopts.

Beads: BD-250: KA-world definition and BL-7 numerator, drop the flag; BD-238: the 617 test (both routed)
## B3D-WP-07b-100 (bead-only)

Option (a). BD-255 depends+ BD-256. FAM-01's cases use the n of BD-256's GATE-GYM-POWER-01 record. The edge is inside WP-07 and makes no cycle (checked on beads.tsv).

Reason: Request B3D-WP-07b-100. POWER-01 runs before campaign 1 (plan_now2:9548), and a second computation of n could disagree with its record.

Beads: BD-255: depends+ BD-256 (PATCHES_WP-07H), reads n from BD-256's record (routed)
## B3D-WP-07b-101 (plan+beads)

Option (a). §36.1's unarmed-kill list gains KILL-GYM-4, KILL-GYM-6 and the M2 leg of KILL-GYM-FAM (edit below).
- BD-255 writes the KILL-GYM-6 KillAssessment and decision entry; BD-265 those of KILL-GYM-4; BD-266 those of KILL-GYM-FAM's M2 leg. Each takes the B3D-WP-06b-01 form, under docs/delivery/kills/<KILL>/ and docs/delivery/decisions/.
- KILL-GYM-FAM's M1 leg stays armed by GATE-GYM-FAM-01, in that record's dispositions.
- BD-349 binds the KILL-GYM-4 and KILL-GYM-6 assessments; BD-348 binds the KILL-GYM-FAM M2 assessment. Both closers already reach those beads.
- BD-265 and BD-266 close output= on their entries; BD-255 closes gate=.

Reason: Request B3D-WP-07b-101. B3D-WP-06b-01 defines an unarmed kill as one that no registered run arms at a §37 milestone (plan_now2:13078). GATE-GYM-FAM-01 arms only KILL-GYM-FAM at M1, and no gate arms KILL-GYM-4 or KILL-GYM-6. New gate rows would add ids that §36 lacks.

Beads: BD-255, BD-265, BD-266: write the assessments; BD-349, BD-348: bind them (all routed)

Plan edit: P6_lead.md (see the EDITS file; the first edit's new text is shown).
```text
KILL-SUB-CLOSURES, the M1 KILL-GROW-COST check, KILL-GYM-4,
KILL-GYM-6 and the M2 leg of KILL-GYM-FAM) gets no
```
## B3D-WP-07b-102 (bead-only)

Option (a).
- For each lane chosen by B3D-WP-08-86, BD-261 writes one CalCampaignResult (FMT-CALPLAN-1/result, kind Null) as an FMT-CAS-1 object. Its rows are that lane's regenerated pairs.
- BD-261's GATE-CAL-02 measurement document lists the (lane StudyRecord digest, object digest) pairs. BD-295 reads the objects by digest, and its KillAssessment support lists them.
- On every Null row, foil is empty, because the suite runs on the stack only (B3D-WP-07b-09). A non-empty foil on a Null row refuses 218 when BD-294 or BD-295 loads it.

Reason: Request B3D-WP-07b-102. CalCampaignResult already holds Null rows (plan_now2:1893-1898), so no FMT id is needed, and the measurement document is where the recorder hashes run outputs.

Beads: BD-261: the objects and their listing; BD-294, BD-295: read them and check foil (all routed)
## B3D-WP-07b-103 (bead-only)

Option (a), confirming the apply pass's reading.
- The FS-1 POSCTL law is B3D-WP-07a-60's construction on FS-1: BD-247's frozen lattice rule applied to the FS-1 world's exogenous drivers, with exact rational masses; candidate BL-5 plus the per-condition rider; J and comparators from fs1-px; n and witness from the power register at the FS-1 support.
- BD-262 commits the enumerated law as an FMT-CAS-1 object. Each fs1-posctl-01…-20 row cites its digest, and the rows are registered before the first M2 POSCTL campaign.

Reason: Request B3D-WP-07b-103. B3D-WP-07b-12 re-uses BD-247's design on the FS-1 rows but does not state the law. Committing it before registration keeps the positive control prospective (plan_now2:9535-9542).

Beads: BD-262: FS-1 law, commit and citation; drop the flag (routed)
## B3D-WP-07b-104 (bead-only)

Option (a): ASSUMED gym-fixture values, frozen in BD-267's factorial plan before M2 data.
- Share: 1/4 of each annual epoch's positive net cash after obligations is reinvested. It is spent on §15.4 silviculture actions in the order BD-267 freezes; the remainder is paid out.
- Bound: the Sim Mandate's episode cash cap (B3D-WP-07a-101). Spending stops at the cap.
- The gym lead may replace both values before the freeze.
- BD-417 re-uses the frozen values at M3 (B3D-WP-07b-18) but does not reach BD-267. Add BD-417 depends+ BD-348, the M2 exit, which already depends on BD-267. The edge targets an exit bead and makes no cycle (checked).

Reason: Request B3D-WP-07b-104. The share is a scripted Sim arm, not owner money (§27.15, plan_now2:9371-9374). B3D-WP-07b-18 makes BD-417 re-use the factorial, so BD-417 must reach its frozen plan. BD-267 is not an interface bead, so the edge goes to the M2 exit.

Beads: BD-267: share, bound and payout; BD-417 (WP-12): depends+ BD-348 (PATCHES_WP-07H), re-uses them; BD-246: the cash cap (routed)

## Verification

```text
$ python3 -I planning/tools/apply_b3_batch.py --batch WP-04H --drafts …/DRAFT_WP-04H.tsv \
      --edits …/EDITS_WP-04H.tsv --patches …/PATCHES_WP-04H.tsv
apply_b3_batch: batch=WP-04H edits=5 parts=1 patches=1 register+=17 mode=dry
$ python3 -I planning/tools/apply_b3_batch.py --batch WP-07H --drafts …/DRAFT_WP-07H.tsv \
      --edits …/EDITS_WP-07H.tsv --patches …/PATCHES_WP-07H.tsv
apply_b3_batch: batch=WP-07H edits=10 parts=2 patches=2 register+=12 mode=dry
$ python3 -I planning/tools/b3_decisions.py
b3_decisions: requests=1237 … bad_rows=12
check_types (assembled plan + these edits): undefined=0 before and after
```

The two batches touch different parts (WP-04H: P3A; WP-07H: P4 and P6_lead), so they apply in either order.
Scratch: `$BUILD_SSD/tmp/brconv/decider/WP-04H/` (tools/, plan_now2.md, plan_sim.md, backup_requests/).
