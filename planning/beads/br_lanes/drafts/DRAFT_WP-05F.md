# B3 batch WP-05F (WP-05 follow-up: flags raised by the WP-05a and WP-05b apply passes)

20 rows, 4 edits (all P3A.md), 1 patch, 32 routes. Apply files: EDITS/PATCHES/ROUTE_WP-05F.tsv. Nothing is applied live.

New requests filed: B3_DECISIONS_WP-05a.tsv B3D-WP-05a-100 … B3D-WP-05a-120 (21 rows; -104 and -120 stay open) and B3_DECISIONS_WP-05b.tsv B3D-WP-05b-24 (open). The existing open request B3D-WP-05b-23 is decided here. BD-166's 08-77 flag is already settled by B3D-LEAD-13, so it gets only a route row.

Plan citations are `plan_now` line numbers in the plan as assembled after batches WP-06, WP-09 and LEAD-14.

## Counts by scope

| Scope | Rows | Requests |
|---|---:|---|
| plan+beads | 3 | B3D-WP-05a-100, B3D-WP-05a-107, B3D-WP-05a-109 |
| bead-only | 15 | B3D-WP-05a-101, B3D-WP-05a-102, B3D-WP-05a-103, B3D-WP-05a-105, B3D-WP-05a-106, B3D-WP-05a-108, B3D-WP-05a-110, B3D-WP-05a-111, B3D-WP-05a-112, B3D-WP-05a-113, B3D-WP-05a-115, B3D-WP-05a-116, B3D-WP-05a-117, B3D-WP-05a-118, B3D-WP-05b-23 |
| answered | 2 | B3D-WP-05a-114, B3D-WP-05a-119 |
| open (not in the TSV) | 3 | B3D-WP-05a-104, B3D-WP-05a-120, B3D-WP-05b-24 |

## plan+beads, ranked by beads unblocked

1. **B3D-WP-05a-100**, 5 beads (BD-150, BD-154, BD-156, BD-161, BD-846). SiteDraw gains `fvs_sn_eco_unit`, and the ADR-GROW-11 site-inputs sentence names the caller (2 edits). BD-154 can be built without an edge to the WP-04 exit.
2. **B3D-WP-05a-109**, 2 beads (BD-151, BD-170). §14.4's GrowthModel gains the two provided methods and `DdsChain` (1 edit). This is also what lets B3D-WP-05a-117 carry 218.
3. **B3D-WP-05a-107**, 2 beads (BD-163, BD-160). RegimeContrast gains `convergence` and the new `ConvergenceAxis` enum (1 edit).

New types: `DdsChain` and `ConvergenceAxis`, both defined in the edits. No refusal code, registry or FMT id is added. No §31.5 crate is named in the edited lines.

## Flag → decision

| Flag | Request | Scope |
|---|---|---|
| BD-154 (B3D-WP-04-03, -33): no channel to the eco-unit lookup | B3D-WP-05a-100 | plan+beads |
| BD-154, BD-157 (B3D-WP-05a-13): kernels.toml citation mismatch | B3D-WP-05a-101 | bead-only |
| BD-152 (B3D-WP-05a-13): admission path not reachable | B3D-WP-05a-102 | bead-only |
| BD-152 (B3D-WP-05a-10): 709 marker and body fields (stated part) | B3D-WP-05a-103 | bead-only |
| BD-163: phantom-gain test cannot reach BD-162 | B3D-WP-05a-105 | bead-only |
| BD-163: 05a-32 against 05a-93 on PartialCycleSensitive | B3D-WP-05a-106 | bead-only |
| BD-163: no RegimeContrast field for 'which of W or R_s failed' (05a-17) | B3D-WP-05a-107 | plan+beads |
| BD-162: 05a-64 (R_s = 1) against 05a-71 (R_s = 8) | B3D-WP-05a-108 | bead-only |
| BD-151 (B3D-WP-05a-37): channel for m and f | B3D-WP-05a-109 | plan+beads |
| BD-154 (B3D-WP-05a-24): per-group ceiling packing | B3D-WP-05a-110 | bead-only |
| BD-155 (B3D-WP-05a-30): site-prep class and dose split | B3D-WP-05a-111 | bead-only |
| BD-155 (B3D-WP-05a-31): taper body fields | B3D-WP-05a-112 | bead-only |
| BD-156 (B3D-WP-05a-34): fired-case KillAssessment fields | B3D-WP-05a-113 | bead-only |
| BD-156 (B3D-WP-00-13): run scope | B3D-WP-05a-114 | answered |
| BD-157 (B3D-WP-05a-36 with -07): slack in bytes/record | B3D-WP-05a-115 | bead-only |
| BD-169 (B3D-WP-05a-52): lineage-set digest not in the id inputs | B3D-WP-05a-116 | bead-only |
| BD-170 (B3D-WP-05a-39): ClimateYear resolution, no 218 variant | B3D-WP-05a-117 | bead-only |
| BD-171 (B3D-WP-04-17): entry binds only WP-04 beads | B3D-WP-05a-118 | bead-only |
| BD-153 (B3D-WP-08-13): meaning of Unlisted | B3D-WP-05a-119 | answered |
| BD-180: QuantityId vocabulary (existing open request) | B3D-WP-05b-23 | bead-only |
| BD-166 (B3D-WP-08-77): key and hash contexts not named | B3D-LEAD-13 (accepted) | route only |

