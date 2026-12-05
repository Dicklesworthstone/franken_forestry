//! §32.5 Card pin `FMT-CARDPIN-1` and `xtask cards sync` / `xtask cards verify`
//! (BD-448; ADR-FSIM-02, INV-CARD-1, B3D-WP-00-10, B3D-WP-14-08, B3D-LEAD-21a).
//!
//! Layer T, std only, links no forestry crate. Reads pinned FrankenSim seed-v1 wood packs
//! from the bare mirror `target/xtask/origins/frankensim.git` (or `--origin <path>`),
//! writes byte-exact files into the never-edited cache `corpus/fsim-seed-v1/<rev>/`, and
//! writes `corpus/fsim-seed-v1/<rev>/cardpin.json` in P-8 canonical JSON.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::blake3::hash_domain;
use crate::p8::{self, Value};
use crate::stack::{self, Pin};

/// Domain context for `CardPin` manifest digest (`derive_key("FMT-CARDPIN-1")`).
pub const FMT_CARDPIN_DOMAIN: &str = "FMT-CARDPIN-1";
/// Domain context for `CardPinFile` raw-bytes digest (`derive_key("FMT-CARDPIN-1/file")`).
pub const FMT_CARDPIN_FILE_DOMAIN: &str = "FMT-CARDPIN-1/file";

/// Repository path inside FrankenSim holding seed-v1 packs.
pub const SEED_V1_PREFIX: &str = "data/matdb/seed-v1";
/// Local never-edited cache root relative to forestry repo root.
pub const CACHE_ROOT: &str = "corpus/fsim-seed-v1";
/// Default bare mirror path (B3D-WP-00-19).
pub const DEFAULT_ORIGIN: &str = "target/xtask/origins/frankensim.git";
/// The required species-independent EMC bundle.
pub const EMC_PACK: &str = "wood-emc-hailwood-horrobin-fpl-gtr282";

/// Expected clear-wood species counts at the pin (§32.1 FACT).
pub const EXPECTED_GTR282: usize = 33;
pub const EXPECTED_GTR190: usize = 2;

/// FFOREST-REF-529 PinUnretrievable (exit 8).
pub const REF_PIN_UNRETRIEVABLE: u16 = 529;
/// FFOREST-REF-530 CardPinMismatch (exit 6).
pub const REF_CARD_PIN_MISMATCH: u16 = 530;

const EXCLUDED_PREFIXES: [&str; 4] = ["osb-", "plywood-", "waterborne-", "wood-emc-"];

/// Typed refusal or I/O error from `xtask cards`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardError {
    pub code: Option<u16>,
    pub exit: u8,
    pub message: String,
}

impl CardError {
    pub fn pin_529(msg: impl Into<String>) -> Self {
        Self {
            code: Some(REF_PIN_UNRETRIEVABLE),
            exit: 8,
            message: msg.into(),
        }
    }

    pub fn mismatch_530(msg: impl Into<String>) -> Self {
        Self {
            code: Some(REF_CARD_PIN_MISMATCH),
            exit: 6,
            message: msg.into(),
        }
    }

    pub fn usage_110(msg: impl Into<String>) -> Self {
        Self {
            code: Some(110),
            exit: 2,
            message: msg.into(),
        }
    }
}

impl fmt::Display for CardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(REF_PIN_UNRETRIEVABLE) => {
                write!(f, "FFOREST-REF-529 PinUnretrievable: {}", self.message)
            }
            Some(REF_CARD_PIN_MISMATCH) => {
                write!(
                    f,
                    "FFOREST-REF-530 CardPinMismatch: {} (fix: xtask cards sync --pin <rev>)",
                    self.message
                )
            }
            Some(c) => write!(f, "FFOREST-REF-{c:03}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for CardError {}

/// One entry in `FMT-CARDPIN-1` (`CardPin.files`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPinFile {
    pub path: String,
    pub git_blob_hex: String,
    pub digest: String,
    pub rows: Vec<u32>,
}

/// `FMT-CARDPIN-1` manifest (`corpus/fsim-seed-v1/<rev>/cardpin.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPin {
    pub fsim_rev: String,
    pub files: Vec<CardPinFile>,
}

/// Licence metadata extracted from one synced pack's `manifest.tsv` for GATE-CARD-01a inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackLicence {
    pub pack_id: String,
    pub license: String,
    pub redistribution: String,
}

/// Result of `sync_cards`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncOutcome {
    pub pin: CardPin,
    pub manifest_path: PathBuf,
    pub manifest_digest: String,
    pub candidate: bool,
    pub active_pin_matches: bool,
    pub licences: Vec<PackLicence>,
}

