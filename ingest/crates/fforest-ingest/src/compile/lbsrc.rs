//! `FMT-LBSRC-1` compile-sources manifest parser, canonical formatter, and corpus/policy
//! validator (`BD-130`, §13.7 H.2 fence, `B3D-WP-04-15`, `-33`, `-37`, `-39`, `-65`, `-69`, `-71`,
//! `-95`, `-99`, `-104`, `B3D-WP-15b-14`, `B3D-FINAL-04`).
//!
//! Strict refusal mapping:
//! - Syntax outside the §30.6 TOML subset (inline tables, multiline strings, date literals,
//!   `inf`/`nan`, quoted keys, `_` digit separators, non-decimal integers, leading `+`, duplicate
//!   keys/tables, invalid UTF-8) → `FFOREST-REF-527` (exit `8`).
//! - `dem` `vertical_ref.{datum,units,epoch}` differing from `[grid.vertical_ref]` →
//!   `FFOREST-REF-157` (exit `3`).
//! - Corpus root mismatch, source absent from `corpus`, or mismatched `sha256`, `tier`, or vintage
//!   → `FFOREST-REF-258` (exit `8`).
//! - Any other schema/semantic violation (including `sim_assumed_fvs_sn_eco_unit` or `seed_domain`
//!   when `synthetic = false`, `MaxOpening` keys in `[[edition]]`, `crs`/`resampling` keys in
//!   `[[source]]`, float `vertical_rmse_mm`, unknown keys, or MVC-0 lidar/CHM/1 m DEM inputs) →
//!   `FFOREST-REF-218` (exit `8`).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::str::FromStr;

use fforest_core::data_contract::{
    DataSourceRecord, FvsSnEcoUnit, LicenceTierKey, MvcTier, ValidationCorpusManifest,
};
use fforest_core::ids::{CellId, Digest32, MarketNodeId, Sha256, TileId};
use fforest_core::refusal::{REF_157, REF_218, REF_258, REF_527, Refusal, RefusalCode};
use fforest_core::registry::{self, Table as TomlTable, Value as TomlValue};
use fforest_core::time::{ForestTime, SeasonMask};
use fforest_core::units::RuleEditionId;
use fforest_landbase::{
    CrsCode, KindTag, LocalMetricSpec, RoadClass, SourceRole, TopologyEdition, VerticalRef,
    Vintage, sim_eco_default,
};

use crate::compile::corpus::is_chm_or_lidar_source;

/// BLAKE3 `derive_key` domain for `FMT-LBSRC-1` compile-sources manifests.
pub const FMT_LBSRC1_DOMAIN: &str = "FMT-LBSRC-1";

fn ref_at(code: RefusalCode, where_: &str) -> Refusal {
    Refusal::at(code, where_).expect("owned refusal code with valid locator")
}

fn loc_seg(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-') {
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "item".to_owned()
    } else {
        trimmed.chars().take(48).collect()
    }
}

fn ref218(detail: &str) -> Refusal {
    ref_at(REF_218, &format!("lbsrc.{}", detail))
}

fn ref258(detail: &str) -> Refusal {
    ref_at(REF_258, &format!("lbsrc.{}", detail))
}

fn ref157(detail: &str) -> Refusal {
    ref_at(REF_157, &format!("lbsrc.{}", detail))
}

fn trimmed_nonempty(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && !s.chars().any(char::is_control)
}

fn is_lower_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn check_allowed_keys(table: &TomlTable, ctx: &str, allowed: &[&str]) -> Result<(), Refusal> {
    let mut seen = BTreeSet::new();
    for (k, _) in &table.entries {
        if !allowed.contains(&k.as_str()) {
            return Err(ref218(&format!("{ctx}.unknown_key.{}", loc_seg(k))));
        }
        if !seen.insert(k.as_str()) {
            return Err(ref218(&format!("{ctx}.duplicate_key.{}", loc_seg(k))));
        }
    }
    Ok(())
}

fn req_str<'a>(table: &'a TomlTable, ctx: &str, key: &str) -> Result<&'a str, Refusal> {
    match table.get(key) {
        Some(TomlValue::Str(s)) if trimmed_nonempty(s) => Ok(s.as_str()),
        Some(_) => Err(ref218(&format!("{ctx}.invalid.{}", loc_seg(key)))),
        None => Err(ref218(&format!("{ctx}.missing.{}", loc_seg(key)))),
    }
}

fn opt_str<'a>(table: &'a TomlTable, ctx: &str, key: &str) -> Result<Option<&'a str>, Refusal> {
    match table.get(key) {
        None => Ok(None),
        Some(TomlValue::Str(s)) if trimmed_nonempty(s) => Ok(Some(s.as_str())),
        Some(_) => Err(ref218(&format!("{ctx}.invalid.{}", loc_seg(key)))),
    }
}

fn req_bool(table: &TomlTable, ctx: &str, key: &str) -> Result<bool, Refusal> {
    match table.get(key) {
        Some(TomlValue::Bool(b)) => Ok(*b),
        Some(_) => Err(ref218(&format!("{ctx}.invalid.{}", loc_seg(key)))),
        None => Err(ref218(&format!("{ctx}.missing.{}", loc_seg(key)))),
    }
}

fn opt_bool(table: &TomlTable, ctx: &str, key: &str, default: bool) -> Result<bool, Refusal> {
    match table.get(key) {
        None => Ok(default),
        Some(TomlValue::Bool(b)) => Ok(*b),
        Some(_) => Err(ref218(&format!("{ctx}.invalid.{}", loc_seg(key)))),
    }
}

