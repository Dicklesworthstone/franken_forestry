# B3 decision draft: WP-05 (lanes WP-05a and WP-05b)

Drafted under planning/beads/br_lanes/MO_B3_DECIDER.md. The rows are in DRAFT_WP-05.tsv. The apply files are EDITS_WP-05.tsv (req_id part old new), PATCHES_WP-05.tsv (id field old new reason) and ROUTE_WP-05.tsv (bead req_id change), in the WP-01 formats. The lead applies them; no plan part, bead or register was edited.

## Counts by scope

| Lane | answered | bead-only | plan+beads | total |
|---|---|---|---|---|
| WP-05a | 0 | 78 | 18 | 96 |
| WP-05b | 0 | 16 | 6 | 22 |
| total | 0 | 94 | 24 | 118 |

Apply files: 31 plan edits, 20 bead patches, 281 routing rows. New refusal codes: FFOREST-REF-717, FFOREST-REF-718.

## plan+beads items, ranked by beads unblocked

"Beads unblocked" counts the distinct beads that ROUTE_WP-05.tsv routes for the row.

| Rank | Row | Beads | Plan edits | Part | Beads routed |
|---|---|---|---|---|---|
| 1 | B3D-WP-05a-03 | 10 | 1 | P3A.md | BD-150, BD-151, BD-159, BD-160, BD-161, BD-166, BD-167, BD-171, BD-180, BD-700 |
| 2 | B3D-WP-05a-01 | 7 | 1 | P3A.md | BD-150, BD-151, BD-166, BD-167, BD-169, BD-670, BD-700 |
| 3 | B3D-WP-05b-22 | 7 | 0 | (no edit of its own) | BD-188, BD-221, BD-455, BD-780, BD-781, BD-887, BD-906 |
| 4 | B3D-WP-05a-41 | 6 | 6 | P3A.md | BD-158, BD-166, BD-167, BD-169, BD-700, BD-846 |
| 5 | B3D-WP-05a-49 | 5 | 1 | P2.md | BD-041, BD-168, BD-174, BD-183, BD-385 |
| 6 | B3D-WP-05a-66 | 5 | 2 | P3A.md | BD-150, BD-151, BD-152, BD-160, BD-161 |
| 7 | B3D-WP-05a-73 | 5 | 1 | P3A.md | BD-030, BD-151, BD-171, BD-180, BD-781 |
| 8 | B3D-WP-05a-12 | 4 | 1 | P3A.md | BD-151, BD-159, BD-160, BD-164 |
| 9 | B3D-WP-05a-42 | 4 | 2 | P3A.md | BD-158, BD-166, BD-167, BD-700 |
| 10 | B3D-WP-05a-48 | 4 | 2 | P3A.md | BD-167, BD-168, BD-169, BD-186 |
| 11 | B3D-WP-05b-02 | 4 | 1 | P3A.md | BD-166, BD-172, BD-175, BD-700 |
| 12 | B3D-WP-05a-13 | 3 | 1 | P3A.md | BD-151, BD-152, BD-171 |
| 13 | B3D-WP-05a-18 | 3 | 1 | P3A.md | BD-159, BD-160, BD-163 |
| 14 | B3D-WP-05a-82 | 3 | 1 | P3A.md | BD-164, BD-165, BD-488 |
| 15 | B3D-WP-05a-14 | 2 | 0 | (no edit of its own) | BD-159, BD-172 |
| 16 | B3D-WP-05a-15 | 2 | 2 | P3A.md | BD-159, BD-160 |
| 17 | B3D-WP-05a-58 | 2 | 1 | P3A.md | BD-167, BD-169 |
| 18 | B3D-WP-05a-61 | 2 | 1 | P3A.md | BD-161, BD-162 |
| 19 | B3D-WP-05a-91 | 2 | 1 | P3A.md | BD-163, BD-184 |
| 20 | B3D-WP-05b-01 | 2 | 1 | P3A.md | BD-172, BD-174 |
| 21 | B3D-WP-05b-09 | 2 | 1 | P3A.md | BD-176, BD-186 |
| 22 | B3D-WP-05b-12 | 2 | 1 | P3A.md | BD-181, BD-350 |
| 23 | B3D-WP-05b-15 | 2 | 1 | P4.md | BD-183, BD-186 |
| 24 | B3D-WP-05a-67 | 1 | 1 | P3A.md | BD-161 |

