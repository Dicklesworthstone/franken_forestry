//! Appendix F.1 `FMT-ORALIC-1` Oracle licence decision log and source SBOM validator
//! (`BD-106`, ingest closure, layer V, B3D-WP-03-20, -40, -44).
//!
//! Error-code partition (`B3D-WP-03-20`):
//! - `FFOREST-REF-527` (exit 8): TOML construct outside the §30.6 subset.
//! - `FFOREST-REF-218` (exit 8): semantic `FMT-ORALIC-1` error (unknown key, missing required key,
//!   unknown `decision` or `disposition` tag, malformed SHA-256 or 40-hex `source_rev`, duplicate
//!   entries, or `disposition = "cleared"` under a `Pending`/`Hold` OPEN decision), naming file,
//!   line, and key in the refusal locator.
//! - `FFOREST-REF-526` (exit 6): `[[build]]` row `source_rev` absent from `oracle-sbom.toml`
//!   (`B3D-WP-03-44`; compares `source_rev` only, never builds or invokes FVS).
//! - `FFOREST-REF-264` (exit 7): raw protected T3 payload bytes in a candidate export (delegated
//!   to `BD-093` S0 `verify_export`).
//! - Never emits `FFOREST-REF-269` (`G-RIDER` stays with `BD-015`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use fforest_core::authz::Label;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{
    DataSourceRecord, ExportBundle, ExportKind, ExportMember, ExportReceipt, IsolationBoundary,
    LicenceTier, MvcTier, ProductPolicy, ValidationCorpusManifest, admit, join_sets, verbatim_scan,
    verify_export,
};
use fforest_core::ids::Sha256;
use fforest_core::refusal::{REF_218, REF_264, REF_526, REF_527, Refusal};
use fforest_core::registry::{self, Table, Value as TomlValue};
use fforest_core::sha256::sha256;
use fforest_core::time::{CivilDate, ForestTime, RecordTime, TimeEvidence, TimeSource};

/// Verified §30.7 SHA-256 of the 51-line asupersync licence rider (`LICENSE:12–62`, LF bytes).
pub const ASUPERSYNC_RIDER_SHA256: &str =
    "f96c1ed70c33ff04100c64c15be59c886a39fd3c2b4ea0bef3f886c587e60053";

/// Required 8-hex commit prefix for FVS tag `2027.1.1` (C009).
pub const FVS_2027_1_1_REV_PREFIX: &str = "5315d09e";

fn sanitize_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "unknown".to_owned()
    } else {
        out
    }
}

fn r218(file: &str, line: usize, key: &str) -> Refusal {
    let f = sanitize_segment(file);
    let k = sanitize_segment(key);
    let loc = format!("oralic/{f}/line={line}/key={k}");
    Refusal::at(REF_218, &loc).expect("valid oralic 218 locator")
}

fn r527(file: &str, line: usize) -> Refusal {
    let f = sanitize_segment(file);
    let loc = format!("oralic/{f}/line={line}/subset");
    Refusal::at(REF_527, &loc).expect("valid oralic 527 locator")
}

fn r526(file: &str, line: usize, rev: &str) -> Refusal {
    let f = sanitize_segment(file);
    let r = sanitize_segment(rev);
    let loc = format!("oralic/{f}/line={line}/source_rev={r}");
    Refusal::at(REF_526, &loc).expect("valid oralic 526 locator")
}

fn nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

fn parse_lower_sha256(hex: &str, file: &str, line: usize, key: &str) -> Result<Sha256, Refusal> {
    let bytes = hex.as_bytes();
    if bytes.len() != 64 {
        return Err(r218(file, line, key));
    }
    let mut out = [0u8; 32];
    for (slot, pair) in out.iter_mut().zip(bytes.as_chunks::<2>().0.iter()) {
        let hi = nibble(pair[0]).ok_or_else(|| r218(file, line, key))?;
        let lo = nibble(pair[1]).ok_or_else(|| r218(file, line, key))?;
        *slot = (hi << 4) | lo;
    }
    Ok(Sha256(out))
}

fn validate_lower_hex_40(rev: &str, file: &str, line: usize, key: &str) -> Result<(), Refusal> {
    if rev.len() != 40 || !rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(r218(file, line, key));
    }
    Ok(())
}

/// Find the 1-based line number of `key` inside `toml_text` offset by `base_line` (1-based line
/// of the first byte of `toml_text`). Optionally scans starting after the `nth` occurrence of
/// `section_header` (e.g. `"[[component]]"`).
fn find_key_line(
    toml_text: &str,
    base_line: usize,
    section_header: Option<(&str, usize)>,
    key: &str,
) -> usize {
    let mut section_idx: isize = -1;
    let mut section_start_line = base_line;
    for (i, raw_line) in toml_text.lines().enumerate() {
        let line_no = base_line + i;
        let trimmed = raw_line.trim();
        if let Some((hdr, want)) = section_header {
            if trimmed == hdr {
                section_idx += 1;
                if section_idx as usize == want {
                    section_start_line = line_no;
                }
                continue;
            }
            if section_idx < 0 || (section_idx as usize) != want {
                continue;
            }
        }
        if let Some(rest) = trimmed.strip_prefix(key) {
            let after = rest.trim_start();
            if after.starts_with('=') {
                return line_no;
            }
        }
    }
    section_start_line
}

/// Parse TOML strictly inside the §30.6 subset (`REF_527` on violation).
fn parse_subset(file: &str, base_line: usize, bytes: &[u8]) -> Result<registry::Document, Refusal> {
    registry::parse(file, bytes).map_err(|_| r527(file, base_line))
}

