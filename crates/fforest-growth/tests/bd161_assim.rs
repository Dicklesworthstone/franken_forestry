//! Integration tests for `BD-161` (§14.4, §14.7, `ADR-GROW-05`, `INV-GROW-7`,
//! `B3D-WP-05a-60..69`, `-100`, `-102`, `B3D-LEAD-21e`): `FMT-MEAS-1` registry parsing and
//! digest-checked `ObsLawSpec` resolution, canonical P-8 tally & stem schemas, the five
//! `ObservationOperator` implementations and all seven §27.4 `ObservationStress` modes,
//! `KA-OBS-LAW` matched-vs-unmatched treatment-effect check, `LandbaseView` site wiring,
//! `TreeMapStandPrior` G-DATA-OBS guards and exact area-weighted component selection,
//! `stand_level` 64-list card admission, atomic observed-treatment recording (`None` 4th element),
//! `R_s = 1` tally regeneration, `R_s = 8` particle reweight/resample+jitter, thread/order
//! invariance, source-level `INV-GROW-7` operator count, and a matched mini-SBC calibration check.

use fforest_core::canonical;
use fforest_core::data_contract::{
    EcoUnitCode, EvidenceMethod, FvsSnEcoUnit, PackedDamage, ProductRecord, SpeciesCode,
    TerrainThresholds, TreeMapStandPrior,
};
use fforest_core::ids::{
    AoaId, CardRef, CellId, ClaimId, ClaimRef, CorpusId, CoverageRef, Digest32, EventRef,
    FamilyDigest, FootprintRef, GrowthFamilyId, HostId, LandbaseId, MarketNodeId, MemberId,
    MethodEditionId, MetricsRef, ObsModelRef, ParamVecRef, PlotId, PriorSetRef, RealizationIdx,
    ScaleTicketRef, SourceId, SourceRef, SpecHash, StandId, SupportRef, TallyRef, TenantId,
    TruthCommitment, UnitId, WorldId, WorldKind,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
use fforest_core::lift::det;
use fforest_core::lift::hash::hash_bytes;
use fforest_core::rand::{self, PhiloxKey};
use fforest_core::refusal::{
    REF_109, REF_119, REF_143, REF_218, REF_254, REF_255, REF_256, REF_527, REF_700, REF_704,
    REF_706, REF_709, REF_710, REF_714, Refusal,
};
use fforest_core::time::{ForestTime, VintageRef};
use fforest_core::units::{
    BasisSet, BasisTag, DistSpec, EvidenceClass, ExactQty, Interval, Known, MeasUnit, MeasurandId,
    MoistureBasis, ProductClass, QtyValue, QuantityKind, UnknownWhy,
};
use fforest_growth::cards::{
    ClimateClassSet, GrowthValidity, InteractionRule, RegimeClassSet, ReleaseSupport, ResponseCard,
    ResponseForm, ResponseTarget, StandLevelResponse, StandResponseMetric, TreatmentKind,
};
use fforest_growth::families::{
    AxisMember, AxisSelection, CoherenceMode, DataLineage, FluxAxis, FormLineage, WorldDraw,
};
use fforest_growth::inventory::assimilate::{
    AssimilateInputs, EvidenceBodies, ParticleLogLiks, R8Posterior, assimilate_r8, R1RegenConfig, R8UpdateConfig,
    ScaleAssimContext, StandAssimItem, assimilate, regenerate_r1_from_tally, reweight_resample_r8,
};
use fforest_growth::inventory::draws::{SiteIndexClaim, standard_normal};
use fforest_growth::inventory::measurements::{
    CruiseTally, HarvesterStem, MeasurementRow, Measurements, MeasurementsError, ObsLawSpec,
    ObservationStressKind, StemFile, StemLog, TallyTree, UNIT_FOOT, UNIT_INCH, exact_qty_to_f64,
    parse_decimal_exact,
};
use fforest_growth::inventory::obs::{
    CruiserBias, CruiseOperator, DbhIn, DbhSdIn, DispersionShape, GreenDensityTonsPerFt3,
    HarvesterStemsOperator, HeightFt, K_BA_FT2_PER_IN2, LogSd, LotVolumes, MeanRate,
    MoistureFraction, ObservationOperator, RelativeTolerance, RemovalsFt3Ac, ScaleMcBias,
    ScaleTicketOperator, StandAreaAc, StandLevelRatios, SupportFactor, TpaAc, TreeMapOperator,
    admit_stand_level_card, apply_observed_treatment, cruise_expected_count,
    effective_planting_density_tpa, mc_wet_to_dry, negbin_log_pmf, negbin_mean_var, sample_negbin,
};
use fforest_growth::inventory::site::{
    SiteLoadInputs, admit_treemap_claim, check_axis_members_for_site, dbh_class_midpoint_in,
    decode_treemap_prior, draw_treemap_component, refuse_absence_coerced_to_zero,
    require_fvs_sn_eco_unit, site_draw_from_landbase,
};
use fforest_growth::inventory::{
    BeliefScope, BeliefSpec, Evidence, EvidenceCut, RealizationSet, UNIT_ACRE, UNIT_SHORT_TON,
};
use fforest_growth::state::{
    ContentHash, Design, ListKey, ObsBiasDraw, PackedDefect, PackedOrigin, RecordStage, SeedRoot,
    StagedRecord, StockClass, TreatmentHistory, TreeListKey, TreeOrigin, WorldTreeSlab,
};
use fforest_landbase::{
    Adjacency, AreaGis, CellTerrain, Coverage, CoverageAtom, CrsCode, EcoCrosswalk,
    ExternalOpening, FaceId, FaceIncidence, HarvestUnit, Knownness, LandbaseManifest, LandbaseView,
    LocalMetricSpec, MarketAttach, OpeningRecord, Producer, RouteRead, SimEcoDefault, StandSite,
    TerrainRead, UnitRef, UnitTerrain, VerticalRef, Vintage, fvs_sn_for_stand, sim_eco_default,
};
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

const PROD_MEASUREMENTS: &str = include_str!("../../../registries/measurements.toml");
const FIX_MEASUREMENTS: &str = include_str!("fixtures/assim/measurements.toml");
const STRESS_MEASUREMENTS: &str = include_str!("fixtures/assim/measurements_stress.toml");

fn ts(s: &str) -> ForestTime {
    ForestTime::from_str(s).unwrap()
}

fn sid(s: &str) -> StandId {
    StandId::new(s).unwrap()
}

fn mid(s: &str) -> MemberId {
    MemberId::new(s).unwrap()
}

fn d32(tag: &str) -> Digest32 {
    Digest32::derive("test/bd161", tag.as_bytes())
}

fn test_key(domain: &str) -> PhiloxKey {
    rand::seed_root(domain, 7).1
}

fn green_basis() -> BasisSet {
    let mut b = BasisSet::new();
    b.insert(BasisTag::Green);
    b
}

fn dummy_measurand() -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("test-v1").unwrap(),
        BasisSet::new(),
    )
    .unwrap()
}

fn dummy_claim_ref() -> ClaimRef {
    ClaimRef {
        id: ClaimId(d32("claim-si")),
        assessment: None,
    }
}

fn fixture_registry() -> Measurements {
    Measurements::parse("fixtures/assim/measurements.toml", FIX_MEASUREMENTS.as_bytes())
        .expect("complete fixture registry parses")
}

fn stress_registry() -> Measurements {
    Measurements::parse(
        "fixtures/assim/measurements_stress.toml",
        STRESS_MEASUREMENTS.as_bytes(),
    )
    .expect("stress fixture registry parses")
}

fn single_stand_slab(stand: &str, rows: &[(u16, f32, f32, f32)]) -> (WorldTreeSlab, TreeListKey) {
    let origin = PackedOrigin::from_year(TreeOrigin::Planted, 2010).unwrap();
    let mut stage = RecordStage::with_capacity(rows.len());
    for (i, &(sp, dbh, ht, tpa)) in rows.iter().enumerate() {
        stage.push(StagedRecord {
            rec_id: (i as u32) + 1,
            species: SpeciesCode(sp),
            origin,
            dbh_in: dbh,
            ht_ft: ht,
            tpa,
            cr_pct: 50,
            defect: PackedDefect(0),
            damage: PackedDamage(0),
        });
    }
    let st = sid(stand);
    let lk = ListKey {
        r: RealizationIdx(0),
        j: 0,
        stand: st.clone(),
    };
    let tk = TreeListKey {
        realization: 0,
        particle: 0,
        stand: st,
    };
    let slab = WorldTreeSlab::from_lists_with_slack(vec![(lk, stage)], 0).unwrap();
    (slab, tk)
}

fn make_stage(rows: &[(u16, f32, f32, f32)]) -> RecordStage {
    let origin = PackedOrigin::from_year(TreeOrigin::Planted, 2010).unwrap();
    let mut stage = RecordStage::with_capacity(rows.len());
    for (i, &(sp, dbh, ht, tpa)) in rows.iter().enumerate() {
        stage.push(StagedRecord {
            rec_id: (i as u32) + 1,
            species: SpeciesCode(sp),
            origin,
            dbh_in: dbh,
            ht_ft: ht,
            tpa,
            cr_pct: 50,
            defect: PackedDefect(0),
            damage: PackedDamage(0),
        });
    }
    stage
}

fn world_draw(r: u32, cruiser: f32, scale_mc: f32) -> WorldDraw {
    WorldDraw {
        r: RealizationIdx(r),
        members: AxisSelection::new(vec![(FluxAxis::DiameterGrowth, mid("m-a"))]).unwrap(),
        coherence: CoherenceMode::CoherentJoint,
        params: ParamVecRef(d32(&format!("param-{r}"))),
        biases: ObsBiasDraw {
            cruiser,
            scale_mc,
            lidar: 0.0,
        },
        spatial: None,
    }
}

fn sample_manifest() -> LandbaseManifest {
    LandbaseManifest {
        crs: CrsCode("EPSG:5070".to_owned()),
        vertical_ref: VerticalRef {
            datum: "NAVD88".to_owned(),
            units: "m".to_owned(),
            epoch: None,
        },
        metric: LocalMetricSpec {
            max_scale_anisotropy_ppm: 500,
            max_tile_convergence_var_ddeg: 5,
            slope_err_permille: 2,
        },
        cell_m: 30,
        tile_cells: 1024,
        terrain_subgrid_m: None,
        convergence: Vec::new(),
        inputs: Vec::new(),
        producer: Producer::FforestGeo {
            version: "0.0.0-test".to_owned(),
        },
        grid_origin_mm: [0, 0],
        transforms: Vec::new(),
        tolerances: [100, 50, 500, 1000],
        horizon_start: ts("2020-01-01T00:00:00.000000Z"),
    }
}

struct StubLandbase {
    id: LandbaseId,
    manifest: LandbaseManifest,
    sites: BTreeMap<String, StandSite>,
    sim_default: Option<SimEcoDefault>,
}

impl StubLandbase {
    fn new(id_tag: &str, sites: Vec<StandSite>, sim_default: Option<SimEcoDefault>) -> Self {
        let map = sites
            .into_iter()
            .map(|s| (s.stand.as_str().to_owned(), s))
            .collect();
        Self {
            id: LandbaseId(d32(id_tag)),
            manifest: sample_manifest(),
            sites: map,
            sim_default,
        }
    }
}