## Overrides and amendments

No accepted entry is overridden. These rows amend accepted text, each quoted in the decision:

- **B3D-WP-05a-100** amends B3D-WP-04-03, B3D-WP-04-33: "M-FVS-SN calls the lookup" / "BD-154, BD-846 (WP-05): call the lookup": BD-161 (stands) and BD-846 (pairs) call the lookups and pass the key in SiteDraw; the rest of both entries stands.
- **B3D-WP-05a-102** amends B3D-WP-05a-13: "Admission, in BD-152's disaggregation_reproduces_stand_response, draws 64 lists": the property test checks the rule with test members, and BD-161 runs it in production.
- **B3D-WP-05a-106** amends B3D-WP-05a-32 (2), B3D-WP-05a-93: PartialCycleSensitive fires on either rule (interior events or partial-cycle steps); both accepted rules name a case the plan covers, so neither is dropped.
- **B3D-WP-05a-108** amends B3D-WP-05a-64: last sentence now says SBC-01 measures the R_s = 8 single-stand assimilation, matching 05a-71.
- **B3D-WP-05a-115** amends B3D-WP-05a-36 (4): bytes/record over live records; slack published separately, as §14.8 says.
- **B3D-WP-05a-116** amends B3D-WP-05a-52: ModelCandidateId gains the lineage-set digest as a fourth input.
- **B3D-WP-05a-117** amends B3D-WP-05a-39 (1): "The step driver resolves the slice": the Climate member resolves it inside climate_multiplier.
- **B3D-WP-05a-118** amends B3D-WP-04-17: the "Applies to" list gains BD-171 (BET-REG-1).
- **B3D-WP-05a-101** corrects BD-154's and BD-157's citation (05a-13 → this entry) and widens BD-151 rule 8 (a B3 note, not an entry) from randomness-drawing kernels to every kernel a certified step calls, as GATE-DET-01 counts them.

## Decisions

### B3D-WP-05a-100 (plan+beads)

Flag: BD-154 (B3D-WP-04-03, -33): no channel to the eco-unit lookup.

The lane's (b). The caller resolves the OPEN-LB-6 key, and the member never calls a lookup.
- SiteDraw gains `fvs_sn_eco_unit: Known<FvsSnEcoUnit>` (§14.4 edit below). It holds the key only.
- For a stand, BD-161 fills it from LandbaseView::fvs_sn_eco_unit and drops the EvidenceClass. A Sim world's Assumed key arrives this way. A real stand without an admitted crosswalk row stays Unknown(NoCrosswalkRow).
- For an FIA pair, BD-846 fills it from EcoCrosswalk::fvs_sn(&pair.eco_unit).
- FVS-SN fixtures (BD-154's tests, BD-156's parity harness) set it from the fixture's own eco-unit input.
- M-FVS-SN reads it (reads_eco_unit = true) and refuses 700 on Unknown. GrowthModel::step is unchanged, and BD-154 gets no edge.
Amends B3D-WP-04-03 ("M-FVS-SN calls the lookup when it reads a stand … or a pair") and B3D-WP-04-33 ("BD-154, BD-846 (WP-05): call the lookup"): the callers named above call the lookups. The rest of both entries stands.

