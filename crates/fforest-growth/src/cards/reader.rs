//! §32.5 `material-tsv-v1` reader and basis mapping (BD-449, BD-460).
//!
//! Pure K0 parser over pre-loaded bytes (`read_pinned`, `parse_pack`). Verifies
//! `FMT-CARDPIN-1` file digests (`derive_key("FMT-CARDPIN-1/file")`) before any
//! parsing runs (`FFOREST-REF-530`, exit 6), parses all 35 species + EMC pinned
//! bundles and downstream twins under the exact §32.5 inline grammar, and maps
//! every property, axis, basis, uncertainty, validity box, `EvidenceClass`, and
//! `DocRef::Stored` provenance to S0 `fforest-core` types.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::assurance::{CardPin, CardPinFile};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::card_conventions::{self, CardConventionRow};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{Digest32, MethodEditionId, Url};
use fforest_core::refusal::{
    REF_218, REF_530, REF_531, REF_538, REF_539, Refusal, RefusalCode,
};
use fforest_core::snapshot::DocRef;
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, EvidenceClass, ExactQty, MeasUnit, MeasurandId,
    MoistureBasis, QtySpec, QuantityKind, Ratio, SgBasis, ValidityBox,
};

/// Active FF-SIM-00 pinned commit in `franken-stack.lock` (§30.6).
pub const ACTIVE_FF_SIM_REV: &str = "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87";

/// Stable S0 `registries/units.toml` SI-coherent unit IDs for wood cards (B3D-WP-14-13).
pub const UNIT_DIMENSIONLESS: MeasUnit = MeasUnit(21);
pub const UNIT_STRESS_PA: MeasUnit = MeasUnit(22);
pub const UNIT_DENSITY_KG_M3: MeasUnit = MeasUnit(23);
pub const UNIT_FORCE_N: MeasUnit = MeasUnit(24);
pub const UNIT_ENERGY_DENSITY_J_M3: MeasUnit = MeasUnit(25);
pub const UNIT_SPECIFIC_HEAT_J_KG_K: MeasUnit = MeasUnit(26);
pub const UNIT_THERMAL_COND_W_M_K: MeasUnit = MeasUnit(27);
pub const UNIT_TEMPERATURE_K: MeasUnit = MeasUnit(28);
pub const UNIT_INV_TEMP_K1: MeasUnit = MeasUnit(29);
pub const UNIT_INV_TEMP2_K2: MeasUnit = MeasUnit(30);

/// §32.5 parser safety caps.
pub const MAX_MANIFEST_BYTES: usize = 1024 * 1024;
pub const MAX_LINE_BYTES: usize = 1024 * 1024;
pub const MAX_SOURCE_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_BUNDLE_BYTES: usize = 256 * 1024 * 1024;
pub const MAX_SOURCES: usize = 256;
pub const MAX_ROWS: usize = 200_000;
pub const MAX_KNOTS: usize = 1_000_000;
pub const MAX_ID_BYTES: usize = 128;

/// Exact 22 forbidden spatial keys after B3D-WP-14-18 normalisation (§32.5).
pub const SPATIAL_KEYS: [&str; 22] = [
    "lat",
    "lon",
    "latitude",
    "longitude",
    "easting",
    "northing",
    "x_coord",
    "y_coord",
    "crs",
    "epsg",
    "srid",
    "wkt",
    "geom",
    "geometry",
    "plt_cn",
    "plot_id",
    "map_unit_id",
    "mukey",
    "parcel_id",
    "stand_id",
    "fips",
    "county_fips",
];

/// Species identifier: pack_id verbatim (or twin id for a twin; B3D-WP-14-15).
pub type SpeciesId = String;

/// Structured detail extracted from a card refusal locator (`539` / `538`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardRefusalDetail {
    pub pack: String,
    pub path: String,
    pub line: u32,
    pub field: String,
}

/// Origin context supplied to [`parse_pack`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackSource {
    Upstream {
        rev: String,
        manifest_path: String,
        file_digests: BTreeMap<String, Digest32>,
        symlinks: BTreeSet<String>,
    },
    Downstream {
        twin_id: String,
        manifest_path: String,
        file_digests: BTreeMap<String, Digest32>,
        symlinks: BTreeSet<String>,
    },
}

impl PackSource {
    pub fn upstream(
        rev: impl Into<String>,
        manifest_path: impl Into<String>,
        file_digests: BTreeMap<String, Digest32>,
    ) -> Self {
        Self::Upstream {
            rev: rev.into(),
            manifest_path: manifest_path.into(),
            file_digests,
            symlinks: BTreeSet::new(),
        }
    }

    pub fn downstream(
        twin_id: impl Into<String>,
        manifest_path: impl Into<String>,
        file_digests: BTreeMap<String, Digest32>,
    ) -> Self {
        Self::Downstream {
            twin_id: twin_id.into(),
            manifest_path: manifest_path.into(),
            file_digests,
            symlinks: BTreeSet::new(),
        }
    }

    pub fn with_symlink(mut self, rel_path: impl Into<String>) -> Self {
        match &mut self {
            Self::Upstream { symlinks, .. } | Self::Downstream { symlinks, .. } => {
                symlinks.insert(rel_path.into());
            }
        }
        self
    }

    fn manifest_path(&self) -> &str {
        match self {
            Self::Upstream { manifest_path, .. } | Self::Downstream { manifest_path, .. } => {
                manifest_path
            }
        }
    }

    fn fallback_pack_name(&self) -> String {
        match self {
            Self::Downstream { twin_id, .. } => twin_id.clone(),
            Self::Upstream { manifest_path, .. } => {
                let trimmed = manifest_path
                    .strip_suffix("/manifest.tsv")
                    .unwrap_or(manifest_path);
                trimmed
                    .rsplit('/')
                    .next()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("unknown-pack")
                    .to_owned()
            }
        }
    }

    fn is_downstream(&self) -> bool {
        matches!(self, Self::Downstream { .. })
    }

    fn symlinks(&self) -> &BTreeSet<String> {
        match self {
            Self::Upstream { symlinks, .. } | Self::Downstream { symlinks, .. } => symlinks,
        }
    }

    fn file_digest(&self, repo_path: &str, raw: &[u8]) -> Digest32 {
        let map = match self {
            Self::Upstream { file_digests, .. } | Self::Downstream { file_digests, .. } => {
                file_digests
            }
        };
        map.get(repo_path)
            .copied()
            .unwrap_or_else(|| CardPinFile::file_digest(raw))
    }
}

/// §32.10 provenance source of a [`CardClaim`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardSource {
    Upstream {
        path: String,
        rev: String,
        line: u32,
    },
    Downstream {
        card: String,
        twin_of: Option<String>,
    },
}

/// §32.10 typed basis of a property or validity axis (B3D-WP-00-16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardBasis {
    Dimensional,
    Gravity(SgBasis),
    Moisture(MoistureBasis),
}

/// Card-level colour tag (B3D-WP-14-13 (3): twins keep declared class and take colour Estimated).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardColour {
    Native,
    Estimated,
}

impl CardColour {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Native => "Native",
            Self::Estimated => "Estimated",
        }
    }
}

/// §32.10 SI-converted physical quantity with S0 `MeasUnit` and original source unit token.
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialQty {
    pub si: f64,
    pub unit: MeasUnit,
    pub source_unit: String,
}

/// §32.10 scalar or curve card value.
#[derive(Clone, Debug, PartialEq)]
pub enum CardValue {
    Scalar(MaterialQty),
    Curve {
        axis: String,
        points: Vec<(MaterialQty, MaterialQty)>,
        linear: bool,
    },
}

/// §32.10 symmetric half-width uncertainty matching `fs_matdb`.
#[derive(Clone, Debug, PartialEq)]
pub enum CardUncertainty {
    Unstated,
    Absolute {
        half_width: MaterialQty,
        confidence: f64,
    },
    Relative {
        half_fraction: f64,
        confidence: f64,
    },
}

/// Typed `FMT-CARDCONV-1` convention row (§32.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardConvention {
    pub pack: String,
    pub axis: String,
    pub basis: CardBasis,
    pub citation: String,
}

/// Parsed `observation` row from a `material-tsv-v1` source file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservationRow {
    pub id: String,
    pub specimen: String,
    pub method: String,
    pub caveats: String,
    pub line: u32,
}

/// Typed claim parsed from a `scalar` or `curve` row (§32.10).
#[derive(Clone, Debug, PartialEq)]
pub struct CardClaim {
    pub claim_id: String,
    pub observation_ids: Vec<String>,
    pub property: String,
    pub measurand: MeasurandId,
    pub qty_spec: QtySpec,
    pub value: CardValue,
    pub basis: CardBasis,
    pub validity: ValidityBox,
    /// Named SI bounds per axis `(lo_si, hi_si, unit, source_unit)` for law evaluation and JSON.
    pub validity_ranges: BTreeMap<String, (f64, f64, MeasUnit, String)>,
    pub axis_bases: BTreeMap<String, CardBasis>,
    pub uncertainty: CardUncertainty,
    pub class: EvidenceClass,
    pub colour: CardColour,
    pub doc_ref: DocRef,
    pub source: CardSource,
}

/// One parsed material pack (upstream pinned bundle or downstream twin).
#[derive(Clone, Debug, PartialEq)]
pub struct Pack {
    pub pack_id: String,
    pub manifest_version: u8,
    pub redistribution: String,
    pub citation: String,
    pub license: String,
    pub twin_of: Vec<String>,
    pub axis_kinds: BTreeMap<String, String>,
    pub property_kinds: BTreeMap<String, String>,
    pub observations: BTreeMap<String, ObservationRow>,
    pub claims: Vec<CardClaim>,
    pub is_twin: bool,
}

impl Pack {
    /// Return the first claim matching `property` (exact name).
    pub fn claim_by_property(&self, property: &str) -> Option<&CardClaim> {
        self.claims.iter().find(|c| c.property == property)
    }

    /// Return the claim matching `claim_id`.
    pub fn claim_by_id(&self, claim_id: &str) -> Option<&CardClaim> {
        self.claims.iter().find(|c| c.claim_id == claim_id)
    }
}

/// Complete typed card corpus: verified upstream pin + optional downstream twins + conventions.
#[derive(Clone, Debug, PartialEq)]
pub struct CardCorpus {
    pub pin: CardPin,
    pub packs: BTreeMap<String, Pack>,
    pub twins: BTreeMap<String, Pack>,
    pub conventions: Vec<CardConvention>,
}

impl CardCorpus {
    /// Look up either an upstream pack or a downstream twin by its exact `SpeciesId`.
    pub fn pack_any(&self, species: &str) -> Option<&Pack> {
        self.packs.get(species).or_else(|| self.twins.get(species))
    }

    /// Parse and register a downstream twin pack into `self.twins`.
    pub fn insert_twin(
        &mut self,
        twin_id: &str,
        manifest: &[u8],
        sources: &BTreeMap<String, Vec<u8>>,
        conventions: &[CardConventionRow],
    ) -> Result<&Pack, Refusal> {
        let mut digests = BTreeMap::new();
        let manifest_path = format!("corpus/twins/{twin_id}/manifest.tsv");
        digests.insert(manifest_path.clone(), CardPinFile::file_digest(manifest));
        for (rel, bytes) in sources {
            let repo_path = format!("corpus/twins/{twin_id}/{rel}");
            digests.insert(repo_path, CardPinFile::file_digest(bytes));
        }
        let pack = parse_pack(
            manifest,
            sources,
            PackSource::downstream(twin_id, manifest_path, digests),
            conventions,
        )?;
        if pack.pack_id != twin_id {
            return Err(ref_539(
                twin_id,
                &format!("corpus/twins/{twin_id}/manifest.tsv"),
                2,
                "2:pack_id",
            ));
        }
        let key = pack.pack_id.clone();
        self.twins.insert(key.clone(), pack);
        Ok(self.twins.get(&key).expect("just inserted"))
    }
}

// --------------------------------------------------------------------------- Refusal helpers

fn sanitize_locator_value(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'.' && i + 1 < bytes.len() && bytes[i + 1] == b'.' {
            out.push_str("%2e%2e");
            i += 2;
            continue;
        }
        if b == b'%' {
            out.push_str("%25");
        } else if b == b' ' {
            out.push_str("%20");
        } else if b == b'/' {
            out.push_str("%2f");
        } else if b.is_ascii_control() || b.is_ascii_whitespace() {
            out.push_str(&format!("%{b:02x}"));
        } else {
            out.push(b as char);
        }
        i += 1;
    }
    if out.is_empty() {
        return "_".to_owned();
    }
    if out.starts_with('.') {
        out = format!("%2e{}", &out[1..]);
    }
    if out.ends_with('.') {
        out.pop();
        out.push_str("%2e");
    }
    out
}

