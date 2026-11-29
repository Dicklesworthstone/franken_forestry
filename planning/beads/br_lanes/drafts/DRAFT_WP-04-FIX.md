# B3 batch WP-04-FIX (WP-04 verify_all fixes)

5 rows, 5 edits, 8 patches, 19 routes. Apply files: EDITS/PATCHES/ROUTE_WP-04-FIX.tsv.

New requests filed in B3_DECISIONS_WP-04.tsv: B3D-WP-04-96, B3D-WP-04-97, B3D-WP-04-98, B3D-WP-04-99 (unstated details, not invented).

## B3D-WP-04-91 (plan+beads)

Defines the five names in the §13.4 fforest-landbase block, each from its decision only (edit below):
- `Knownness { terrain, openings, topology: Known<()>, openings_known_from: ForestTime }` (B3D-WP-04-27).
- `AreaGis { area, bound: ExactQty (m², scale 4), class: EvidenceClass }` (B3D-WP-04-25).
- `RouteRead { Claim(RouteClaim), Gap(RouteGap) }` (B3D-WP-04-13), with `RouteGap { unit, node, season, reason }` (B3D-WP-04-38).
  - The field types are those of the RouteClaim it stands in for: UnitId, MarketNodeId and SeasonMask.
  - The four reasons Closed, Unattached, NoPath and MixedBasis form the enum `RouteGapReason`.
  - The trait's trailing `// RouteRead { Claim, Gap }` comment is dropped as redundant.
- `EcoCrosswalk` holds `EcoCrosswalkRow`s (B3D-WP-04-33).
  - An EcoCrosswalkRow is one `registries/ecounit_crosswalk.toml` `[[row]]`: symbol (EcoUnitCode), fvs_sn (FvsSnEcoUnit), source (String), admitted (bool) and evidence (String).
  - The struct's first-line comment names the registry, so it is also the registry's schema.
  - The comment states `parse(bytes)` and the `fvs_sn` lookup.
  - BD-126 owns the registry, and its title now names it.
- `LandbaseSummary` has B3D-WP-04-16's eight fields, with `UnknownTally { terrain, openings, topology: u32 }`.
  - It sits in fforest-landbase, as -16 says, so P2's Data comment now points to §13.4.
  - LandbaseRow's fields are unstated, so it is a placeholder struct whose comment carries -16's typed-values rule.
Open requests (not decided here): B3D-WP-04-96 (the spelling of the crosswalk's source and evidence); B3D-WP-04-97 (LandbaseRow's fields).
(Plan: 3 edits; all are in EDITS, applied in file order.)

Reason: check_types (verify_wp04/types.md): AreaGis, EcoCrosswalk, Knownness and RouteRead (§13.4) and LandbaseSummary (§11.4) were used in code but never defined. check_ownership: registries/ecounit_crosswalk.toml had prose only and no owner title.

Beads: BD-126: title names registries/ecounit_crosswalk.toml (lead_patches title); BD-121, BD-122, BD-127, BD-128, BD-132, BD-303 (WP-09): the types they build or read are now defined (routed, no text change)

Requests (unstated, not invented):

- B3D-WP-04-96: registries/ecounit_crosswalk.toml rows carry `source` (the sn/dgf.f line range at 5315d09e) and `evidence` (reviewer and date) (B3D-WP-04-33); §13.4 types both only as String. How are they spelled, and what does evidence hold while admitted = false? Recommended (a).
- B3D-WP-04-97: B3D-WP-04-16 says a LandbaseRow carries only typed values (ids, Known tags, ExactQty with its unit, and area_gis as a ClaimCard where a claim is minted) but gives no fields, so §13.4 defines it as a placeholder struct. What are its variants or fields for each inspect --layer (coverage, terrain, adjacency, openings, routes), and which row carries the area_gis ClaimCard? Recommended (a).

## B3D-WP-04-92 (bead-only)