(Plan: P3A.md; edits in EDITS_WP-05F.tsv, applied in file order.)

Reason: GrowthModel::step takes only KernelCtl, StandView, WorldDraw, StepOverride, EnvPeriod and dt (plan_now:3435-3439), and ADR-GROW-11 feeds site inputs through SiteDraw (plan_now:3298-3299). BD-161 and BD-846 already reach BD-149 and BD-126 (reach.py). Option (a) would put BD-154 and every bead after it behind the WP-04 exit, and the member would have to re-derive the Sim default that B3D-WP-04-33 keeps in LandbaseView (plan_now:2706). BD-161's test stand_meta_site_reads_stand_site already expects this value.

Beads: BD-150: SiteDraw.fvs_sn_eco_unit; BD-154: reads the key from SiteDraw, no handle or edge; BD-161: fills it for stands; BD-846: fills it for pairs; BD-156: parity harness fills it from fixture input

### B3D-WP-05a-101 (bead-only)

Flag: BD-154, BD-157 (B3D-WP-05a-13): kernels.toml citation mismatch.

The lane's (a). Every kernel that a certified growth step calls has one registries/kernels.toml KernelRow (§12.4 schema, B3D-WP-02a-11 spelling). The bead that writes the kernel registers it through BD-066's registry.
- Member step kernels get one row per GrowthModel impl. BD-154 registers the M-FVS-SN row.
- Flags: class BitwisePortable, isa_math = false, simd = false, parallel_reduction = false (OPEN-DET-1's default: scalar, fixed order).
- cost_ns_per_unit is the budget the cost gate checks: 100 ns per record-year (c_rec) for a member step kernel. Any other growth kernel's row carries the budget its own gate states.
- id and Philox word are assigned at registration. The word is unique per row, whether or not the kernel draws.
- GATE-GROW-COST-01a (BD-157) reports measured c_rec against the row's value. It never rewrites the row.
BD-151 rule 8's "each growth kernel that draws randomness" becomes "each growth kernel a certified step calls". BD-154 and BD-157 cite this entry, not B3D-WP-05a-13.

Reason: KernelRow carries id, philox, class, isa_math, simd, parallel_reduction and cost_ns_per_unit (plan_now:2231-2235). GATE-DET-01 counts a kernel call without a KernelRow as an undeclared dependency (plan_now:2511-2515), and OPEN-DET-1's default is scalar and fixed-order, with no certificate for a kernel without a row (plan_now:2526-2527). c_rec's planning budget is 100 ns (plan_now:9141).

Beads: BD-151: rule 8 covers every kernel a certified step calls; BD-154: cites this entry for its KernelRow; BD-157: cites this entry for the unit cost and reports against it

### B3D-WP-05a-102 (bead-only)

Flag: BD-152 (B3D-WP-05a-13): admission path not reachable.

The lane's (a). BD-161 runs production INV-GROW-6 admission.
- Before a response card with stand_level = Some is first applied to records, BD-161 draws the 64 lists that B3D-WP-05a-13 describes. It steps each one treated and untreated through BD-151's step driver with the M-FVS-SN members, or with ref_model for ResidualOverReference, and passes the 64 ratios to BD-152's admit_stand_level(card, card_ref, ratios).
- A card refused 710 is kept stand-level only: no record-level application uses it.
- BD-152 keeps the K0 check admit_stand_level and its property test disaggregation_reproduces_stand_response, which steps #[cfg(test)] members.
Amends B3D-WP-05a-13 ("Admission, in BD-152's disaggregation_reproduces_stand_response, draws 64 lists"): the property test checks the rule, and BD-161 runs it in production. No edge is added.

Reason: INV-GROW-6 applies a stand-level card to records only after the disaggregated list reproduces its response (plan_now:3707-3708), and REF-710 fails at card admission and keeps the card stand-level only (plan_now:3793-3794). BD-152 is K0 cards and may not import K1 families (524). BD-161 applies response cards to treatment records and already reaches BD-152, BD-155 (hence BD-154), BD-160 and BD-171 (reach.py).

Beads: BD-152: admit_stand_level stays the K0 check and the test uses test members; BD-161: runs production admission before first record-level use

### B3D-WP-05a-103 (bead-only)

Flag: BD-152 (B3D-WP-05a-10): 709 marker and body fields (stated part).

The lane's (a).
- 709: read_corpus's oracle_sources is the set of every id, capture and outputs digest in the fvs_sn root's MANIFEST.json (B3D-WP-08-14). A card whose source is in the set refuses 709. Every caller passes the set built from the checked-in manifest bytes; only unit tests pass an empty set.
- SiteIndexBody { species: Vec<SpeciesCode>, base_age_y: u16 }: the species whose site trees it reads and the base age its site index is stated at (B3D-WP-05a-26, -66).
- AllometryBody { species: Vec<SpeciesCode> }. The relation dbh_in → ht_ft is the card's form, a Curve (B3D-WP-05a-64, -65).
- Species lists are sorted and unique. Two cards of one kind (Allometry, or SiteIndex) that name the same species refuse 218 at read_corpus, so a lookup by species has one answer.
- TaperBody and DefectBody keep no fields until B3D-WP-05a-104 is decided. The site-index curve shape is in that request too.

Reason: REF-709 refuses FVS output used as a card source outside testpit (plan_now:3791-3792). The fvs_sn manifest already names every FVS output by digest (B3D-WP-08-14), so no self-declared flag is needed. 05a-26 converts site index between base ages, which needs the card's own base age. 05a-64 and -65 take untallied heights from DBH through the allometry card.

Beads: BD-152: 709 membership test, SiteIndexBody and AllometryBody fields, one card per species per kind

### B3D-WP-05a-105 (bead-only)

Flag: BD-163: phantom-gain test cannot reach BD-162.

The lane's (a). Edge BD-163 → BD-162 (PATCHES_WP-05F.tsv). phantom_gain_not_certified runs BD-162's zero-effect fixture through certification, as B3D-WP-05a-72 says. BD-161's operators come in through BD-162.

Reason: BD-163 (M1) reaches neither BD-162 (M0) nor BD-161 today. The edge adds no cycle (reach.py), and 05a-72's M0 and M1 halves share one fixture (plan_now:3954-3958).

Beads: BD-163: depends+ BD-162

### B3D-WP-05a-106 (bead-only)

Flag: BD-163: 05a-32 against 05a-93 on PartialCycleSensitive.

The lane's (a). PartialCycleSensitive's metric is the share of evaluated (draw, stand-year) cells, in either arm, whose step used a partial_cycle() law (ArmRun.partial_cycle) or that lie in a period holding a regen::interior_events entry for that arm and stand. Threshold 0; it fires iff metric > 0; blocking false.
Amends B3D-WP-05a-32 (2) ("fires … iff it is non-empty for either arm") and B3D-WP-05a-93 ("metric = the share … whose step used a partial_cycle() law"): either condition now fires it.

Reason: ADR-GROW-07 flags interior events as partial-cycle-sensitive (plan_now:3256-3257), and §14.5 describes the detector as event timing within the 5-year period (plan_now:3765). A partial-cycle step is that timing case too. Each accepted rule names a case the plan covers, so the union drops neither.

Beads: BD-163: PartialCycleSensitive fires on either condition

### B3D-WP-05a-107 (plan+beads)

Flag: BD-163: no RegimeContrast field for 'which of W or R_s failed' (05a-17).

The lane's (a). RegimeContrast gains `convergence: Option<Vec<ConvergenceAxis>>`, and the new `ConvergenceAxis { W, Rs }` names the check (§14.4 edit below).
- None: no action choice reads the contrast, so the boundary check did not run.
- Some([]): the verdicts agree at (128, 1) and at (64, 8).
- Some(axes): W for a (128, 1) disagreement, Rs for a (64, 8) one, sorted W before Rs. The contrast is then Indeterminate and certified = false (B3D-WP-05a-17).

(Plan: P3A.md; edits in EDITS_WP-05F.tsv, applied in file order.)

Reason: 05a-17 asks the record to name which of W or R_s failed, and BoundaryConvergence specs run at 128/1 and 64/8 (plan_now:3453-3456). RegimeContrast has no such field (plan_now:3497-3503). A flip margin or a detector would mix a certification outcome into other records.

Beads: BD-163: RegimeContrast.convergence and ConvergenceAxis; BD-160: boundary_convergence_fixture asserts the field

### B3D-WP-05a-108 (bead-only)

Flag: BD-162: 05a-64 (R_s = 1) against 05a-71 (R_s = 8).

The lane's (a). B3D-WP-05a-71 governs. Amends B3D-WP-05a-64's last sentence ("BD-162's SBC-01 measures whether R_s = 1 regeneration is calibrated") to "BD-162's SBC-01 measures whether the R_s = 8 single-stand assimilation is calibrated (B3D-WP-05a-71)". The R_s = 1 law stays covered by BD-161's r1_regenerates_from_tally.

Reason: ADR-GROW-03 runs R_s = 8 in single-stand studies (plan_now:3205-3209), and SBC-01 ranks the truth among 64 resampled posterior draws (plan_now:3954-3955), which 05a-71 takes from 64 × 8 weighted particles.

Beads: BD-162: no text change, drop the flag

### B3D-WP-05a-109 (plan+beads)

Flag: BD-151 (B3D-WP-05a-37): channel for m and f.

The lane's (a). §14.4's GrowthModel gains two provided methods and DdsChain (edit below), as BD-151's reading had them:
- climate_multiplier(…) -> Option<Result<f64, Refusal>> defaults to None. A Climate member returns Some(Ok(m)), or Some(Err(r)) with a 218 or 700 Refusal.
- step_with_dds(…, dds: DdsChain) defaults to step. The DiameterGrowth owner overrides it and returns DDS' = a·(m·(f·DDS)) (B3D-WP-05a-37).
- DdsChain { f, m }: f is B3D-WP-05a-17's spatial factor, and m is 1.0 where 05a-37 says so.
step and StepRefusal are unchanged. BD-151's driver propagates the Refusal.

(Plan: P3A.md; edits in EDITS_WP-05F.tsv, applied in file order.)

Reason: The trait is the interface every member implements (plan_now:3435-3439), so a channel only one bead knows would split it. m is a DDS multiplier (plan_now:3631-3633). Refusal already carries any code (plan_now:2007), so no StepRefusal variant is added.

Beads: BD-151: the methods are plan text, not a B3 reading; BD-170: climate_multiplier returns Refusal for 218

### B3D-WP-05a-110 (bead-only)

Flag: BD-154 (B3D-WP-05a-24): per-group ceiling packing.

The lane's (a).
- validity_from_support returns the envelope GrowthValidity and the per-group ceilings. AxisMember.validity is the envelope: dbh_in_max and sdi_max are the largest group values, and ba_ft2_ac is the hull of the group intervals. release stays as B3D-WP-05a-24 computes it.
- The per-group (dbh_in_max, ba_ft2_ac, sdi_max) values are frozen in the maintainer-signed card with the envelope.
- In step, M-FVS-SN refuses OutsideValidity (700) when a live record's DBH exceeds its group's ceiling, or when the stand's BA or Reineke SDI is outside the ceiling of any group with a live record in the stand.
- A species in no group is out of box. Which species form a group is open request B3D-WP-05a-120.

Reason: ADR-GROW-11 puts the ceilings in the member's GrowthValidity (plan_now:3306), and AxisMember holds one (plan_now:3412-3414). An envelope is never tighter than a group, so the driver's box check stays sound, and the member's per-group check is the tight one that OPEN-GROW-17 asks for (plan_now:4158-4161).

Beads: BD-154: envelope in AxisMember.validity, per-group ceilings in the card, checked in step

### B3D-WP-05a-111 (bead-only)

Flag: BD-155 (B3D-WP-05a-30): site-prep class and dose split.

The lane's (a). BD-155's PlantingSpec { species: Vec<(SpeciesCode, QtyValue /* trees/ac */)>, site_prep: String } is decided.
- site_prep spells the §15.4 SitePrepKind variant of the stand's latest site prep at or before the planting date (for example "MechanicalBed"), or "None" when there was none. The caller that stages the planting sets it.
- Each species carries its own dose, so no dose is split across species.
- SurvivalRow.site_prep uses the same spelling. Any other string refuses 218 at read_corpus.
Which species a regime's Plant action plants is open request B3D-WP-05b-24.

Reason: SitePrepKind is the plan's only site-prep vocabulary (plan_now:4280). 05a-30 stages one record per planted species with tpa = dose × survival, so a per-species dose needs no split rule.

Beads: BD-155: PlantingSpec decided, site_prep spelling; BD-152: SurvivalRow.site_prep checked

### B3D-WP-05a-112 (bead-only)

Flag: BD-155 (B3D-WP-05a-31): taper body fields.

The lane's (a). BD-155's product split takes stem volume to each class top on the TCuFt basis from the R8 segmented-profile equations it implements under B3D-WP-05a-29. The taper card that names that relation (its source is the GTR SE-282 mirror) goes in StemProfileRef.taper by CardRef. Taper body fields wait on B3D-WP-05a-104.

Reason: 05a-29 already puts the R8 equations in BD-155, a segmented profile gives volume to any top, and §17 reads the taper by CardRef (plan_now:3382-3383).

Beads: BD-155: volume to a class top from its R8 equations; taper card by CardRef

### B3D-WP-05a-113 (bead-only)

Flag: BD-156 (B3D-WP-05a-34): fired-case KillAssessment fields.

The lane's (a), B3D-WP-04-86's pattern. When KILL-GROW-LIFT fires, BD-156's KillAssessment holds:
- outcome by the deciding ORACLE-01 record, in precedence order: ConfirmedHarmful if it is Fail; BlockedByData if it is Pending or no record exists at the BD-330 freeze; InsufficientEvidence if it is Indeterminate;
- support = the FMT-CAS-1 root of a P-8 object holding every ORACLE-01 (GateRecordId, verdict) pair read, in filing order;
- material_band, additional_evidence_cost and research_option_value null, since this is a deterministic battery;
- disposition = the decision entry digest, as in the not-fired case;
- reentry = the root of the condition "a fresh §36.2 ORACLE-01 run under a documented fix bead records Pass".
The not-fired case stays as B3D-WP-05a-34 (4) states.

Reason: KILL-GROW-LIFT fires after two pinned parity failures or with no admitted lift at M0 (plan_now:4076-4078). KillAssessment needs all eight fields (plan_now:12708-12710), and 04-86 maps a gate battery onto them.

Beads: BD-156: fired-case KillAssessment fields

### B3D-WP-05a-114 (answered)

Flag: BD-156 (B3D-WP-00-13): run scope.

Settled by B3D-WP-02b-11 and B3D-WP-00-13: each run bead freezes its own scope and argv before its first run. BD-156's scope `fvs_sn` is that frozen scope, not a B3 note. The same reading covers BD-162's `fixture-v1`.

Reason: 00-13's scope list names only the WP-00 gates, and its first line repeats 02b-11's rule for every gate (plan_now:3915).

Beads: BD-156: run scope fvs_sn is decided (routed, no rule change)

### B3D-WP-05a-115 (bead-only)

Flag: BD-157 (B3D-WP-05a-36 with -07): slack in bytes/record.

The lane's (a). Amends B3D-WP-05a-36 (4) ("bytes/record = (Σ column capacity × element size + list_offsets capacity × 4) / live records"):
- bytes/record = (live records × Σ element sizes + (lists + 1) × 4) / live records;
- slack = vacant slots × Σ element sizes, published separately with the second-buffer high-water from the slab counters.
The ≤ 32 B check reads bytes/record only.

Reason: §14.8 counts record columns and amortized offsets in the 32 B and publishes slack and second-buffer high-water separately (plan_now:3962-3963). list_offsets has lists + 1 entries (B3D-WP-05a-07).

Beads: BD-157: live-record bytes/record, slack published separately

### B3D-WP-05a-116 (bead-only)

Flag: BD-169 (B3D-WP-05a-52): lineage-set digest not in the id inputs.

The lane's (a). Amends B3D-WP-05a-52: ModelCandidateId = derive_key("ModelCandidateId") over (FormSpecHash, FitReceipt digest, inflation digest, lineage-set digest).
- lineage-set digest = derive_key("FMT-FIAPAIR-1/lineage-set") over the P-8 array of the distinct training pairs' lineage digests, sorted ascending by bytes.
- BD-172 re-forms the id over the same four inputs once k_m is frozen.
- The 717 registration check compares that set with the frozen manifest.

Reason: 05a-52 says the id covers the lineage set, but its inputs do not, and FitReceipt holds no pair lineages (plan_now:3578-3581). PopEvalHash already uses the bare "FMT-FIAPAIR-1" context, so the set takes a `<FMT>/<part>` context (B3D-WP-02a-02). 717 refuses shared lineage (plan_now:3808).

Beads: BD-169: fourth id input; BD-172: re-forms the id over four inputs

### B3D-WP-05a-117 (bead-only)

Flag: BD-170 (B3D-WP-05a-39): ClimateYear resolution, no 218 variant.

The lane's (a). Amends B3D-WP-05a-39 (1) ("The step driver resolves the slice from EnvPeriod.climate by digest"): BD-170's Climate member holds the ClimateYear resolver, which is the stationary fixture until §21 supplies draws. It resolves the slice from EnvPeriod.climate inside climate_multiplier, and a digest mismatch returns Some(Err(r)) with a 218 Refusal (B3D-WP-05a-109). BD-151's driver has no resolve step.

Reason: EnvPeriod carries only a ClimateDrawRef (plan_now:3369), and the member is the only reader of ClimateYear (plan_now:3631-3633). With climate_multiplier returning Refusal, no step parameter or StepRefusal variant is needed.

Beads: BD-170: holds the resolver, 218 through climate_multiplier

### B3D-WP-05a-118 (bead-only)

Flag: BD-171 (B3D-WP-04-17): entry binds only WP-04 beads.

The lane's (a). Extends B3D-WP-04-17's decision-log form to BD-171's BET-REG-1 record (amends 04-17's "Applies to BD-131, BD-139, BD-146 and BD-149").
- The entry's inputs are the sorted digests of the source captures BD-171 checked.
- BET-REG-1 files no FMT-GATEREC-1 disposition, because it has no gate record and no KillId. KILL-GROW-CONTRAST stays §14.8's.
- BET-GROW-1 keeps its docs/adr home (B3D-WP-05a-34).