fn unescape_locator_value(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub(crate) fn make_refusal(code: RefusalCode, locator: &str) -> Refusal {
    Refusal::at(code, locator).unwrap_or_else(|_| {
        Refusal::at(code, format!("card.ref.{}", code.0)).expect("fallback card refusal")
    })
}

pub(crate) fn ref_530(pin_rev: &str, path: &str, reason: &str) -> Refusal {
    let loc = format!(
        "card/pin={}/path={}/reason={}",
        sanitize_locator_value(pin_rev),
        sanitize_locator_value(path),
        sanitize_locator_value(reason)
    );
    make_refusal(REF_530, &loc)
}

pub(crate) fn ref_531(pack: &str, key: &str) -> Refusal {
    let loc = format!(
        "card/pack={}/key={}",
        sanitize_locator_value(pack),
        sanitize_locator_value(key)
    );
    make_refusal(REF_531, &loc)
}

pub(crate) fn ref_538(pack: &str, path: &str, line: u32, field: &str, key: &str) -> Refusal {
    let loc = format!(
        "card/pack={}/path={}/line={}/field={}/key={}",
        sanitize_locator_value(pack),
        sanitize_locator_value(path),
        line,
        sanitize_locator_value(field),
        sanitize_locator_value(key)
    );
    make_refusal(REF_538, &loc)
}

pub(crate) fn ref_539(pack: &str, path: &str, line: u32, field: &str) -> Refusal {
    let loc = format!(
        "card/pack={}/path={}/line={}/field={}",
        sanitize_locator_value(pack),
        sanitize_locator_value(path),
        line,
        sanitize_locator_value(field)
    );
    make_refusal(REF_539, &loc)
}

/// Extract structured `(pack, path, line, field)` detail from a `539` or `538` refusal.
pub fn parse_ref_539_detail(r: &Refusal) -> Option<CardRefusalDetail> {
    let loc = r.where_().as_str();
    let mut pack = None;
    let mut path = None;
    let mut line = None;
    let mut field = None;
    for part in loc.split('/') {
        if let Some(v) = part.strip_prefix("pack=") {
            pack = Some(unescape_locator_value(v));
        } else if let Some(v) = part.strip_prefix("path=") {
            path = Some(unescape_locator_value(v));
        } else if let Some(v) = part.strip_prefix("line=") {
            line = v.parse::<u32>().ok();
        } else if let Some(v) = part.strip_prefix("field=") {
            field = Some(unescape_locator_value(v));
        }
    }
    Some(CardRefusalDetail {
        pack: pack?,
        path: path?,
        line: line?,
        field: field?,
    })
}

// --------------------------------------------------------------------------- Basis helpers

/// Parse one of the six B3D-WP-00-16 dotted basis strings into [`CardBasis`]; refuses `218`
/// on any non-canonical ratio (e.g. `"Gravity.AtMoisture.12/100"`) or unknown spelling.
pub fn parse_basis(s: &str) -> Result<CardBasis, Refusal> {
    if !card_conventions::is_basis(s) {
        return Err(make_refusal(
            REF_218,
            &format!("card/basis={}", sanitize_locator_value(s)),
        ));
    }
    match s {
        "Dimensional" => Ok(CardBasis::Dimensional),
        "Gravity.Basic" => Ok(CardBasis::Gravity(SgBasis::Basic)),
        "Gravity.OvenDryVolume" => Ok(CardBasis::Gravity(SgBasis::OvenDryVolume)),
        "Moisture.WetBasis" => Ok(CardBasis::Moisture(MoistureBasis::WetBasis)),
        "Moisture.DryBasis" => Ok(CardBasis::Moisture(MoistureBasis::DryBasis)),
        other => {
            let ratio_str = other
                .strip_prefix("Gravity.AtMoisture.")
                .expect("validated by is_basis");
            let (n_str, d_str) = ratio_str.split_once('/').expect("validated by is_basis");
            let n: i64 = n_str.parse().map_err(|_| {
                make_refusal(REF_218, &format!("card/basis={}", sanitize_locator_value(s)))
            })?;
            let d: u64 = d_str.parse().map_err(|_| {
                make_refusal(REF_218, &format!("card/basis={}", sanitize_locator_value(s)))
            })?;
            let mc = Ratio::from_parts(n, d).map_err(|_| {
                make_refusal(REF_218, &format!("card/basis={}", sanitize_locator_value(s)))
            })?;
            Ok(CardBasis::Gravity(SgBasis::AtMoisture { mc }))
        }
    }
}

/// Format a [`CardBasis`] into its canonical B3D-WP-00-16 dotted spelling.
pub fn basis_string(b: &CardBasis) -> String {
    match b {
        CardBasis::Dimensional => "Dimensional".to_owned(),
        CardBasis::Gravity(SgBasis::Basic) => "Gravity.Basic".to_owned(),
        CardBasis::Gravity(SgBasis::OvenDryVolume) => "Gravity.OvenDryVolume".to_owned(),
        CardBasis::Gravity(SgBasis::AtMoisture { mc }) => {
            format!("Gravity.AtMoisture.{}/{}", mc.num(), mc.den())
        }
        CardBasis::Moisture(MoistureBasis::WetBasis) => "Moisture.WetBasis".to_owned(),
        CardBasis::Moisture(MoistureBasis::DryBasis) => "Moisture.DryBasis".to_owned(),
    }
}

fn basis_tags_for(b: CardBasis) -> BasisSet {
    let mut set = BasisSet::new();
    match b {
        CardBasis::Dimensional => {}
        CardBasis::Gravity(SgBasis::Basic) => {
            set.insert(BasisTag::SgBasic);
        }
        CardBasis::Gravity(SgBasis::OvenDryVolume) => {
            set.insert(BasisTag::SgOvenDryVolume);
        }
        CardBasis::Gravity(SgBasis::AtMoisture { .. }) => {
            set.insert(BasisTag::SgAtMoisture);
        }
        CardBasis::Moisture(MoistureBasis::WetBasis) => {
            set.insert(BasisTag::WetBasis);
        }
        CardBasis::Moisture(MoistureBasis::DryBasis) => {
            set.insert(BasisTag::DryBasis);
        }
    }
    set
}

fn is_sg_key(key: &str) -> bool {
    key.starts_with("specific_gravity")
        || key.contains("_specific_gravity")
        || key.starts_with("bark_sg")
}

fn is_moisture_key(key: &str) -> bool {
    matches!(
        key,
        "moisture_content"
            | "fiber_saturation_moisture_content"
            | "moisture_law_intersection_moisture_content"
    ) || key.contains("moisture_content")
}

/// Resolve the typed [`CardBasis`] of a property or axis in `pack`:
/// 1. explicit basis-named SG property name;
/// 2. explicit `moisture-dry-mass` manifest kind;
/// 3. cited `FMT-CARDCONV-1` convention row (`registries/card_conventions.toml`);
/// 4. refuses `FFOREST-REF-531` (exit 3) for any unmapped SG or moisture key;
/// 5. `CardBasis::Dimensional` for all other physical properties and axes.
pub fn basis_of(
    pack: &Pack,
    property_or_axis: &str,
    conventions: &[CardConvention],
) -> Result<CardBasis, Refusal> {
    let norm = normalize_key(property_or_axis);
    // 1. Property name rules (§32.5).
    match norm.as_str() {
        "specific_gravity_basic"
        | "specific_gravity_green_basis"
        | "bark_specific_gravity_basic" => {
            return Ok(CardBasis::Gravity(SgBasis::Basic));
        }
        "specific_gravity_ovendry_volume" | "specific_gravity_ovendry_volume_at_12pct" => {
            return Ok(CardBasis::Gravity(SgBasis::OvenDryVolume));
        }
        "specific_gravity"
            if pack.pack_id.ends_with("-fpl-gtr282")
                || pack.pack_id.ends_with("-fpl-gtr282-twin") =>
        {
            let mc = Ratio::from_parts(3, 25).expect("3/25");
            return Ok(CardBasis::Gravity(SgBasis::AtMoisture { mc }));
        }
        _ => {}
    }
    // 2. Explicit `moisture-dry-mass` manifest kind.
    if pack
        .property_kinds
        .get(property_or_axis)
        .or_else(|| pack.property_kinds.get(&norm))
        .is_some_and(|k| k == "moisture-dry-mass")
        || pack
            .axis_kinds
            .get(property_or_axis)
            .or_else(|| pack.axis_kinds.get(&norm))
            .is_some_and(|k| k == "moisture-dry-mass")
    {
        return Ok(CardBasis::Moisture(MoistureBasis::DryBasis));
    }
    // 3. FMT-CARDCONV-1 exact-match convention row.
    if let Some(row) = conventions
        .iter()
        .find(|c| c.pack == pack.pack_id && c.axis == property_or_axis)
    {
        return Ok(row.basis);
    }
    // 4. Unmapped SG or moisture key refuses 531.
    if is_sg_key(&norm) || is_moisture_key(&norm) {
        return Err(ref_531(&pack.pack_id, property_or_axis));
    }
    // 5. Ordinary dimensional property or axis.
    Ok(CardBasis::Dimensional)
}

/// Convert string-level S0 `CardConventionRow` rows into typed [`CardConvention`] rows.
pub fn decode_conventions(rows: &[CardConventionRow]) -> Result<Vec<CardConvention>, Refusal> {
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(CardConvention {
            pack: r.pack.clone(),
            axis: r.axis.clone(),
            basis: parse_basis(&r.basis)?,
            citation: r.citation.clone(),
        });
    }
    Ok(out)
}

// --------------------------------------------------------------------------- Pin verification & read_pinned

/// Verify a `CardPin` against pre-loaded cache bytes (`repo_path -> raw_bytes`) BEFORE any parse.
///
/// Checks exact file membership (no missing files, no extra unlisted files) and
/// `derive_key("FMT-CARDPIN-1/file")` digest equality for every entry; refuses
/// `FFOREST-REF-530` (exit 6) on any mismatch.
pub fn verify_pin_bytes(
    pin: &CardPin,
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<(), Refusal> {
    // Reject duplicate/unsorted manifest paths defensively even if constructed in memory.
    for w in pin.files.windows(2) {
        if w[0].path.as_bytes() >= w[1].path.as_bytes() {
            return Err(ref_530(&pin.fsim_rev, &w[0].path, "unsorted_or_duplicate"));
        }
    }
    let mut expected_paths = BTreeSet::new();
    for entry in &pin.files {
        if !is_safe_rel_path(&entry.path) {
            return Err(ref_530(&pin.fsim_rev, &entry.path, "unsafe_path"));
        }
        expected_paths.insert(entry.path.as_str());
        let Some(raw) = files.get(&entry.path) else {
            return Err(ref_530(&pin.fsim_rev, &entry.path, "missing_file"));
        };
        let actual = CardPinFile::file_digest(raw);
        if actual != entry.digest {
            return Err(ref_530(&pin.fsim_rev, &entry.path, "digest_mismatch"));
        }
    }
    for path in files.keys() {
        if !expected_paths.contains(path.as_str()) {
            return Err(ref_530(&pin.fsim_rev, path, "unlisted_file"));
        }
    }
    Ok(())
}

/// Verify `pin` against `files` (`530` before parse) and parse every pinned pack into a typed
/// [`CardCorpus`].
pub fn read_pinned(
    pin: &CardPin,
    files: &BTreeMap<String, Vec<u8>>,
    conventions: &[CardConventionRow],
) -> Result<CardCorpus, Refusal> {
    verify_pin_bytes(pin, files)?;
    let typed_conventions = decode_conventions(conventions)?;

    let mut digest_map: BTreeMap<String, Digest32> = BTreeMap::new();
    let mut manifests: Vec<(&CardPinFile, String)> = Vec::new();
    for entry in &pin.files {
        digest_map.insert(entry.path.clone(), entry.digest);
        if let Some(dir) = entry.path.strip_suffix("/manifest.tsv") {
            manifests.push((entry, dir.to_owned()));
        }
    }

    let mut packs = BTreeMap::new();
    for (manifest_entry, pack_dir) in manifests {
        let manifest_bytes = files
            .get(&manifest_entry.path)
            .expect("verified present by verify_pin_bytes");
        let prefix = format!("{pack_dir}/");
        let mut pack_sources = BTreeMap::new();
        for entry in &pin.files {
            if entry.path != manifest_entry.path
                && let Some(rel) = entry.path.strip_prefix(&prefix)
            {
                let raw = files
                    .get(&entry.path)
                    .expect("verified present by verify_pin_bytes");
                pack_sources.insert(rel.to_owned(), raw.clone());
            }
        }
        let pack = parse_pack(
            manifest_bytes,
            &pack_sources,
            PackSource::upstream(&pin.fsim_rev, &manifest_entry.path, digest_map.clone()),
            conventions,
        )?;
        if packs.insert(pack.pack_id.clone(), pack).is_some() {
            return Err(ref_539(
                &manifest_entry.path,
                &manifest_entry.path,
                2,
                "2:pack_id",
            ));
        }
    }

    Ok(CardCorpus {
        pin: pin.clone(),
        packs,
        twins: BTreeMap::new(),
        conventions: typed_conventions,
    })
}

// --------------------------------------------------------------------------- Normalization, units, properties, axes

/// B3D-WP-14-18 key normalisation: ASCII lowercase, then each `-`, `.` and ` ` becomes `_`.
pub fn normalize_key(raw: &str) -> String {
    raw.bytes()
        .map(|b| match b {
            b'A'..=b'Z' => (b + 32) as char,
            b'-' | b'.' | b' ' => '_',
            other => other as char,
        })
        .collect()
}

fn is_spatial_key(raw: &str) -> Option<String> {
    let norm = normalize_key(raw);
    if SPATIAL_KEYS.contains(&norm.as_str()) {
        Some(norm)
    } else {
        None
    }
}

fn is_valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_ID_BYTES
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
}