The four candidate edges, each settled by its decision:
- BD-108 → FMT-LB-1 (BD-121): respelled, with no edge.
  - B3D-WP-04-45 has `data corpus build` compile nothing. It only lists promoted Landbase roots (Digest32 values taken from promotion receipts) and never decodes FMT-LB-1, so it needs no FMT-LB-1 code.
  - An edge is also barred. BD-121 is neither an exit nor a README interface bead, and BD-108 → BD-149 (the WP-04 exit) would cycle, because BD-149 reaches BD-131, BD-117 and then BD-108.
  - BD-108's sentence now says "promoted Landbase roots", as -45 does.
  - If the lead prefers to keep the format id, the alternative is an ancestry_allow.tsv row like BD-117's (a lead action).
- BD-121 → FMT-CAS-1 (BD-061): `BD-121 depends+ BD-061`. B3D-WP-04-08 makes each table digest an FMT-CAS-1 root. BD-061 (WP-02, M0) is a README interface bead, and BD-121 is M0.
- BD-135 → FMT-LBSRC-1 (BD-130): `BD-135 depends+ BD-130`. B3D-WP-04-15 makes BD-130 the format's owner (parser and golden), and BD-135 reads the `[[source]]` key `drop_zm` (B3D-WP-04-67). Both beads are in WP-04, and BD-135 (M1) may wait on BD-130 (M0).
- BD-136 → FMT-LB-1 (BD-121): `BD-136 depends+ BD-121`. BD-136 writes the FMT-LB-1 `transforms` rows (B3D-WP-04-64). Both beads are in WP-04, and BD-136 is M1.
Checks: no added edge makes a cycle (none of BD-061, BD-130 or BD-121 reaches its new child), and cp.py shows no chain change (M0 41, M1 64, M2 78, M3 84, M4 94 work beads).

Reason: check_ancestry (verify_wp04/anc.md): 4 candidate missing edges (BD-108, BD-121, BD-135, BD-136).

Beads: BD-108 (WP-03): done_when respelled (lead_patches done_when); BD-121 depends+ BD-061; BD-135 depends+ BD-130; BD-136 depends+ BD-121

## B3D-WP-04-93 (bead-only)

The 135, 136 and 138 fix_cmd templates move from BD-122 to BD-141, the bead that registers `landbase amend`. This changes only who writes them, which amends B3D-WP-04-09.
- Below M1, each of the three rows renders fix_cmd null with the §13.6 hint (B3D-WP-01a-14, B3D-WP-04-06). So an M0 refusals.toml that carries the templates gains nothing, and its verbs.toml has no amend row for them to resolve against.
- BD-122 (M0) now completes the eight rows with a null fix_cmd and the hint.
- BD-141 (M1) writes the templates when it registers amend: 135 `fforest landbase amend <current-id> --ops {ops}`, and 136 and 138 `fforest landbase amend <id> --ops {ops}`.
- Renders are unchanged at both milestones. BD-122's other fields (retryable, retry_after_s, docs) stay with it.
- The other option, moving amend's registration to M0, would contradict B3D-WP-04-06 (no `fforest landbase` verb at M0).
- BD-141 already reaches BD-122.

Reason: check_ownership (verify_wp04/ownership.md): `landbase amend` is registered by BD-141 (M1) but named first by BD-122 (M0), which BD-141 does not precede (verb.late, verb.order).

Beads: BD-122: fix_cmd left null below M1 (lead_patches done_when); BD-141: writes the three amend templates (lead_patches done_when)

## B3D-WP-04-94 (plan+beads)

