//! Sealed Landbase manifest DTOs, canonical `FMT-LB-1/manifest` digest, and `B3D-WP-04-44`
//! `require_certifiable` guard (`BD-120`, `BD-130` partial; §13.3–§13.4, INV-LB-6, INV-LB-8).
//!
//! `LandbaseManifest` is the **only** public type in the main closure holding a CRS (`CrsCode`)
//! or grid origin (`grid_origin_mm`). Layer K0, std-only, zero filesystem/network/env/clock I/O.

use std::fmt;

use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{Digest32, LandbaseId, Sha256, SourceRef, TileId};
use fforest_core::refusal::{REF_259, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{ExactQty, MeasUnit};

/// BLAKE3 `derive_key` domain for `LandbaseManifest` canonical P-8 JSON (`B3D-WP-04-08`).
pub const FMT_LB1_MANIFEST_DOMAIN: &str = "FMT-LB-1/manifest";
/// Required descriptive phrase for a `Transferred` oracle-lane Landbase (`B3D-WP-04-44`).
pub const TRANSFERRED_ORACLE_LABEL: &str = "Transferred oracle-lane Landbase";
/// Append-only `FMT-UNITS-1` unit row id for metre (`m`, SI `1/1`).
pub const UNIT_METRE: MeasUnit = MeasUnit(5);
/// Append-only `FMT-UNITS-1` unit row id for square metre (`m²`, SI `1/1`).
pub const UNIT_SQUARE_METRE: MeasUnit = MeasUnit(8);

/// Typed construction error for §13.4 coordinate-free Landbase DTOs (`BD-120`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LandbaseTypeError {
    /// `CellTerrain`: `slope_permille == 0` forbids `aspect_ddeg = Some(_)`.
    FlatCellHasAspect(u16),
    /// `CellTerrain`: `slope_permille > 0` requires `aspect_ddeg = Some(_)`.
    SlopedCellMissingAspect(u16),
    /// `aspect_ddeg` or `bearing_ddeg` must lie in `0..3600` (decidegrees `0.0°..=359.9°`).
    AngleOutOfRange(u16),
    /// `Adjacency` / `FaceIncidence`: a unit or face cannot be adjacent to itself.
    SelfAdjacency,
    /// `ExactQty` unit or scale mismatch against `B3D-WP-04-04` (`m²` scale 4, `m` scale 3).
    InvalidExactQty {
        field: &'static str,
        expected_unit: MeasUnit,
        expected_scale: u8,
        got_unit: MeasUnit,
        got_scale: u8,
    },
    /// `RoadClass` string outside the exact five spellings (`Paved`, `AllWeather`, `DryWeather`,
    /// `Native`, `Closed`).
    UnknownRoadClass(String),
}

impl fmt::Display for LandbaseTypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FlatCellHasAspect(a) => {
                write!(f, "flat cell (slope_permille == 0) cannot carry aspect {a}")
            }
            Self::SlopedCellMissingAspect(s) => {
                write!(f, "sloped cell (slope_permille == {s}) requires aspect_ddeg")
            }
            Self::AngleOutOfRange(a) => {
                write!(f, "angle {a} ddeg out of range 0..3600")
            }
            Self::SelfAdjacency => write!(f, "self-adjacency (a == b) is forbidden"),
            Self::InvalidExactQty {
                field,
                expected_unit,
                expected_scale,
                got_unit,
                got_scale,
            } => write!(
                f,
                "{field}: expected unit {} scale {expected_scale}, got unit {} scale {got_scale}",
                expected_unit.0, got_unit.0
            ),
            Self::UnknownRoadClass(s) => write!(f, "unknown RoadClass spelling: {s:?}"),
        }
    }
}

impl std::error::Error for LandbaseTypeError {}

pub(crate) fn check_exact_qty(
    field: &'static str,
    qty: &ExactQty,
    expected_unit: MeasUnit,
    expected_scale: u8,
) -> Result<(), LandbaseTypeError> {
    if qty.unit != expected_unit || qty.scale != expected_scale {
        return Err(LandbaseTypeError::InvalidExactQty {
            field,
            expected_unit,
            expected_scale,
            got_unit: qty.unit,
            got_scale: qty.scale,
        });
    }
    Ok(())
}