impl LandbaseView for StubLandbase {
    fn landbase_id(&self) -> LandbaseId {
        self.id
    }
    fn manifest(&self) -> &LandbaseManifest {
        &self.manifest
    }
    fn knownness(&self, u: UnitRef) -> Knownness {
        Knownness {
            unit: u,
            terrain: Known::Unknown(UnknownWhy::NoEvidence),
            openings: Known::Unknown(UnknownWhy::NoEvidence),
            topology: Known::Unknown(UnknownWhy::NoEvidence),
            openings_known_from: self.manifest.horizon_start,
        }
    }
    fn coverage(&self, _u: UnitRef) -> Known<Vec<Coverage>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn atoms(&self, _c: CellId) -> Known<Vec<CoverageAtom>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn area_gis(&self, _u: UnitRef) -> Known<AreaGis> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn footprint_atoms(&self, _f: &FootprintRef) -> Known<Vec<(CellId, u16, u32)>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn resolve_support(
        &self,
        _s: &fforest_claim::claim::support::SpatialSupport,
    ) -> Result<Vec<(CellId, u16, u32)>, Refusal> {
        Ok(Vec::new())
    }
    fn cell_terrain(&self, _c: CellId) -> Known<CellTerrain> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn unit_terrain(&self, _u: UnitRef) -> Known<UnitTerrain> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn terrain_class(
        &self,
        _u: UnitRef,
        _w: &WorldKind,
        _t: Option<&TerrainThresholds>,
    ) -> Known<TerrainRead> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn stand_site(&self, s: StandId) -> Known<StandSite> {
        self.sites
            .get(s.as_str())
            .cloned()
            .map_or(Known::Unknown(UnknownWhy::NoEvidence), Known::Is)
    }
    fn harvest_unit(&self, _id: UnitId) -> Known<HarvestUnit> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn harvest_unit_class(
        &self,
        _id: UnitId,
        _w: &WorldKind,
        _t: Option<&TerrainThresholds>,
    ) -> Known<TerrainRead> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn stand_footprint(&self, _s: StandId) -> Known<FootprintRef> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn fvs_sn_eco_unit(
        &self,
        s: StandId,
        x: &EcoCrosswalk,
        w: &WorldKind,
    ) -> Known<(FvsSnEcoUnit, EvidenceClass)> {
        let Some(site) = self.sites.get(s.as_str()) else {
            return Known::Unknown(UnknownWhy::NoEvidence);
        };
        fvs_sn_for_stand(site, x, w, self.sim_default.as_ref(), EvidenceClass::Derived)
    }
    fn adjacency(&self, _u: UnitRef) -> Known<Vec<Adjacency>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn face_incidence(&self, _f: FaceId) -> Known<Vec<FaceIncidence>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn openings(&self, _u: UnitRef) -> Known<Vec<OpeningRecord>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn external_openings(&self) -> Known<Vec<ExternalOpening>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn market_attach(&self, _n: MarketNodeId) -> Known<MarketAttach> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn route(&self, _from: UnitId, _to: MarketNodeId, _month: u8) -> Known<RouteRead> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
}

#[derive(Default)]
struct MapBodies {
    tallies: BTreeMap<[u8; 32], Vec<u8>>,
    stems: BTreeMap<[u8; 32], Vec<u8>>,
    treemaps: BTreeMap<[u8; 32], Vec<u8>>,
    oracle: BTreeSet<[u8; 32]>,
    projections: BTreeSet<[u8; 32]>,
}

impl EvidenceBodies for MapBodies {
    fn tally_bytes(&self, r: &TallyRef) -> Option<&[u8]> {
        self.tallies.get(&r.0.0).map(Vec::as_slice)
    }
    fn stem_bytes(&self, r: &ContentHash) -> Option<&[u8]> {
        self.stems.get(&r.0).map(Vec::as_slice)
    }
    fn treemap_bytes(&self, r: &CoverageRef) -> Option<&[u8]> {
        self.treemaps.get(&r.0.0).map(Vec::as_slice)
    }
    fn is_oracle_source(&self, digest: &Digest32) -> bool {
        self.oracle.contains(&digest.0)
    }
    fn is_projection_digest(&self, digest: &Digest32) -> bool {
        self.projections.contains(&digest.0)
    }
}

fn sample_validity() -> GrowthValidity {
    GrowthValidity {
        site_index: Interval::new(50.0, 90.0).unwrap(),
        age_y: Interval::new(5.0, 60.0).unwrap(),
        dbh_in_max: 24.0,
        ba_ft2_ac: Interval::new(10.0, 220.0).unwrap(),
        sdi_max: 450.0,
        release: ReleaseSupport::new(vec![(12, 0), (14, 1)], d32("rel")).unwrap(),
        regimes: RegimeClassSet(BTreeSet::from(["planted-pine".to_owned()])),
        climate: ClimateClassSet(BTreeSet::from(["gulf-plain".to_owned()])),
        support: SupportRef(d32("sup")),
    }
}

fn sample_response_card(
    kind: TreatmentKind,
    dose_unit: Option<MeasUnit>,
    stand_level: Option<StandLevelResponse>,
) -> ResponseCard {
    let dose = dose_unit.map(|unit| QtyValue {
        v: 600.0,
        unit,
        bases: BasisSet::new(),
    });
    ResponseCard::new(
        kind,
        ResponseTarget::TotalEffect,
        dose,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(1, 1.15)]),
        Interval::new(1.05, 1.25).unwrap(),
        5,
        None,
        sample_validity(),
        SourceRef(d32("card-src")),
        EvidenceClass::ModelledCalibrated,
        stand_level,
    )
    .expect("valid response card")
}

fn belief_spec_and_set(lb_id: LandbaseId, w: u16, r_stand: u8, stand: &str) -> (EvidenceCut, BeliefSpec, RealizationSet) {
    let cut = EvidenceCut::from_event_digests(ts("2027-01-01T00:00:00.000000Z"), lb_id, &[]);
    let spec = BeliefSpec::new(
        cut.clone(),
        GrowthFamilyId(d32("fam")),
        PriorSetRef(d32("priors")),
        vec![ObsModelRef(d32("obs"))],
        SeedRoot([9u8; 32]),
        w,
        BeliefScope::SingleStand(sid(stand)),
        r_stand,
        Vec::new(),
        CoherenceMode::CoherentJoint,
    )
    .expect("valid belief spec");
    let draws: Vec<WorldDraw> = (0..u32::from(w)).map(|r| world_draw(r, 0.0, 0.0)).collect();
    let set = RealizationSet::freeze_for_spec(&spec, draws).expect("freeze set");
    (cut, spec, set)
}

#[test]
fn measurements_registry_roundtrip() {
    let prod = Measurements::parse("registries/measurements.toml", PROD_MEASUREMENTS.as_bytes())
        .expect("production measurements.toml must parse cleanly");
    assert_eq!(prod.rows().len(), 6);
    // Unfiled owner error-scale parameters fail closed with FFOREST-REF-714 (exit 3).
    for id in ["cruise-plot", "cruise-prism", "harvester-stems", "scale-ticket"] {
        let row = prod.get(id).expect("row exists");
        let err = row.check_complete().expect_err("unfiled param must refuse 714");
        assert_eq!(err.code(), REF_714, "row {id} got {err:?}");
        assert_eq!(err.exit().0, 3);
    }
    for id in ["treatment-record", "treemap-prior"] {
        prod.get(id).unwrap().check_complete().expect("no error scale required");
    }

    let fix = fixture_registry();
    for row in fix.rows() {
        row.check_complete().expect("fixture row complete");
        let bytes = canonical::to_bytes(row).unwrap();
        let back: MeasurementRow = canonical::from_bytes(&bytes).unwrap();
        assert_eq!(*row, back);
    }

    // Planted §30.6 TOML subset violation (inline table) -> REF_527.
    let subset_bad = b"bad = { a = 1 }\n";
    let err = Measurements::parse("bad.toml", subset_bad).unwrap_err();
    assert!(matches!(err, MeasurementsError::Subset(_)));
    assert_eq!(err.to_refusal().code(), REF_527);

    // Unknown top-level key -> REF_218.
    let err = Measurements::parse("bad.toml", b"extra = \"x\"\n").unwrap_err();
    assert_eq!(err.to_refusal().code(), REF_218);

    // Unsorted row -> REF_218.
    let unsorted = r#"
[[measurement]]
id = "z-row"
design = "Scale"
cost_mantissa = "0"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "1111111111111111111111111111111111111111111111111111111111111111"
lead_days = 1
confounds_with = []

[[measurement]]
id = "a-row"
design = "Scale"
cost_mantissa = "0"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "1111111111111111111111111111111111111111111111111111111111111111"
lead_days = 1
confounds_with = []
"#;
    let err = Measurements::parse("unsorted.toml", unsorted.as_bytes()).unwrap_err();
    assert!(matches!(err, MeasurementsError::UnsortedRow { .. }));
    assert_eq!(err.to_refusal().code(), REF_218);

    // Duplicate id, self-reference, unresolved reference, negative scale, non-positive nb_shape.
    let dup = unsorted.replace("a-row", "z-row");
    assert!(matches!(
        Measurements::parse("dup.toml", dup.as_bytes()).unwrap_err(),
        MeasurementsError::DuplicateId { .. }
    ));
    let self_ref = r#"
[[measurement]]
id = "a-row"
design = "Scale"
cost_mantissa = "0"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "1111111111111111111111111111111111111111111111111111111111111111"
lead_days = 1
confounds_with = ["a-row"]
"#;
    assert!(matches!(
        Measurements::parse("self.toml", self_ref.as_bytes()).unwrap_err(),
        MeasurementsError::SelfRef { .. }
    ));
    let dangling = self_ref.replace("[\"a-row\"]", "[\"missing\"]");
    assert!(matches!(
        Measurements::parse("dangling.toml", dangling.as_bytes()).unwrap_err(),
        MeasurementsError::UnresolvedRef { .. }
    ));
    let neg_scale = r#"
[[measurement]]
id = "a-row"
design = "Scale"
cost_mantissa = "0"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "1111111111111111111111111111111111111111111111111111111111111111"
lead_days = 1
confounds_with = []

[[measurement.param]]
key = "tons_sd"
value = "-0.1"
unit = "short_ton"
"#;
    let err = Measurements::parse("neg.toml", neg_scale.as_bytes()).unwrap_err();
    assert!(matches!(err, MeasurementsError::InvalidScale { .. }));
    assert_eq!(err.to_refusal().code(), REF_218);
}

#[test]
fn m0_rows_six() {
    let prod = Measurements::parse("registries/measurements.toml", PROD_MEASUREMENTS.as_bytes())
        .unwrap();
    let ids: Vec<&str> = prod.rows().iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        vec![
            "cruise-plot",
            "cruise-prism",
            "harvester-stems",
            "scale-ticket",
            "treatment-record",
            "treemap-prior",
        ]
    );
    assert!(prod.get("scale-check").is_none());
    let prism = prod.get("cruise-prism").unwrap();
    assert_eq!(prism.param_f64("nb_shape").unwrap(), Some(4.0));
    assert_eq!(prism.param_f64("dbh_sd_in").unwrap(), Some(0.15));
}

