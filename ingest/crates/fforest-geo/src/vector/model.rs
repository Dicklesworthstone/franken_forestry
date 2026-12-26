//! Exact planar feature model and quantized integer-mm rings (`BD-135`, §13.4).
//!
//! Coordinates are `f64` pairs in the source CRS with axis order as stored (`x = easting/longitude`,
//! `y = northing/latitude`). No projection or auto-repair happens here.

/// Closed planar ring (`first == last`, as read). Consecutive duplicates are tolerated on read and
/// validation without being silently removed (`B3D-WP-04-66`).
#[derive(Clone, Debug, PartialEq)]
pub struct Ring(pub Vec<[f64; 2]>);

/// Planar polygon with one exterior shell ring and zero or more interior hole rings.
#[derive(Clone, Debug, PartialEq)]
pub struct Polygon {
    pub exterior: Ring,
    pub holes: Vec<Ring>,
}

/// 2D OGC Simple Features planar geometry model (`BD-135` Scope §2).
#[derive(Clone, Debug, PartialEq)]
pub enum Geometry {
    Point([f64; 2]),
    MultiPoint(Vec<[f64; 2]>),
    LineString(Vec<[f64; 2]>),
    MultiLineString(Vec<Vec<[f64; 2]>>),
    Polygon(Polygon),
    MultiPolygon(Vec<Polygon>),
    Empty,
}

/// Attribute value carried by a [`Feature`].
/// `Decimal` preserves DBF numeric text verbatim without float rounding (`BD-135` Scope §2, §4).
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Decimal(String),
    Integer(i64),
    Real(f64),
    Bool(Option<bool>),
    Date(String),
    Null,
}

/// One planar vector feature with feature id, geometry, and ordered attribute rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Feature {
    pub fid: u64,
    pub geometry: Geometry,
    pub attrs: Vec<(String, Value)>,
}

/// Source-side CRS evidence read verbatim from the container (never guessed; `B3D-WP-04-63`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CrsEvidence {
    Prj(String),
    GpkgSrs {
        srs_id: i32,
        organization: String,
        organization_coordsys_id: i32,
        definition: String,
    },
    None,
}

/// Parsed vector layer with CRS evidence and exact dropped-record / dropped-ordinate counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub features: Vec<Feature>,
    pub crs: CrsEvidence,
    pub dropped_deleted: u64,
    pub dropped_zm_ordinates: u64,
}

/// Read options matching `FMT-LBSRC-1` `[[source]] drop_zm` (default `false`; `B3D-WP-04-67`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadOptions {
    pub drop_zm: bool,
}

/// Closed ring quantized to integer millimetres (`|coord| < 2^62`; `BD-135` Scope §10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingMm(pub Vec<[i64; 2]>);

/// Quantized integer-millimetre polygon validated before stage-5 overlay (`B3D-WP-04-66`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolygonMm {
    pub exterior: RingMm,
    pub holes: Vec<RingMm>,
}

/// Quantized integer-millimetre geometry validated by [`super::validate_quantized`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeometryMm {
    Point([i64; 2]),
    MultiPoint(Vec<[i64; 2]>),
    LineString(Vec<[i64; 2]>),
    MultiLineString(Vec<Vec<[i64; 2]>>),
    Polygon(PolygonMm),
    MultiPolygon(Vec<PolygonMm>),
    Empty,
}

/// Source/feature locator passed to [`super::validate`] and [`super::validate_quantized`] so
/// `FFOREST-REF-131` names source, feature, part/ring, edge indices, and stage with zero
/// coordinates (`B3D-WP-04-66`, `BD-135` Scope §11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureRef {
    pub source_id: String,
    pub fid: u64,
    /// Pipeline stage (`3` for source-coordinate validation, `5` for quantized pre-overlay check).
    pub stage: u8,
    /// True for polygon layers where `Empty` or null geometries refuse `131`.
    pub polygon_layer: bool,
}

impl FeatureRef {
    pub fn stage3(source_id: impl Into<String>, fid: u64, polygon_layer: bool) -> Self {
        Self {
            source_id: source_id.into(),
            fid,
            stage: 3,
            polygon_layer,
        }
    }

    pub fn stage5_quantized(source_id: impl Into<String>, fid: u64, polygon_layer: bool) -> Self {
        Self {
            source_id: source_id.into(),
            fid,
            stage: 5,
            polygon_layer,
        }
    }
}
