# Round 5, lane B (cod_1)

Lane B implements the core contract and dependency changes for rows 5, 6, 7, 13, 14 and 18. The pre-edit part copies
are in `$BUILD_SSD/tmp/r5_B/pre/`. Byte counts below attribute Lane B plan prose only, against those copies.
Shared hunks are counted once. Peer edits and bead TSV bytes are excluded.

| Probe row | Disposition | Plan locations and contract | Bead patches and new beads | Net B |
|---:|---|---|---|---:|
| 5 | Fixed | §0.5, §8.4, §12.4, §21.6, §23.4, §24.4, §25.4, §31.5 and App. H. WP-01 owns the cross-part DTOs, typed ids and their registry. | BD-030, BD-031, BD-163, BD-235, BD-380, BD-381, BD-478, BD-489, BD-501 | +124 |
| 6 | Fixed | §7.5, §12.4, §28.6, §31.5 and App. H.2. S0 owns canonical anchor bytes and Replay identity; S1 reads the committed heads. NL-10 tests exact world and scope. | BD-030, BD-044, BD-050, BD-064 | +859 |
| 7 | Fixed differently | §12.4 and App. H.2. The pre-CLI ledger example exercises put/get/verify, corrupt leaves and bad framing. The WP-01 exit provides the 218/8 refusal contract. | BD-061 adds BD-059, which reaches BD-040 | +306 |
| 13 | Fixed | §27.4, §27.6, §27.21, §28.6, §31.5 and App. H. The M1 world binds Landbase, family, lineage, canonical commitments and joint draws. The fitted hazard generator stays at M2, and OPEN-GYM-6 records the treatment default. | BD-230, BD-235, BD-236, BD-237, BD-332. The WP-06 and WP-09 exits supply the market wires and BD-300 validator. | +1,600 |
| 14 | Fixed differently, with source evidence OPEN | §10.9, §14.7 and App. H.2. Take the due roster from the pinned predecessor with evidenced rotation, then record a dated strict outcome addendum at first publication. OPEN-FCST-5 assigns the rotation and field-day bound to the data lead at M1. | New BD-560 under BD-296 and BD-299. BD-186 wraps the WP-08 API and BD-349 distinguishes registration from strict scoring. | +1,112 |
| 18 | Fixed differently | §10.6–§10.9, §28.14, §29.4, §31.5, §33.7, §33.9 and App. H. M0 ships the resolver schema, role refusal and leaves. M2 exercises public authorship and v1 settlement. | BD-018, BD-040, BD-108, BD-285, BD-300, BD-329, BD-391, BD-420, BD-431, BD-432 | +1,232 |