fn req_nonempty_str(
    tbl: &Table,
    key: &str,
    file: &str,
    toml_text: &str,
    base_line: usize,
    section: Option<(&str, usize)>,
) -> Result<(String, usize), Refusal> {
    let line = find_key_line(toml_text, base_line, section, key);
    match tbl.get(key) {
        Some(TomlValue::Str(s)) if !s.trim().is_empty() => Ok((s.clone(), line)),
        _ => Err(r218(file, line, key)),
    }
}

/// Decision state of an App. F.1 `FMT-ORALIC-1` OPEN item.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum OpenDecisionState {
    Pending,
    Hold,
    Cleared,
}

impl OpenDecisionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Hold => "Hold",
            Self::Cleared => "Cleared",
        }
    }

    fn parse(s: &str, file: &str, line: usize) -> Result<Self, Refusal> {
        match s {
            "Pending" => Ok(Self::Pending),
            "Hold" => Ok(Self::Hold),
            "Cleared" => Ok(Self::Cleared),
            _ => Err(r218(file, line, "decision")),
        }
    }
}

/// Parsed `FMT-ORALIC-1` decision block (verbatim App. F.1 keys).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecisionBlock {
    pub open_id: String,
    pub owner: String,
    pub due: String,
    pub decision: OpenDecisionState,
    pub scope: String,
    pub evidence_sha256: Sha256,
}

impl DecisionBlock {
    fn to_p8_value(&self) -> Value {
        obj([
            ("decision", Value::str(self.decision.as_str())),
            ("due", Value::str(&self.due)),
            ("evidence_sha256", self.evidence_sha256.to_value()),
            ("open_id", Value::str(&self.open_id)),
            ("owner", Value::str(&self.owner)),
            ("scope", Value::str(&self.scope)),
        ])
    }
}

/// Disposition of an `oracle-sbom.toml` `[[component]]` row.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ComponentDisposition {
    Held,
    Cleared,
}

impl ComponentDisposition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Held => "held",
            Self::Cleared => "cleared",
        }
    }

    fn parse(s: &str, file: &str, line: usize) -> Result<Self, Refusal> {
        match s {
            "held" => Ok(Self::Held),
            "cleared" => Ok(Self::Cleared),
            _ => Err(r218(file, line, "disposition")),
        }
    }
}

/// One `[[component]]` row in `docs/delivery/oracle-sbom.toml` (`FMT-ORALIC-1`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SbomComponent {
    pub name: String,
    pub version: String,
    pub source_rev: String,
    pub terms_sha256: Sha256,
    pub disposition: ComponentDisposition,
}

impl SbomComponent {
    fn to_p8_value(&self) -> Value {
        obj([
            ("disposition", Value::str(self.disposition.as_str())),
            ("name", Value::str(&self.name)),
            ("source_rev", Value::str(&self.source_rev)),
            ("terms_sha256", self.terms_sha256.to_value()),
            ("version", Value::str(&self.version)),
        ])
    }
}

/// One `[[build]]` row in `docs/delivery/fvs-linux-build.toml` (consumed/stubbed here; owned by `BD-153`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildReceiptRow {
    pub source_rev: String,
    pub recipe_sha256: Sha256,
    pub image_sha256: Sha256,
    pub binary_sha256: Sha256,
}

/// Effective policy defaults derived from `OPEN-GROW-13` and `OPEN-SUB-RIDER` states.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpenDefaults {
    pub oracle_subprocess_allowed: bool,
    pub nvel_lift_allowed: bool,
    pub binary_export_allowed: bool,
    pub open_sub_rider_open: bool,
}

impl OpenDefaults {
    fn to_p8_value(self) -> Value {
        obj([
            ("binary_export_allowed", Value::Bool(self.binary_export_allowed)),
            ("nvel_lift_allowed", Value::Bool(self.nvel_lift_allowed)),
            ("open_sub_rider_open", Value::Bool(self.open_sub_rider_open)),
            (
                "oracle_subprocess_allowed",
                Value::Bool(self.oracle_subprocess_allowed),
            ),
        ])
    }
}

/// Sorted deterministic `FMT-ORALIC-1` verification report (`BD-106`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OralicReport {
    /// Sorted by `open_id`.
    pub decisions: Vec<DecisionBlock>,
    /// Sorted by `name` (then `version`, `source_rev`).
    pub components: Vec<SbomComponent>,
    /// Verified build `source_rev` pins matched against `components`, sorted unique.
    pub verified_build_revs: Vec<String>,
    pub defaults: OpenDefaults,
}

impl OralicReport {
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        let val = obj([
            (
                "components",
                Value::Array(self.components.iter().map(SbomComponent::to_p8_value).collect()),
            ),
            (
                "decisions",
                Value::Array(self.decisions.iter().map(DecisionBlock::to_p8_value).collect()),
            ),
            ("defaults", self.defaults.to_p8_value()),
            (
                "verified_build_revs",
                Value::Array(self.verified_build_revs.iter().map(Value::str).collect()),
            ),
        ]);
        canonical::encode(&val).map_err(|_| r218("oralic_report", 1, "p8"))
    }
}

/// Extract the single fenced ```` ```toml ```` `FMT-ORALIC-1` block from a Markdown decision file
/// (`OPEN-GROW-13.md` / `OPEN-SUB-RIDER.md`), returning `(block_text, first_content_line_1based)`.
pub fn extract_single_toml_block(file: &str, md: &str) -> Result<(String, usize), Refusal> {
    let mut blocks: Vec<(String, usize)> = Vec::new();
    let mut in_toml = false;
    let mut start_line = 1usize;
    let mut buf = String::new();

    for (i, raw_line) in md.lines().enumerate() {
        let line_no = i + 1;
        let trimmed = raw_line.trim();
        if !in_toml {
            if trimmed == "```toml" || trimmed == "``` toml" {
                in_toml = true;
                start_line = line_no + 1;
                buf.clear();
            }
        } else if trimmed == "```" {
            blocks.push((std::mem::take(&mut buf), start_line));
            in_toml = false;
        } else {
            buf.push_str(raw_line.trim_end_matches('\r'));
            buf.push('\n');
        }
    }
    if in_toml {
        return Err(r218(file, start_line, "unclosed_toml_fence"));
    }
    if blocks.len() != 1 {
        return Err(r218(file, 1, "decision_block_count"));
    }
    Ok(blocks.remove(0))
}