/// Registered EPSG code (e.g. `"EPSG:5070"`, `"EPSG:3005"`). Appears **only** in
/// [`LandbaseManifest`] (`INV-LB-6`).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CrsCode(pub String);

impl Canonical for CrsCode {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        Ok(Self(String::from_value(value)?))
    }
}

/// Landbase compiler producer tag (`ADR-LB-03`: two producers, one sealed artifact type).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Producer {
    FforestGeo { version: String },
    ExternalOracle { tool: String, version: String },
}

impl Canonical for Producer {
    fn to_value(&self) -> Value {
        match self {
            Self::FforestGeo { version } => obj([
                ("kind", Value::str("FforestGeo")),
                ("version", version.to_value()),
            ]),
            Self::ExternalOracle { tool, version } => obj([
                ("kind", Value::str("ExternalOracle")),
                ("tool", tool.to_value()),
                ("version", version.to_value()),
            ]),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let kind = String::from_value(
            value
                .get("kind")
                .ok_or_else(|| CanonicalError::new(0, "Producer missing kind"))?,
        )?;
        match kind.as_str() {
            "FforestGeo" => {
                require_fields(value, &["kind", "version"])?;
                Ok(Self::FforestGeo {
                    version: String::from_value(value.get("version").expect("validated"))?,
                })
            }
            "ExternalOracle" => {
                require_fields(value, &["kind", "tool", "version"])?;
                Ok(Self::ExternalOracle {
                    tool: String::from_value(value.get("tool").expect("validated"))?,
                    version: String::from_value(value.get("version").expect("validated"))?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown Producer kind")),
        }
    }
}

/// Admitted elevation datum, units, and optional epoch (`FS-03`; e.g. `NAVD88`, `CGVD2013`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerticalRef {
    pub datum: String,
    pub units: String,
    pub epoch: Option<String>,
}

impl Canonical for VerticalRef {
    fn to_value(&self) -> Value {
        obj([
            ("datum", self.datum.to_value()),
            ("epoch", self.epoch.to_value()),
            ("units", self.units.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["datum", "epoch", "units"])?;
        Ok(Self {
            datum: String::from_value(value.get("datum").expect("validated"))?,
            units: String::from_value(value.get("units").expect("validated"))?,
            epoch: Option::<String>::from_value(value.get("epoch").expect("validated"))?,
        })
    }
}

/// Local Jacobian scale anisotropy, within-tile convergence bound, and slope error (`FS-03`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalMetricSpec {
    pub max_scale_anisotropy_ppm: u32,
    pub max_tile_convergence_var_ddeg: u16,
    pub slope_err_permille: u16,
}

impl Canonical for LocalMetricSpec {
    fn to_value(&self) -> Value {
        obj([
            (
                "max_scale_anisotropy_ppm",
                Value::Int(i128::from(self.max_scale_anisotropy_ppm)),
            ),
            (
                "max_tile_convergence_var_ddeg",
                Value::Int(i128::from(self.max_tile_convergence_var_ddeg)),
            ),
            (
                "slope_err_permille",
                Value::Int(i128::from(self.slope_err_permille)),
            ),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "max_scale_anisotropy_ppm",
                "max_tile_convergence_var_ddeg",
                "slope_err_permille",
            ],
        )?;
        Ok(Self {
            max_scale_anisotropy_ppm: u32::from_value(
                value.get("max_scale_anisotropy_ppm").expect("validated"),
            )?,
            max_tile_convergence_var_ddeg: u16::from_value(
                value
                    .get("max_tile_convergence_var_ddeg")
                    .expect("validated"),
            )?,
            slope_err_permille: u16::from_value(
                value.get("slope_err_permille").expect("validated"),
            )?,
        })
    }
}

/// Pinned source release vintage (§33).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Vintage {
    pub year: u16,
    pub edition: String,
}

impl Canonical for Vintage {
    fn to_value(&self) -> Value {
        obj([
            ("edition", self.edition.to_value()),
            ("year", Value::Int(i128::from(self.year))),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["edition", "year"])?;
        Ok(Self {
            year: u16::from_value(value.get("year").expect("validated"))?,
            edition: String::from_value(value.get("edition").expect("validated"))?,
        })
    }
}

/// Admitted source provenance record inside [`LandbaseManifest::inputs`] (§13.4, §33).
///
/// `sha256` hashes external raw bytes and is never converted to a [`Digest32`] (§8.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceInput {
    pub source: SourceRef,
    pub sha256: Sha256,
    pub tier: LicenceTier,
    pub vintage: Vintage,
}

impl Canonical for SourceInput {
    fn to_value(&self) -> Value {
        obj([
            ("sha256", self.sha256.to_value()),
            ("source", self.source.to_value()),
            ("tier", self.tier.to_value()),
            ("vintage", self.vintage.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["sha256", "source", "tier", "vintage"])?;
        Ok(Self {
            source: SourceRef::from_value(value.get("source").expect("validated"))?,
            sha256: Sha256::from_value(value.get("sha256").expect("validated"))?,
            tier: LicenceTier::from_value(value.get("tier").expect("validated"))?,
            vintage: Vintage::from_value(value.get("vintage").expect("validated"))?,
        })
    }
}

/// Sealed Landbase manifest (§13.4; exact field order with `B3D-FINAL-04` `[u32; 4]` tolerances).
///
/// This is the **only** place a CRS or grid origin appears in main-closure public types
/// (`INV-LB-6`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseManifest {
    /// Registered EPSG code (e.g. `"EPSG:5070"`, `"EPSG:3005"`).
    pub crs: CrsCode,
    /// Admitted elevation datum, units, and optional epoch (`FS-03`; 157 on mismatch).
    pub vertical_ref: VerticalRef,
    /// Local Jacobian scale and within-tile convergence bounds (`FS-03`).
    pub metric: LocalMetricSpec,
    /// Cell spacing in metres (30 for M0, `ADR-LB-01`).
    pub cell_m: u16,
    /// Cells per tile side (TARGET `1,024`, ~30.7 km at 30 m).
    pub tile_cells: u32,
    /// Sparse subgrid spacing in metres (`Some(10)` where a sparse terrain tile exists).
    pub terrain_subgrid_m: Option<u16>,
    /// Grid north → true north angle per tile in `10⁻⁴` degrees.
    pub convergence: Vec<(TileId, i32)>,
    /// Admitted source inputs in input order (§33).
    pub inputs: Vec<SourceInput>,
    /// Producer tag (`FforestGeo` or `ExternalOracle`).
    pub producer: Producer,
    /// Registry easting/northing origin in millimetres (default `[0, 0]`).
    pub grid_origin_mm: [i64; 2],
    /// Admitted CRS transform receipt digests (`FMT-LB-1/transform`), in input order.
    pub transforms: Vec<Digest32>,
    /// `[segmentation_mm, snapping_mm, projection_ppm, access_mm]` (`B3D-FINAL-04`).
    pub tolerances: [u32; 4],
    /// Opening history is recorded strictly before this instant.
    pub horizon_start: ForestTime,
}

impl LandbaseManifest {
    /// Encode to canonical P-8 JSON bytes.
    pub fn to_p8(&self) -> Vec<u8> {
        canonical::to_bytes(self).expect("LandbaseManifest is always canonically encodable")
    }

    /// Keyed BLAKE3 manifest digest (`derive_key("FMT-LB-1/manifest")`, `B3D-WP-04-08`).
    pub fn manifest_digest(&self) -> Digest32 {
        Digest32::derive(FMT_LB1_MANIFEST_DOMAIN, &self.to_p8())
    }
}

impl Canonical for LandbaseManifest {
    fn to_value(&self) -> Value {
        let conv = Value::Array(
            self.convergence
                .iter()
                .map(|(t, a)| Value::Array(vec![t.to_value(), Value::Int(i128::from(*a))]))
                .collect(),
        );
        let origin = Value::Array(vec![
            Value::Int(i128::from(self.grid_origin_mm[0])),
            Value::Int(i128::from(self.grid_origin_mm[1])),
        ]);
        let tols = Value::Array(
            self.tolerances
                .iter()
                .map(|&v| Value::Int(i128::from(v)))
                .collect(),
        );
        obj([
            ("cell_m", Value::Int(i128::from(self.cell_m))),
            ("convergence", conv),
            ("crs", self.crs.to_value()),
            ("grid_origin_mm", origin),
            ("horizon_start", self.horizon_start.to_value()),
            ("inputs", self.inputs.to_value()),
            ("metric", self.metric.to_value()),
            ("producer", self.producer.to_value()),
            ("terrain_subgrid_m", self.terrain_subgrid_m.to_value()),
            ("tile_cells", Value::Int(i128::from(self.tile_cells))),
            ("tolerances", tols),
            ("transforms", self.transforms.to_value()),
            ("vertical_ref", self.vertical_ref.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "cell_m",
                "convergence",
                "crs",
                "grid_origin_mm",
                "horizon_start",
                "inputs",
                "metric",
                "producer",
                "terrain_subgrid_m",
                "tile_cells",
                "tolerances",
                "transforms",
                "vertical_ref",
            ],
        )?;
        let Value::Array(conv_raw) = value.get("convergence").expect("validated") else {
            return Err(CanonicalError::new(0, "convergence must be array"));
        };
        let mut convergence = Vec::with_capacity(conv_raw.len());
        for pair in conv_raw {
            let Value::Array(elems) = pair else {
                return Err(CanonicalError::new(0, "convergence entry must be array"));
            };
            if elems.len() != 2 {
                return Err(CanonicalError::new(0, "convergence entry length != 2"));
            }
            convergence.push((TileId::from_value(&elems[0])?, i32::from_value(&elems[1])?));
        }
        let origin_v = Vec::<i64>::from_value(value.get("grid_origin_mm").expect("validated"))?;
        let grid_origin_mm = <[i64; 2]>::try_from(origin_v)
            .map_err(|_| CanonicalError::new(0, "grid_origin_mm length != 2"))?;
        let tol_v = Vec::<u32>::from_value(value.get("tolerances").expect("validated"))?;
        let tolerances = <[u32; 4]>::try_from(tol_v)
            .map_err(|_| CanonicalError::new(0, "tolerances length != 4"))?;
        Ok(Self {
            crs: CrsCode::from_value(value.get("crs").expect("validated"))?,
            vertical_ref: VerticalRef::from_value(value.get("vertical_ref").expect("validated"))?,
            metric: LocalMetricSpec::from_value(value.get("metric").expect("validated"))?,
            cell_m: u16::from_value(value.get("cell_m").expect("validated"))?,
            tile_cells: u32::from_value(value.get("tile_cells").expect("validated"))?,
            terrain_subgrid_m: Option::<u16>::from_value(
                value.get("terrain_subgrid_m").expect("validated"),
            )?,
            convergence,
            inputs: Vec::<SourceInput>::from_value(value.get("inputs").expect("validated"))?,
            producer: Producer::from_value(value.get("producer").expect("validated"))?,
            grid_origin_mm,
            transforms: Vec::<Digest32>::from_value(value.get("transforms").expect("validated"))?,
            tolerances,
            horizon_start: ForestTime::from_value(value.get("horizon_start").expect("validated"))?,
        })
    }
}

/// Certification producer gate (`B3D-WP-04-44`, `INV-LB-8`, `BD-130`).
///
/// Inspects **only** `producer`:
/// - `Producer::ExternalOracle { .. }` refuses `FFOREST-REF-259` (`exit = 8`, `retryable = false`),
///   naming `id` in `where_` and referring to `Transferred` oracle-lane Landbase in `what`.
/// - `Producer::FforestGeo { .. }` returns `Ok(())`.
///
/// A certifying gate additionally requires `GATE-GEO-01..03` records (§13.10).
pub fn require_certifiable_producer(producer: &Producer, id: LandbaseId) -> Result<(), Refusal> {
    match producer {
        Producer::ExternalOracle { .. } => {
            let loc = format!("landbase.require_certifiable.{}", id.0);
            Err(Refusal::at(REF_259, loc).expect("built-in refusal 259 with hex landbase id"))
        }
        Producer::FforestGeo { .. } => Ok(()),
    }
}

/// Convenience wrapper binding a sealed [`LandbaseId`] alongside [`LandbaseManifest`]
/// (`B3D-WP-04-44`).
pub fn require_certifiable_with_id(
    m: &LandbaseManifest,
    id: LandbaseId,
) -> Result<(), Refusal> {
    require_certifiable_producer(&m.producer, id)
}

/// Frozen `B3D-WP-04-44` signature (`fforest_landbase::manifest::require_certifiable`).
///
/// Refuses `FFOREST-REF-259` (exit `8`, `retryable = false`) for `Producer::ExternalOracle`,
/// carrying the manifest's canonical `FMT-LB-1/manifest` digest as the `LandbaseId` locator;
/// returns `Ok(())` for `Producer::FforestGeo`. Checks only `m.producer`.
pub fn require_certifiable(m: &LandbaseManifest) -> Result<(), Refusal> {
    require_certifiable_producer(&m.producer, LandbaseId(m.manifest_digest()))
}

/// Validation failure for an M0 `INV-LB-9` source-vintage supersession amendment
/// (`BD-124`, `B3D-WP-04-31 (3)`). Full amendment compilation and `FFOREST-REF-135` live in `BD-140`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SupersessionError {
    SameId,
    BaseMismatch,
    ResultMismatch,
    ExpectedSingleReplaceSource,
    SourceNotInBase,
    SourceUnchanged,
}

impl fmt::Display for SupersessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SameId => write!(f, "supersession requires base != result"),
            Self::BaseMismatch => write!(f, "amendment.base does not equal base_id"),
            Self::ResultMismatch => write!(f, "amendment.result does not equal result_id"),
            Self::ExpectedSingleReplaceSource => {
                write!(f, "vintage supersession must contain exactly one ReplaceSource op")
            }
            Self::SourceNotInBase => {
                write!(f, "ReplaceSource names a SourceRef absent from base_manifest.inputs")
            }
            Self::SourceUnchanged => {
                write!(f, "ReplaceSource must change vintage or sha256")
            }
        }
    }
}

impl std::error::Error for SupersessionError {}

/// Verify that `amendment` is a well-formed M0 vintage supersession from `(base_manifest, base_id)`
/// to `result_id` (`BD-124`, `INV-LB-9`, `B3D-WP-04-31 (3)`, `-51`):
/// `base_id != result_id`, single `AmendOp::ReplaceSource(new_input)` naming an existing
/// `SourceRef` in `base_manifest.inputs` with a different `vintage` or `sha256`.
pub fn validate_vintage_supersession(
    base_manifest: &LandbaseManifest,
    base_id: &LandbaseId,
    amendment: &crate::amend::LandbaseAmendment,
    result_id: &LandbaseId,
) -> Result<(), SupersessionError> {
    if base_id == result_id {
        return Err(SupersessionError::SameId);
    }
    if &amendment.base != base_id {
        return Err(SupersessionError::BaseMismatch);
    }
    if &amendment.result != result_id {
        return Err(SupersessionError::ResultMismatch);
    }
    let [crate::amend::AmendOp::ReplaceSource(new_input)] = amendment.ops.as_slice() else {
        return Err(SupersessionError::ExpectedSingleReplaceSource);
    };
    let Some(old) = base_manifest
        .inputs
        .iter()
        .find(|i| i.source == new_input.source)
    else {
        return Err(SupersessionError::SourceNotInBase);
    };
    if old.vintage == new_input.vintage && old.sha256 == new_input.sha256 {
        return Err(SupersessionError::SourceUnchanged);
    }
    Ok(())
}

pub(crate) fn producer_token(producer: &Producer) -> String {
    match producer {
        Producer::FforestGeo { version } => sanitize_token(&format!("FforestGeo:{version}")),
        Producer::ExternalOracle { tool, version } => {
            sanitize_token(&format!("ExternalOracle:{tool}:{version}"))
        }
    }
}

// ---------------------------------------------------------------------------
// BD-132: §13.7 FMT-ENV-1 envelope types (B3D-WP-04-16, -91, -97; INV-ENV-2)
// ---------------------------------------------------------------------------

/// Typed §13.7 `FMT-ENV-1` envelope summary for a sealed Landbase (`BD-132`, frozen at `BD-149`,
/// wired into `Data::Landbase(LandbaseSummary)` by `BD-303`; `B3D-WP-04-16`, `-91`).
///
/// Carries typed values only (ids, `Known` tags, `ExactQty` with unit, `Ratio`, `ClaimCard`,
/// integer counts, and calendar vintage years); never bare untyped measurand numbers (`INV-ENV-2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseSummary {
    pub landbase_id: LandbaseId,
    pub producer: Producer,
    pub evidence_class: fforest_core::units::EvidenceClass,
    pub vintages: Vec<(SourceRef, Vintage)>,
    pub unknown: UnknownTally,
    pub supersedes: Option<LandbaseId>,
    pub superseded_by: Option<LandbaseId>,
    pub rows: Vec<LandbaseRow>,
}