/// Whether `s` is a full 40- or 64-character lowercase hex git object id.
pub fn is_full_git_oid(s: &str) -> bool {
    (s.len() == 40 || s.len() == 64)
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_lower_hex_64(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `derive_key("FMT-CARDPIN-1/file")` over raw cached file bytes (64 lowercase hex).
pub fn file_digest_hex(raw: &[u8]) -> String {
    hash_domain(FMT_CARDPIN_FILE_DOMAIN, raw).to_hex()
}

/// `derive_key("FMT-CARDPIN-1")` over canonical P-8 `cardpin.json` bytes (64 lowercase hex).
pub fn cardpin_digest_hex(p8_bytes: &[u8]) -> String {
    hash_domain(FMT_CARDPIN_DOMAIN, p8_bytes).to_hex()
}

/// Encode `CardPin` as canonical P-8 JSON matching S0 `fforest-core::assurance::CardPin` byte-for-byte.
pub fn encode_cardpin(pin: &CardPin) -> Result<Vec<u8>, CardError> {
    if !is_full_git_oid(&pin.fsim_rev) {
        return Err(CardError::pin_529(format!(
            "fsim_rev `{}` is not a full 40- or 64-char lowercase git object id",
            pin.fsim_rev
        )));
    }
    let mut files = pin.files.clone();
    files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    for w in files.windows(2) {
        if w[0].path == w[1].path {
            return Err(CardError::mismatch_530(format!(
                "duplicate CardPinFile path `{}`",
                w[0].path
            )));
        }
    }
    let mut file_vals = Vec::with_capacity(files.len());
    for f in &files {
        if !is_safe_repo_path(&f.path) {
            return Err(CardError::mismatch_530(format!(
                "unsafe CardPinFile path `{}`",
                f.path
            )));
        }
        if !is_full_git_oid(&f.git_blob_hex) {
            return Err(CardError::mismatch_530(format!(
                "invalid git_blob_hex `{}` for `{}`",
                f.git_blob_hex, f.path
            )));
        }
        if !is_lower_hex_64(&f.digest) {
            return Err(CardError::mismatch_530(format!(
                "invalid file digest `{}` for `{}`",
                f.digest, f.path
            )));
        }
        if f.rows.contains(&0) || f.rows.windows(2).any(|w| w[0] >= w[1]) {
            return Err(CardError::mismatch_530(format!(
                "rows for `{}` must be strictly ascending 1-based integers",
                f.path
            )));
        }
        let rows_val = Value::Array(f.rows.iter().map(|&r| Value::Int(i128::from(r))).collect());
        file_vals.push(Value::object([
            ("digest", Value::str(&f.digest)),
            ("git_blob_hex", Value::str(&f.git_blob_hex)),
            ("path", Value::str(&f.path)),
            ("rows", rows_val),
        ]));
    }
    let root = Value::object([
        ("files", Value::Array(file_vals)),
        ("fsim_rev", Value::str(&pin.fsim_rev)),
    ]);
    p8::encode(&root).map_err(|e| CardError::mismatch_530(format!("P-8 encode cardpin: {e}")))
}

/// Strictly decode canonical P-8 `cardpin.json` bytes.
pub fn decode_cardpin(bytes: &[u8]) -> Result<CardPin, CardError> {
    let val = p8::decode(bytes)
        .map_err(|e| CardError::mismatch_530(format!("invalid P-8 cardpin.json: {e}")))?;
    let Some(obj) = val.as_object() else {
        return Err(CardError::mismatch_530("cardpin.json must be a JSON object"));
    };
    if obj.len() != 2 || !obj.contains_key("files") || !obj.contains_key("fsim_rev") {
        return Err(CardError::mismatch_530(
            "cardpin.json must contain exactly `files` and `fsim_rev`",
        ));
    }
    let fsim_rev = obj
        .get("fsim_rev")
        .and_then(Value::as_str)
        .ok_or_else(|| CardError::mismatch_530("cardpin.json `fsim_rev` must be a string"))?
        .to_owned();
    if !is_full_git_oid(&fsim_rev) {
        return Err(CardError::pin_529(format!(
            "cardpin.json `fsim_rev` `{fsim_rev}` is not a full git object id"
        )));
    }
    let items = obj
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| CardError::mismatch_530("cardpin.json `files` must be an array"))?;
    let mut files = Vec::with_capacity(items.len());
    for item in items {
        let Some(fo) = item.as_object() else {
            return Err(CardError::mismatch_530("CardPinFile must be an object"));
        };
        if fo.len() != 4
            || !fo.contains_key("digest")
            || !fo.contains_key("git_blob_hex")
            || !fo.contains_key("path")
            || !fo.contains_key("rows")
        {
            return Err(CardError::mismatch_530(
                "CardPinFile must have exact fields digest, git_blob_hex, path, rows",
            ));
        }
        let path = fo
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| CardError::mismatch_530("CardPinFile.path must be string"))?
            .to_owned();
        if !is_safe_repo_path(&path) {
            return Err(CardError::mismatch_530(format!(
                "unsafe CardPinFile path `{path}`"
            )));
        }
        let git_blob_hex = fo
            .get("git_blob_hex")
            .and_then(Value::as_str)
            .ok_or_else(|| CardError::mismatch_530("CardPinFile.git_blob_hex must be string"))?
            .to_owned();
        if !is_full_git_oid(&git_blob_hex) {
            return Err(CardError::mismatch_530(format!(
                "invalid git_blob_hex `{git_blob_hex}` for `{path}`"
            )));
        }
        let digest = fo
            .get("digest")
            .and_then(Value::as_str)
            .ok_or_else(|| CardError::mismatch_530("CardPinFile.digest must be string"))?
            .to_owned();
        if !is_lower_hex_64(&digest) {
            return Err(CardError::mismatch_530(format!(
                "invalid digest `{digest}` for `{path}`"
            )));
        }
        let rows_arr = fo
            .get("rows")
            .and_then(Value::as_array)
            .ok_or_else(|| CardError::mismatch_530("CardPinFile.rows must be array"))?;
        let mut rows = Vec::with_capacity(rows_arr.len());
        for rv in rows_arr {
            let n = rv
                .as_int()
                .and_then(|v| u32::try_from(v).ok())
                .ok_or_else(|| CardError::mismatch_530("CardPinFile.rows must be u32 integers"))?;
            if n == 0 {
                return Err(CardError::mismatch_530(
                    "CardPinFile.rows are 1-based (0 forbidden)",
                ));
            }
            if rows.last().is_some_and(|&prev| prev >= n) {
                return Err(CardError::mismatch_530(
                    "CardPinFile.rows must be strictly ascending",
                ));
            }
            rows.push(n);
        }
        files.push(CardPinFile {
            path,
            git_blob_hex,
            digest,
            rows,
        });
    }
    for w in files.windows(2) {
        if w[0].path.as_bytes() >= w[1].path.as_bytes() {
            return Err(CardError::mismatch_530(
                "CardPin.files must be sorted strictly ascending bytewise by path",
            ));
        }
    }
    Ok(CardPin { fsim_rev, files })
}