- **B3D-WP-05a-03**: DBH fields in inches: FiaPairTree.prev_dbh and .dbh, FiaSiteTree.dbh, GrowthEstimatorKind meas_sd and rounding, GrowthEstimand::NormalizedTruncated.floor (a diameter increment).
- **B3D-WP-05a-01**: BD-700 builds the §14.4 S0 FIA DTO block in fforest-core::data_contract. BD-700 is the WP-01 S0 data_contract DTO bead under the BD-059 freeze. The block is SpeciesCode, StateCode, FiaPairCorpus, FiaPairRow, FiaPairCond, FiaSiteTree, FiaEpochEntry, FiaHoldoutManifest, FiaSnapshotRef, EvalType, FiaPairTree, FiaTreeStatus, CensoringRecord, CauseProtocol, StemMeasurementProtocol and DbhProtocol. BD-700 also builds its P-8 JSON encoder and decoder, which are the S0 golden reader, and the derive_key("FMT-FIAPAIR-1") digest of a FiaPairCorpus and of a FiaHoldoutManifest. The constructors check the §14.4 field rules, such as prev_dbh None iff Ingrowth.
- **B3D-WP-05b-22**: BD-780: the fforest-belief M2 unlock. WP-06's M2 VOI engine and portfolio write into the moved inventory module.
- **B3D-WP-05a-41**: FiaPairRow and FiaEpochEntry gain `lineage: Digest32`.
- **B3D-WP-05a-49**: The seed root's `seed` and `tile` are the first 12 bytes of BLAKE3 derive_key("FFOREST-SEEDROOT-1") over the domain's UTF-8 bytes. `kernel` comes from the DGP kernel's KernelRow.
- **B3D-WP-05a-66**: BD-152's site-index card applied to the cruise's site trees (age_at_dbh_y, B3D-WP-05a-60);
- **B3D-WP-05a-73**: RuleId is an S0 fforest-core::ids String newtype. BD-030 builds it with a no-prefix registries/ids.toml row, as CardId was built under B3D-WP-01a-05.
- **B3D-WP-05a-12**: FMT-BELIEF-1 is P-8 canonical JSON v1 (BD-058) with named keys and enum tags.
- **B3D-WP-05a-42**: FiaPairCorpus and FiaHoldoutManifest gain `volume_edition: String` and `snapshots: Vec<FiaSnapshotRef>`.
- **B3D-WP-05a-48**: BD-167 builds a K1 `FitReceipt` in fforest-growth::fit with these fields: GrowthFitContract, DataLineage, FormSpecHash, stem, pair and county counts, the CV NLL path digest, the parameter vector digest, the CR1 covariance digest, an optional recovery-report digest, DeterminismClass and converged.
- **B3D-WP-05b-02**: FiaPairCond gains `stdage_y: Known<u16>` and `siteclcd: Known<u8>`. These are COND STDAGE and SITECLCD at the previous visit, Unknown(Unrecorded) when absent. BD-700 builds them and BD-166 fills them.
- **B3D-WP-05a-13**: The lane's (a). ResponseCard gains `stand_level: Option<StandLevelResponse { metric: StandResponseMetric, band: Interval }>` (edit below). It is Some iff a stand-level model fitted the card.
- **B3D-WP-05a-18**: The lane's (a). BeliefSpec gains a hashed `coherence: CoherenceMode` (edit below).
- **B3D-WP-05a-82**: BD-164 defines a K1 booking DTO in fforest-growth::inventory: HarvestBooking { cell: AgeProductCell, at: ForestTime, quantity: ExactQty, source: Digest32, supersedes: Option<Digest32> }.
- **B3D-WP-05a-14**: Same as B3D-WP-05b-01 (a); the one plan edit (`pub enum Score { Crps, Mae }` after PairedBound) is under that row in EDITS_WP-05.tsv. The lane's (a), the same as B3D-WP-05b-01's (a): `pub enum Score { Crps, Mae }` names one SkillTest's metric.
- **B3D-WP-05a-15**: The lane's (b). BeliefSpec gains a hashed `scope: BeliefScope` with `enum BeliefScope { World, SingleStand(StandId), BoundaryConvergence(Vec<StandId>) }` (edit below; the stands are sorted and non-empty).
- **B3D-WP-05a-58**: M-FIA is fitted under its own stepping law, ADR-GROW-07: DIB = D_0*·bark ratio, DG_5 = √(DIB² + DDS_5*) − DIB, and D_1* = D_0* + τ·DG_5/bark ratio with τ = remper_y/5, through BD-154's fixed bark ratios.
- **B3D-WP-05a-61**: BD-161 ships six M0 rows: cruise-prism, cruise-plot (keys nb_shape, dbh_sd_in, ht_log_sd), scale-ticket (tons_sd), harvester-stems (dbh_sd_in, length_sd_ft, vol_log_sd), treemap-prior and treatment-record (no keys).
- **B3D-WP-05a-91**: In an Evaluated currency, sign_mass, rule (4) and by_r use the valued per-draw difference V_b(r) − V_a(r). Flux, mechanism axes and out_of_box_value stay physical Cubic.
- **B3D-WP-05b-01**: Lane option (a): `pub enum Score { Crps, Mae }`, with one SkillTest per (candidate, axis, Score). The four p-values of SKILL-01 therefore span two SkillTests, each holding vs_null and vs_inflated_single.
- **B3D-WP-05b-09**: Lane option (a) for the scope clause. BD-176's test `staged_matches_joint_full_rank` checks that sequential linear-Gaussian updates over the same unit set equal the joint posterior to 1e-9 relative.
- **B3D-WP-05b-12**: BD-181 builds `ExecutableBaseline { LawfulHold(RegimeId), MinimumComplianceAction(RegimeId) }` and `AnalyticalComparator { InfeasibleHold { regime, barred_by: Vec<RequirementId> }, CustomNonExecutable { regime, reason } }` in fforest-market::regime::slate at M1, exactly as §16.4 writes them. They serve its `lawful_outside_option_or_mandatory_action_present` and `illegal_hold_barred_from_executable_slate` tests.
- **B3D-WP-05b-15**: `forest regime search` is added to §29.7's async_job list. It takes --wait <s> (default 30 non-TTY) and --async, and past the wait it exits 0 with job.accepted.
- **B3D-WP-05a-67**: The lane's (a). Assimilation reuses FFOREST-REF-714 (exit 3; same fix) for Evidence whose type has no registered operator or no FMT-MEAS-1 row. At M0 these are LidarAba, FiaPair, OwnerPsp and Disturbance.