/// One typed §13.7 `inspect` row inside [`LandbaseSummary::rows`] (`B3D-WP-04-97`, `INV-ENV-2`).
///
/// Areas and lengths are [`ExactQty`], slopes (`p/1000`) and bearings (`ddeg/3600`) are lowest-term
/// [`Ratio`], `Area` carries the minted per-world [`fforest_claim::claim::ClaimCard`], and
/// `Opening` omits `FootprintRef` so no bare `area_slack_cm2` enters the envelope.
#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum LandbaseRow {
    Area {
        area_gis: fforest_core::units::Known<fforest_claim::claim::ClaimCard>,
    },
    Coverage {
        unit: crate::coverage::UnitRef,
        cell: fforest_core::ids::CellId,
        area: ExactQty,
    },
    Terrain {
        unit: crate::coverage::UnitRef,
        slope_p50: fforest_core::units::Ratio,
        slope_p90: fforest_core::units::Ratio,
        class: crate::terrain::TerrainClass,
        source: crate::terrain::TerrainSource,
    },
    Adjacency {
        a: crate::coverage::UnitRef,
        b: crate::coverage::UnitRef,
        shared_edge: ExactQty,
        corner_contact: bool,
        gap: ExactQty,
        bearing: Option<fforest_core::units::Ratio>,
    },
    Opening {
        unit: crate::coverage::UnitRef,
        kind: crate::coverage::OpeningKind,
        opened_at: fforest_core::units::Known<ForestTime>,
        evidence: fforest_core::ids::EvidenceRef,
    },
    Route(crate::network::RouteRead),
}