/// Parse a raw TOML `FMT-ORALIC-1` decision block starting at `base_line` (1-based).
pub fn parse_decision_block(
    file: &str,
    base_line: usize,
    toml_bytes: &[u8],
) -> Result<DecisionBlock, Refusal> {
    let text = std::str::from_utf8(toml_bytes).map_err(|_| r218(file, base_line, "utf8"))?;
    let doc = parse_subset(file, base_line, toml_bytes)?;
    for (k, _) in &doc.root.entries {
        if !matches!(
            k.as_str(),
            "open_id" | "owner" | "due" | "decision" | "scope" | "evidence_sha256"
        ) {
            let line = find_key_line(text, base_line, None, k);
            return Err(r218(file, line, k));
        }
    }
    let (open_id, _) = req_nonempty_str(&doc.root, "open_id", file, text, base_line, None)?;
    let (owner, _) = req_nonempty_str(&doc.root, "owner", file, text, base_line, None)?;
    let (due, _) = req_nonempty_str(&doc.root, "due", file, text, base_line, None)?;
    let (dec_str, dec_line) =
        req_nonempty_str(&doc.root, "decision", file, text, base_line, None)?;
    let decision = OpenDecisionState::parse(&dec_str, file, dec_line)?;
    let (scope, _) = req_nonempty_str(&doc.root, "scope", file, text, base_line, None)?;
    let (sha_str, sha_line) =
        req_nonempty_str(&doc.root, "evidence_sha256", file, text, base_line, None)?;
    let evidence_sha256 = parse_lower_sha256(&sha_str, file, sha_line, "evidence_sha256")?;

    Ok(DecisionBlock {
        open_id,
        owner,
        due,
        decision,
        scope,
        evidence_sha256,
    })
}

/// Parse a Markdown decision file (`OPEN-GROW-13.md` / `OPEN-SUB-RIDER.md`) containing rationale
/// and exactly one `FMT-ORALIC-1` `toml` block.
pub fn parse_decision_markdown(file: &str, bytes: &[u8]) -> Result<DecisionBlock, Refusal> {
    let md = std::str::from_utf8(bytes).map_err(|_| r218(file, 1, "utf8"))?;
    let (block, base_line) = extract_single_toml_block(file, md)?;
    parse_decision_block(file, base_line, block.as_bytes())
}

/// Parse `docs/delivery/oracle-sbom.toml` (`[[component]]` rows, `FMT-ORALIC-1`).
pub fn parse_sbom_toml(file: &str, bytes: &[u8]) -> Result<Vec<SbomComponent>, Refusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| r218(file, 1, "utf8"))?;
    let doc = parse_subset(file, 1, bytes)?;
    for (k, _) in &doc.root.entries {
        if k != "component" {
            let line = find_key_line(text, 1, None, k);
            return Err(r218(file, line, k));
        }
    }
    let Some(TomlValue::Array(items)) = doc.root.get("component") else {
        return Err(r218(file, 1, "component"));
    };
    if items.is_empty() {
        return Err(r218(file, 1, "component"));
    }

    let mut out = Vec::with_capacity(items.len());
    let mut seen = BTreeSet::new();
    for (idx, item) in items.iter().enumerate() {
        let sec = Some(("[[component]]", idx));
        let TomlValue::Table(tbl) = item else {
            return Err(r218(file, 1, "component"));
        };
        for (k, _) in &tbl.entries {
            if !matches!(
                k.as_str(),
                "name" | "version" | "source_rev" | "terms_sha256" | "disposition"
            ) {
                let line = find_key_line(text, 1, sec, k);
                return Err(r218(file, line, k));
            }
        }
        let (name, name_line) = req_nonempty_str(tbl, "name", file, text, 1, sec)?;
        let (version, _) = req_nonempty_str(tbl, "version", file, text, 1, sec)?;
        let (source_rev, rev_line) = req_nonempty_str(tbl, "source_rev", file, text, 1, sec)?;
        validate_lower_hex_40(&source_rev, file, rev_line, "source_rev")?;
        let (terms_hex, terms_line) = req_nonempty_str(tbl, "terms_sha256", file, text, 1, sec)?;
        let terms_sha256 = parse_lower_sha256(&terms_hex, file, terms_line, "terms_sha256")?;
        let (disp_str, disp_line) = req_nonempty_str(tbl, "disposition", file, text, 1, sec)?;
        let disposition = ComponentDisposition::parse(&disp_str, file, disp_line)?;
        if !seen.insert(name.clone()) {
            return Err(r218(file, name_line, "name"));
        }
        out.push(SbomComponent {
            name,
            version,
            source_rev,
            terms_sha256,
            disposition,
        });
    }
    Ok(out)
}