Reason: BET-REG-1 is a source count with a falsifier and a consequence, not a gate run (plan_now:4451-4456). 04-17 invites other WPs to adopt the form.

Beads: BD-171: decision-log entry decided, no gate disposition

### B3D-WP-05a-119 (answered)

Flag: BD-153 (B3D-WP-08-13): meaning of Unlisted.

Settled by B3D-WP-08-13 and B3D-WP-08-14 as BD-271 builds them: CaptureError::Unlisted is a file under a roots.json root that no MANIFEST.json entry names (BD-271: "A file in a fixture directory that no entry names is reported as an unlisted file"). BD-153's test plants such a file under fvs_sn/. Its "fixture directory absent from MANIFEST.json" reading is dropped.

Reason: BD-271 owns testpit's CaptureError, and §35.2 has testpit enumerate fixtures from the manifests (plan_now:12484-12507).

Beads: BD-153: Unlisted test reads BD-271's definition (routed)

### B3D-WP-05b-23 (bead-only)

Flag: BD-180: QuantityId vocabulary (existing open request).

The lane's (a), limited to the stand observables the plan defines. BD-180 registers a closed QuantityId list in fforest-market::regime. Each id fixes its unit and the ObsSource values that have an observation operator:
- `ba_ft2_ac`: basal area, ft²/ac (App. D.11 BA = Σ k_BA·DBH²·TPA);
- `tpa`: live trees per acre, trees/ac;
- `qmd_in`: quadratic mean diameter, in (App. D.11);
- `sdi_reineke`: Reineke SDI = TPA·(QMD/10)^1.605, trees/ac (App. D.11; the SDI of GrowthValidity.sdi_max, B3D-WP-05a-11).
At M0 the only source for all four is CruisePlot. The value is the Cruise operator's Derived stand value from the latest admissible cruise within max_vintage_d. Any other id, or a listed id with another source, refuses 142 at construction and at FMT-REGIME-1 decode. An `at` in another unit refuses 218 (B3D-LEAD-13b). The units are units.toml rows (FMT-UNITS-1), and BD-180's golden pins them.
Marked for the lead: whether to add quantities whose operators arrive later (Lidar ABA height percentiles at MVC-1+, AerialSurvey damage, HarvesterStems or ScaleTicket volumes). This entry adds none.