fn is_safe_rel_path(p: &str) -> bool {
    if p.is_empty() || p.starts_with('/') || p.ends_with('/') || p.contains('\\') {
        return false;
    }
    p.split('/')
        .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

#[derive(Clone, Copy, Debug)]
struct UnitInfo {
    kind: QuantityKind,
    unit: MeasUnit,
    factor: f64,
    /// Power of 10 subtracted from decimal scale when converting to SI (`%` = +2, `MPa` = -6).
    scale_delta: i32,
}

fn lookup_unit(token: &str) -> Option<UnitInfo> {
    Some(match token {
        "1" => UnitInfo {
            kind: QuantityKind::Dimensionless,
            unit: UNIT_DIMENSIONLESS,
            factor: 1.0,
            scale_delta: 0,
        },
        "%" => UnitInfo {
            kind: QuantityKind::Dimensionless,
            unit: UNIT_DIMENSIONLESS,
            factor: 0.01,
            scale_delta: 2,
        },
        "Pa" => UnitInfo {
            kind: QuantityKind::Stress,
            unit: UNIT_STRESS_PA,
            factor: 1.0,
            scale_delta: 0,
        },
        "kPa" => UnitInfo {
            kind: QuantityKind::Stress,
            unit: UNIT_STRESS_PA,
            factor: 1e3,
            scale_delta: -3,
        },
        "MPa" => UnitInfo {
            kind: QuantityKind::Stress,
            unit: UNIT_STRESS_PA,
            factor: 1e6,
            scale_delta: -6,
        },
        "GPa" => UnitInfo {
            kind: QuantityKind::Stress,
            unit: UNIT_STRESS_PA,
            factor: 1e9,
            scale_delta: -9,
        },
        "kg/m3" | "kg/m^3" => UnitInfo {
            kind: QuantityKind::Density,
            unit: UNIT_DENSITY_KG_M3,
            factor: 1.0,
            scale_delta: 0,
        },
        "N" => UnitInfo {
            kind: QuantityKind::Force,
            unit: UNIT_FORCE_N,
            factor: 1.0,
            scale_delta: 0,
        },
        "J/m3" => UnitInfo {
            kind: QuantityKind::EnergyDensity,
            unit: UNIT_ENERGY_DENSITY_J_M3,
            factor: 1.0,
            scale_delta: 0,
        },
        "kJ/m3" => UnitInfo {
            kind: QuantityKind::EnergyDensity,
            unit: UNIT_ENERGY_DENSITY_J_M3,
            factor: 1e3,
            scale_delta: -3,
        },
        "J/kg/K" => UnitInfo {
            kind: QuantityKind::SpecificHeat,
            unit: UNIT_SPECIFIC_HEAT_J_KG_K,
            factor: 1.0,
            scale_delta: 0,
        },
        "W/m/K" => UnitInfo {
            kind: QuantityKind::ThermalConductivity,
            unit: UNIT_THERMAL_COND_W_M_K,
            factor: 1.0,
            scale_delta: 0,
        },
        "K" => UnitInfo {
            kind: QuantityKind::Temperature,
            unit: UNIT_TEMPERATURE_K,
            factor: 1.0,
            scale_delta: 0,
        },
        "K-1" => UnitInfo {
            kind: QuantityKind::InvTemp,
            unit: UNIT_INV_TEMP_K1,
            factor: 1.0,
            scale_delta: 0,
        },
        "K-2" => UnitInfo {
            kind: QuantityKind::InvTemp2,
            unit: UNIT_INV_TEMP2_K2,
            factor: 1.0,
            scale_delta: 0,
        },
        _ => return None,
    })
}

fn lookup_base_property_kind(norm: &str) -> Option<QuantityKind> {
    Some(match norm {
        // Stress (16)
        "modulus_of_elasticity_bending"
        | "modulus_of_elasticity_bending_mockernut"
        | "modulus_of_elasticity_bending_pignut"
        | "modulus_of_elasticity_bending_shellbark"
        | "bending_modulus_of_elasticity"
        | "young_modulus"
        | "young_modulus_longitudinal"
        | "moisture_law_green_bending_modulus"
        | "bending_mor"
        | "modulus_of_rupture"
        | "compression_parallel_max"
        | "compression_parallel_maximum"
        | "compression_perpendicular_proportional_limit"
        | "shear_parallel_max"
        | "shear_parallel_maximum"
        | "tension_perpendicular_maximum" => QuantityKind::Stress,
        // Density (1)
        "density" => QuantityKind::Density,
        // Force (4)
        "side_hardness"
        | "side_hardness_mockernut"
        | "side_hardness_pignut"
        | "side_hardness_shellbark" => QuantityKind::Force,
        // EnergyDensity (1)
        "work_to_maximum_load" => QuantityKind::EnergyDensity,
        // SpecificHeat (1)
        "specific_heat_capacity" => QuantityKind::SpecificHeat,
        // ThermalConductivity (1)
        "thermal_conductivity_transverse" => QuantityKind::ThermalConductivity,
        // Temperature (for explicit dimensional / absolute-temperature fixtures)
        "temperature" => QuantityKind::Temperature,
        // InvTemp (4)
        "wood_emc_hailwood_horrobin_w_per_celsius"
        | "wood_emc_hailwood_horrobin_k_per_celsius"
        | "wood_emc_hailwood_horrobin_k1_per_celsius"
        | "wood_emc_hailwood_horrobin_k2_per_celsius" => QuantityKind::InvTemp,
        // InvTemp2 (4)
        "wood_emc_hailwood_horrobin_w_per_celsius_squared"
        | "wood_emc_hailwood_horrobin_k_per_celsius_squared"
        | "wood_emc_hailwood_horrobin_k1_per_celsius_squared"
        | "wood_emc_hailwood_horrobin_k2_per_celsius_squared" => QuantityKind::InvTemp2,
        // Dimensionless (25 upstream + P1/P2 twin properties)
        "specific_gravity"
        | "specific_gravity_green_basis"
        | "specific_gravity_basic"
        | "specific_gravity_ovendry_volume"
        | "specific_gravity_ovendry_volume_at_12pct"
        | "dry_wood_carbon_mass_fraction"
        | "bark_specific_gravity_basic"
        | "bark_specific_gravity"
        | "bark_volume_fraction"
        | "bark_carbon_mass_fraction"
        | "er_over_el"
        | "et_over_el"
        | "glr_over_el"
        | "glt_over_el"
        | "grt_over_el"
        | "nu_lr"
        | "nu_lt"
        | "nu_rl"
        | "nu_rt"
        | "nu_tl"
        | "nu_tr"
        | "poisson_ratio"
        | "poisson_ratio_transverse_plane"
        | "radial_shrinkage_green_to_ovendry"
        | "tangential_shrinkage_green_to_ovendry"
        | "volumetric_shrinkage_green_to_ovendry"
        | "fiber_saturation_moisture_content"
        | "moisture_law_intersection_moisture_content"
        | "wood_emc_hailwood_horrobin_w_constant"
        | "wood_emc_hailwood_horrobin_k_constant"
        | "wood_emc_hailwood_horrobin_k1_constant"
        | "wood_emc_hailwood_horrobin_k2_constant"
        | "wood_emc_hailwood_horrobin_numerator" => QuantityKind::Dimensionless,
        _ => return None,
    })
}

/// Property dispatch result: expected `QuantityKind` plus whether unit must be strictly `1` (CV).
#[derive(Clone, Copy, Debug)]
struct PropertyInfo {
    kind: QuantityKind,
    cv_unit_one_only: bool,
}

fn lookup_property_info(
    raw_prop: &str,
    prop_dst_map: &BTreeMap<String, String>,
) -> Option<PropertyInfo> {
    let candidates = [
        Some(normalize_key(raw_prop)),
        prop_dst_map.get(raw_prop).map(|d| normalize_key(d)),
    ];
    for cand in candidates.into_iter().flatten() {
        if let Some(kind) = lookup_base_property_kind(&cand) {
            return Some(PropertyInfo {
                kind,
                cv_unit_one_only: false,
            });
        }
        // B3D-WP-14-43: `*_cv` (unit 1) and `*_sd` (base property unit) are ordinary scalar claims.
        if let Some(base) = cand.strip_suffix("_cv")
            && lookup_base_property_kind(base).is_some()
        {
            return Some(PropertyInfo {
                kind: QuantityKind::Dimensionless,
                cv_unit_one_only: true,
            });
        }
        if let Some(base) = cand.strip_suffix("_sd")
            && let Some(kind) = lookup_base_property_kind(base)
        {
            return Some(PropertyInfo {
                kind,
                cv_unit_one_only: false,
            });
        }
    }
    None
}

#[derive(Clone, Copy, Debug)]
struct AxisInfo {
    kind: QuantityKind,
    is_integer_selector: bool,
}

fn lookup_axis_info(raw_axis: &str, axis_dst_map: &BTreeMap<String, String>) -> Option<AxisInfo> {
    let candidates = [
        Some(normalize_key(raw_axis)),
        axis_dst_map.get(raw_axis).map(|d| normalize_key(d)),
    ];
    for cand in candidates.into_iter().flatten() {
        match cand.as_str() {
            "temperature" | "t" => {
                return Some(AxisInfo {
                    kind: QuantityKind::Temperature,
                    is_integer_selector: false,
                });
            }
            "moisture_content" | "relative_humidity" => {
                return Some(AxisInfo {
                    kind: QuantityKind::Dimensionless,
                    is_integer_selector: false,
                });
            }
            "clear_specimen"
            | "engineering_reference_model"
            | "source_pressure_known"
            | "source_test_temperature_known" => {
                return Some(AxisInfo {
                    kind: QuantityKind::Dimensionless,
                    is_integer_selector: true,
                });
            }
            _ => {}
        }
    }
    None
}

// --------------------------------------------------------------------------- Strict decimal parsing

/// Parsed finite signed decimal with exact integer/scale components when representable.
#[derive(Clone, Copy, Debug)]
struct ParsedDecimal {
    value: f64,
    is_exact_integer: bool,
    mantissa: i128,
    scale: i32,
}

/// Zero-allocation finite signed decimal parser for scalar and curve points;
/// refuses `-0`, underflow, `NaN`, `±inf`, hex, and whitespace.
fn parse_strict_f64(raw: &str) -> Option<f64> {
    if raw.is_empty() || raw.len() > 128 {
        return None;
    }
    let bytes = raw.as_bytes();
    let mut i = 0;
    let negative = match bytes[0] {
        b'-' => {
            i = 1;
            true
        }
        b'+' => {
            i = 1;
            false
        }
        _ => false,
    };
    if i >= bytes.len() {
        return None;
    }
    let int_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let int_digits = &bytes[int_start..i];
    let mut frac_digits: &[u8] = &[];
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let frac_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        frac_digits = &bytes[frac_start..i];
        if frac_digits.is_empty() {
            return None;
        }
    }
    if int_digits.is_empty() && frac_digits.is_empty() {
        return None;
    }
    if i < bytes.len() && matches!(bytes[i], b'e' | b'E') {
        i += 1;
        if i >= bytes.len() {
            return None;
        }
        if matches!(bytes[i], b'+' | b'-') {
            i += 1;
        }
        let exp_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_start {
            return None;
        }
    }
    if i != bytes.len() {
        return None;
    }
    let has_nonzero_digit = int_digits.iter().any(|&b| b != b'0')
        || frac_digits.iter().any(|&b| b != b'0');
    let value: f64 = raw.parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    if value == 0.0 && (negative || value.is_sign_negative()) {
        return None;
    }
    if has_nonzero_digit && value == 0.0 {
        return None;
    }
    Some(value)
}

/// Strictly parse a finite signed decimal; refuses `-0`, underflow, `NaN`, `±inf`, hex, blanks.
fn parse_strict_decimal(raw: &str) -> Option<ParsedDecimal> {
    if raw.is_empty() || raw.len() > 128 {
        return None;
    }
    let bytes = raw.as_bytes();
    let mut i = 0;
    let negative = match bytes[0] {
        b'-' => {
            i = 1;
            true
        }
        b'+' => {
            i = 1;
            false
        }
        _ => false,
    };
    if i >= bytes.len() {
        return None;
    }

    let int_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let int_digits = &raw[int_start..i];

    let mut frac_digits = "";
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let frac_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        frac_digits = &raw[frac_start..i];
        if frac_digits.is_empty() {
            return None;
        }
    }
    if int_digits.is_empty() && frac_digits.is_empty() {
        return None;
    }

    let mut exp_val: i32 = 0;
    if i < bytes.len() && matches!(bytes[i], b'e' | b'E') {
        i += 1;
        if i >= bytes.len() {
            return None;
        }
        let exp_neg = match bytes[i] {
            b'-' => {
                i += 1;
                true
            }
            b'+' => {
                i += 1;
                false
            }
            _ => false,
        };
        let exp_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_start {
            return None;
        }
        let parsed_exp: i32 = raw[exp_start..i].parse().ok()?;
        exp_val = if exp_neg { -parsed_exp } else { parsed_exp };
    }
    if i != bytes.len() {
        return None;
    }

    let has_nonzero_digit = int_digits.bytes().any(|b| b != b'0')
        || frac_digits.bytes().any(|b| b != b'0');

    let value: f64 = raw.parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    // Refuse `-0`, `-0.0`, `-0e0`, etc.
    if value == 0.0 && (negative || value.is_sign_negative()) {
        return None;
    }
    // Refuse underflow to zero (e.g. `1e-400`).
    if has_nonzero_digit && value == 0.0 {
        return None;
    }

    // Build exact decimal `(mantissa, scale)` where value = mantissa * 10^(-scale).
    let raw_scale: i32 = i32::try_from(frac_digits.len()).ok()?.checked_sub(exp_val)?;
    let mut digits = String::with_capacity(int_digits.len() + frac_digits.len());
    digits.push_str(int_digits);
    digits.push_str(frac_digits);
    let trimmed = digits.trim_start_matches('0');
    let (mantissa, scale, is_exact_integer) = if trimmed.is_empty() {
        (0i128, 0i32, true)
    } else {
        // Trim trailing zeros to keep exact integer detection and scale tight.
        let mut t = trimmed;
        let mut sc = raw_scale;
        while t.ends_with('0') && sc > 0 {
            t = &t[..t.len() - 1];
            sc -= 1;
        }
        let is_int = sc <= 0;
        let abs_m: i128 = t.parse().unwrap_or(0);
        let signed_m = if negative { -abs_m } else { abs_m };
        (signed_m, sc, is_int)
    };

    Some(ParsedDecimal {
        value,
        is_exact_integer,
        mantissa,
        scale,
    })
}