/// Safe relative POSIX path check (refuses absolute paths, traversal, `.` segments, backslashes).
pub fn is_safe_repo_path(p: &str) -> bool {
    if p.is_empty() || p.starts_with('/') || p.ends_with('/') || p.contains('\\') {
        return false;
    }
    p.split('/')
        .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// Ascending 1-based line numbers consumed by the forestry reader (shared rule with BD-449).
pub fn consumed_rows(is_manifest: bool, raw: &[u8]) -> Vec<u32> {
    let Ok(text) = std::str::from_utf8(raw) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.strip_suffix('\r').unwrap_or(line);
        if trimmed.is_empty() {
            continue;
        }
        let line_no = (idx + 1) as u32;
        if idx == 0 {
            rows.push(line_no);
            continue;
        }
        let tag = trimmed.split('\t').next().unwrap_or("");
        let consumed = if is_manifest {
            matches!(
                tag,
                "pack_id"
                    | "redistribution"
                    | "citation"
                    | "license"
                    | "source"
                    | "axis"
                    | "property"
                    | "twin_of"
            )
        } else {
            matches!(
                tag,
                "observation" | "scalar" | "curve" | "validity" | "uncertainty"
            )
        };
        if consumed {
            rows.push(line_no);
        }
    }
    rows
}

fn git_output(origin: &Path, args: &[&str]) -> Result<Vec<u8>, CardError> {
    let out = Command::new("git")
        .arg("-C")
        .arg(origin)
        .args(args)
        .output()
        .map_err(|e| {
            CardError::pin_529(format!("spawn git -C {} {args:?}: {e}", origin.display()))
        })?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(CardError::pin_529(format!(
            "git -C {} {args:?} failed: {}",
            origin.display(),
            stderr.trim()
        )));
    }
    Ok(out.stdout)
}

/// Parsed `git ls-tree` line.
struct TreeEntry {
    mode: String,
    kind: String,
    oid: String,
    name: String,
}

fn git_ls_tree(origin: &Path, spec: &str, recursive: bool) -> Result<Vec<TreeEntry>, CardError> {
    let mut args = vec!["ls-tree"];
    if recursive {
        args.push("-r");
    }
    args.push(spec);
    let out = git_output(origin, &args)?;
    let text = String::from_utf8(out)
        .map_err(|e| CardError::mismatch_530(format!("non-UTF-8 git ls-tree output: {e}")))?;
    let mut entries = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        let Some((meta, name)) = line.split_once('\t') else {
            return Err(CardError::mismatch_530(format!(
                "malformed git ls-tree line `{line}`"
            )));
        };
        let parts: Vec<&str> = meta.split_whitespace().collect();
        if parts.len() != 3 {
            return Err(CardError::mismatch_530(format!(
                "malformed git ls-tree meta `{meta}`"
            )));
        }
        entries.push(TreeEntry {
            mode: parts[0].to_owned(),
            kind: parts[1].to_owned(),
            oid: parts[2].to_owned(),
            name: name.to_owned(),
        });
    }
    Ok(entries)
}

/// Select the 33 GTR-282 + 2 GTR-190 species packs and the 1 EMC pack (§32.1, BD-448).
pub fn select_packs(dir_names: &[String]) -> Result<Vec<String>, CardError> {
    let mut g282 = Vec::new();
    let mut g190 = Vec::new();
    let mut has_emc = false;
    for name in dir_names {
        if name == EMC_PACK {
            has_emc = true;
            continue;
        }
        if EXCLUDED_PREFIXES.iter().any(|p| name.starts_with(p)) {
            continue;
        }
        if name.ends_with("-fpl-gtr282") {
            g282.push(name.clone());
        } else if name.ends_with("-fpl-gtr190") {
            g190.push(name.clone());
        }
    }
    if g282.len() != EXPECTED_GTR282 || g190.len() != EXPECTED_GTR190 || !has_emc {
        return Err(CardError::mismatch_530(format!(
            "selected pack counts (gtr282={}, gtr190={}, emc={}) != expected ({EXPECTED_GTR282}, {EXPECTED_GTR190}, true)",
            g282.len(),
            g190.len(),
            has_emc
        )));
    }
    let mut all = Vec::with_capacity(EXPECTED_GTR282 + EXPECTED_GTR190 + 1);
    all.extend(g282);
    all.extend(g190);
    all.push(EMC_PACK.to_owned());
    all.sort();
    Ok(all)
}

/// Extract declared `source` relative paths and licence rows from `manifest.tsv`.
fn inspect_manifest(
    pack: &str,
    raw: &[u8],
) -> Result<(Vec<String>, PackLicence), CardError> {
    let text = std::str::from_utf8(raw).map_err(|_| {
        CardError::mismatch_530(format!("{pack}/manifest.tsv: invalid UTF-8"))
    })?;
    let mut sources = Vec::new();
    let mut pack_id = String::new();
    let mut license = String::new();
    let mut redistribution = String::new();
    for (idx, raw_line) in text.lines().enumerate() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if idx == 0 {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        match cols.first().copied().unwrap_or("") {
            "pack_id" if cols.len() >= 2 => pack_id = cols[1].to_owned(),
            "license" if cols.len() >= 2 => license = cols[1].to_owned(),
            "redistribution" if cols.len() >= 3 => {
                redistribution = format!("{} {}", cols[1], cols[2]);
            }
            "source" => {
                if cols.len() != 4 {
                    return Err(CardError::mismatch_530(format!(
                        "{pack}/manifest.tsv:{}: malformed source row",
                        idx + 1
                    )));
                }
                let rel = cols[2];
                if !is_safe_repo_path(rel) {
                    return Err(CardError::mismatch_530(format!(
                        "{pack}/manifest.tsv:{}: unsafe source path `{rel}` (absolute/traversal refused)",
                        idx + 1
                    )));
                }
                if cols[3] != "material-tsv-v1" {
                    return Err(CardError::mismatch_530(format!(
                        "{pack}/manifest.tsv:{}: unsupported source format `{}`",
                        idx + 1,
                        cols[3]
                    )));
                }
                sources.push(rel.to_owned());
            }
            _ => {}
        }
    }
    if sources.is_empty() {
        return Err(CardError::mismatch_530(format!(
            "{pack}/manifest.tsv: no source rows declared"
        )));
    }
    if pack_id.is_empty() {
        pack_id = pack.to_owned();
    }
    Ok((
        sources,
        PackLicence {
            pack_id,
            license,
            redistribution,
        },
    ))
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[usize::from(b >> 4)] as char);
        out.push(HEX[usize::from(b & 0x0f)] as char);
    }
    out
}