#[test]
fn obs_law_spec_digest_mismatch_refused() {
    let reg = fixture_registry();
    let spec = reg.spec_for("cruise-plot").unwrap();
    assert_ne!(spec.id, spec.params);
    assert_eq!(reg.resolve(&spec).unwrap().id, "cruise-plot");

    let mut bad_params = spec.clone();
    bad_params.params.0[0] ^= 0xFF;
    let e = reg.resolve(&bad_params).unwrap_err();
    assert_eq!(e.code(), REF_218);
    assert_eq!(e.exit().0, 8);

    let mut bad_id = spec.clone();
    bad_id.id.0[0] ^= 0x01;
    assert_eq!(reg.resolve(&bad_id).unwrap_err().code(), REF_218);

    let mut bad_stress = spec.clone();
    bad_stress.stress = Some("Additive".to_owned());
    assert_eq!(reg.resolve(&bad_stress).unwrap_err().code(), REF_218);

    let mut extra_stress = spec.clone();
    extra_stress.stress = Some("AdditiveBias".to_owned());
    assert_eq!(reg.resolve(&extra_stress).unwrap_err().code(), REF_218);

    assert_eq!(reg.spec_for("no-such-row").unwrap_err().code(), REF_714);

    // Metadata-only diff leaves `law_changed == false`; param diff sets `law_changed == true`.
    let meta_toml = r#"
[[measurement]]
id = "scale-a"
design = "Scale"
cost_mantissa = "100"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "1111111111111111111111111111111111111111111111111111111111111111"
lead_days = 1
confounds_with = []

[[measurement.param]]
key = "tons_sd"
value = "0.8"
unit = "short_ton"

[[measurement]]
id = "scale-b"
design = "Scale"
cost_mantissa = "999"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "1111111111111111111111111111111111111111111111111111111111111111"
lead_days = 14
confounds_with = []

[[measurement.param]]
key = "tons_sd"
value = "0.8"
unit = "short_ton"

[[measurement]]
id = "scale-c"
design = "Scale"
cost_mantissa = "100"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "1111111111111111111111111111111111111111111111111111111111111111"
lead_days = 1
confounds_with = []

[[measurement.param]]
key = "tons_sd"
value = "1.2"
unit = "short_ton"
"#;
    let mreg = Measurements::parse("meta.toml", meta_toml.as_bytes()).unwrap();
    let sa = mreg.spec_for("scale-a").unwrap();
    let sb = mreg.spec_for("scale-b").unwrap();
    let sc = mreg.spec_for("scale-c").unwrap();
    assert!(!mreg.law_changed(&sa, &sb).unwrap());
    assert!(mreg.law_changed(&sa, &sc).unwrap());
}

#[test]
fn tally_and_stem_schemas() {
    let t1 = TallyTree {
        species: SpeciesCode(131),
        dbh_in: parse_decimal_exact("9.5", UNIT_INCH).unwrap(),
        ht_ft: Some(parse_decimal_exact("62.0", UNIT_FOOT).unwrap()),
        age_at_dbh_y: Some(18),
    };
    let t2 = TallyTree {
        species: SpeciesCode(131),
        dbh_in: parse_decimal_exact("10.0", UNIT_INCH).unwrap(),
        ht_ft: None,
        age_at_dbh_y: None,
    };
    let tally = CruiseTally {
        points: vec![None, Some(Vec::new()), Some(vec![t1.clone(), t2.clone()])],
    };
    let bytes = tally.to_p8_bytes().expect("9.5 sorts strictly before 10.0 numerically");
    let digest = tally.content_digest().unwrap();
    let decoded = CruiseTally::decode_checked(digest, &bytes).unwrap();
    assert_eq!(decoded, tally);
    assert!(decoded.points[0].is_none());
    assert_eq!(decoded.points[1].as_deref(), Some(&[][..]));

    let mut wrong_ref = digest;
    wrong_ref.0.0[0] ^= 1;
    assert_eq!(CruiseTally::decode_checked(wrong_ref, &bytes).unwrap_err().code(), REF_218);

    let unsorted = CruiseTally {
        points: vec![Some(vec![t2, t1])],
    };
    assert_eq!(unsorted.to_p8_bytes().unwrap_err().code(), REF_218);
    assert!(unsorted.sorted().to_p8_bytes().is_ok());

    let stems = StemFile {
        stems: vec![HarvesterStem {
            stem: 0,
            species: SpeciesCode(131),
            dbh_in: ExactQty::new(1125, 2, UNIT_INCH),
            length_ft: ExactQty::new(710, 1, UNIT_FOOT),
            logs: vec![StemLog {
                length_ft: ExactQty::new(320, 1, UNIT_FOOT),
                small_end_in: ExactQty::new(62, 1, UNIT_INCH),
            }],
        }],
    };
    let sbytes = stems.to_p8_bytes().unwrap();
    let sdig = stems.content_digest().unwrap();
    assert_eq!(StemFile::decode_checked(sdig, &sbytes).unwrap(), stems);
    let mut bad_sdig = sdig;
    bad_sdig.0[0] ^= 0x80;
    assert_eq!(StemFile::decode_checked(bad_sdig, &sbytes).unwrap_err().code(), REF_218);
}

#[test]
fn negbin_kat_mean2_shape4_var3_and_mc() {
    let mu = MeanRate(2.0);
    let k = DispersionShape(4.0);
    assert_eq!(negbin_mean_var(mu, k).unwrap(), (2.0, 3.0));
    let sum: f64 = (0..=200u32)
        .map(|n| det::exp(negbin_log_pmf(n, mu, k).unwrap()))
        .sum();
    assert!((sum - 1.0).abs() < 1.0e-12);

    let key = test_key("bd161/negbin-mc");
    let n_draws = 50_000u64;
    let mut s1 = 0.0_f64;
    let mut s2 = 0.0_f64;
    for slot in 0..n_draws {
        let x = f64::from(sample_negbin(&key, slot, mu, k).unwrap());
        s1 += x;
        s2 += x * x;
    }
    let mean = s1 / (n_draws as f64);
    let var = s2 / (n_draws as f64) - mean * mean;
    let se_mean = det::sqrt(3.0 / (n_draws as f64));
    assert!((mean - 2.0).abs() < 4.0 * se_mean, "mean={mean}");
    assert!((var - 3.0).abs() < 0.12, "var={var}");
}

#[test]
fn cruise_mean_prism_ba_over_baf() {
    let design = Design::Cruise {
        prism_baf: Some(10.0),
        plot_ac: None,
        points: 1000,
    };
    let expected = K_BA_FT2_PER_IN2 * 10.0 * 10.0 * 300.0 / 10.0;
    let mu = cruise_expected_count(&design, TpaAc(300.0), DbhIn(10.0), SupportFactor(1.0)).unwrap();
    assert!((mu - expected).abs() < 1.0e-12);

    let reg = fixture_registry();
    let spec = reg.spec_for("cruise-prism").unwrap();
    let (slab, tk) = single_stand_slab("S-1", &[(131, 10.0, 65.0, 300.0)]);
    let view = slab.stand(&tk).unwrap();
    let op = CruiseOperator::new(&reg);
    let sim = op.simulate(&view, &design, &spec, test_key("bd161/prism-mean")).unwrap();
    let tally = CruiseTally::from_p8_bytes(sim.body.as_deref().unwrap()).unwrap();
    let total: usize = tally.points.iter().flatten().map(Vec::len).sum();
    let emp = (total as f64) / 1000.0;
    let (_, var) = negbin_mean_var(MeanRate(mu), DispersionShape(4.0)).unwrap();
    let se = det::sqrt(var / 1000.0);
    assert!((emp - mu).abs() < 4.0 * se, "emp={emp} mu={mu} se={se}");

    let plot_design = Design::Cruise {
        prism_baf: None,
        plot_ac: Some(0.05),
        points: 10,
    };
    let mu_plot =
        cruise_expected_count(&plot_design, TpaAc(40.0), DbhIn(10.0), SupportFactor(1.0)).unwrap();
    let expected_plot = 40.0 * f64::from(0.05_f32);
    assert!((mu_plot - expected_plot).abs() < 1.0e-12);
    let exact_plot = Design::Cruise {
        prism_baf: None,
        plot_ac: Some(0.0625),
        points: 10,
    };
    assert_eq!(
        cruise_expected_count(&exact_plot, TpaAc(32.0), DbhIn(10.0), SupportFactor(1.0)).unwrap(),
        2.0
    );
}

#[test]
fn cruise_heights_median_unbiased() {
    let reg = fixture_registry();
    let spec = reg.spec_for("cruise-plot").unwrap();
    let design = Design::Cruise {
        prism_baf: None,
        plot_ac: Some(0.05),
        points: 1500,
    };
    let (slab, tk) = single_stand_slab("S-1", &[(131, 10.0, 70.0, 40.0)]);
    let view = slab.stand(&tk).unwrap();
    let op = CruiseOperator::new(&reg);
    let sim = op.simulate(&view, &design, &spec, test_key("bd161/ht-med")).unwrap();
    let tally = CruiseTally::from_p8_bytes(sim.body.as_deref().unwrap()).unwrap();
    let mut hts: Vec<f64> = tally
        .points
        .iter()
        .flatten()
        .flat_map(|pts| pts.iter())
        .map(|t| exact_qty_to_f64(t.ht_ft.unwrap(), "ht").unwrap())
        .collect();
    assert!(hts.len() > 2000);
    hts.sort_by(f64::total_cmp);
    let median = hts[hts.len() / 2];
    assert!((median - 70.0).abs() < 0.5, "median={median}");

    // Omitted heights drop cleanly from log_lik without penalty.
    let no_ht = CruiseTally {
        points: vec![Some(vec![TallyTree {
            species: SpeciesCode(131),
            dbh_in: parse_decimal_exact("10.0", UNIT_INCH).unwrap(),
            ht_ft: None,
            age_at_dbh_y: None,
        }])],
    };
    let d1 = Design::Cruise {
        prism_baf: None,
        plot_ac: Some(0.05),
        points: 1,
    };
    let ev = Evidence::CruisePlot {
        design: d1,
        tally: no_ht.content_digest().unwrap(),
    };
    let mut score_op = CruiseOperator::new(&reg);
    score_op.tally_override = Some(&no_ht);
    let ll = score_op.log_lik(&view, &ev, &world_draw(0, 0.0, 0.0), &spec).unwrap();
    assert!(ll.is_finite());
    let (slab_diff_ht, tk2) = single_stand_slab("S-1", &[(131, 10.0, 110.0, 40.0)]);
    let ll2 = score_op
        .log_lik(&slab_diff_ht.stand(&tk2).unwrap(), &ev, &world_draw(0, 0.0, 0.0), &spec)
        .unwrap();
    assert_eq!(ll, ll2);
}