fn terrain_class_value(c: crate::terrain::TerrainClass) -> Value {
    Value::str(match c {
        crate::terrain::TerrainClass::Ground => "Ground",
        crate::terrain::TerrainClass::GroundSteep => "GroundSteep",
        crate::terrain::TerrainClass::CableCandidate => "CableCandidate",
        crate::terrain::TerrainClass::Unknown => "Unknown",
    })
}

fn terrain_source_value(s: crate::terrain::TerrainSource) -> Value {
    match s {
        crate::terrain::TerrainSource::Dem30 => obj([("kind", Value::str("Dem30"))]),
        crate::terrain::TerrainSource::Dem10Sparse => obj([("kind", Value::str("Dem10Sparse"))]),
        crate::terrain::TerrainSource::NativeFine { res_dm } => obj([
            ("kind", Value::str("NativeFine")),
            (
                "res",
                ExactQty::new(i128::from(res_dm), 1, UNIT_METRE).to_value(),
            ),
        ]),
    }
}

fn distance_basis_value(b: crate::network::DistanceBasis) -> Value {
    match b {
        crate::network::DistanceBasis::GeodesicEllipsoid => {
            obj([("kind", Value::str("GeodesicEllipsoid"))])
        }
        crate::network::DistanceBasis::LocalTangentGround => {
            obj([("kind", Value::str("LocalTangentGround"))])
        }
        crate::network::DistanceBasis::ProjectedGrid { max_scale_err_ppm } => obj([
            ("kind", Value::str("ProjectedGrid")),
            (
                "max_scale_err",
                fforest_core::units::Ratio::new(i64::from(max_scale_err_ppm), 1_000_000)
                    .expect("valid ppm ratio")
                    .to_value(),
            ),
        ]),
    }
}