Reason: ThinTarget already names residual BA, TPA and SDI (plan_now:4284), and App. D.11 defines BA, QMD and Reineke SDI in US units (plan_now:14589-14592). INV-REG-2 and 142 require an observation operator and a vintage (plan_now:4365-4366, 4389-4390). The Cruise operator is the only M0 operator that yields stand density (plan_now:3641-3643). QtyValue carries a units.toml row (plan_now:969-974).

Beads: BD-180: closed QuantityId list with units and sources; test observed_quantity_vocabulary_closed

## Undecided items (open requests, marked for the lead)

- **B3D-WP-05a-104** (filed by this batch; unstated, not invented): TaperBody and DefectBody fields, and how the two-input site-index relation is written when GrowthCard.form is one-dimensional. The question carries the content already stated, including B3D-WP-06a-41 (BD-207 reads taper diameters at station heights and adds a station at each defect boundary from the defect card). Recommended (a).
- **B3D-WP-05a-120** (filed): which species form a 'species group' for 05a-24's ceilings and 05a-30's survival rows. Recommended (c), growth-maintainer groups per card, with one group per SpeciesCode as the default. B3D-WP-05a-110 decides the packing without it.
- **B3D-WP-05b-24** (filed): §15.4 `Action::Plant { tpa, stock }` names no species. Recommended (a), `species: SpeciesCode`, one action per species. It changes FMT-REGIME-1, so it is left to the lead.
- **B3D-WP-05b-23 extension**: the decided list holds only the four cruise-observable stand quantities the plan defines. Whether to add quantities whose operators arrive later (Lidar ABA height percentiles at MVC-1+, AerialSurvey damage, HarvesterStems or ScaleTicket volumes) is marked for the lead.

