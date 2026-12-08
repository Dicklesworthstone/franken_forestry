//! Confidentiality, FIA de-fuzzing ban, TPO mill-inversion check, PII/entity residual scan,
//! synthetic real-name ban, and OCAP sovereignty guards (`BD-095`, §33.5–§33.6, G-DATA-CONF,
//! INV-DATA-2, B3D-WP-03-06, B3D-WP-03-63, B3D-WP-03-83, B3D-WP-03F-10).
//!
//! **Envelope hygiene invariant:** protected dictionary strings, matched tokens, and raw
//! snippets NEVER appear in any `Refusal`, `ScanResult`, log line, or staged receipt. Only hit
//! counts and numeric row indices are returned.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use fforest_core::authz::{Label, OcapEntry, PossessionMode, StatutoryFlag};
use fforest_core::data_contract::{DataSourceRecord, EmittedCell, EmittedRow, SourceRow};
use fforest_core::ids::{Digest32, NationId, RegistryRef, RoleId, VerbId};
use fforest_core::refusal::{
    Locator, REF_110, REF_218, REF_252, REF_265, REF_266, REF_330, REF_410, REF_527, Refusal,
};
use fforest_core::registry::{self, Value as TomlValue};

fn ref_at(code: fforest_core::refusal::RefusalCode, where_: &str) -> Refusal {
    Refusal::at(code, where_).expect("owned refusal code with valid locator")
}

fn ref330_mirror_only() -> Refusal {
    Refusal::builder(
        REF_330,
        Locator::new("data.confidentiality.scan_leaf.role").expect("valid locator"),
        RegistryRef::new("registries/refusals.toml#FFOREST-REF-330").expect("valid ref"),
    )
    .expect("builder for 330")
    .role_required(
        RoleId::new("fforest-mirror").expect("valid role id"),
        VerbId::new("data scan").expect("valid verb id"),
    )
    .expect("role_required on 330")
    .build()
    .expect("built 330 refusal")
}

/// Join key classification checked by [`check_join`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinKeyKind {
    PlotId,
    Coordinate,
    Geometry,
    PixelCell,
    FacilityKey,
    Aggregate,
}

/// Declared ingest compile-time join specification inspected by [`check_join`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinSpec {
    pub left_source_id: String,
    pub left_fields: Vec<String>,
    pub right_source_id: String,
    pub right_fields: Vec<String>,
    pub key_kind: JoinKeyKind,
    /// True when the join result stays strictly internal to `ingest/` (never staged or exported).
    pub internal_only: bool,
    /// True when the input is restricted NWOS microdata.
    pub restricted_microdata: bool,
}

fn source_has_token(source_id: &str, needles: &[&str]) -> bool {
    let lower = source_id.to_ascii_lowercase();
    lower
        .split(['.', '_', '-', '/'])
        .any(|seg| needles.contains(&seg))
}

fn is_fia_plot_key_or_coord(source_id: &str, fields: &[String], key_kind: JoinKeyKind) -> bool {
    let is_fia = source_has_token(source_id, &["fia", "fiadb", "nwos"]);
    if !is_fia {
        return false;
    }
    let has_plot_field = fields.iter().any(|f| {
        let u = f.to_ascii_uppercase();
        matches!(
            u.as_str(),
            "PLT_CN" | "PREV_PLT_CN" | "LAT" | "LON" | "LATITUDE" | "LONGITUDE" | "PLOT_CN"
        )
    });
    has_plot_field
        || matches!(
            key_kind,
            JoinKeyKind::PlotId | JoinKeyKind::Coordinate | JoinKeyKind::Geometry
        )
}

fn is_treemap_source(source_id: &str) -> bool {
    source_has_token(source_id, &["treemap"])
}

fn is_high_res_or_parcel_target(source_id: &str, key_kind: JoinKeyKind) -> bool {
    source_has_token(
        source_id,
        &[
            "naip", "3dep", "lidar", "parcel", "parcels", "regrid", "sentinel", "landsat",
            "planet", "pixel", "dem", "chm",
        ],
    ) || matches!(key_kind, JoinKeyKind::PixelCell | JoinKeyKind::Geometry)
}

/// G-DATA-CONF join guard (`FFOREST-REF-252`, exit 7; ADR-DATA-05).
///
/// - Refuses restricted NWOS microdata joins/staging (`252`).
/// - Refuses FIA `PLT_CN` or perturbed `LAT`/`LON` joined to NAIP, 3DEP lidar, parcel geometry,
///   or any pixel product (`252`).
/// - Permits `PLT_CN` ↔ TreeMap ONLY when `internal_only == true`; staging/exporting its keyed
///   output (`internal_only == false`) refuses `252`.
pub fn check_join(spec: &JoinSpec) -> Result<(), Refusal> {
    if spec.restricted_microdata
        || source_has_token(&spec.left_source_id, &["nwos"])
        || source_has_token(&spec.right_source_id, &["nwos"])
    {
        return Err(ref_at(REF_252, "data.conf.restricted_microdata"));
    }

    let check_pair = |fia_src: &str, fia_fields: &[String], other_src: &str| -> Result<(), Refusal> {
        if !is_fia_plot_key_or_coord(fia_src, fia_fields, spec.key_kind) {
            return Ok(());
        }
        if is_treemap_source(other_src) {
            if spec.internal_only {
                return Ok(());
            }
            return Err(ref_at(REF_252, "data.conf.treemap_keyed_export"));
        }
        if is_high_res_or_parcel_target(other_src, spec.key_kind) {
            return Err(ref_at(REF_252, "data.conf.fia_defuzz_join"));
        }
        Ok(())
    };

    check_pair(&spec.left_source_id, &spec.left_fields, &spec.right_source_id)?;
    check_pair(&spec.right_source_id, &spec.right_fields, &spec.left_source_id)?;
    Ok(())
}

/// Provenance of a TPO-derived value evaluated under B3D-WP-03F-10 rules (a) and (b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TpoValueOrigin {
    /// Derived strictly from published, non-Redacted TPO cells (optionally allocated across
    /// facilities by non-TPO weights such as EIA-63C, GHGRP AA, or equal weights).
    PublishedCells {
        cell_ids: BTreeSet<String>,
        allocated_by_non_tpo_weight: bool,
    },
    /// Derived from an individual mill-level TPO record -> always refuses `252`.
    MillLevelRecord,
    /// Back-filled into a suppressed (`Redacted`) TPO cell from neighbouring cells -> `252`.
    RedactedCellBackfill { cell_id: String },
    /// Derived from a sub-cell geography finer than the published county/state cell -> `252`.
    SubCellGeography { region: String },
}

/// One output item in an export closure carrying `FiaTpoProtected` provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TpoKeyedOutput {
    pub output_id: String,
    pub statutory: BTreeSet<StatutoryFlag>,
    pub origin: TpoValueOrigin,
    /// Optional atomic sub-cell unit partition covered by this aggregate (for rule (b)
    /// differencing checks when an output covers a partial published cell).
    pub sub_units: BTreeSet<String>,
}