fn route_read_value(rr: &crate::network::RouteRead) -> Value {
    match rr {
        crate::network::RouteRead::Claim(c) => obj([
            (
                "class_mix",
                Value::Array(
                    c.class_mix
                        .iter()
                        .map(|(rc, q)| Value::Array(vec![rc.to_value(), q.to_value()]))
                        .collect(),
                ),
            ),
            ("distance", c.distance.to_value()),
            ("distance_basis", distance_basis_value(c.distance_basis)),
            ("from", c.from.to_value()),
            ("kind", Value::str("Claim")),
            ("provenance", c.provenance.to_value()),
            ("season", Value::str(format!("0x{:04X}", c.season.0))),
            ("to", c.to.to_value()),
        ]),
        crate::network::RouteRead::Gap(g) => obj([
            ("kind", Value::str("Gap")),
            ("node", g.node.to_value()),
            (
                "reason",
                Value::str(match g.reason {
                    crate::network::RouteGapReason::Closed => "Closed",
                    crate::network::RouteGapReason::Unattached => "Unattached",
                    crate::network::RouteGapReason::NoPath => "NoPath",
                    crate::network::RouteGapReason::MixedBasis => "MixedBasis",
                }),
            ),
            ("season", Value::str(format!("0x{:04X}", g.season.0))),
            ("unit", g.unit.to_value()),
        ]),
    }
}