fn req_i64(table: &TomlTable, ctx: &str, key: &str) -> Result<i64, Refusal> {
    match table.get(key) {
        Some(TomlValue::Int(v)) => Ok(*v),
        Some(_) => Err(ref218(&format!("{ctx}.invalid.{}", loc_seg(key)))),
        None => Err(ref218(&format!("{ctx}.missing.{}", loc_seg(key)))),
    }
}

fn req_u16(table: &TomlTable, ctx: &str, key: &str) -> Result<u16, Refusal> {
    let v = req_i64(table, ctx, key)?;
    u16::try_from(v).map_err(|_| ref218(&format!("{ctx}.range.{}", loc_seg(key))))
}

fn opt_u16(table: &TomlTable, ctx: &str, key: &str) -> Result<Option<u16>, Refusal> {
    match table.get(key) {
        None => Ok(None),
        Some(TomlValue::Int(v)) => u16::try_from(*v)
            .map(Some)
            .map_err(|_| ref218(&format!("{ctx}.range.{}", loc_seg(key)))),
        Some(_) => Err(ref218(&format!("{ctx}.invalid.{}", loc_seg(key)))),
    }
}

fn req_u32(table: &TomlTable, ctx: &str, key: &str) -> Result<u32, Refusal> {
    let v = req_i64(table, ctx, key)?;
    u32::try_from(v).map_err(|_| ref218(&format!("{ctx}.range.{}", loc_seg(key))))
}

fn opt_u32(table: &TomlTable, ctx: &str, key: &str) -> Result<Option<u32>, Refusal> {
    match table.get(key) {
        None => Ok(None),
        Some(TomlValue::Int(v)) => u32::try_from(*v)
            .map(Some)
            .map_err(|_| ref218(&format!("{ctx}.range.{}", loc_seg(key)))),
        Some(_) => Err(ref218(&format!("{ctx}.invalid.{}", loc_seg(key)))),
    }
}

fn req_u64(table: &TomlTable, ctx: &str, key: &str) -> Result<u64, Refusal> {
    let v = req_i64(table, ctx, key)?;
    u64::try_from(v).map_err(|_| ref218(&format!("{ctx}.range.{}", loc_seg(key))))
}

fn req_table<'a>(table: &'a TomlTable, ctx: &str, key: &str) -> Result<&'a TomlTable, Refusal> {
    match table.get(key) {
        Some(TomlValue::Table(t)) => Ok(t),
        Some(_) => Err(ref218(&format!("{ctx}.invalid.{}", loc_seg(key)))),
        None => Err(ref218(&format!("{ctx}.missing.{}", loc_seg(key)))),
    }
}

fn opt_array_of_tables<'a>(
    table: &'a TomlTable,
    ctx: &str,
    key: &str,
) -> Result<Vec<&'a TomlTable>, Refusal> {
    let Some(val) = table.get(key) else {
        return Ok(Vec::new());
    };
    let TomlValue::Array(items) = val else {
        return Err(ref218(&format!("{ctx}.invalid.{}", loc_seg(key))));
    };
    let mut out = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let TomlValue::Table(t) = item else {
            return Err(ref218(&format!("{ctx}.{}.row_{idx}.not_table", loc_seg(key))));
        };
        out.push(t);
    }
    Ok(out)
}

fn parse_tier_key(raw: &str, ctx: &str) -> Result<LicenceTierKey, Refusal> {
    match raw {
        "T1" => Ok(LicenceTierKey::T1),
        "T2" => Ok(LicenceTierKey::T2),
        "T3" => Ok(LicenceTierKey::T3),
        "T4" => Ok(LicenceTierKey::T4),
        _ => Err(ref218(&format!("{ctx}.invalid_tier"))),
    }
}

/// Canonical string token for a [`LicenceTierKey`].
pub const fn tier_key_str(key: LicenceTierKey) -> &'static str {
    match key {
        LicenceTierKey::T1 => "T1",
        LicenceTierKey::T2 => "T2",
        LicenceTierKey::T3 => "T3",
        LicenceTierKey::T4 => "T4",
    }
}

fn parse_kind_tag(raw: &str, ctx: &str) -> Result<KindTag, Refusal> {
    match raw {
        "VerifiedClearcut" => Ok(KindTag::VerifiedClearcut),
        "VerifiedPartialCut" => Ok(KindTag::VerifiedPartialCut),
        "VerifiedSalvage" => Ok(KindTag::VerifiedSalvage),
        "NaturalDisturbance" => Ok(KindTag::NaturalDisturbance),
        "LcmsFastLossInferred" => Ok(KindTag::LcmsFastLossInferred),
        "LandfireDisturbanceInferred" => Ok(KindTag::LandfireDisturbanceInferred),
        _ => Err(ref218(&format!("{ctx}.invalid_counted_kind"))),
    }
}

fn kind_tag_str(tag: KindTag) -> &'static str {
    match tag {
        KindTag::VerifiedClearcut => "VerifiedClearcut",
        KindTag::VerifiedPartialCut => "VerifiedPartialCut",
        KindTag::VerifiedSalvage => "VerifiedSalvage",
        KindTag::NaturalDisturbance => "NaturalDisturbance",
        KindTag::LcmsFastLossInferred => "LcmsFastLossInferred",
        KindTag::LandfireDisturbanceInferred => "LandfireDisturbanceInferred",
    }
}

/// All 12 §13.7 H.2 `FMT-LBSRC-1` `[[source]].role` values.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum LbsrcRole {
    Stand,
    Parcel,
    Smz,
    Soil,
    Road,
    Hydro,
    OpeningOwner,
    OpeningHarvestNotice,
    OpeningLcms,
    OpeningLandfire,
    Dem,
    Eco,
}