The named WP-01 exit meets row 7 without promoting an internal cross-WP dependency. For row 14 the registry owns the
roster API and the growth CLI consumes it, so the audit does not need the growth CLI. The source table check confirmed
the meanings of PLOT_STATUS_CD, PREV_PLT_CN and the measurement fields. The candidate/reference Brier loss bound and
the pre-season contract are design choices. C052 supplies the eligibility rule. [USFS FIADB Database Description, v9.3](https://research.fs.usda.gov/sites/default/files/2024-12/wo-v9-3_dec2024_ug_fiadb_database_description_nfi.pdf)

BD-420 already consumes the WP-03 exit and would cycle if made a prerequisite of BD-108. The row 18 split freezes the
verb wire in BD-018, supplies 330 from BD-040 and gives BD-108 the launch resolver rows. BD-420 and BD-431 consume them
at M2. G-PUBAUTH exercises the existing public-lane `forecast register` entry point.

## Routed names

The §12.4 table defines 179 routed newtypes. Two routed names were replaced in their consumers. The other 16 routed
types are defined at their owner. Names and registry support account for +5,922 B in the budget.

- `SubjectRef`. §12.4 wraps `Digest32`.
- `ForecastRef`. §12.4 wraps `Digest32`.
- `JustificationId`. §12.4 wraps `Digest32`.
- `ProjectionPolicyId`. §12.4 wraps `Digest32`.
- `CalibRecordId`. §12.4 wraps `Digest32`.
- `VintageSplitId`. §12.4 wraps `Digest32`.
- `CodeClassId`. §12.4 wraps `String`.
- `CodeId`. §12.4 wraps `String`.
- `AoaId`. §12.4 wraps `Digest32`.
- `EstimatorId`. §12.4 wraps `String`.
- `MethodEditionId`. §12.4 wraps `String`.
- `RegionId`. §12.4 wraps `String`.
- `RoundingSiteId`. §12.4 wraps `String`.
- `ClusterId`. §12.4 wraps `String`.
- `StandId`. §12.4 wraps `String`.
- `ParcelId`. §12.4 wraps `String`.
- `SmzId`. §12.4 wraps `String`.
- `BasketId`. §12.4 wraps `String`.
- `OwnershipId`. §12.4 wraps `String`.
- `FamilyDigest`. §12.4 wraps `Digest32`.
- `DrawId`. §12.4 wraps `Digest32`.
- `MixRuleId`. §12.4 wraps `String`.
- `EvalId`. §12.4 wraps `String`.
- `GridId`. §12.4 wraps `String`.
- `InputManifestDigest`. §12.4 wraps `Digest32`.
- `ResolverId`. §12.4 wraps `String`.
- `LaneId`. §12.4 wraps `String`.
- `MeasurementId`. §12.4 wraps `String`.
- `BuildDigest`. §12.4 wraps `Digest32`.
- `RegistryRef`. §12.4 wraps `String`.
- `VerbId`. §12.4 wraps `String`.
- `RoleId`. §12.4 wraps `String`.
- `TypedId`. §12.4 wraps `String`.
- `SchemaId`. §12.4 wraps `String`.
- `CertRef`. §12.4 wraps `Digest32`.
- `ReceiptRef`. §12.4 wraps `Digest32`.
- `KeyId`. §12.4 wraps `Digest32`.
- `SemanticsDigest`. §12.4 wraps `Digest32`.
- `SeedPlanId`. §12.4 wraps `Digest32`.
- `KernelRef`. §12.4 wraps `String`.
- `ReleaseId`. §12.4 wraps `String`.
- `ModelId`. §12.4 wraps `String`.
- `SessionId`. §12.4 wraps `String`.
- `SeriesId`. §12.4 wraps `String`.
- `InstitutionId`. §12.4 wraps `String`.
- `PersonId`. §12.4 wraps `String`.
- `BaselineId`. §12.4 wraps `String`.
- `EdgeId`. §12.4 wraps `String`.
- `SoilComponentId`. §12.4 wraps `String`.
- `ExternalOpeningId`. §12.4 wraps `String`.
- `NodeId`. §12.4 wraps `String`.
- `MarketNodeId`. §12.4 wraps `String`.
- `ProvenanceRef`. §12.4 wraps `Digest32`.
- `SourceRef`. §12.4 wraps `Digest32`.
- `ClimateDrawRef`. §12.4 wraps `Digest32`.
- `RealizationIdx`. §12.4 wraps `u32`.
- `CardRef`. §12.4 wraps `Digest32`.
- `SupportRef`. §12.4 wraps `Digest32`.
- `CorpusId`. §12.4 wraps `Digest32`.
- `GrowthFamilyId`. §12.4 wraps `Digest32`.
- `ParamVecRef`. §12.4 wraps `Digest32`.
- `PriorSetRef`. §12.4 wraps `Digest32`.
- `ObsModelRef`. §12.4 wraps `Digest32`.
- `TallyRef`. §12.4 wraps `Digest32`.
- `MetricsRef`. §12.4 wraps `Digest32`.
- `CoverageRef`. §12.4 wraps `Digest32`.
- `PlotId`. §12.4 wraps `String`.
- `EventRef`. §12.4 wraps `Digest32`.
- `EvaluatorId`. §12.4 wraps `Digest32`.
- `ProductEnvelopeRef`. §12.4 wraps `Digest32`.
- `RegimeId`. §12.4 wraps `Digest32`.
- `SnapshotDigest`. §12.4 wraps `Digest32`.
- `QuantityId`. §12.4 wraps `String`.
- `ObligationRef`. §12.4 wraps `Digest32`.
- `StandSliceRef`. §12.4 wraps `Digest32`.
- `RegimeContrastRef`. §12.4 wraps `Digest32`.
- `UnitColumnRef`. §12.4 wraps `Digest32`.
- `ScenarioFamilyRef`. §12.4 wraps `Digest32`.
- `RegimeColumnRef`. §12.4 wraps `Digest32`.
- `RefusalRef`. §12.4 wraps `Digest32`.
- `RecourseRef`. §12.4 wraps `Digest32`.
- `RequirementRef`. §12.4 wraps `Digest32`.
- `ModellingDecisionRef`. §12.4 wraps `Digest32`.
- `StageId`. §12.4 wraps `String`.
- `BoundaryId`. §12.4 wraps `String`.
- `EnergyRef`. §12.4 wraps `String`.
- `OutletRef`. §12.4 wraps `String`.
- `WcModelRef`. §12.4 wraps `Digest32`.
- `CashPathRef`. §12.4 wraps `Digest32`.
- `SpeciesId`. §12.4 wraps `String`.
- `ScheduleId`. §12.4 wraps `String`.
- `GateRecordRef`. §12.4 wraps `Digest32`.
- `SurfaceRef`. §12.4 wraps `Digest32`.
- `GradeId`. §12.4 wraps `String`.
- `StreamId`. §12.4 wraps `String`.
- `RegionRef`. §12.4 wraps `String`.
- `RampRef`. §12.4 wraps `Digest32`.
- `NodeRef`. §12.4 wraps `String`.
- `ExposureRef`. §12.4 wraps `Digest32`.
- `CurveRef`. §12.4 wraps `Digest32`.
- `ScenarioPathRef`. §12.4 wraps `Digest32`.
- `EntityId`. §12.4 wraps `String`.
- `ContractId`. §12.4 wraps `String`.
- `PolicyRef`. §12.4 wraps `Digest32`.
- `AssetRef`. §12.4 wraps `String`.
- `EntityGraphRef`. §12.4 wraps `Digest32`.
- `CorridorRef`. §12.4 wraps `Digest32`.
- `TornadoRef`. §12.4 wraps `Digest32`.
- `RefClassRef`. §12.4 wraps `String`.
- `RightsBundleRef`. §12.4 wraps `Digest32`.
- `TrancheId`. §12.4 wraps `String`.
- `ScenarioIndexRef`. §12.4 wraps `Digest32`.
- `GateRef`. §12.4 wraps `String`.
- `MonitorRef`. §12.4 wraps `Digest32`.
- `UuTermRef`. §12.4 wraps `Digest32`.
- `MarketEventRef`. §12.4 wraps `Digest32`.
- `QuoteBookId`. §12.4 wraps `Digest32`.
- `TractId`. §12.4 wraps `String`.
- `PlanLineId`. §12.4 wraps `String`.
- `RecipientRef`. §12.4 wraps `String`.
- `ActionClassId`. §12.4 wraps `String`.
- `ValueChangeRef`. §12.4 wraps `Digest32`.
- `MetricRef`. §12.4 wraps `String`.
- `AgentId`. §12.4 wraps `String`.
- `AnalysisRegionId`. §12.4 wraps `String`.
- `EventId`. §12.4 wraps `Digest32`.
- `DisturbancePathId`. §12.4 wraps `Digest32`.
- `BenchmarkCaseId`. §12.4 wraps `Digest32`.
- `SurveyId`. §12.4 wraps `String`.
- `KernelId`. §12.4 wraps `String`.
- `CapacityPathId`. §12.4 wraps `Digest32`.
- `CoverClassId`. §12.4 wraps `String`.
- `TerrainClassId`. §12.4 wraps `String`.
- `ProjectId`. §12.4 wraps `String`.
- `BundleId`. §12.4 wraps `Digest32`.
- `InterventionId`. §12.4 wraps `Digest32`.
- `GeomRef`. Replaced by §13.4 FootprintRef in rights, obligation, depletion and work-order consumers.
- `StateId`. §12.4 wraps `String`.
- `PermitId`. §12.4 wraps `String`.
- `SignatureActId`. §12.4 wraps `String`.
- `ObligationId`. §12.4 wraps `Digest32`.
- `RegimePathId`. §12.4 wraps `Digest32`.
- `ConditionId`. §12.4 wraps `String`.
- `PartyId`. §12.4 wraps `String`.
- `MillId`. Replaced by MarketNodeId in both field consumers.
- `LoadId`. §12.4 wraps `String`.
- `BlockId`. §12.4 wraps `String`.
- `RowRef`. §12.4 wraps `Digest32`.
- `ColumnRef`. §12.4 wraps `String`.
- `UntrustedRef`. §12.4 wraps `Digest32`.
- `SpecId`. §12.4 wraps `Digest32`.
- `TaxRuleId`. §12.4 wraps `String`.
- `AccountId`. §12.4 wraps `String`.
- `FilerId`. §12.4 wraps `String`.
- `QtpId`. §12.4 wraps `String`.
- `TransferId`. §12.4 wraps `String`.
- `InterpreterDigest`. §12.4 wraps `Digest32`.
- `TaskContractDigest`. §12.4 wraps `Digest32`.
- `SlateDigest`. §12.4 wraps `Digest32`.
- `ContinuationDigest`. §12.4 wraps `Digest32`.
- `WeightsDigest`. §12.4 wraps `Digest32`.
- `ControllerDigest`. §12.4 wraps `Digest32`.
- `BoundRef`. §12.4 wraps `Digest32`.
- `CanonicalTermsDigest`. §12.4 wraps `Digest32`.
- `HumanId`. §12.4 wraps `String`.
- `ServiceId`. §12.4 wraps `String`.
- `FormatId`. §12.4 wraps `String`.
- `KillSwitchRef`. §12.4 wraps `String`.
- `EffectDigest`. §12.4 wraps `Digest32`.
- `WitnessDigest`. §12.4 wraps `Digest32`.
- `DecisionCardRef`. §12.4 wraps `Digest32`.
- `CharterId`. §12.4 wraps `Digest32`.
- `LossRef`. §12.4 wraps `Digest32`.
- `NationId`. §12.4 wraps `String`.
- `FundId`. §12.4 wraps `String`.
- `WallId`. §12.4 wraps `String`.
- `NdaId`. §12.4 wraps `Digest32`.
- `AccessEventId`. §12.4 wraps `Digest32`.
- `SectionId`. §12.4 wraps `String`.
- `BuildId`. §12.4 wraps `Digest32`.
- `JobId`. §12.4 wraps `String`.
- `CodeClass`. §7.4 checked class/member pair.
- `UnknownWhy`. §8.4 enum for the registered absence of evidence, crosswalk, mirror or record.
- `Fips`. §9.4 five ASCII county-code digits, preserving leading zeros.
- `Fallback`. §11.4 active kill and reason.
- `Warning`. §11.4 code and sanitized message.
- `Url`. §12.4 validated absolute URI with exact bytes.
- `ProbeKind`. §27.4 growth-versus-cruise-bias probe.
- `Share`. §27.4 exact Ratio checked in [0,1].
- `ClimateShift`. §27.4 registered driver and multiplier.
- `ObsBias`. §27.4 measurement id and multiplier.
- `RuleChange`. §27.4 rule edition and effective time.
- `TierPolicy`. §27.4 tier and interpreter entry index.
- `ExceptionHook`. §27.4 refusal trigger and registered DAG entry.
- `Reason`. §27.4 public-safe code and optional evidence claim.
- `SharedResource`. §28.6 typed quota, route, crew, venue or ancestor-budget key.
- `Cursor`. §29.8 digest of frozen read scope and resume key.

## Sweep

- BD-043 → BD-100, fixed. Replaced the bead citation with the §33.5–§33.6 ingest boundary. WP-01 tests Support with core inputs.
- BD-248 → BD-263, fixed. Assert the other task key's index is unchanged on the frozen ledger. This isolation check can run before the other task's gate.
- BD-296 → BD-186, fixed. Introduced BD-560 as the registrar, wired it through WP-08, and made the growth CLI a consumer.
- BD-400 → BD-391, fixed. Added the same-WP dependency for the label wall refusals, including 301.
- BD-273 → BD-277, fixed. Made the S1-to-K4 score-value projection explicit in §10.6 and §31.5. K4 fixtures exercise values directly.
- M0 data provenance and M2 sharing. BD-030 now builds Label, SubjectScope and licence DTOs for M0. BD-093 and BD-400 consume them.
- K4 world ownership. BD-230 verifies early gym wire types; BD-235 builds the market-bearing WorldSpec at M1.
- Registry schemas. BD-032, BD-048 and BD-238 own typed unit, reference-class and baseline rows. App. H points to their schemas; the NIPF variant uses the same baseline digest.
- ID sweep. Consolidated the field bucking SpecId in §12.4. P3C consumes the same key; footprint and market-node aliases were removed from the design.
- Registry and gate audit. Checked the revised IDs, truth family, resolver, forecast settlement and FIA gate inputs against their owners. The remaining kernel registry ownership sits with §31 (OPEN-DET-1); named signature-act policy remains with OPEN-AUTH-2.

## Byte accounting

| Plan part | Lane B net B |
|---|---:|
| P01_lead | +104 |
| P2 | +9,056 |
| P3A | +156 |
| P3C | −638 |
| P4 | +2,718 |
| P5A | +302 |
| P5B | +661 |
| PH_appendixH_lead | −386 |
| **Total** | **+11,973** |

The names/definition allocation is +5,922 B and the separate sweep allocation is +818 B. The total fits LD-4's
+12,000 B limit.

## Verification

| Check | Result |
|---|---|
| `verify_all.py` | Exit 0, VERIFY clean |
| Assemble and registers | Output, check-only and register generation each reported 0 problems |
| Xrefs | 0 unresolved sections, IDs, verbs or uncited required IDs |
| Bead graph | 512 beads and 1,574 edges, 0 cycles, 0 warnings |
| Type check | 0 undefined names globally and 0 in the Lane B set |
| Ancestry | 0 candidates globally and on Lane B beads |
| Lane B repro | 26 checks with the assembled plan, seed 20261128, drift=0 |
| Prior repros and Appendix D | 10 scripts reported drift=0 |

The check output and assembled plan are in `$BUILD_SSD/tmp/r5_B/verify/`. These are plan and graph checks.

## Lead and cross-lane handoff

- The BD-030 / ForestTime exclusion in `ancestry_allow.tsv` is stale because BD-031 is already an ancestor. That shared file is outside the lane's TSV remit.
- Row 11 owns BD-163's separate BD-181 layer edge. The Lane B patch supplies RegimeId and leaves the row 11 edge change to Lane C.
- OPEN-FCST-5 needs a pinned rotation and first field-day bound. Until then, the real FIA gate records Pending.