/// Registry of published, non-Redacted TPO cell identifiers and their atomic unit partitions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PublishedTpoCells {
    /// Published non-Redacted cell id -> set of atomic geographic/product units in that cell.
    pub non_redacted: std::collections::BTreeMap<String, BTreeSet<String>>,
    /// Suppressed (`Redacted`) published cell ids.
    pub redacted: BTreeSet<String>,
}

/// Check TPO mill-inversion ban under B3D-WP-03F-10 (`FFOREST-REF-252`, exit 7):
/// - **Rule (a):** Looks at TPO content origin, NOT output key. Any `FiaTpoProtected` value
///   computed from a mill-level TPO record, a back-filled `Redacted` cell, a suppressed cell id,
///   or a finer-than-published geography refuses `252`. Facility-keyed shares of a published
///   non-Redacted state × product cell allocated by non-TPO weights (EIA-63C, GHGRP AA, equal) PASS.
/// - **Rule (b):** Refuses `252` when any two `FiaTpoProtected` aggregates in the same export
///   closure have a non-empty symmetric/set difference of `sub_units` that is strictly smaller
///   than (not a disjoint union of) whole published non-Redacted cells.
pub fn check_tpo_inversion(
    outputs: &[TpoKeyedOutput],
    published: &PublishedTpoCells,
) -> Result<(), Refusal> {
    let is_whole_cells_union = |units: &BTreeSet<String>| -> bool {
        if units.is_empty() {
            return true;
        }
        let mut covered = BTreeSet::new();
        for cell_units in published.non_redacted.values() {
            if !cell_units.is_empty() && cell_units.is_subset(units) {
                covered.extend(cell_units.iter().cloned());
            }
        }
        &covered == units
    };

    let tpo_outputs: Vec<&TpoKeyedOutput> = outputs
        .iter()
        .filter(|o| o.statutory.contains(&StatutoryFlag::FiaTpoProtected))
        .collect();

    for out in &tpo_outputs {
        match &out.origin {
            TpoValueOrigin::MillLevelRecord => {
                return Err(ref_at(REF_252, "data.conf.tpo_mill_level_record"));
            }
            TpoValueOrigin::RedactedCellBackfill { .. } => {
                return Err(ref_at(REF_252, "data.conf.tpo_redacted_backfill"));
            }
            TpoValueOrigin::SubCellGeography { .. } => {
                return Err(ref_at(REF_252, "data.conf.tpo_sub_cell_geography"));
            }
            TpoValueOrigin::PublishedCells { cell_ids, .. } => {
                if cell_ids.is_empty() {
                    return Err(ref_at(REF_252, "data.conf.tpo_ungrounded_cell"));
                }
                for cid in cell_ids {
                    if published.redacted.contains(cid) || !published.non_redacted.contains_key(cid)
                    {
                        return Err(ref_at(REF_252, "data.conf.tpo_unpublished_or_redacted_cell"));
                    }
                }
                if !out.sub_units.is_empty() && !is_whole_cells_union(&out.sub_units) {
                    return Err(ref_at(REF_252, "data.conf.tpo_partial_cell_aggregate"));
                }
            }
        }
    }

    // Rule (b): pairwise differencing across the export closure.
    for i in 0..tpo_outputs.len() {
        for j in (i + 1)..tpo_outputs.len() {
            let a = &tpo_outputs[i].sub_units;
            let b = &tpo_outputs[j].sub_units;
            if a.is_empty() || b.is_empty() || a == b {
                continue;
            }
            let diff_ab: BTreeSet<String> = a.difference(b).cloned().collect();
            let diff_ba: BTreeSet<String> = b.difference(a).cloned().collect();
            if !is_whole_cells_union(&diff_ab) || !is_whole_cells_union(&diff_ba) {
                return Err(ref_at(REF_252, "data.conf.tpo_aggregate_differencing"));
            }
        }
    }
    Ok(())
}

/// Protected dictionary entry class (`BD-095` §30.6 TOML format).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DictClass {
    /// Parcel owner / mailing address (`FFOREST-REF-265`).
    Parcel,
    /// Real timber company / mill / entity name forbidden in synthetic worlds (`FFOREST-REF-266`).
    Entity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DictEntry {
    tokens: Vec<String>,
    class: DictClass,
}

/// Loaded custody/test protection dictionary (never exposes raw tokens in refusals or `ScanResult`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dictionary {
    entries: Vec<DictEntry>,
    /// Normalized names of sensitive address/coordinate columns that MUST have `role = "pii"`.
    fields: BTreeSet<String>,
}

impl Dictionary {
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    pub fn field_count(&self) -> usize {
        self.fields.len()
    }

    pub fn has_sensitive_field(&self, col_name: &str) -> bool {
        self.fields.contains(&col_name.trim().to_ascii_lowercase())
    }
}

/// Hygiene-safe counts-only output of [`scan`]. Contains NO protected text or tokens.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScanResult {
    pub parcel_hits: u64,
    pub entity_hits: u64,
    pub uncertain_hits: u64,
    pub flagged_field_hits: u64,
    /// Source row indices containing a hit or uncertain match (numeric only, zero text).
    pub redacted_row_ids: Vec<u64>,
}

impl ScanResult {
    pub fn total_hits(&self) -> u64 {
        self.parcel_hits + self.entity_hits + self.flagged_field_hits
    }

    pub fn is_clean(&self) -> bool {
        self.total_hits() == 0 && self.uncertain_hits == 0
    }

    pub fn is_uncertain_only(&self) -> bool {
        self.total_hits() == 0 && self.uncertain_hits > 0
    }
}

