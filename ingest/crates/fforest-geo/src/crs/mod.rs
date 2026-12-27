//! Sealed CRS registry (`FMT-CRS-1`), registered coordinate operations, horizontal/vertical
//! admission (`FFOREST-REF-132`/`157`), deterministic L-02 transcendentals, vertex-only
//! projection + half-to-even mm quantization, and `FMT-LB-1` `transforms` / stage-4 receipts
//! (`BD-136`, §13.4, ADR-LB-02, FS-03, OPEN-LB-1).
//!
//! Neutral types only: zero dependency on `fforest-landbase`.

pub mod det_math;
pub mod methods;
pub mod registry;

#[cfg(test)]
mod tests;

use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value as CValue, obj, require_fields};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_132, REF_157, Refusal};

use crate::raster::{GeoKeys, LevelInfo, ToSourcePixel};
use crate::vector::{
    self, CrsEvidence, Geometry, GeometryMm, Layer, Polygon, PolygonMm, Ring, RingMm,
    StageReceiptRow,
};

use methods::{
    Albers9822, AlbersParams, Ellipsoid, Lcc2Sp9802, Lcc2SpParams, TmParams,
    TransverseMercator9807, geocentric_translate,
};
pub use registry::{
    AxisOrder, CrsKind, CrsRow, INITIAL_CRS_TOML, OperationRow, ParamRow, Registry,
    is_valid_epsg_string, parse_decimal_ratio, parse_dms_exact_ratio, parse_param_ratio,
};

const FMT_TRANSFORM_DOMAIN: &str = "FMT-LB-1/transform";
const MAX_QUANTIZED_COORD_MM: f64 = (1_i64 << 61) as f64;

fn ref_132(locator: &str) -> Refusal {
    Refusal::at(REF_132, locator).expect("registered REF_132")
}

fn ref_157(locator: &str) -> Refusal {
    Refusal::at(REF_157, locator).expect("registered REF_157")
}

/// Neutral CRS code wrapper (`"EPSG:<n>"`, `OPEN-LB-1`, `B3D-WP-04-98`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EpsgCode(pub String);

impl EpsgCode {
    pub fn new(code: impl Into<String>) -> Self {
        Self(code.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Numeric EPSG identifier when `self.0` obeys strict `"EPSG:<n>"` syntax.
    pub fn epsg_number(&self) -> Option<u32> {
        if !is_valid_epsg_string(&self.0) {
            return None;
        }
        self.0.strip_prefix("EPSG:")?.parse().ok()
    }
}

/// Neutral vertical reference specification (`OPEN-LB-1`, `B3D-WP-04-65`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerticalSpec {
    pub datum: String,
    pub units: String,
    pub epoch: Option<String>,
}

/// Direction of a conversion or datum operation step in a [`TransformReceipt`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Inverse,
}

impl Direction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Forward => "forward",
            Self::Inverse => "inverse",
        }
    }

    fn from_str_exact(s: &str) -> Option<Self> {
        match s {
            "forward" => Some(Self::Forward),
            "inverse" => Some(Self::Inverse),
            _ => None,
        }
    }
}

/// One row of the `FMT-LB-1` `transforms` table (`BD-136` Scope §10, `B3D-WP-04-64`).
///
/// Sealed in manifest `inputs` order; its digest [`TransformReceipt::digest`] (`FMT-LB-1/transform`)
/// becomes `LandbaseManifest.transforms[i]` and `TransformCap.transform` at read time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformReceipt {
    pub source: String,
    pub from: EpsgCode,
    pub to: EpsgCode,
    pub from_def: Digest32,
    pub to_def: Digest32,
    pub axis_swap: bool,
    /// `(operation_name, direction, accuracy_mm_metadata_only)`.
    pub steps: Vec<(String, Direction, Option<u64>)>,
    pub registry: Digest32,
}

impl TransformReceipt {
    /// Content digest `derive_key("FMT-LB-1/transform")` over this receipt's P-8 canonical JSON.
    pub fn digest(&self) -> Digest32 {
        let bytes = canonical::to_bytes(self).expect("TransformReceipt canonical P-8 JSON");
        Digest32::derive(FMT_TRANSFORM_DOMAIN, &bytes)
    }
}