/// Parse `docs/delivery/fvs-linux-build.toml`-shaped stub receipt (`[[build]]` rows).
pub fn parse_builds_toml(
    file: &str,
    bytes: &[u8],
) -> Result<Vec<(BuildReceiptRow, usize)>, Refusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| r218(file, 1, "utf8"))?;
    let doc = parse_subset(file, 1, bytes)?;
    for (k, _) in &doc.root.entries {
        if k != "build" {
            let line = find_key_line(text, 1, None, k);
            return Err(r218(file, line, k));
        }
    }
    let Some(TomlValue::Array(items)) = doc.root.get("build") else {
        return Err(r218(file, 1, "build"));
    };
    let mut out = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let sec = Some(("[[build]]", idx));
        let TomlValue::Table(tbl) = item else {
            return Err(r218(file, 1, "build"));
        };
        for (k, _) in &tbl.entries {
            if !matches!(
                k.as_str(),
                "source_rev" | "recipe_sha256" | "image_sha256" | "binary_sha256"
            ) {
                let line = find_key_line(text, 1, sec, k);
                return Err(r218(file, line, k));
            }
        }
        let (source_rev, rev_line) = req_nonempty_str(tbl, "source_rev", file, text, 1, sec)?;
        validate_lower_hex_40(&source_rev, file, rev_line, "source_rev")?;
        let (rec_hex, rec_line) = req_nonempty_str(tbl, "recipe_sha256", file, text, 1, sec)?;
        let recipe_sha256 = parse_lower_sha256(&rec_hex, file, rec_line, "recipe_sha256")?;
        let (img_hex, img_line) = req_nonempty_str(tbl, "image_sha256", file, text, 1, sec)?;
        let image_sha256 = parse_lower_sha256(&img_hex, file, img_line, "image_sha256")?;
        let (bin_hex, bin_line) = req_nonempty_str(tbl, "binary_sha256", file, text, 1, sec)?;
        let binary_sha256 = parse_lower_sha256(&bin_hex, file, bin_line, "binary_sha256")?;
        out.push((
            BuildReceiptRow {
                source_rev,
                recipe_sha256,
                image_sha256,
                binary_sha256,
            },
            rev_line,
        ));
    }
    Ok(out)
}

/// Pure byte-slice variant of [`check_oralic`].
///
/// Enforces:
/// 1. Strict §30.6 TOML subset (`527`) and semantic `FMT-ORALIC-1` schema (`218`, file/line/key).
/// 2. No `disposition = "cleared"` component while `OPEN-GROW-13` is not `Cleared` (`218`).
/// 3. Every `[[build]].source_rev` matches an SBOM `[[component]].source_rev` (`526`, exit 6).
/// 4. Deterministic sorting by `open_id`, then component `name`.
pub fn check_oralic_bytes(
    decisions: &[(&str, &[u8])],
    sbom: (&str, &[u8]),
    builds: Option<(&str, &[u8])>,
) -> Result<OralicReport, Refusal> {
    let mut parsed_decisions = Vec::with_capacity(decisions.len());
    let mut seen_open = BTreeSet::new();
    for &(name, raw) in decisions {
        let block = parse_decision_markdown(name, raw)?;
        if !seen_open.insert(block.open_id.clone()) {
            return Err(r218(name, 1, "open_id"));
        }
        parsed_decisions.push(block);
    }
    parsed_decisions.sort_by(|a, b| a.open_id.cmp(&b.open_id));

    let grow13_cleared = parsed_decisions
        .iter()
        .find(|d| d.open_id == "OPEN-GROW-13")
        .is_some_and(|d| d.decision == OpenDecisionState::Cleared);
    let rider_open = parsed_decisions
        .iter()
        .find(|d| d.open_id == "OPEN-SUB-RIDER")
        .is_none_or(|d| d.decision != OpenDecisionState::Cleared);

    let sbom_text = std::str::from_utf8(sbom.1).map_err(|_| r218(sbom.0, 1, "utf8"))?;
    let mut components = parse_sbom_toml(sbom.0, sbom.1)?;
    for (idx, comp) in components.iter().enumerate() {
        if comp.disposition == ComponentDisposition::Cleared && !grow13_cleared {
            let line = find_key_line(sbom_text, 1, Some(("[[component]]", idx)), "disposition");
            return Err(r218(sbom.0, line, "disposition"));
        }
    }

    let sbom_revs: BTreeSet<&str> = components.iter().map(|c| c.source_rev.as_str()).collect();
    let mut verified_revs: BTreeSet<String> = BTreeSet::new();
    if let Some((b_name, b_bytes)) = builds {
        let rows = parse_builds_toml(b_name, b_bytes)?;
        for (row, rev_line) in rows {
            if !sbom_revs.contains(row.source_rev.as_str()) {
                return Err(r526(b_name, rev_line, &row.source_rev));
            }
            verified_revs.insert(row.source_rev);
        }
    }

    components.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.version.cmp(&b.version))
            .then_with(|| a.source_rev.cmp(&b.source_rev))
    });

    let nvel_cleared = grow13_cleared
        && components
            .iter()
            .find(|c| c.name == "NVEL")
            .is_some_and(|c| c.disposition == ComponentDisposition::Cleared);
    let fvs_cleared = grow13_cleared
        && components
            .iter()
            .find(|c| c.name == "FVS")
            .is_some_and(|c| c.disposition == ComponentDisposition::Cleared);

    Ok(OralicReport {
        decisions: parsed_decisions,
        components,
        verified_build_revs: verified_revs.into_iter().collect(),
        defaults: OpenDefaults {
            oracle_subprocess_allowed: true,
            nvel_lift_allowed: nvel_cleared,
            binary_export_allowed: fvs_cleared && nvel_cleared,
            open_sub_rider_open: rider_open,
        },
    })
}