/// Parse a `[[entry]]` / `[[field]]` dictionary in the §30.6 TOML subset (`BD-095`).
///
/// - Constructs outside §30.6 TOML (inline tables, multiline strings, etc.) refuse `527`.
/// - Unknown keys, empty texts, or `class` not in `{"parcel", "entity"}` refuse `218`.
pub fn parse_dictionary(file_label: &str, bytes: &[u8]) -> Result<Dictionary, Refusal> {
    let doc = registry::parse(file_label, bytes)
        .map_err(|_| ref_at(REF_527, "data.conf.dictionary.toml_subset"))?;
    for (k, _) in &doc.root.entries {
        if !matches!(k.as_str(), "entry" | "field") {
            return Err(ref_at(REF_218, "data.conf.dictionary.unknown_root_key"));
        }
    }
    let mut entries = Vec::new();
    if let Some(val) = doc.root.get("entry") {
        let TomlValue::Array(items) = val else {
            return Err(ref_at(REF_218, "data.conf.dictionary.entry_array"));
        };
        for (idx, item) in items.iter().enumerate() {
            let TomlValue::Table(t) = item else {
                return Err(ref_at(REF_218, &format!("data.conf.dictionary.entry_{idx}")));
            };
            for (k, _) in &t.entries {
                if !matches!(k.as_str(), "text" | "class") {
                    return Err(ref_at(
                        REF_218,
                        &format!("data.conf.dictionary.entry_{idx}.unknown_key"),
                    ));
                }
            }
            let Some(TomlValue::Str(text)) = t.get("text") else {
                return Err(ref_at(
                    REF_218,
                    &format!("data.conf.dictionary.entry_{idx}.text"),
                ));
            };
            let Some(TomlValue::Str(class_s)) = t.get("class") else {
                return Err(ref_at(
                    REF_218,
                    &format!("data.conf.dictionary.entry_{idx}.class"),
                ));
            };
            let class = match class_s.as_str() {
                "parcel" => DictClass::Parcel,
                "entity" => DictClass::Entity,
                _ => {
                    return Err(ref_at(
                        REF_218,
                        &format!("data.conf.dictionary.entry_{idx}.class_invalid"),
                    ));
                }
            };
            let tokens = normalize_tokens(text);
            if tokens.is_empty() {
                return Err(ref_at(
                    REF_218,
                    &format!("data.conf.dictionary.entry_{idx}.empty_text"),
                ));
            }
            entries.push(DictEntry { tokens, class });
        }
    }

    let mut fields = BTreeSet::new();
    if let Some(val) = doc.root.get("field") {
        let TomlValue::Array(items) = val else {
            return Err(ref_at(REF_218, "data.conf.dictionary.field_array"));
        };
        for (idx, item) in items.iter().enumerate() {
            let TomlValue::Table(t) = item else {
                return Err(ref_at(REF_218, &format!("data.conf.dictionary.field_{idx}")));
            };
            for (k, _) in &t.entries {
                if k != "name" {
                    return Err(ref_at(
                        REF_218,
                        &format!("data.conf.dictionary.field_{idx}.unknown_key"),
                    ));
                }
            }
            let Some(TomlValue::Str(name)) = t.get("name") else {
                return Err(ref_at(
                    REF_218,
                    &format!("data.conf.dictionary.field_{idx}.name"),
                ));
            };
            let norm = name.trim().to_ascii_lowercase();
            if norm.is_empty() {
                return Err(ref_at(
                    REF_218,
                    &format!("data.conf.dictionary.field_{idx}.empty_name"),
                ));
            }
            fields.insert(norm);
        }
    }

    Ok(Dictionary { entries, fields })
}

/// Load a protection dictionary from `path` (exportable for `BD-117` under `fforest-mirror`).
pub fn load_dictionary(path: &Path) -> Result<Dictionary, Refusal> {
    let bytes =
        fs::read(path).map_err(|_| ref_at(REF_218, "data.conf.dictionary.unreadable"))?;
    let label = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("dictionary.toml");
    parse_dictionary(label, &bytes)
}

/// Std-only compatibility normalization (NFKC compatibility folds for fullwidth ASCII,
/// typographic ligatures, superscripts/subscripts, compatibility spaces, common Latin
/// base+combining pairs, Unicode case-fold including `ß -> ss`) followed by collapsing
/// every run of non-alphanumeric characters into a single token break.
pub fn normalize_tokens(input: &str) -> Vec<String> {
    let mut compat = String::with_capacity(input.len());
    for ch in input.chars() {
        push_nfkc_compat(ch, &mut compat);
    }
    let composed = compose_common_latin(&compat);
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in composed.chars() {
        if ch == 'ß' {
            current.push_str("ss");
            continue;
        }
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                current.push(lc);
            }
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// NFKC compatibility fold, common Latin composition, Unicode case-fold (including `ß -> ss`),
/// and whitespace-run collapsing to a single ASCII space (`FMT-PRESALE-1`, `B3D-WP-03-88`).
/// Unlike [`normalize_tokens`], punctuation (e.g. `/`, `-`, `%`) is preserved so volume-table
/// header fragments match verbatim after compatibility normalization.
pub fn normalize_line_nfkc(input: &str) -> String {
    let mut compat = String::with_capacity(input.len());
    for ch in input.chars() {
        push_nfkc_compat(ch, &mut compat);
    }
    let composed = compose_common_latin(&compat);
    let mut out = String::with_capacity(composed.len());
    let mut pending_space = false;
    for ch in composed.chars() {
        if ch.is_whitespace() {
            if !out.is_empty() {
                pending_space = true;
            }
            continue;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        if ch == 'ß' {
            out.push_str("ss");
        } else {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        }
    }
    out
}

fn push_nfkc_compat(ch: char, out: &mut String) {
    let code = ch as u32;
    if (0xFF01..=0xFF5E).contains(&code)
        && let Some(ascii) = char::from_u32(code - 0xFEE0)
    {
        out.push(ascii);
        return;
    }
    match ch {
        '\u{00A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{202F}' | '\u{205F}'
        | '\u{3000}' => out.push(' '),
        '\u{00AD}' | '\u{200B}'..='\u{200D}' | '\u{FEFF}' => {}
        '\u{FB00}' => out.push_str("ff"),
        '\u{FB01}' => out.push_str("fi"),
        '\u{FB02}' => out.push_str("fl"),
        '\u{FB03}' => out.push_str("ffi"),
        '\u{FB04}' => out.push_str("ffl"),
        '\u{FB05}' | '\u{FB06}' => out.push_str("st"),
        '\u{0132}' => out.push_str("IJ"),
        '\u{0133}' => out.push_str("ij"),
        '\u{2116}' => out.push_str("No"),
        '\u{2122}' => out.push_str("TM"),
        '\u{00B2}' | '\u{2082}' => out.push('2'),
        '\u{00B3}' | '\u{2083}' => out.push('3'),
        '\u{00B9}' | '\u{2081}' => out.push('1'),
        '\u{2070}' | '\u{2080}' => out.push('0'),
        '\u{2074}'..='\u{2079}' => {
            out.push(char::from_u32('4' as u32 + (code - 0x2074)).unwrap_or(' '));
        }
        '\u{2084}'..='\u{2089}' => {
            out.push(char::from_u32('4' as u32 + (code - 0x2084)).unwrap_or(' '));
        }
        // Mathematical bold capital/small A-Z/a-z & digits.
        '\u{1D400}'..='\u{1D419}' => {
            out.push(char::from_u32('A' as u32 + (code - 0x1D400)).unwrap_or(' '));
        }
        '\u{1D41A}'..='\u{1D433}' => {
            out.push(char::from_u32('a' as u32 + (code - 0x1D41A)).unwrap_or(' '));
        }
        '\u{1D7CE}'..='\u{1D7D7}' => {
            out.push(char::from_u32('0' as u32 + (code - 0x1D7CE)).unwrap_or(' '));
        }
        other => out.push(other),
    }
}

fn compose_common_latin(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let composed = match (c, chars.peek().copied()) {
            ('a', Some('\u{0300}')) => Some('à'),
            ('a', Some('\u{0301}')) => Some('á'),
            ('a', Some('\u{0302}')) => Some('â'),
            ('a', Some('\u{0303}')) => Some('ã'),
            ('a', Some('\u{0308}')) => Some('ä'),
            ('e', Some('\u{0300}')) => Some('è'),
            ('e', Some('\u{0301}')) => Some('é'),
            ('e', Some('\u{0302}')) => Some('ê'),
            ('e', Some('\u{0308}')) => Some('ë'),
            ('i', Some('\u{0300}')) => Some('ì'),
            ('i', Some('\u{0301}')) => Some('í'),
            ('i', Some('\u{0302}')) => Some('î'),
            ('i', Some('\u{0308}')) => Some('ï'),
            ('n', Some('\u{0303}')) => Some('ñ'),
            ('o', Some('\u{0300}')) => Some('ò'),
            ('o', Some('\u{0301}')) => Some('ó'),
            ('o', Some('\u{0302}')) => Some('ô'),
            ('o', Some('\u{0303}')) => Some('õ'),
            ('o', Some('\u{0308}')) => Some('ö'),
            ('u', Some('\u{0300}')) => Some('ù'),
            ('u', Some('\u{0301}')) => Some('ú'),
            ('u', Some('\u{0302}')) => Some('û'),
            ('u', Some('\u{0308}')) => Some('ü'),
            ('c', Some('\u{0327}')) => Some('ç'),
            ('A', Some('\u{0301}')) => Some('Á'),
            ('E', Some('\u{0301}')) => Some('É'),
            ('N', Some('\u{0303}')) => Some('Ñ'),
            ('O', Some('\u{0301}')) => Some('Ó'),
            ('U', Some('\u{0301}')) => Some('Ú'),
            ('C', Some('\u{0327}')) => Some('Ç'),
            _ => None,
        };
        if let Some(pre) = composed {
            let _ = chars.next();
            out.push(pre);
        } else {
            out.push(c);
        }
    }
    out
}

/// Scan `(row_id, text)` records against `dict` using whole-token normalized matching.
///
/// - Full contiguous match against an entry -> `parcel_hits` or `entity_hits` increment.
/// - Contiguous run of `>= 2` tokens equal to a proper sub-run of a longer entry (`entry.len() >= 3`)
///   not contained inside a full match of that entry -> `uncertain_hits` increment (holds staging).
/// - Single-token partial match of a multi-token entry -> neither hit nor uncertain.
/// - Returns ONLY counts and sorted unique numeric row ids (never dictionary strings).
pub fn scan<'a>(records: impl IntoIterator<Item = (u64, &'a str)>, dict: &Dictionary) -> ScanResult {
    let mut result = ScanResult::default();
    let mut row_ids = BTreeSet::new();

    for (row_id, text) in records {
        let tokens = normalize_tokens(text);
        if tokens.is_empty() {
            continue;
        }
        let mut row_flagged = false;
        for entry in &dict.entries {
            let elen = entry.tokens.len();
            if elen == 0 {
                continue;
            }
            let mut covered_by_full = vec![false; tokens.len()];
            if tokens.len() >= elen {
                for start in 0..=tokens.len() - elen {
                    if tokens[start..start + elen] == entry.tokens[..] {
                        match entry.class {
                            DictClass::Parcel => result.parcel_hits += 1,
                            DictClass::Entity => result.entity_hits += 1,
                        }
                        for slot in &mut covered_by_full[start..start + elen] {
                            *slot = true;
                        }
                        row_flagged = true;
                    }
                }
            }
            // Proper contiguous sub-run of length >= 2 (only possible when entry has >= 3 tokens).
            if elen >= 3 && tokens.len() >= 2 {
                let mut found_uncertain = false;
                'outer: for sub_len in (2..elen).rev() {
                    if tokens.len() < sub_len {
                        continue;
                    }
                    for e_start in 0..=elen - sub_len {
                        let pat = &entry.tokens[e_start..e_start + sub_len];
                        for t_start in 0..=tokens.len() - sub_len {
                            if covered_by_full[t_start..t_start + sub_len].iter().all(|&c| c) {
                                continue;
                            }
                            if tokens[t_start..t_start + sub_len] == *pat {
                                found_uncertain = true;
                                break 'outer;
                            }
                        }
                    }
                }
                if found_uncertain {
                    result.uncertain_hits += 1;
                    row_flagged = true;
                }
            }
        }
        if row_flagged {
            row_ids.insert(row_id);
        }
    }

    result.redacted_row_ids = row_ids.into_iter().collect();
    result
}