/// Active FF-SIM-00 pinned commit from `franken-stack.lock`, if readable.
pub fn active_ff_sim_rev(root: &Path) -> Option<String> {
    let lock_path = root.join(stack::LOCK);
    let bytes = fs::read(&lock_path).ok()?;
    let doc = crate::toml::parse(stack::LOCK, &bytes).ok()?;
    let lock = stack::decode(&doc).ok()?;
    for row in &lock.foundations {
        if row.id == "FF-SIM-00"
            && let Pin::Export { revs } = &row.pin
        {
            for (name, pin) in revs {
                if name == "frankensim" {
                    return Some(match &pin.commit {
                        stack::GitObjectId::Sha1(b) => encode_hex(b),
                        stack::GitObjectId::Sha256(b) => encode_hex(b),
                    });
                }
            }
        }
    }
    None
}

fn write_never_edit(path: &Path, bytes: &[u8], label: &str) -> Result<(), CardError> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return Err(CardError::mismatch_530(format!(
                "cache entry `{label}` is a symlink (refused)"
            )));
        }
        let existing = fs::read(path).map_err(|e| {
            CardError::mismatch_530(format!("read existing cache `{label}`: {e}"))
        })?;
        if existing == bytes {
            return Ok(());
        }
        return Err(CardError::mismatch_530(format!(
            "cache entry `{label}` already exists with different bytes (never-edited cache refused overwrite)"
        )));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            CardError::mismatch_530(format!("mkdir {}: {e}", parent.display()))
        })?;
    }
    fs::write(path, bytes)
        .map_err(|e| CardError::mismatch_530(format!("write cache `{label}`: {e}")))
}

/// Sync all 35 clear-wood species packs + 1 EMC pack at full commit `rev` from `origin` into
/// `<root>/corpus/fsim-seed-v1/<rev>/` and write `cardpin.json`.
pub fn sync_cards(root: &Path, origin: &Path, rev: &str) -> Result<SyncOutcome, CardError> {
    if !is_full_git_oid(rev) {
        return Err(CardError::pin_529(format!(
            "pin `{rev}` must be a full 40- or 64-char lowercase hex git object id (abbreviated/tag-only refused)"
        )));
    }
    // Verify commit exists in origin.
    let kind_raw = git_output(origin, &["cat-file", "-t", rev])?;
    let kind = String::from_utf8_lossy(&kind_raw);
    if kind.trim() != "commit" {
        return Err(CardError::pin_529(format!(
            "object `{rev}` in {} is `{}`, expected commit",
            origin.display(),
            kind.trim()
        )));
    }

    let seed_entries = git_ls_tree(origin, &format!("{rev}:{SEED_V1_PREFIX}"), false)?;
    let dir_names: Vec<String> = seed_entries
        .iter()
        .filter(|e| e.kind == "tree")
        .map(|e| e.name.clone())
        .collect();
    let selected = select_packs(&dir_names)?;

    let cache_dir = root.join(CACHE_ROOT).join(rev);
    let mut pin_files = Vec::new();
    let mut staged_writes: Vec<(PathBuf, Vec<u8>, String)> = Vec::new();
    let mut licences = Vec::new();

    for pack in &selected {
        let pack_spec = format!("{rev}:{SEED_V1_PREFIX}/{pack}");
        let entries = git_ls_tree(origin, &pack_spec, true)?;
        let mut by_rel: BTreeMap<String, &TreeEntry> = BTreeMap::new();
        for e in &entries {
            if e.mode == "120000" {
                return Err(CardError::mismatch_530(format!(
                    "{SEED_V1_PREFIX}/{pack}/{}: symlink member refused",
                    e.name
                )));
            }
            if !is_safe_repo_path(&e.name) {
                return Err(CardError::mismatch_530(format!(
                    "{SEED_V1_PREFIX}/{pack}/{}: unsafe member path",
                    e.name
                )));
            }
            by_rel.insert(e.name.clone(), e);
        }
        let manifest_entry = by_rel.get("manifest.tsv").ok_or_else(|| {
            CardError::mismatch_530(format!("{SEED_V1_PREFIX}/{pack}: missing manifest.tsv"))
        })?;
        let manifest_repo_path = format!("{SEED_V1_PREFIX}/{pack}/manifest.tsv");
        let manifest_bytes = git_output(origin, &["show", &format!("{rev}:{manifest_repo_path}")])?;
        let (declared_sources, lic) = inspect_manifest(pack, &manifest_bytes)?;
        licences.push(lic);

        let mut declared_set: BTreeSet<String> = BTreeSet::new();
        declared_set.insert("manifest.tsv".to_owned());
        for rel in &declared_sources {
            if !by_rel.contains_key(rel) {
                return Err(CardError::mismatch_530(format!(
                    "{SEED_V1_PREFIX}/{pack}: declared source `{rel}` missing at commit {rev}"
                )));
            }
            declared_set.insert(rel.clone());
        }
        for rel in by_rel.keys() {
            if !declared_set.contains(rel) {
                return Err(CardError::mismatch_530(format!(
                    "{SEED_V1_PREFIX}/{pack}: undeclared member `{rel}` refused"
                )));
            }
        }

        // Stage manifest.tsv.
        pin_files.push(CardPinFile {
            path: manifest_repo_path.clone(),
            git_blob_hex: manifest_entry.oid.clone(),
            digest: file_digest_hex(&manifest_bytes),
            rows: consumed_rows(true, &manifest_bytes),
        });
        staged_writes.push((
            cache_dir.join(&manifest_repo_path),
            manifest_bytes,
            manifest_repo_path,
        ));

        // Stage every declared source file.
        for rel in &declared_sources {
            let entry = by_rel[rel];
            let repo_path = format!("{SEED_V1_PREFIX}/{pack}/{rel}");
            let raw = git_output(origin, &["show", &format!("{rev}:{repo_path}")])?;
            pin_files.push(CardPinFile {
                path: repo_path.clone(),
                git_blob_hex: entry.oid.clone(),
                digest: file_digest_hex(&raw),
                rows: consumed_rows(false, &raw),
            });
            staged_writes.push((cache_dir.join(&repo_path), raw, repo_path));
        }
    }

    pin_files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    let pin = CardPin {
        fsim_rev: rev.to_owned(),
        files: pin_files,
    };
    let manifest_bytes = encode_cardpin(&pin)?;
    let manifest_digest = cardpin_digest_hex(&manifest_bytes);
    let manifest_path = cache_dir.join("cardpin.json");

    // Check existing cache bytes BEFORE writing anything so partial writes never happen on conflict.
    for (dest, bytes, label) in &staged_writes {
        if let Ok(meta) = fs::symlink_metadata(dest) {
            if meta.file_type().is_symlink() {
                return Err(CardError::mismatch_530(format!(
                    "cache entry `{label}` is a symlink"
                )));
            }
            let existing = fs::read(dest).map_err(|e| {
                CardError::mismatch_530(format!("read existing cache `{label}`: {e}"))
            })?;
            if existing != *bytes {
                return Err(CardError::mismatch_530(format!(
                    "cache entry `{label}` already exists with different bytes (never-edited cache refused overwrite)"
                )));
            }
        }
    }
    if let Ok(existing) = fs::read(&manifest_path)
        && existing != manifest_bytes
    {
        return Err(CardError::mismatch_530(
            "existing cardpin.json differs from newly computed manifest (refused overwrite)",
        ));
    }

    for (dest, bytes, label) in &staged_writes {
        write_never_edit(dest, bytes, label)?;
    }
    write_never_edit(&manifest_path, &manifest_bytes, "cardpin.json")?;

    let active_pin_matches = active_ff_sim_rev(root).as_deref() == Some(rev);
    // While FF-SIM-00 is P-10 Unverified (local origin), sync marks record candidate; GATE-CARD-01a enforces 529.
    let candidate = true;

    Ok(SyncOutcome {
        pin,
        manifest_path,
        manifest_digest,
        candidate,
        active_pin_matches,
        licences,
    })
}