impl Canonical for TransformReceipt {
    fn to_value(&self) -> CValue {
        let steps = CValue::Array(
            self.steps
                .iter()
                .map(|(op, dir, acc)| {
                    CValue::Array(vec![
                        CValue::str(op.as_str()),
                        CValue::str(dir.as_str()),
                        acc.to_value(),
                    ])
                })
                .collect(),
        );
        obj([
            ("axis_swap", self.axis_swap.to_value()),
            ("from", self.from.0.to_value()),
            ("from_def", self.from_def.to_value()),
            ("registry", self.registry.to_value()),
            ("source", self.source.to_value()),
            ("steps", steps),
            ("to", self.to.0.to_value()),
            ("to_def", self.to_def.to_value()),
        ])
    }

    fn from_value(value: &CValue) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "axis_swap",
                "from",
                "from_def",
                "registry",
                "source",
                "steps",
                "to",
                "to_def",
            ],
        )?;
        let source = String::from_value(
            value
                .get("source")
                .ok_or_else(|| CanonicalError::new(0, "missing source"))?,
        )?;
        let from = EpsgCode(String::from_value(
            value
                .get("from")
                .ok_or_else(|| CanonicalError::new(0, "missing from"))?,
        )?);
        let to = EpsgCode(String::from_value(
            value
                .get("to")
                .ok_or_else(|| CanonicalError::new(0, "missing to"))?,
        )?);
        let from_def = Digest32::from_value(
            value
                .get("from_def")
                .ok_or_else(|| CanonicalError::new(0, "missing from_def"))?,
        )?;
        let to_def = Digest32::from_value(
            value
                .get("to_def")
                .ok_or_else(|| CanonicalError::new(0, "missing to_def"))?,
        )?;
        let axis_swap = bool::from_value(
            value
                .get("axis_swap")
                .ok_or_else(|| CanonicalError::new(0, "missing axis_swap"))?,
        )?;
        let registry = Digest32::from_value(
            value
                .get("registry")
                .ok_or_else(|| CanonicalError::new(0, "missing registry"))?,
        )?;
        let steps_arr = value
            .get("steps")
            .and_then(CValue::as_array)
            .ok_or_else(|| CanonicalError::new(0, "steps array"))?;
        let mut steps = Vec::with_capacity(steps_arr.len());
        for item in steps_arr {
            let triple = item
                .as_array()
                .filter(|t| t.len() == 3)
                .ok_or_else(|| CanonicalError::new(0, "step triple"))?;
            let op = String::from_value(&triple[0])?;
            let dir_s = String::from_value(&triple[1])?;
            let dir = Direction::from_str_exact(&dir_s)
                .ok_or_else(|| CanonicalError::new(0, "invalid step direction"))?;
            let acc = Option::<u64>::from_value(&triple[2])?;
            steps.push((op, dir, acc));
        }
        Ok(Self {
            source,
            from,
            to,
            from_def,
            to_def,
            axis_swap,
            steps,
            registry,
        })
    }
}

/// Canonical count names for compile stage 4 (`project`, `B3D-WP-04-61`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stage4Counts {
    pub axis_swaps: u64,
    pub sources_projected: u64,
    pub vertices_projected: u64,
}

impl Stage4Counts {
    pub fn sorted_pairs(&self) -> Vec<(String, u64)> {
        vec![
            ("axis_swaps".to_owned(), self.axis_swaps),
            ("sources_projected".to_owned(), self.sources_projected),
            ("vertices_projected".to_owned(), self.vertices_projected),
        ]
    }
}

/// Build the canonical stage-4 (`project`) receipt row (`BD-136` Scope §13, `B3D-WP-04-61`).
/// Contains sorted `inputs`, `[("transforms", transforms_digest)]`, sorted `counts`, and
/// `tolerances`; zero wall-clock, host, path, or tool-version fields.
pub fn stage4_receipt_row(
    mut inputs: Vec<Digest32>,
    transforms_digest: Digest32,
    counts: Stage4Counts,
    tolerances: [u32; 3],
) -> StageReceiptRow {
    inputs.sort();
    inputs.dedup();
    StageReceiptRow {
        stage: 4,
        name: "project".to_owned(),
        inputs,
        outputs: vec![("transforms".to_owned(), transforms_digest)],
        counts: counts.sorted_pairs(),
        tolerances,
    }
}