/// Validate on-disk App. F.1 `FMT-ORALIC-1` files (`BD-106`, `B3D-WP-03-44`).
///
/// Reads text files only; never links, builds, fetches, or spawns FVS.
pub fn check_oralic(
    decisions: &[&Path],
    sbom: &Path,
    builds: Option<&Path>,
) -> Result<OralicReport, Refusal> {
    let mut dec_bufs: Vec<(String, Vec<u8>)> = Vec::with_capacity(decisions.len());
    for p in decisions {
        let label = path_label(p);
        let bytes = fs::read(p).map_err(|_| r218(&label, 1, "read"))?;
        dec_bufs.push((label, bytes));
    }
    let dec_refs: Vec<(&str, &[u8])> = dec_bufs
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();

    let sbom_label = path_label(sbom);
    let sbom_bytes = fs::read(sbom).map_err(|_| r218(&sbom_label, 1, "read"))?;

    let build_buf = match builds {
        Some(p) => {
            let label = path_label(p);
            let bytes = fs::read(p).map_err(|_| r218(&label, 1, "read"))?;
            Some((label, bytes))
        }
        None => None,
    };
    let build_ref = build_buf
        .as_ref()
        .map(|(n, b)| (n.as_str(), b.as_slice()));

    check_oralic_bytes(&dec_refs, (&sbom_label, &sbom_bytes), build_ref)
}

fn path_label(p: &Path) -> String {
    p.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("oralic")
        .to_owned()
}