fn collect_cache_files(
    base: &Path,
    cur: &Path,
    out: &mut BTreeSet<String>,
) -> Result<(), CardError> {
    let entries = fs::read_dir(cur)
        .map_err(|e| CardError::mismatch_530(format!("read_dir {}: {e}", cur.display())))?;
    for entry in entries {
        let entry = entry.map_err(|e| CardError::mismatch_530(format!("dir entry: {e}")))?;
        let p = entry.path();
        let meta = fs::symlink_metadata(&p)
            .map_err(|e| CardError::mismatch_530(format!("lstat {}: {e}", p.display())))?;
        if meta.file_type().is_symlink() {
            return Err(CardError::mismatch_530(format!(
                "symlink `{}` forbidden in card cache",
                p.display()
            )));
        }
        if meta.is_dir() {
            collect_cache_files(base, &p, out)?;
        } else if meta.is_file() {
            let rel = p
                .strip_prefix(base)
                .map_err(|e| CardError::mismatch_530(format!("strip prefix: {e}")))?;
            let rel_s = rel.to_string_lossy().replace('\\', "/");
            if rel_s != "cardpin.json" {
                out.insert(rel_s);
            }
        } else {
            return Err(CardError::mismatch_530(format!(
                "non-regular entry `{}` forbidden in card cache",
                p.display()
            )));
        }
    }
    Ok(())
}