/// One projected vector feature quantized to integer millimetres in the manifest CRS.
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureMm {
    pub fid: u64,
    pub geometry: GeometryMm,
    pub attrs: Vec<(String, vector::Value)>,
}

/// Projected vector layer quantized to integer millimetres (`BD-136` Scope §9).
#[derive(Clone, Debug, PartialEq)]
pub struct LayerMm {
    pub features: Vec<FeatureMm>,
    pub vertices_projected: u64,
}

// ----------------------------------------------------------------------------- Horizontal & vertical admission (132 / 157)

/// Admit a declared horizontal CRS code against `registry` (`BD-136` Scope §6, `FFOREST-REF-132`).
///
/// Refuses `FFOREST-REF-132` (exit 3) on PROJ strings (`+proj=`), NAD27 (`EPSG:4267`), NADCON,
/// malformed or unknown codes, or vertical CRS codes supplied where a horizontal CRS is required.
pub fn admit_horizontal<'a>(
    declared: &EpsgCode,
    registry: &'a Registry,
) -> Result<&'a CrsRow, Refusal> {
    let raw = declared.0.trim();
    if raw.is_empty() {
        return Err(ref_132("geo.crs.horizontal.empty"));
    }
    if raw.contains("+proj=") || raw.contains("nadgrids") || raw.to_ascii_lowercase().contains("nadcon")
    {
        return Err(ref_132("geo.crs.horizontal.proj_or_nadcon"));
    }
    if !is_valid_epsg_string(raw) {
        return Err(ref_132("geo.crs.horizontal.invalid_code"));
    }
    let row = registry.get_crs(raw)?;
    if row.kind == CrsKind::Vertical {
        return Err(ref_132("geo.crs.horizontal.vertical_code_not_horizontal"));
    }
    Ok(row)
}

/// Admit a declared horizontal CRS AND cross-check vector file CRS evidence (`.prj` / GPKG SRS)
/// against `registry` (`B3D-WP-04-63`).
pub fn admit_horizontal_vector<'a>(
    declared: &EpsgCode,
    evidence: &CrsEvidence,
    registry: &'a Registry,
) -> Result<&'a CrsRow, Refusal> {
    let row = admit_horizontal(declared, registry)?;
    vector::check_declared_crs(evidence, declared.as_str(), registry)?;
    Ok(row)
}

/// Admit a declared horizontal CRS AND cross-check GeoTIFF `GeoKeys` against `registry`
/// (`B3D-WP-04-63`).
pub fn admit_horizontal_raster<'a>(
    declared: &EpsgCode,
    keys: &GeoKeys,
    registry: &'a Registry,
) -> Result<&'a CrsRow, Refusal> {
    let row = admit_horizontal(declared, registry)?;
    let num = declared
        .epsg_number()
        .ok_or_else(|| ref_132("geo.crs.horizontal.epsg_number"))?;
    crate::raster::check_declared_crs(keys, num)?;
    Ok(row)
}

fn validate_one_vertical<'a>(
    spec: &VerticalSpec,
    registry: &'a Registry,
    role: &str,
) -> Result<&'a CrsRow, Refusal> {
    if spec.datum != "NAVD88" && spec.datum != "CGVD2013" {
        return Err(ref_157(&format!("geo.crs.vertical.{role}_unregistered_datum")));
    }
    let Some(row) = registry.vertical_by_datum_name(&spec.datum) else {
        return Err(ref_157(&format!("geo.crs.vertical.{role}_missing_row")));
    };
    if spec.units.trim().is_empty() {
        return Err(ref_157(&format!("geo.crs.vertical.{role}_missing_units")));
    }
    if spec.units != row.units {
        return Err(ref_157(&format!("geo.crs.vertical.{role}_units_mismatch")));
    }
    match (&row.epoch, &spec.epoch) {
        (None, None) => {}
        (None, Some(_)) => {
            return Err(ref_157(&format!("geo.crs.vertical.{role}_unexpected_epoch")));
        }
        (Some(_), None) => {
            return Err(ref_157(&format!("geo.crs.vertical.{role}_missing_epoch")));
        }
        (Some(req), Some(got)) if req == got => {}
        (Some(_), Some(_)) => {
            return Err(ref_157(&format!("geo.crs.vertical.{role}_wrong_epoch")));
        }
    }
    Ok(row)
}