fn decimal_to_exact_qty(d: ParsedDecimal, u: UnitInfo) -> Option<ExactQty> {
    let target_scale = d.scale.checked_add(u.scale_delta)?;
    if target_scale >= 0 {
        let sc = u8::try_from(target_scale).ok()?;
        Some(ExactQty::new(d.mantissa, sc, u.unit))
    } else {
        let mul_p = u32::try_from(-target_scale).ok()?;
        let factor = 10i128.checked_pow(mul_p)?;
        let m = d.mantissa.checked_mul(factor)?;
        Some(ExactQty::new(m, 0, u.unit))
    }
}

fn scale_si(raw_val: f64, u: UnitInfo) -> Option<f64> {
    let si = raw_val * u.factor;
    if !si.is_finite() {
        return None;
    }
    if raw_val != 0.0 && si == 0.0 {
        return None;
    }
    Some(si)
}

// --------------------------------------------------------------------------- Line splitting & encoding checks

/// Validate UTF-8, no BOM, no NUL, no blank records, and line size cap (`<= 1 MiB`),
/// returning `(1-based line number, stripped line)` pairs.
fn split_strict_lines<'a>(
    pack: &str,
    path: &str,
    raw: &'a [u8],
) -> Result<Vec<(u32, &'a str)>, Refusal> {
    if raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(ref_539(pack, path, 1, "1:bom"));
    }
    if let Some(pos) = raw.iter().position(|&b| b == 0) {
        let line = raw[..pos].iter().filter(|&&b| b == b'\n').count() as u32 + 1;
        return Err(ref_539(pack, path, line, "0:nul"));
    }
    let text = std::str::from_utf8(raw).map_err(|e| {
        let line = raw[..e.valid_up_to()]
            .iter()
            .filter(|&&b| b == b'\n')
            .count() as u32
            + 1;
        ref_539(pack, path, line, "0:utf8")
    })?;
    if text.is_empty() {
        return Err(ref_539(pack, path, 1, "1:header"));
    }
    // Strip a single trailing LF or CRLF, but refuse any extra trailing blank line!
    let body = text
        .strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(text);
    let mut out = Vec::new();
    for (idx, seg) in body.split('\n').enumerate() {
        let line_no = (idx + 1) as u32;
        let line = seg.strip_suffix('\r').unwrap_or(seg);
        if line.contains('\r') {
            return Err(ref_539(pack, path, line_no, "0:cr"));
        }
        if line.len() > MAX_LINE_BYTES {
            return Err(ref_539(pack, path, line_no, "0:line_cap"));
        }
        if line.is_empty() {
            return Err(ref_539(pack, path, line_no, "0:blank"));
        }
        out.push((line_no, line));
    }
    Ok(out)
}

fn has_forbidden_escape(field: &str) -> bool {
    let bytes = field.as_bytes();
    for w in bytes.windows(2) {
        if w[0] == b'\\' && matches!(w[1], b't' | b'n' | b'r' | b'\\') {
            return true;
        }
    }
    false
}

fn check_no_escapes(pack: &str, path: &str, line: u32, cols: &[&str]) -> Result<(), Refusal> {
    for (i, col) in cols.iter().enumerate() {
        if has_forbidden_escape(col) {
            return Err(ref_539(pack, path, line, &format!("{}:escape", i + 1)));
        }
    }
    Ok(())
}

// --------------------------------------------------------------------------- Class & ask-id helpers

/// B3D-WP-14-61 fixed rule on observation method text:
/// `Measured` iff scalar AND first cited observation's method text names `'Table '` or `'Tables'`
/// and names none of `'Equation'`, `'equation'`, `'fitted'`; `Derived` otherwise (including all curves).
pub(crate) fn classify_claim(is_curve: bool, method_text: &str) -> EvidenceClass {
    if is_curve {
        return EvidenceClass::Derived;
    }
    let names_table = method_text.contains("Table ") || method_text.contains("Tables");
    let names_equation_or_fit = method_text.contains("Equation")
        || method_text.contains("equation")
        || method_text.contains("fitted");
    if names_table && !names_equation_or_fit {
        EvidenceClass::Measured
    } else {
        EvidenceClass::Derived
    }
}

/// Extract all `UA-<PREFIX>-<N>` tokens from observation method text (B3D-WP-14-49).
fn extract_ask_ids(method: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes = method.as_bytes();
    let mut i = 0;
    while i + 5 <= bytes.len() {
        if &bytes[i..i + 3] == b"UA-" {
            let mut j = i + 3;
            while j < bytes.len() && bytes[j].is_ascii_uppercase() {
                j += 1;
            }
            if j > i + 3 && j < bytes.len() && bytes[j] == b'-' {
                j += 1;
                let num_start = j;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if j > num_start {
                    let tok = &method[i..j];
                    if !found.iter().any(|existing| existing == tok) {
                        found.push(tok.to_owned());
                    }
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }
    found
}

fn licence_tier_for(license_id: &str, redistribution: &str) -> LicenceTier {
    if license_id == "Work-of-the-US-Government-Public-Use-Permitted"
        || license_id.contains("Public-Domain")
        || license_id.contains("CC0")
    {
        LicenceTier::T1PublicDomain
    } else {
        LicenceTier::T2OpenAttribution {
            licence_id: license_id.to_owned(),
            required_notice: redistribution.to_owned(),
            change_note_required: false,
        }
    }
}

// --------------------------------------------------------------------------- Manifest & Pack parser

struct ParsedManifest {
    version: u8,
    pack_id: String,
    redistribution: String,
    citation: String,
    license: String,
    sources: Vec<(String, String, u32)>,
    twin_of: Vec<String>,
    axis_kinds: BTreeMap<String, String>,
    axis_dst: BTreeMap<String, String>,
    property_kinds: BTreeMap<String, String>,
    property_dst: BTreeMap<String, String>,
    row_count: usize,
}

fn parse_manifest(manifest: &[u8], src: &PackSource) -> Result<ParsedManifest, Refusal> {
    let manifest_path = src.manifest_path();
    let fallback_pack = src.fallback_pack_name();
    if manifest.len() > MAX_MANIFEST_BYTES {
        return Err(ref_539(&fallback_pack, manifest_path, 1, "0:manifest_cap"));
    }
    let lines = split_strict_lines(&fallback_pack, manifest_path, manifest)?;
    let (h_line, header) = lines[0];
    let version = match header {
        "frankensim.matdb-manifest.v1" => 1u8,
        "frankensim.matdb-manifest.v3" => 3u8,
        _ => return Err(ref_539(&fallback_pack, manifest_path, h_line, "1:header")),
    };

    let mut pack_id: Option<String> = None;
    let mut redistribution: Option<String> = None;
    let mut citation: Option<String> = None;
    let mut license: Option<String> = None;
    let mut sources: Vec<(String, String, u32)> = Vec::new();
    let mut source_ids: BTreeSet<String> = BTreeSet::new();
    let mut source_paths: BTreeSet<String> = BTreeSet::new();
    let mut twin_of: Vec<String> = Vec::new();
    let mut axis_kinds: BTreeMap<String, String> = BTreeMap::new();
    let mut axis_dst: BTreeMap<String, String> = BTreeMap::new();
    let mut property_kinds: BTreeMap<String, String> = BTreeMap::new();
    let mut property_dst: BTreeMap<String, String> = BTreeMap::new();

    // First pass over `pack_id` only if present so subsequent error details name `pack_id`.
    let current_pack = |pid: &Option<String>| -> String {
        pid.clone().unwrap_or_else(|| fallback_pack.clone())
    };

    for &(line_no, line) in &lines[1..] {
        let cols: Vec<&str> = line.split('\t').collect();
        let pack_label = current_pack(&pack_id);
        check_no_escapes(&pack_label, manifest_path, line_no, &cols)?;
        match cols[0] {
            "pack_id" => {
                if cols.len() != 2 {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "0:arity"));
                }
                if !is_valid_id(cols[1]) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:pack_id"));
                }
                if pack_id.replace(cols[1].to_owned()).is_some() {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "1:pack_id"));
                }
            }
            "redistribution" => {
                if cols.len() != 3 {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "0:arity"));
                }
                if cols[1] != "permitted" {
                    return Err(ref_539(
                        &pack_label,
                        manifest_path,
                        line_no,
                        "2:redistribution",
                    ));
                }
                if cols[2].trim().is_empty() {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "3:reason"));
                }
                if redistribution.replace(cols[2].to_owned()).is_some() {
                    return Err(ref_539(
                        &pack_label,
                        manifest_path,
                        line_no,
                        "1:redistribution",
                    ));
                }
            }
            "citation" => {
                if cols.len() != 2 {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "0:arity"));
                }
                if cols[1].trim().is_empty() {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:citation"));
                }
                if citation.replace(cols[1].to_owned()).is_some() {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "1:citation"));
                }
            }
            "license" => {
                if cols.len() != 2 {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "0:arity"));
                }
                if !is_valid_id(cols[1]) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:license"));
                }
                if license.replace(cols[1].to_owned()).is_some() {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "1:license"));
                }
            }
            "source" => {
                if cols.len() != 4 {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "0:arity"));
                }
                if !is_valid_id(cols[1]) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:source_id"));
                }
                if !source_ids.insert(cols[1].to_owned()) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:source_id"));
                }
                if !is_safe_rel_path(cols[2]) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "3:path"));
                }
                if src.symlinks().contains(cols[2]) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "3:path"));
                }
                if !source_paths.insert(cols[2].to_owned()) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "3:path"));
                }
                if cols[3] != "material-tsv-v1" {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "4:format"));
                }
                sources.push((cols[1].to_owned(), cols[2].to_owned(), line_no));
                if sources.len() > MAX_SOURCES {
                    return Err(ref_539(
                        &pack_label,
                        manifest_path,
                        line_no,
                        "0:sources_cap",
                    ));
                }
            }
            "axis" => {
                if version != 3 {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "1:tag"));
                }
                if cols.len() != 4 {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "0:arity"));
                }
                let (src_key, dst_key, kind) = (cols[1], cols[2], cols[3]);
                // Grammar checks (539) BEFORE spatial checks (538) per B3D-WP-14-18.
                if src_key.is_empty() || src_key.len() > MAX_ID_BYTES {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:src"));
                }
                if dst_key.is_empty() || dst_key.len() > MAX_ID_BYTES {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "3:dst"));
                }
                if !matches!(
                    kind,
                    "dimensional"
                        | "absolute-temperature"
                        | "thermal-conductivity"
                        | "moisture-dry-mass"
                ) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "4:kind"));
                }
                if let Some(sp) = is_spatial_key(src_key) {
                    return Err(ref_538(&pack_label, manifest_path, line_no, "2:src", &sp));
                }
                if let Some(sp) = is_spatial_key(dst_key) {
                    return Err(ref_538(&pack_label, manifest_path, line_no, "3:dst", &sp));
                }
                if !is_valid_id(src_key) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:src"));
                }
                if !is_valid_id(dst_key) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "3:dst"));
                }
                if axis_kinds.contains_key(src_key) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:src"));
                }
                axis_kinds.insert(src_key.to_owned(), kind.to_owned());
                axis_dst.insert(src_key.to_owned(), dst_key.to_owned());
            }
            "property" => {
                if version != 3 {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "1:tag"));
                }
                if cols.len() != 4 {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "0:arity"));
                }
                let (src_key, dst_key, kind) = (cols[1], cols[2], cols[3]);
                if src_key.is_empty() || src_key.len() > MAX_ID_BYTES {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:src"));
                }
                if dst_key.is_empty() || dst_key.len() > MAX_ID_BYTES {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "3:dst"));
                }
                if !matches!(
                    kind,
                    "dimensional"
                        | "absolute-temperature"
                        | "thermal-conductivity"
                        | "moisture-dry-mass"
                ) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "4:kind"));
                }
                // B3D-WP-14-43: mapping a `*_cv` or `*_sd` property to uncertainty refuses 539.
                let src_norm = normalize_key(src_key);
                let dst_norm = normalize_key(dst_key);
                if (src_norm.ends_with("_cv") || src_norm.ends_with("_sd"))
                    && (dst_norm == "uncertainty" || dst_norm.ends_with("_uncertainty"))
                {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "3:dst"));
                }
                if let Some(sp) = is_spatial_key(src_key) {
                    return Err(ref_538(&pack_label, manifest_path, line_no, "2:src", &sp));
                }
                if let Some(sp) = is_spatial_key(dst_key) {
                    return Err(ref_538(&pack_label, manifest_path, line_no, "3:dst", &sp));
                }
                if !is_valid_id(src_key) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:src"));
                }
                if !is_valid_id(dst_key) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "3:dst"));
                }
                if property_kinds.contains_key(src_key) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:src"));
                }
                property_kinds.insert(src_key.to_owned(), kind.to_owned());
                property_dst.insert(src_key.to_owned(), dst_key.to_owned());
            }
            "twin_of" => {
                // B3D-WP-14-14: accepted ONLY under corpus/twins/; 539 in a pinned bundle.
                if !src.is_downstream() {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "1:tag"));
                }
                if cols.len() != 2 {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "0:arity"));
                }
                let ask_id = cols[1];
                if !is_valid_id(ask_id) {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:twin_of"));
                }
                // B3D-WP-14-49: sorted strictly ascending without duplicates.
                if let Some(prev) = twin_of.last()
                    && prev.as_bytes() >= ask_id.as_bytes()
                {
                    return Err(ref_539(&pack_label, manifest_path, line_no, "2:twin_of"));
                }
                twin_of.push(ask_id.to_owned());
            }
            _ => {
                return Err(ref_539(&pack_label, manifest_path, line_no, "1:tag"));
            }
        }
    }

    let pack_label = current_pack(&pack_id);
    let Some(pack_id) = pack_id else {
        return Err(ref_539(&pack_label, manifest_path, 1, "1:pack_id"));
    };
    let Some(redistribution) = redistribution else {
        return Err(ref_539(&pack_id, manifest_path, 1, "1:redistribution"));
    };
    let Some(citation) = citation else {
        return Err(ref_539(&pack_id, manifest_path, 1, "1:citation"));
    };
    let Some(license) = license else {
        return Err(ref_539(&pack_id, manifest_path, 1, "1:license"));
    };
    if sources.is_empty() {
        return Err(ref_539(&pack_id, manifest_path, 1, "1:source"));
    }
    if src.is_downstream() && twin_of.is_empty() {
        return Err(ref_539(&pack_id, manifest_path, 1, "1:twin_of"));
    }

    Ok(ParsedManifest {
        version,
        pack_id,
        redistribution,
        citation,
        license,
        sources,
        twin_of,
        axis_kinds,
        axis_dst,
        property_kinds,
        property_dst,
        row_count: lines.len(),
    })
}