/// Verify `<root>/corpus/fsim-seed-v1/<rev>/cardpin.json` and every cached file against its
/// BLAKE3 (`FMT-CARDPIN-1/file`) digest, rejecting missing files, symlinks, extra unlisted files,
/// and (when `origin` is provided) mismatched git blob ids. Runs strictly BEFORE any TSV parsing.
pub fn verify_cache(
    root: &Path,
    rev: &str,
    origin: Option<&Path>,
) -> Result<(CardPin, String), CardError> {
    if !is_full_git_oid(rev) {
        return Err(CardError::pin_529(format!(
            "pin `{rev}` must be a full 40- or 64-char lowercase hex git object id"
        )));
    }
    let cache_dir = root.join(CACHE_ROOT).join(rev);
    let manifest_path = cache_dir.join("cardpin.json");
    let manifest_bytes = fs::read(&manifest_path).map_err(|e| {
        CardError::mismatch_530(format!("missing cardpin.json at {}: {e}", manifest_path.display()))
    })?;
    let pin = decode_cardpin(&manifest_bytes)?;
    if pin.fsim_rev != rev {
        return Err(CardError::mismatch_530(format!(
            "cardpin.json fsim_rev `{}` != requested `{rev}`",
            pin.fsim_rev
        )));
    }
    let reencoded = encode_cardpin(&pin)?;
    if reencoded != manifest_bytes {
        return Err(CardError::mismatch_530(
            "cardpin.json bytes are not canonical P-8",
        ));
    }

    let mut actual_files = BTreeSet::new();
    collect_cache_files(&cache_dir, &cache_dir, &mut actual_files)?;

    let mut expected_paths = BTreeSet::new();
    for f in &pin.files {
        expected_paths.insert(f.path.clone());
        let fp = cache_dir.join(&f.path);
        let meta = fs::symlink_metadata(&fp).map_err(|_| {
            CardError::mismatch_530(format!("missing cached file `{}`", f.path))
        })?;
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err(CardError::mismatch_530(format!(
                "cached entry `{}` is not a regular file",
                f.path
            )));
        }
        let raw = fs::read(&fp).map_err(|e| {
            CardError::mismatch_530(format!("read cached file `{}`: {e}", f.path))
        })?;
        let got_digest = file_digest_hex(&raw);
        if got_digest != f.digest {
            return Err(CardError::mismatch_530(format!(
                "BLAKE3 mismatch on `{}`: got {got_digest}, expected {}",
                f.path, f.digest
            )));
        }
        if let Some(orig) = origin {
            let blob_raw =
                git_output(orig, &["rev-parse", &format!("{rev}:{}", f.path)]).map_err(|_| {
                    CardError::mismatch_530(format!(
                        "blob lookup failed for `{}` at {rev}",
                        f.path
                    ))
                })?;
            let blob = std::str::from_utf8(&blob_raw).unwrap_or("").trim();
            if blob != f.git_blob_hex {
                return Err(CardError::mismatch_530(format!(
                    "git blob id mismatch on `{}`: manifest has {}, commit {rev} has {blob}",
                    f.path, f.git_blob_hex
                )));
            }
        }
    }

    if let Some(extra) = actual_files.difference(&expected_paths).next() {
        return Err(CardError::mismatch_530(format!(
            "unlisted file `{extra}` present in card cache"
        )));
    }

    Ok((pin, cardpin_digest_hex(&manifest_bytes)))
}