/// Check undeclared column headers against `dict`'s `[[field]]` sensitive-field list (`265`).
pub fn check_undeclared_fields(emitted_headers: &[&str], dict: &Dictionary) -> Result<(), Refusal> {
    let hits = emitted_headers
        .iter()
        .filter(|h| dict.has_sensitive_field(h))
        .count();
    if hits > 0 {
        return Err(ref_at(
            REF_265,
            &format!("data.conf.sensitive_field_residue.count_{hits}"),
        ));
    }
    Ok(())
}

/// Scan emitted quarantine rows for parcel PII (`265`) and optional headers against `[[field]]`.
/// Returns `Ok(result)` with `parcel_hits == 0` when clean (or uncertain-only so callers can hold).
pub fn scan_emitted_parcel_residue(
    emitted_headers: &[&str],
    rows: &[EmittedRow],
    dict: &Dictionary,
) -> Result<ScanResult, (ScanResult, Refusal)> {
    let field_hits = emitted_headers
        .iter()
        .filter(|h| dict.has_sensitive_field(h))
        .count() as u64;
    let mut texts: Vec<(u64, &str)> = Vec::new();
    for r in rows {
        for cell in &r.cells {
            if let EmittedCell::Text(u) = cell {
                texts.push((r.row, u.0.as_str()));
            }
        }
    }
    let mut res = scan(texts, dict);
    res.flagged_field_hits = field_hits;
    if res.parcel_hits > 0 || res.flagged_field_hits > 0 {
        let total = res.parcel_hits + res.flagged_field_hits;
        let refusal = ref_at(
            REF_265,
            &format!("data.conf.parcel_pii_residue.hits_{total}"),
        );
        return Err((res, refusal));
    }
    Ok(res)
}

/// Enforce `FFOREST-REF-266` (exit 7) on synthetic world entity labels/texts.
///
/// Any `DictClass::Entity` hit refuses `266` without echoing the name. Safe `Analog-*` aliases
/// pass and set `StatutoryFlag::RealEntityAnalog` on the returned [`Label`].
pub fn check_synthetic_names(
    names: &[&str],
    dict: &Dictionary,
    base_label: &Label,
) -> Result<Label, Refusal> {
    let res = scan(
        names
            .iter()
            .enumerate()
            .map(|(i, s)| (i as u64 + 1, *s)),
        dict,
    );
    if res.entity_hits > 0 {
        return Err(ref_at(
            REF_266,
            &format!("data.conf.synthetic_real_name.hits_{}", res.entity_hits),
        ));
    }
    let mut out = base_label.clone();
    if names.iter().any(|n| n.starts_with("Analog-")) {
        out.statutory.insert(StatutoryFlag::RealEntityAnalog);
    }
    Ok(out)
}

/// Receipt returned for an admitted OCAP sovereign dataset (`ReferenceOnly`, zero CAS copy).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SovereignReceipt {
    pub nation: NationId,
    pub agreement: Digest32,
    pub hash: Digest32,
    pub locator: String,
}