/// Admit a source's declared [`VerticalSpec`] against the manifest's [`VerticalSpec`] and
/// `registry` (`BD-136` Scope §8, `B3D-WP-04-65`, FS-03).
///
/// Strictly independent of horizontal CRS admission (`157` never turns into `132` and vice versa).
/// No vertical operation is registered at M1, so any source/manifest vertical mismatch refuses
/// `FFOREST-REF-157` (exit 3).
pub fn admit_vertical<'a>(
    declared: &VerticalSpec,
    manifest: &VerticalSpec,
    registry: &'a Registry,
) -> Result<&'a CrsRow, Refusal> {
    let src_row = validate_one_vertical(declared, registry, "source")?;
    let man_row = validate_one_vertical(manifest, registry, "manifest")?;
    if src_row.code != man_row.code || declared != manifest {
        return Err(ref_157("geo.crs.vertical.unregistered_transform"));
    }
    Ok(src_row)
}

// ----------------------------------------------------------------------------- Compiled transform chain

#[derive(Clone, Copy, Debug)]
enum ProjectionImpl {
    Albers(Albers9822),
    Lcc2Sp(Lcc2Sp9802),
    Tm(TransverseMercator9807),
}

impl ProjectionImpl {
    fn from_row(row: &CrsRow) -> Result<Self, Refusal> {
        let (a, inv_f) = row.ellipsoid_f64()?;
        let ell = Ellipsoid::from_a_inv_f(a, inv_f)?;
        match row.method.as_deref() {
            Some("EPSG:9822") => {
                let lat0_deg = require_param_f64(row, "EPSG:8821")?;
                let lon0_deg = require_param_f64(row, "EPSG:8822")?;
                let lat1_deg = require_param_f64(row, "EPSG:8823")?;
                let lat2_deg = require_param_f64(row, "EPSG:8824")?;
                let false_easting = require_param_f64(row, "EPSG:8826")?;
                let false_northing = require_param_f64(row, "EPSG:8827")?;
                Ok(Self::Albers(Albers9822::new(AlbersParams {
                    ell,
                    lat0_deg,
                    lon0_deg,
                    lat1_deg,
                    lat2_deg,
                    false_easting,
                    false_northing,
                })?))
            }
            Some("EPSG:9802") => {
                let lat0_deg = require_param_f64(row, "EPSG:8821")?;
                let lon0_deg = require_param_f64(row, "EPSG:8822")?;
                let lat1_deg = require_param_f64(row, "EPSG:8823")?;
                let lat2_deg = require_param_f64(row, "EPSG:8824")?;
                let false_easting = require_param_f64(row, "EPSG:8826")?;
                let false_northing = require_param_f64(row, "EPSG:8827")?;
                Ok(Self::Lcc2Sp(Lcc2Sp9802::new(Lcc2SpParams {
                    ell,
                    lat0_deg,
                    lon0_deg,
                    lat1_deg,
                    lat2_deg,
                    false_easting,
                    false_northing,
                })?))
            }
            Some("EPSG:9807") => {
                let lat0_deg = require_param_f64(row, "EPSG:8801")?;
                let lon0_deg = require_param_f64(row, "EPSG:8802")?;
                let k0 = require_param_f64(row, "EPSG:8805")?;
                let false_easting = require_param_f64(row, "EPSG:8806")?;
                let false_northing = require_param_f64(row, "EPSG:8807")?;
                Ok(Self::Tm(TransverseMercator9807::new(TmParams {
                    ell,
                    lat0_deg,
                    lon0_deg,
                    k0,
                    false_easting,
                    false_northing,
                })?))
            }
            _ => Err(ref_132("geo.crs.method.unsupported")),
        }
    }