/// CLI dispatcher for `xtask cards <sync|verify>`.
pub fn command(args: &[String]) -> u8 {
    let usage = "usage: xtask cards <sync|verify> --pin <rev> [--origin <git-dir>] [--root <dir>]\n";
    let Some(sub) = args.first().map(String::as_str) else {
        eprint!("{usage}");
        return 2;
    };
    let mut rev: Option<String> = None;
    let mut origin: Option<PathBuf> = None;
    let mut root = PathBuf::from(".");
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--pin" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("FFOREST-REF-110: --pin requires a value");
                    return 2;
                };
                rev = Some(v.clone());
                i += 2;
            }
            "--origin" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("FFOREST-REF-110: --origin requires a value");
                    return 2;
                };
                origin = Some(PathBuf::from(v));
                i += 2;
            }
            "--root" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("FFOREST-REF-110: --root requires a value");
                    return 2;
                };
                root = PathBuf::from(v);
                i += 2;
            }
            "--help" | "-h" => {
                print!("{usage}");
                return 0;
            }
            other => {
                eprintln!("FFOREST-REF-110: unknown flag `{other}`");
                return 2;
            }
        }
    }
    let Some(rev) = rev else {
        eprintln!("FFOREST-REF-110: missing --pin <rev>");
        return 2;
    };

    match sub {
        "sync" => {
            let orig = origin.unwrap_or_else(|| root.join(DEFAULT_ORIGIN));
            match sync_cards(&root, &orig, &rev) {
                Ok(out) => {
                    let payload = Value::object([
                        ("active_pin_matches", Value::Bool(out.active_pin_matches)),
                        ("candidate", Value::Bool(out.candidate)),
                        ("digest", Value::str(&out.manifest_digest)),
                        ("files", Value::Int(out.pin.files.len() as i128)),
                        ("fsim_rev", Value::str(&out.pin.fsim_rev)),
                        ("licences", Value::Int(out.licences.len() as i128)),
                    ]);
                    println!("{}", String::from_utf8(p8::encode(&payload).unwrap()).unwrap());
                    0
                }
                Err(e) => {
                    eprintln!("{e}");
                    e.exit
                }
            }
        }
        "verify" => match verify_cache(&root, &rev, origin.as_deref()) {
            Ok((pin, digest)) => {
                let payload = Value::object([
                    ("digest", Value::str(&digest)),
                    ("files", Value::Int(pin.files.len() as i128)),
                    ("fsim_rev", Value::str(&pin.fsim_rev)),
                    ("status", Value::str("ok")),
                ]);
                println!("{}", String::from_utf8(p8::encode(&payload).unwrap()).unwrap());
                0
            }
            Err(e) => {
                eprintln!("{e}");
                e.exit
            }
        },
        _ => {
            eprint!("{usage}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    const GTR282_33: [&str; 33] = [
        "ash-white-fpl-gtr282",
        "baldcypress-fpl-gtr282",
        "balsa-fpl-gtr282",
        "basswood-american-fpl-gtr282",
        "birch-yellow-fpl-gtr282",
        "cedar-northern-white-fpl-gtr282",
        "cedar-western-red-fpl-gtr282",
        "cherry-black-fpl-gtr282",
        "cottonwood-eastern-fpl-gtr282",
        "douglas-fir-coast-fpl-gtr282",
        "fir-subalpine-fpl-gtr282",
        "hemlock-western-fpl-gtr282",
        "larch-western-fpl-gtr282",
        "mahogany-african-fpl-gtr282",
        "mahogany-honduras-fpl-gtr282",
        "maple-red-fpl-gtr282",
        "maple-sugar-fpl-gtr282",
        "oak-northern-red-fpl-gtr282",
        "oak-white-fpl-gtr282",
        "pine-loblolly-fpl-gtr282",
        "pine-longleaf-fpl-gtr282",
        "pine-ponderosa-fpl-gtr282",
        "pine-slash-fpl-gtr282",
        "pine-sugar-fpl-gtr282",
        "redwood-old-growth-fpl-gtr282",
        "rosewood-brazilian-fpl-gtr282",
        "rosewood-indian-fpl-gtr282",
        "spruce-engelmann-fpl-gtr282",
        "spruce-sitka-fpl-gtr282",
        "stick-hickory-shagbark-fpl-gtr282",
        "sweetgum-fpl-gtr282",
        "walnut-black-fpl-gtr282",
        "yellow-poplar-fpl-gtr282",
    ];
    const GTR190_2: [&str; 2] = ["sapele-fpl-gtr190", "teak-fpl-gtr190"];

    struct TmpDir(PathBuf);

    impl TmpDir {
        fn new(tag: &str) -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let p = std::env::temp_dir().join(format!(
                "fforest-xtask-cards-{tag}-{}-{n}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Self(p)
        }
    }

    impl Drop for TmpDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("GIT_AUTHOR_NAME", "test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .env("GIT_AUTHOR_DATE", "2026-12-01T00:00:00Z")
            .env("GIT_COMMITTER_DATE", "2026-12-01T00:00:00Z")
            .output()
            .expect("spawn git");
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn sample_manifest(pack: &str, src_rel: &str) -> String {
        format!(
            "frankensim.matdb-manifest.v1\n\
             pack_id\t{pack}\n\
             redistribution\tpermitted\tUS Government public domain\n\
             citation\tFPL-GTR-282 Table 5-3a\n\
             license\tWork-of-the-US-Government-Public-Use-Permitted\n\
             source\tprimary\t{src_rel}\tmaterial-tsv-v1\n"
        )
    }

    fn sample_props(pack: &str) -> String {
        format!(
            "frankensim.matdb-source.v1\n\
             observation\tobs-1\t{pack}\tFPL-GTR-282 Table 5-3a\t-\n\
             scalar\tsg\tobs-1\tspecific_gravity\t0.40\t1\tconstant\n\
             uncertainty\tsg\tunstated\t-\t-\t-\t-\n\
             validity\tsg\tmoisture_content\t12\t12\t%\n"
        )
    }

    fn build_fixture_repo(
        dir: &Path,
        drop_pack: Option<&str>,
        mutate: impl FnOnce(&Path),
    ) -> String {
        git(dir, &["init", "-q"]);
        let base = dir.join(SEED_V1_PREFIX);
        // Include excluded non-clear-wood packs to prove filtering works.
        for excl in [
            "osb-aspen-pu-1992-mill7-fpl-gtr282",
            "plywood-douglas-fir-fpl-gtr282",
            "waterborne-preservative-treated-lumber-fpl-gtr282",
        ] {
            let p = base.join(excl);
            fs::create_dir_all(&p).unwrap();
            fs::write(p.join("manifest.tsv"), sample_manifest(excl, "properties.tsv")).unwrap();
            fs::write(p.join("properties.tsv"), sample_props(excl)).unwrap();
        }
        for pack in GTR282_33
            .iter()
            .chain(GTR190_2.iter())
            .chain(std::iter::once(&EMC_PACK))
        {
            if drop_pack == Some(*pack) {
                continue;
            }
            let p = base.join(pack);
            fs::create_dir_all(&p).unwrap();
            fs::write(p.join("manifest.tsv"), sample_manifest(pack, "properties.tsv")).unwrap();
            fs::write(p.join("properties.tsv"), sample_props(pack)).unwrap();
        }
        mutate(&base);
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-q", "-m", "fixture"]);
        git(dir, &["rev-parse", "HEAD"]).trim().to_owned()
    }

    #[test]
    fn sync_selects_33_plus_2_plus_emc_and_verifies_cleanly() {
        let origin = TmpDir::new("ok_orig");
        let work = TmpDir::new("ok_work");
        let rev = build_fixture_repo(&origin.0, None, |_| {});

        let out = sync_cards(&work.0, &origin.0, &rev).expect("clean sync");
        assert_eq!(out.pin.files.len(), 72);
        assert_eq!(out.licences.len(), 36);
        assert!(out.candidate);
        assert_eq!(
            out.manifest_path,
            work.0.join(CACHE_ROOT).join(&rev).join("cardpin.json")
        );
        // Files sorted strictly ascending bytewise, rows ascending 1-based.
        assert!(out.pin.files.windows(2).all(|w| w[0].path < w[1].path));
        for f in &out.pin.files {
            assert!(!f.rows.is_empty() && !f.rows.contains(&0));
            assert!(f.rows.windows(2).all(|w| w[0] < w[1]));
            let cached = work.0.join(CACHE_ROOT).join(&rev).join(&f.path);
            let raw = fs::read(&cached).unwrap();
            assert_eq!(file_digest_hex(&raw), f.digest);
        }
        // Resync same bytes is a clean no-op leaving cardpin.json byte-equal.
        let before = fs::read(&out.manifest_path).unwrap();
        let out2 = sync_cards(&work.0, &origin.0, &rev).expect("idempotent resync");
        assert_eq!(fs::read(&out2.manifest_path).unwrap(), before);
        assert_eq!(cardpin_digest_hex(&before), out.manifest_digest);
        assert_eq!(
            encode_cardpin(&decode_cardpin(&before).unwrap()).unwrap(),
            before
        );

        // Clean cache verifies with and without origin blob check.
        let (vpin, vdig) = verify_cache(&work.0, &rev, Some(&origin.0)).expect("verify ok");
        assert_eq!(vpin, out.pin);
        assert_eq!(vdig, out.manifest_digest);

        // Resync refuses 530 if a cached byte was edited.
        let target = work
            .0
            .join(CACHE_ROOT)
            .join(&rev)
            .join(&out.pin.files[0].path);
        let orig_bytes = fs::read(&target).unwrap();
        let mut tampered = orig_bytes.clone();
        tampered[0] ^= 0x01;
        fs::write(&target, &tampered).unwrap();
        let err = sync_cards(&work.0, &origin.0, &rev).unwrap_err();
        assert_eq!((err.code, err.exit), (Some(530), 6));
        let verr = verify_cache(&work.0, &rev, None).unwrap_err();
        assert_eq!((verr.code, verr.exit), (Some(530), 6));

        // Restore byte, plant extra file -> 530 (exit 6).
        fs::write(&target, &orig_bytes).unwrap();
        let extra = work.0.join(CACHE_ROOT).join(&rev).join("unlisted.tsv");
        fs::write(&extra, b"extra").unwrap();
        let eerr = verify_cache(&work.0, &rev, None).unwrap_err();
        assert_eq!((eerr.code, eerr.exit), (Some(530), 6));
        fs::remove_file(&extra).unwrap();

        // Missing file -> 530 (exit 6).
        fs::remove_file(&target).unwrap();
        let merr = verify_cache(&work.0, &rev, None).unwrap_err();
        assert_eq!((merr.code, merr.exit), (Some(530), 6));
    }

    #[test]
    fn sync_refuses_abbreviated_tag_wrong_count_traversal_absolute_undeclared_symlink() {
        let origin = TmpDir::new("neg_orig");
        let work = TmpDir::new("neg_work");
        let rev = build_fixture_repo(&origin.0, None, |_| {});

        // Abbreviated & tag-only rev -> 529 (exit 8).
        let e1 = sync_cards(&work.0, &origin.0, &rev[..10]).unwrap_err();
        assert_eq!((e1.code, e1.exit), (Some(529), 8));
        let e2 = sync_cards(&work.0, &origin.0, "v1.0.0").unwrap_err();
        assert_eq!((e2.code, e2.exit), (Some(529), 8));

        // Wrong pack count -> 530 (exit 6).
        let o_drop = TmpDir::new("drop");
        let r_drop = build_fixture_repo(&o_drop.0, Some("teak-fpl-gtr190"), |_| {});
        let ed = sync_cards(&work.0, &o_drop.0, &r_drop).unwrap_err();
        assert_eq!((ed.code, ed.exit), (Some(530), 6));

        // Traversal path -> 530.
        let o_trav = TmpDir::new("trav");
        let r_trav = build_fixture_repo(&o_trav.0, None, |base| {
            fs::write(
                base.join("spruce-sitka-fpl-gtr282/manifest.tsv"),
                sample_manifest("spruce-sitka-fpl-gtr282", "../evil.tsv"),
            )
            .unwrap();
        });
        let et = sync_cards(&work.0, &o_trav.0, &r_trav).unwrap_err();
        assert_eq!((et.code, et.exit), (Some(530), 6));

        // Absolute path -> 530.
        let o_abs = TmpDir::new("abs");
        let r_abs = build_fixture_repo(&o_abs.0, None, |base| {
            fs::write(
                base.join("spruce-sitka-fpl-gtr282/manifest.tsv"),
                sample_manifest("spruce-sitka-fpl-gtr282", "/etc/passwd"),
            )
            .unwrap();
        });
        let ea = sync_cards(&work.0, &o_abs.0, &r_abs).unwrap_err();
        assert_eq!((ea.code, ea.exit), (Some(530), 6));

        // Undeclared member -> 530.
        let o_und = TmpDir::new("und");
        let r_und = build_fixture_repo(&o_und.0, None, |base| {
            fs::write(base.join("spruce-sitka-fpl-gtr282/stray.txt"), b"x").unwrap();
        });
        let eu = sync_cards(&work.0, &o_und.0, &r_und).unwrap_err();
        assert_eq!((eu.code, eu.exit), (Some(530), 6));

        // Symlink member -> 530 (unix).
        #[cfg(unix)]
        {
            let o_sym = TmpDir::new("sym");
            let r_sym = build_fixture_repo(&o_sym.0, None, |base| {
                let p = base.join("spruce-sitka-fpl-gtr282/properties.tsv");
                fs::remove_file(&p).unwrap();
                std::os::unix::fs::symlink("manifest.tsv", &p).unwrap();
            });
            let es = sync_cards(&work.0, &o_sym.0, &r_sym).unwrap_err();
            assert_eq!((es.code, es.exit), (Some(530), 6));
        }
    }

    #[test]
    fn verify_wrong_blob_and_runs_before_parse() {
        let origin = TmpDir::new("blob_orig");
        let work = TmpDir::new("blob_work");
        let rev = build_fixture_repo(&origin.0, None, |base| {
            // Malformed TSV content inside a pinned file STILL passes cache verification (verify runs before parse!).
            fs::write(
                base.join("spruce-sitka-fpl-gtr282/properties.tsv"),
                b"frankensim.matdb-source.v1\nnot-a-valid-row\n",
            )
            .unwrap();
        });
        let out = sync_cards(&work.0, &origin.0, &rev).expect("sync malformed pinned");
        assert!(verify_cache(&work.0, &rev, Some(&origin.0)).is_ok());

        // Corrupt git_blob_hex in cardpin.json -> verify with origin refuses 530 (exit 6).
        let mut pin = out.pin.clone();
        pin.files[0].git_blob_hex = "0".repeat(40);
        fs::write(&out.manifest_path, encode_cardpin(&pin).unwrap()).unwrap();
        let err = verify_cache(&work.0, &rev, Some(&origin.0)).unwrap_err();
        assert_eq!((err.code, err.exit), (Some(530), 6));
    }

    #[test]
    fn committed_real_pin_verifies_cleanly() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let rev = active_ff_sim_rev(&repo).expect("FF-SIM-00 rev in franken-stack.lock");
        let manifest = repo.join(CACHE_ROOT).join(&rev).join("cardpin.json");
        if manifest.is_file() {
            let (pin, _) = verify_cache(&repo, &rev, None).expect("committed pin cache verifies");
            assert_eq!(pin.files.len(), 72);
            assert_eq!(pin.fsim_rev, rev);
        }
    }
}