impl LandbaseRow {
    /// Convert a [`crate::coverage::Coverage`] row to a typed `LandbaseRow::Coverage` (`m²`, scale 4).
    pub fn from_coverage(row: &crate::coverage::Coverage) -> Self {
        Self::Coverage {
            unit: row.unit.clone(),
            cell: row.cell,
            area: ExactQty::new(i128::from(row.area_cm2), 4, UNIT_SQUARE_METRE),
        }
    }

    /// Convert a [`crate::terrain::UnitTerrain`] row to a typed `LandbaseRow::Terrain` with
    /// lowest-terms `Ratio` slopes (`p / 1000`).
    pub fn from_terrain(row: &crate::terrain::UnitTerrain) -> Self {
        Self::Terrain {
            unit: row.unit.clone(),
            slope_p50: fforest_core::units::Ratio::new(i64::from(row.slope_p50_permille), 1_000)
                .expect("valid slope ratio"),
            slope_p90: fforest_core::units::Ratio::new(i64::from(row.slope_p90_permille), 1_000)
                .expect("valid slope ratio"),
            class: row.class,
            source: row.source,
        }
    }

    /// Convert a [`crate::coverage::Adjacency`] row to a typed `LandbaseRow::Adjacency` (`m`,
    /// scale 3) with optional lowest-terms `Ratio` bearing (`bearing_ddeg / 3600`).
    pub fn from_adjacency(row: &crate::coverage::Adjacency) -> Self {
        Self::Adjacency {
            a: row.a.clone(),
            b: row.b.clone(),
            shared_edge: ExactQty::new(i128::from(row.shared_edge_mm), 3, UNIT_METRE),
            corner_contact: row.corner_contact,
            gap: ExactQty::new(i128::from(row.gap_mm), 3, UNIT_METRE),
            bearing: row.bearing_ddeg.map(|d| {
                fforest_core::units::Ratio::new(i64::from(d), 3_600).expect("valid bearing ratio")
            }),
        }
    }

