#![forbid(unsafe_code)]

//! Sealed, coordinate-free Landbase contract and kernels (Layer K0, main closure, std-only;
//! §13.1–§13.5, `B3D-WP-04-01`).
//!
//! Exactly five modules (`manifest`, `coverage`, `terrain`, `network`, `amend`). Every public
//! type is re-exported at the crate root; S0 handles (`CellId`, `TileId`, `UnitId`, `LandbaseId`,
//! `FootprintRef`, `FootprintGranularity`, `EcoUnitCode`, `FvsSnEcoUnit`) live in `fforest-core`
//! and are never redefined here:
//!
//! ```compile_fail
//! use fforest_landbase::CellId;
//! ```
//! ```compile_fail
//! use fforest_landbase::EcoUnitCode;
//! ```
//! ```compile_fail
//! use fforest_landbase::FvsSnEcoUnit;
//! ```
//!
//! `SourceInput.sha256` is strictly [`fforest_core::ids::Sha256`], never `Digest32`:
//!
//! ```compile_fail
//! use fforest_core::data_contract::LicenceTier;
//! use fforest_core::ids::{Digest32, SourceRef};
//! use fforest_landbase::{SourceInput, Vintage};
//! let _ = SourceInput {
//!     source: SourceRef(Digest32([0; 32])),
//!     sha256: Digest32([0; 32]),
//!     tier: LicenceTier::T1PublicDomain,
//!     vintage: Vintage { year: 2026, edition: "v1".into() },
//! };
//! ```
//!
//! `UnitRef` is a typed coverage handle and never wraps `UnitId`:
//!
//! ```compile_fail
//! use fforest_core::ids::UnitId;
//! use fforest_landbase::UnitRef;
//! let _ = UnitRef::Unit(UnitId(1));
//! ```
//!
//! No `Default` impl exists on types whose zero value would mean flat ground, never cut, not
//! adjacent, or empty coverage (`INV-LB-7`):
//!
//! ```compile_fail
//! let _ = fforest_landbase::CellTerrain::default();
//! ```
//! ```compile_fail
//! let _ = fforest_landbase::Adjacency::default();
//! ```
//! ```compile_fail
//! let _ = fforest_landbase::Coverage::default();
//! ```
//! ```compile_fail
//! let _ = fforest_landbase::UnitTerrain::default();
//! ```
//!
//! Retired §13.6 codes `133` and `137` have no constant (`B3D-WP-04-09`, `BD-122`):
//!
//! ```compile_fail
//! let _ = fforest_core::refusal::REF_133;
//! ```
//! ```compile_fail
//! let _ = fforest_core::refusal::REF_137;
//! ```
//!
//! Neither [`Landbase`] nor [`LandbaseView`] exposes `area_legal` (`INV-LB-2`, `B3D-WP-04-25`):
//!
//! ```compile_fail
//! fn check(lb: &fforest_landbase::Landbase, u: &fforest_landbase::UnitRef) {
//!     let _ = lb.area_legal(u);
//! }
//! ```
//! ```compile_fail
//! fn check<V: fforest_landbase::LandbaseView>(v: &V, u: &fforest_landbase::UnitRef) {
//!     let _ = v.area_legal(u);
//! }
//! ```
//!
//! Sealed [`LandbaseManifest`] cannot be mutated after [`load`] (`sealed_manifest_has_no_setter`,
//! `INV-LB-9`, `BD-124`, `B3D-WP-04-31`):
//!
//! ```compile_fail
//! fn sealed_manifest_has_no_setter(lb: &mut fforest_landbase::Landbase) {
//!     let _ = lb.manifest_mut();
//! }
//! ```
//! ```compile_fail
//! fn sealed_manifest_immutable(lb: &fforest_landbase::Landbase) {
//!     lb.manifest().cell_m = 10;
//! }
//! ```
//!
//! [`OpeningRecord::evidence`] is mandatory (no omission, no `Default`) and read-only
//! [`Landbase`] exposes no opening-kind setter (`BD-127`, `INV-LB-10`):
//!
//! ```compile_fail
//! use fforest_core::ids::{Digest32, FootprintGranularity, FootprintRef, LandbaseId, StandId};
//! use fforest_core::units::{Known, UnknownWhy};
//! use fforest_landbase::{OpeningKind, OpeningRecord, UnitRef};
//! let _ = OpeningRecord {
//!     unit: UnitRef::Stand(StandId::new("S1").unwrap()),
//!     footprint: FootprintRef {
//!         landbase: LandbaseId(Digest32([0; 32])),
//!         atoms: Digest32([1; 32]),
//!         granularity: FootprintGranularity::ExactFaces { faces: Digest32([2; 32]) },
//!     },
//!     opened_at: Known::Unknown(UnknownWhy::Unrecorded),
//!     kind: OpeningKind::VerifiedClearcut,
//! };
//! ```
//! ```compile_fail
//! let _ = fforest_landbase::OpeningRecord::default();
//! ```
//! ```compile_fail
//! fn promote_opening(lb: &mut fforest_landbase::Landbase) {
//!     lb.set_opening_kind(0, fforest_landbase::OpeningKind::VerifiedClearcut);
//! }
//! ```