## Overrides of the lane recommendation

- **B3D-WP-05a-01**: Lane recommended (a), BD-150 adding the block after the freeze, with BD-166 → BD-150. BD-700 (WP-01) builds it before the BD-059 freeze instead, needing no edge, which is consistent with WP-01's S0 DTO beads.
- **B3D-WP-05a-06**: Lane context 'FFOREST-WORLDTREESLAB-1' and u16le stand length; uses type-name contexts (B3D-WP-01a-18) and the accepted §12 binary rule (u16le version, u32le string length).
- **B3D-WP-05a-07**: Lane (a)(2) kept a never-reused counter in StandMeta-side metadata the plan lacks; rec_id = (year − 1900)·2¹⁶ + i is stateless.
- **B3D-WP-05a-09**: Lane (a) wanted a BD-160 consumer check needing a cross-WP edge or a new interface bead; BD-160 only cites BD-454's row, so no edge is needed.
- **B3D-WP-05a-10**: Lane context 'FFOREST-GROWTHCARD-1'; uses the type name "GrowthCard" (B3D-WP-01a-18) and adds the ProductClass kind (B3D-WP-05a-31).
- **B3D-WP-05a-12**: Lane recommended the §12 binary rule; P-8 matches §14.4's sibling formats and the P-8 card bodies, and covers f32, which the binary rule does not. Contexts are type names, not 'FMT-BELIEF-1/<record>'.
- **B3D-WP-05a-15**: BoundaryConvergence carries its stand list, and W = 128 is legal only there, for B3D-WP-05a-17's W check.
- **B3D-WP-05a-17**: Lane compared contrast differences with the flip margin, which is in k/λ/a units; convergence compares ADR-GROW-04 verdicts instead. The stand factor is made mean-one.
- **B3D-WP-05a-24**: Lane had BD-153 design the ceiling fixture after the card froze, which would cycle with BD-154 → BD-153 (05a-25); BD-153 → BD-166 and training-file maxima replace it.
- **B3D-WP-05a-25**: Lane tolerance was relative 1e-5 alone; FVS prints rounded fields, so the tolerance is the larger of half the last printed digit and 1e-5.
- **B3D-WP-05a-27**: Lane (a) scaled k on background mortality only; (c) keeps INV-GROW-10's single p_mort and X-B2-5's k* = 0.452 on total mortality.
- **B3D-WP-05a-29**: Lane asserted outside-bark TCuFt; the basis is FVS-SN's own summary definition, read from the source.
- **B3D-WP-05a-30**: Follows the lane's (b). Planted-cohort initial values come from the survival card, not the B3 numbers of (a).
- **B3D-WP-05a-32**: Lane anchored boundaries to stand origin through a PeriodPlan and changed the step output; calendar years ≡ 0 mod 5 and a pure interior_events accessor change no type.
- **B3D-WP-05a-36**: The X-B2-1 script values in the lane (product values, 200,000 stems) cannot be checked against the plan, so the owner files them.
- **B3D-WP-05a-38**: Lane recommended (a), clamping T to a "registered support" bound. The plan registers no temperature support other than [T_min, T_max], so this keeps f_T = 0 outside it and leaves out-of-box handling to G-VBOX.
- **B3D-WP-05a-39**: Lane (6) made stationary climate the absence of a member, and (2) used a 1e-9 floor; FS-1 lists stationary as a Climate member (plan:3257), and main's 05a-38 refuses 0.
- **B3D-WP-05a-45**: Lane (a) recorded an unavailable endpoint as 268. 268 is the scheduled-resolver code, so the cell stays Pending instead, as the gate text says.
- **B3D-WP-05a-51**: Lane (a) used a keyed hash for folds. Main holds no ingest key, so an unkeyed derive_key over the public Fips is used.
- **B3D-WP-05a-61**: Lane values were unstated Assumed placeholders; only plan-pinned values are used, the rest are owner-filed (714 meanwhile), and Design gains the two variants its rows need.
- **B3D-WP-05a-63**: Lane used relative biases; AdditiveBias and TreatmentDependent are additive in the quantity's unit, which KA-OBS-LAW's (0, +1) on zero outcomes needs.
- **B3D-WP-05a-64**: Lane divided tallied DBH by 1 + β_d; latent DBH is drawn, so σ_d reaches the posterior that SBC-01 tests.
- **B3D-WP-05a-66**: Adds SiteDraw.site_index_ft (the drawn value) and reads_site_index beside the lane's reads_eco_unit.
- **B3D-WP-05a-69**: Lane recommended (a) with tickets naming their stand ids and lot volume arriving at M1 via BD-229. This keeps one stand per ticket event, the event's own stand, and adds no field, because BD-176 → BD-229 would close a cycle. The caller resolves lots.
- **B3D-WP-05a-72**: Lane recommended (a) plus a second M1 GateRun. The M1 half is a BD-163 unit test (phantom_gain_not_certified) instead, which needs no new gates.toml or §40 row.
- **B3D-WP-05a-81**: Lane recommended (a), allocating "at most one unit per term". B/quant.py shows a conservation-clean f32-stored step leaves 249 units at scale 6. This spreads the whole model-side remainder, which INV-GROW-2 bounds, and still never adjusts bookings.
- **B3D-WP-05a-86**: Lane recommended (a) with BD-181 implementing ContrastArm. BD-181 does not reach BD-163, so BD-184, which reaches both, implements it and no edge is added.
- **B3D-WP-05a-89**: Lane recommended ProspectivelyEvaluated(CalibRecordId) inside H_cal. HOLDOUT-01 is a time-split hindcast, and NL-12 (plan:806) gives hindcasts HindcastOnly, so the flag is HindcastOnly{split}.
- **B3D-WP-05a-92**: Lane recommended one FMT-BELIEF-1 context and f64 bits in hex. This uses two B3D-WP-02a-02 sub-contexts (contrast-by-r, contrast) and P-8 numbers, which already round-trip f64 exactly.
- **B3D-WP-05a-93**: Lane recommended MortalityCapture on BackgroundMortality only. MaxDensity is also modelled mortality, and the GATE-GYM-FAM-01 extreme-density exploit acts through it, so both axes count.
- **B3D-WP-05b-09**: Lane (a) kept a refusing mill link. The plan verb is corrected to --chain cruise,scale instead, because the mill hop is §24.3's (BD-488, M3) and no code exists for the refusal.
- **B3D-WP-05b-16**: Lane recommended (a) plus a rule that regime names no §19-§20 type. The §19 part is dropped because regime's PriceBand trigger reads §19 observations (plan:3918-3919). The §20 ban is what check-layers already enforces.
- **B3D-WP-05b-17**: Lane recommended scale 12, saying it lies below the 40-halving resolution. B/flip_scale.py gives a resolution down to 7.6e-14, so this uses scale 14. The dimensionless unit is the existing units.toml Dimensionless "1" row, not a new one.
- **B3D-WP-05b-19**: Lane recommended MVC-0 or sealed-world types (with a possible BD-269 edge) and re-sizing strata when ρ > 0.3. This uses seeded synthetic in-box types (no edge) and pins the 5 contrasts. Per B/contrast01.py, adding types per stratum cannot restore the ρ = 0.3 operating point, so restatement recomputes the curve at ρ̂ with the thresholds unchanged.
- **B3D-WP-05b-22**: Lane proposed five edges. BD-887 → BD-780 is dropped as redundant (BD-887 → BD-221 → BD-780); four edges and three README interface rows remain.