#[test]
fn simulate_loglik_consistent_cruise_and_scale() {
    let reg = fixture_registry();
    let spec = reg.spec_for("cruise-plot").unwrap();
    let design = Design::Cruise {
        prism_baf: None,
        plot_ac: Some(0.05),
        points: 2000,
    };
    let (slab, tk) = single_stand_slab("S-1", &[(131, 10.0, 65.0, 40.0)]);
    let view = slab.stand(&tk).unwrap();
    let sim = CruiseOperator::new(&reg)
        .simulate(&view, &design, &spec, test_key("bd161/chi2"))
        .unwrap();
    let tally = CruiseTally::from_p8_bytes(sim.body.as_deref().unwrap()).unwrap();
    let mut bins = [0.0_f64; 7]; // 0,1,2,3,4,5,>=6
    for pt in tally.points.iter().flatten() {
        let idx = pt.len().min(6);
        bins[idx] += 1.0;
    }
    let mut probs = [0.0_f64; 7];
    let mut tail = 1.0;
    for (n, slot) in probs.iter_mut().enumerate().take(6) {
        let p = det::exp(negbin_log_pmf(n as u32, MeanRate(2.0), DispersionShape(4.0)).unwrap());
        *slot = p;
        tail -= p;
    }
    probs[6] = tail;
    let chi2: f64 = bins
        .iter()
        .zip(probs.iter())
        .map(|(&obs, &p)| {
            let exp = 2000.0 * p;
            (obs - exp) * (obs - exp) / exp
        })
        .sum();
    // df = 6; chi^2_{0.999} = 22.46.
    assert!(chi2 < 22.46, "chi2={chi2} bins={bins:?}");

    let sspec = reg.spec_for("scale-ticket").unwrap();
    let sop = ScaleTicketOperator {
        registry: &reg,
        ticket_ref: ScaleTicketRef::new("TK-1").unwrap(),
        product: ProductClass::Sawlog,
        mc_basis: MoistureBasis::WetBasis,
        removals_ft3_ac: RemovalsFt3Ac(1000.0),
        area_ac: StandAreaAc(1.0),
        green_density: GreenDensityTonsPerFt3(0.03),
        scale_mc_bias: ScaleMcBias(0.05),
        stand_count: 1,
        treated_arm: false,
        updates_population_bias: false,
        has_separating_measurement: false,
    };
    let expected_mean = 1000.0 * 1.0 * 0.03 * 1.05;
    let n = 4000u32;
    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    for i in 0..n {
        let s = sop
            .simulate(&view, &Design::Scale, &sspec, test_key(&format!("bd161/sc-{i}")))
            .unwrap();
        let y = s.scalar_summary.unwrap();
        sum += y;
        sum_sq += y * y;
    }
    let emp_mean = sum / f64::from(n);
    let emp_sd = det::sqrt(sum_sq / f64::from(n) - emp_mean * emp_mean);
    assert!((emp_mean - expected_mean).abs() < 4.0 * 0.8 / det::sqrt(f64::from(n)));
    assert!((emp_sd - 0.8).abs() < 0.05, "emp_sd={emp_sd}");
}

#[test]
fn stress_rows_seven_modes() {
    let sreg = stress_registry();
    let present: BTreeSet<ObservationStressKind> =
        sreg.rows().iter().filter_map(|r| r.stress).collect();
    assert_eq!(present.len(), 7);
    let (slab, tk) = single_stand_slab("S-1", &[(131, 10.0, 65.0, 40.0)]);
    let view = slab.stand(&tk).unwrap();
    let w0 = world_draw(0, 0.0, 0.0);

    for (row_id, mode) in [
        ("cruise-additive-bias", ObservationStressKind::AdditiveBias),
        ("cruise-censoring", ObservationStressKind::Censoring),
        ("cruise-clustered-observer", ObservationStressKind::ClusteredObserver),
        ("cruise-heavy-tail", ObservationStressKind::HeavyTail),
        ("cruise-mnar", ObservationStressKind::MissingNotAtRandom),
        ("cruise-treatment-dependent", ObservationStressKind::TreatmentDependent),
        ("cruise-wrong-support", ObservationStressKind::WrongSpatialSupport),
    ] {
        let row = sreg.get(row_id).unwrap();
        assert_eq!(row.stress, Some(mode));
        let spec = row.obs_law_spec();
        let mut op = CruiseOperator::new(&sreg);
        op.crew_id = Some(2);
        op.treated_arm = true;
        let design = Design::Cruise {
            prism_baf: None,
            plot_ac: Some(0.05),
            points: 80,
        };
        let sim = op.simulate(&view, &design, &spec, test_key(row_id)).unwrap();
        let tally = CruiseTally::from_p8_bytes(sim.body.as_deref().unwrap()).unwrap();
        if mode == ObservationStressKind::MissingNotAtRandom {
            assert!(tally.points.iter().any(Option::is_none), "MNAR must emit unvisited None points");
        }
        if mode == ObservationStressKind::WrongSpatialSupport {
            let cnt: usize = tally.points.iter().flatten().map(Vec::len).sum();
            assert!((cnt as f64) / 80.0 > 2.3, "wrong support factor 1.5 scales mean from 2 to 3");
        }
        op.tally_override = Some(&tally);
        let ll = op.log_lik(&view, &sim.evidence, &w0, &spec).unwrap();
        assert!(ll.is_finite(), "{row_id} returned non-finite ll={ll}");
    }

    // Censoring omits trees below dbh_min_in = 6.0.
    let (small_slab, small_tk) = single_stand_slab("S-2", &[(131, 5.5, 40.0, 60.0)]);
    let cspec = sreg.spec_for("cruise-censoring").unwrap();
    let csim = CruiseOperator::new(&sreg)
        .simulate(
            &small_slab.stand(&small_tk).unwrap(),
            &Design::Cruise {
                prism_baf: None,
                plot_ac: Some(0.05),
                points: 50,
            },
            &cspec,
            test_key("bd161/cens"),
        )
        .unwrap();
    let ctally = CruiseTally::from_p8_bytes(csim.body.as_deref().unwrap()).unwrap();
    for t in ctally.points.iter().flatten().flat_map(|v| v.iter()) {
        assert!(exact_qty_to_f64(t.dbh_in, "d").unwrap() >= 6.0);
    }

    // Scale censoring caps at 25.0 short tons and yields finite right-tail survival density.
    let sc_spec = sreg.spec_for("scale-censoring").unwrap();
    let sop = ScaleTicketOperator {
        registry: &sreg,
        ticket_ref: ScaleTicketRef::new("TK-CAP").unwrap(),
        product: ProductClass::Sawlog,
        mc_basis: MoistureBasis::WetBasis,
        removals_ft3_ac: RemovalsFt3Ac(1200.0),
        area_ac: StandAreaAc(1.0),
        green_density: GreenDensityTonsPerFt3(0.03),
        scale_mc_bias: ScaleMcBias(0.0),
        stand_count: 1,
        treated_arm: false,
        updates_population_bias: false,
        has_separating_measurement: false,
    };
    let ssim = sop.simulate(&view, &Design::Scale, &sc_spec, test_key("bd161/sccap")).unwrap();
    assert_eq!(ssim.scalar_summary, Some(25.0));
    let ll_cap = sop.log_lik(&view, &ssim.evidence, &w0, &sc_spec).unwrap();
    assert!(ll_cap.is_finite() && ll_cap <= 0.0);
}

#[test]
fn ka_obs_law_no_effect_toy() {
    let base_reg = fixture_registry();
    let stress_reg = stress_registry();
    let true_spec = stress_reg.spec_for("cruise-treatment-dependent").unwrap();
    let naive_spec = base_reg.spec_for("cruise-plot").unwrap();
    let design = Design::Cruise {
        prism_baf: None,
        plot_ac: Some(0.05),
        points: 120,
    };
    let (truth_slab, tk) = single_stand_slab("S-1", &[(131, 10.0, 65.0, 40.0)]);
    let mut gen_op = CruiseOperator::new(&stress_reg);
    gen_op.treated_arm = true;
    gen_op.height_fraction_permille = 0;
    let sim = gen_op
        .simulate(&truth_slab.stand(&tk).unwrap(), &design, &true_spec, test_key("bd161/ka"))
        .unwrap();
    let tally = CruiseTally::from_p8_bytes(sim.body.as_deref().unwrap()).unwrap();
    let w0 = world_draw(0, 0.0, 0.0);

    let grid = |reg: &Measurements, spec: &ObsLawSpec| -> f32 {
        let mut op = CruiseOperator::new(reg);
        op.treated_arm = true;
        op.tally_override = Some(&tally);
        let mut best_eff = 0.0_f32;
        let mut best_ll = f64::NEG_INFINITY;
        for step in -20..=40 {
            let eff = (step as f32) * 0.05;
            let (cand, ctk) = single_stand_slab("S-1", &[(131, 10.0 + eff, 65.0, 40.0)]);
            let ll = op.log_lik(&cand.stand(&ctk).unwrap(), &sim.evidence, &w0, spec).unwrap();
            if ll > best_ll {
                best_ll = ll;
                best_eff = eff;
            }
        }
        best_eff
    };
    let matched_est = grid(&stress_reg, &true_spec);
    let naive_est = grid(&base_reg, &naive_spec);
    assert!(matched_est.abs() <= 0.1, "matched_est={matched_est}");
    assert!((naive_est - 1.0).abs() <= 0.1, "naive_est={naive_est}");
}

#[test]
fn stems_lot_likelihood() {
    let reg = fixture_registry();
    let spec = reg.spec_for("harvester-stems").unwrap();
    let (slab, tk) = single_stand_slab("S-1", &[(131, 11.0, 68.0, 120.0), (131, 13.0, 74.0, 80.0)]);
    let view = slab.stand(&tk).unwrap();
    let stem_gen = HarvesterStemsOperator {
        registry: &reg,
        stems_override: None,
        lot_volumes: None,
    };
    let sim = stem_gen
        .simulate(&view, &Design::Stems, &spec, test_key("bd161/stems"))
        .unwrap();
    let decoded = StemFile::from_p8_bytes(sim.body.as_deref().unwrap()).unwrap();
    let true_beta = det::ln(1.12) as f32;
    let score = HarvesterStemsOperator {
        registry: &reg,
        stems_override: Some(&decoded),
        lot_volumes: Some(LotVolumes {
            cruise_vol_ft3: 1120.0,
            stem_vol_ft3: 1000.0,
        }),
    };
    let ll_true = score.log_lik(&view, &sim.evidence, &world_draw(0, true_beta, 0.0), &spec).unwrap();
    let ll_zero = score.log_lik(&view, &sim.evidence, &world_draw(0, 0.0, 0.0), &spec).unwrap();
    assert!(ll_true > ll_zero + 2.0, "ll_true={ll_true} ll_zero={ll_zero}");
}

#[test]
fn scale_ticket_mean_from_removals() {
    let reg = fixture_registry();
    let spec = reg.spec_for("scale-ticket").unwrap();
    let (slab, tk) = single_stand_slab("S-1", &[]);
    let view = slab.stand(&tk).unwrap();
    let mixed = ScaleTicketOperator {
        registry: &reg,
        ticket_ref: ScaleTicketRef::new("TK-MIX").unwrap(),
        product: ProductClass::Pulpwood,
        mc_basis: MoistureBasis::WetBasis,
        removals_ft3_ac: RemovalsFt3Ac(500.0),
        area_ac: StandAreaAc(10.0),
        green_density: GreenDensityTonsPerFt3(0.03),
        scale_mc_bias: ScaleMcBias(0.0),
        stand_count: 2,
        treated_arm: false,
        updates_population_bias: false,
        has_separating_measurement: false,
    };
    assert_eq!(
        mixed.simulate(&view, &Design::Scale, &spec, test_key("bd161/mix")).unwrap_err().code(),
        REF_218
    );
    assert!((mc_wet_to_dry(MoistureFraction(0.5)).unwrap() - 1.0).abs() < 1.0e-12);
    assert_eq!(mc_wet_to_dry(MoistureFraction(0.0)).unwrap(), 0.0);
    assert_eq!(mc_wet_to_dry(MoistureFraction(-0.01)).unwrap_err().code(), REF_218);
    assert_eq!(mc_wet_to_dry(MoistureFraction(1.0)).unwrap_err().code(), REF_218);
}