type PendingValidityAxis = (ExactQty, ExactQty, f64, f64, MeasUnit, String, AxisInfo);

/// Intermediate claim representation assembled before final `CardClaim` construction.
struct PendingClaim {
    claim_id: String,
    obs_ids: Vec<String>,
    property: String,
    kind: QuantityKind,
    value: CardValue,
    source_path: String,
    source_line: u32,
    source_digest: Digest32,
    validity_axes: BTreeMap<String, PendingValidityAxis>,
    uncertainty: Option<CardUncertainty>,
}

/// Pure byte-level parser for one `material-tsv-v1` pack (upstream pinned bundle or downstream twin).
pub fn parse_pack(
    manifest: &[u8],
    sources: &BTreeMap<String, Vec<u8>>,
    src: PackSource,
    conventions: &[CardConventionRow],
) -> Result<Pack, Refusal> {
    let typed_conventions = decode_conventions(conventions)?;
    let pm = parse_manifest(manifest, &src)?;
    let pack_id = pm.pack_id.clone();

    // Check bundle byte cap (256 MiB) and undeclared members (539).
    let mut bundle_bytes: usize = manifest.len();
    let declared_paths: BTreeSet<&str> = pm.sources.iter().map(|(_, p, _)| p.as_str()).collect();
    for (rel, bytes) in sources {
        if !declared_paths.contains(rel.as_str()) {
            return Err(ref_539(&pack_id, rel, 1, "1:undeclared_member"));
        }
        if bytes.len() > MAX_SOURCE_BYTES {
            return Err(ref_539(&pack_id, rel, 1, "0:source_cap"));
        }
        bundle_bytes = bundle_bytes.saturating_add(bytes.len());
        if bundle_bytes > MAX_BUNDLE_BYTES {
            return Err(ref_539(&pack_id, rel, 1, "0:bundle_cap"));
        }
    }

    let manifest_dir = src
        .manifest_path()
        .strip_suffix("/manifest.tsv")
        .unwrap_or("");

    let mut total_rows = pm.row_count;
    let mut total_knots: usize = 0;
    let mut observations: BTreeMap<String, ObservationRow> = BTreeMap::new();
    let mut claim_order: Vec<String> = Vec::new();
    let mut pending_claims: BTreeMap<String, PendingClaim> = BTreeMap::new();

    for (_src_id, rel_path, manifest_line) in &pm.sources {
        let Some(raw) = sources.get(rel_path) else {
            return Err(ref_539(
                &pack_id,
                src.manifest_path(),
                *manifest_line,
                "3:path",
            ));
        };
        let repo_path = if manifest_dir.is_empty() {
            rel_path.clone()
        } else {
            format!("{manifest_dir}/{rel_path}")
        };
        let source_digest = src.file_digest(&repo_path, raw);
        let lines = split_strict_lines(&pack_id, &repo_path, raw)?;
        total_rows = total_rows.saturating_add(lines.len());
        if total_rows > MAX_ROWS {
            return Err(ref_539(&pack_id, &repo_path, lines[0].0, "0:rows_cap"));
        }
        if lines[0].1 != "frankensim.matdb-source.v1" {
            return Err(ref_539(&pack_id, &repo_path, lines[0].0, "1:header"));
        }

        for &(line_no, line) in &lines[1..] {
            let cols: Vec<&str> = line.split('\t').collect();
            check_no_escapes(&pack_id, &repo_path, line_no, &cols)?;
            match cols[0] {
                "observation" => {
                    if cols.len() != 5 {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "0:arity"));
                    }
                    let obs_id = cols[1];
                    if !is_valid_id(obs_id) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:obs_id"));
                    }
                    if observations.contains_key(obs_id) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:obs_id"));
                    }
                    if cols[2].trim().is_empty() {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "3:specimen"));
                    }
                    if cols[3].trim().is_empty() {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "4:method"));
                    }
                    if cols[4].trim().is_empty() {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "5:caveats"));
                    }
                    observations.insert(
                        obs_id.to_owned(),
                        ObservationRow {
                            id: obs_id.to_owned(),
                            specimen: cols[2].to_owned(),
                            method: cols[3].to_owned(),
                            caveats: cols[4].to_owned(),
                            line: line_no,
                        },
                    );
                }
                "scalar" => {
                    if cols.len() != 7 {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "0:arity"));
                    }
                    let (claim_id, obs_csv, prop, val_raw, unit_raw, interp) =
                        (cols[1], cols[2], cols[3], cols[4], cols[5], cols[6]);
                    // 1. Grammar checks (539) BEFORE spatial check (538).
                    if !is_valid_id(claim_id) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:claim_id"));
                    }
                    if pending_claims.contains_key(claim_id) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:claim_id"));
                    }
                    let obs_ids = parse_obs_refs(&pack_id, &repo_path, line_no, obs_csv, &observations)?;
                    if prop.is_empty() || prop.len() > MAX_ID_BYTES {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "4:property"));
                    }
                    let val = parse_strict_f64(val_raw)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "5:value"))?;
                    let u = lookup_unit(unit_raw)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "6:unit"))?;
                    let si = scale_si(val, u)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "5:value"))?;
                    if interp != "constant" {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "7:interpolation"));
                    }
                    // 2. Spatial key check (538).
                    if let Some(sp) = is_spatial_key(prop) {
                        return Err(ref_538(&pack_id, &repo_path, line_no, "4:property", &sp));
                    }
                    if !is_valid_id(prop) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "4:property"));
                    }
                    // 3. Property & dimension dispatch (539).
                    let pinfo = lookup_property_info(prop, &pm.property_dst)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "4:property"))?;
                    if u.kind != pinfo.kind {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "6:unit"));
                    }
                    if pinfo.cv_unit_one_only && unit_raw != "1" {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "6:unit"));
                    }
                    claim_order.push(claim_id.to_owned());
                    pending_claims.insert(
                        claim_id.to_owned(),
                        PendingClaim {
                            claim_id: claim_id.to_owned(),
                            obs_ids,
                            property: prop.to_owned(),
                            kind: pinfo.kind,
                            value: CardValue::Scalar(MaterialQty {
                                si,
                                unit: u.unit,
                                source_unit: unit_raw.to_owned(),
                            }),
                            source_path: repo_path.clone(),
                            source_line: line_no,
                            source_digest,
                            validity_axes: BTreeMap::new(),
                            uncertainty: None,
                        },
                    );
                }
                "curve" => {
                    if cols.len() != 9 {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "0:arity"));
                    }
                    let (claim_id, obs_csv, prop, axis, x_unit_raw, y_unit_raw, pts_raw, interp) = (
                        cols[1], cols[2], cols[3], cols[4], cols[5], cols[6], cols[7], cols[8],
                    );
                    // 1. Grammar checks (539) BEFORE spatial check (538).
                    if !is_valid_id(claim_id) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:claim_id"));
                    }
                    if pending_claims.contains_key(claim_id) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:claim_id"));
                    }
                    let obs_ids = parse_obs_refs(&pack_id, &repo_path, line_no, obs_csv, &observations)?;
                    if prop.is_empty() || prop.len() > MAX_ID_BYTES {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "4:property"));
                    }
                    if axis.is_empty() || axis.len() > MAX_ID_BYTES {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "5:axis"));
                    }
                    let xu = lookup_unit(x_unit_raw)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "6:x_unit"))?;
                    let yu = lookup_unit(y_unit_raw)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "7:y_unit"))?;
                    let linear = match interp {
                        "linear" => true,
                        "constant" => false,
                        _ => return Err(ref_539(&pack_id, &repo_path, line_no, "9:interpolation")),
                    };
                    let mut points = Vec::new();
                    let mut prev_x: Option<f64> = None;
                    for pair in pts_raw.split(',') {
                        let Some((xs, ys)) = pair.split_once(':') else {
                            return Err(ref_539(&pack_id, &repo_path, line_no, "8:points"));
                        };
                        let xv = parse_strict_f64(xs)
                            .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "8:points"))?;
                        let yv = parse_strict_f64(ys)
                            .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "8:points"))?;
                        let xsi = scale_si(xv, xu)
                            .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "8:points"))?;
                        let ysi = scale_si(yv, yu)
                            .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "8:points"))?;
                        if let Some(px) = prev_x
                            && xsi <= px
                        {
                            return Err(ref_539(&pack_id, &repo_path, line_no, "8:points"));
                        }
                        prev_x = Some(xsi);
                        points.push((
                            MaterialQty {
                                si: xsi,
                                unit: xu.unit,
                                source_unit: x_unit_raw.to_owned(),
                            },
                            MaterialQty {
                                si: ysi,
                                unit: yu.unit,
                                source_unit: y_unit_raw.to_owned(),
                            },
                        ));
                        total_knots = total_knots.saturating_add(1);
                        if total_knots > MAX_KNOTS {
                            return Err(ref_539(&pack_id, &repo_path, line_no, "8:knots_cap"));
                        }
                    }
                    if points.len() < 2 {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "8:points"));
                    }
                    // 2. Spatial checks (538).
                    if let Some(sp) = is_spatial_key(prop) {
                        return Err(ref_538(&pack_id, &repo_path, line_no, "4:property", &sp));
                    }
                    if let Some(sp) = is_spatial_key(axis) {
                        return Err(ref_538(&pack_id, &repo_path, line_no, "5:axis", &sp));
                    }
                    if !is_valid_id(prop) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "4:property"));
                    }
                    if !is_valid_id(axis) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "5:axis"));
                    }
                    // 3. Property & axis dispatch (539).
                    let pinfo = lookup_property_info(prop, &pm.property_dst)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "4:property"))?;
                    let ainfo = lookup_axis_info(axis, &pm.axis_dst)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "5:axis"))?;
                    if xu.kind != ainfo.kind {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "6:x_unit"));
                    }
                    if yu.kind != pinfo.kind {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "7:y_unit"));
                    }
                    claim_order.push(claim_id.to_owned());
                    pending_claims.insert(
                        claim_id.to_owned(),
                        PendingClaim {
                            claim_id: claim_id.to_owned(),
                            obs_ids,
                            property: prop.to_owned(),
                            kind: pinfo.kind,
                            value: CardValue::Curve {
                                axis: axis.to_owned(),
                                points,
                                linear,
                            },
                            source_path: repo_path.clone(),
                            source_line: line_no,
                            source_digest,
                            validity_axes: BTreeMap::new(),
                            uncertainty: None,
                        },
                    );
                }
                "validity" => {
                    if cols.len() != 6 {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "0:arity"));
                    }
                    let (claim_id, axis, lo_raw, hi_raw, unit_raw) =
                        (cols[1], cols[2], cols[3], cols[4], cols[5]);
                    // 1. Grammar checks (539) BEFORE spatial check (538).
                    if !is_valid_id(claim_id) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:claim_id"));
                    }
                    if axis.is_empty() || axis.len() > MAX_ID_BYTES {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "3:axis"));
                    }
                    let lo_d = parse_strict_decimal(lo_raw)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "4:lower"))?;
                    let hi_d = parse_strict_decimal(hi_raw)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "5:upper"))?;
                    let u = lookup_unit(unit_raw)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "6:unit"))?;
                    let lo_si = scale_si(lo_d.value, u)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "4:lower"))?;
                    let hi_si = scale_si(hi_d.value, u)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "5:upper"))?;
                    if lo_si > hi_si {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "4:lower"));
                    }
                    let lo_exact = decimal_to_exact_qty(lo_d, u)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "4:lower"))?;
                    let hi_exact = decimal_to_exact_qty(hi_d, u)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "5:upper"))?;
                    // 2. Spatial key check (538).
                    if let Some(sp) = is_spatial_key(axis) {
                        return Err(ref_538(&pack_id, &repo_path, line_no, "3:axis", &sp));
                    }
                    if !is_valid_id(axis) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "3:axis"));
                    }
                    // 3. Axis dispatch, integer selector rule, and claim binding (539).
                    let ainfo = lookup_axis_info(axis, &pm.axis_dst)
                        .ok_or_else(|| ref_539(&pack_id, &repo_path, line_no, "3:axis"))?;
                    if u.kind != ainfo.kind {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "6:unit"));
                    }
                    // B3D-WP-14-43: categorical selector axis requires integer values (unit 1).
                    if ainfo.is_integer_selector {
                        if unit_raw != "1" {
                            return Err(ref_539(&pack_id, &repo_path, line_no, "6:unit"));
                        }
                        if !lo_d.is_exact_integer {
                            return Err(ref_539(&pack_id, &repo_path, line_no, "4:lower"));
                        }
                        if !hi_d.is_exact_integer {
                            return Err(ref_539(&pack_id, &repo_path, line_no, "5:upper"));
                        }
                    }
                    let Some(claim) = pending_claims.get_mut(claim_id) else {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:claim_id"));
                    };
                    if claim.validity_axes.contains_key(axis) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "3:axis"));
                    }
                    claim.validity_axes.insert(
                        axis.to_owned(),
                        (
                            lo_exact,
                            hi_exact,
                            lo_si,
                            hi_si,
                            u.unit,
                            unit_raw.to_owned(),
                            ainfo,
                        ),
                    );
                }
                "uncertainty" => {
                    if cols.len() != 7 {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "0:arity"));
                    }
                    let (claim_id, kind, mag_raw, unit_raw, conf_raw, conf_unit_raw) =
                        (cols[1], cols[2], cols[3], cols[4], cols[5], cols[6]);
                    if !is_valid_id(claim_id) {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:claim_id"));
                    }
                    let Some(claim) = pending_claims.get_mut(claim_id) else {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:claim_id"));
                    };
                    if claim.uncertainty.is_some() {
                        return Err(ref_539(&pack_id, &repo_path, line_no, "2:claim_id"));
                    }
                    let parsed_unc = match kind {
                        "unstated" => {
                            if mag_raw != "-"
                                || unit_raw != "-"
                                || conf_raw != "-"
                                || conf_unit_raw != "-"
                            {
                                return Err(ref_539(
                                    &pack_id,
                                    &repo_path,
                                    line_no,
                                    "4:magnitude",
                                ));
                            }
                            CardUncertainty::Unstated
                        }
                        "absolute" => {
                            let mag_d = parse_strict_decimal(mag_raw).ok_or_else(|| {
                                ref_539(&pack_id, &repo_path, line_no, "4:magnitude")
                            })?;
                            if mag_d.value < 0.0 {
                                return Err(ref_539(
                                    &pack_id,
                                    &repo_path,
                                    line_no,
                                    "4:magnitude",
                                ));
                            }
                            let u = lookup_unit(unit_raw).ok_or_else(|| {
                                ref_539(&pack_id, &repo_path, line_no, "5:unit")
                            })?;
                            // Half-width must be in value dimension without affine offset (B3D-WP-14-18).
                            if u.kind != claim.kind {
                                return Err(ref_539(&pack_id, &repo_path, line_no, "5:unit"));
                            }
                            if pm
                                .property_kinds
                                .get(&claim.property)
                                .is_some_and(|k| k == "absolute-temperature")
                            {
                                return Err(ref_539(&pack_id, &repo_path, line_no, "5:unit"));
                            }
                            let hw_si = scale_si(mag_d.value, u).ok_or_else(|| {
                                ref_539(&pack_id, &repo_path, line_no, "4:magnitude")
                            })?;
                            let conf_d = parse_strict_decimal(conf_raw).ok_or_else(|| {
                                ref_539(&pack_id, &repo_path, line_no, "6:confidence")
                            })?;
                            if conf_unit_raw != "1" {
                                return Err(ref_539(
                                    &pack_id,
                                    &repo_path,
                                    line_no,
                                    "7:confidence_unit",
                                ));
                            }
                            if !(conf_d.value > 0.0 && conf_d.value < 1.0) {
                                return Err(ref_539(
                                    &pack_id,
                                    &repo_path,
                                    line_no,
                                    "6:confidence",
                                ));
                            }
                            CardUncertainty::Absolute {
                                half_width: MaterialQty {
                                    si: hw_si,
                                    unit: u.unit,
                                    source_unit: unit_raw.to_owned(),
                                },
                                confidence: conf_d.value,
                            }
                        }
                        "relative" => {
                            let mag_d = parse_strict_decimal(mag_raw).ok_or_else(|| {
                                ref_539(&pack_id, &repo_path, line_no, "4:magnitude")
                            })?;
                            if unit_raw != "1" {
                                return Err(ref_539(&pack_id, &repo_path, line_no, "5:unit"));
                            }
                            if !(mag_d.value > 0.0 && mag_d.value < 1.0) {
                                return Err(ref_539(
                                    &pack_id,
                                    &repo_path,
                                    line_no,
                                    "4:magnitude",
                                ));
                            }
                            let conf_d = parse_strict_decimal(conf_raw).ok_or_else(|| {
                                ref_539(&pack_id, &repo_path, line_no, "6:confidence")
                            })?;
                            if conf_unit_raw != "1" {
                                return Err(ref_539(
                                    &pack_id,
                                    &repo_path,
                                    line_no,
                                    "7:confidence_unit",
                                ));
                            }
                            if !(conf_d.value > 0.0 && conf_d.value < 1.0) {
                                return Err(ref_539(
                                    &pack_id,
                                    &repo_path,
                                    line_no,
                                    "6:confidence",
                                ));
                            }
                            CardUncertainty::Relative {
                                half_fraction: mag_d.value,
                                confidence: conf_d.value,
                            }
                        }
                        _ => {
                            return Err(ref_539(&pack_id, &repo_path, line_no, "3:kind"));
                        }
                    };
                    claim.uncertainty = Some(parsed_unc);
                }
                _ => {
                    return Err(ref_539(&pack_id, &repo_path, line_no, "1:tag"));
                }
            }
        }
    }

    // Build preliminary Pack shell so `basis_of` can inspect manifest kinds and pack_id.
    let shell_pack = Pack {
        pack_id: pack_id.clone(),
        manifest_version: pm.version,
        redistribution: pm.redistribution.clone(),
        citation: pm.citation.clone(),
        license: pm.license.clone(),
        twin_of: pm.twin_of.clone(),
        axis_kinds: pm.axis_kinds.clone(),
        property_kinds: pm.property_kinds.clone(),
        observations: observations.clone(),
        claims: Vec::new(),
        is_twin: src.is_downstream(),
    };

    let licence_tier = licence_tier_for(&pm.license, &pm.redistribution);
    let mut final_claims = Vec::with_capacity(claim_order.len());

    for cid in claim_order {
        let pending = pending_claims
            .remove(&cid)
            .expect("claim in claim_order exists");
        let Some(uncertainty) = pending.uncertainty else {
            return Err(ref_539(
                &pack_id,
                &pending.source_path,
                pending.source_line,
                "0:uncertainty",
            ));
        };

        let first_obs = observations
            .get(&pending.obs_ids[0])
            .expect("validated obs ref");
        let is_curve = matches!(pending.value, CardValue::Curve { .. });
        let class = classify_claim(is_curve, &first_obs.method);
        let colour = if src.is_downstream() {
            CardColour::Estimated
        } else {
            CardColour::Native
        };

        // Determine claim basis without failing on dimensional moisture properties outside law use;
        // explicit SG/moisture bases resolve immediately, while unmapped properties retain Dimensional
        // at parse time and refuse 531 when consumed through `basis_of` / law / card show.
        let claim_basis = match basis_of(&shell_pack, &pending.property, &typed_conventions) {
            Ok(b) => b,
            Err(_) => CardBasis::Dimensional,
        };

        // Build S0 `MeasurandId`, `QtySpec`, and `ValidityBox`.
        let method = MethodEditionId::new(format!("{pack_id}:{}", first_obs.id))
            .map_err(|_| ref_539(&pack_id, &pending.source_path, pending.source_line, "3:obs"))?;
        let measurand = MeasurandId::new(pending.kind, method.clone(), basis_tags_for(claim_basis))
            .map_err(|_| ref_539(&pack_id, &pending.source_path, pending.source_line, "4:property"))?;
        let value_unit = match &pending.value {
            CardValue::Scalar(q) => q.unit,
            CardValue::Curve { points, .. } => points[0].1.unit,
        };
        let qty_spec = QtySpec {
            unit: value_unit,
            bases: basis_tags_for(claim_basis),
            scale: None,
        };

        let mut vb_axes = Vec::with_capacity(pending.validity_axes.len());
        let mut validity_ranges = BTreeMap::new();
        let mut axis_bases = BTreeMap::new();
        for (axis_name, (lo_ex, hi_ex, lo_si, hi_si, unit, src_u, ainfo)) in pending.validity_axes {
            let ax_basis = match basis_of(&shell_pack, &axis_name, &typed_conventions) {
                Ok(b) => b,
                Err(_) => CardBasis::Dimensional,
            };
            let ax_method = MethodEditionId::new(format!("{pack_id}:{axis_name}")).map_err(|_| {
                ref_539(&pack_id, &pending.source_path, pending.source_line, "3:axis")
            })?;
            let ax_meas = MeasurandId::new(ainfo.kind, ax_method, basis_tags_for(ax_basis))
                .map_err(|_| {
                    ref_539(&pack_id, &pending.source_path, pending.source_line, "3:axis")
                })?;
            vb_axes.push((
                AxisKey::Measurand(ax_meas),
                AxisBound::Range {
                    lo: lo_ex,
                    hi: hi_ex,
                },
            ));
            validity_ranges.insert(axis_name.clone(), (lo_si, hi_si, unit, src_u));
            axis_bases.insert(axis_name, ax_basis);
        }
        let validity = ValidityBox::new(vb_axes).map_err(|_| {
            ref_539(&pack_id, &pending.source_path, pending.source_line, "3:validity")
        })?;

        // Build `CardSource` & `DocRef::Stored` provenance (B3D-WP-14-13 (4), B3D-WP-14-49).
        let (card_source, locator_str) = match &src {
            PackSource::Upstream { rev, .. } => (
                CardSource::Upstream {
                    path: pending.source_path.clone(),
                    rev: rev.clone(),
                    line: pending.source_line,
                },
                format!("card:{}@{}#L{}", pending.source_path, rev, pending.source_line),
            ),
            PackSource::Downstream { .. } => {
                let mentioned = extract_ask_ids(&first_obs.method);
                let claim_ask = if mentioned.is_empty() {
                    if pm.twin_of.len() == 1 {
                        pm.twin_of[0].clone()
                    } else {
                        return Err(ref_539(
                            &pack_id,
                            &pending.source_path,
                            first_obs.line,
                            "4:method",
                        ));
                    }
                } else {
                    for ask in &mentioned {
                        if !pm.twin_of.contains(ask) {
                            return Err(ref_539(
                                &pack_id,
                                &pending.source_path,
                                first_obs.line,
                                "4:method",
                            ));
                        }
                    }
                    mentioned[0].clone()
                };
                (
                    CardSource::Downstream {
                        card: pack_id.clone(),
                        twin_of: Some(claim_ask),
                    },
                    format!("card:{}#L{}", pending.source_path, pending.source_line),
                )
            }
        };

        let locator = Url::parse(&locator_str).map_err(|_| {
            ref_539(&pack_id, &pending.source_path, pending.source_line, "0:locator")
        })?;
        let doc_ref = DocRef::Stored {
            cas: pending.source_digest,
            locator,
            licence: licence_tier.clone(),
        };

        final_claims.push(CardClaim {
            claim_id: pending.claim_id,
            observation_ids: pending.obs_ids,
            property: pending.property,
            measurand,
            qty_spec,
            value: pending.value,
            basis: claim_basis,
            validity,
            validity_ranges,
            axis_bases,
            uncertainty,
            class,
            colour,
            doc_ref,
            source: card_source,
        });
    }

    Ok(Pack {
        pack_id,
        manifest_version: pm.version,
        redistribution: pm.redistribution,
        citation: pm.citation,
        license: pm.license,
        twin_of: pm.twin_of,
        axis_kinds: pm.axis_kinds,
        property_kinds: pm.property_kinds,
        observations,
        claims: final_claims,
        is_twin: src.is_downstream(),
    })
}