## Undecided rows

None. Every row has a decision. Where a row depends on another lane's undecided row, only the WP-05 side is decided, and the row is listed below.

## Check against other lanes

Follow-ups that another lane's beads must carry. WP-01a/b, WP-02a/b, WP-00, WP-03 and LEAD-01..03 are accepted in B3_DECISIONS.md and were treated as decided; the WP-05 rows were checked against them. WP-04, WP-06, WP-07, WP-08, WP-11 and WP-15 have no draft in drafts/, so items for them are decided on the WP-05 side only.

### Check against WP-00

- B3D-WP-05a-05: BD-013 check-caps must support a module-scoped named rule (fit_no_io) with the extra bans and 516/8
- B3D-WP-05a-21: xtask oracle capture subcommand added by BD-153 uses xtask's standalone P-8 and L-01 code
- B3D-WP-05a-22: BD-010 writes FF-ORA-FVS as a candidate row (2027.1.1, digest absent; B3D-WP-00-16, -31); check-allowlist Oracle-package rule (FF-ORA tool names, FVS-sourced packages; 523)
- B3D-WP-05a-35: B3D-WP-00-13: the frozen gates.toml scope strings of COST-01a/01b bind the REFERENCE-HOST.md HostId

### Check against WP-03

- B3D-WP-05a-22: B3D-WP-03-44: BD-271 refuses 526 at intake when the capture's tool digest differs from FF-ORA-FVS
- B3D-WP-05a-29: sources.toml row and mirror for GTR SE-282 (Clark et al. 1991; T1 US federal) used by BD-155
- B3D-WP-05a-53: §33.4 EcoUnitCode definition (BD-090) under the WP-04 ruling
- B3D-WP-05a-65: an ingest bead under BD-119 that compiles per-stand TreeMap 2023 aggregates (sorted (tm_id, area_cm2) and species × 1-in TPA per tm_id, county support or coarser) from the BD-101 mirror and BD-132 coverage, with a named format id
- B3D-WP-05a-66: ingest supplies the dominant-area SSURGO forprod component site index per stand as a Transferred claim (NotObservable when sparse, 254)
- B3D-WP-05a-79: Which ≥ 2 RDA trials are mirrored follows B3D-WP-03-13 (the Data Lead names them in the Week-1 mirror manifest). Compiling RDA trial tables into a DataLineage::Trial corpus is an unassigned WP-03 ingest task, needed only when a card is upgraded to trial-calibrated.