    fn forward(&self, lon_deg: f64, lat_deg: f64) -> Result<[f64; 2], Refusal> {
        match self {
            Self::Albers(p) => p.forward(lon_deg, lat_deg),
            Self::Lcc2Sp(p) => p.forward(lon_deg, lat_deg),
            Self::Tm(p) => p.forward(lon_deg, lat_deg),
        }
    }

    fn inverse(&self, easting: f64, northing: f64) -> Result<[f64; 2], Refusal> {
        match self {
            Self::Albers(p) => p.inverse(easting, northing),
            Self::Lcc2Sp(p) => p.inverse(easting, northing),
            Self::Tm(p) => p.inverse(easting, northing),
        }
    }

    fn convergence_deg(&self, lon_deg: f64, lat_deg: f64) -> f64 {
        match self {
            Self::Albers(p) => p.convergence_deg(lon_deg, lat_deg),
            Self::Lcc2Sp(p) => p.convergence_deg(lon_deg, lat_deg),
            Self::Tm(p) => p.convergence_deg(lon_deg, lat_deg),
        }
    }
}

fn require_param_f64(row: &CrsRow, code: &str) -> Result<f64, Refusal> {
    row.param(code)
        .map(ParamRow::as_f64)
        .ok_or_else(|| ref_132("geo.crs.method.missing_param"))
}

#[derive(Clone, Copy, Debug)]
enum ExecStep {
    ProjectForward(ProjectionImpl),
    ProjectInverse(ProjectionImpl),
    Geocentric {
        src: Ellipsoid,
        dst: Ellipsoid,
        dx: f64,
        dy: f64,
        dz: f64,
    },
}

impl ExecStep {
    fn apply_forward(&self, pt: [f64; 2]) -> Result<[f64; 2], Refusal> {
        match self {
            Self::ProjectForward(p) => p.forward(pt[0], pt[1]),
            Self::ProjectInverse(p) => p.inverse(pt[0], pt[1]),
            Self::Geocentric {
                src,
                dst,
                dx,
                dy,
                dz,
            } => Ok(geocentric_translate(pt[0], pt[1], src, dst, *dx, *dy, *dz)),
        }
    }

    fn apply_inverse(&self, pt: [f64; 2]) -> Result<[f64; 2], Refusal> {
        match self {
            Self::ProjectForward(p) => p.inverse(pt[0], pt[1]),
            Self::ProjectInverse(p) => p.forward(pt[0], pt[1]),
            Self::Geocentric {
                src,
                dst,
                dx,
                dy,
                dz,
            } => Ok(geocentric_translate(
                pt[0], pt[1], dst, src, -*dx, -*dy, -*dz,
            )),
        }
    }
}

/// Planned, sealed horizontal coordinate transform between two admitted CRSs.
#[derive(Clone, Debug)]
pub struct CompiledTransform {
    receipt: TransformReceipt,
    to_kind: CrsKind,
    exec_steps: Vec<ExecStep>,
}