    /// Convert an [`crate::coverage::OpeningRecord`] to `LandbaseRow::Opening` (omitting
    /// `FootprintRef` so no bare `area_slack_cm2` enters the envelope; `B3D-WP-04-97`).
    pub fn from_opening(row: &crate::coverage::OpeningRecord) -> Self {
        Self::Opening {
            unit: row.unit.clone(),
            kind: row.kind.clone(),
            opened_at: row.opened_at.clone(),
            evidence: row.evidence,
        }
    }

    /// Canonical encode-only §10.6 P-8 JSON value (`ClaimCard` exposes no public decoder).
    pub fn to_p8_value(&self) -> Value {
        match self {
            Self::Area { area_gis } => {
                let ag_val = match area_gis {
                    fforest_core::units::Known::Is(card) => canonical::variant(
                        "Is",
                        canonical::decode(&card.p8_bytes()).expect("ClaimCard P-8 is valid"),
                    ),
                    fforest_core::units::Known::Unknown(why) => {
                        canonical::variant("Unknown", why.to_value())
                    }
                };
                obj([("area_gis", ag_val), ("kind", Value::str("Area"))])
            }
            Self::Coverage { unit, cell, area } => obj([
                ("area", area.to_value()),
                ("cell", cell.to_value()),
                ("kind", Value::str("Coverage")),
                ("unit", unit.to_value()),
            ]),
            Self::Terrain {
                unit,
                slope_p50,
                slope_p90,
                class,
                source,
            } => obj([
                ("class", terrain_class_value(*class)),
                ("kind", Value::str("Terrain")),
                ("slope_p50", slope_p50.to_value()),
                ("slope_p90", slope_p90.to_value()),
                ("source", terrain_source_value(*source)),
                ("unit", unit.to_value()),
            ]),
            Self::Adjacency {
                a,
                b,
                shared_edge,
                corner_contact,
                gap,
                bearing,
            } => obj([
                ("a", a.to_value()),
                ("b", b.to_value()),
                ("bearing", bearing.to_value()),
                ("corner_contact", Value::Bool(*corner_contact)),
                ("gap", gap.to_value()),
                ("kind", Value::str("Adjacency")),
                ("shared_edge", shared_edge.to_value()),
            ]),
            Self::Opening {
                unit,
                kind,
                opened_at,
                evidence,
            } => obj([
                ("evidence", evidence.to_value()),
                ("kind", Value::str("Opening")),
                ("opened_at", opened_at.to_value()),
                ("opening_kind", kind.to_value()),
                ("unit", unit.to_value()),
            ]),
            Self::Route(rr) => obj([
                ("kind", Value::str("Route")),
                ("route", route_read_value(rr)),
            ]),
        }
    }