impl LbsrcRole {
    /// Canonical lowercase role token in `FMT-LBSRC-1`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stand => "stand",
            Self::Parcel => "parcel",
            Self::Smz => "smz",
            Self::Soil => "soil",
            Self::Road => "road",
            Self::Hydro => "hydro",
            Self::OpeningOwner => "opening_owner",
            Self::OpeningHarvestNotice => "opening_harvest_notice",
            Self::OpeningLcms => "opening_lcms",
            Self::OpeningLandfire => "opening_landfire",
            Self::Dem => "dem",
            Self::Eco => "eco",
        }
    }

    /// Parse a canonical role string.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "stand" => Some(Self::Stand),
            "parcel" => Some(Self::Parcel),
            "smz" => Some(Self::Smz),
            "soil" => Some(Self::Soil),
            "road" => Some(Self::Road),
            "hydro" => Some(Self::Hydro),
            "opening_owner" => Some(Self::OpeningOwner),
            "opening_harvest_notice" => Some(Self::OpeningHarvestNotice),
            "opening_lcms" => Some(Self::OpeningLcms),
            "opening_landfire" => Some(Self::OpeningLandfire),
            "dem" => Some(Self::Dem),
            "eco" => Some(Self::Eco),
            _ => None,
        }
    }

    /// True iff this role supplies spatial/raster geometry requiring a `TransformReceipt`
    /// (`B3D-WP-04-64`). Every `FMT-LBSRC-1` role carries geometry or gridded support.
    pub const fn is_geometry_bearing(self) -> bool {
        true
    }

    /// Map opening-history roles to `fforest_landbase::SourceRole` (`BD-127`, `INV-LB-10`).
    pub const fn opening_source_role(self) -> Option<SourceRole> {
        match self {
            Self::OpeningOwner => Some(SourceRole::OpeningOwner),
            Self::OpeningHarvestNotice => Some(SourceRole::OpeningHarvestNotice),
            Self::OpeningLcms => Some(SourceRole::OpeningLcms),
            Self::OpeningLandfire => Some(SourceRole::OpeningLandfire),
            _ => None,
        }
    }
}

/// `[grid]` and `[grid.vertical_ref]` section of `FMT-LBSRC-1`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LbsrcGrid {
    pub crs: CrsCode,
    pub cell_m: u16,
    pub tile_cells: u32,
    pub grid_origin_mm: [i64; 2],
    pub terrain_subgrid_m: Option<u16>,
    pub vertical_ref: VerticalRef,
}

/// One `[[source]]` entry in `FMT-LBSRC-1`, stored in file order (`B3D-WP-04-15`, `-99`, `-104`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LbsrcSource {
    pub source_id: String,
    pub sha256: Sha256,
    pub tier: LicenceTierKey,
    pub vintage: Vintage,
    pub role: LbsrcRole,
    pub off_property: bool,
    pub drop_zm: bool,
    /// DEM sources only: published vertical RMSE in integer mm, rounded up (`B3D-WP-04-69`).
    pub vertical_rmse_mm: Option<u32>,
    /// Optional published horizontal positional accuracy in integer mm, rounded up (`B3D-WP-04-104`).
    pub positional_accuracy_mm: Option<u32>,
    /// DEM sources only: must match `[grid.vertical_ref]`, else `FFOREST-REF-157`.
    pub vertical_ref: Option<VerticalRef>,
}

/// One `[[road_class]]` mapping rule in `FMT-LBSRC-1` (`B3D-WP-04-71`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoadClassRule {
    pub source_id: String,
    pub field: String,
    pub value: String,
    pub class: RoadClass,
    pub season: SeasonMask,
}

/// One `[[market_node]]` entry copied from `FMT-MILLU-1` (`B3D-WP-04-37`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LbsrcMarketNode {
    pub id: MarketNodeId,
    pub haul_cell: CellId,
}

/// Parsed `FMT-LBSRC-1` compile-sources manifest (`BD-130`, §13.7 H.2 fence).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Lbsrc {
    pub version: u32,
    pub corpus: Digest32,
    pub synthetic: bool,
    pub horizon_start: ForestTime,
    pub sim_assumed_fvs_sn_eco_unit: Option<FvsSnEcoUnit>,
    pub seed_domain: Option<String>,
    pub grid: LbsrcGrid,
    /// `[segmentation_mm, snapping_mm, projection_ppm, access_mm]` (`B3D-FINAL-04`).
    pub tolerances: [u32; 4],
    /// Declared bounds on the computed `LocalMetricSpec` (`B3D-WP-04-69`).
    pub metric: LocalMetricSpec,
    /// Admitted inputs in file order.
    pub sources: Vec<LbsrcSource>,
    pub road_classes: Vec<RoadClassRule>,
    pub editions: Vec<TopologyEdition>,
    pub market_nodes: Vec<LbsrcMarketNode>,
}

impl Lbsrc {
    /// Keyed BLAKE3 digest `derive_key("FMT-LBSRC-1", raw_bytes)`.
    pub fn digest_bytes(bytes: &[u8]) -> Digest32 {
        Digest32::derive(FMT_LBSRC1_DOMAIN, bytes)
    }

    /// Keyed BLAKE3 digest over canonical formatted TOML bytes.
    pub fn canonical_digest(&self) -> Digest32 {
        Self::digest_bytes(format_lbsrc_toml(self).as_bytes())
    }