impl CompiledTransform {
    /// Plan a registered horizontal coordinate transform `from -> to` using `registry`
    /// (`BD-136` Scope §§5, 7, 10).
    ///
    /// Admits only:
    /// (a) identity (`from == to`, empty steps),
    /// (b) conversion(s) within one datum,
    /// (c) cross-datum chain through a registered operation row (e.g. `EPSG:1188` or its inverse).
    /// Anything else refuses `FFOREST-REF-132` (exit 3).
    pub fn plan(
        source: impl Into<String>,
        from: &EpsgCode,
        to: &EpsgCode,
        registry: &Registry,
    ) -> Result<Self, Refusal> {
        let from_row = admit_horizontal(from, registry)?;
        let to_row = admit_horizontal(to, registry)?;
        let axis_swap =
            from_row.axis_order == AxisOrder::LatLon || to_row.axis_order == AxisOrder::LatLon;

        let mut receipt_steps: Vec<(String, Direction, Option<u64>)> = Vec::new();
        let mut exec_steps: Vec<ExecStep> = Vec::new();

        if from_row.code != to_row.code {
            // 1. Inverse projection if source is projected.
            if from_row.kind == CrsKind::Projected {
                let method_code = from_row
                    .method
                    .as_deref()
                    .ok_or_else(|| ref_132("geo.crs.plan.missing_src_method"))?;
                let proj = ProjectionImpl::from_row(from_row)?;
                receipt_steps.push((format!("conversion:{method_code}"), Direction::Inverse, None));
                exec_steps.push(ExecStep::ProjectInverse(proj));
            }

            // 2. Cross-datum registered operation if datums differ.
            if from_row.datum != to_row.datum {
                let from_geog = registry
                    .geographic_for_datum(&from_row.datum)
                    .ok_or_else(|| ref_132("geo.crs.plan.missing_src_geog"))?;
                let to_geog = registry
                    .geographic_for_datum(&to_row.datum)
                    .ok_or_else(|| ref_132("geo.crs.plan.missing_dst_geog"))?;
                let Some((op_row, dir)) =
                    registry.find_operation(&from_geog.code, &to_geog.code)
                else {
                    return Err(ref_132("geo.crs.plan.unregistered_datum_operation"));
                };
                if op_row.method != "EPSG:9603" {
                    return Err(ref_132("geo.crs.plan.unsupported_operation_method"));
                }
                let (sa, sinvf) = from_geog.ellipsoid_f64()?;
                let (da, dinvf) = to_geog.ellipsoid_f64()?;
                let src_ell = Ellipsoid::from_a_inv_f(sa, sinvf)?;
                let dst_ell = Ellipsoid::from_a_inv_f(da, dinvf)?;
                let sign = match dir {
                    Direction::Forward => 1.0,
                    Direction::Inverse => -1.0,
                };
                let dx = sign * op_row.param("EPSG:8605").map_or(0.0, ParamRow::as_f64);
                let dy = sign * op_row.param("EPSG:8606").map_or(0.0, ParamRow::as_f64);
                let dz = sign * op_row.param("EPSG:8607").map_or(0.0, ParamRow::as_f64);

                receipt_steps.push((op_row.code.clone(), dir, Some(op_row.accuracy_mm)));
                exec_steps.push(ExecStep::Geocentric {
                    src: src_ell,
                    dst: dst_ell,
                    dx,
                    dy,
                    dz,
                });
            }

            // 3. Forward projection if target is projected.
            if to_row.kind == CrsKind::Projected {
                let method_code = to_row
                    .method
                    .as_deref()
                    .ok_or_else(|| ref_132("geo.crs.plan.missing_dst_method"))?;
                let proj = ProjectionImpl::from_row(to_row)?;
                receipt_steps.push((format!("conversion:{method_code}"), Direction::Forward, None));
                exec_steps.push(ExecStep::ProjectForward(proj));
            }
        }

        let receipt = TransformReceipt {
            source: source.into(),
            from: from.clone(),
            to: to.clone(),
            from_def: from_row.def_digest(),
            to_def: to_row.def_digest(),
            axis_swap,
            steps: receipt_steps,
            registry: registry.digest(),
        };

        Ok(Self {
            receipt,
            to_kind: to_row.kind,
            exec_steps,
        })
    }

    /// Sealed [`TransformReceipt`] for this planned transform.
    pub fn receipt(&self) -> &TransformReceipt {
        &self.receipt
    }

    /// Transform one coordinate pair `from -> to` in internal `(lon, lat)` / `(E, N)` axis order.
    pub fn transform_point(&self, mut pt: [f64; 2]) -> Result<[f64; 2], Refusal> {
        if !pt[0].is_finite() || !pt[1].is_finite() {
            return Err(ref_132("geo.crs.transform.nonfinite_input"));
        }
        for step in &self.exec_steps {
            pt = step.apply_forward(pt)?;
            if !pt[0].is_finite() || !pt[1].is_finite() {
                return Err(ref_132("geo.crs.transform.nonfinite_output"));
            }
        }
        Ok(pt)
    }