pub mod amend;
pub mod coverage;
pub mod manifest;
pub mod network;
pub mod terrain;

pub use amend::{
    AmendOp, AmendState, Amended, AmendmentBody, AmendmentFaceMap, FMT_LBAMEND1_DOMAIN,
    HarvestUnitChange, LandbaseAmendment, LandbaseDiff, RecompiledTiles,
    SOURCE_ROLE_OUTPUT_PREFIX, SplitChoice, SupersessionEntry, UnitChange, UnitChangeKind, apply,
    apply_with_states, canonicalize_face_ids, choose_split, diff, format_lbamend_toml,
    format_unit_ref, head, head_with_states, parse_lbamend_toml, parse_unit_ref, refuse_135,
    refuse_256, resolve_source_role, resolve_stage8_evidence_role, source_role_output_entry,
};

pub use coverage::{
    Adjacency, AgentCode, AreaError, AreaGis, CellCoverage, Counted, Coverage, CoverageAtom,
    CoverageDictionaries, CoverageError, CoverageIndex, DEFAULT_FRAGMENTED_BOUND, DateSource,
    ExternalOpening, FaceId, FaceIncidence, HarvestUnit, KindTag, OpeningKind, OpeningRecord,
    PlotJoinTarget, ReclassifyCheck, SourceRole, TileAtoms, TopologyEdition, TopologyError,
    UnitArea, UnitError, UnitRef, UnknownCause, WEDGE_EDITION_ID, adjacent_under, area_bound,
    check_area_gis_class, check_inv_lb1, check_support_resolution, counts, default_units,
    filter_pre_horizon, is_fragmented, is_inferred, opened_at_from, opening_components,
    projection_bound_cm2, reclassify_check, refuse_136, refuse_plot_recovery, stand_footprints,
    topology_knownness_for_source, true_bearing_ddeg, try_opened_at_from, validate_face_map,
    validate_opening_evidence, validate_refine_face_op, validate_units,
};

pub use manifest::{
    AreaRow, CertificateRow, CrsCode, Direction, FMT_LB1_AOA_DOMAIN,
    FMT_LB1_FOOTPRINT_ATOMS_DOMAIN, FMT_LB1_FOOTPRINT_FACES_DOMAIN, FMT_LB1_MAGIC,
    FMT_LB1_MANIFEST_DOMAIN, FMT_LB1_ROOT_DOMAIN, FMT_LB1_TRANSFORM_DOMAIN, FMT_LB1_VERSION,
    FaceOrderKey, FootprintRow, Formation, FuelConnectivity, Knownness, Landbase, LandbaseArtifact,
    LandbaseManifest, LandbaseRow, LandbaseSummary, LandbaseTypeError, LocalMetricSpec,
    MVC0_OPENINGS_KNOWN_FROM_US, Producer, RouteProvenanceRow, Sealed, SourceInput, StageReceipt,
    StreamCrossing, SupersessionError, TABLE_KEYS, TRANSFERRED_ORACLE_LABEL, Tables, TileAtomGroup,
    TileSumRow, TransformReceipt, TransformStep, UNIT_METRE, UNIT_SQUARE_METRE, UnitFormation,
    UnitShape, UnknownTally, VerticalRef, Vintage, aoa_for_landbase, canonical_face_order,
    compute_table_digests, decode, encode, encode_structural, footprint_atoms_digest,
    footprint_faces_digest, load, require_certifiable, require_certifiable_producer,
    require_certifiable_with_id, root, root_from_digests, try_root, validate_vintage_supersession,
};

pub use network::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteClaim,
    RouteError, RouteEvidence, RouteGap, RouteGapReason, RouteInputs, RoutePath, RouteProvenance,
    RouteRead, RouteTables, UnitAccess, compile_routes, route_search,
};