BD-136 owns FMT-CRS-1 (B3D-WP-04-62), and its title now names it and `registries/crs.toml`. No other bead names FMT-CRS-1, so the title adds no ancestry candidate.
The schema is a §30.6 TOML fence after the §13.4 CRS bullet, built only from B3D-WP-04-62 and -65:
- the header `epsg_version` and `epsg_sha256`;
- `[[crs]]` with code, kind, name, datum, prime_meridian, ellipsoid_a, ellipsoid_inv_f, method, axis_order, area_of_use, units and epoch;
- `[[crs.param]]` with code, name, value and uom;
- `[[operation]]` with code, source, target, method, accuracy_m and reversible, plus `[[operation.param]]`;
- the 218 and 132 refusals.
The keys whose value spelling -62 leaves open are shown commented out, as in the schedule.toml fence. They are datum, prime_meridian, method, uom, source, target, units and reversible. The keys of `[[operation.param]]` are also open.
Open requests (not decided here): B3D-WP-04-98.

Reason: check_ownership (verify_wp04/ownership.md): registries/crs.toml (FMT-CRS-1) had no fenced schema and no owner title.

Beads: BD-136: title names FMT-CRS-1 and registries/crs.toml (lead_patches title)

Requests (unstated, not invented):

- B3D-WP-04-98: B3D-WP-04-62 names the registries/crs.toml keys but not how some values are spelled: (1) the EPSG codes in [[crs]] datum, prime_meridian and method, [[crs.param]] code and uom, and [[operation]] source, target and method; (2) `units` on horizontal rows (-65 spells vertical rows 'm'); (3) the type of `reversible`; (4) the keys of [[operation.param]]. Recommended (a).

## B3D-WP-04-95 (plan+beads)

FMT-LBSRC-1's schema is a §30.6 TOML fence in §13.7, its H.2 section, after the five verbs. It holds only the keys of B3D-WP-04-15 and of the rows -15 cites:
- the top-level keys: version = 1, corpus, synthetic, horizon_start and sim_assumed_fvs_sn_eco_unit (-33);
- `[grid]` and `[grid.vertical_ref]` (-65);
- `[tolerances]` and `[metric]` (-69);
- `[[source]]`, with the twelve roles, off_property, drop_zm (-67), vertical_rmse_mm (-69) and the dotted vertical_ref keys (-65);
- `[[road_class]]` (-71), `[[edition]]` (-39) and `[[market_node]]` (-37);
- the 527, 258 and 218 refusals.
Types come from the manifest fields each key fills: LandbaseManifest, VerticalRef, LocalMetricSpec, Vintage, TileId and CellId. Values with no stated example are commented out with their type. The examples are stated values: EPSG:5070, cell_m 30, tile_cells 1024, origin [0, 0] and the TIGER S1100 → Paved, 4095 crosswalk row.
The `[[edition]]` example is the §16.4 wedge edition's topology part (id, gap_mm 91440, corner_contact, counted, fragmented_bound 50). The §16.4 bullet is unchanged.
The fence's only CamelCase names are ForestTime and the two opening kinds. BD-141, which cites §13.7, already reaches ForestTime's owner BD-031, and no bead owns the kinds, so the fence adds no ancestry candidate.
BD-130 already owns the format (title), so no bead changes.
Open requests (not decided here): B3D-WP-04-99.

Reason: check_ownership (verify_wp04/ownership.md): FMT-LBSRC-1 had only a prose-only `[[edition]]` mention (plan:4495) and no fenced schema.

Beads: BD-130: owns the fenced schema (routed, no text change); BD-137, BD-138, BD-141: read it (routed)

Requests (unstated, not invented):

- B3D-WP-04-99: B3D-WP-04-15 lists the FMT-LBSRC-1 keys, but three points are unstated: (1) how [[source]] `tier` spells a LicenceTier (whose T2 and T3 variants carry payloads), and whether a tier that differs from the corpus member's refuses 258; (2) the type of `vertical_rmse_mm`; (3) §16.4 says the wedge edition, including MaxOpening.limit = 120 ac and window_y = 4 y, is 'carried as an FMT-LBSRC-1 [[edition]] row', while B3D-WP-04-39 builds that row into TopologyEdition only. Do the rule-edition values belong in [[edition]]? Recommended (a).