    /// Check that no `[[source]]` carries an MVC-0 banned 3DEP lidar, COPC, LAS/LAZ, CHM, or
    /// 1 m DEM source identifier (`ADR-DATA-07`, `FFOREST-REF-218`).
    pub fn validate_no_mvc0_lidar(&self) -> Result<(), Refusal> {
        for (idx, src) in self.sources.iter().enumerate() {
            if is_lidar_or_chm_source_id(&src.source_id) {
                return Err(ref218(&format!(
                    "source.row_{idx}.mvc0_forbids_lidar.{}",
                    loc_seg(&src.source_id)
                )));
            }
        }
        Ok(())
    }

    /// Validate that `self.corpus == *corpus_root` and every `[[source]]` is a member of `corpus`
    /// with identical `sha256`, `tier` (`LicenceTierKey`), and vintage (`FFOREST-REF-258`), and
    /// enforce the MVC-0 no-lidar/CHM/1 m DEM ban (`FFOREST-REF-218`) and no-T4 ban (`258`).
    pub fn validate_against_corpus(
        &self,
        corpus: &ValidationCorpusManifest,
        corpus_root: &Digest32,
    ) -> Result<(), Refusal> {
        if self.corpus != *corpus_root {
            return Err(ref258("corpus_root_mismatch"));
        }
        if corpus.tier == MvcTier::Mvc0Wedge {
            self.validate_no_mvc0_lidar()?;
        }
        for (idx, src) in self.sources.iter().enumerate() {
            let Some(member) = corpus
                .sources
                .iter()
                .find(|m| m.source_id == src.source_id)
            else {
                return Err(ref258(&format!(
                    "source.row_{idx}.not_in_corpus.{}",
                    loc_seg(&src.source_id)
                )));
            };
            if corpus.tier == MvcTier::Mvc0Wedge && is_chm_or_lidar_source(member) {
                return Err(ref218(&format!(
                    "source.row_{idx}.mvc0_forbids_lidar.{}",
                    loc_seg(&src.source_id)
                )));
            }
            if corpus.tier == MvcTier::Mvc0Wedge && src.tier == LicenceTierKey::T4 {
                return Err(ref258(&format!(
                    "source.row_{idx}.t4_forbidden_in_mvc0.{}",
                    loc_seg(&src.source_id)
                )));
            }
            if member.content_sha256 != src.sha256 {
                return Err(ref258(&format!(
                    "source.row_{idx}.sha256_mismatch.{}",
                    loc_seg(&src.source_id)
                )));
            }
            if member.licence.key() != src.tier {
                return Err(ref258(&format!(
                    "source.row_{idx}.tier_mismatch.{}",
                    loc_seg(&src.source_id)
                )));
            }
            if !vintage_matches_record(&member.vintage_tag, &src.vintage) {
                return Err(ref258(&format!(
                    "source.row_{idx}.vintage_mismatch.{}",
                    loc_seg(&src.source_id)
                )));
            }
        }
        Ok(())
    }

    /// Resolve a `DataSourceRecord` from `corpus` by exact `source_id`.
    pub fn corpus_member<'a>(
        corpus: &'a ValidationCorpusManifest,
        source_id: &str,
    ) -> Option<&'a DataSourceRecord> {
        corpus.sources.iter().find(|m| m.source_id == source_id)
    }
}

/// True iff `source_id` names a 3DEP lidar (COPC), LAS/LAZ, CHM, or 1 m DEM product.
pub fn is_lidar_or_chm_source_id(source_id: &str) -> bool {
    let lower = source_id.to_ascii_lowercase();
    let has_tok = lower
        .split(['.', '_', '-', '/', ' '])
        .any(|seg| matches!(seg, "lidar" | "copc" | "chm" | "las" | "laz"));
    let has_1m_dem = lower.contains("1m_dem")
        || lower.contains("dem_1m")
        || lower.contains("1m-dem")
        || lower.contains("dem-1m")
        || lower.contains("3dep.1m")
        || lower.contains("3dep_1m");
    has_tok || has_1m_dem
}

/// Exact vintage match between a `FMT-CORPUS-1` `DataSourceRecord.vintage_tag` and an
/// `FMT-LBSRC-1` `Vintage { year, edition }`. Changing either `year` or `edition` fails.
pub fn vintage_matches_record(vintage_tag: &str, vintage: &Vintage) -> bool {
    let y = vintage.year.to_string();
    if vintage_tag == format!("{y}-{}", vintage.edition)
        || vintage_tag == format!("{y}.{}", vintage.edition)
    {
        return true;
    }
    if vintage.edition == y && vintage_tag == y {
        return true;
    }
    let starts_with_year = vintage.edition.starts_with(&y)
        && vintage
            .edition
            .as_bytes()
            .get(y.len())
            .is_some_and(|b| matches!(b, b'-' | b'.' | b'_'));
    starts_with_year && vintage_tag == vintage.edition
}