## Owner action

None of this batch's decided rows needs an owner value or touches money policy, legal terms, partner data or value contrasts. Two owner-set items wait on the open requests above:

- Growth maintainer (OPEN-GROW-17): if the lead takes B3D-WP-05a-120 (c), declare the species groups when signing the M-FVS-SN validity card.
- Growth maintainer: confirm the anamorphic site-index curve or name a polymorphic family, and file the defect-code names and boundaries (B3D-WP-05a-104).

## Verification

- Fresh copies of the live `planning/` (after WP-06, WP-09 and LEAD-14) in $BUILD_SSD/tmp/brconv/decider/WP-05F/vbase2 (baseline) and vnew2 (this batch's 4 edits applied in order, PATCHES as patches_R9_zB3D_x022_WP-05F.tsv). verify_all.py run on both.
- Baseline: VERIFY 4 checks not clean: assemble --out and --check (MOR_CLAIMS.jsonl ledger not in the copy), check_xrefs (298 MOR ids, same cause) and r5_A (asupersync path outside the copy). These are copy artifacts, and they are identical in both runs.
- With WP-05F: the same 4 and nothing new. check_types defined 3398 → 3402, undefined 0; gen_beads 2036 → 2037 edges (BD-163 → BD-162), 0 cycles, 0 warnings; check_ancestry, check_edges and check_ownership 0 candidates; every r4–r9 repro check and appendix_d drift=0. The xref report differs only in shifted P3A.md line numbers.
- An earlier run on the pre-WP-06 tree also showed no new problem. It is superseded by the run above.
- Dry run against the live parts: `apply_b3_batch: batch=WP-05F edits=4 parts=1 patches=1 register+=20 mode=dry`. Every EDITS `old` occurs once in the current P3A.md, in file order.

## Notes for the applying lanes

- Several routed beads are near the 40,000-byte description cap (sizes when dumped for this batch): BD-166 39,778, BD-154 39,672, BD-150 39,571, BD-161 39,568, BD-163 39,554, BD-171 39,521, BD-153 39,343. Each route answers a flag that bead carries, so replace that flag line rather than append.
- BD-166 already has a pending B3D-LEAD-13 route. The WP-05F row only says to replace its 08-77 flag with the LEAD-13 line.
- The patch file name is assigned at apply time (x022 at the current count of 21 zB3D files).