### Check against WP-04

- B3D-WP-05a-01: EcoUnitCode builder: BD-700 reaches it only if BD-030 builds it (B3D-WP-04-02 option (a))
- B3D-WP-05a-53: EcoUnitCode meaning (B3D-WP-04-02, -03): this lane prefers EcoUnitCode = ECOMAP07 symbol; FiaPairRow takes the raw-symbol type either way
- cited, undecided: B3D-WP-04-02 and -03 (EcoUnitCode builder and meaning), read by BD-700, BD-166 and BD-169
- cited, undecided: B3D-WP-04-03 and -13, read by BD-161
- cited, undecided: B3D-WP-04-17, read by BD-171

### Check against WP-06

- B3D-WP-05a-91: The §20 builder of ContrastEvaluator<Money> in fforest-market::value must implement sub, add, signum and digest. No WP-06 bead names that builder (BD-202 and BD-203 are the §20 LEV and DCF beads).

### Check against WP-07

- B3D-WP-05a-93: BD-242 consumes the three newly pinned detector metrics as emitted; GrowthDetectorFinding is unchanged.

### Check against WP-08

- B3D-WP-05a-21: BD-271 intake recomputes FMT-ORACLE-1 inputs/outputs as derive_key("FMT-ORACLE-1/inputs"|"/outputs") over sorted [path, SHA-256] P-8 arrays