#[test]
fn scale_ticket_without_separating_measurement_704() {
    let reg = fixture_registry();
    let spec = reg.spec_for("scale-ticket").unwrap();
    let (slab, tk) = single_stand_slab("S-1", &[]);
    let view = slab.stand(&tk).unwrap();
    let mut op = ScaleTicketOperator {
        registry: &reg,
        ticket_ref: ScaleTicketRef::new("TK-SEP").unwrap(),
        product: ProductClass::Sawlog,
        mc_basis: MoistureBasis::WetBasis,
        removals_ft3_ac: RemovalsFt3Ac(1000.0),
        area_ac: StandAreaAc(1.0),
        green_density: GreenDensityTonsPerFt3(0.03),
        scale_mc_bias: ScaleMcBias(0.0),
        stand_count: 1,
        treated_arm: false,
        updates_population_bias: true,
        has_separating_measurement: false,
    };
    let ev = Evidence::scale_ticket(
        op.ticket_ref.clone(),
        op.product,
        QtyValue {
            v: 30.0,
            unit: UNIT_SHORT_TON,
            bases: green_basis(),
        },
        MoistureBasis::WetBasis,
    )
    .unwrap();
    let err = op.log_lik(&view, &ev, &world_draw(0, 0.0, 0.0), &spec).unwrap_err();
    assert_eq!(err.code(), REF_704);
    assert_eq!(err.exit().0, 3);
    assert!(
        err.where_().as_str().contains("harvester-stems"),
        "expected separating measurement in locator, got {}",
        err.where_().as_str()
    );

    op.has_separating_measurement = true;
    assert!(op.log_lik(&view, &ev, &world_draw(0, 0.0, 0.0), &spec).unwrap().is_finite());
}