/// Classify a candidate export against held SBOM components through `BD-093`'s S0 `verify_export`
/// (`G-DATA-LIC`) and `verbatim_scan` (`max_verbatim_bytes = 0` for held raw T3 source/binary bytes).
///
/// Scoped metadata (decision blocks, SBOM rows, stub build receipt digests, `license.txt` hash)
/// passes; any member matching or containing raw protected T3 payload bytes under a `held`
/// component refuses `FFOREST-REF-264` (`T3BoundaryBreach`, exit 7). Never emits `269`.
pub fn classify_oralic_export(
    components: &[SbomComponent],
    held_raw_payloads: &BTreeMap<String, Vec<u8>>,
    candidate_members: &[(&str, &[u8])],
    max_verbatim_bytes: usize,
) -> Result<ExportReceipt, Refusal> {
    let day = CivilDate::new(2026, 1, 15).expect("valid date");
    let ft = ForestTime::from_civil(day, 0).expect("valid time");
    let rt = RecordTime::new(
        ft,
        ft,
        TimeEvidence {
            source: TimeSource::Mirror,
            receipt: None,
        },
    )
    .expect("valid bounds");

    let mut sources = Vec::new();
    let mut raw_source_digests = BTreeMap::new();
    let mut joined = fforest_core::data_contract::LicenceSet::empty();

    for comp in components {
        if comp.disposition != ComponentDisposition::Held {
            continue;
        }
        let sid = format!("oracle.{}.{}", comp.name.to_ascii_lowercase(), comp.version);
        let raw_bytes = held_raw_payloads.get(&comp.name);
        let content_sha = raw_bytes
            .map(|b| sha256(b))
            .unwrap_or_else(|| sha256(comp.source_rev.as_bytes()));
        if raw_bytes.is_some() {
            raw_source_digests.insert(sid.clone(), content_sha);
        }
        let rec = DataSourceRecord {
            source_id: sid,
            canonical_url: format!("https://oracle.example.invalid/{}", comp.name),
            retrieved: rt,
            content_sha256: content_sha,
            terms_url: format!("https://oracle.example.invalid/{}/license.txt", comp.name),
            terms_sha256: comp.terms_sha256,
            vintage_tag: comp.version.clone(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::SubprocessOnly,
                max_verbatim_bytes,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "oracle.sbom.v1".to_owned(),
        };
        let admitted = admit(&rec, &ProductPolicy::PublicCore, &[], day)?;
        joined = join_sets(&joined, &admitted)?;
        sources.push(rec);
    }

    let members: Vec<ExportMember> = candidate_members
        .iter()
        .map(|(name, bytes)| ExportMember {
            name: (*name).to_owned(),
            kind: ExportKind::Facts,
            source_ids: Vec::new(),
            bytes: (*bytes).to_vec(),
        })
        .collect();

    // Check verbatim substrings and raw binary subsequence matches against held payloads.
    for comp in components {
        if comp.disposition != ComponentDisposition::Held {
            continue;
        }
        if let Some(protected) = held_raw_payloads.get(&comp.name) {
            if protected.is_empty() {
                continue;
            }
            for m in &members {
                verbatim_scan(&m.bytes, protected, max_verbatim_bytes)?;
                if protected.len() <= m.bytes.len()
                    && m.bytes
                        .windows(protected.len())
                        .any(|w| w == protected.as_slice())
                {
                    return Err(
                        Refusal::at(REF_264, "oralic.export.raw_t3_binary").expect("ref 264"),
                    );
                }
            }
        }
    }

    let manifest = ValidationCorpusManifest {
        corpus_id: "mvc0-2026-01-15".to_owned(),
        tier: MvcTier::Mvc0Wedge,
        synthetic: true,
        sources,
        licences: joined,
        notice_bundle_sha256: None,
        compiled_landbase_digests: Vec::new(),
        analog_mill_universe: None,
        terrain_thresholds: None,
        pair_corpora: Vec::new(),
    };
    let bundle = ExportBundle {
        policy: ProductPolicy::PublicCore,
        as_of: ft,
        members,
        raw_source_digests,
    };
    verify_export(&manifest, &bundle, None, None, &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const COMMITTED_RIDER_MD: &[u8] =
        include_bytes!("../../../../../docs/delivery/OPEN-SUB-RIDER.md");

    fn fixture_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/oralic")
    }

    fn grow13_md(decision: &str) -> String {
        format!(
            "# OPEN-GROW-13 fixture\n\nRationale text covering license.txt:14-20.\n\n```toml\nopen_id = \"OPEN-GROW-13\"\nowner = \"owner with counsel\"\ndue = \"M0\"\ndecision = \"{decision}\"\nscope = \"FVS 2027.1.1 subprocess Oracle and NVEL carve-out\"\nevidence_sha256 = \"{}\"\n```\n",
            "a".repeat(64)
        )
    }

    fn rider_md(decision: &str) -> String {
        format!(
            "# OPEN-SUB-RIDER fixture\n\nRationale text covering LICENSE:12-62.\n\n```toml\nopen_id = \"OPEN-SUB-RIDER\"\nowner = \"owner (LICENSE:3)\"\ndue = \"M0\"\ndecision = \"{decision}\"\nscope = \"asupersync v0.7.0 rider application\"\nevidence_sha256 = \"{ASUPERSYNC_RIDER_SHA256}\"\n```\n"
        )
    }

    fn sample_sbom(fvs_disp: &str, nvel_disp: &str) -> String {
        let rev = format!("{FVS_2027_1_1_REV_PREFIX}{}", "0".repeat(32));
        format!(
            "[[component]]\nname = \"FVS\"\nversion = \"2027.1.1\"\nsource_rev = \"{rev}\"\nterms_sha256 = \"{}\"\ndisposition = \"{fvs_disp}\"\n\n[[component]]\nname = \"NVEL\"\nversion = \"2027.1.1\"\nsource_rev = \"{rev}\"\nterms_sha256 = \"{}\"\ndisposition = \"{nvel_disp}\"\n",
            "b".repeat(64),
            "c".repeat(64)
        )
    }

    fn sample_build(rev: &str, fill: &str) -> String {
        format!(
            "[[build]]\nsource_rev = \"{rev}\"\nrecipe_sha256 = \"{}\"\nimage_sha256 = \"{}\"\nbinary_sha256 = \"{}\"\n",
            fill.repeat(64),
            fill.repeat(64),
            fill.repeat(64)
        )
    }

    #[test]
    fn decision_block_roundtrip() {
        let g = parse_decision_markdown("OPEN-GROW-13.md", grow13_md("Pending").as_bytes())
            .expect("parse grow13");
        assert_eq!(g.open_id, "OPEN-GROW-13");
        assert_eq!(g.due, "M0");
        assert_eq!(g.decision, OpenDecisionState::Pending);

        let r = parse_decision_markdown("OPEN-SUB-RIDER.md", rider_md("Hold").as_bytes())
            .expect("parse rider");
        assert_eq!(r.open_id, "OPEN-SUB-RIDER");
        assert_eq!(r.decision, OpenDecisionState::Hold);
    }

    #[test]
    fn committed_open_sub_rider_parses() {
        let r = parse_decision_markdown("OPEN-SUB-RIDER.md", COMMITTED_RIDER_MD)
            .expect("committed OPEN-SUB-RIDER.md parses");
        assert_eq!(r.open_id, "OPEN-SUB-RIDER");
        assert_eq!(r.due, "M0");
        assert_eq!(r.decision, OpenDecisionState::Pending);
        assert_eq!(
            r.evidence_sha256,
            parse_lower_sha256(ASUPERSYNC_RIDER_SHA256, "test", 1, "sha").unwrap()
        );
    }

    #[test]
    fn unknown_key_rejected() {
        let bad_dec = format!(
            "# bad\n```toml\nopen_id = \"OPEN-GROW-13\"\nowner = \"o\"\ndue = \"M0\"\ndecision = \"Pending\"\nscope = \"s\"\nevidence_sha256 = \"{}\"\nextra_key = \"nope\"\n```\n",
            "a".repeat(64)
        );
        let err = parse_decision_markdown("OPEN-GROW-13.md", bad_dec.as_bytes()).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        let w = err.where_().as_str();
        assert!(w.contains("OPEN-GROW-13.md") && w.contains("line=9") && w.contains("extra_key"), "{w}");

        let bad_sbom = format!("{}bogus = \"x\"\n", sample_sbom("held", "held"));
        let serr = parse_sbom_toml("oracle-sbom.toml", bad_sbom.as_bytes()).unwrap_err();
        assert_eq!(serr.code(), REF_218);
        assert!(serr.where_().as_str().contains("bogus"));
        assert!(serr.where_().as_str().contains("line="));
    }

    #[test]
    fn bad_sha_rejected() {
        // 63-char hex
        let short = format!(
            "```toml\nopen_id = \"OPEN-GROW-13\"\nowner = \"o\"\ndue = \"M0\"\ndecision = \"Pending\"\nscope = \"s\"\nevidence_sha256 = \"{}\"\n```\n",
            "a".repeat(63)
        );
        assert_eq!(
            parse_decision_markdown("d.md", short.as_bytes()).unwrap_err().code(),
            REF_218
        );
        // Uppercase hex
        let upper = sample_sbom("held", "held").replace(&"b".repeat(64), &"B".repeat(64));
        assert_eq!(
            parse_sbom_toml("oracle-sbom.toml", upper.as_bytes()).unwrap_err().code(),
            REF_218
        );
    }

    #[test]
    fn held_until_cleared() {
        let sbom_cleared = sample_sbom("held", "cleared");
        let pend = grow13_md("Pending");
        let err = check_oralic_bytes(
            &[("OPEN-GROW-13.md", pend.as_bytes())],
            ("oracle-sbom.toml", sbom_cleared.as_bytes()),
            None,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        assert!(err.where_().as_str().contains("disposition"));

        let clr = grow13_md("Cleared");
        let rep = check_oralic_bytes(
            &[("OPEN-GROW-13.md", clr.as_bytes())],
            ("oracle-sbom.toml", sbom_cleared.as_bytes()),
            None,
        )
        .expect("Cleared decision allows cleared NVEL row");
        assert!(rep.defaults.nvel_lift_allowed);
        assert!(!rep.defaults.binary_export_allowed);
    }

    #[test]
    fn stub_receipt_pin_mismatch_526() {
        let dir = fixture_dir();
        let dec_g = dir.join("OPEN-GROW-13.fixture.md");
        let dec_r = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../docs/delivery/OPEN-SUB-RIDER.md");
        let sbom = dir.join("oracle-sbom.fixture.toml");
        let bad_build = dir.join("fvs-build-mismatch.fixture.toml");
        let err = check_oralic(&[dec_g.as_path(), dec_r.as_path()], &sbom, Some(&bad_build))
            .unwrap_err();
        assert_eq!(err.code(), REF_526);
        assert_eq!(err.exit().0, 6);
    }

    #[test]
    fn stub_receipt_pin_match_ok() {
        let dir = fixture_dir();
        let dec_g = dir.join("OPEN-GROW-13.fixture.md");
        let dec_r = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../docs/delivery/OPEN-SUB-RIDER.md");
        let sbom = dir.join("oracle-sbom.fixture.toml");
        let ok_build = dir.join("fvs-build-match.fixture.toml");
        let rep = check_oralic(&[dec_g.as_path(), dec_r.as_path()], &sbom, Some(&ok_build))
            .expect("matching source_rev passes without any binary");
        assert_eq!(rep.verified_build_revs.len(), 1);
        assert!(rep.verified_build_revs[0].starts_with(FVS_2027_1_1_REV_PREFIX));
    }

    #[test]
    fn raw_t3_export_264() {
        let sbom = parse_sbom_toml("s.toml", sample_sbom("held", "held").as_bytes()).unwrap();
        let protected = b"SUBROUTINE NVEL_PROTECTED_TAPER_COEFFICIENTS_CARVEOUT_BODY\n".to_vec();
        let mut raw_map = BTreeMap::new();
        raw_map.insert("NVEL".to_owned(), protected.clone());

        let err = classify_oralic_export(&sbom, &raw_map, &[("nvel_dump.f", &protected)], 16)
            .unwrap_err();
        assert_eq!(err.code(), REF_264);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn scoped_metadata_eligible() {
        let sbom_txt = sample_sbom("held", "held");
        let sbom = parse_sbom_toml("s.toml", sbom_txt.as_bytes()).unwrap();
        let mut raw_map = BTreeMap::new();
        raw_map.insert(
            "NVEL".to_owned(),
            b"SUBROUTINE NVEL_PROTECTED_TAPER_COEFFICIENTS_CARVEOUT_BODY\n".to_vec(),
        );
        let dec_txt = grow13_md("Pending");
        let receipt = classify_oralic_export(
            &sbom,
            &raw_map,
            &[
                ("OPEN-GROW-13.md", dec_txt.as_bytes()),
                ("oracle-sbom.toml", sbom_txt.as_bytes()),
                ("license_sha256.txt", b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n"),
            ],
            16,
        )
        .expect("scoped metadata export passes");
        assert_eq!(receipt.member_digests.len(), 3);
    }

    #[test]
    fn pending_applies_defaults() {
        for state in ["Pending", "Hold"] {
            let g = grow13_md(state);
            let r = rider_md(state);
            let s = sample_sbom("held", "held");
            let rep = check_oralic_bytes(
                &[
                    ("OPEN-GROW-13.md", g.as_bytes()),
                    ("OPEN-SUB-RIDER.md", r.as_bytes()),
                ],
                ("oracle-sbom.toml", s.as_bytes()),
                None,
            )
            .unwrap();
            assert!(rep.defaults.oracle_subprocess_allowed);
            assert!(!rep.defaults.nvel_lift_allowed);
            assert!(!rep.defaults.binary_export_allowed);
            assert!(rep.defaults.open_sub_rider_open);
        }
    }

    #[test]
    fn never_emits_269() {
        let g = grow13_md("Pending");
        let r = rider_md("Pending");
        let s = sample_sbom("held", "held");
        let cases: Vec<Result<OralicReport, Refusal>> = vec![
            check_oralic_bytes(&[("r.md", r.as_bytes())], ("s.toml", s.as_bytes()), None),
            check_oralic_bytes(
                &[("g.md", g.as_bytes()), ("r.md", r.as_bytes())],
                ("s.toml", b"bad = { inline = 1 }\n"),
                None,
            ),
            check_oralic_bytes(
                &[("g.md", grow13_md("Maybe").as_bytes())],
                ("s.toml", s.as_bytes()),
                None,
            ),
            check_oralic_bytes(
                &[("g.md", g.as_bytes())],
                ("s.toml", s.as_bytes()),
                Some(("b.toml", sample_build(&"f".repeat(40), "1").as_bytes())),
            ),
        ];
        for res in cases {
            if let Err(e) = res {
                assert_ne!(e.code().0, 269, "BD-106 must never emit 269");
            }
        }
    }

    #[test]
    fn semantic_errors_218() {
        let maybe = grow13_md("Maybe");
        let e1 = parse_decision_markdown("OPEN-GROW-13.md", maybe.as_bytes()).unwrap_err();
        assert_eq!(e1.code(), REF_218);
        assert_eq!(e1.exit().0, 8);
        assert!(e1.where_().as_str().contains("OPEN-GROW-13.md"));
        assert!(e1.where_().as_str().contains("line="));
        assert!(e1.where_().as_str().contains("decision"));

        let gone = sample_sbom("held", "gone");
        let e2 = parse_sbom_toml("oracle-sbom.toml", gone.as_bytes()).unwrap_err();
        assert_eq!(e2.code(), REF_218);
        assert_eq!(e2.exit().0, 8);
        assert!(e2.where_().as_str().contains("oracle-sbom.toml"));
        assert!(e2.where_().as_str().contains("line="));
        assert!(e2.where_().as_str().contains("disposition"));

        let extra = format!(
            "```toml\nopen_id = \"OPEN-GROW-13\"\nowner = \"o\"\ndue = \"M0\"\ndecision = \"Pending\"\nscope = \"s\"\nevidence_sha256 = \"{}\"\nrogue = \"1\"\n```\n",
            "a".repeat(64)
        );
        let e3 = parse_decision_markdown("dec.md", extra.as_bytes()).unwrap_err();
        assert_eq!(e3.code(), REF_218);
        assert!(e3.where_().as_str().contains("rogue"));

        let upper_sha = grow13_md("Pending").replace(&"a".repeat(64), &"A".repeat(64));
        let e4 = parse_decision_markdown("dec.md", upper_sha.as_bytes()).unwrap_err();
        assert_eq!(e4.code(), REF_218);
        assert!(e4.where_().as_str().contains("evidence_sha256"));
    }

    #[test]
    fn outside_subset_527() {
        let inline_tbl = b"component = [{ name = \"FVS\" }]\n";
        let err = parse_sbom_toml("oracle-sbom.toml", inline_tbl).unwrap_err();
        assert_eq!(err.code(), REF_527);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn stub_is_build_row_join() {
        let rev = format!("{FVS_2027_1_1_REV_PREFIX}{}", "0".repeat(32));
        let g = grow13_md("Pending");
        let s = sample_sbom("held", "held");
        // Changing all three *_sha256 fields while source_rev matches still passes.
        let b1 = sample_build(&rev, "1");
        let b2 = sample_build(&rev, "9");
        check_oralic_bytes(
            &[("g.md", g.as_bytes())],
            ("s.toml", s.as_bytes()),
            Some(("b1.toml", b1.as_bytes())),
        )
        .expect("b1 ok");
        check_oralic_bytes(
            &[("g.md", g.as_bytes())],
            ("s.toml", s.as_bytes()),
            Some(("b2.toml", b2.as_bytes())),
        )
        .expect("b2 ok");

        // Changing only source_rev refuses 526/6.
        let other_rev = format!("{FVS_2027_1_1_REV_PREFIX}{}", "f".repeat(32));
        let b_bad = sample_build(&other_rev, "1");
        let err = check_oralic_bytes(
            &[("g.md", g.as_bytes())],
            ("s.toml", s.as_bytes()),
            Some(("bad.toml", b_bad.as_bytes())),
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_526);
        assert_eq!(err.exit().0, 6);
    }

    #[test]
    fn sbom_carveout_rows_held() {
        let dir = fixture_dir();
        let dec_g = dir.join("OPEN-GROW-13.fixture.md");
        let sbom_p = dir.join("oracle-sbom.fixture.toml");
        let rep = check_oralic(&[dec_g.as_path()], &sbom_p, None).expect("fixture SBOM valid");
        let names: Vec<&str> = rep.components.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, vec!["FVS", "NVEL"]);
        for c in &rep.components {
            assert_eq!(c.disposition, ComponentDisposition::Held);
            assert!(c.source_rev.starts_with(FVS_2027_1_1_REV_PREFIX));
        }

        // Turning NVEL cleared while OPEN-GROW-13 is Pending/Hold fails with 218.
        let raw_g = fs::read(&dec_g).unwrap();
        let mutated = fs::read_to_string(&sbom_p)
            .unwrap()
            .replacen("disposition = \"held\"", "disposition = \"cleared\"", 1);
        let err = check_oralic_bytes(
            &[("OPEN-GROW-13.fixture.md", &raw_g)],
            ("oracle-sbom.fixture.toml", mutated.as_bytes()),
            None,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_218);
    }

    #[test]
    fn prop_row_order_invariant() {
        let rev = format!("{FVS_2027_1_1_REV_PREFIX}{}", "0".repeat(32));
        let g = grow13_md("Pending");
        let r = rider_md("Pending");
        let fvs = format!(
            "[[component]]\nname = \"FVS\"\nversion = \"2027.1.1\"\nsource_rev = \"{rev}\"\nterms_sha256 = \"{}\"\ndisposition = \"held\"\n",
            "b".repeat(64)
        );
        let nvel = format!(
            "[[component]]\nname = \"NVEL\"\nversion = \"2027.1.1\"\nsource_rev = \"{rev}\"\nterms_sha256 = \"{}\"\ndisposition = \"held\"\n",
            "c".repeat(64)
        );
        let ab = format!("{fvs}\n{nvel}");
        let ba = format!("{nvel}\n{fvs}");
        let rep_a = check_oralic_bytes(
            &[("g.md", g.as_bytes()), ("r.md", r.as_bytes())],
            ("s.toml", ab.as_bytes()),
            None,
        )
        .unwrap();
        let rep_b = check_oralic_bytes(
            &[("r.md", r.as_bytes()), ("g.md", g.as_bytes())],
            ("s.toml", ba.as_bytes()),
            None,
        )
        .unwrap();
        assert_eq!(rep_a.to_p8_bytes().unwrap(), rep_b.to_p8_bytes().unwrap());
    }

    #[test]
    fn prop_any_unmatched_rev_526() {
        let g = grow13_md("Pending");
        let s = sample_sbom("held", "held");
        let present = format!("{FVS_2027_1_1_REV_PREFIX}{}", "0".repeat(32));
        let mut state = 0x5eed_0106_u64;
        for _ in 0..64 {
            let mut rev = String::with_capacity(40);
            for _ in 0..5 {
                state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
                let mut z = state;
                z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
                let w = (z ^ (z >> 31)) as u32;
                rev.push_str(&format!("{w:08x}"));
            }
            if rev == present {
                continue;
            }
            let b = sample_build(&rev, "a");
            let err = check_oralic_bytes(
                &[("g.md", g.as_bytes())],
                ("s.toml", s.as_bytes()),
                Some(("b.toml", b.as_bytes())),
            )
            .unwrap_err();
            assert_eq!(err.code(), REF_526);
            assert_eq!(err.exit().0, 6);
        }
    }
}