### Check against WP-11

- B3D-WP-05a-49: BD-385 GATE-RISK-ABS-01 derives its SeedRoot by the shared §12.4 domain rule

### Check against WP-15

- B3D-WP-05a-82: BD-488 maps DepletionEpoch into the K1 HarvestBooking at M3. No new edge: BD-488 reaches BD-164 through BD-189.

Accepted rows that WP-05 cites, and how the WP-05 rows follow them:

- B3D-WP-00-13 (= B3D-WP-02b-11): BD-007 seeds each gate row, and the WP-05 run beads (BD-156, BD-157, BD-158, BD-162, BD-165, BD-168) freeze scope and argv before their first run; B3D-WP-05a-35 binds the COST-01a/01b scope strings to the reference HostId.
- B3D-WP-00-28: BD-150 fills the fforest-growth placeholder and registers the fit_no_io rule (B3D-WP-05a-05).
- B3D-WP-00-16 and -31: FF-ORA-FVS stays a candidate row until pinned, so BD-153 capture refuses 526 until then (B3D-WP-05a-22).
- B3D-WP-03-14: the sqlite3 version and SHA-256 that BD-099 logs is the version on BD-179's fact receipts (B3D-WP-05b-11); BD-179 recomputes the counts under the §14 pair predicate.
- B3D-WP-03-35, -47 and -55: FIADB-derived artifacts keep the FiaTpoProtected label; FMT-FIAPAIR-1 roots join later manifests; BD-166 reads REAL cells as Real(u64) bits. No WP-05 row conflicts.
- B3D-WP-03-44: BD-153 and BD-155 read BD-106's oracle-sbom rows.
- B3D-WP-00-20: B3D-WP-05b-18's FMT-VERBS-1 row values follow its pattern; BD-300's validation may amend them.
- B3D-WP-02b-14: the inventory crate lists its CELL-EVID Custom record number in its CONTRACT.md (B3D-WP-05a-04).
- B3D-WP-02a-01 (the §12 binary rule, B3D-WP-05a-06), -11 (kernels.toml spelling, for the KernelRow that B3D-WP-05a-49 takes `kernel` from) and -19 (replicate keys K_n, which B3D-WP-05a-49 composes with).