#[test]
fn treemap_prior_mixture() {
    let prior = TreeMapStandPrior {
        stand: sid("S-TM"),
        vintage: VintageRef {
            source: SourceId::new("treemap-2020").unwrap(),
            tag: "v1".to_owned(),
        },
        mix: vec![(7, 3), (9, 1)],
        lists: vec![
            (7, vec![(SpeciesCode(131), 10, 180.0)]),
            (9, vec![(SpeciesCode(131), 12, 120.0)]),
        ],
    };
    let bytes = prior.to_p8().unwrap();
    let cref = CoverageRef(Digest32(hash_bytes(&bytes).0));
    assert_eq!(decode_treemap_prior(cref, &bytes).unwrap(), prior);
    let mut bad = cref;
    bad.0.0[0] ^= 1;
    assert_eq!(decode_treemap_prior(bad, &bytes).unwrap_err().code(), REF_218);

    let sh = SpecHash(d32("tm-spec"));
    let mut c7 = 0u32;
    for r in 0..10_000u32 {
        if let Known::Is((tm_id, _)) = draw_treemap_component(&prior, sh, RealizationIdx(r), 0, 7).unwrap() {
            if tm_id == 7 {
                c7 += 1;
            }
        } else {
            panic!("non-empty mix returned Unknown");
        }
    }
    let p7 = f64::from(c7) / 10_000.0;
    let se = det::sqrt(0.75 * 0.25 / 10_000.0);
    assert!((p7 - 0.75).abs() < 3.0 * se, "p7={p7}");

    let empty = TreeMapStandPrior {
        mix: Vec::new(),
        lists: Vec::new(),
        ..prior
    };
    assert_eq!(
        draw_treemap_component(&empty, sh, RealizationIdx(0), 0, 7).unwrap(),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(dbh_class_midpoint_in(0), 0.5);
    assert_eq!(dbh_class_midpoint_in(10), 10.0);
}

#[test]
fn treemap_prior_transferred_never_measured() {
    let product = ProductRecord {
        product_id: "usfs-treemap-2020".to_owned(),
        fields: vec!["tpa".to_owned()],
        method: EvidenceMethod::Imputation,
        error_model: None,
        lineage: BTreeSet::new(),
        native: None,
    };
    let meas = dummy_measurand();
    let aoa = AoaId(d32("aoa-se"));
    assert_eq!(
        admit_treemap_claim(&product, false, false, "tpa", &meas, aoa).unwrap(),
        EvidenceClass::Transferred { aoa }
    );
    assert_eq!(
        admit_treemap_claim(&product, false, true, "tpa", &meas, aoa).unwrap_err().code(),
        REF_255
    );
    assert_eq!(
        admit_treemap_claim(&product, true, false, "tpa", &meas, aoa).unwrap_err().code(),
        REF_256
    );
    assert_eq!(
        admit_treemap_claim(&product, true, true, "tpa", &meas, aoa).unwrap_err().code(),
        REF_255
    );
    assert_eq!(refuse_absence_coerced_to_zero("treemap.cell").code(), REF_254);
    let mut mislabeled = product.clone();
    mislabeled.method = EvidenceMethod::DirectMeasurement;
    assert_eq!(
        admit_treemap_claim(&mislabeled, false, true, "tpa", &meas, aoa)
            .unwrap_err()
            .code(),
        REF_218
    );
    assert_eq!(
        admit_treemap_claim(&product, false, false, "absent", &meas, aoa)
            .unwrap_err()
            .code(),
        REF_218
    );

    let reg = fixture_registry();
    let spec = reg.spec_for("treemap-prior").unwrap();
    let (slab, tk) = single_stand_slab("S-1", &[(131, 10.0, 65.0, 150.0)]);
    let op = TreeMapOperator {
        registry: &reg,
        product: &product,
        field: "tpa",
        measurand: &meas,
        aoa,
        single_pixel: false,
        as_measured: false,
        stand: sid("S-1"),
        vintage: Vintage {
            year: 2020,
            edition: "v1".to_owned(),
        },
        prior_vintage: VintageRef {
            source: SourceId::new("treemap-2020").unwrap(),
            tag: "v1".to_owned(),
        },
    };
    let sim = op.simulate(&slab.stand(&tk).unwrap(), &Design::TreeMapPrior, &spec, test_key("tm")).unwrap();
    assert_eq!(sim.evidence_class, EvidenceClass::Transferred { aoa });
    assert_eq!(
        op.log_lik(&slab.stand(&tk).unwrap(), &sim.evidence, &world_draw(0, 0.0, 0.0), &spec).unwrap(),
        0.0
    );
}

mod treemap_assimilation {
    use super::*;
    use fforest_growth::inventory::assimilate::{Assimilated, TreeMapAssimContext};

    fn prior() -> TreeMapStandPrior {
        TreeMapStandPrior {
            stand: sid("S-TM"),
            vintage: VintageRef {
                source: SourceId::new("treemap-2020").unwrap(),
                tag: "v1".to_owned(),
            },
            mix: vec![(7, u32::MAX), (9, 1)],
            lists: vec![
                (7, vec![(SpeciesCode(131), 10, 180.0)]),
                (9, vec![(SpeciesCode(131), 11, 170.0)]),
            ],
        }
    }

    fn run(
        prior: &TreeMapStandPrior,
        law: &str,
        r: u8,
        calls: &mut usize,
    ) -> Result<Assimilated, Refusal> {
        let reg = fixture_registry();
        let lb = StubLandbase::new("lb-tm", Vec::new(), None);
        let xwalk = EcoCrosswalk::parse(b"").unwrap();
        let world = WorldKind::Real {
            tenant: TenantId::new("t").unwrap(),
        };
        let (cut, spec, set) = belief_spec_and_set(lb.id, 64, r, "S-TM");
        let ctl = KernelCtl {
            seed: test_key("bd161/treemap"),
            now: ts("2027-01-02T00:00:00.000000Z"),
            budget: WorkBudget {
                stand_years: 100_000,
                solver_iters: 100_000,
            },
            determinism: DeterminismClass::BitwisePortable,
            cancel: &NeverCancel,
        };
        let product = ProductRecord {
            product_id: "usfs-treemap-2020".to_owned(),
            fields: vec!["tpa".to_owned()],
            method: EvidenceMethod::Imputation,
            error_model: None,
            lineage: BTreeSet::new(),
            native: None,
        };
        let mut bodies = MapBodies::default();
        let bytes = prior.to_p8()?;
        let digest = hash_bytes(&bytes).0;
        bodies.treemaps.insert(digest, bytes);
        let item = StandAssimItem {
            stand: sid("S-TM"),
            evidence: Evidence::TreeMapPrior {
                cells: CoverageRef(Digest32(digest)),
                vintage: Vintage {
                    year: 2020,
                    edition: "v1".to_owned(),
                },
            },
            obs_law: reg.spec_for(law).unwrap(),
            site_index_ref: dummy_claim_ref(),
            site_index_claim: Known::Unknown(UnknownWhy::NoEvidence),
            entry_year: 2027,
            r8_particles: None,
            scale_context: None,
            lot_volumes: None,
            treemap_context: Some(TreeMapAssimContext {
                product: &product,
                field: "tpa",
                measurand: &dummy_measurand(),
                aoa: AoaId(d32("aoa-se")),
                single_pixel: false,
                as_measured: false,
            }),
            treatment_context: None,
            crew_id: None,
            treated_arm: false,
        };
        assimilate(AssimilateInputs {
            cut: &cut,
            prior_event_digests: &[],
            as_of: ctl.now,
            spec: &spec,
            set: &set,
            registry: &reg,
            landbase: &lb,
            crosswalk: &xwalk,
            world: &world,
            bodies: &bodies,
            items: &[item],
            ctl: &ctl,
            impute_ht: |sp, dbh: DbhIn| {
                assert_eq!(sp, SpeciesCode(131));
                assert!(matches!(dbh.0, 10.0 | 11.0));
                *calls += 1;
                Ok(HeightFt(65.0))
            },
        })
    }

    #[test]
    fn exact_cumulative_weights_match_a_linear_scan() {
        use fforest_growth::inventory::draws::identity_key;
        let mut p = prior();
        p.mix = vec![(1, 0), (7, u32::MAX), (8, 0), (9, u32::MAX / 2)];
        let spec = SpecHash(d32("draw-equivalence"));
        let total: u128 = p.mix.iter().map(|&(_, area)| u128::from(area)).sum();
        let mut seen = BTreeSet::new();
        for r in (0..64).map(RealizationIdx) {
            let key = identity_key(spec, r, "growth.treemap", "tm", "S-TM", 31).unwrap();
            for particle in 0..8 {
                let target =
                    u128::from(fforest_core::rand::draw_u64(&key, u64::from(particle))) * total;
                let mut area = 0u128;
                let &(expected, _) = p
                    .mix
                    .iter()
                    .find(|&&(_, weight)| {
                        area += u128::from(weight);
                        target < area << 64
                    })
                    .unwrap();
                let Known::Is((id, _)) = draw_treemap_component(&p, spec, r, particle, 31).unwrap()
                else {
                    panic!("missing positive-area component");
                };
                assert_eq!(id, expected);
                seen.insert(id);
            }
        }
        assert_eq!(seen, BTreeSet::from([7, 9]));
    }

    #[test]
    fn valid_prior_replays_and_explicit_zero_stays_distinct() {
        for r in [1, 8] {
            let mut p = prior();
            let mut calls = 0;
            let receipt = run(&p, "treemap-prior", r, &mut calls).unwrap();
            assert_eq!(calls, 64 * usize::from(r));
            assert_eq!(
                receipt.per_r_ess_before,
                vec![(sid("S-TM"), vec![f64::from(r); 64])]
            );
            assert_eq!(receipt, run(&p, "treemap-prior", r, &mut 0).unwrap());
            p.mix[1].1 = 0;
            p.lists.pop();
            p.lists[0].1[0].2 = 0.0;
            let mut zero_calls = 0;
            let zero = run(&p, "treemap-prior", r, &mut zero_calls).unwrap();
            assert_eq!(zero_calls, 0);
            assert_ne!(zero.projections, receipt.projections);
        }
    }

    #[test]
    fn digest_valid_prior_for_another_stand_refuses() {
        let mut p = prior();
        p.stand = sid("S-OTHER");
        for r in [1, 8] {
            let mut calls = 0;
            assert_eq!(
                run(&p, "treemap-prior", r, &mut calls).unwrap_err().code(),
                REF_218
            );
            assert_eq!(calls, 0);
        }
    }

    #[test]
    fn unrelated_measurement_design_refuses() {
        for r in [1, 8] {
            assert_eq!(
                run(&prior(), "cruise-plot", r, &mut 0).unwrap_err().code(),
                REF_218
            );
        }
    }

    #[test]
    fn missing_coverage_cannot_produce_an_empty_inventory() {
        for mix in [vec![], vec![(7, 0), (9, 0)]] {
            let p = TreeMapStandPrior { mix, ..prior() };
            for r in [1, 8] {
                let err = run(&p, "treemap-prior", r, &mut 0).unwrap_err();
                assert_eq!(err.code(), REF_254);
                assert_eq!(err.exit().0, 3);
            }
        }
    }

    #[test]
    fn positive_area_lists_checked_before_any_random_draw_or_imputation() {
        let mut missing = prior();
        missing.lists.pop();
        let mut negative = prior();
        negative.lists[1].1[0].2 = -1.0;
        for p in [missing, negative] {
            for r in [1, 8] {
                let mut calls = 0;
                assert_eq!(
                    run(&p, "treemap-prior", r, &mut calls).unwrap_err().code(),
                    REF_218
                );
                assert_eq!(calls, 0);
            }
        }
    }
}

#[test]
fn treatment_without_card_refused_143() {
    let mut history = TreatmentHistory::default();
    let at = ts("2026-03-01T00:00:00.000000Z");
    let err = apply_observed_treatment(
        &mut history,
        at,
        TreatmentKind::FertilizeNP,
        None,
        None,
        None,
        RelativeTolerance(0.05),
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_143);
    assert!(history.0.is_empty());

    let wrong_card = sample_response_card(TreatmentKind::PlantingDensity, Some(UNIT_ACRE), None);
    let err = apply_observed_treatment(
        &mut history,
        at,
        TreatmentKind::FertilizeNP,
        None,
        Some(&wrong_card),
        None,
        RelativeTolerance(0.05),
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_143);
    assert!(history.0.is_empty());

    // Wrong dose unit -> REF_109, history unmodified.
    let bad_dose = QtyValue {
        v: 600.0,
        unit: UNIT_SHORT_TON,
        bases: BasisSet::new(),
    };
    let err = apply_observed_treatment(
        &mut history,
        at,
        TreatmentKind::PlantingDensity,
        Some(bad_dose),
        Some(&wrong_card),
        None,
        RelativeTolerance(0.05),
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_109);
    assert!(history.0.is_empty());
}

#[test]
fn treatment_record_appends_none() {
    let mut history = TreatmentHistory::default();
    let at = ts("2026-03-01T00:00:00.000000Z");
    let card = sample_response_card(TreatmentKind::PlantingDensity, Some(UNIT_ACRE), None);
    let dose = QtyValue {
        v: 600.0,
        unit: UNIT_ACRE,
        bases: BasisSet::new(),
    };
    let cls = apply_observed_treatment(
        &mut history,
        at,
        TreatmentKind::PlantingDensity,
        Some(dose),
        Some(&card),
        None,
        RelativeTolerance(0.05),
    )
    .unwrap();
    assert_eq!(cls, EvidenceClass::ModelledCalibrated);
    assert_eq!(history.0.len(), 1);
    assert!(history.0[0].3.is_none());
    assert_eq!(effective_planting_density_tpa(&history, at, None), 600.0);
    assert_eq!(
        effective_planting_density_tpa(
            &history,
            at,
            Some((SpeciesCode(131), StockClass::BareRootOpenPollinated))
        ),
        0.0
    );
}

#[test]
fn stand_level_card_admitted_before_use() {
    let card = sample_response_card(
        TreatmentKind::FertilizeNP,
        None,
        Some(StandLevelResponse {
            metric: StandResponseMetric::BaIncrementRatio,
            band: Interval::new(1.10, 1.20).unwrap(),
        }),
    );
    let ok_ratios = StandLevelRatios([1.15; 64]);
    admit_stand_level_card(&card, &ok_ratios, RelativeTolerance(0.01)).unwrap();

    let bad_ratios = StandLevelRatios([1.45; 64]);
    let err = admit_stand_level_card(&card, &bad_ratios, RelativeTolerance(0.01)).unwrap_err();
    assert_eq!(err.code(), REF_710);
    assert_eq!(err.exit().0, 8);

    let mut history = TreatmentHistory::default();
    let at = ts("2026-04-01T00:00:00.000000Z");
    let err = apply_observed_treatment(
        &mut history,
        at,
        TreatmentKind::FertilizeNP,
        None,
        Some(&card),
        None,
        RelativeTolerance(0.01),
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_710);
    assert!(history.0.is_empty());
}

#[test]
fn assimilate_unregistered_evidence_refused() {
    let reg = fixture_registry();
    let lb = StubLandbase::new("lb-unreg", Vec::new(), None);
    let xwalk = EcoCrosswalk::parse(b"").unwrap();
    let world = WorldKind::Real {
        tenant: TenantId::new("t").unwrap(),
    };
    let (cut, spec, set) = belief_spec_and_set(lb.id, 64, 1, "S-1");
    let obs_law = reg.spec_for("cruise-plot").unwrap();
    let ctl = KernelCtl {
        seed: test_key("bd161/unreg"),
        now: ts("2027-01-02T00:00:00.000000Z"),
        budget: WorkBudget {
            stand_years: 100_000,
            solver_iters: 100_000,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NeverCancel,
    };
    let bodies = MapBodies::default();
    let unregistered = [
        Evidence::LidarAba {
            metrics: MetricsRef(d32("m")),
            model: CardRef(d32("c")),
        },
        Evidence::FiaPair {
            corpus: CorpusId(d32("corp")),
            row: 1,
        },
        Evidence::OwnerPsp {
            plot: PlotId::new("PLOT-1").unwrap(),
        },
        Evidence::Disturbance {
            event: EventRef(d32("e")),
        },
    ];
    for ev in unregistered {
        let item = StandAssimItem {
            stand: sid("S-1"),
            evidence: ev,
            obs_law: obs_law.clone(),
            site_index_ref: dummy_claim_ref(),
            site_index_claim: Known::Unknown(UnknownWhy::NoEvidence),
            entry_year: 2027,
            r8_particles: None,
            scale_context: None,
            lot_volumes: None,
            treemap_context: None,
            treatment_context: None,
            crew_id: None,
            treated_arm: false,
        };
        let err = assimilate(AssimilateInputs {
            cut: &cut,
            prior_event_digests: &[],
            as_of: ctl.now,
            spec: &spec,
            set: &set,
            registry: &reg,
            landbase: &lb,
            crosswalk: &xwalk,
            world: &world,
            bodies: &bodies,
            items: &[item],
            ctl: &ctl,
            impute_ht: |_, _| Ok(HeightFt(65.0)),
        })
        .unwrap_err();
        assert_eq!(err.code(), REF_714);
        assert_eq!(err.exit().0, 3);
    }

    // Oracle source -> REF_709; cached projection -> REF_706; mismatched landbase -> REF_119.
    let ev_scale = Evidence::scale_ticket(
        ScaleTicketRef::new("TK-GUARD").unwrap(),
        ProductClass::Sawlog,
        QtyValue {
            v: 10.0,
            unit: UNIT_SHORT_TON,
            bases: green_basis(),
        },
        MoistureBasis::WetBasis,
    )
    .unwrap();
    let ev_digest = Digest32(hash_bytes(&canonical::to_bytes(&ev_scale).unwrap()).0);
    let make_item = || StandAssimItem {
        stand: sid("S-1"),
        evidence: ev_scale.clone(),
        obs_law: reg.spec_for("scale-ticket").unwrap(),
        site_index_ref: dummy_claim_ref(),
        site_index_claim: Known::Unknown(UnknownWhy::NoEvidence),
        entry_year: 2027,
        r8_particles: None,
        scale_context: Some(ScaleAssimContext {
            removals_ft3_ac: RemovalsFt3Ac(500.0),
            area_ac: StandAreaAc(1.0),
            green_density: GreenDensityTonsPerFt3(0.02),
            stand_count: 1,
            treated_arm: false,
            updates_population_bias: false,
            has_separating_measurement: false,
        }),
        lot_volumes: None,
        treemap_context: None,
        treatment_context: None,
        crew_id: None,
        treated_arm: false,
    };

    let mut oracle_bodies = MapBodies::default();
    oracle_bodies.oracle.insert(ev_digest.0);
    let err = assimilate(AssimilateInputs {
        cut: &cut,
        prior_event_digests: &[],
        as_of: ctl.now,
        spec: &spec,
        set: &set,
        registry: &reg,
        landbase: &lb,
        crosswalk: &xwalk,
        world: &world,
        bodies: &oracle_bodies,
        items: &[make_item()],
        ctl: &ctl,
        impute_ht: |_, _| Ok(HeightFt(65.0)),
    })
    .unwrap_err();
    assert_eq!(err.code(), REF_709);

    let mut proj_bodies = MapBodies::default();
    proj_bodies.projections.insert(ev_digest.0);
    let err = assimilate(AssimilateInputs {
        cut: &cut,
        prior_event_digests: &[],
        as_of: ctl.now,
        spec: &spec,
        set: &set,
        registry: &reg,
        landbase: &lb,
        crosswalk: &xwalk,
        world: &world,
        bodies: &proj_bodies,
        items: &[make_item()],
        ctl: &ctl,
        impute_ht: |_, _| Ok(HeightFt(65.0)),
    })
    .unwrap_err();
    assert_eq!(err.code(), REF_706);

    let other_lb = StubLandbase::new("lb-other", Vec::new(), None);
    let err = assimilate(AssimilateInputs {
        cut: &cut,
        prior_event_digests: &[],
        as_of: ctl.now,
        spec: &spec,
        set: &set,
        registry: &reg,
        landbase: &other_lb,
        crosswalk: &xwalk,
        world: &world,
        bodies: &bodies,
        items: &[make_item()],
        ctl: &ctl,
        impute_ht: |_, _| Ok(HeightFt(65.0)),
    })
    .unwrap_err();
    assert_eq!(err.code(), REF_119);
}

#[test]
fn r1_regenerates_from_tally() {
    let reg = fixture_registry();
    let spec_law = reg.spec_for("cruise-prism").unwrap();
    let design = Design::Cruise {
        prism_baf: Some(10.0),
        plot_ac: None,
        points: 3,
    };
    let tally = CruiseTally {
        points: vec![
            None, // unvisited: must not inflate n_visited beyond 2
            Some(vec![TallyTree {
                species: SpeciesCode(131),
                dbh_in: parse_decimal_exact("10.0", UNIT_INCH).unwrap(),
                ht_ft: Some(parse_decimal_exact("64.0", UNIT_FOOT).unwrap()),
                age_at_dbh_y: None,
            }]),
            Some(vec![TallyTree {
                species: SpeciesCode(131),
                dbh_in: parse_decimal_exact("0.2", UNIT_INCH).unwrap(), // exercises redraw guard
                ht_ft: None,
                age_at_dbh_y: None,
            }]),
        ],
    };
    let cfg = R1RegenConfig {
        stand: &sid("S-R1"),
        design,
        tally: &tally,
        spec: SpecHash(d32("r1")),
        r: RealizationIdx(0),
        cruiser_bias: CruiserBias(0.0),
        dbh_sd_in: DbhSdIn(0.15),
        kernel_word: 7,
        entry_year: 2027,
    };
    let mut imputed = 0usize;
    let st = regenerate_r1_from_tally(&cfg, |_, d| {
        imputed += 1;
        Ok(HeightFt((40.0 + 2.0 * d.0) as f32))
    })
    .unwrap();
    assert_eq!(st.len(), 2);
    assert_eq!(imputed, 1);
    assert!(st.dbh_in.iter().all(|&d| d > 0.0));
    let ba_tree0 = K_BA_FT2_PER_IN2 * f64::from(st.dbh_in[0]).powi(2) * f64::from(st.tpa[0]);
    assert!((ba_tree0 - 5.0).abs() < 1.0e-4, "baf=10 over 2 visited points -> 5 ft2/ac, got {ba_tree0}");

    let tbytes = tally.to_p8_bytes().unwrap();
    let tref = tally.content_digest().unwrap();
    let mut bodies = MapBodies::default();
    bodies.tallies.insert(tref.0.0, tbytes);
    let lb = StubLandbase::new("lb-r1", Vec::new(), None);
    let xwalk = EcoCrosswalk::parse(b"").unwrap();
    let world = WorldKind::Real {
        tenant: TenantId::new("t").unwrap(),
    };
    let (cut, spec, set) = belief_spec_and_set(lb.id, 64, 1, "S-R1");
    let ctl = KernelCtl {
        seed: test_key("bd161/r1-run"),
        now: ts("2027-01-02T00:00:00.000000Z"),
        budget: WorkBudget {
            stand_years: 100_000,
            solver_iters: 100_000,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NeverCancel,
    };
    let run = || {
        let item = StandAssimItem {
            stand: sid("S-R1"),
            evidence: Evidence::CruisePlot { design, tally: tref },
            obs_law: spec_law.clone(),
            site_index_ref: dummy_claim_ref(),
            site_index_claim: Known::Unknown(UnknownWhy::NoEvidence),
            entry_year: 2027,
            r8_particles: None,
            scale_context: None,
            lot_volumes: None,
            treemap_context: None,
            treatment_context: None,
            crew_id: None,
            treated_arm: false,
        };
        assimilate(AssimilateInputs {
            cut: &cut,
            prior_event_digests: &[],
            as_of: ctl.now,
            spec: &spec,
            set: &set,
            registry: &reg,
            landbase: &lb,
            crosswalk: &xwalk,
            world: &world,
            bodies: &bodies,
            items: &[item],
            ctl: &ctl,
            impute_ht: |_, _| Ok(HeightFt(55.0)),
        })
        .unwrap()
    };
    let a = run();
    let b = run();
    assert_eq!(a, b);
    assert_eq!(a.ess, vec![(sid("S-R1"), 64.0)]);
    assert_ne!(a.cut.id, cut.id);
}

#[test]
fn r8_reweight_resample() {
    let base: [RecordStage; 8] = std::array::from_fn(|v| {
        make_stage(&[(131, 8.0 + (v as f32) * 0.6, 60.0 + (v as f32), 40.0)])
    });
    let stand = sid("S-R8");
    let cfg = R8UpdateConfig {
        stand: &stand,
        spec: SpecHash(d32("r8")),
        r: RealizationIdx(0),
        dbh_sd_in: DbhSdIn(0.15),
        ht_log_sd: LogSd(0.06),
        kernel_word: 7,
    };

    let weak = reweight_resample_r8(
        &base,
        ParticleLogLiks([-1.0, -1.05, -1.1, -1.02, -1.08, -1.04, -1.01, -1.06]),
        &cfg,
    )
    .unwrap();
    assert!(!weak.resampled);
    assert!(weak.ess_before >= 4.0);
    assert!((weak.weights_before.iter().sum::<f64>() - 1.0).abs() < 1.0e-12);
    assert_eq!(weak.particles, base.to_vec());

    let decisive = reweight_resample_r8(
        &base,
        ParticleLogLiks([-50.0, -40.0, -30.0, -0.1, -25.0, -35.0, -45.0, -55.0]),
        &cfg,
    )
    .unwrap();
    assert!(decisive.resampled);
    assert!(decisive.ess_before < 4.0);
    assert_eq!(decisive.ess_after, 8.0);
    assert!((decisive.weights_before.iter().sum::<f64>() - 1.0).abs() < 1.0e-12);
    assert_eq!(decisive.ancestors, [3; 8]);
    assert_ne!(decisive.particles[0].dbh_in[0], decisive.particles[1].dbh_in[0]);
    assert!(decisive.particles.iter().all(|p| p.dbh_in[0] > 0.0 && p.ht_ft[0] > 0.0));

    // Bitwise equality across 4 threads under full `assimilate` with R_s = 8.
    let reg = fixture_registry();
    let spec_law = reg.spec_for("cruise-plot").unwrap();
    let design = Design::Cruise {
        prism_baf: None,
        plot_ac: Some(0.05),
        points: 1,
    };
    let tally = CruiseTally {
        points: vec![Some(vec![TallyTree {
            species: SpeciesCode(131),
            dbh_in: parse_decimal_exact("9.8", UNIT_INCH).unwrap(),
            ht_ft: Some(parse_decimal_exact("63.0", UNIT_FOOT).unwrap()),
            age_at_dbh_y: None,
        }])],
    };
    let tbytes = tally.to_p8_bytes().unwrap();
    let tref = tally.content_digest().unwrap();
    let lb = StubLandbase::new("lb-r8", Vec::new(), None);
    let (cut, spec, set) = belief_spec_and_set(lb.id, 64, 8, "S-R8");
    let prior_vec: Vec<[RecordStage; 8]> = vec![base; 64];

    let run_once = || {
        let mut bodies = MapBodies::default();
        bodies.tallies.insert(tref.0.0, tbytes.clone());
        let xwalk = EcoCrosswalk::parse(b"").unwrap();
        let world = WorldKind::Real {
            tenant: TenantId::new("t").unwrap(),
        };
        let ctl = KernelCtl {
            seed: test_key("bd161/r8-mt"),
            now: ts("2027-01-02T00:00:00.000000Z"),
            budget: WorkBudget {
                stand_years: 100_000,
                solver_iters: 100_000,
            },
            determinism: DeterminismClass::BitwisePortable,
            cancel: &NeverCancel,
        };
        let item = StandAssimItem {
            stand: sid("S-R8"),
            evidence: Evidence::CruisePlot { design, tally: tref },
            obs_law: spec_law.clone(),
            site_index_ref: dummy_claim_ref(),
            site_index_claim: Known::Unknown(UnknownWhy::NoEvidence),
            entry_year: 2027,
            r8_particles: Some(&prior_vec),
            scale_context: None,
            lot_volumes: None,
            treemap_context: None,
            treatment_context: None,
            crew_id: None,
            treated_arm: false,
        };
        assimilate(AssimilateInputs {
            cut: &cut,
            prior_event_digests: &[],
            as_of: ctl.now,
            spec: &spec,
            set: &set,
            registry: &reg,
            landbase: &lb,
            crosswalk: &xwalk,
            world: &world,
            bodies: &bodies,
            items: &[item],
            ctl: &ctl,
            impute_ht: |_, _| Ok(HeightFt(60.0)),
        })
        .unwrap()
    };
    let reference = run_once();
    assert!(reference.ess[0].1 < 4.0);
    assert_eq!(reference.resampled_draws[0].1, 64);
    // Repeat across 4 independent invocations (INV-CX-1 / check-caps reserves OS thread spawning
    // to fforest-runtime; pure K1 repeatability verifies zero shared mutable state).
    let results: Vec<_> = (0..4).map(|_| run_once()).collect();
    for res in results {
        assert_eq!(res, reference);
    }
}

#[test]
fn successive_cruises_preserve_support_and_accumulate_likelihoods() {
    let reg = fixture_registry();
    let lb = StubLandbase::new("lb-sequential", Vec::new(), None);
    let (cut, spec, set) = belief_spec_and_set(lb.id, 64, 8, "S-8");
    let xwalk = EcoCrosswalk::parse(b"").unwrap();
    let world = WorldKind::Real { tenant: TenantId::new("t").unwrap() };
    let ctl = KernelCtl {
        seed: test_key("bd161/sequence"),
        now: ts("2027-01-03T00:00:00.000000Z"),
        budget: WorkBudget { stand_years: 100_000, solver_iters: 100_000 },
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NeverCancel,
    };
    // Three small trees, four large trees and an impossible species. Count
    // likelihoods cancel under this fixed-area design. Opposite, symmetric
    // diameter observations must restore equal mass on the seven survivors.
    let base: [RecordStage; 8] = std::array::from_fn(|v| {
        let species = if v == 7 { 111 } else { 131 };
        make_stage(&[(species, if v < 3 { 10.0 } else { 10.125 }, 60.0, 40.0)])
    });
    let initial = vec![base; 64];
    let mut bodies = MapBodies::default();
    let observations = ["10", "10.125", "9"].map(|d| {
        let tally = CruiseTally {
            points: vec![Some(vec![TallyTree {
                species: SpeciesCode(131),
                dbh_in: parse_decimal_exact(d, UNIT_INCH).unwrap(),
                ht_ft: None,
                age_at_dbh_y: None,
            }])],
        };
        let tally_ref = tally.content_digest().unwrap();
        bodies.tallies.insert(tally_ref.0.0, tally.to_p8_bytes().unwrap());
        Evidence::CruisePlot {
            design: Design::Cruise { prism_baf: None, plot_ac: Some(0.05), points: 1 },
            tally: tally_ref,
        }
    });
    let ids = observations.each_ref().map(|e|
        Digest32(hash_bytes(&canonical::to_bytes(e).unwrap()).0));
    let run = |i: usize, cut: &EvidenceCut, events: &[Digest32], as_of: ForestTime,
               roster: &RealizationSet, prior: Option<&R8Posterior>| {
        let item = StandAssimItem {
            stand: sid("S-8"),
            evidence: observations[i].clone(),
            obs_law: reg.spec_for("cruise-plot").unwrap(),
            site_index_ref: dummy_claim_ref(),
            site_index_claim: Known::Unknown(UnknownWhy::NoEvidence),
            entry_year: 2027,
            r8_particles: prior.is_none().then_some(initial.as_slice()),
            scale_context: None,
            lot_volumes: None,
            treemap_context: None,
            treatment_context: None,
            crew_id: None,
            treated_arm: false,
        };
        assimilate_r8(AssimilateInputs {
            cut,
            prior_event_digests: events,
            as_of,
            spec: &spec,
            set: roster,
            registry: &reg,
            landbase: &lb,
            crosswalk: &xwalk,
            world: &world,
            bodies: &bodies,
            items: &[item],
            ctl: &ctl,
            impute_ht: |_, _| Ok(HeightFt(60.0)),
        }, prior)
    };
    let first = run(0, &cut, &[], ts("2027-01-02T00:00:00.000000Z"), &set, None).unwrap();
    assert_eq!(first.draws().len(), 64);
    let first_cut = &first.receipt().cut;
    let events = &ids[..1];
    assert_eq!(first_cut.events, EvidenceCut::events_digest(events));
    let prior = Some(&first);
    for refused in [
        run(1, first_cut, &[], ctl.now, &set, prior),
        run(1, first_cut, events, cut.as_of, &set, prior),
        run(1, &cut, &[], ctl.now, &set, prior),
        run(1, first_cut, events, ctl.now, &set.prefix(32), prior),
        run(0, first_cut, events, ctl.now, &set, prior),
    ] {
        assert_eq!(refused.unwrap_err().code(), REF_218);
    }
    let second = run(1, first_cut, events, ctl.now, &set, prior).unwrap();
    assert_eq!(first.receipt().projections, second.receipt().projections);
    for (a, b) in first.draws().iter().zip(second.draws()) {
        assert!(!a.resampled && !b.resampled);
        assert!(a.weights_after[0] > a.weights_after[3]);
        assert_eq!(a.weights_after[7], 0.0);
        assert_eq!(b.weights_after[7], 0.0);
        for w in &b.weights_after[..7] {
            assert!((w - 1.0 / 7.0).abs() < 1e-12);
        }
        assert!((b.ess_after - 7.0).abs() < 1e-12);
    }
    let last = || run(2, &second.receipt().cut, &ids[..2], ctl.now, &set, Some(&second)).unwrap();
    let third = last();
    assert_eq!(last(), third);
    assert_eq!(third.receipt().cut.events, EvidenceCut::events_digest(&ids));
    assert_ne!(third.receipt().projections, second.receipt().projections);
    for draw in third.draws() {
        assert!(draw.resampled);
        assert_eq!(draw.weights_after, [0.125; 8]);
        assert!(draw.ancestors.iter().all(|&i| i != 7));
    }
}

#[test]
fn stand_meta_site_reads_stand_site_and_eco_unit_unknown_refused_or_skipped() {
    let known_site = StandSite {
        stand: sid("S-KNOWN"),
        slope_permille: 125,
        slope_cos_aspect_permille: 80,
        slope_sin_aspect_permille: -96,
        aspect_ddeg: Some(3100),
        eco_unit: Known::Is(EcoUnitCode("232Be".to_owned())),
        elev_dm: 1420,
    };
    let unmapped_eco = StandSite {
        stand: sid("S-NO-ECO"),
        slope_permille: 40,
        slope_cos_aspect_permille: 40,
        slope_sin_aspect_permille: 0,
        aspect_ddeg: Some(0),
        eco_unit: Known::Unknown(UnknownWhy::NoEvidence),
        elev_dm: 900,
    };
    let sim_def = sim_eco_default(Some("232"), true).unwrap();
    let lb = StubLandbase::new("lb-site", vec![known_site.clone(), unmapped_eco], sim_def);
    let xwalk = EcoCrosswalk::parse(b"").unwrap();
    let real_world = WorldKind::Real {
        tenant: TenantId::new("owner").unwrap(),
    };
    let sim_world = WorldKind::Sim {
        world: WorldId(d32("sim-w")),
        truth: TruthCommitment::new(
            FamilyDigest(d32("sim-fam")),
            d32("sim-truth"),
            Vec::new(),
            HostId::new("test-sealer").unwrap(),
        )
        .unwrap(),
    };
    let si_claim = Known::Is(SiteIndexClaim {
        base_age_years: 25,
        dist: DistSpec::Normal { mu: 72.0, sd: 3.0 },
    });

    // Missing stand stays Known::Unknown verbatim.
    let missing = site_draw_from_landbase(&SiteLoadInputs {
        landbase: &lb,
        crosswalk: &xwalk,
        world: &real_world,
        stand: &sid("S-ABSENT"),
        site_index_ref: dummy_claim_ref(),
        site_index_claim: &si_claim,
        spec: SpecHash(d32("s")),
        r: RealizationIdx(0),
        kernel_word: 7,
    })
    .unwrap();
    assert_eq!(missing, Known::Unknown(UnknownWhy::NoEvidence));

    // Real world without crosswalk row propagates Unknown(NoCrosswalkRow); terrain copies bit-for-bit.
    let Known::Is(real_draw) = site_draw_from_landbase(&SiteLoadInputs {
        landbase: &lb,
        crosswalk: &xwalk,
        world: &real_world,
        stand: &sid("S-KNOWN"),
        site_index_ref: dummy_claim_ref(),
        site_index_claim: &si_claim,
        spec: SpecHash(d32("s")),
        r: RealizationIdx(0),
        kernel_word: 7,
    })
    .unwrap() else {
        panic!("expected stand site");
    };
    assert_eq!(real_draw.slope_permille, 125);
    assert_eq!(real_draw.slope_cos_aspect_permille, 80);
    assert_eq!(real_draw.slope_sin_aspect_permille, -96);
    assert_eq!(real_draw.eco_unit, Known::Is(EcoUnitCode("232Be".to_owned())));
    assert_eq!(real_draw.fvs_sn_eco_unit, Known::Unknown(UnknownWhy::NoCrosswalkRow));
    assert_eq!(require_fvs_sn_eco_unit(&real_draw).unwrap_err().code(), REF_700);

    // Sim world resolves via sim_eco_default and discards EvidenceClass.
    let Known::Is(sim_draw) = site_draw_from_landbase(&SiteLoadInputs {
        landbase: &lb,
        crosswalk: &xwalk,
        world: &sim_world,
        stand: &sid("S-KNOWN"),
        site_index_ref: dummy_claim_ref(),
        site_index_claim: &si_claim,
        spec: SpecHash(d32("s")),
        r: RealizationIdx(0),
        kernel_word: 7,
    })
    .unwrap() else {
        panic!("expected sim stand site");
    };
    assert_eq!(sim_draw.fvs_sn_eco_unit, Known::Is(FvsSnEcoUnit("232".to_owned())));

    // Axis with only eco-reading member refuses REF_700; mixed axis skips only the eco-reading one.
    let Known::Is(no_eco_draw) = site_draw_from_landbase(&SiteLoadInputs {
        landbase: &lb,
        crosswalk: &xwalk,
        world: &real_world,
        stand: &sid("S-NO-ECO"),
        site_index_ref: dummy_claim_ref(),
        site_index_claim: &si_claim,
        spec: SpecHash(d32("s")),
        r: RealizationIdx(0),
        kernel_word: 7,
    })
    .unwrap() else {
        panic!("expected site");
    };
    let eco_reader = AxisMember {
        axis: FluxAxis::DiameterGrowth,
        id: mid("m-eco"),
        form: FormLineage::ProcessPhysiology,
        data: DataLineage::None,
        validity: sample_validity(),
        card: CardRef(d32("c1")),
        evidence: EvidenceClass::ModelledCalibrated,
        reads_site_index: true,
        reads_eco_unit: true,
    };
    let eco_agnostic = AxisMember {
        id: mid("m-agnostic"),
        reads_eco_unit: false,
        ..eco_reader.clone()
    };
    let err = check_axis_members_for_site(std::slice::from_ref(&eco_reader), &no_eco_draw).unwrap_err();
    assert_eq!(err.code(), REF_700);
    let members = [eco_reader, eco_agnostic];
    let elig = check_axis_members_for_site(&members, &no_eco_draw).unwrap();
    assert_eq!(elig.eligible.len(), 1);
    assert_eq!(elig.eligible[0].id, mid("m-agnostic"));
    assert_eq!(elig.skipped.len(), 1);
    assert_eq!(elig.skipped[0].1.code(), REF_700);
}

#[test]
fn one_operator_two_uses_inv_grow_7() {
    // Compile-time source scan of all inventory modules (zero runtime std::fs I/O under s0k-io).
    let sources: &[&str] = &[
        include_str!("../src/lib.rs"),
        include_str!("../src/inventory/mod.rs"),
        include_str!("../src/inventory/assimilate.rs"),
        include_str!("../src/inventory/audit.rs"),
        include_str!("../src/inventory/belief.rs"),
        include_str!("../src/inventory/contrast.rs"),
        include_str!("../src/inventory/contrast_flip.rs"),
        include_str!("../src/inventory/draws.rs"),
        include_str!("../src/inventory/measurements.rs"),
        include_str!("../src/inventory/obs.rs"),
        include_str!("../src/inventory/posterior.rs"),
        include_str!("../src/inventory/reconcile.rs"),
        include_str!("../src/inventory/rollforward/mod.rs"),
        include_str!("../src/inventory/rollforward/gate.rs"),
        include_str!("../src/inventory/sbc.rs"),
        include_str!("../src/inventory/score.rs"),
        include_str!("../src/inventory/site.rs"),
        include_str!("../src/inventory/skill.rs"),
        include_str!("../src/inventory/transition.rs"),
    ];
    let (mut impls, mut sims, mut lls) = (0usize, 0usize, 0usize);
    for text in sources {
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            if trimmed.contains("impl ObservationOperator for") {
                impls += 1;
            }
            if trimmed.starts_with("fn simulate(") || trimmed == "fn simulate(" {
                sims += 1;
            }
            if trimmed.starts_with("fn log_lik(") || trimmed == "fn log_lik(" {
                lls += 1;
            }
        }
    }
    assert_eq!(impls, 5, "INV-GROW-7 requires exactly 5 ObservationOperator impls");
    assert_eq!(sims, 6, "expected 1 trait decl + 5 simulate impls");
    assert_eq!(lls, 6, "expected 1 trait decl + 5 log_lik impls");
}

#[test]
fn mini_sbc_matched_cruiser_bias_rank_uniformity() {
    let reg = fixture_registry();
    let spec = reg.spec_for("cruise-plot").unwrap();
    let design = Design::Cruise {
        prism_baf: None,
        plot_ac: Some(0.05),
        points: 8,
    };
    let (slab, tk) = single_stand_slab("S-SBC", &[(131, 10.0, 65.0, 40.0)]);
    let view = slab.stand(&tk).unwrap();
    let prior_sd = 0.03_f64;
    let n_reps = 200u64;
    let grid_n = 8usize;
    let mut rank_hist = [0.0_f64; 9];
    let master = test_key("bd161/mini-sbc");

    for rep in 0..n_reps {
        let beta_true = (prior_sd * standard_normal(&master, rep * 16)) as f32;
        let mut sim_op = CruiseOperator::new(&reg);
        sim_op.cruiser_bias = CruiserBias(beta_true);
        sim_op.height_fraction_permille = 0;
        let sim = sim_op
            .simulate(&view, &design, &spec, test_key(&format!("bd161/sbc-y-{rep}")))
            .unwrap();
        let tally = CruiseTally::from_p8_bytes(sim.body.as_deref().unwrap()).unwrap();
        let mut scorer = CruiseOperator::new(&reg);
        scorer.tally_override = Some(&tally);

        let cand_key = test_key(&format!("bd161/sbc-c-{rep}"));
        let mut cands = Vec::with_capacity(64);
        let mut lls = Vec::with_capacity(64);
        let mut max_ll = f64::NEG_INFINITY;
        for m in 0..64u64 {
            let b = (prior_sd * standard_normal(&cand_key, m)) as f32;
            let ll = scorer
                .log_lik(&view, &sim.evidence, &world_draw(m as u32, b, 0.0), &spec)
                .unwrap();
            if ll > max_ll {
                max_ll = ll;
            }
            cands.push(b);
            lls.push(ll);
        }
        let weights: Vec<f64> = lls.iter().map(|&ll| det::exp(ll - max_ll)).collect();
        let sum: f64 = weights.iter().sum();
        let u_key = test_key(&format!("bd161/sbc-u-{rep}"));
        let u0 = (f64::from(rand::draw(&u_key, 0)[0]) + 0.5) / 4_294_967_296.0;
        let mut rank = 0usize;
        let mut cdf = weights[0] / sum;
        let mut idx = 0usize;
        for i in 0..grid_n {
            let target = (u0 + (i as f64)) / (grid_n as f64);
            while target > cdf && idx + 1 < cands.len() {
                idx += 1;
                cdf += weights[idx] / sum;
            }
            if cands[idx] < beta_true {
                rank += 1;
            }
        }
        rank_hist[rank] += 1.0;
    }
    let expected = (n_reps as f64) / ((grid_n + 1) as f64);
    let chi2: f64 = rank_hist
        .iter()
        .map(|&o| (o - expected) * (o - expected) / expected)
        .sum();
    // df = 8; chi^2_{0.999} = 26.12.
    assert!(chi2 < 26.12, "mini-SBC chi2={chi2} rank_hist={rank_hist:?}");
}