/// Parse an `FMT-LBSRC-1` TOML document strictly under the §30.6 subset.
///
/// Syntax outside §30.6 TOML refuses `FFOREST-REF-527` (exit `8`); DEM vertical reference
/// mismatches against `[grid.vertical_ref]` refuse `FFOREST-REF-157` (exit `3`); all other
/// schema/semantic errors refuse `FFOREST-REF-218` (exit `8`).
pub fn parse_lbsrc_toml(bytes: &[u8]) -> Result<Lbsrc, Refusal> {
    let doc = registry::parse("FMT-LBSRC-1", bytes).map_err(|v| {
        ref_at(
            REF_527,
            &format!("lbsrc.line_{}.{}", v.line, loc_seg(v.construct.name())),
        )
    })?;
    let root = &doc.root;
    check_allowed_keys(
        root,
        "root",
        &[
            "version",
            "corpus",
            "synthetic",
            "horizon_start",
            "sim_assumed_fvs_sn_eco_unit",
            "seed_domain",
            "grid",
            "tolerances",
            "metric",
            "source",
            "road_class",
            "edition",
            "market_node",
        ],
    )?;

    let version = req_u32(root, "root", "version")?;
    if version != 1 {
        return Err(ref218("root.unsupported_version"));
    }
    let corpus_hex = req_str(root, "root", "corpus")?;
    if !is_lower_hex64(corpus_hex) {
        return Err(ref218("root.invalid_corpus_hex"));
    }
    let corpus = Digest32::from_hex_full(corpus_hex)
        .map_err(|_| ref218("root.invalid_corpus_digest"))?;
    let synthetic = req_bool(root, "root", "synthetic")?;
    let horizon_raw = req_str(root, "root", "horizon_start")?;
    let horizon_start = ForestTime::from_str(horizon_raw)
        .map_err(|_| ref218("root.invalid_horizon_start"))?;

    let sim_eco_raw = opt_str(root, "root", "sim_assumed_fvs_sn_eco_unit")?;
    let sim_assumed_fvs_sn_eco_unit = sim_eco_default(sim_eco_raw, synthetic)?.map(|d| d.key);

    let seed_domain = match opt_str(root, "root", "seed_domain")? {
        None => None,
        Some(_) if !synthetic => return Err(ref218("root.seed_domain_requires_synthetic")),
        Some(s) => Some(s.to_owned()),
    };

    // [grid] and [grid.vertical_ref]
    let grid_tbl = req_table(root, "root", "grid")?;
    check_allowed_keys(
        grid_tbl,
        "grid",
        &[
            "crs",
            "cell_m",
            "tile_cells",
            "grid_origin_mm",
            "terrain_subgrid_m",
            "vertical_ref",
        ],
    )?;
    let crs_raw = req_str(grid_tbl, "grid", "crs")?;
    if crs_raw.bytes().any(|b| b.is_ascii_whitespace()) {
        return Err(ref218("grid.invalid_crs"));
    }
    let crs = CrsCode(crs_raw.to_owned());
    let cell_m = req_u16(grid_tbl, "grid", "cell_m")?;
    if cell_m == 0 {
        return Err(ref218("grid.zero_cell_m"));
    }
    let tile_cells = req_u32(grid_tbl, "grid", "tile_cells")?;
    if tile_cells == 0 || tile_cells > 1024 {
        return Err(ref218("grid.invalid_tile_cells"));
    }
    let grid_origin_mm = match grid_tbl.get("grid_origin_mm") {
        Some(TomlValue::Array(arr)) if arr.len() == 2 => match (&arr[0], &arr[1]) {
            (TomlValue::Int(e), TomlValue::Int(n)) => [*e, *n],
            _ => return Err(ref218("grid.invalid_grid_origin_mm")),
        },
        Some(_) => return Err(ref218("grid.invalid_grid_origin_mm")),
        None => return Err(ref218("grid.missing.grid_origin_mm")),
    };
    let terrain_subgrid_m = opt_u16(grid_tbl, "grid", "terrain_subgrid_m")?;
    if terrain_subgrid_m == Some(0) {
        return Err(ref218("grid.zero_terrain_subgrid_m"));
    }

    let vref_tbl = req_table(grid_tbl, "grid", "vertical_ref")?;
    check_allowed_keys(vref_tbl, "grid_vertical_ref", &["datum", "units", "epoch"])?;
    let datum = req_str(vref_tbl, "grid_vertical_ref", "datum")?;
    if !matches!(datum, "NAVD88" | "CGVD2013") {
        return Err(ref157("grid.unregistered_vertical_datum"));
    }
    let units = req_str(vref_tbl, "grid_vertical_ref", "units")?;
    let epoch = opt_str(vref_tbl, "grid_vertical_ref", "epoch")?.map(str::to_owned);
    let vertical_ref = VerticalRef {
        datum: datum.to_owned(),
        units: units.to_owned(),
        epoch,
    };
    let grid = LbsrcGrid {
        crs,
        cell_m,
        tile_cells,
        grid_origin_mm,
        terrain_subgrid_m,
        vertical_ref,
    };

    // [tolerances] — B3D-FINAL-04: [segmentation_mm, snapping_mm, projection_ppm, access_mm]
    let tol_tbl = req_table(root, "root", "tolerances")?;
    check_allowed_keys(
        tol_tbl,
        "tolerances",
        &[
            "segmentation_mm",
            "snapping_mm",
            "projection_ppm",
            "access_mm",
        ],
    )?;
    let tolerances = [
        req_u32(tol_tbl, "tolerances", "segmentation_mm")?,
        req_u32(tol_tbl, "tolerances", "snapping_mm")?,
        req_u32(tol_tbl, "tolerances", "projection_ppm")?,
        req_u32(tol_tbl, "tolerances", "access_mm")?,
    ];

    // [metric]
    let metric_tbl = req_table(root, "root", "metric")?;
    check_allowed_keys(
        metric_tbl,
        "metric",
        &[
            "max_scale_anisotropy_ppm",
            "max_tile_convergence_var_ddeg",
            "slope_err_permille",
        ],
    )?;
    let metric = LocalMetricSpec {
        max_scale_anisotropy_ppm: req_u32(metric_tbl, "metric", "max_scale_anisotropy_ppm")?,
        max_tile_convergence_var_ddeg: req_u16(
            metric_tbl,
            "metric",
            "max_tile_convergence_var_ddeg",
        )?,
        slope_err_permille: req_u16(metric_tbl, "metric", "slope_err_permille")?,
    };

    // [[source]] in file order
    let source_tables = opt_array_of_tables(root, "root", "source")?;
    let mut sources = Vec::with_capacity(source_tables.len());
    let mut seen_source_ids = BTreeSet::new();
    for (idx, st) in source_tables.iter().enumerate() {
        let ctx = format!("source.row_{idx}");
        check_allowed_keys(
            st,
            &ctx,
            &[
                "source_id",
                "sha256",
                "tier",
                "vintage_year",
                "vintage_edition",
                "role",
                "off_property",
                "drop_zm",
                "vertical_rmse_mm",
                "positional_accuracy_mm",
                "vertical_ref.datum",
                "vertical_ref.units",
                "vertical_ref.epoch",
            ],
        )?;
        let source_id = req_str(st, &ctx, "source_id")?.to_owned();
        if !seen_source_ids.insert(source_id.clone()) {
            return Err(ref218(&format!("{ctx}.duplicate_source_id")));
        }
        let sha_raw = req_str(st, &ctx, "sha256")?;
        if !is_lower_hex64(sha_raw) {
            return Err(ref218(&format!("{ctx}.invalid_sha256")));
        }
        let sha256 =
            Sha256::from_hex_full(sha_raw).map_err(|_| ref218(&format!("{ctx}.invalid_sha256")))?;
        let tier = parse_tier_key(req_str(st, &ctx, "tier")?, &ctx)?;
        let year = req_u16(st, &ctx, "vintage_year")?;
        let edition = req_str(st, &ctx, "vintage_edition")?.to_owned();
        let role_raw = req_str(st, &ctx, "role")?;
        let role = LbsrcRole::parse(role_raw).ok_or_else(|| ref218(&format!("{ctx}.invalid_role")))?;
        let off_property = req_bool(st, &ctx, "off_property")?;
        let drop_zm = opt_bool(st, &ctx, "drop_zm", false)?;
        let vertical_rmse_mm = opt_u32(st, &ctx, "vertical_rmse_mm")?;
        let positional_accuracy_mm = opt_u32(st, &ctx, "positional_accuracy_mm")?;
        let vd = opt_str(st, &ctx, "vertical_ref.datum")?;
        let vu = opt_str(st, &ctx, "vertical_ref.units")?;
        let ve = opt_str(st, &ctx, "vertical_ref.epoch")?;

        let src_vref = if role == LbsrcRole::Dem {
            let d = vd.ok_or_else(|| ref218(&format!("{ctx}.missing.vertical_ref_datum")))?;
            let u = vu.ok_or_else(|| ref218(&format!("{ctx}.missing.vertical_ref_units")))?;
            let vref = VerticalRef {
                datum: d.to_owned(),
                units: u.to_owned(),
                epoch: ve.map(str::to_owned),
            };
            if vref != grid.vertical_ref {
                return Err(ref157(&format!("{ctx}.vertical_ref_mismatch")));
            }
            Some(vref)
        } else {
            if vertical_rmse_mm.is_some() || vd.is_some() || vu.is_some() || ve.is_some() {
                return Err(ref218(&format!("{ctx}.dem_key_on_non_dem_source")));
            }
            None
        };

        sources.push(LbsrcSource {
            source_id,
            sha256,
            tier,
            vintage: Vintage { year, edition },
            role,
            off_property,
            drop_zm,
            vertical_rmse_mm,
            positional_accuracy_mm,
            vertical_ref: src_vref,
        });
    }

    // [[road_class]]
    let rc_tables = opt_array_of_tables(root, "root", "road_class")?;
    let mut road_classes = Vec::with_capacity(rc_tables.len());
    for (idx, rt) in rc_tables.iter().enumerate() {
        let ctx = format!("road_class.row_{idx}");
        check_allowed_keys(rt, &ctx, &["source_id", "field", "value", "class", "season"])?;
        let source_id = req_str(rt, &ctx, "source_id")?.to_owned();
        let field = req_str(rt, &ctx, "field")?.to_owned();
        let value = req_str(rt, &ctx, "value")?.to_owned();
        let class_raw = req_str(rt, &ctx, "class")?;
        let class =
            RoadClass::from_str(class_raw).map_err(|_| ref218(&format!("{ctx}.invalid_class")))?;
        let season_raw = req_u16(rt, &ctx, "season")?;
        let season = SeasonMask(season_raw);
        if !season.is_valid() {
            return Err(ref218(&format!("{ctx}.invalid_season")));
        }
        road_classes.push(RoadClassRule {
            source_id,
            field,
            value,
            class,
            season,
        });
    }

    // [[edition]] — TopologyEdition keys only; MaxOpening limit/window_y rejected 218.
    let ed_tables = opt_array_of_tables(root, "root", "edition")?;
    let mut editions = Vec::with_capacity(ed_tables.len());
    let mut seen_ed_ids = BTreeSet::new();
    for (idx, et) in ed_tables.iter().enumerate() {
        let ctx = format!("edition.row_{idx}");
        check_allowed_keys(
            et,
            &ctx,
            &[
                "id",
                "gap_mm",
                "corner_contact",
                "counted",
                "fragmented_bound",
                "min_positional_accuracy_mm",
                "cable_subgrid_m",
            ],
        )?;
        let id_raw = req_str(et, &ctx, "id")?;
        if id_raw.bytes().any(|b| b.is_ascii_whitespace()) {
            return Err(ref218(&format!("{ctx}.invalid_id")));
        }
        let id = RuleEditionId(id_raw.to_owned());
        if !seen_ed_ids.insert(id.0.clone()) {
            return Err(ref218(&format!("{ctx}.duplicate_id")));
        }
        let gap_mm = req_u64(et, &ctx, "gap_mm")?;
        let corner_contact = req_bool(et, &ctx, "corner_contact")?;
        let counted = match et.get("counted") {
            None => None,
            Some(TomlValue::Array(items)) => {
                let mut tags = Vec::with_capacity(items.len());
                for item in items {
                    let TomlValue::Str(s) = item else {
                        return Err(ref218(&format!("{ctx}.invalid_counted_item")));
                    };
                    let tag = parse_kind_tag(s, &ctx)?;
                    if tags.contains(&tag) {
                        return Err(ref218(&format!("{ctx}.duplicate_counted_item")));
                    }
                    tags.push(tag);
                }
                Some(tags)
            }
            Some(_) => return Err(ref218(&format!("{ctx}.invalid_counted"))),
        };
        let fragmented_bound = req_u32(et, &ctx, "fragmented_bound")?;
        if fragmented_bound == 0 {
            return Err(ref218(&format!("{ctx}.zero_fragmented_bound")));
        }
        let min_positional_accuracy_mm = opt_u32(et, &ctx, "min_positional_accuracy_mm")?;
        let cable_subgrid_m = opt_u16(et, &ctx, "cable_subgrid_m")?;
        if cable_subgrid_m == Some(0) {
            return Err(ref218(&format!("{ctx}.zero_cable_subgrid_m")));
        }
        editions.push(TopologyEdition {
            id,
            gap_mm,
            corner_contact,
            counted,
            fragmented_bound,
            min_positional_accuracy_mm,
            cable_subgrid_m,
        });
    }

    // [[market_node]]
    let mn_tables = opt_array_of_tables(root, "root", "market_node")?;
    let mut market_nodes = Vec::with_capacity(mn_tables.len());
    let mut seen_mn_ids = BTreeSet::new();
    for (idx, mt) in mn_tables.iter().enumerate() {
        let ctx = format!("market_node.row_{idx}");
        check_allowed_keys(mt, &ctx, &["id", "haul_cell"])?;
        let id_raw = req_str(mt, &ctx, "id")?;
        let id = MarketNodeId::new(id_raw).map_err(|_| ref218(&format!("{ctx}.invalid_id")))?;
        if !seen_mn_ids.insert(id.as_str().to_owned()) {
            return Err(ref218(&format!("{ctx}.duplicate_id")));
        }
        let haul_cell = match mt.get("haul_cell") {
            Some(TomlValue::Array(arr)) if arr.len() == 4 => {
                match (&arr[0], &arr[1], &arr[2], &arr[3]) {
                    (
                        TomlValue::Int(ty),
                        TomlValue::Int(tx),
                        TomlValue::Int(row),
                        TomlValue::Int(col),
                    ) => {
                        let ty = i32::try_from(*ty)
                            .map_err(|_| ref218(&format!("{ctx}.haul_cell_tile_y")))?;
                        let tx = i32::try_from(*tx)
                            .map_err(|_| ref218(&format!("{ctx}.haul_cell_tile_x")))?;
                        if !(-32767..=32767).contains(&ty) || !(-32767..=32767).contains(&tx) {
                            return Err(ref218(&format!("{ctx}.haul_cell_tile_range")));
                        }
                        let row = u16::try_from(*row)
                            .map_err(|_| ref218(&format!("{ctx}.haul_cell_row")))?;
                        let col = u16::try_from(*col)
                            .map_err(|_| ref218(&format!("{ctx}.haul_cell_col")))?;
                        if u32::from(row) >= tile_cells || u32::from(col) >= tile_cells {
                            return Err(ref218(&format!("{ctx}.haul_cell_out_of_tile")));
                        }
                        CellId {
                            tile: TileId { y: ty, x: tx },
                            row,
                            col,
                        }
                    }
                    _ => return Err(ref218(&format!("{ctx}.invalid_haul_cell"))),
                }
            }
            Some(_) => return Err(ref218(&format!("{ctx}.invalid_haul_cell"))),
            None => return Err(ref218(&format!("{ctx}.missing.haul_cell"))),
        };
        market_nodes.push(LbsrcMarketNode { id, haul_cell });
    }

    Ok(Lbsrc {
        version,
        corpus,
        synthetic,
        horizon_start,
        sim_assumed_fvs_sn_eco_unit,
        seed_domain,
        grid,
        tolerances,
        metric,
        sources,
        road_classes,
        editions,
        market_nodes,
    })
}