    /// Encode this row to canonical P-8 JSON bytes.
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::encode(&self.to_p8_value()).expect("LandbaseRow P-8 encodes cleanly")
    }
}

impl LandbaseSummary {
    /// Canonical encode-only §10.6 P-8 JSON value (`INV-ENV-2`, `B3D-WP-04-16`, `-91`).
    pub fn to_p8_value(&self) -> Value {
        let vintages = Value::Array(
            self.vintages
                .iter()
                .map(|(src, v)| Value::Array(vec![src.to_value(), v.to_value()]))
                .collect(),
        );
        let rows = Value::Array(self.rows.iter().map(LandbaseRow::to_p8_value).collect());
        obj([
            ("evidence_class", self.evidence_class.to_value()),
            ("landbase_id", self.landbase_id.to_value()),
            ("producer", self.producer.to_value()),
            ("rows", rows),
            ("superseded_by", self.superseded_by.to_value()),
            ("supersedes", self.supersedes.to_value()),
            ("unknown", self.unknown.to_value()),
            ("vintages", vintages),
        ])
    }

    /// Encode this summary to canonical P-8 JSON bytes.
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::encode(&self.to_p8_value()).expect("LandbaseSummary P-8 encodes cleanly")
    }
}

mod codec;
mod loader;

pub(crate) use codec::{ref130_encoding, ref130_trailer, ref134, sanitize_token};
pub(crate) use loader::unit_ref_label;

pub use codec::{
    AreaRow, CertificateRow, Direction, FMT_LB1_AOA_DOMAIN, FMT_LB1_FOOTPRINT_ATOMS_DOMAIN,
    FMT_LB1_FOOTPRINT_FACES_DOMAIN, FMT_LB1_MAGIC, FMT_LB1_ROOT_DOMAIN, FMT_LB1_TRANSFORM_DOMAIN,
    FMT_LB1_VERSION, FaceOrderKey, FootprintRow, Formation, FuelConnectivity, Knownness,
    LandbaseArtifact, RouteProvenanceRow, Sealed, StageReceipt, StreamCrossing, TABLE_KEYS, Tables,
    TileAtomGroup, TileSumRow, TransformReceipt, TransformStep, UnitFormation, UnitShape,
    aoa_for_landbase, canonical_face_order, compute_table_digests, decode, encode,
    encode_structural, footprint_atoms_digest, footprint_faces_digest, root, root_from_digests,
    try_root,
};
pub use loader::{Landbase, MVC0_OPENINGS_KNOWN_FROM_US, UnknownTally, load};