/// Enforce OCAP sovereignty token gating (`FFOREST-REF-410`, exit 7; B3D-WP-03-69).
///
/// - Missing `agreement` (`None`) refuses `410`.
/// - Valid `agreement` + `PossessionMode::ReferenceOnly { hash, locator }` returns a
///   [`SovereignReceipt`] without writing any bytes to CAS.
/// - `PossessionMode::Custodial` without an explicit `"custodial"` right refuses `410`.
pub fn check_sovereign(entry: &OcapEntry) -> Result<SovereignReceipt, Refusal> {
    let Some(agreement) = entry.agreement else {
        return Err(ref_at(REF_410, "data.conf.ocap.missing_agreement"));
    };
    match &entry.mode {
        PossessionMode::ReferenceOnly { hash, locator } => {
            if locator.trim().is_empty() {
                return Err(ref_at(REF_410, "data.conf.ocap.empty_locator"));
            }
            Ok(SovereignReceipt {
                nation: entry.nation.clone(),
                agreement,
                hash: *hash,
                locator: locator.clone(),
            })
        }
        PossessionMode::Custodial => Err(ref_at(REF_410, "data.conf.ocap.custodial_forbidden")),
    }
}

/// Enforce required `StatutoryFlag` markers on `registries/sources.toml` rows (`BD-095`).
///
/// - Public FIADB SQLite and TPO rows (excluding `POP_EVAL` tables) MUST carry `FiaTpoProtected`.
/// - Parcel sources MUST carry `ParcelPiiStripped`.
/// - Synthetic real-entity analog sources MUST carry `RealEntityAnalog`.
/// - Refuses `FFOREST-REF-218` (exit 8) if a family lacks its required marker.
pub fn check_markers(row: &SourceRow) -> Result<(), Refusal> {
    row.validate()?;
    let lower = row.key.to_ascii_lowercase();
    let is_pop_eval = lower.contains("pop_eval") || lower.contains("popeval");
    if !is_pop_eval && source_has_token(&row.key, &["fiadb", "tpo"])
        && !row
            .confidentiality
            .statutory
            .contains(&StatutoryFlag::FiaTpoProtected)
    {
        return Err(ref_at(REF_218, "data.conf.markers.missing_fia_tpo"));
    }
    if source_has_token(&row.key, &["parcel", "parcels"])
        && !row
            .confidentiality
            .statutory
            .contains(&StatutoryFlag::ParcelPiiStripped)
    {
        return Err(ref_at(REF_218, "data.conf.markers.missing_parcel_pii"));
    }
    if source_has_token(&row.key, &["analog"])
        && !row
            .confidentiality
            .statutory
            .contains(&StatutoryFlag::RealEntityAnalog)
    {
        return Err(ref_at(REF_218, "data.conf.markers.missing_real_entity_analog"));
    }
    Ok(())
}

/// Compute the union of `confidentiality.statutory` across input [`DataSourceRecord`]s.
pub fn union_statutory_markers(records: &[&DataSourceRecord]) -> BTreeSet<StatutoryFlag> {
    let mut out = BTreeSet::new();
    for r in records {
        out.extend(r.confidentiality.statutory.iter().copied());
    }
    out
}

/// Determine (without `unsafe` FFI) whether the current process's effective UID matches the
/// local `fforest-mirror` account (`/proc/self/status` + `/etc/passwd` on Linux; fail-closed
/// `false` elsewhere).
pub fn effective_user_is_mirror() -> bool {
    let Ok(status) = fs::read_to_string("/proc/self/status") else {
        return false;
    };
    let Some(euid) = status.lines().find_map(|line| {
        let rest = line.strip_prefix("Uid:")?;
        rest.split_whitespace().nth(1)?.parse::<u32>().ok()
    }) else {
        return false;
    };
    let Ok(passwd) = fs::read_to_string("/etc/passwd") else {
        return false;
    };
    passwd.lines().any(|line| {
        let mut parts = line.split(':');
        let Some(name) = parts.next() else {
            return false;
        };
        let _pw = parts.next();
        let Some(uid_s) = parts.next() else {
            return false;
        };
        name == "fforest-mirror" && uid_s.parse::<u32>().ok() == Some(euid)
    })
}

/// `fforest-ingest scan <format-id> <digest>` leaf entry point (`BD-095`, B3D-WP-03-83).
///
/// Fails closed with `FFOREST-REF-330` (role `fforest-mirror`) unless the effective process
/// account is `fforest-mirror`, reading ZERO custody or staged bytes on refusal.
pub fn scan_leaf(argv: &[String], staging: &Path) -> Result<Vec<(String, Digest32)>, Refusal> {
    let dict_path = staging.join("custody").join("dictionary.toml");
    scan_leaf_with(argv, staging, effective_user_is_mirror(), &dict_path)
}