## Named interface rows for planning/beads/README.md (B3D-WP-05b-22; the lead adds them)

| Bead | Meaning | Why it is an interface |
|---|---|---|
| BD-780 | `fforest-belief` M2 crate unlock: `fforest-growth::inventory` moves in | WP-06's M2 VOI engine (BD-221) and portfolio write into the moved inventory module |
| BD-781 | `fforest-cards` M2 crate unlock: `fforest-growth::cards` moves in | WP-14's M2 drafts (BD-455) and parity table (BD-906) read the moved §32.5 card reader |
| BD-221 | §14.7 `VoiEstimate` engine (WP-06) | the M2 L-07 lift BD-188 (WP-05) checks parity on its VoiProblem and VoiEstimate |

## Verification (python3 -I build.py, scratch $BUILD_SSD/tmp/brconv/decider/WP-05/)

- EDITS: every `old` occurs exactly once in the live part when applied in file order, is unique in the part as it stands now, and no two edits overlap. Every plan+beads row with a plan part has its primary edit in EDITS. Two plan+beads rows have no edit of their own. B3D-WP-05b-22 is four depends+ patches, because the plan bead tables are generated from beads.tsv, plus three README rows. B3D-WP-05a-14 starts "Same as B3D-WP-05b-01", whose edit it shares. WP-01's verify_apply.py, run on these files, reports only 05b-22 for that reason.
- PATCHES: every `old` occurs once in the live beads.tsv field, applied in file order. depends+ rows add no cycle over beads.tsv ∪ the br blocks edges. Every patch has its (bead, req_id) ROUTE row.
- Milestones before and after all depends+ patches: changes [['BD-171', 'M1', 'M0']] (intended: BD-171 M1 → M0, B3D-WP-05a-68).
- check_ancestry on scratch copies (live beads.tsv vs patched; concatenated parts vs edited parts): ancestry: candidates=2 on 2 beads; ambiguous owners=0 -> $BUILD_SSD/tmp/brconv/decider/WP-05/checks/base/anc.md → ancestry: candidates=2 on 2 beads; ambiguous owners=0 -> $BUILD_SSD/tmp/brconv/decider/WP-05/checks/new/anc.md; new candidate lines: 0.
- check_ownership (same copies): ownership: candidates=6 (crate 0, verb 0, registry 6, layer 0) -> $BUILD_SSD/tmp/brconv/decider/WP-05/checks/base/own.md → ownership: candidates=6 (crate 0, verb 0, registry 6, layer 0) -> $BUILD_SSD/tmp/brconv/decider/WP-05/checks/new/own.md.