    /// Apply the exact inverse transform `to -> from` in internal `(lon, lat)` / `(E, N)` order.
    pub fn inverse_point(&self, mut pt: [f64; 2]) -> Result<[f64; 2], Refusal> {
        if !pt[0].is_finite() || !pt[1].is_finite() {
            return Err(ref_132("geo.crs.inverse.nonfinite_input"));
        }
        for step in self.exec_steps.iter().rev() {
            pt = step.apply_inverse(pt)?;
            if !pt[0].is_finite() || !pt[1].is_finite() {
                return Err(ref_132("geo.crs.inverse.nonfinite_output"));
            }
        }
        Ok(pt)
    }
}

// ----------------------------------------------------------------------------- Quantization & vertex-only projection

/// Quantize a value already expressed in millimetres to integer mm using IEEE-754 half-to-even
/// rounding (`B3D-WP-04-75`).
pub fn quantize_mm_direct(mm: f64) -> Result<i64, Refusal> {
    if !mm.is_finite() || mm.abs() >= MAX_QUANTIZED_COORD_MM {
        return Err(ref_132("geo.crs.quantize.out_of_range"));
    }
    Ok(mm.round_ties_even() as i64)
}

/// Convert metres in the manifest projected CRS to integer millimetres using half-to-even
/// rounding (`BD-136` Scope §9, `B3D-WP-04-75`).
pub fn quantize_mm(meters: f64) -> Result<i64, Refusal> {
    quantize_mm_direct(meters * 1000.0)
}

fn project_pt_mm(
    xform: &CompiledTransform,
    pt: [f64; 2],
    count: &mut u64,
) -> Result<[i64; 2], Refusal> {
    let out = xform.transform_point(pt)?;
    *count += 1;
    Ok([quantize_mm(out[0])?, quantize_mm(out[1])?])
}

fn project_ring_mm(
    xform: &CompiledTransform,
    ring: &Ring,
    count: &mut u64,
) -> Result<RingMm, Refusal> {
    let mut pts = Vec::with_capacity(ring.0.len());
    for &p in &ring.0 {
        pts.push(project_pt_mm(xform, p, count)?);
    }
    Ok(RingMm(pts))
}

fn project_polygon_mm(
    xform: &CompiledTransform,
    poly: &Polygon,
    count: &mut u64,
) -> Result<PolygonMm, Refusal> {
    let exterior = project_ring_mm(xform, &poly.exterior, count)?;
    let mut holes = Vec::with_capacity(poly.holes.len());
    for h in &poly.holes {
        holes.push(project_ring_mm(xform, h, count)?);
    }
    Ok(PolygonMm { exterior, holes })
}

fn project_geometry_mm(
    xform: &CompiledTransform,
    geom: &Geometry,
    count: &mut u64,
) -> Result<GeometryMm, Refusal> {
    match geom {
        Geometry::Point(p) => Ok(GeometryMm::Point(project_pt_mm(xform, *p, count)?)),
        Geometry::MultiPoint(pts) => {
            let mut out = Vec::with_capacity(pts.len());
            for &p in pts {
                out.push(project_pt_mm(xform, p, count)?);
            }
            Ok(GeometryMm::MultiPoint(out))
        }
        Geometry::LineString(pts) => {
            let mut out = Vec::with_capacity(pts.len());
            for &p in pts {
                out.push(project_pt_mm(xform, p, count)?);
            }
            Ok(GeometryMm::LineString(out))
        }
        Geometry::MultiLineString(lines) => {
            let mut out = Vec::with_capacity(lines.len());
            for line in lines {
                let mut l = Vec::with_capacity(line.len());
                for &p in line {
                    l.push(project_pt_mm(xform, p, count)?);
                }
                out.push(l);
            }
            Ok(GeometryMm::MultiLineString(out))
        }
        Geometry::Polygon(poly) => Ok(GeometryMm::Polygon(project_polygon_mm(xform, poly, count)?)),
        Geometry::MultiPolygon(polys) => {
            let mut out = Vec::with_capacity(polys.len());
            for poly in polys {
                out.push(project_polygon_mm(xform, poly, count)?);
            }
            Ok(GeometryMm::MultiPolygon(out))
        }
        Geometry::Empty => Ok(GeometryMm::Empty),
    }
}