fn quote_toml(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Format an [`Lbsrc`] into canonical LF-only §30.6 TOML bytes that round-trip byte-identically
/// through [`parse_lbsrc_toml`].
pub fn format_lbsrc_toml(lbsrc: &Lbsrc) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "version = {}", lbsrc.version);
    let _ = writeln!(out, "corpus = {}", quote_toml(&lbsrc.corpus.to_string()));
    let _ = writeln!(out, "synthetic = {}", lbsrc.synthetic);
    let _ = writeln!(
        out,
        "horizon_start = {}",
        quote_toml(&lbsrc.horizon_start.to_rfc3339())
    );
    if let Some(ref eco) = lbsrc.sim_assumed_fvs_sn_eco_unit {
        let _ = writeln!(out, "sim_assumed_fvs_sn_eco_unit = {}", quote_toml(&eco.0));
    }
    if let Some(ref sd) = lbsrc.seed_domain {
        let _ = writeln!(out, "seed_domain = {}", quote_toml(sd));
    }

    let _ = writeln!(out, "[grid]");
    let _ = writeln!(out, "crs = {}", quote_toml(&lbsrc.grid.crs.0));
    let _ = writeln!(out, "cell_m = {}", lbsrc.grid.cell_m);
    let _ = writeln!(out, "tile_cells = {}", lbsrc.grid.tile_cells);
    let _ = writeln!(
        out,
        "grid_origin_mm = [{}, {}]",
        lbsrc.grid.grid_origin_mm[0], lbsrc.grid.grid_origin_mm[1]
    );
    if let Some(sub) = lbsrc.grid.terrain_subgrid_m {
        let _ = writeln!(out, "terrain_subgrid_m = {sub}");
    }

    let _ = writeln!(out, "[grid.vertical_ref]");
    let _ = writeln!(
        out,
        "datum = {}",
        quote_toml(&lbsrc.grid.vertical_ref.datum)
    );
    let _ = writeln!(
        out,
        "units = {}",
        quote_toml(&lbsrc.grid.vertical_ref.units)
    );
    if let Some(ref ep) = lbsrc.grid.vertical_ref.epoch {
        let _ = writeln!(out, "epoch = {}", quote_toml(ep));
    }

    let _ = writeln!(out, "[tolerances]");
    let _ = writeln!(out, "segmentation_mm = {}", lbsrc.tolerances[0]);
    let _ = writeln!(out, "snapping_mm = {}", lbsrc.tolerances[1]);
    let _ = writeln!(out, "projection_ppm = {}", lbsrc.tolerances[2]);
    let _ = writeln!(out, "access_mm = {}", lbsrc.tolerances[3]);

    let _ = writeln!(out, "[metric]");
    let _ = writeln!(
        out,
        "max_scale_anisotropy_ppm = {}",
        lbsrc.metric.max_scale_anisotropy_ppm
    );
    let _ = writeln!(
        out,
        "max_tile_convergence_var_ddeg = {}",
        lbsrc.metric.max_tile_convergence_var_ddeg
    );
    let _ = writeln!(
        out,
        "slope_err_permille = {}",
        lbsrc.metric.slope_err_permille
    );

    for src in &lbsrc.sources {
        let _ = writeln!(out, "[[source]]");
        let _ = writeln!(out, "source_id = {}", quote_toml(&src.source_id));
        let _ = writeln!(out, "sha256 = {}", quote_toml(&src.sha256.to_string()));
        let _ = writeln!(out, "tier = {}", quote_toml(tier_key_str(src.tier)));
        let _ = writeln!(out, "vintage_year = {}", src.vintage.year);
        let _ = writeln!(
            out,
            "vintage_edition = {}",
            quote_toml(&src.vintage.edition)
        );
        let _ = writeln!(out, "role = {}", quote_toml(src.role.as_str()));
        let _ = writeln!(out, "off_property = {}", src.off_property);
        let _ = writeln!(out, "drop_zm = {}", src.drop_zm);
        if let Some(rmse) = src.vertical_rmse_mm {
            let _ = writeln!(out, "vertical_rmse_mm = {rmse}");
        }
        if let Some(acc) = src.positional_accuracy_mm {
            let _ = writeln!(out, "positional_accuracy_mm = {acc}");
        }
        if let Some(ref vr) = src.vertical_ref {
            let _ = writeln!(out, "vertical_ref.datum = {}", quote_toml(&vr.datum));
            let _ = writeln!(out, "vertical_ref.units = {}", quote_toml(&vr.units));
            if let Some(ref ep) = vr.epoch {
                let _ = writeln!(out, "vertical_ref.epoch = {}", quote_toml(ep));
            }
        }
    }

    for rc in &lbsrc.road_classes {
        let _ = writeln!(out, "[[road_class]]");
        let _ = writeln!(out, "source_id = {}", quote_toml(&rc.source_id));
        let _ = writeln!(out, "field = {}", quote_toml(&rc.field));
        let _ = writeln!(out, "value = {}", quote_toml(&rc.value));
        let _ = writeln!(out, "class = {}", quote_toml(&rc.class.to_string()));
        let _ = writeln!(out, "season = {}", rc.season.0);
    }

    for ed in &lbsrc.editions {
        let _ = writeln!(out, "[[edition]]");
        let _ = writeln!(out, "id = {}", quote_toml(&ed.id.0));
        let _ = writeln!(out, "gap_mm = {}", ed.gap_mm);
        let _ = writeln!(out, "corner_contact = {}", ed.corner_contact);
        if let Some(ref tags) = ed.counted {
            let rendered: Vec<String> = tags.iter().map(|t| quote_toml(kind_tag_str(*t))).collect();
            let _ = writeln!(out, "counted = [{}]", rendered.join(", "));
        }
        let _ = writeln!(out, "fragmented_bound = {}", ed.fragmented_bound);
        if let Some(min_pos) = ed.min_positional_accuracy_mm {
            let _ = writeln!(out, "min_positional_accuracy_mm = {min_pos}");
        }
        if let Some(sub) = ed.cable_subgrid_m {
            let _ = writeln!(out, "cable_subgrid_m = {sub}");
        }
    }

    for mn in &lbsrc.market_nodes {
        let _ = writeln!(out, "[[market_node]]");
        let _ = writeln!(out, "id = {}", quote_toml(mn.id.as_str()));
        let _ = writeln!(
            out,
            "haul_cell = [{}, {}, {}, {}]",
            mn.haul_cell.tile.y, mn.haul_cell.tile.x, mn.haul_cell.row, mn.haul_cell.col
        );
    }

    out
}