fn parse_obs_refs(
    pack_id: &str,
    repo_path: &str,
    line_no: u32,
    obs_csv: &str,
    observations: &BTreeMap<String, ObservationRow>,
) -> Result<Vec<String>, Refusal> {
    if obs_csv.is_empty() {
        return Err(ref_539(pack_id, repo_path, line_no, "3:obs_ids"));
    }
    let mut ids = Vec::new();
    for tok in obs_csv.split(',') {
        if !is_valid_id(tok) || !observations.contains_key(tok) {
            return Err(ref_539(pack_id, repo_path, line_no, "3:obs_ids"));
        }
        ids.push(tok.to_owned());
    }
    Ok(ids)
}

// --------------------------------------------------------------------------- Canonical corpus digest

/// Compute the deterministic P-8 corpus golden digest (`derive_key("FMT-CARDCORPUS-1")`)
/// over every pack, claim, SI value, basis, class (B3D-WP-14-61), colour, and source.
///
/// Must stay byte-identical across the M2 move to `fforest-cards` (BD-449, BD-781).
pub fn corpus_p8_digest(corpus: &CardCorpus) -> Result<Digest32, Refusal> {
    let mut pack_vals = Vec::with_capacity(corpus.packs.len());
    for pack in corpus.packs.values() {
        let mut claim_vals = Vec::with_capacity(pack.claims.len());
        for c in &pack.claims {
            let val_json = match &c.value {
                CardValue::Scalar(q) => obj([
                    ("kind", Value::str("scalar")),
                    ("si_bits", Value::str(format!("{:016x}", q.si.to_bits()))),
                    ("source_unit", Value::str(&q.source_unit)),
                    ("unit", Value::Int(i128::from(q.unit.0))),
                ]),
                CardValue::Curve {
                    axis,
                    points,
                    linear,
                } => obj([
                    ("axis", Value::str(axis)),
                    ("kind", Value::str("curve")),
                    ("linear", Value::Bool(*linear)),
                    (
                        "points",
                        Value::Array(
                            points
                                .iter()
                                .map(|(x, y)| {
                                    Value::Array(vec![
                                        Value::str(format!("{:016x}", x.si.to_bits())),
                                        Value::str(format!("{:016x}", y.si.to_bits())),
                                    ])
                                })
                                .collect(),
                        ),
                    ),
                ]),
            };
            let src_json = match &c.source {
                CardSource::Upstream { path, rev, line } => obj([
                    ("kind", Value::str("upstream")),
                    ("line", Value::Int(i128::from(*line))),
                    ("path", Value::str(path)),
                    ("rev", Value::str(rev)),
                ]),
                CardSource::Downstream { card, twin_of } => obj([
                    ("card", Value::str(card)),
                    ("kind", Value::str("downstream")),
                    (
                        "twin_of",
                        twin_of
                            .as_deref()
                            .map_or(Value::Null, Value::str),
                    ),
                ]),
            };
            claim_vals.push(obj([
                ("basis", Value::str(basis_string(&c.basis))),
                ("claim_id", Value::str(&c.claim_id)),
                ("class", c.class.to_value()),
                ("colour", Value::str(c.colour.as_str())),
                ("method", Value::str(c.measurand.method.as_str())),
                ("property", Value::str(&c.property)),
                ("source", src_json),
                ("value", val_json),
            ]));
        }
        pack_vals.push(obj([
            ("claims", Value::Array(claim_vals)),
            ("pack_id", Value::str(&pack.pack_id)),
        ]));
    }
    let root = obj([
        ("fsim_rev", Value::str(&corpus.pin.fsim_rev)),
        ("packs", Value::Array(pack_vals)),
    ]);
    let bytes = canonical::encode(&root)?;
    Ok(Digest32::derive("FMT-CARDCORPUS-1", &bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::embedded_corpus;
    use fforest_core::card_conventions::load_card_conventions;
    use fforest_core::refusal::row as refusal_row;
    use fforest_core::units::UnitRegistry;

    fn load_embedded_corpus() -> CardCorpus {
        let pin = CardPin::from_p8(embedded_corpus::CARDPIN_JSON).expect("decode cardpin.json");
        let files = embedded_corpus::pinned_file_map();
        let convs = load_card_conventions(embedded_corpus::CARD_CONVENTIONS_TOML)
            .expect("load card_conventions.toml");
        read_pinned(&pin, &files, &convs).expect("read_pinned succeeds")
    }

    fn mini_pack(manifest: &str, props: &str, downstream: bool) -> Result<Pack, Refusal> {
        let mut sources = BTreeMap::new();
        sources.insert("properties.tsv".to_owned(), props.as_bytes().to_vec());
        let src = if downstream {
            PackSource::downstream(
                "test-pack-twin",
                "corpus/twins/test-pack-twin/manifest.tsv",
                BTreeMap::new(),
            )
        } else {
            PackSource::upstream(
                ACTIVE_FF_SIM_REV,
                "data/matdb/seed-v1/test-pack-fpl-gtr282/manifest.tsv",
                BTreeMap::new(),
            )
        };
        parse_pack(manifest.as_bytes(), &sources, src, &[])
    }

    #[test]
    fn parses_all_36_bundles_zero_errors() {
        let corpus = load_embedded_corpus();
        assert_eq!(corpus.packs.len(), 36);
        assert!(corpus.packs.contains_key("spruce-sitka-fpl-gtr282"));
        assert!(corpus.packs.contains_key("pine-loblolly-fpl-gtr282"));
        assert!(corpus.packs.contains_key("sapele-fpl-gtr190"));
        assert!(corpus.packs.contains_key("teak-fpl-gtr190"));
        assert!(
            corpus
                .packs
                .contains_key("wood-emc-hailwood-horrobin-fpl-gtr282")
        );
    }

    #[test]
    fn property_set_is_exactly_57() {
        let corpus = load_embedded_corpus();
        let mut props = BTreeSet::new();
        for pack in corpus.packs.values() {
            for c in &pack.claims {
                props.insert(c.property.clone());
            }
        }
        assert_eq!(props.len(), 57, "observed properties: {props:?}");
    }

    #[test]
    fn axis_set_is_exactly_8() {
        let corpus = load_embedded_corpus();
        let mut axes = BTreeSet::new();
        for pack in corpus.packs.values() {
            for c in &pack.claims {
                if let CardValue::Curve { axis, .. } = &c.value {
                    axes.insert(axis.clone());
                }
                for ax in c.validity_ranges.keys() {
                    axes.insert(ax.clone());
                }
            }
        }
        assert_eq!(axes.len(), 8, "observed axes: {axes:?}");
    }

    #[test]
    fn every_property_maps_to_one_of_ten_dimensions() {
        let corpus = load_embedded_corpus();
        let allowed = [
            QuantityKind::Stress,
            QuantityKind::Density,
            QuantityKind::Force,
            QuantityKind::EnergyDensity,
            QuantityKind::SpecificHeat,
            QuantityKind::ThermalConductivity,
            QuantityKind::Temperature,
            QuantityKind::InvTemp,
            QuantityKind::InvTemp2,
            QuantityKind::Dimensionless,
        ];
        let mut seen_kinds = BTreeSet::new();
        for pack in corpus.packs.values() {
            for c in &pack.claims {
                assert!(allowed.contains(&c.measurand.kind));
                seen_kinds.insert(c.measurand.kind);
                for (k, _) in c.validity.axes() {
                    if let AxisKey::Measurand(m) = k {
                        assert!(allowed.contains(&m.kind));
                        seen_kinds.insert(m.kind);
                    }
                }
            }
        }
        assert_eq!(seen_kinds.len(), 10, "seen kinds: {seen_kinds:?}");
    }

    #[test]
    fn v1_and_v3_manifests_both_parse() {
        let corpus = load_embedded_corpus();
        let v1 = corpus
            .packs
            .values()
            .filter(|p| p.manifest_version == 1)
            .count();
        let v3 = corpus
            .packs
            .values()
            .filter(|p| p.manifest_version == 3)
            .count();
        assert_eq!((v1, v3), (3, 33));
    }

    #[test]
    fn crlf_and_lf_equal() {
        let m_lf = "frankensim.matdb-manifest.v1\npack_id\ttest-pack-fpl-gtr282\nredistribution\tpermitted\tUS Gov\ncitation\tFPL-GTR-282 Table 5-3a p. 5-7\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\n";
        let p_lf = "frankensim.matdb-source.v1\nobservation\to1\tclear\tFPL-GTR-282 Table 5-3a\t-\nscalar\tc1\to1\tmodulus_of_elasticity_bending\t10800\tMPa\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\nvalidity\tc1\tmoisture_content\t12\t12\t%\n";
        let m_crlf = m_lf.replace('\n', "\r\n");
        let p_crlf = p_lf.replace('\n', "\r\n");
        let a = mini_pack(m_lf, p_lf, false).unwrap();
        let b = mini_pack(&m_crlf, &p_crlf, false).unwrap();
        assert_eq!(a.claims.len(), b.claims.len());
        assert_eq!(a.claims[0].value, b.claims[0].value);
        assert_eq!(a.claims[0].validity, b.claims[0].validity);
    }

    #[test]
    fn unit_scaling_exact() {
        let corpus = load_embedded_corpus();
        let sitka = &corpus.packs["spruce-sitka-fpl-gtr282"];
        let moe = sitka.claim_by_property("modulus_of_elasticity_bending").unwrap();
        assert_eq!(
            moe.value,
            CardValue::Scalar(MaterialQty {
                si: 10_800.0e6,
                unit: UNIT_STRESS_PA,
                source_unit: "MPa".to_owned(),
            })
        );
        let mp = sitka
            .claim_by_property("moisture_law_intersection_moisture_content")
            .unwrap();
        assert_eq!(
            mp.value,
            CardValue::Scalar(MaterialQty {
                si: 0.27,
                unit: UNIT_DIMENSIONLESS,
                source_unit: "%".to_owned(),
            })
        );
        let teak = &corpus.packs["teak-fpl-gtr190"];
        let teak_moe = teak.claim_by_property("bending_modulus_of_elasticity").unwrap();
        assert_eq!(
            teak_moe.value,
            CardValue::Scalar(MaterialQty {
                si: 10.7e9,
                unit: UNIT_STRESS_PA,
                source_unit: "GPa".to_owned(),
            })
        );
        let work = teak.claim_by_property("work_to_maximum_load").unwrap();
        assert_eq!(
            work.value,
            CardValue::Scalar(MaterialQty {
                si: 83_000.0,
                unit: UNIT_ENERGY_DENSITY_J_M3,
                source_unit: "kJ/m3".to_owned(),
            })
        );
        let loblolly = &corpus.packs["pine-loblolly-fpl-gtr282"];
        let mor = loblolly.claim_by_property("bending_mor").unwrap();
        assert_eq!(
            mor.value,
            CardValue::Scalar(MaterialQty {
                si: 88_000_000.0,
                unit: UNIT_STRESS_PA,
                source_unit: "kPa".to_owned(),
            })
        );
        // `kg/m^3` and `kg/m3` produce the exact same MeasUnit and SI factor.
        assert_eq!(lookup_unit("kg/m^3").unwrap().unit, lookup_unit("kg/m3").unwrap().unit);
    }

    #[test]
    fn janka_is_force_not_pressure() {
        let corpus = load_embedded_corpus();
        let loblolly = &corpus.packs["pine-loblolly-fpl-gtr282"];
        let janka = loblolly.claim_by_property("side_hardness").unwrap();
        assert_eq!(janka.measurand.kind, QuantityKind::Force);
        assert_eq!(janka.qty_spec.unit, UNIT_FORCE_N);
    }

    #[test]
    fn curve_points_and_linear_flag() {
        let corpus = load_embedded_corpus();
        let sitka = &corpus.packs["spruce-sitka-fpl-gtr282"];
        let cp = sitka.claim_by_property("specific_heat_capacity").unwrap();
        match &cp.value {
            CardValue::Curve {
                axis,
                points,
                linear,
            } => {
                assert_eq!(axis, "temperature");
                assert!(*linear);
                assert_eq!(points.len(), 2);
                assert_eq!(points[0].0.si, 280.0);
                assert_eq!(points[1].0.si, 420.0);
            }
            other => panic!("expected curve, got {other:?}"),
        }
    }

    #[test]
    fn validity_box_one_bound_per_axis() {
        let corpus = load_embedded_corpus();
        let emc = &corpus.packs["wood-emc-hailwood-horrobin-fpl-gtr282"];
        for c in &emc.claims {
            assert_eq!(c.validity.axes().len(), 2);
            assert!(c.validity_ranges.contains_key("temperature"));
            assert!(c.validity_ranges.contains_key("relative_humidity"));
        }
    }

    #[test]
    fn upstream_source_path_rev_line() {
        let corpus = load_embedded_corpus();
        let sitka = &corpus.packs["spruce-sitka-fpl-gtr282"];
        let moe = sitka.claim_by_property("modulus_of_elasticity_bending").unwrap();
        assert_eq!(
            moe.source,
            CardSource::Upstream {
                path: "data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv".to_owned(),
                rev: ACTIVE_FF_SIM_REV.to_owned(),
                line: 49,
            }
        );
    }

    #[test]
    fn unstated_uncertainty_maps_to_unstated() {
        let corpus = load_embedded_corpus();
        for pack in corpus.packs.values() {
            for c in &pack.claims {
                assert_eq!(c.uncertainty, CardUncertainty::Unstated);
            }
        }
    }

    #[test]
    fn absolute_half_width_in_value_dimension() {
        let m_dim = "frankensim.matdb-manifest.v3\npack_id\ttest-pack-fpl-gtr282\nredistribution\tpermitted\tUS Gov\ncitation\tTable 1\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\nproperty\ttemperature\ttemperature\tdimensional\n";
        let p_dim = "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 1-1\t-\nscalar\tc1\to1\ttemperature\t300\tK\tconstant\nuncertainty\tc1\tabsolute\t0.5\tK\t0.95\t1\n";
        let pack = mini_pack(m_dim, p_dim, false).unwrap();
        assert_eq!(
            pack.claims[0].uncertainty,
            CardUncertainty::Absolute {
                half_width: MaterialQty {
                    si: 0.5,
                    unit: UNIT_TEMPERATURE_K,
                    source_unit: "K".to_owned(),
                },
                confidence: 0.95,
            }
        );
        // Percent half-width scales x0.01 on a Dimensionless claim.
        let p_pct = "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 1-1\t-\nscalar\tc1\to1\tvolumetric_shrinkage_green_to_ovendry\t12.3\t%\tconstant\nuncertainty\tc1\tabsolute\t1.5\t%\t0.95\t1\n";
        let pack_pct = mini_pack(m_dim, p_pct, false).unwrap();
        assert_eq!(
            pack_pct.claims[0].uncertainty,
            CardUncertainty::Absolute {
                half_width: MaterialQty {
                    si: 0.015,
                    unit: UNIT_DIMENSIONLESS,
                    source_unit: "%".to_owned(),
                },
                confidence: 0.95,
            }
        );
        // Mapping through `absolute-temperature` refuses 539 on absolute uncertainty (B3D-WP-14-18).
        let m_abs = m_dim.replace(
            "property\ttemperature\ttemperature\tdimensional",
            "property\ttemperature\ttemperature\tabsolute-temperature",
        );
        let err = mini_pack(&m_abs, p_dim, false).unwrap_err();
        assert_eq!(err.code(), REF_539);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn half_width_other_dimension_refuses_539() {
        let m = "frankensim.matdb-manifest.v1\npack_id\ttest-pack-fpl-gtr282\nredistribution\tpermitted\tUS Gov\ncitation\tTable 1\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\n";
        let p = "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 1-1\t-\nscalar\tc1\to1\tmodulus_of_elasticity_bending\t10800\tMPa\tconstant\nuncertainty\tc1\tabsolute\t1\t%\t0.95\t1\n";
        let err = mini_pack(m, p, false).unwrap_err();
        assert_eq!(err.code(), REF_539);
    }

    #[test]
    fn relative_and_confidence_in_open_unit_interval() {
        let m = "frankensim.matdb-manifest.v1\npack_id\ttest-pack-fpl-gtr282\nredistribution\tpermitted\tUS Gov\ncitation\tTable 1\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\n";
        let p = "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 1-1\t-\nscalar\tc1\to1\tmodulus_of_elasticity_bending\t10800\tMPa\tconstant\nuncertainty\tc1\trelative\t0.15\t1\t0.95\t1\n";
        let pack = mini_pack(m, p, false).unwrap();
        assert_eq!(
            pack.claims[0].uncertainty,
            CardUncertainty::Relative {
                half_fraction: 0.15,
                confidence: 0.95,
            }
        );
    }

    #[test]
    fn gtr190_basic_preserves_055() {
        let corpus = load_embedded_corpus();
        for name in ["sapele-fpl-gtr190", "teak-fpl-gtr190"] {
            let pack = &corpus.packs[name];
            let sg = pack.claim_by_property("specific_gravity_green_basis").unwrap();
            assert_eq!(sg.basis, CardBasis::Gravity(SgBasis::Basic));
            assert_eq!(
                sg.value,
                CardValue::Scalar(MaterialQty {
                    si: 0.55,
                    unit: UNIT_DIMENSIONLESS,
                    source_unit: "1".to_owned(),
                })
            );
        }
    }

    #[test]
    fn gtr282_sg_is_at_moisture_3_25_and_loblolly_sg_051() {
        let corpus = load_embedded_corpus();
        let loblolly = &corpus.packs["pine-loblolly-fpl-gtr282"];
        let sg = loblolly.claim_by_property("specific_gravity").unwrap();
        assert_eq!(
            sg.basis,
            CardBasis::Gravity(SgBasis::AtMoisture {
                mc: Ratio::from_parts(3, 25).unwrap()
            })
        );
        assert_eq!(basis_string(&sg.basis), "Gravity.AtMoisture.3/25");
        match &sg.value {
            CardValue::Scalar(q) => assert_eq!(q.si, 0.51),
            other => panic!("expected scalar, got {other:?}"),
        }
    }

    #[test]
    fn sitka_convention_round_trips_and_noncanonical_refuses_218() {
        for spelling in [
            "Dimensional",
            "Gravity.Basic",
            "Gravity.OvenDryVolume",
            "Gravity.AtMoisture.3/25",
            "Moisture.WetBasis",
            "Moisture.DryBasis",
        ] {
            let parsed = parse_basis(spelling).unwrap();
            assert_eq!(basis_string(&parsed), spelling);
        }
        let err = parse_basis("Gravity.AtMoisture.12/100").unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn missing_basis_refuses_531_and_moisture_dry_mass_explicit() {
        let corpus = load_embedded_corpus();
        let sitka = &corpus.packs["spruce-sitka-fpl-gtr282"];
        assert_eq!(
            basis_of(sitka, "moisture_content", &corpus.conventions).unwrap(),
            CardBasis::Moisture(MoistureBasis::DryBasis)
        );
        let err = basis_of(sitka, "moisture_content", &[]).unwrap_err();
        assert_eq!(err.code(), REF_531);
        assert_eq!(err.exit().0, 3);

        // Explicit `moisture-dry-mass` kind needs no convention row.
        let m = "frankensim.matdb-manifest.v3\npack_id\ttest-pack-fpl-gtr282\nredistribution\tpermitted\tUS Gov\ncitation\tTable 1\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\naxis\tmoisture_content\tmoisture_content\tmoisture-dry-mass\n";
        let p = "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 1-1\t-\nscalar\tc1\to1\tmodulus_of_elasticity_bending\t10800\tMPa\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\nvalidity\tc1\tmoisture_content\t12\t12\t%\n";
        let pack = mini_pack(m, p, false).unwrap();
        assert_eq!(
            basis_of(&pack, "moisture_content", &[]).unwrap(),
            CardBasis::Moisture(MoistureBasis::DryBasis)
        );
    }

    #[test]
    fn reader_verifies_pin_before_parse_and_cardpin_golden() {
        let pin = CardPin::from_p8(embedded_corpus::CARDPIN_JSON).expect("S0 CardPin decode");
        assert_eq!(pin.to_p8().unwrap(), embedded_corpus::CARDPIN_JSON);
        assert_eq!(pin.fsim_rev, ACTIVE_FF_SIM_REV);
        assert_eq!(pin.files.len(), 72);

        // Tamper one cached byte -> refuses 530 BEFORE any parse.
        let mut files = embedded_corpus::pinned_file_map();
        let first_key = files.keys().next().unwrap().clone();
        files.get_mut(&first_key).unwrap()[0] ^= 0xff;
        let err = read_pinned(&pin, &files, &[]).unwrap_err();
        assert_eq!(err.code(), REF_530);
        assert_eq!(err.exit().0, 6);

        // S0 CONTRACT.md lists CardPin and CardPinFile.
        assert!(embedded_corpus::CORE_CONTRACT_MD.contains("CardPin"));
        assert!(embedded_corpus::CORE_CONTRACT_MD.contains("CardPinFile"));
    }

    #[test]
    fn card_unit_rows_appended_and_decided_mappings() {
        let reg = UnitRegistry::parse(embedded_corpus::UNITS_TOML).expect("units.toml parses");
        for id in 22..=30 {
            let row = reg.row(MeasUnit(id)).expect("card unit row present");
            assert_eq!(row.si, Some(Ratio::ONE));
        }

        let corpus = load_embedded_corpus();
        let sitka = &corpus.packs["spruce-sitka-fpl-gtr282"];
        let moe = sitka.claim_by_property("modulus_of_elasticity_bending").unwrap();
        assert_eq!(
            moe.measurand.method.as_str(),
            "spruce-sitka-fpl-gtr282:wh-clear-wood"
        );
        match &moe.doc_ref {
            DocRef::Stored {
                cas,
                locator,
                licence,
            } => {
                let expected_cas = corpus
                    .pin
                    .files
                    .iter()
                    .find(|f| {
                        f.path == "data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv"
                    })
                    .unwrap()
                    .digest;
                assert_eq!(*cas, expected_cas);
                assert_eq!(
                    locator.as_str(),
                    format!(
                        "card:data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv@{}#L49",
                        ACTIVE_FF_SIM_REV
                    )
                );
                assert_eq!(*licence, LicenceTier::T1PublicDomain);
            }
            other => panic!("expected DocRef::Stored, got {other:?}"),
        }

        // B3D-WP-14-61 class rule: loblolly Table 5-3a scalars are Measured; curves & equation scalars are Derived.
        let loblolly = &corpus.packs["pine-loblolly-fpl-gtr282"];
        assert_eq!(
            loblolly.claim_by_property("bending_mor").unwrap().class,
            EvidenceClass::Measured
        );
        assert_eq!(
            loblolly
                .claim_by_property("specific_heat_capacity")
                .unwrap()
                .class,
            EvidenceClass::Derived
        );
        assert_eq!(classify_claim(false, "Table 4-3"), EvidenceClass::Measured);
        assert_eq!(
            classify_claim(false, "Table 4-3, Equation 4-5"),
            EvidenceClass::Derived
        );
        assert_eq!(
            classify_claim(false, "fitted to Table 4-3"),
            EvidenceClass::Derived
        );
        assert_eq!(classify_claim(true, "Table 4-3"), EvidenceClass::Derived);
    }

    #[test]
    fn cv_sd_selector_and_twin_of_rules() {
        let m = "frankensim.matdb-manifest.v3\npack_id\ttest-pack-fpl-gtr282\nredistribution\tpermitted\tUS Gov\ncitation\tTable 5-6\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\n";
        let p = "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 5-6\t-\nscalar\tc1\to1\tmodulus_of_elasticity_bending_cv\t0.22\t1\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\nscalar\tc2\to1\tmodulus_of_elasticity_bending_sd\t1500\tMPa\tconstant\nuncertainty\tc2\tunstated\t-\t-\t-\t-\n";
        let pack = mini_pack(m, p, false).unwrap();
        assert_eq!(pack.claims.len(), 2);

        // Mapping *_cv to uncertainty refuses 539.
        let m_bad = format!("{m}property\tmodulus_of_elasticity_bending_cv\tuncertainty\tdimensional\n");
        assert_eq!(mini_pack(&m_bad, p, false).unwrap_err().code(), REF_539);

        // Non-integer selector refuses 539.
        let p_sel = "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 5-6\t-\nscalar\tc1\to1\tmodulus_of_elasticity_bending\t10800\tMPa\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\nvalidity\tc1\tclear_specimen\t0.5\t1\t1\n";
        assert_eq!(mini_pack(m, p_sel, false).unwrap_err().code(), REF_539);

        // `twin_of` in a pinned upstream bundle refuses 539; under corpus/twins/ with sorted asks passes!
        let m_twin = "frankensim.matdb-manifest.v3\npack_id\ttest-pack-twin\nredistribution\tpermitted\tUS Gov\ncitation\tTable 5-3a\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\ntwin_of\tUA-FSIM-1\ntwin_of\tUA-FSIM-2\n";
        let p_twin = "frankensim.matdb-source.v1\nobservation\to1\tspec\tUA-FSIM-1: Table 5-3a\t-\nscalar\tc1\to1\tspecific_gravity_basic\t0.47\t1\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\nobservation\to2\tspec\tUA-FSIM-2: Table 1A\t-\nscalar\tc2\to2\tbark_specific_gravity_basic\t0.33\t1\tconstant\nuncertainty\tc2\tunstated\t-\t-\t-\t-\n";
        assert_eq!(mini_pack(m_twin, p_twin, false).unwrap_err().code(), REF_539);
        let twin = mini_pack(m_twin, p_twin, true).unwrap();
        assert_eq!(twin.claims[0].colour, CardColour::Estimated);
        assert_eq!(
            twin.claims[0].source,
            CardSource::Downstream {
                card: "test-pack-twin".to_owned(),
                twin_of: Some("UA-FSIM-1".to_owned()),
            }
        );
        assert_eq!(
            twin.claims[1].source,
            CardSource::Downstream {
                card: "test-pack-twin".to_owned(),
                twin_of: Some("UA-FSIM-2".to_owned()),
            }
        );
        // Unsorted twin_of refuses 539.
        let m_unsorted = m_twin.replace(
            "twin_of\tUA-FSIM-1\ntwin_of\tUA-FSIM-2",
            "twin_of\tUA-FSIM-2\ntwin_of\tUA-FSIM-1",
        );
        assert_eq!(mini_pack(&m_unsorted, p_twin, true).unwrap_err().code(), REF_539);
        // Observation naming unlisted ask refuses 539.
        let p_unlisted = p_twin.replace("UA-FSIM-2:", "UA-FSIM-9:");
        assert_eq!(mini_pack(m_twin, &p_unlisted, true).unwrap_err().code(), REF_539);
    }

    #[test]
    fn app_i_531_fields_complete() {
        let r = refusal_row(REF_531).expect("531 row present");
        assert_eq!(r.exit.0, 3);
        assert!(!r.retryable);
        assert_eq!(r.retry_after_s, None);
        assert_eq!(r.fix_cmd, None);
        assert!(!r.fix_hint.is_empty());
        assert_eq!(r.docs.as_str(), "robot-docs#FFOREST-REF-531");
    }

    #[test]
    fn unit_rescale_invariance_and_parse_print_parse() {
        let m = "frankensim.matdb-manifest.v1\npack_id\ttest-pack-fpl-gtr282\nredistribution\tpermitted\tUS Gov\ncitation\tTable 5-3a\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\n";
        for kpa in [1200u64, 5400, 9600, 49200, 88000, 123000] {
            let mpa = format!("{:.3}", (kpa as f64) / 1000.0);
            let p_kpa = format!(
                "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 5-3a\t-\nscalar\tc1\to1\tmodulus_of_elasticity_bending\t{kpa}\tkPa\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\n"
            );
            let p_mpa = format!(
                "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 5-3a\t-\nscalar\tc1\to1\tmodulus_of_elasticity_bending\t{mpa}\tMPa\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\n"
            );
            let a = mini_pack(m, &p_kpa, false).unwrap();
            let b = mini_pack(m, &p_mpa, false).unwrap();
            let (CardValue::Scalar(qa), CardValue::Scalar(qb)) = (&a.claims[0].value, &b.claims[0].value) else {
                panic!("expected scalars");
            };
            assert!((qa.si - qb.si).abs() <= 1e-6 * qa.si.abs().max(1.0));
            // Print back & re-parse produces identical SI value.
            let printed = format!(
                "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 5-3a\t-\nscalar\tc1\to1\t{}\t{}\tPa\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\n",
                a.claims[0].property, qa.si
            );
            let reparsed = mini_pack(m, &printed, false).unwrap();
            let CardValue::Scalar(qc) = &reparsed.claims[0].value else {
                panic!("expected scalar");
            };
            assert_eq!(qc.si.to_bits(), qa.si.to_bits());
        }
    }

    #[test]
    fn reader_corpus_digest_golden() {
        let corpus = load_embedded_corpus();
        let d1 = corpus_p8_digest(&corpus).unwrap();
        let d2 = corpus_p8_digest(&load_embedded_corpus()).unwrap();
        assert_eq!(d1, d2, "corpus golden digest must be deterministic");
        assert_ne!(d1, Digest32([0; 32]));
    }
}