/// Vertex-only projection of `layer` from `from` to projected manifest CRS `to`, quantizing each
/// vertex to integer millimetres with half-to-even rounding (`BD-136` Scope §9, `B3D-WP-04-75`).
///
/// No edge densification is performed. Returns both the quantized [`LayerMm`] and the sealed
/// [`TransformReceipt`].
pub fn project_layer(
    source: impl Into<String>,
    layer: &Layer,
    from: &EpsgCode,
    to: &EpsgCode,
    registry: &Registry,
) -> Result<(LayerMm, TransformReceipt), Refusal> {
    let xform = CompiledTransform::plan(source, from, to, registry)?;
    if xform.to_kind != CrsKind::Projected {
        return Err(ref_132("geo.crs.project.target_must_be_projected"));
    }
    let mut vertices_projected = 0u64;
    let mut features = Vec::with_capacity(layer.features.len());
    for feat in &layer.features {
        let geometry = project_geometry_mm(&xform, &feat.geometry, &mut vertices_projected)?;
        features.push(FeatureMm {
            fid: feat.fid,
            geometry,
            attrs: feat.attrs.clone(),
        });
    }
    Ok((
        LayerMm {
            features,
            vertices_projected,
        },
        xform.receipt,
    ))
}

// ----------------------------------------------------------------------------- Raster ToSourcePixel adapter

/// Adapter mapping manifest-grid integer-millimetre coordinates `(x_mm, y_mm)` into fractional
/// source-raster pixel coordinates `[col, row]` for `BD-134`'s [`crate::raster::resample`]
/// (`BD-136` Scope §9).
#[derive(Clone, Debug)]
pub struct RasterTransformMap {
    xform: CompiledTransform,
    origin: [f64; 2],
    pixel_size: [f64; 2],
}

impl RasterTransformMap {
    /// Construct a [`ToSourcePixel`] mapper from a planned `source_crs -> manifest_crs` transform
    /// and the source raster's [`LevelInfo`] georeferencing.
    pub fn new(xform: CompiledTransform, level: &LevelInfo) -> Result<Self, Refusal> {
        if xform.to_kind != CrsKind::Projected {
            return Err(ref_132("geo.crs.raster_map.target_must_be_projected"));
        }
        if !level.origin[0].is_finite()
            || !level.origin[1].is_finite()
            || !level.pixel_size[0].is_finite()
            || !level.pixel_size[1].is_finite()
            || level.pixel_size[0] == 0.0
            || level.pixel_size[1] == 0.0
        {
            return Err(ref_132("geo.crs.raster_map.invalid_georef"));
        }
        Ok(Self {
            xform,
            origin: level.origin,
            pixel_size: level.pixel_size,
        })
    }

    pub fn receipt(&self) -> &TransformReceipt {
        self.xform.receipt()
    }
}

/// Deterministic grid-north → true-north convergence in `10^-4` degree (`true_bearing = grid - c`,
/// IEEE half-to-even rounding) at `(easting_m, northing_m)` in an admitted CRS (`BD-137` Scope §9).
pub fn convergence_e4_at(
    registry: &Registry,
    crs: &EpsgCode,
    easting_m: f64,
    northing_m: f64,
) -> Result<i32, Refusal> {
    let row = admit_horizontal(crs, registry)?;
    if row.kind != CrsKind::Projected {
        return Ok(0);
    }
    let proj = ProjectionImpl::from_row(row)?;
    let [lon_deg, lat_deg] = proj.inverse(easting_m, northing_m)?;
    let conv_deg = proj.convergence_deg(lon_deg, lat_deg);
    let e4_i64 = quantize_mm_direct(conv_deg * 10_000.0)?;
    i32::try_from(e4_i64).map_err(|_| ref_132("geo.crs.convergence.overflow"))
}

impl ToSourcePixel for RasterTransformMap {
    fn map(&self, x_mm: i64, y_mm: i64) -> Result<[f64; 2], Refusal> {
        let target_m = [(x_mm as f64) / 1000.0, (y_mm as f64) / 1000.0];
        let src = self.xform.inverse_point(target_m)?;
        let col = (src[0] - self.origin[0]) / self.pixel_size[0];
        let row = (src[1] - self.origin[1]) / self.pixel_size[1];
        Ok([col, row])
    }
}