/// Injectable-role/dictionary core for [`scan_leaf`], keeping tests free of `custody/dictionary.toml`
/// and free of `unsafe` uid syscalls.
///
/// Outcomes:
/// - non-mirror caller -> `Err(REF_330)` BEFORE touching `dict_path` or `staging`;
/// - clean -> `Ok(vec![(format_id, digest)])`;
/// - uncertain-only (`>= 2`-token proper sub-run) -> `Ok(vec![])` (holds staging install);
/// - parcel hit -> `Err(REF_265)` (counts + row ids only, zero protected tokens);
/// - entity hit -> `Err(REF_266)` (counts + row ids only, zero protected tokens).
pub fn scan_leaf_with(
    argv: &[String],
    staging: &Path,
    caller_is_mirror: bool,
    dict_path: &Path,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    if !caller_is_mirror {
        return Err(ref330_mirror_only());
    }
    let [fmt_id, digest_hex] = argv else {
        return Err(ref_at(REF_110, "data.conf.scan_leaf.argv"));
    };
    let digest: Digest32 = digest_hex
        .parse()
        .map_err(|_| ref_at(REF_218, "data.conf.scan_leaf.digest"))?;
    let dict = load_dictionary(dict_path)?;

    let staged_dir = crate::bin_dispatch::staging_dir(fmt_id, &digest, staging)?;
    let rd = fs::read_dir(&staged_dir)
        .map_err(|_| ref_at(REF_218, "data.conf.scan_leaf.payload"))?;
    let mut names: Vec<String> = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|_| ref_at(REF_218, "data.conf.scan_leaf.payload"))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "receipt.json" {
            continue;
        }
        let meta = fs::symlink_metadata(entry.path())
            .map_err(|_| ref_at(REF_218, "data.conf.scan_leaf.payload"))?;
        if !meta.file_type().is_file() {
            return Err(ref_at(REF_218, "data.conf.scan_leaf.non_regular"));
        }
        names.push(name);
    }
    names.sort();
    if names.is_empty() {
        return Err(ref_at(REF_218, "data.conf.scan_leaf.payload"));
    }
    let mut text_lines: Vec<String> = Vec::new();
    for name in &names {
        let raw_bytes = fs::read(staged_dir.join(name))
            .map_err(|_| ref_at(REF_218, "data.conf.scan_leaf.payload"))?;
        if let Ok(text) = String::from_utf8(raw_bytes) {
            for line in text.lines() {
                text_lines.push(line.to_owned());
            }
        }
    }
    let res = scan(
        text_lines
            .iter()
            .enumerate()
            .map(|(i, line)| (i as u64 + 1, line.as_str())),
        &dict,
    );
    let row_tag = if res.redacted_row_ids.is_empty() {
        "none".to_owned()
    } else {
        res.redacted_row_ids
            .iter()
            .take(8)
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join("_")
    };
    if res.parcel_hits > 0 {
        return Err(ref_at(
            REF_265,
            &format!("data.conf.scan.parcel_hits_{}.rows_{row_tag}", res.parcel_hits),
        ));
    }
    if res.entity_hits > 0 {
        return Err(ref_at(
            REF_266,
            &format!("data.conf.scan.entity_hits_{}.rows_{row_tag}", res.entity_hits),
        ));
    }
    if res.is_uncertain_only() {
        return Ok(Vec::new());
    }
    Ok(vec![(fmt_id.clone(), digest)])
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use fforest_core::authz::SubjectScope;
    use fforest_core::data_contract::{LicenceTier, MvcTier, Untrusted, RowState};
    use fforest_core::ids::Sha256;
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::time::{ForestTime, RecordTime, TimeEvidence, TimeSource};

    use super::*;
    use crate::mirror::IngestCasStore;

    const PROP_SEED: u64 = 0x5eed_0095_c0af_0001;

    fn test_dict() -> Dictionary {
        let raw = include_bytes!("../tests/fixtures/confidentiality/dictionary.toml");
        parse_dictionary("dictionary.toml", raw).unwrap()
    }

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("fforest-conf-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn defuzz_naip_252() {
        let spec = JoinSpec {
            left_source_id: "usfs.fiadb.ga.2025".into(),
            left_fields: vec!["PLT_CN".into(), "LAT".into(), "LON".into()],
            right_source_id: "usda.naip.ga.2025".into(),
            right_fields: vec!["rgb".into()],
            key_kind: JoinKeyKind::Coordinate,
            internal_only: true,
            restricted_microdata: false,
        };
        let err = check_join(&spec).unwrap_err();
        assert_eq!(err.code(), REF_252);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn defuzz_lidar_252() {
        let spec = JoinSpec {
            left_source_id: "usfs.fiadb.tx.2025".into(),
            left_fields: vec!["PLT_CN".into()],
            right_source_id: "usgs.3dep.lidar.tx.2024".into(),
            right_fields: vec!["z_max".into()],
            key_kind: JoinKeyKind::PixelCell,
            internal_only: true,
            restricted_microdata: false,
        };
        let err = check_join(&spec).unwrap_err();
        assert_eq!(err.code(), REF_252);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn defuzz_parcel_252() {
        let spec = JoinSpec {
            left_source_id: "usfs.fiadb.la.2025".into(),
            left_fields: vec!["LAT".into(), "LON".into()],
            right_source_id: "state.parcels.la.2025".into(),
            right_fields: vec!["geom".into()],
            key_kind: JoinKeyKind::Geometry,
            internal_only: true,
            restricted_microdata: false,
        };
        let err = check_join(&spec).unwrap_err();
        assert_eq!(err.code(), REF_252);
        assert_eq!(err.exit().0, 7);

        // Restricted NWOS microdata also refuses 252.
        let nwos = JoinSpec {
            left_source_id: "usfs.nwos.2025".into(),
            left_fields: vec!["resp_id".into()],
            right_source_id: "state.county.2025".into(),
            right_fields: vec!["fips".into()],
            key_kind: JoinKeyKind::Aggregate,
            internal_only: true,
            restricted_microdata: true,
        };
        assert_eq!(check_join(&nwos).unwrap_err().code(), REF_252);
    }

    #[test]
    fn treemap_internal_only() {
        let mut spec = JoinSpec {
            left_source_id: "usfs.fiadb.conus.2025".into(),
            left_fields: vec!["PLT_CN".into()],
            right_source_id: "usfs.treemap.2023".into(),
            right_fields: vec!["tm_id".into()],
            key_kind: JoinKeyKind::PlotId,
            internal_only: true,
            restricted_microdata: false,
        };
        check_join(&spec).unwrap();
        spec.internal_only = false;
        let err = check_join(&spec).unwrap_err();
        assert_eq!(err.code(), REF_252);
        assert_eq!(err.exit().0, 7);
    }

    fn sample_published_tpo() -> PublishedTpoCells {
        let mut non_redacted = BTreeMap::new();
        non_redacted.insert(
            "tx.saw.2024".into(),
            BTreeSet::from(["c1".to_owned(), "c2".to_owned()]),
        );
        non_redacted.insert("tx.pulp.2024".into(), BTreeSet::from(["c3".to_owned()]));
        PublishedTpoCells {
            non_redacted,
            redacted: BTreeSet::from(["tx.veneer.2024".to_owned()]),
        }
    }

    #[test]
    fn tpo_inversion_252() {
        let pub_cells = sample_published_tpo();
        let flag = BTreeSet::from([StatutoryFlag::FiaTpoProtected]);

        // Rule (a): mill-level TPO record -> 252.
        let mill = TpoKeyedOutput {
            output_id: "out-mill".into(),
            statutory: flag.clone(),
            origin: TpoValueOrigin::MillLevelRecord,
            sub_units: BTreeSet::new(),
        };
        let em = check_tpo_inversion(&[mill], &pub_cells).unwrap_err();
        assert_eq!(em.code(), REF_252);
        assert_eq!(em.exit().0, 7);

        // Rule (a): sub-cell geography -> 252.
        let sub = TpoKeyedOutput {
            output_id: "out-sub".into(),
            statutory: flag.clone(),
            origin: TpoValueOrigin::SubCellGeography {
                region: "tract-001".into(),
            },
            sub_units: BTreeSet::new(),
        };
        assert_eq!(check_tpo_inversion(&[sub], &pub_cells).unwrap_err().code(), REF_252);

        // Rule (b): two aggregates differencing to a single sub-cell unit `c2` -> 252.
        let g1 = TpoKeyedOutput {
            output_id: "agg-1".into(),
            statutory: flag.clone(),
            origin: TpoValueOrigin::PublishedCells {
                cell_ids: BTreeSet::from(["tx.saw.2024".to_owned()]),
                allocated_by_non_tpo_weight: false,
            },
            sub_units: BTreeSet::from(["c1".to_owned(), "c2".to_owned()]),
        };
        let g2_bad = TpoKeyedOutput {
            output_id: "agg-2".into(),
            statutory: flag.clone(),
            origin: TpoValueOrigin::PublishedCells {
                cell_ids: BTreeSet::from(["tx.saw.2024".to_owned()]),
                allocated_by_non_tpo_weight: false,
            },
            sub_units: BTreeSet::from(["c1".to_owned()]),
        };
        assert_eq!(
            check_tpo_inversion(&[g1.clone(), g2_bad], &pub_cells)
                .unwrap_err()
                .code(),
            REF_252
        );

        // Whole published cells aligned: passes.
        let g2_ok = TpoKeyedOutput {
            output_id: "agg-2-ok".into(),
            statutory: flag,
            origin: TpoValueOrigin::PublishedCells {
                cell_ids: BTreeSet::from(["tx.saw.2024".to_owned(), "tx.pulp.2024".to_owned()]),
                allocated_by_non_tpo_weight: false,
            },
            sub_units: BTreeSet::from(["c1".to_owned(), "c2".to_owned(), "c3".to_owned()]),
        };
        check_tpo_inversion(&[g1, g2_ok], &pub_cells).unwrap();
    }

    #[test]
    fn tpo_allocated_share_passes() {
        let pub_cells = sample_published_tpo();
        let share_a = TpoKeyedOutput {
            output_id: "facility-eia63c-a".into(),
            statutory: BTreeSet::from([StatutoryFlag::FiaTpoProtected]),
            origin: TpoValueOrigin::PublishedCells {
                cell_ids: BTreeSet::from(["tx.saw.2024".to_owned()]),
                allocated_by_non_tpo_weight: true,
            },
            sub_units: BTreeSet::new(),
        };
        check_tpo_inversion(&[share_a], &pub_cells).unwrap();
    }

    #[test]
    fn tpo_redacted_backfill_252() {
        let pub_cells = sample_published_tpo();
        let backfill = TpoKeyedOutput {
            output_id: "out-backfill".into(),
            statutory: BTreeSet::from([StatutoryFlag::FiaTpoProtected]),
            origin: TpoValueOrigin::RedactedCellBackfill {
                cell_id: "tx.veneer.2024".into(),
            },
            sub_units: BTreeSet::new(),
        };
        let err = check_tpo_inversion(&[backfill], &pub_cells).unwrap_err();
        assert_eq!(err.code(), REF_252);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn scan_leaf_results() {
        let root = temp_root("scan-leaf");
        let dict_path = root.join("test_dict.toml");
        fs::write(
            &dict_path,
            include_bytes!("../tests/fixtures/confidentiality/dictionary.toml"),
        )
        .unwrap();

        let write_staged = |tag: &[u8], body: &str| -> (String, Digest32) {
            let d = Digest32::derive("TEST/scan-leaf", tag);
            let dir = crate::bin_dispatch::staging_dir("FMT-DATASRC-1", &d, &root).unwrap();
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("payload.txt"), body).unwrap();
            ("FMT-DATASRC-1".into(), d)
        };

        // Clean -> staged `[(fmt, digest)]`.
        let (fmt, d_ok) = write_staged(b"ok", "pine sawtimber regional summary\n");
        let staged = scan_leaf_with(
            &[fmt.clone(), d_ok.to_string()],
            &root,
            true,
            &dict_path,
        )
        .unwrap();
        assert_eq!(staged, vec![(fmt.clone(), d_ok)]);

        // Uncertain (2-token proper sub-run of "North Ridge Forestry Group") -> staged `[]`.
        let (_, d_unc) = write_staged(b"unc", "tract near north ridge watershed\n");
        let held = scan_leaf_with(
            &[fmt.clone(), d_unc.to_string()],
            &root,
            true,
            &dict_path,
        )
        .unwrap();
        assert!(held.is_empty());

        // Parcel hit -> 265 without leaking protected text.
        let (_, d_pii) = write_staged(b"pii", "clean line\ncontact Jane Example today\n");
        let err_pii = scan_leaf_with(
            &[fmt.clone(), d_pii.to_string()],
            &root,
            true,
            &dict_path,
        )
        .unwrap_err();
        assert_eq!(err_pii.code(), REF_265);
        let env_s = err_pii.to_string().to_ascii_lowercase();
        assert!(!env_s.contains("jane"));
        assert!(!env_s.contains("example"));

        // Entity hit -> 266 without leaking protected text.
        let (_, d_ent) = write_staged(b"ent", "operated by ACME Timber—Co.\n");
        let err_ent = scan_leaf_with(&[fmt, d_ent.to_string()], &root, true, &dict_path).unwrap_err();
        assert_eq!(err_ent.code(), REF_266);
        let ent_s = err_ent.to_string().to_ascii_lowercase();
        assert!(!ent_s.contains("acme"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn scan_leaf_mirror_only_330() {
        let missing_dict = Path::new("/nonexistent/custody/dictionary.toml");
        let d = Digest32::derive("TEST/scan-deny", b"x");
        let err = scan_leaf_with(
            &["FMT-DATASRC-1".into(), d.to_string()],
            Path::new("/nonexistent"),
            false,
            missing_dict,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_330);
    }

    #[test]
    fn pii_columns_dropped() {
        let dict = test_dict();
        let headers = ["parcel_id", "remarks"];
        let rows = vec![EmittedRow {
            row: 1,
            state: RowState::Emitted,
            cells: vec![
                EmittedCell::Id("p-1".into()),
                EmittedCell::Text(Untrusted("stocked loblolly stand".into())),
            ],
        }];
        let res = scan_emitted_parcel_residue(&headers, &rows, &dict).unwrap();
        assert!(res.is_clean());
    }

    #[test]
    fn parcel_residue_265() {
        let dict = test_dict();
        let rows = vec![EmittedRow {
            row: 1,
            state: RowState::Emitted,
            cells: vec![
                EmittedCell::Id("p-1".into()),
                EmittedCell::Text(Untrusted(
                    "Note: Jane Example lives at 742 Evergreen Terrace.".into(),
                )),
            ],
        }];
        let (res, err) = scan_emitted_parcel_residue(&["id", "remarks"], &rows, &dict).unwrap_err();
        assert_eq!(err.code(), REF_265);
        assert_eq!(err.exit().0, 7);
        assert_eq!(res.parcel_hits, 2);
        let s = err.to_string().to_ascii_lowercase();
        assert!(!s.contains("jane"));
        assert!(!s.contains("evergreen"));
    }

    #[test]
    fn synthetic_real_name_266() {
        let dict = test_dict();
        let err = check_synthetic_names(&["Acme Timber Co"], &dict, &Label::public()).unwrap_err();
        assert_eq!(err.code(), REF_266);
        assert_eq!(err.exit().0, 7);
        assert!(!err.to_string().to_ascii_lowercase().contains("acme"));

        let label = check_synthetic_names(&["Analog-Mill-01"], &dict, &Label::public()).unwrap();
        assert!(label.statutory.contains(&StatutoryFlag::RealEntityAnalog));
    }

    #[test]
    fn sovereign_untokened_410() {
        let entry = OcapEntry {
            nation: NationId("fx-nation-01".into()),
            agreement: None,
            mode: PossessionMode::ReferenceOnly {
                hash: Digest32::derive("TEST/ocap", b"dataset"),
                locator: "https://nation.example/ref/01".into(),
            },
            scope: SubjectScope::default(),
            rights: BTreeSet::new(),
        };
        let err = check_sovereign(&entry).unwrap_err();
        assert_eq!(err.code(), REF_410);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn sovereign_tokened_reference_only() {
        let root = temp_root("ocap");
        let cas = IngestCasStore::new(&root);
        let before = cas.object_count();
        let agreement = Digest32::derive("TEST/ocap-token", b"signed-agreement");
        let hash = Digest32::derive("TEST/ocap-data", b"remote-only");
        let entry = OcapEntry {
            nation: NationId("fx-nation-01".into()),
            agreement: Some(agreement),
            mode: PossessionMode::ReferenceOnly {
                hash,
                locator: "https://nation.example/ref/01".into(),
            },
            scope: SubjectScope::default(),
            rights: BTreeSet::from(["read-reference".to_owned()]),
        };
        let receipt = check_sovereign(&entry).unwrap();
        assert_eq!(receipt.agreement, agreement);
        assert_eq!(receipt.hash, hash);
        assert_eq!(cas.object_count(), before); // zero CAS objects added
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn uncertain_match_holds_staging() {
        let dict = test_dict();
        // 2-token proper sub-run of 4-token "North Ridge Forestry Group" -> uncertain hold.
        let r_two = scan([(1, "adjacent to north ridge tract")], &dict);
        assert!(r_two.is_uncertain_only());
        assert_eq!(r_two.uncertain_hits, 1);

        // Single-token partial -> neither hit nor uncertain.
        let r_one = scan([(1, "heading north today")], &dict);
        assert!(r_one.is_clean());
    }

    #[test]
    fn dictionary_normalize_whole_token() {
        let dict = test_dict();
        // Fullwidth + multiple spaces + em-dash + period -> matches "acme timber co".
        let hit = scan([(1, "ＡＣＭＥ  Timber—Co.")], &dict);
        assert_eq!(hit.entity_hits, 1);
        // Substring inside a longer word is NOT a whole-token hit.
        let miss = scan([(1, "superacme timberworks company")], &dict);
        assert!(miss.is_clean());
    }

    #[test]
    fn dictionary_format() {
        let d = test_dict();
        assert_eq!(d.entry_count(), 4);
        assert_eq!(d.field_count(), 3);

        let bad_class = b"[[entry]]\ntext = \"Foo Bar\"\nclass = \"other\"\n";
        assert_eq!(
            parse_dictionary("bad.toml", bad_class).unwrap_err().code(),
            REF_218
        );

        let inline_tbl = b"entry = [{ text = \"Foo\", class = \"entity\" }]\n";
        assert_eq!(
            parse_dictionary("inline.toml", inline_tbl).unwrap_err().code(),
            REF_527
        );
    }

    #[test]
    fn address_field_residue_265() {
        let dict = test_dict();
        let err = check_undeclared_fields(&["parcel_id", "mail_addr"], &dict).unwrap_err();
        assert_eq!(err.code(), REF_265);
        assert_eq!(err.exit().0, 7);
        assert!(!err.to_string().contains("mail_addr"));
    }

    #[test]
    fn markers_by_family() {
        let mk = |key: &str, flags: &[StatutoryFlag]| -> SourceRow {
            let mut label = Label::public();
            label.statutory.extend(flags.iter().copied());
            SourceRow {
                key: key.into(),
                publisher: "USFS".into(),
                canonical_url: "https://example.gov/x".into(),
                terms_url: "https://example.gov/terms".into(),
                licence: LicenceTier::T1PublicDomain,
                confidentiality: label,
                products: Vec::new(),
                mvc_tier: None,
                dialect_id: None,
                proxy_for: Vec::new(),
                gotchas: Vec::new(),
            }
        };
        assert_eq!(check_markers(&mk("usfs.fiadb.ga", &[])).unwrap_err().code(), REF_218);
        check_markers(&mk("usfs.fiadb.ga", &[StatutoryFlag::FiaTpoProtected])).unwrap();
        // POP_EVAL tables carry no statutory marker.
        check_markers(&mk("usfs.fiadb.pop_eval", &[])).unwrap();
        assert_eq!(check_markers(&mk("state.parcels.tx", &[])).unwrap_err().code(), REF_218);
        check_markers(&mk("state.parcels.tx", &[StatutoryFlag::ParcelPiiStripped])).unwrap();
    }

    #[test]
    fn markers_copied_from_record() {
        let mk_rec = |id: &str, flag: StatutoryFlag| {
            let mut label = Label::public();
            label.statutory.insert(flag);
            DataSourceRecord {
                source_id: id.into(),
                canonical_url: "https://example.gov/d".into(),
                retrieved: RecordTime {
                    lo: ForestTime::from_micros(0),
                    hi: ForestTime::from_micros(0),
                    evidence: TimeEvidence {
                        source: TimeSource::HostClock,
                        receipt: None,
                    },
                },
                content_sha256: Sha256([1; 32]),
                terms_url: "https://example.gov/t".into(),
                terms_sha256: Sha256([2; 32]),
                vintage_tag: "2026".into(),
                products: Vec::new(),
                coverage_mask_ref: None,
                licence: LicenceTier::T1PublicDomain,
                confidentiality: label,
                mvc_tier: MvcTier::Mvc0Wedge,
                dialect_id: "fx.v1".into(),
            }
        };
        let a = mk_rec("usfs.fiadb.2026", StatutoryFlag::FiaTpoProtected);
        let b = mk_rec("state.parcels.2026", StatutoryFlag::ParcelPiiStripped);
        let joined = union_statutory_markers(&[&a, &b]);
        assert_eq!(
            joined,
            BTreeSet::from([StatutoryFlag::FiaTpoProtected, StatutoryFlag::ParcelPiiStripped])
        );
    }

    #[test]
    fn restricted_raw_never_staged() {
        let root = temp_root("raw-never-staged");
        let spec = JoinSpec {
            left_source_id: "usfs.fiadb.ga.2025".into(),
            left_fields: vec!["PLT_CN".into()],
            right_source_id: "usda.naip.ga.2025".into(),
            right_fields: vec!["band".into()],
            key_kind: JoinKeyKind::Coordinate,
            internal_only: false,
            restricted_microdata: false,
        };
        assert_eq!(check_join(&spec).unwrap_err().code(), REF_252);
        assert!(!root.join("staging").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn envelope_hygiene_prop_10k() {
        let dict = test_dict();
        let forbidden = ["acme", "timber", "jane", "evergreen", "terrace", "ridge"];
        let snippets = [
            "Acme Timber Co",
            "Jane Example",
            "742 Evergreen Terrace",
            "North Ridge Forestry Group",
            "benign pine stand",
            "north ridge road",
        ];
        let key = [PROP_SEED as u32, (PROP_SEED >> 32) as u32];
        for case in 0u64..10_000 {
            let blk = philox4x32_10([case as u32, (case >> 32) as u32, 0, 0], key);
            let s = snippets[(blk[0] as usize) % snippets.len()];
            let rows = vec![EmittedRow {
                row: case + 1,
                state: RowState::Emitted,
                cells: vec![EmittedCell::Text(Untrusted(s.into()))],
            }];
            if let Err((_, err)) = scan_emitted_parcel_residue(&["txt"], &rows, &dict) {
                let text = format!("{err:?}").to_ascii_lowercase();
                for tok in forbidden {
                    assert!(!text.contains(tok), "leaked `{tok}` seed={PROP_SEED:#x} case={case}");
                }
            }
            if let Err(err) = check_synthetic_names(&[s], &dict, &Label::public()) {
                let text = format!("{err:?}").to_ascii_lowercase();
                for tok in forbidden {
                    assert!(!text.contains(tok), "leaked `{tok}` seed={PROP_SEED:#x} case={case}");
                }
            }
        }
    }
}