pub use terrain::{
    CellSlope, CellTerrain, ECO_CROSSWALK_FVS_REV, ECO_CROSSWALK_MAX_LINE, ECO_CROSSWALK_MIN_LINE,
    EcoCrosswalk, EcoCrosswalkRow, MAX_SITE_SLOPE_PERMILLE, ResolutionCertificate,
    SIM_ECO_DEFAULT_DOMAIN, SIM_ECO_DEFAULT_OUTPUT_PREFIX, SIM_THRESHOLDS, SimEcoDefault,
    SiteError, StandSite, TerrainBlock, TerrainClass, TerrainProfile, TerrainRead, TerrainRule,
    TerrainSource, UnitTerrain, fvs_sn_for_stand, harvest_unit_terrain, refuse_138,
    sim_eco_default, sim_eco_default_receipt_entry, stand_site, terrain_class, unit_meets_subgrid,
    unit_terrain, unit_terrain_rows_for_stand_and_smz,
};

/// K0 kernel read API (§13.4, `BD-132`, `B3D-WP-04-13`, frozen at `BD-149`).
///
/// Absent evidence reads `Known::Unknown(..)`, never zero, flat ground, empty adjacency, or
/// "never cut". Object-safe so every downstream kernel programs against `&dyn LandbaseView`
/// without knowing the artifact's producer (`ADR-LB-03`) or touching coordinates (`INV-LB-6`).
pub trait LandbaseView {
    fn landbase_id(&self) -> fforest_core::ids::LandbaseId;
    fn manifest(&self) -> &LandbaseManifest;
    fn knownness(&self, u: UnitRef) -> Knownness;
    fn coverage(&self, u: UnitRef) -> fforest_core::units::Known<Vec<Coverage>>;
    fn atoms(&self, c: fforest_core::ids::CellId) -> fforest_core::units::Known<Vec<CoverageAtom>>;
    fn area_gis(&self, u: UnitRef) -> fforest_core::units::Known<AreaGis>;
    fn footprint_atoms(
        &self,
        f: &fforest_core::ids::FootprintRef,
    ) -> fforest_core::units::Known<Vec<(fforest_core::ids::CellId, u16, u32)>>;
    fn resolve_support(
        &self,
        s: &fforest_claim::claim::support::SpatialSupport,
    ) -> Result<Vec<(fforest_core::ids::CellId, u16, u32)>, fforest_core::refusal::Refusal>;
    fn cell_terrain(
        &self,
        c: fforest_core::ids::CellId,
    ) -> fforest_core::units::Known<CellTerrain>;
    fn unit_terrain(&self, u: UnitRef) -> fforest_core::units::Known<UnitTerrain>;
    fn terrain_class(
        &self,
        u: UnitRef,
        w: &fforest_core::ids::WorldKind,
        t: Option<&fforest_core::data_contract::TerrainThresholds>,
    ) -> fforest_core::units::Known<TerrainRead>;
    fn stand_site(&self, s: fforest_core::ids::StandId) -> fforest_core::units::Known<StandSite>;
    fn harvest_unit(
        &self,
        id: fforest_core::ids::UnitId,
    ) -> fforest_core::units::Known<HarvestUnit>;
    fn harvest_unit_class(
        &self,
        id: fforest_core::ids::UnitId,
        w: &fforest_core::ids::WorldKind,
        t: Option<&fforest_core::data_contract::TerrainThresholds>,
    ) -> fforest_core::units::Known<TerrainRead>;
    fn stand_footprint(
        &self,
        s: fforest_core::ids::StandId,
    ) -> fforest_core::units::Known<fforest_core::ids::FootprintRef>;
    fn fvs_sn_eco_unit(
        &self,
        s: fforest_core::ids::StandId,
        x: &EcoCrosswalk,
        w: &fforest_core::ids::WorldKind,
    ) -> fforest_core::units::Known<(
        fforest_core::data_contract::FvsSnEcoUnit,
        fforest_core::units::EvidenceClass,
    )>;
    fn adjacency(&self, u: UnitRef) -> fforest_core::units::Known<Vec<Adjacency>>;
    fn face_incidence(&self, f: FaceId) -> fforest_core::units::Known<Vec<FaceIncidence>>;
    fn openings(&self, u: UnitRef) -> fforest_core::units::Known<Vec<OpeningRecord>>;
    fn external_openings(&self) -> fforest_core::units::Known<Vec<ExternalOpening>>;
    fn market_attach(
        &self,
        n: fforest_core::ids::MarketNodeId,
    ) -> fforest_core::units::Known<MarketAttach>;
    fn route(
        &self,
        from: fforest_core::ids::UnitId,
        to: fforest_core::ids::MarketNodeId,
        month: u8,
    ) -> fforest_core::units::Known<RouteRead>;
}

/// Marker trait for downstream carriers whose canonical identity binds a sealed [`LandbaseId`]
/// (`WorldSpec` seed, `EvidenceCut`, `PlanCertificate`; `BD-124`, `INV-LB-9`, `B3D-WP-04-31 (2)`).
pub trait BindsLandbase {
    fn landbase(&self) -> &fforest_core::ids::LandbaseId;
}
