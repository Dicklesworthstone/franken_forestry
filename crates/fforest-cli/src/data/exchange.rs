//! Mirror-role §30.5 G-XCHG disk-crossing promotion, revocation, and main-side reader
//! (`fforest data exchange promote`, `fforest data exchange withdraw`, and `exchange::open`;
//! `BD-117`, INV-SUB-1, INV-DATA-9, KILL-DATA-03).
//!
//! - Uses only S0 codecs from `fforest-core` (`assurance::crossings`, `cas`, `data_contract`,
//!   `snapshot`, `sha256`) and never links any ingest, worker, or mcp crate (`522`).
//! - Delegates the `custody/dictionary.toml` scan (`scan` check slot, B3D-WP-03-83, -03F-14) to
//!   the isolated `fforest-ingest scan <format-id> <digest>` leaf via
//!   `fforest_runtime::run_subprocess`.
//! - Runs the T3 verbatim excerpt cap (`264`, B3D-WP-03-60) in-process via S0 `verbatim_scan`.
//! - Obtains UTC timestamps strictly via `fforest_runtime::wall_clock` (`check-caps` 516).
//! - Opens every staged file no-follow + non-blocking (`O_NOFOLLOW | O_NONBLOCK`) with
//!   `symlink_metadata` and post-open `fstat` `is_file()` checks (`218` on any symlink, FIFO,
//!   directory, or special file) and installs strictly from the already-verified byte buffers.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fforest_core::assurance::{decode_crossings_toml, listed_exchange_formats};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::data_contract::{
    AnalogMillUniverse, DataSourceRecord, EmittedRow, IngestLeafResult, LicenceSet, LicenceTier,
    LicenceTierKey, MirrorReceipt, NoticeBundle, PROMOTE_CHECKS, PresaleManifest, PromoteReceipt,
    QuarantineReport, SourceRow, TombstoneCause, TombstoneLine, TombstoneTarget,
    ValidationCorpusManifest, decode, encode, format_utc_second, verbatim_scan,
    verify_tombstone_journal,
};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{
    REF_218, REF_251, REF_253, REF_264, REF_267, REF_275, Refusal, RefusalCode,
};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::ForestTime;

use super::{
    data_root, decode_sources_or_empty, failure_from_refusal, ingest_bin_path, role_denied_mirror,
};
use crate::{Failure, Invocation, caller_is_mirror};

const TOMBSTONES_REL: &str = "mirror/tombstones.ndjson";
const CROSSINGS_REL: &str = "registries/crossings.toml";
const SOURCES_REL: &str = "registries/sources.toml";
const RECEIPT_FILE: &str = "receipt.json";
const TMP_ROOT_DIR: &str = ".exchange_tmp";

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Formats that cross `exchange/` under G-XCHG membership only; their decoders remain in their
/// owning crates (§30.5, `BD-117`).
pub const MEMBERSHIP_ONLY_FORMATS: [&str; 5] = [
    "FMT-LB-1",
    "FMT-SURF-1",
    "FMT-CARDPARITY-1",
    "FMT-FIAPAIR-1",
    "FMT-BCCORPUS-1",
];

fn ref_at(code: RefusalCode, loc: &str) -> Refusal {
    Refusal::at(code, loc).expect("valid refusal locator")
}

fn validate_path_token(raw: &str, loc: &str) -> Result<(), Failure> {
    if raw.is_empty()
        || raw == "."
        || raw == ".."
        || raw.contains('/')
        || raw.contains('\\')
        || raw.contains('\0')
    {
        return Err(Failure::refused_at(
            218,
            8,
            loc,
            format!("invalid path segment `{raw}`"),
        ));
    }
    Ok(())
}

fn parse_digest_arg(raw: &str, loc: &str) -> Result<Digest32, Failure> {
    Digest32::from_hex_full(raw).map_err(|_| {
        Failure::refused_at(218, 8, loc, format!("expected 64-hex BLAKE3 digest, got `{raw}`"))
    })
}

/// Platform POSIX `O_NOFOLLOW | O_NONBLOCK` flags without adding a `libc` dependency.
#[cfg(unix)]
fn nofollow_nonblock_flags() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0100 | 0x0004
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0x10000 | 0x0800
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0x20000 | 0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

/// Open `path` without following symlinks and without blocking on FIFOs, verifying it is a true
/// regular file both pre-open (`symlink_metadata`) and post-open (`File::metadata`).
fn read_regular_nofollow(path: &Path, loc: &str, open_counter: Option<&AtomicU64>) -> Result<Vec<u8>, Failure> {
    let pre = fs::symlink_metadata(path).map_err(|_| {
        Failure::refused_at(
            218,
            8,
            loc,
            format!("missing or unreadable staged entry {}", path.display()),
        )
    })?;
    if !pre.file_type().is_file() {
        return Err(Failure::refused_at(
            218,
            8,
            loc,
            format!("non-regular entry refused: {}", path.display()),
        ));
    }
    if let Some(c) = open_counter {
        c.fetch_add(1, Ordering::Relaxed);
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(nofollow_nonblock_flags());
    }
    let mut file = opts.open(path).map_err(|e| {
        Failure::refused_at(
            218,
            8,
            loc,
            format!("cannot open regular file {}: {e}", path.display()),
        )
    })?;
    let post = file.metadata().map_err(|e| {
        Failure::refused_at(218, 8, loc, format!("cannot stat {}: {e}", path.display()))
    })?;
    if !post.file_type().is_file() {
        return Err(Failure::refused_at(
            218,
            8,
            loc,
            format!("opened descriptor is not a regular file: {}", path.display()),
        ));
    }
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).map_err(|e| {
        Failure::refused_at(218, 8, loc, format!("cannot read {}: {e}", path.display()))
    })?;
    Ok(buf)
}

fn verify_cas_root_s0(
    bytes: &[u8],
    expected: Digest32,
    loc: &str,
    cas_counter: Option<&AtomicU64>,
) -> Result<(), Failure> {
    if let Some(c) = cas_counter {
        c.fetch_add(1, Ordering::Relaxed);
    }
    let actual = cas::root(bytes).map_err(|e| Failure::refused_at(218, 8, loc, e.to_string()))?;
    if actual != expected {
        return Err(Failure::refused_at(
            218,
            8,
            loc,
            format!("FMT-CAS-1 root mismatch: expected {expected}, got {actual}"),
        ));
    }
    Ok(())
}

/// Verified bytes returned by [`open`] after confirming no `FMT-DATATOMB-1` tombstone (`275`)
/// and recomputing the `FMT-CAS-1` root through S0 `fforest_core::cas` (`218`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedBytes {
    pub format_id: String,
    pub digest: Digest32,
    pub primary_name: String,
    pub bytes: Vec<u8>,
    pub files: BTreeMap<String, Vec<u8>>,
}

/// Active revocation set decoded from `mirror/tombstones.ndjson`.
#[derive(Clone, Debug, Default)]
struct TombstoneIndex {
    sources: BTreeSet<String>,
    entries: BTreeSet<(String, Digest32)>,
    digests: BTreeSet<Digest32>,
    lines: Vec<TombstoneLine>,
    last_raw: Option<Vec<u8>>,
}

impl TombstoneIndex {
    fn load(root: &Path) -> Result<Self, Refusal> {
        let path = root.join(TOMBSTONES_REL);
        if !path.exists() {
            return Ok(Self::default());
        }
        let meta = fs::symlink_metadata(&path)
            .map_err(|_| ref_at(REF_218, "data.exchange.tombstones.meta"))?;
        if !meta.file_type().is_file() {
            return Err(ref_at(REF_218, "data.exchange.tombstones.non_regular"));
        }
        let raw = fs::read(&path).map_err(|_| ref_at(REF_218, "data.exchange.tombstones.read"))?;
        let lines = verify_tombstone_journal(&raw)?;
        let last_raw = raw
            .strip_suffix(b"\n")
            .unwrap_or(&raw)
            .split(|&b| b == b'\n')
            .rfind(|l| !l.is_empty())
            .map(<[u8]>::to_vec);
        let mut idx = Self {
            sources: BTreeSet::new(),
            entries: BTreeSet::new(),
            digests: BTreeSet::new(),
            lines,
            last_raw,
        };
        for line in &idx.lines {
            match &line.target {
                TombstoneTarget::Source(s) => {
                    idx.sources.insert(s.clone());
                }
                TombstoneTarget::Entry { format_id, digest } => {
                    idx.entries.insert((format_id.clone(), *digest));
                    idx.digests.insert(*digest);
                }
            }
        }
        Ok(idx)
    }

    fn is_entry_revoked(&self, format_id: &str, digest: Digest32) -> bool {
        self.entries.contains(&(format_id.to_owned(), digest)) || self.digests.contains(&digest)
    }

    fn is_source_revoked(&self, source_id: &str) -> bool {
        self.sources.contains(source_id)
    }

    fn next_seq_and_prev(&self) -> (u64, Option<Digest32>) {
        let seq = (self.lines.len() as u64) + 1;
        let prev = self
            .last_raw
            .as_deref()
            .map(TombstoneLine::chain_digest);
        (seq, prev)
    }
}

fn select_primary_name(files: &BTreeMap<String, Vec<u8>>) -> Option<String> {
    for candidate in ["payload.json", "payload.bin", "payload.txt"] {
        if files.contains_key(candidate) {
            return Some(candidate.to_owned());
        }
    }
    files.keys().next().cloned()
}

fn read_entry_dir_nofollow(
    dir: &Path,
    loc: &str,
    skip_receipt: bool,
    open_counter: Option<&AtomicU64>,
) -> Result<(String, BTreeMap<String, Vec<u8>>), Failure> {
    let dir_meta = fs::symlink_metadata(dir).map_err(|_| {
        Failure::refused_at(218, 8, loc, format!("missing directory {}", dir.display()))
    })?;
    if !dir_meta.file_type().is_dir() {
        return Err(Failure::refused_at(
            218,
            8,
            loc,
            format!("entry root is not a real directory: {}", dir.display()),
        ));
    }
    let rd = fs::read_dir(dir).map_err(|e| {
        Failure::refused_at(218, 8, loc, format!("cannot read {}: {e}", dir.display()))
    })?;
    let mut names = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| Failure::refused_at(218, 8, loc, e.to_string()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if skip_receipt && name == RECEIPT_FILE {
            continue;
        }
        names.push(name);
    }
    names.sort();
    if names.is_empty() {
        return Err(Failure::refused_at(
            218,
            8,
            loc,
            format!("directory contains no files: {}", dir.display()),
        ));
    }
    let mut files = BTreeMap::new();
    for name in names {
        let path = dir.join(&name);
        let bytes = read_regular_nofollow(&path, loc, open_counter)?;
        files.insert(name, bytes);
    }
    let primary = select_primary_name(&files)
        .ok_or_else(|| Failure::refused_at(218, 8, loc, "no primary payload file"))?;
    Ok((primary, files))
}

/// Main-side reader helper (`BD-117`, B3D-WP-00-18, B3D-WP-03-65, B3D-LEAD-21b).
///
/// Refuses `FFOREST-REF-275` (`SourceRevoked`, exit 7) when the digest (or any source it holds)
/// is tombstoned in `mirror/tombstones.ndjson`, and recomputes the `FMT-CAS-1` root via S0
/// `fforest_core::cas::root` on every call (`FFOREST-REF-218` on mismatch or non-regular entry).
/// Never reads `receipt.json`.
pub fn open(root: &Path, format_id: &str, digest: Digest32) -> Result<VerifiedBytes, Refusal> {
    if format_id.is_empty()
        || format_id == "."
        || format_id == ".."
        || format_id.contains('/')
        || format_id.contains('\\')
    {
        return Err(ref_at(REF_218, "data.exchange.open.format_id"));
    }
    let tombs = TombstoneIndex::load(root)?;
    if tombs.is_entry_revoked(format_id, digest) {
        return Err(ref_at(REF_275, "data.exchange.open.revoked_entry"));
    }
    let dir = root
        .join("exchange")
        .join(format_id)
        .join(digest.to_string());
    let (primary_name, files) = read_entry_dir_nofollow(&dir, "data.exchange.open", true, None)
        .map_err(|_| ref_at(REF_218, "data.exchange.open.read"))?;
    let primary_bytes = files
        .get(&primary_name)
        .ok_or_else(|| ref_at(REF_218, "data.exchange.open.primary"))?
        .clone();
    let actual = cas::root(&primary_bytes)
        .map_err(|_| ref_at(REF_218, "data.exchange.open.cas"))?;
    if actual != digest {
        return Err(ref_at(REF_218, "data.exchange.open.digest_mismatch"));
    }
    let refs = extract_closure_refs(format_id, &primary_bytes);
    for src in &refs.sources {
        if tombs.is_source_revoked(src) {
            return Err(ref_at(REF_275, "data.exchange.open.revoked_source"));
        }
    }
    for d in &refs.digests {
        if tombs.digests.contains(d) {
            return Err(ref_at(REF_275, "data.exchange.open.revoked_dependency"));
        }
    }
    Ok(VerifiedBytes {
        format_id: format_id.to_owned(),
        digest,
        primary_name,
        bytes: primary_bytes,
        files,
    })
}

/// Fault-injection hook used only by durability tests (`atomic_install_crash`,
/// `receipt_layout_and_checks`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FaultPoint {
    BeforeReceipt,
    BeforeRename,
}

/// Outcome of the `fforest-ingest scan <format-id> <digest>` leaf check (B3D-WP-03-83).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScanVerdict {
    Clean,
    Held,
}

/// Injectable dictionary-scan callback (`fforest-ingest scan` subprocess in production).
pub type ScanHook<'a> = &'a dyn Fn(&Path, &str, Digest32) -> Result<ScanVerdict, Failure>;

/// Optional counters and fault hooks for `promote_with`.
#[derive(Default)]
pub struct PromoteHooks<'a> {
    pub caller_is_mirror: Option<bool>,
    pub scan: Option<ScanHook<'a>>,
    pub fault: Option<FaultPoint>,
    pub open_calls: Option<&'a AtomicU64>,
    pub cas_calls: Option<&'a AtomicU64>,
    pub decoder_calls: Option<&'a AtomicU64>,
}

/// Result of a `data exchange promote` call.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PromoteOutcome {
    Promoted {
        receipt: PromoteReceipt,
        raw_receipt: Vec<u8>,
        reused: bool,
    },
    /// The dictionary scan leaf returned `staged: [], refusal: null` (uncertain match).
    /// Entry was NOT installed and `exchange/` is byte-for-byte unchanged (B3D-WP-03-83).
    Held {
        format_id: String,
        digest: Digest32,
        reason: String,
    },
}

struct TempDirGuard {
    path: PathBuf,
    armed: bool,
}

impl TempDirGuard {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

fn run_ingest_scan_subprocess(
    root: &Path,
    format_id: &str,
    digest: Digest32,
) -> Result<ScanVerdict, Failure> {
    let bin = ingest_bin_path();
    let argv = vec![
        "--staging".to_owned(),
        root.to_string_lossy().into_owned(),
        "scan".to_owned(),
        format_id.to_owned(),
        digest.to_string(),
    ];
    let out = fforest_runtime::run_subprocess(&bin, &argv, Some(root))
        .map_err(failure_from_refusal)?;
    parse_scan_leaf_stdout(&out.stdout, format_id, digest)
}

/// Strictly decode the single canonical P-8 `IngestLeafResult` line emitted by
/// `fforest-ingest scan <format-id> <digest>` (B3D-WP-03-83).
pub fn parse_scan_leaf_stdout(
    raw_stdout: &[u8],
    format_id: &str,
    digest: Digest32,
) -> Result<ScanVerdict, Failure> {
    let trimmed = raw_stdout.strip_suffix(b"\n").unwrap_or(raw_stdout);
    if trimmed.is_empty() || trimmed.contains(&b'\n') || trimmed.contains(&b'\r') {
        return Err(Failure::refused_at(
            218,
            8,
            "data.exchange.scan.line_count",
            "fforest-ingest scan must emit exactly one canonical P-8 line",
        ));
    }
    let result: IngestLeafResult = decode(trimmed).map_err(failure_from_refusal)?;
    result.validate().map_err(failure_from_refusal)?;
    let reencoded = encode(&result).map_err(failure_from_refusal)?;
    if reencoded.as_slice() != trimmed {
        return Err(Failure::refused_at(
            218,
            8,
            "data.exchange.scan.noncanonical",
            "fforest-ingest scan line is not canonical P-8 JSON",
        ));
    }
    if let Some(refusal) = result.refusal {
        return Err(Failure::from(refusal));
    }
    if result.staged.is_empty() {
        return Ok(ScanVerdict::Held);
    }
    if result.staged.len() == 1
        && result.staged[0].0 == format_id
        && result.staged[0].1 == digest
    {
        return Ok(ScanVerdict::Clean);
    }
    Err(Failure::refused_at(
        218,
        8,
        "data.exchange.scan.unexpected_staged",
        "fforest-ingest scan staged list did not match target (format_id, digest)",
    ))
}

#[derive(Default)]
struct ClosureRefs {
    sources: BTreeSet<String>,
    digests: BTreeSet<Digest32>,
    terms_pins: Vec<(String, Sha256)>,
    licences: Option<LicenceSet>,
    has_notice_sha: bool,
}

fn source_key_prefix(source_id: &str) -> &str {
    // Allow exact source key match first; callers compare both exact and prefix when resolving.
    source_id
}

fn find_source_row<'a>(rows: &'a [SourceRow], source_id: &str) -> Option<&'a SourceRow> {
    if let Some(exact) = rows.iter().find(|r| r.key == source_id) {
        return Some(exact);
    }
    rows.iter()
        .filter(|r| source_id.starts_with(&r.key) && source_id[r.key.len()..].starts_with('.'))
        .max_by_key(|r| r.key.len())
}

fn extract_closure_refs(format_id: &str, primary_bytes: &[u8]) -> ClosureRefs {
    let mut refs = ClosureRefs::default();
    match format_id {
        "FMT-CORPUS-1" => {
            if let Ok(m) = decode::<ValidationCorpusManifest>(primary_bytes) {
                for s in &m.sources {
                    refs.sources.insert(s.source_id.clone());
                    refs.terms_pins.push((s.source_id.clone(), s.terms_sha256));
                    for p in &s.products {
                        for l in &p.lineage {
                            refs.sources.insert(l.clone());
                        }
                    }
                    if let Some(mask) = s.coverage_mask_ref {
                        refs.digests.insert(mask);
                    }
                }
                for (k, ob) in &m.licences.sources {
                    refs.sources.insert(k.clone());
                    for l in &ob.lineage {
                        refs.sources.insert(l.clone());
                    }
                }
                if let Some(mill) = m.analog_mill_universe {
                    refs.digests.insert(mill);
                }
                for lb in &m.compiled_landbase_digests {
                    refs.digests.insert(*lb);
                }
                for pc in &m.pair_corpora {
                    refs.digests.insert(*pc);
                }
                refs.has_notice_sha = m.notice_bundle_sha256.is_some();
                refs.licences = Some(m.licences);
            }
        }
        "FMT-MILLU-1" => {
            if let Ok(u) = canonical::from_bytes::<AnalogMillUniverse>(primary_bytes) {
                for (k, ob) in &u.sources.sources {
                    refs.sources.insert(k.clone());
                    for l in &ob.lineage {
                        refs.sources.insert(l.clone());
                    }
                }
                for ev in &u.events {
                    refs.digests.insert(ev.evidence);
                    if let Some(sup) = ev.supersedes {
                        refs.digests.insert(sup);
                    }
                }
                refs.licences = Some(u.sources);
            }
        }
        "FMT-SNAP-1" => {
            if let Ok(s) = Snapshot::from_p8(primary_bytes) {
                refs.sources.insert(s.source().as_str().to_owned());
                refs.terms_pins
                    .push((s.source().as_str().to_owned(), s.terms_sha256()));
            }
        }
        "FMT-PRESALE-1" => {
            if let Ok(p) = canonical::from_bytes::<PresaleManifest>(primary_bytes) {
                refs.sources.insert(p.source_id);
                refs.digests.insert(p.snapshot.0);
            }
        }
        "FMT-NOTICE-1" => {
            if let Ok(n) = decode::<NoticeBundle>(primary_bytes) {
                for line in &n.entries {
                    refs.sources.insert(line.entry.source_id.clone());
                    refs.terms_pins
                        .push((line.entry.source_id.clone(), line.terms_sha256));
                }
            }
        }
        "FMT-DATASRC-1" => {
            if let Ok(r) = decode::<DataSourceRecord>(primary_bytes) {
                refs.sources.insert(r.source_id.clone());
                refs.terms_pins.push((r.source_id, r.terms_sha256));
                if let Some(mask) = r.coverage_mask_ref {
                    refs.digests.insert(mask);
                }
            } else if let Ok(r) = decode::<MirrorReceipt>(primary_bytes) {
                refs.sources.insert(r.source_id.clone());
                refs.terms_pins.push((r.source_id, r.terms_sha256));
            } else if let Ok(r) = decode::<QuarantineReport>(primary_bytes) {
                refs.sources.insert(r.source_id);
                refs.digests.insert(r.cas_digest);
            }
        }
        _ => {}
    }
    refs
}

fn load_pinned_terms(root: &Path) -> Result<BTreeMap<String, Sha256>, Failure> {
    let mut pins = BTreeMap::new();
    let dir = root.join("mirror").join("receipts");
    if !dir.is_dir() {
        return Ok(pins);
    }
    let rd = fs::read_dir(&dir)
        .map_err(|e| Failure::refused_at(518, 8, "data.exchange.pins.dir", e.to_string()))?;
    for entry in rd {
        let entry = entry
            .map_err(|e| Failure::refused_at(518, 8, "data.exchange.pins.entry", e.to_string()))?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let raw = fs::read(&path)
            .map_err(|e| Failure::refused_at(518, 8, "data.exchange.pins.read", e.to_string()))?;
        let receipt: MirrorReceipt = decode(&raw).map_err(|_| {
            Failure::refused_at(518, 8, "data.exchange.pins.decode", "invalid mirror receipt")
        })?;
        pins.insert(receipt.source_id, receipt.terms_sha256);
    }
    Ok(pins)
}

fn licence_needs_notice(lic: &LicenceSet) -> bool {
    lic.tiers.contains(&LicenceTierKey::T2)
        || lic
            .sources
            .values()
            .any(|s| s.tier == LicenceTierKey::T2 || s.notice.is_some())
}

fn check_ancestry_terms_authority(
    root: &Path,
    format_id: &str,
    digest: Digest32,
    files: &BTreeMap<String, Vec<u8>>,
    primary_bytes: &[u8],
    tombs: &TombstoneIndex,
) -> Result<(), Failure> {
    // Tombstone check (275 SourceRevoked).
    if tombs.is_entry_revoked(format_id, digest) {
        return Err(Failure::from(ref_at(
            REF_275,
            "data.exchange.promote.revoked_entry",
        )));
    }
    let refs = extract_closure_refs(format_id, primary_bytes);
    for src in &refs.sources {
        if tombs.is_source_revoked(src) {
            return Err(Failure::from(ref_at(
                REF_275,
                "data.exchange.promote.revoked_source",
            )));
        }
    }
    for dep in &refs.digests {
        if tombs.digests.contains(dep) {
            return Err(Failure::from(ref_at(
                REF_275,
                "data.exchange.promote.revoked_dependency",
            )));
        }
    }

    // Optional lineage.json sidecar (used by membership-only formats when carrying source pins).
    if let Some(lin_bytes) = files.get("lineage.json")
        && let Ok(val) = canonical::decode(lin_bytes)
    {
        if let Some(Value::Array(srcs)) = val.get("sources") {
            for s in srcs {
                if let Value::Str(id) = s
                    && tombs.is_source_revoked(id)
                {
                    return Err(Failure::from(ref_at(
                        REF_275,
                        "data.exchange.promote.revoked_lineage_source",
                    )));
                }
            }
        }
        if let Some(Value::Array(digs)) = val.get("digests") {
            for d in digs {
                if let Value::Str(hex) = d
                    && let Ok(parsed) = Digest32::from_hex_full(hex)
                    && tombs.digests.contains(&parsed)
                {
                    return Err(Failure::from(ref_at(
                        REF_275,
                        "data.exchange.promote.revoked_lineage_digest",
                    )));
                }
            }
        }
    }

    // Registered source rows (sources.toml) & mirror terms pin verification (518).
    let sources_path = root.join(SOURCES_REL);
    let source_rows = if sources_path.is_file() {
        let raw = fs::read(&sources_path)
            .map_err(|e| Failure::refused_at(518, 8, "data.exchange.sources.read", e.to_string()))?;
        decode_sources_or_empty(&raw)?
    } else {
        Vec::new()
    };

    let pinned_terms = load_pinned_terms(root)?;
    for (src_id, terms_sha) in &refs.terms_pins {
        if let Some(expected) = pinned_terms.get(src_id)
            && expected != terms_sha
        {
            return Err(Failure::refused_at(
                518,
                8,
                "data.exchange.terms.pin_mismatch",
                format!("source `{src_id}` terms_sha256 differs from registered mirror pin"),
            ));
        }
        if !source_rows.is_empty() && find_source_row(&source_rows, source_key_prefix(src_id)).is_none() {
            return Err(Failure::refused_at(
                518,
                8,
                "data.exchange.ancestry.unknown_source",
                format!("source `{src_id}` has no row in registries/sources.toml"),
            ));
        }
    }

    // Licence authority checks: T4 banned -> 251; T2 missing notice -> 253.
    if let Some(lic) = &refs.licences {
        if lic.has_t4_banned() {
            return Err(Failure::from(ref_at(REF_251, "data.exchange.authority.t4")));
        }
        if format_id == "FMT-CORPUS-1" && licence_needs_notice(lic) && !refs.has_notice_sha {
            return Err(Failure::from(ref_at(
                REF_253,
                "data.exchange.authority.missing_notice",
            )));
        }
    }
    for src_id in &refs.sources {
        if let Some(row) = find_source_row(&source_rows, src_id) {
            if matches!(row.licence, LicenceTier::T4Banned { .. }) {
                return Err(Failure::from(ref_at(
                    REF_251,
                    "data.exchange.authority.source_t4",
                )));
            }
            // B3D-WP-03-60: T3 verbatim scan in main via S0 `verbatim_scan` (264).
            if let LicenceTier::T3IsolatedOrFactsOnly {
                max_verbatim_bytes, ..
            } = row.licence
            {
                let custody_dir = root.join("custody").join("sources").join(&row.key);
                if custody_dir.is_dir() {
                    let mut cnames = Vec::new();
                    let rd = fs::read_dir(&custody_dir).map_err(|e| {
                        Failure::refused_at(218, 8, "data.exchange.custody.dir", e.to_string())
                    })?;
                    for ent in rd {
                        let ent = ent.map_err(|e| {
                            Failure::refused_at(218, 8, "data.exchange.custody.ent", e.to_string())
                        })?;
                        cnames.push(ent.file_name().to_string_lossy().into_owned());
                    }
                    cnames.sort();
                    for cname in cnames {
                        let cpath = custody_dir.join(&cname);
                        let cbytes =
                            read_regular_nofollow(&cpath, "data.exchange.custody.file", None)?;
                        for (mname, mbytes) in files {
                            if mname == RECEIPT_FILE {
                                continue;
                            }
                            verbatim_scan(mbytes, &cbytes, max_verbatim_bytes)
                                .map_err(failure_from_refusal)?;
                        }
                    }
                }
            }
        }
    }

    // Raw T3 payload flag check for FMT-DATASRC-1 DataSourceRecord when no facts-only isolation.
    if format_id == "FMT-DATASRC-1"
        && let Ok(dsr) = decode::<DataSourceRecord>(primary_bytes)
        && dsr.licence.key() == LicenceTierKey::T4
    {
        return Err(Failure::from(ref_at(
            REF_251,
            "data.exchange.authority.datasrc_t4",
        )));
    }
    if files.contains_key("raw_t3.bin") {
        return Err(Failure::from(ref_at(
            REF_264,
            "data.exchange.authority.raw_t3_export",
        )));
    }
    Ok(())
}

fn require_mirror_blob(root: &Path, expected: Sha256, loc: &str) -> Result<(), Failure> {
    let p = root.join("mirror").join("blobs").join(expected.to_hex());
    if !p.exists() {
        return Err(Failure::from(ref_at(REF_267, loc)));
    }
    let bytes = read_regular_nofollow(&p, loc, None)?;
    if sha256(&bytes) != expected {
        return Err(Failure::from(ref_at(REF_218, loc)));
    }
    Ok(())
}

fn require_promoted_root(
    root: &Path,
    candidates: &[&str],
    digest: Digest32,
    tombs: &TombstoneIndex,
    cas_counter: Option<&AtomicU64>,
    loc: &str,
) -> Result<(), Failure> {
    if tombs.digests.contains(&digest) {
        return Err(Failure::from(ref_at(REF_275, loc)));
    }
    for fmt in candidates {
        let dir = root.join("exchange").join(fmt).join(digest.to_string());
        if dir.exists() {
            let (pname, files) = read_entry_dir_nofollow(&dir, loc, true, None)?;
            let pbytes = files
                .get(&pname)
                .ok_or_else(|| Failure::from(ref_at(REF_218, loc)))?;
            verify_cas_root_s0(pbytes, digest, loc, cas_counter)?;
            return Ok(());
        }
    }
    Err(Failure::from(ref_at(REF_267, loc)))
}

fn require_notice_bundle_sha(root: &Path, expected: Sha256) -> Result<(), Failure> {
    let notice_dir = root.join("exchange").join("FMT-NOTICE-1");
    if notice_dir.is_dir() {
        let rd = fs::read_dir(&notice_dir)
            .map_err(|_| Failure::from(ref_at(REF_218, "data.exchange.corpus.notice_dir")))?;
        for ent in rd.flatten() {
            let p = ent.path().join("payload.json");
            if p.is_file()
                && let Ok(bytes) = read_regular_nofollow(&p, "data.exchange.corpus.notice_file", None)
                && sha256(&bytes) == expected
            {
                return Ok(());
            }
        }
    }
    require_mirror_blob(root, expected, "data.exchange.corpus.notice_missing")
}

fn require_snapshot_id(
    root: &Path,
    expected: fforest_core::ids::SnapshotId,
    cas_counter: Option<&AtomicU64>,
) -> Result<(), Failure> {
    let snap_dir = root.join("exchange").join("FMT-SNAP-1");
    if snap_dir.is_dir() {
        let rd = fs::read_dir(&snap_dir)
            .map_err(|_| Failure::from(ref_at(REF_218, "data.exchange.presale.snap_dir")))?;
        for ent in rd.flatten() {
            let name = ent.file_name().to_string_lossy().into_owned();
            let Ok(dig) = Digest32::from_hex_full(&name) else {
                continue;
            };
            if let Ok((pname, files)) =
                read_entry_dir_nofollow(&ent.path(), "data.exchange.presale.snap_entry", true, None)
                && let Some(bytes) = files.get(&pname)
                && verify_cas_root_s0(bytes, dig, "data.exchange.presale.snap_cas", cas_counter)
                    .is_ok()
                && let Ok(snap) = Snapshot::from_p8(bytes)
                && snap.id() == expected
            {
                return Ok(());
            }
        }
    }
    let mirror_snap = root
        .join("mirror")
        .join("snapshots")
        .join(format!("{}.json", expected.0));
    if mirror_snap.exists() {
        let bytes = read_regular_nofollow(&mirror_snap, "data.exchange.presale.mirror_snap", None)?;
        let snap = Snapshot::from_p8(&bytes).map_err(failure_from_refusal)?;
        if snap.id() != expected {
            return Err(Failure::from(ref_at(
                REF_218,
                "data.exchange.presale.snapshot_id_mismatch",
            )));
        }
        return Ok(());
    }
    Err(Failure::from(ref_at(
        REF_267,
        "data.exchange.presale.snapshot_missing",
    )))
}

fn check_canonical_p8_bytes<T: Canonical>(raw: &[u8], loc: &str) -> Result<T, Failure> {
    let parsed: T = canonical::from_bytes(raw)
        .map_err(|e| Failure::refused_at(218, 8, loc, e.to_string()))?;
    let reencoded = canonical::to_bytes(&parsed)
        .map_err(|e| Failure::refused_at(218, 8, loc, e.to_string()))?;
    if reencoded.as_slice() != raw {
        return Err(Failure::refused_at(
            218,
            8,
            loc,
            "staged payload is not canonical P-8 JSON",
        ));
    }
    Ok(parsed)
}

fn parse_and_verify_payload(
    root: &Path,
    format_id: &str,
    files: &BTreeMap<String, Vec<u8>>,
    primary_bytes: &[u8],
    tombs: &TombstoneIndex,
    hooks: &PromoteHooks<'_>,
) -> Result<(), Failure> {
    let bump_decoder = || {
        if let Some(c) = hooks.decoder_calls {
            c.fetch_add(1, Ordering::Relaxed);
        }
    };

    match format_id {
        "FMT-CORPUS-1" => {
            bump_decoder();
            let manifest: ValidationCorpusManifest =
                check_canonical_p8_bytes(primary_bytes, "data.exchange.parse.corpus")?;
            manifest.validate().map_err(failure_from_refusal)?;
            if manifest.licences.has_t4_banned() {
                return Err(Failure::from(ref_at(REF_251, "data.exchange.parse.corpus_t4")));
            }
            if licence_needs_notice(&manifest.licences) {
                let Some(nsha) = manifest.notice_bundle_sha256 else {
                    return Err(Failure::from(ref_at(
                        REF_253,
                        "data.exchange.parse.corpus_missing_notice",
                    )));
                };
                require_notice_bundle_sha(root, nsha)?;
            } else if let Some(nsha) = manifest.notice_bundle_sha256 {
                require_notice_bundle_sha(root, nsha)?;
            }
            if let Some(mill_root) = manifest.analog_mill_universe {
                require_promoted_root(
                    root,
                    &["FMT-MILLU-1"],
                    mill_root,
                    tombs,
                    hooks.cas_calls,
                    "data.exchange.corpus.missing_mill_universe",
                )?;
            }
            for lb in &manifest.compiled_landbase_digests {
                require_promoted_root(
                    root,
                    &["FMT-LB-1"],
                    *lb,
                    tombs,
                    hooks.cas_calls,
                    "data.exchange.corpus.missing_landbase",
                )?;
            }
            for pc in &manifest.pair_corpora {
                require_promoted_root(
                    root,
                    &["FMT-FIAPAIR-1", "FMT-BCCORPUS-1"],
                    *pc,
                    tombs,
                    hooks.cas_calls,
                    "data.exchange.corpus.missing_pair_corpus",
                )?;
            }
            for src in &manifest.sources {
                if src.licence.key() == LicenceTierKey::T4 {
                    return Err(Failure::from(ref_at(REF_251, "data.exchange.parse.source_t4")));
                }
                require_mirror_blob(
                    root,
                    src.content_sha256,
                    "data.exchange.corpus.missing_content_blob",
                )?;
                require_mirror_blob(
                    root,
                    src.terms_sha256,
                    "data.exchange.corpus.missing_terms_blob",
                )?;
            }
            Ok(())
        }
        "FMT-DATASRC-1" => {
            bump_decoder();
            let raw_val = canonical::decode(primary_bytes).map_err(|e| {
                Failure::refused_at(218, 8, "data.exchange.parse.datasrc", e.to_string())
            })?;
            let reencoded = canonical::encode(&raw_val).map_err(|e| {
                Failure::refused_at(218, 8, "data.exchange.parse.datasrc", e.to_string())
            })?;
            if reencoded.as_slice() != primary_bytes {
                return Err(Failure::refused_at(
                    218,
                    8,
                    "data.exchange.parse.datasrc_noncanonical",
                    "FMT-DATASRC-1 payload is not canonical P-8 JSON",
                ));
            }
            if let Ok(qr) = QuarantineReport::from_value(&raw_val) {
                qr.validate().map_err(failure_from_refusal)?;
                let sum = qr
                    .rows_emitted
                    .checked_add(qr.rows_redacted)
                    .and_then(|v| v.checked_add(qr.rows_not_observable))
                    .and_then(|v| v.checked_add(qr.rows_dropped));
                if qr.rows_dropped != 0 || sum != Some(qr.rows_read) {
                    return Err(Failure::refused_at(
                        218,
                        8,
                        "data.exchange.parse.quarantine_conservation",
                        "quarantine row conservation violated or rows_dropped > 0",
                    ));
                }
                return Ok(());
            }
            if let Ok(dsr) = DataSourceRecord::from_value(&raw_val) {
                dsr.validate().map_err(failure_from_refusal)?;
                return Ok(());
            }
            if let Ok(mr) = MirrorReceipt::from_value(&raw_val) {
                mr.validate().map_err(failure_from_refusal)?;
                return Ok(());
            }
            if EmittedRow::from_value(&raw_val).is_ok() {
                return Ok(());
            }
            if let Ok(res) = IngestLeafResult::from_value(&raw_val) {
                res.validate().map_err(failure_from_refusal)?;
                return Ok(());
            }
            Err(Failure::refused_at(
                218,
                8,
                "data.exchange.parse.datasrc_unknown",
                "payload did not decode as any FMT-DATASRC-1 record type",
            ))
        }
        "FMT-NOTICE-1" => {
            bump_decoder();
            let bundle: NoticeBundle =
                check_canonical_p8_bytes(primary_bytes, "data.exchange.parse.notice")?;
            bundle.validate().map_err(failure_from_refusal)?;
            let Some(notice_txt) = files.get("NOTICE.txt") else {
                return Err(Failure::refused_at(
                    218,
                    8,
                    "data.exchange.parse.notice_txt_missing",
                    "FMT-NOTICE-1 entry missing staged NOTICE.txt",
                ));
            };
            if sha256(notice_txt) != bundle.notice_txt {
                return Err(Failure::refused_at(
                    218,
                    8,
                    "data.exchange.parse.notice_txt_digest",
                    "NOTICE.txt SHA-256 does not match attribution bundle",
                ));
            }
            Ok(())
        }
        "FMT-MILLU-1" => {
            bump_decoder();
            let univ: AnalogMillUniverse =
                check_canonical_p8_bytes(primary_bytes, "data.exchange.parse.millu")?;
            univ.validate().map_err(failure_from_refusal)?;
            if univ.sources.has_t4_banned() {
                return Err(Failure::from(ref_at(REF_251, "data.exchange.parse.millu_t4")));
            }
            Ok(())
        }
        "FMT-SNAP-1" => {
            bump_decoder();
            let snap = Snapshot::from_p8(primary_bytes).map_err(failure_from_refusal)?;
            if snap.p8_bytes().as_slice() != primary_bytes {
                return Err(Failure::refused_at(
                    218,
                    8,
                    "data.exchange.parse.snap_noncanonical",
                    "FMT-SNAP-1 payload is not canonical P-8 JSON",
                ));
            }
            if snap.witness().is_some() {
                return Err(Failure::refused_at(
                    218,
                    8,
                    "data.exchange.parse.snap_witness_forbidden",
                    "resolver snapshot crossing into main must carry witness = null",
                ));
            }
            let recomputed = snap.id();
            if let Some(claimed_bytes) = files.get("snapshot_id.txt") {
                let claimed = std::str::from_utf8(claimed_bytes)
                    .map_err(|_| Failure::refused_at(218, 8, "data.exchange.parse.snap_id_utf8", "invalid snapshot_id.txt"))?
                    .trim();
                if claimed != recomputed.0.to_string() {
                    return Err(Failure::refused_at(
                        218,
                        8,
                        "data.exchange.parse.snap_id_mismatch",
                        format!("recomputed SnapshotId {} differs from claimed {claimed}", recomputed.0),
                    ));
                }
            }
            Ok(())
        }
        "FMT-PRESALE-1" => {
            bump_decoder();
            let manifest: PresaleManifest =
                check_canonical_p8_bytes(primary_bytes, "data.exchange.parse.presale")?;
            manifest.validate().map_err(failure_from_refusal)?;
            require_snapshot_id(root, manifest.snapshot, hooks.cas_calls)?;
            require_mirror_blob(
                root,
                manifest.patterns_sha256,
                "data.exchange.presale.missing_patterns",
            )?;
            if let Some(tsha) = manifest.text_sha256 {
                require_mirror_blob(root, tsha, "data.exchange.presale.missing_text")?;
            }
            Ok(())
        }
        // Membership-only formats (FMT-LB-1, FMT-SURF-1, FMT-CARDPARITY-1, FMT-FIAPAIR-1,
        // FMT-BCCORPUS-1, and any additional format listed in a fixture crossings.toml):
        // intentionally invoke zero content decoder here ("their codecs stay with their owners").
        _ => Ok(()),
    }
}

fn write_and_sync(path: &Path, bytes: &[u8]) -> Result<(), Failure> {
    let mut f = File::create(path)
        .map_err(|e| Failure::io(format!("create {}: {e}", path.display())))?;
    f.write_all(bytes)
        .map_err(|e| Failure::io(format!("write {}: {e}", path.display())))?;
    f.sync_all()
        .map_err(|e| Failure::io(format!("fsync {}: {e}", path.display())))?;
    Ok(())
}

/// Execute §30.5 G-XCHG promote (`staging/<format-id>/<digest>/` -> `exchange/<format-id>/<digest>/`).
///
/// Refusals leave `exchange/` byte-for-byte unchanged.
pub fn promote_with(
    root: &Path,
    format_id: &str,
    digest: Digest32,
    hooks: &PromoteHooks<'_>,
) -> Result<PromoteOutcome, Failure> {
    // Step 1: Role check BEFORE opening any file (B3D-WP-03-48).
    let is_mirror = hooks.caller_is_mirror.unwrap_or_else(caller_is_mirror);
    if !is_mirror {
        return Err(role_denied_mirror("data exchange promote"));
    }
    validate_path_token(format_id, "data.exchange.promote.format_id")?;

    let digest_hex = digest.to_string();
    let staged_rel = format!("staging/{format_id}/{digest_hex}");
    let promoted_rel = format!("exchange/{format_id}/{digest_hex}");
    let staged_dir = root.join("staging").join(format_id).join(&digest_hex);
    let final_dir = root.join("exchange").join(format_id).join(&digest_hex);

    // Step 2: `regular_file` — open all staged files no-follow & non-blocking (`218` on any symlink/FIFO/dir).
    let (primary_name, staged_files) =
        read_entry_dir_nofollow(&staged_dir, "data.exchange.regular_file", true, hooks.open_calls)?;
    let primary_bytes = staged_files
        .get(&primary_name)
        .ok_or_else(|| Failure::refused_at(218, 8, "data.exchange.regular_file", "missing payload"))?;

    // Step 3: `digest` — recompute FMT-CAS-1 root via S0 fforest_core::cas (B3D-LEAD-21b).
    verify_cas_root_s0(primary_bytes, digest, "data.exchange.digest", hooks.cas_calls)?;

    // Step 4: `listed_format` — decode registries/crossings.toml via S0 fforest_core::assurance (522).
    let crossings_path = root.join(CROSSINGS_REL);
    let crossings_bytes = fs::read(&crossings_path).map_err(|_| {
        Failure::refused_at(
            522,
            8,
            "data.exchange.listed_format.missing_registry",
            "exchange an INV-SUB-1 artifact (registries/crossings.toml unreadable)",
        )
    })?;
    let crossings = decode_crossings_toml(&crossings_bytes)
        .map_err(|e| Failure::refused_at(e.code, 8, e.locator, e.detail))?;
    let allowlist = listed_exchange_formats(&crossings);
    if !allowlist.contains(format_id) {
        return Err(Failure::refused_at(
            522,
            8,
            "data.exchange.listed_format.unlisted",
            format!("unlisted exchange format `{format_id}`; exchange an INV-SUB-1 artifact"),
        ));
    }

    // Step 5a: `ancestry`, `terms`, `authority` (including FMT-DATATOMB-1 275 and T3 verbatim 264).
    let tombs = TombstoneIndex::load(root).map_err(failure_from_refusal)?;
    check_ancestry_terms_authority(root, format_id, digest, &staged_files, primary_bytes, &tombs)?;

    // Exact retry check: if final entry already exists with identical verified bytes, return stored
    // P-8 PromoteReceipt verbatim without touching the directory (preserving inode & mtime).
    if final_dir.exists() {
        let (_ep, existing_files) =
            read_entry_dir_nofollow(&final_dir, "data.exchange.retry.existing", true, None)?;
        if existing_files == staged_files {
            let receipt_path = final_dir.join(RECEIPT_FILE);
            let raw_receipt =
                read_regular_nofollow(&receipt_path, "data.exchange.retry.receipt", None)?;
            let receipt: PromoteReceipt =
                check_canonical_p8_bytes(&raw_receipt, "data.exchange.retry.receipt_decode")?;
            receipt.validate().map_err(failure_from_refusal)?;
            return Ok(PromoteOutcome::Promoted {
                receipt,
                raw_receipt,
                reused: true,
            });
        }
        return Err(Failure::refused_at(
            218,
            8,
            "data.exchange.retry.mismatch",
            "existing promoted entry differs from staged bytes",
        ));
    }

    // Step 5b: `scan` — dictionary scan through isolated `fforest-ingest scan` leaf (B3D-WP-03-83).
    let scan_verdict = match hooks.scan {
        Some(f) => f(root, format_id, digest)?,
        None => run_ingest_scan_subprocess(root, format_id, digest)?,
    };
    if scan_verdict == ScanVerdict::Held {
        return Ok(PromoteOutcome::Held {
            format_id: format_id.to_owned(),
            digest,
            reason: "uncertain dictionary scan match; held without install".to_owned(),
        });
    }

    // Step 6: `parse` — decode actual bytes for native M0 formats; membership-only skips decoders.
    parse_and_verify_payload(root, format_id, &staged_files, primary_bytes, &tombs, hooks)?;

    // Step 7: Assemble in a mirror-owned temp directory OUTSIDE `exchange/` on the same FS.
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_parent = root.join(TMP_ROOT_DIR);
    fs::create_dir_all(&tmp_parent)
        .map_err(|e| Failure::io(format!("create {}: {e}", tmp_parent.display())))?;
    let assembly_dir = tmp_parent.join(format!(
        "{format_id}-{digest_hex}-{}-{seq}",
        std::process::id()
    ));
    fs::create_dir(&assembly_dir)
        .map_err(|e| Failure::io(format!("create {}: {e}", assembly_dir.display())))?;
    let mut guard = TempDirGuard::new(assembly_dir.clone());

    for (name, bytes) in &staged_files {
        write_and_sync(&assembly_dir.join(name), bytes)?;
    }

    if hooks.fault == Some(FaultPoint::BeforeReceipt) {
        return Err(Failure::io("injected fault before writing PromoteReceipt"));
    }

    // Step 8: Write P-8 `PromoteReceipt` LAST.
    let receipt = PromoteReceipt {
        format_id: format_id.to_owned(),
        digest,
        staged_path: staged_rel,
        promoted_path: promoted_rel,
        checks: PROMOTE_CHECKS.iter().map(|s| (*s).to_owned()).collect(),
    };
    receipt.validate().map_err(failure_from_refusal)?;
    let raw_receipt = canonical::to_bytes(&receipt)
        .map_err(|e| Failure::refused_at(218, 8, "data.exchange.receipt.encode", e.to_string()))?;
    write_and_sync(&assembly_dir.join(RECEIPT_FILE), &raw_receipt)?;

    if hooks.fault == Some(FaultPoint::BeforeRename) {
        return Err(Failure::io("injected fault before atomic rename into exchange/"));
    }

    let exchange_root = root.join("exchange");
    let created_exchange_root = !exchange_root.exists();
    let format_parent = exchange_root.join(format_id);
    let created_format_parent = !format_parent.exists();
    fs::create_dir_all(&format_parent)
        .map_err(|e| Failure::io(format!("create {}: {e}", format_parent.display())))?;

    if let Err(e) = fs::rename(&assembly_dir, &final_dir) {
        if created_format_parent {
            let _ = fs::remove_dir(&format_parent);
        }
        if created_exchange_root {
            let _ = fs::remove_dir(&exchange_root);
        }
        return Err(Failure::io(format!(
            "rename {} -> {}: {e}",
            assembly_dir.display(),
            final_dir.display()
        )));
    }
    guard.disarm();
    if let Ok(parent_handle) = File::open(&format_parent) {
        let _ = parent_handle.sync_all();
    }
    Ok(PromoteOutcome::Promoted {
        receipt,
        raw_receipt,
        reused: false,
    })
}

fn append_tombstone_line(
    root: &Path,
    idx: &mut TombstoneIndex,
    target: TombstoneTarget,
    cause: TombstoneCause,
    evidence_sha256: Sha256,
    now: ForestTime,
) -> Result<TombstoneLine, Failure> {
    let (seq, prev) = idx.next_seq_and_prev();
    let line = TombstoneLine {
        seq,
        prev,
        target: target.clone(),
        cause,
        evidence_sha256,
        at: format_utc_second(now),
    };
    let raw = line.to_p8().map_err(failure_from_refusal)?;
    let journal_path = root.join(TOMBSTONES_REL);
    if let Some(parent) = journal_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| Failure::io(format!("create {}: {e}", parent.display())))?;
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&journal_path)
        .map_err(|e| Failure::io(format!("open {}: {e}", journal_path.display())))?;
    f.write_all(&raw)
        .and_then(|()| f.write_all(b"\n"))
        .and_then(|()| f.sync_all())
        .map_err(|e| Failure::io(format!("append {}: {e}", journal_path.display())))?;

    match &target {
        TombstoneTarget::Source(s) => {
            idx.sources.insert(s.clone());
        }
        TombstoneTarget::Entry { format_id, digest } => {
            idx.entries.insert((format_id.clone(), *digest));
            idx.digests.insert(*digest);
        }
    }
    idx.last_raw = Some(raw);
    idx.lines.push(line.clone());
    Ok(line)
}

fn move_to_withdrawn(root: &Path, format_id: &str, digest: Digest32) -> Result<String, Failure> {
    let hex = digest.to_string();
    let src = root.join("exchange").join(format_id).join(&hex);
    if !src.exists() {
        return Err(Failure::from(ref_at(
            REF_267,
            "data.exchange.withdraw.missing_entry",
        )));
    }
    let dst_parent = root.join("withdrawn").join(format_id);
    fs::create_dir_all(&dst_parent)
        .map_err(|e| Failure::io(format!("create {}: {e}", dst_parent.display())))?;
    let dst = dst_parent.join(&hex);
    fs::rename(&src, &dst).map_err(|e| {
        Failure::io(format!(
            "move {} -> {}: {e}",
            src.display(),
            dst.display()
        ))
    })?;
    Ok(format!("withdrawn/{format_id}/{hex}"))
}

fn list_promoted_entries(root: &Path) -> Result<Vec<(String, Digest32)>, Failure> {
    let ex_root = root.join("exchange");
    if !ex_root.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    let rd = fs::read_dir(&ex_root)
        .map_err(|e| Failure::io(format!("read {}: {e}", ex_root.display())))?;
    for fmt_ent in rd {
        let fmt_ent = fmt_ent.map_err(|e| Failure::io(e.to_string()))?;
        let fmt_path = fmt_ent.path();
        if !fmt_path.is_dir() {
            continue;
        }
        let fmt_id = fmt_ent.file_name().to_string_lossy().into_owned();
        let inner = fs::read_dir(&fmt_path)
            .map_err(|e| Failure::io(format!("read {}: {e}", fmt_path.display())))?;
        for dig_ent in inner {
            let dig_ent = dig_ent.map_err(|e| Failure::io(e.to_string()))?;
            let hex = dig_ent.file_name().to_string_lossy().into_owned();
            if let Ok(dig) = Digest32::from_hex_full(&hex) {
                entries.push((fmt_id.clone(), dig));
            }
        }
    }
    entries.sort();
    Ok(entries)
}

fn compute_reverse_closure(
    root: &Path,
    source_id: &str,
) -> Result<Vec<(String, Digest32)>, Failure> {
    let all = list_promoted_entries(root)?;
    let mut meta: BTreeMap<(String, Digest32), (BTreeSet<String>, BTreeSet<Digest32>)> =
        BTreeMap::new();
    let mut snap_ids: BTreeMap<Digest32, Digest32> = BTreeMap::new();
    for (fmt, dig) in &all {
        let dir = root.join("exchange").join(fmt).join(dig.to_string());
        let Ok((pname, files)) =
            read_entry_dir_nofollow(&dir, "data.exchange.withdraw.scan", true, None)
        else {
            continue;
        };
        let Some(pbytes) = files.get(&pname) else {
            continue;
        };
        let mut refs = extract_closure_refs(fmt, pbytes);
        if fmt == "FMT-SNAP-1"
            && let Ok(s) = Snapshot::from_p8(pbytes)
        {
            snap_ids.insert(*dig, s.id().0);
        }
        if let Some(lin_bytes) = files.get("lineage.json")
            && let Ok(val) = canonical::decode(lin_bytes)
        {
            if let Some(Value::Array(srcs)) = val.get("sources") {
                for s in srcs {
                    if let Value::Str(id) = s {
                        refs.sources.insert(id.clone());
                    }
                }
            }
            if let Some(Value::Array(digs)) = val.get("digests") {
                for d in digs {
                    if let Value::Str(hex) = d
                        && let Ok(parsed) = Digest32::from_hex_full(hex)
                    {
                        refs.digests.insert(parsed);
                    }
                }
            }
        }
        meta.insert((fmt.clone(), *dig), (refs.sources, refs.digests));
    }

    let mut affected: BTreeSet<(String, Digest32)> = BTreeSet::new();
    let mut revoked_digests: BTreeSet<Digest32> = BTreeSet::new();
    loop {
        let before = affected.len();
        for (key, (srcs, digs)) in &meta {
            if affected.contains(key) {
                continue;
            }
            let hits_source = srcs.iter().any(|s| {
                s == source_id
                    || (s.starts_with(source_id) && s[source_id.len()..].starts_with('.'))
            });
            let hits_digest = digs.iter().any(|d| revoked_digests.contains(d));
            if hits_source || hits_digest {
                affected.insert(key.clone());
                revoked_digests.insert(key.1);
                if let Some(sid) = snap_ids.get(&key.1) {
                    revoked_digests.insert(*sid);
                }
            }
        }
        if affected.len() == before {
            break;
        }
    }
    Ok(affected.into_iter().collect())
}

fn read_evidence_sha256(path: &Path) -> Result<Sha256, Failure> {
    if !path.exists() {
        return Err(Failure::from(ref_at(
            REF_267,
            "data.exchange.withdraw.missing_evidence",
        )));
    }
    let bytes = read_regular_nofollow(path, "data.exchange.withdraw.evidence", None)?;
    Ok(sha256(&bytes))
}

/// Result of `data exchange withdraw` (entry or `--source` form).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WithdrawResult {
    pub tombstones: Vec<TombstoneLine>,
    pub moved: Vec<String>,
}

/// Withdraw a single promoted entry: append an `FMT-DATATOMB-1` Entry line, then move
/// `exchange/<format-id>/<digest>/` (with its receipts) to `withdrawn/<format-id>/<digest>/`.
pub fn withdraw_entry_with(
    root: &Path,
    format_id: &str,
    digest: Digest32,
    cause: TombstoneCause,
    evidence_path: &Path,
    caller_is_mirror_override: Option<bool>,
    now_override: Option<ForestTime>,
) -> Result<WithdrawResult, Failure> {
    if !caller_is_mirror_override.unwrap_or_else(caller_is_mirror) {
        return Err(role_denied_mirror("data exchange withdraw"));
    }
    validate_path_token(format_id, "data.exchange.withdraw.format_id")?;
    let evidence_sha = read_evidence_sha256(evidence_path)?;
    let entry_dir = root
        .join("exchange")
        .join(format_id)
        .join(digest.to_string());
    if !entry_dir.is_dir() {
        return Err(Failure::from(ref_at(
            REF_267,
            "data.exchange.withdraw.missing_entry",
        )));
    }
    let mut idx = TombstoneIndex::load(root).map_err(failure_from_refusal)?;
    let now = now_override.unwrap_or_else(fforest_runtime::wall_clock);
    let line = append_tombstone_line(
        root,
        &mut idx,
        TombstoneTarget::Entry {
            format_id: format_id.to_owned(),
            digest,
        },
        cause,
        evidence_sha,
        now,
    )?;
    let moved_path = move_to_withdrawn(root, format_id, digest)?;
    Ok(WithdrawResult {
        tombstones: vec![line],
        moved: vec![moved_path],
    })
}

/// Withdraw a source and its reverse dependency closure (`--source <source-id>`, B3D-WP-03-78).
///
/// Appends one `{"Source":"<source-id>"}` line first, then for each affected promoted entry in
/// sorted `(format_id, digest)` order appends an Entry line and moves it to `withdrawn/`.
pub fn withdraw_source_with(
    root: &Path,
    source_id: &str,
    cause: TombstoneCause,
    evidence_path: &Path,
    caller_is_mirror_override: Option<bool>,
    now_override: Option<ForestTime>,
) -> Result<WithdrawResult, Failure> {
    if !caller_is_mirror_override.unwrap_or_else(caller_is_mirror) {
        return Err(role_denied_mirror("data exchange withdraw"));
    }
    if source_id.trim().is_empty() {
        return Err(Failure::usage("--source must be non-empty"));
    }
    let evidence_sha = read_evidence_sha256(evidence_path)?;
    let mut idx = TombstoneIndex::load(root).map_err(failure_from_refusal)?;
    let closure = compute_reverse_closure(root, source_id)?;
    let now = now_override.unwrap_or_else(fforest_runtime::wall_clock);

    let mut tombstones = Vec::with_capacity(1 + closure.len());
    let mut moved = Vec::with_capacity(closure.len());
    tombstones.push(append_tombstone_line(
        root,
        &mut idx,
        TombstoneTarget::Source(source_id.to_owned()),
        cause,
        evidence_sha,
        now,
    )?);
    for (fmt_id, dig) in closure {
        tombstones.push(append_tombstone_line(
            root,
            &mut idx,
            TombstoneTarget::Entry {
                format_id: fmt_id.clone(),
                digest: dig,
            },
            cause,
            evidence_sha,
            now,
        )?);
        moved.push(move_to_withdrawn(root, &fmt_id, dig)?);
    }
    Ok(WithdrawResult { tombstones, moved })
}

/// CLI handler for `fforest data exchange promote <format-id> <digest>`.
pub fn promote_cli(args: &Invocation) -> Result<Value, Failure> {
    if !caller_is_mirror() {
        return Err(role_denied_mirror("data exchange promote"));
    }
    let [fmt_id, dig_hex] = args.positionals.as_slice() else {
        return Err(Failure::usage(
            "expected <format-id> <digest> positional arguments",
        ));
    };
    let digest = parse_digest_arg(dig_hex, "data.exchange.promote.digest")?;
    let root = data_root();
    match promote_with(&root, fmt_id, digest, &PromoteHooks::default())? {
        PromoteOutcome::Promoted { receipt, .. } => Ok(receipt.to_value()),
        PromoteOutcome::Held {
            format_id,
            digest,
            reason,
        } => Ok(Value::object([
            ("digest", digest.to_value()),
            ("format_id", Value::str(format_id)),
            ("held", Value::Bool(true)),
            ("reason", Value::str(reason)),
        ])),
    }
}

/// CLI handler for `fforest data exchange withdraw <format-id> <digest> | --source <source-id>`.
pub fn withdraw_cli(args: &Invocation) -> Result<Value, Failure> {
    if !caller_is_mirror() {
        return Err(role_denied_mirror("data exchange withdraw"));
    }
    let cause_raw = args.required("--cause")?;
    let cause = TombstoneCause::parse(cause_raw).ok_or_else(|| {
        Failure::usage(format!(
            "--cause must be ExcludedTerms or ProtectedLinkage, got `{cause_raw}`"
        ))
    })?;
    let evidence = PathBuf::from(args.required("--evidence")?);
    let root = data_root();

    let res = if let Some(source_id) = args.flags.get("--source") {
        if !args.positionals.is_empty() {
            return Err(Failure::usage(
                "supply either --source <source-id> or <format-id> <digest>, not both",
            ));
        }
        withdraw_source_with(&root, source_id, cause, &evidence, None, None)?
    } else {
        let [fmt_id, dig_hex] = args.positionals.as_slice() else {
            return Err(Failure::usage(
                "supply <format-id> <digest> or --source <source-id>",
            ));
        };
        let digest = parse_digest_arg(dig_hex, "data.exchange.withdraw.digest")?;
        withdraw_entry_with(&root, fmt_id, digest, cause, &evidence, None, None)?
    };
    Ok(Value::object([
        ("moved", res.moved.to_value()),
        ("tombstones", res.tombstones.to_value()),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verbs::generated::{built_verbs, run};
    use crate::{with_test_env, with_test_mirror_uid};
    use fforest_core::authz::Label;
    use fforest_core::data_contract::{
        AllowedUse, AnalogMillNode, EvidenceMethod, IsolationBoundary, MvcTier, NoticeEntry,
        NoticeLine, ProductRecord, SourceObligation,
    };
    use fforest_core::ids::{
        CellId, PersonId, Principal, ReleaseId, RoleId, SnapshotId, SourceId, TileId,
    };
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::refusal::{REF_265, REF_266};
    use fforest_core::registry::{self, Value as TomlValue};
    use fforest_core::time::{TimeBounds, TimeEvidence, TimeSource, VintageRef};
    use fforest_core::units::{EvidenceClass, ExactQty, MeasUnit, ProductClass};

    const REAL_CROSSINGS: &[u8] = include_bytes!("../../../../registries/crossings.toml");

    fn fresh_root(tag: &str) -> PathBuf {
        let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest-xchg-{tag}-{}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("registries")).unwrap();
        fs::write(dir.join(CROSSINGS_REL), REAL_CROSSINGS).unwrap();
        dir
    }

    fn clean_scan(_root: &Path, _fmt: &str, _dig: Digest32) -> Result<ScanVerdict, Failure> {
        Ok(ScanVerdict::Clean)
    }

    fn mirror_hooks<'a>() -> PromoteHooks<'a> {
        PromoteHooks {
            caller_is_mirror: Some(true),
            scan: Some(&clean_scan),
            ..PromoteHooks::default()
        }
    }

    fn tree_digest(dir: &Path) -> Digest32 {
        let mut acc = Vec::new();
        fn walk(base: &Path, cur: &Path, acc: &mut Vec<u8>) {
            let Ok(rd) = fs::read_dir(cur) else {
                return;
            };
            let mut entries: Vec<_> = rd.flatten().collect();
            entries.sort_by_key(|e| e.file_name());
            for e in entries {
                let p = e.path();
                let rel = p.strip_prefix(base).unwrap().to_string_lossy();
                acc.extend_from_slice(rel.as_bytes());
                acc.push(0);
                let Ok(m) = fs::symlink_metadata(&p) else {
                    continue;
                };
                if m.file_type().is_dir() {
                    acc.push(b'D');
                    walk(base, &p, acc);
                } else if m.file_type().is_file() {
                    acc.push(b'F');
                    let bytes = fs::read(&p).unwrap_or_default();
                    acc.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
                    acc.extend_from_slice(&bytes);
                } else {
                    acc.push(b'X');
                }
            }
        }
        if dir.exists() {
            acc.push(b'E');
            walk(dir, dir, &mut acc);
        } else {
            acc.push(b'N');
        }
        Digest32::derive("test.exchange.tree", &acc)
    }

    fn stage_primary(root: &Path, format_id: &str, name: &str, bytes: &[u8]) -> Digest32 {
        let dig = cas::root(bytes).unwrap();
        let dir = root.join("staging").join(format_id).join(dig.to_string());
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(name), bytes).unwrap();
        dig
    }

    fn write_blob(root: &Path, bytes: &[u8]) -> Sha256 {
        let h = sha256(bytes);
        let dir = root.join("mirror/blobs");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(h.to_hex()), bytes).unwrap();
        h
    }

    fn now_t() -> ForestTime {
        ForestTime::from_micros(1_772_323_200_000_000)
    }

    fn sample_time_bounds() -> TimeBounds {
        let t = now_t();
        TimeBounds::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn sample_mill_universe_2county(source_key: &str) -> AnalogMillUniverse {
        // §33.8 mill_universe_2county: 1.00 / 0.60 M t/yr receipts allocated 0.50 / 0.50 / 0.60
        // across three promoted aliases (one closed mill dropped).
        let mut sources = LicenceSet::default();
        sources.tiers.insert(LicenceTierKey::T1);
        sources.sources.insert(
            source_key.to_owned(),
            SourceObligation {
                terms_sha256: sha256(b"terms-v1"),
                terms_version: "2026-01".into(),
                tier: LicenceTierKey::T1,
                uses: [AllowedUse::Ingest, AllowedUse::Fit, AllowedUse::Derive]
                    .into_iter()
                    .collect(),
                isolation: None,
                notice: None,
                entitlement: None,
                lineage: vec![source_key.to_owned()],
            },
        );
        let cell = CellId {
            tile: TileId { y: 1, x: 2 },
            row: 3,
            col: 4,
        };
        let mk_node = |id: &str, grp: &str, kind: ProductClass, tons: i128| AnalogMillNode {
            id: id.into(),
            kind,
            haul_cell: cell,
            facility_group: grp.into(),
            receipts: ExactQty::new(tons, 2, MeasUnit(21)),
            receipt_year: 2025,
            receipt_class: EvidenceClass::Assumed,
            capacity: None,
            capacity_class: EvidenceClass::Assumed,
            opened_at: None,
            residue_outlets: Vec::new(),
        };
        AnalogMillUniverse {
            version: 1,
            id: "mill_universe_2county".into(),
            wedge: "Analog-SabinePine-01".into(),
            as_of: now_t(),
            nodes: vec![
                mk_node("Analog-Mill-01-sawlog", "Analog-Mill-01", ProductClass::Sawlog, 50),
                mk_node("Analog-Mill-02-sawlog", "Analog-Mill-02", ProductClass::Sawlog, 50),
                mk_node(
                    "Analog-Mill-03-pulpwood",
                    "Analog-Mill-03",
                    ProductClass::Pulpwood,
                    60,
                ),
            ],
            fringe: Vec::new(),
            out_of_radius: Vec::new(),
            events: Vec::new(),
            sources,
            label: Label::public(),
        }
    }

    fn sample_snapshot(source: &str, release: &str, body: &[u8]) -> Snapshot {
        let src_id = SourceId::new(source).unwrap();
        Snapshot::new(
            src_id.clone(),
            VintageRef {
                source: src_id,
                tag: release.to_owned(),
            },
            ReleaseId::new(release).unwrap(),
            sample_time_bounds(),
            sha256(body),
            now_t(),
            sha256(b"terms-v1"),
            Principal::Human {
                person: PersonId::new("op-mirror").unwrap(),
                role: RoleId::new("fforest-mirror").unwrap(),
            },
        )
        .unwrap()
    }

    fn sample_corpus(
        root: &Path,
        source_id: &str,
        mill_root: Option<Digest32>,
        lb_roots: Vec<Digest32>,
        terms_bytes: &[u8],
    ) -> ValidationCorpusManifest {
        let content_sha = write_blob(root, b"raw-corpus-source-data");
        let terms_sha = write_blob(root, terms_bytes);
        let mut licences = LicenceSet::default();
        licences.tiers.insert(LicenceTierKey::T1);
        licences.sources.insert(
            source_id.to_owned(),
            SourceObligation {
                terms_sha256: terms_sha,
                terms_version: "2026-01".into(),
                tier: LicenceTierKey::T1,
                uses: [AllowedUse::Ingest, AllowedUse::Fit].into_iter().collect(),
                isolation: None,
                notice: None,
                entitlement: None,
                lineage: vec![source_id.to_owned()],
            },
        );
        ValidationCorpusManifest {
            corpus_id: "mvc0-test".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: vec![DataSourceRecord {
                source_id: source_id.into(),
                canonical_url: "https://example.gov/data".into(),
                retrieved: sample_time_bounds(),
                content_sha256: content_sha,
                terms_url: "https://example.gov/terms".into(),
                terms_sha256: terms_sha,
                vintage_tag: "2026-01".into(),
                products: vec![ProductRecord {
                    product_id: "prod.a".into(),
                    fields: vec!["price".into()],
                    method: EvidenceMethod::AdministrativeReport,
                    error_model: None,
                    lineage: [source_id.to_owned()].into_iter().collect(),
                    native: None,
                }],
                coverage_mask_ref: None,
                licence: LicenceTier::T1PublicDomain,
                confidentiality: Label::public(),
                mvc_tier: MvcTier::Mvc0Wedge,
                dialect_id: "csv.v1".into(),
            }],
            licences,
            notice_bundle_sha256: None,
            compiled_landbase_digests: lb_roots,
            analog_mill_universe: mill_root,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        }
    }

    fn sample_quarantine_report(dropped: u64, read: u64) -> QuarantineReport {
        QuarantineReport {
            source_id: "tx.tfs.ttpt".into(),
            dialect_id: "ttpt.v1".into(),
            vendor: "tfs".into(),
            version: "1".into(),
            input_sha256: sha256(b"in"),
            max_bytes: 1_048_576,
            max_rows: 10_000,
            rows_read: read,
            rows_emitted: 8,
            rows_redacted: 1,
            rows_not_observable: 1,
            rows_dropped: dropped,
            notices: Vec::new(),
            pii_tokens_detected: 0,
            cas_digest: Digest32([0x33; 32]),
            stderr_digest: None,
            transferred: false,
        }
    }

    fn write_evidence(root: &Path, name: &str, body: &[u8]) -> (PathBuf, Sha256) {
        let p = root.join(name);
        fs::write(&p, body).unwrap();
        (p, sha256(body))
    }

    #[test]
    fn allowlist_exact() {
        let rows = decode_crossings_toml(REAL_CROSSINGS).unwrap();
        let set = listed_exchange_formats(&rows);
        for fmt in [
            "FMT-LB-1",
            "FMT-CORPUS-1",
            "FMT-DATASRC-1",
            "FMT-NOTICE-1",
            "FMT-MILLU-1",
            "FMT-SNAP-1",
            "FMT-FIAPAIR-1",
            "FMT-BCCORPUS-1",
            "FMT-SURF-1",
            "FMT-CARDPARITY-1",
            "FMT-PRESALE-1",
        ] {
            assert!(set.contains(fmt), "missing {fmt}");
        }
        let root = fresh_root("allowlist");
        for bad in ["FMT-FAINTENT-1", "FMT-ENV-1", "FMT-FOO-1", "FMT-MILLKEY-1"] {
            let dig = stage_primary(&root, bad, "payload.bin", b"opaque");
            let err = promote_with(&root, bad, dig, &mirror_hooks()).unwrap_err();
            assert_eq!(err.code, Some(522), "{bad}: {err:?}");
            assert_eq!(err.exit, 8);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn unlisted_format_522_exchange_unchanged() {
        let root = fresh_root("unlisted-522");
        let before = tree_digest(&root.join("exchange"));
        let dig = stage_primary(&root, "FMT-UNLISTED-9", "payload.bin", b"bad");
        let err = promote_with(&root, "FMT-UNLISTED-9", dig, &mirror_hooks()).unwrap_err();
        assert_eq!(err.code, Some(522));
        assert_eq!(err.exit, 8);
        assert_eq!(tree_digest(&root.join("exchange")), before);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn corpus_decode_and_roots() {
        let root = fresh_root("corpus-roots");
        let lb_dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"sealed-landbase-bytes");
        let missing_corpus = sample_corpus(&root, "tx.tfs.ttpt", None, vec![lb_dig], b"terms-v1");
        let cbytes = encode(&missing_corpus).unwrap();
        let cdig = stage_primary(&root, "FMT-CORPUS-1", "payload.json", &cbytes);

        // Bound LB root not yet in exchange/ -> 267.
        let before = tree_digest(&root.join("exchange"));
        let err = promote_with(&root, "FMT-CORPUS-1", cdig, &mirror_hooks()).unwrap_err();
        assert_eq!(err.code, Some(267));
        assert_eq!(err.exit, 8);
        assert_eq!(tree_digest(&root.join("exchange")), before);

        // Promote LB root first, then corpus succeeds and main opens it by digest.
        promote_with(&root, "FMT-LB-1", lb_dig, &mirror_hooks()).unwrap();
        let out = promote_with(&root, "FMT-CORPUS-1", cdig, &mirror_hooks()).unwrap();
        assert!(matches!(out, PromoteOutcome::Promoted { reused: false, .. }));
        let opened = open(&root, "FMT-CORPUS-1", cdig).unwrap();
        let decoded: ValidationCorpusManifest = decode(&opened.bytes).unwrap();
        assert_eq!(decoded, missing_corpus);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn datasrc_decode_conservation() {
        let root = fresh_root("datasrc-cons");
        let good = encode(&sample_quarantine_report(0, 10)).unwrap();
        let gd = stage_primary(&root, "FMT-DATASRC-1", "payload.json", &good);
        promote_with(&root, "FMT-DATASRC-1", gd, &mirror_hooks()).unwrap();

        let dropped = encode(&sample_quarantine_report(1, 11)).unwrap();
        let dd = stage_primary(&root, "FMT-DATASRC-1", "payload.json", &dropped);
        assert_eq!(
            promote_with(&root, "FMT-DATASRC-1", dd, &mirror_hooks())
                .unwrap_err()
                .code,
            Some(218)
        );

        let broken = encode(&sample_quarantine_report(0, 99)).unwrap();
        let bd = stage_primary(&root, "FMT-DATASRC-1", "payload.json", &broken);
        assert_eq!(
            promote_with(&root, "FMT-DATASRC-1", bd, &mirror_hooks())
                .unwrap_err()
                .code,
            Some(218)
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn notice_decode_recompute() {
        let root = fresh_root("notice-recomp");
        let txt = b"Attribution line for T2 source\n";
        let bundle = NoticeBundle {
            entries: vec![NoticeLine {
                entry: NoticeEntry {
                    source_id: "bc.open.vri".into(),
                    licence_id: "OGL-BC-2.0".into(),
                    text: "Contains information licensed under OGL-BC".into(),
                    change_note: None,
                },
                licence_url: "https://www2.gov.bc.ca/ogl".into(),
                terms_sha256: sha256(b"ogl-terms"),
            }],
            notice_txt: sha256(txt),
        };
        let bbytes = encode(&bundle).unwrap();
        let dig = stage_primary(&root, "FMT-NOTICE-1", "payload.json", &bbytes);
        let sdir = root.join("staging/FMT-NOTICE-1").join(dig.to_string());
        fs::write(sdir.join("NOTICE.txt"), b"TAMPERED notice\n").unwrap();
        assert_eq!(
            promote_with(&root, "FMT-NOTICE-1", dig, &mirror_hooks())
                .unwrap_err()
                .code,
            Some(218)
        );

        fs::write(sdir.join("NOTICE.txt"), txt).unwrap();
        promote_with(&root, "FMT-NOTICE-1", dig, &mirror_hooks()).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mill_universe_2county_promotes() {
        let root = fresh_root("millu-2county");
        let univ = sample_mill_universe_2county("us.tpo.south");
        let bytes = canonical::to_bytes(&univ).unwrap();
        let dig = stage_primary(&root, "FMT-MILLU-1", "payload.json", &bytes);
        promote_with(&root, "FMT-MILLU-1", dig, &mirror_hooks()).unwrap();
        let opened = open(&root, "FMT-MILLU-1", dig).unwrap();
        assert_eq!(cas::root(&opened.bytes).unwrap(), dig);
        let back: AnalogMillUniverse = canonical::from_bytes(&opened.bytes).unwrap();
        assert_eq!(back.nodes.len(), 3);
        assert_eq!(back.nodes[0].receipts.mantissa, 50);
        assert_eq!(back.nodes[1].receipts.mantissa, 50);
        assert_eq!(back.nodes[2].receipts.mantissa, 60);
        assert_eq!(back, univ);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn membership_only_formats() {
        let root = fresh_root("membership-only");
        let dec_calls = AtomicU64::new(0);
        let hooks = PromoteHooks {
            caller_is_mirror: Some(true),
            scan: Some(&clean_scan),
            decoder_calls: Some(&dec_calls),
            ..PromoteHooks::default()
        };
        for (i, fmt) in MEMBERSHIP_ONLY_FORMATS.iter().enumerate() {
            let payload = format!("opaque-member-{fmt}-{i}").into_bytes();
            let dig = stage_primary(&root, fmt, "payload.bin", &payload);
            promote_with(&root, fmt, dig, &hooks).unwrap();
            assert_eq!(open(&root, fmt, dig).unwrap().bytes, payload);
        }
        assert_eq!(dec_calls.load(Ordering::Relaxed), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn snap_listed_and_digest_checked() {
        let root = fresh_root("snap-listed");
        let snap = sample_snapshot("tx.tfs.ttpt", "2026-01", b"issue-body");
        let bytes = snap.p8_bytes();
        let dig = stage_primary(&root, "FMT-SNAP-1", "payload.json", &bytes);
        promote_with(&root, "FMT-SNAP-1", dig, &mirror_hooks()).unwrap();

        let mut flipped = bytes;
        flipped[0] ^= 0x01;
        let bad_dir = root.join("staging/FMT-SNAP-1").join(dig.to_string());
        fs::write(bad_dir.join("payload.json"), &flipped).unwrap();
        assert_eq!(
            promote_with(&root, "FMT-SNAP-1", dig, &mirror_hooks())
                .unwrap_err()
                .code,
            Some(218)
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn exact_retry_same_receipt() {
        let root = fresh_root("exact-retry");
        let dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"retry-payload");
        let PromoteOutcome::Promoted {
            raw_receipt: first,
            reused: r1,
            ..
        } = promote_with(&root, "FMT-LB-1", dig, &mirror_hooks()).unwrap()
        else {
            panic!("expected promoted");
        };
        assert!(!r1);
        let rec_path = root
            .join("exchange/FMT-LB-1")
            .join(dig.to_string())
            .join(RECEIPT_FILE);
        let m_before = fs::metadata(&rec_path).unwrap();
        #[cfg(unix)]
        let ino_before = {
            use std::os::unix::fs::MetadataExt;
            m_before.ino()
        };
        let mtime_before = m_before.modified().unwrap();

        let PromoteOutcome::Promoted {
            raw_receipt: second,
            reused: r2,
            ..
        } = promote_with(&root, "FMT-LB-1", dig, &mirror_hooks()).unwrap()
        else {
            panic!("expected reused promoted");
        };
        assert!(r2);
        assert_eq!(first, second);
        let m_after = fs::metadata(&rec_path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(m_after.ino(), ino_before);
        }
        assert_eq!(m_after.modified().unwrap(), mtime_before);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tamper_218_exchange_unchanged() {
        let root = fresh_root("tamper-218");
        let dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"original");
        fs::write(
            root.join("staging/FMT-LB-1")
                .join(dig.to_string())
                .join("payload.bin"),
            b"tampered",
        )
        .unwrap();
        let before = tree_digest(&root.join("exchange"));
        let err = promote_with(&root, "FMT-LB-1", dig, &mirror_hooks()).unwrap_err();
        assert_eq!(err.code, Some(218));
        assert_eq!(err.exit, 8);
        assert_eq!(tree_digest(&root.join("exchange")), before);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn pin_mismatch_518_exchange_unchanged() {
        let root = fresh_root("pin-518");
        fs::create_dir_all(root.join("mirror/receipts")).unwrap();
        let mr = MirrorReceipt {
            source_id: "tx.tfs.ttpt".into(),
            tool: "curl".into(),
            argv: vec![],
            http_status: 200,
            headers_sha256: sha256(b"hdr"),
            body_bytes: 4,
            content_sha256: sha256(b"raw-corpus-source-data"),
            terms_sha256: sha256(b"PINNED-TERMS"),
            members: vec![],
            retrieved: sample_time_bounds(),
        };
        fs::write(
            root.join("mirror/receipts/tx.tfs.ttpt.json"),
            encode(&mr).unwrap(),
        )
        .unwrap();
        let corpus = sample_corpus(&root, "tx.tfs.ttpt", None, vec![], b"DIFFERENT-TERMS");
        let dig = stage_primary(&root, "FMT-CORPUS-1", "payload.json", &encode(&corpus).unwrap());
        let before = tree_digest(&root.join("exchange"));
        let err = promote_with(&root, "FMT-CORPUS-1", dig, &mirror_hooks()).unwrap_err();
        assert_eq!(err.code, Some(518));
        assert_eq!(err.exit, 8);
        assert_eq!(tree_digest(&root.join("exchange")), before);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn agent_330_exchange_unchanged() {
        let root = fresh_root("agent-330");
        let dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"secret-staged");
        let before = tree_digest(&root.join("exchange"));
        let opens = AtomicU64::new(0);
        let hooks = PromoteHooks {
            caller_is_mirror: Some(false),
            open_calls: Some(&opens),
            scan: Some(&clean_scan),
            ..PromoteHooks::default()
        };
        let err = promote_with(&root, "FMT-LB-1", dig, &hooks).unwrap_err();
        assert_eq!(err.code, Some(330));
        assert_eq!(err.exit, 7);
        assert_eq!(opens.load(Ordering::Relaxed), 0);
        assert_eq!(tree_digest(&root.join("exchange")), before);

        // Env var cannot spoof role through CLI dispatcher either.
        let r_str = root.to_string_lossy().into_owned();
        let cli_out = with_test_env(
            &[("FFOREST_DATA_ROOT", &r_str), ("FFOREST_ROLE", "fforest-mirror")],
            || {
                with_test_mirror_uid(1000, 999, || {
                    run(
                        &[
                            "data".into(),
                            "exchange".into(),
                            "promote".into(),
                            "FMT-LB-1".into(),
                            dig.to_string(),
                        ],
                        None,
                    )
                })
            },
        );
        assert_eq!(cli_out.exit, 7);
        assert!(std::str::from_utf8(&cli_out.stdout).unwrap().contains("FFOREST-REF-330"));
        assert_eq!(tree_digest(&root.join("exchange")), before);
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn symlink_not_followed() {
        use std::os::unix::fs::symlink;
        let root = fresh_root("symlink-218");
        let outside = root.join("outside.bin");
        fs::write(&outside, b"do-not-follow").unwrap();
        let dig = cas::root(b"do-not-follow").unwrap();
        let sdir = root.join("staging/FMT-LB-1").join(dig.to_string());
        fs::create_dir_all(&sdir).unwrap();
        symlink(&outside, sdir.join("payload.bin")).unwrap();

        let opens = AtomicU64::new(0);
        let hooks = PromoteHooks {
            caller_is_mirror: Some(true),
            scan: Some(&clean_scan),
            open_calls: Some(&opens),
            ..PromoteHooks::default()
        };
        let before = tree_digest(&root.join("exchange"));
        let err = promote_with(&root, "FMT-LB-1", dig, &hooks).unwrap_err();
        assert_eq!(err.code, Some(218));
        assert_eq!(err.exit, 8);
        assert_eq!(opens.load(Ordering::Relaxed), 0);
        assert_eq!(tree_digest(&root.join("exchange")), before);

        // Subdirectory where a regular file is expected also refuses 218.
        fs::remove_file(sdir.join("payload.bin")).unwrap();
        fs::create_dir(sdir.join("payload.bin")).unwrap();
        assert_eq!(
            promote_with(&root, "FMT-LB-1", dig, &hooks)
                .unwrap_err()
                .code,
            Some(218)
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn listed_from_crossings_toml() {
        let root = fresh_root("custom-crossing");
        let custom = b"[[crossing]]\ncrossing = \"custom fixture\"\nfrom = \"Ingest\"\nto = \"Main\"\nformats = [\"FMT-CUSTOM-1\"]\nowner = \"test\"\n";
        fs::write(root.join(CROSSINGS_REL), custom).unwrap();
        let dig = stage_primary(&root, "FMT-CUSTOM-1", "payload.bin", b"custom-bytes");
        promote_with(&root, "FMT-CUSTOM-1", dig, &mirror_hooks()).unwrap();

        // Removing the row refuses 522.
        fs::write(root.join(CROSSINGS_REL), b"").unwrap();
        let dig2 = stage_primary(&root, "FMT-CUSTOM-1", "payload.bin", b"custom-bytes-2");
        assert_eq!(
            promote_with(&root, "FMT-CUSTOM-1", dig2, &mirror_hooks())
                .unwrap_err()
                .code,
            Some(522)
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn receipt_layout_and_checks() {
        let root = fresh_root("receipt-layout");
        let dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"layout-bytes");
        let fault_hooks = PromoteHooks {
            caller_is_mirror: Some(true),
            scan: Some(&clean_scan),
            fault: Some(FaultPoint::BeforeReceipt),
            ..PromoteHooks::default()
        };
        assert!(promote_with(&root, "FMT-LB-1", dig, &fault_hooks).is_err());
        assert!(!root.join("exchange/FMT-LB-1").join(dig.to_string()).exists());

        let PromoteOutcome::Promoted { receipt, .. } =
            promote_with(&root, "FMT-LB-1", dig, &mirror_hooks()).unwrap()
        else {
            panic!("expected promoted");
        };
        assert_eq!(receipt.format_id, "FMT-LB-1");
        assert_eq!(receipt.digest, dig);
        assert_eq!(receipt.promoted_path, format!("exchange/FMT-LB-1/{dig}"));
        assert_eq!(
            receipt.checks,
            vec![
                "regular_file",
                "digest",
                "listed_format",
                "ancestry",
                "terms",
                "authority",
                "scan",
                "parse",
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn snap_decode_snapshot_id_218() {
        let root = fresh_root("snap-id-218");
        let snap = sample_snapshot("tx.tfs.ttpt", "2026-02", b"issue-2");
        let dig = stage_primary(&root, "FMT-SNAP-1", "payload.json", &snap.p8_bytes());
        let sdir = root.join("staging/FMT-SNAP-1").join(dig.to_string());
        fs::write(
            sdir.join("snapshot_id.txt"),
            Digest32([0xee; 32]).to_string(),
        )
        .unwrap();
        let before = tree_digest(&root.join("exchange"));
        assert_eq!(
            promote_with(&root, "FMT-SNAP-1", dig, &mirror_hooks())
                .unwrap_err()
                .code,
            Some(218)
        );
        assert_eq!(tree_digest(&root.join("exchange")), before);

        fs::write(sdir.join("snapshot_id.txt"), snap.id().0.to_string()).unwrap();
        promote_with(&root, "FMT-SNAP-1", dig, &mirror_hooks()).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn dictionary_scan_before_install() {
        let root = fresh_root("dict-scan");
        let dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"scan-subject");
        let before = tree_digest(&root.join("exchange"));

        // Exact parcel hit -> 265, exchange unchanged.
        let parcel_hit = |_: &Path, _: &str, _: Digest32| -> Result<ScanVerdict, Failure> {
            let line = encode(&IngestLeafResult {
                leaf: "scan".into(),
                staged: vec![],
                refusal: Some(ref_at(REF_265, "data.conf.scan.parcel_hits_1.rows_1")),
            })
            .unwrap();
            parse_scan_leaf_stdout(&line, "FMT-LB-1", dig)
        };
        let err = promote_with(
            &root,
            "FMT-LB-1",
            dig,
            &PromoteHooks {
                caller_is_mirror: Some(true),
                scan: Some(&parcel_hit),
                ..PromoteHooks::default()
            },
        )
        .unwrap_err();
        assert_eq!(err.code, Some(265));
        assert_eq!(tree_digest(&root.join("exchange")), before);

        // Exact entity hit -> 266, exchange unchanged.
        let entity_hit = |_: &Path, _: &str, _: Digest32| -> Result<ScanVerdict, Failure> {
            let line = encode(&IngestLeafResult {
                leaf: "scan".into(),
                staged: vec![],
                refusal: Some(ref_at(REF_266, "data.conf.scan.entity_hits_1.rows_2")),
            })
            .unwrap();
            parse_scan_leaf_stdout(&line, "FMT-LB-1", dig)
        };
        let err2 = promote_with(
            &root,
            "FMT-LB-1",
            dig,
            &PromoteHooks {
                caller_is_mirror: Some(true),
                scan: Some(&entity_hit),
                ..PromoteHooks::default()
            },
        )
        .unwrap_err();
        assert_eq!(err2.code, Some(266));
        assert_eq!(tree_digest(&root.join("exchange")), before);

        // Uncertain match (`staged: [], refusal: null`) -> Held, exchange unchanged.
        let uncertain = |_: &Path, _: &str, _: Digest32| -> Result<ScanVerdict, Failure> {
            let line = encode(&IngestLeafResult {
                leaf: "scan".into(),
                staged: vec![],
                refusal: None,
            })
            .unwrap();
            parse_scan_leaf_stdout(&line, "FMT-LB-1", dig)
        };
        let held = promote_with(
            &root,
            "FMT-LB-1",
            dig,
            &PromoteHooks {
                caller_is_mirror: Some(true),
                scan: Some(&uncertain),
                ..PromoteHooks::default()
            },
        )
        .unwrap();
        assert!(matches!(held, PromoteOutcome::Held { .. }));
        assert_eq!(tree_digest(&root.join("exchange")), before);

        // Clean (`staged: [(fmt, dig)], refusal: null`) -> Promoted.
        let clean = |_: &Path, f: &str, d: Digest32| -> Result<ScanVerdict, Failure> {
            let line = encode(&IngestLeafResult {
                leaf: "scan".into(),
                staged: vec![(f.to_owned(), d)],
                refusal: None,
            })
            .unwrap();
            parse_scan_leaf_stdout(&line, f, d)
        };
        let ok = promote_with(
            &root,
            "FMT-LB-1",
            dig,
            &PromoteHooks {
                caller_is_mirror: Some(true),
                scan: Some(&clean),
                ..PromoteHooks::default()
            },
        )
        .unwrap();
        assert!(matches!(ok, PromoteOutcome::Promoted { .. }));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn verbatim_over_cap_264() {
        let root = fresh_root("verbatim-264");
        let t3_sources = r#"
[[source]]
key = "t3.report"
publisher = "Publisher"
canonical_url = "https://example.org/t3"
terms_url = "https://example.org/terms"

[source.licence]
tier = "T3IsolatedOrFactsOnly"
boundary = "FactsOnlyNoRawExport"
max_verbatim_bytes = 12
"#;
        fs::write(root.join(SOURCES_REL), t3_sources).unwrap();
        fs::create_dir_all(root.join("custody/sources/t3.report")).unwrap();
        fs::write(
            root.join("custody/sources/t3.report/doc.txt"),
            b"prefix ABCDEFGHIJKLM suffix",
        )
        .unwrap();

        let _ = IsolationBoundary::FactsOnlyNoRawExport;
        let univ = sample_mill_universe_2county("t3.report");
        let ubytes = canonical::to_bytes(&univ).unwrap();

        // 13-byte overlap ("ABCDEFGHIJKLM") > max_verbatim_bytes (12) -> 264.
        let dig_over = stage_primary(&root, "FMT-MILLU-1", "payload.json", &ubytes);
        let sdir = root.join("staging/FMT-MILLU-1").join(dig_over.to_string());
        fs::write(sdir.join("notes.txt"), b"quote: ABCDEFGHIJKLM end").unwrap();
        let before = tree_digest(&root.join("exchange"));
        let err = promote_with(&root, "FMT-MILLU-1", dig_over, &mirror_hooks()).unwrap_err();
        assert_eq!(err.code, Some(264));
        assert_eq!(err.exit, 7);
        assert_eq!(tree_digest(&root.join("exchange")), before);

        // Exactly 12-byte overlap ("ABCDEFGHIJKL", no shared leading/trailing space) passes.
        fs::write(sdir.join("notes.txt"), b"quote:ABCDEFGHIJKL!end").unwrap();
        promote_with(&root, "FMT-MILLU-1", dig_over, &mirror_hooks()).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn presale_listed_and_decoded() {
        let root = fresh_root("presale");
        let snap = sample_snapshot("wa.dnr.auction", "2026-q1", b"sale-pkg");
        let sdig = stage_primary(&root, "FMT-SNAP-1", "payload.json", &snap.p8_bytes());
        let pat_sha = write_blob(&root, b"patterns-toml");
        let txt_sha = write_blob(&root, b"extracted-pdf-text");
        let manifest = PresaleManifest {
            source_id: "wa.dnr.auction".into(),
            package: "pkg-01".into(),
            sale_date: "2026-03-01".into(),
            snapshot: snap.id(),
            text_sha256: Some(txt_sha),
            patterns_sha256: pat_sha,
            breakdowns: vec!["grade".into(), "species".into()],
            qualifying: true,
            review: false,
            reason: None,
        };
        let mbytes = canonical::to_bytes(&manifest).unwrap();
        let mdig = stage_primary(&root, "FMT-PRESALE-1", "payload.json", &mbytes);

        // Absent snapshot -> 267, exchange unchanged.
        let before = tree_digest(&root.join("exchange"));
        assert_eq!(
            promote_with(&root, "FMT-PRESALE-1", mdig, &mirror_hooks())
                .unwrap_err()
                .code,
            Some(267)
        );
        assert_eq!(tree_digest(&root.join("exchange")), before);

        // Non-canonical JSON -> 218.
        let noncanon = format!(" {}", std::str::from_utf8(&mbytes).unwrap()).into_bytes();
        let ncdig = stage_primary(&root, "FMT-PRESALE-1", "payload.json", &noncanon);
        assert_eq!(
            promote_with(&root, "FMT-PRESALE-1", ncdig, &mirror_hooks())
                .unwrap_err()
                .code,
            Some(218)
        );

        // Promote snapshot, then presale manifest promotes cleanly.
        promote_with(&root, "FMT-SNAP-1", sdig, &mirror_hooks()).unwrap();
        let _ = SnapshotId(Digest32([0; 32]));
        promote_with(&root, "FMT-PRESALE-1", mdig, &mirror_hooks()).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn withdraw_appends_then_moves() {
        let root = fresh_root("withdraw-entry");
        let univ = sample_mill_universe_2county("us.tpo.south");
        let dig = stage_primary(
            &root,
            "FMT-MILLU-1",
            "payload.json",
            &canonical::to_bytes(&univ).unwrap(),
        );
        promote_with(&root, "FMT-MILLU-1", dig, &mirror_hooks()).unwrap();
        let (ev_path, ev_sha) = write_evidence(&root, "linkage.txt", b"evidence-body");

        // Non-mirror euid -> 330, journal absent, exchange unchanged.
        let before = tree_digest(&root.join("exchange"));
        let denied = withdraw_entry_with(
            &root,
            "FMT-MILLU-1",
            dig,
            TombstoneCause::ProtectedLinkage,
            &ev_path,
            Some(false),
            Some(now_t()),
        )
        .unwrap_err();
        assert_eq!(denied.code, Some(330));
        assert_eq!(denied.exit, 7);
        assert!(!root.join(TOMBSTONES_REL).exists());
        assert_eq!(tree_digest(&root.join("exchange")), before);

        // Mirror role appends seq=1, prev=null, at ending Z, moves entry + receipt to withdrawn/.
        let res = withdraw_entry_with(
            &root,
            "FMT-MILLU-1",
            dig,
            TombstoneCause::ProtectedLinkage,
            &ev_path,
            Some(true),
            Some(now_t()),
        )
        .unwrap();
        assert_eq!(res.tombstones.len(), 1);
        assert_eq!(res.tombstones[0].seq, 1);
        assert_eq!(res.tombstones[0].prev, None);
        assert_eq!(res.tombstones[0].evidence_sha256, ev_sha);
        assert!(res.tombstones[0].at.ends_with('Z'));
        assert!(!root.join("exchange/FMT-MILLU-1").join(dig.to_string()).exists());
        assert!(
            root.join("withdrawn/FMT-MILLU-1")
                .join(dig.to_string())
                .join(RECEIPT_FILE)
                .is_file()
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn withdraw_source_closure() {
        let root = fresh_root("withdraw-source");
        let mill_s = sample_mill_universe_2county("src.revoked");
        let mill_dig = stage_primary(
            &root,
            "FMT-MILLU-1",
            "payload.json",
            &canonical::to_bytes(&mill_s).unwrap(),
        );
        promote_with(&root, "FMT-MILLU-1", mill_dig, &mirror_hooks()).unwrap();

        // Corpus referencing revoked mill transitively.
        let corpus_s = sample_corpus(&root, "src.other", Some(mill_dig), vec![], b"terms");
        let corpus_dig = stage_primary(
            &root,
            "FMT-CORPUS-1",
            "payload.json",
            &encode(&corpus_s).unwrap(),
        );
        promote_with(&root, "FMT-CORPUS-1", corpus_dig, &mirror_hooks()).unwrap();

        // Unrelated entry stays in exchange/.
        let safe_dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"unrelated-landbase");
        promote_with(&root, "FMT-LB-1", safe_dig, &mirror_hooks()).unwrap();

        let (ev_path, ev_sha) = write_evidence(&root, "terms.txt", b"counsel-exclusion");
        let res = withdraw_source_with(
            &root,
            "src.revoked",
            TombstoneCause::ExcludedTerms,
            &ev_path,
            Some(true),
            Some(now_t()),
        )
        .unwrap();

        // First line Source, then Entry lines in sorted (format_id, digest) order: CORPUS before MILLU.
        assert_eq!(res.tombstones.len(), 3);
        assert_eq!(
            res.tombstones[0].target,
            TombstoneTarget::Source("src.revoked".into())
        );
        assert_eq!(
            res.tombstones[1].target,
            TombstoneTarget::Entry {
                format_id: "FMT-CORPUS-1".into(),
                digest: corpus_dig,
            }
        );
        assert_eq!(
            res.tombstones[2].target,
            TombstoneTarget::Entry {
                format_id: "FMT-MILLU-1".into(),
                digest: mill_dig,
            }
        );
        assert!(res.tombstones.iter().all(|l| l.evidence_sha256 == ev_sha));
        assert!(open(&root, "FMT-LB-1", safe_dig).is_ok());
        assert_eq!(open(&root, "FMT-MILLU-1", mill_dig).unwrap_err().code().0, 275);
        assert_eq!(
            open(&root, "FMT-CORPUS-1", corpus_dig).unwrap_err().code().0,
            275
        );
        // Re-promoting a new entry citing src.revoked refuses 275.
        let snap = sample_snapshot("src.revoked", "2026-09", b"new-body");
        let sdig = stage_primary(&root, "FMT-SNAP-1", "payload.json", &snap.p8_bytes());
        assert_eq!(
            promote_with(&root, "FMT-SNAP-1", sdig, &mirror_hooks())
                .unwrap_err()
                .code,
            Some(275)
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn withdrawn_open_275() {
        let root = fresh_root("withdrawn-275");
        let lb_dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"lb-to-revoke");
        promote_with(&root, "FMT-LB-1", lb_dig, &mirror_hooks()).unwrap();
        let (ev_path, _) = write_evidence(&root, "ev.txt", b"memo");
        withdraw_entry_with(
            &root,
            "FMT-LB-1",
            lb_dig,
            TombstoneCause::ExcludedTerms,
            &ev_path,
            Some(true),
            Some(now_t()),
        )
        .unwrap();

        let err = open(&root, "FMT-LB-1", lb_dig).unwrap_err();
        assert_eq!(err.code().0, 275);
        assert_eq!(err.exit().0, 7);

        let corpus = sample_corpus(&root, "tx.tfs.ttpt", None, vec![lb_dig], b"t");
        let cdig = stage_primary(&root, "FMT-CORPUS-1", "payload.json", &encode(&corpus).unwrap());
        let perr = promote_with(&root, "FMT-CORPUS-1", cdig, &mirror_hooks()).unwrap_err();
        assert_eq!(perr.code, Some(275));
        assert_eq!(perr.exit, 7);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn datatomb_chain() {
        let root = fresh_root("datatomb-chain");
        let d1 = stage_primary(&root, "FMT-LB-1", "payload.bin", b"one");
        let d2 = stage_primary(&root, "FMT-LB-1", "payload.bin", b"two");
        promote_with(&root, "FMT-LB-1", d1, &mirror_hooks()).unwrap();
        promote_with(&root, "FMT-LB-1", d2, &mirror_hooks()).unwrap();
        let (ev, _) = write_evidence(&root, "ev.txt", b"e");
        withdraw_entry_with(
            &root,
            "FMT-LB-1",
            d1,
            TombstoneCause::ExcludedTerms,
            &ev,
            Some(true),
            Some(now_t()),
        )
        .unwrap();
        withdraw_entry_with(
            &root,
            "FMT-LB-1",
            d2,
            TombstoneCause::ProtectedLinkage,
            &ev,
            Some(true),
            Some(now_t()),
        )
        .unwrap();

        let journal = fs::read(root.join(TOMBSTONES_REL)).unwrap();
        let lines: Vec<&[u8]> = journal.split(|&b| b == b'\n').filter(|l| !l.is_empty()).collect();
        assert_eq!(lines.len(), 2);
        let parsed = verify_tombstone_journal(&journal).unwrap();
        assert_eq!(parsed[0].prev, None);
        assert_eq!(
            parsed[1].prev,
            Some(Digest32::derive("FMT-DATATOMB-1", lines[0]))
        );

        let mut broken = String::from_utf8(journal).unwrap();
        broken = broken.replacen("ExcludedTerms", "ProtectedLinkage", 1);
        assert_eq!(
            verify_tombstone_journal(broken.as_bytes())
                .unwrap_err()
                .code()
                .0,
            218
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn verbs_rows_promote_withdraw() {
        let raw = include_bytes!("../../../../registries/verbs.toml");
        let doc = registry::parse("registries/verbs.toml", raw).unwrap();
        let TomlValue::Array(rows) = doc.root.get("verb").unwrap() else {
            panic!("missing verb array");
        };
        let find = |name: &str| {
            rows.iter()
                .find_map(|v| match v {
                    TomlValue::Table(t) if t.get("name") == Some(&TomlValue::Str(name.into())) => {
                        Some(t)
                    }
                    _ => None,
                })
                .expect(name)
        };
        for name in ["data exchange promote", "data exchange withdraw"] {
            let t = find(name);
            assert_eq!(t.get("kind"), Some(&TomlValue::Str("admin".into())));
            assert_eq!(
                t.get("runs_as"),
                Some(&TomlValue::Array(vec![TomlValue::Str("fforest-mirror".into())]))
            );
            let TomlValue::Array(refs) = t.get("refusals").unwrap() else {
                panic!("missing refusals");
            };
            assert!(refs.contains(&TomlValue::Str("FFOREST-REF-330".into())));
            let TomlValue::Table(mcp) = t.get("mcp").unwrap() else {
                panic!("missing mcp");
            };
            assert!(mcp.get("excluded").is_some());
        }
        let w = find("data exchange withdraw");
        let TomlValue::Array(wargs) = w.get("arg").unwrap() else {
            panic!("missing withdraw args");
        };
        let arg_names: BTreeSet<&str> = wargs
            .iter()
            .filter_map(|a| match a {
                TomlValue::Table(at) => match at.get("name") {
                    Some(TomlValue::Str(s)) => Some(s.as_str()),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        for required in ["<format_id>", "<digest>", "--source", "--cause", "--evidence"] {
            assert!(arg_names.contains(required), "missing {required}");
        }
    }

    #[test]
    fn adapters_promote_withdraw() {
        let names: Vec<&str> = built_verbs().iter().map(|v| v.name).collect();
        assert!(names.contains(&"data exchange promote"));
        assert!(names.contains(&"data exchange withdraw"));
        // Verify source-form withdraw passes parser with 0 positionals (role gate fires 330).
        let out = with_test_mirror_uid(1000, 500, || {
            run(
                &[
                    "data".into(),
                    "exchange".into(),
                    "withdraw".into(),
                    "--source".into(),
                    "tx.tfs.ttpt".into(),
                    "--cause".into(),
                    "ExcludedTerms".into(),
                    "--evidence".into(),
                    "ev.txt".into(),
                ],
                None,
            )
        });
        assert_eq!(out.exit, 7, "{}", out.stderr);
    }

    #[test]
    fn cas_checks_via_s0() {
        let root = fresh_root("cas-s0");
        let cas_calls = AtomicU64::new(0);
        let hooks = PromoteHooks {
            caller_is_mirror: Some(true),
            scan: Some(&clean_scan),
            cas_calls: Some(&cas_calls),
            ..PromoteHooks::default()
        };
        let dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"cas-checked");
        promote_with(&root, "FMT-LB-1", dig, &hooks).unwrap();
        assert_eq!(cas_calls.load(Ordering::Relaxed), 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn lb1_promote_for_bd131() {
        let root = fresh_root("lb1-bd131");
        let dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"mvc0-landbase-v1");
        let PromoteOutcome::Promoted { receipt, .. } =
            promote_with(&root, "FMT-LB-1", dig, &mirror_hooks()).unwrap()
        else {
            panic!("expected promoted");
        };
        assert_eq!(receipt.format_id, "FMT-LB-1");
        assert!(
            root.join("exchange/FMT-LB-1")
                .join(dig.to_string())
                .join(RECEIPT_FILE)
                .is_file()
        );
        assert_eq!(open(&root, "FMT-LB-1", dig).unwrap().bytes, b"mvc0-landbase-v1");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn atomic_install_crash() {
        let root = fresh_root("atomic-crash");
        let dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"crash-test");
        let before = tree_digest(&root.join("exchange"));
        let err = promote_with(
            &root,
            "FMT-LB-1",
            dig,
            &PromoteHooks {
                caller_is_mirror: Some(true),
                scan: Some(&clean_scan),
                fault: Some(FaultPoint::BeforeRename),
                ..PromoteHooks::default()
            },
        )
        .unwrap_err();
        assert_eq!(err.exit, 5);
        assert_eq!(tree_digest(&root.join("exchange")), before);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn main_recheck_on_open_218() {
        let root = fresh_root("recheck-open");
        let dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"intact-bytes");
        promote_with(&root, "FMT-LB-1", dig, &mirror_hooks()).unwrap();
        fs::write(
            root.join("exchange/FMT-LB-1")
                .join(dig.to_string())
                .join("payload.bin"),
            b"corrupt-bytes",
        )
        .unwrap();
        assert_eq!(open(&root, "FMT-LB-1", dig).unwrap_err().code().0, 218);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prop_refusal_never_mutates_exchange() {
        let root = fresh_root("prop-refusal");
        let seed_dig = stage_primary(&root, "FMT-LB-1", "payload.bin", b"baseline");
        promote_with(&root, "FMT-LB-1", seed_dig, &mirror_hooks()).unwrap();
        let baseline = tree_digest(&root.join("exchange"));
        let key = [0x1170_u32, 0xbeef_u32];

        for case in 0u32..64 {
            let blk = philox4x32_10([case, 1, 0, 0], key);
            let mode = blk[0] % 4;
            let payload = format!("case-{case}-{}", blk[1]).into_bytes();
            match mode {
                0 => {
                    let d = stage_primary(&root, "FMT-BAD-1", "payload.bin", &payload);
                    assert_eq!(
                        promote_with(&root, "FMT-BAD-1", d, &mirror_hooks())
                            .unwrap_err()
                            .code,
                        Some(522)
                    );
                }
                1 => {
                    let d = stage_primary(&root, "FMT-LB-1", "payload.bin", &payload);
                    fs::write(
                        root.join("staging/FMT-LB-1")
                            .join(d.to_string())
                            .join("payload.bin"),
                        b"x",
                    )
                    .unwrap();
                    assert_eq!(
                        promote_with(&root, "FMT-LB-1", d, &mirror_hooks())
                            .unwrap_err()
                            .code,
                        Some(218)
                    );
                }
                2 => {
                    let d = stage_primary(&root, "FMT-LB-1", "payload.bin", &payload);
                    let err = promote_with(
                        &root,
                        "FMT-LB-1",
                        d,
                        &PromoteHooks {
                            caller_is_mirror: Some(false),
                            scan: Some(&clean_scan),
                            ..PromoteHooks::default()
                        },
                    )
                    .unwrap_err();
                    assert_eq!(err.code, Some(330));
                }
                _ => {
                    let d = stage_primary(&root, "FMT-SNAP-1", "payload.json", b"{bad");
                    assert_eq!(
                        promote_with(&root, "FMT-SNAP-1", d, &mirror_hooks())
                            .unwrap_err()
                            .code,
                        Some(218)
                    );
                }
            }
            assert_eq!(tree_digest(&root.join("exchange")), baseline);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prop_promote_idempotent() {
        let root = fresh_root("prop-idemp");
        let key = [0x1171_u32, 0xcafe_u32];
        for case in 0u32..32 {
            let blk = philox4x32_10([case, 2, 0, 0], key);
            let fmt = MEMBERSHIP_ONLY_FORMATS[(blk[0] as usize) % MEMBERSHIP_ONLY_FORMATS.len()];
            let bytes = format!("idem-{case}-{}", blk[1]).into_bytes();
            let dig = stage_primary(&root, fmt, "payload.bin", &bytes);
            let PromoteOutcome::Promoted {
                raw_receipt: first, ..
            } = promote_with(&root, fmt, dig, &mirror_hooks()).unwrap()
            else {
                panic!("expected promoted");
            };
            let after_first = tree_digest(&root.join("exchange"));
            let reps = 1 + (blk[2] % 3);
            for _ in 0..reps {
                let PromoteOutcome::Promoted {
                    raw_receipt: again,
                    reused,
                    ..
                } = promote_with(&root, fmt, dig, &mirror_hooks()).unwrap()
                else {
                    panic!("expected reused");
                };
                assert!(reused);
                assert_eq!(again, first);
                assert_eq!(tree_digest(&root.join("exchange")), after_first);
            }
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prop_order_independent() {
        let key = [0x1172_u32, 0xf00d_u32];
        let items: Vec<(&str, Vec<u8>)> = (0u32..8)
            .map(|i| {
                let fmt = MEMBERSHIP_ONLY_FORMATS[(i as usize) % MEMBERSHIP_ONLY_FORMATS.len()];
                (fmt, format!("item-{i}").into_bytes())
            })
            .collect();

        let mut expected: Option<Digest32> = None;
        for perm in 0u32..16 {
            let root = fresh_root(&format!("prop-order-{perm}"));
            let mut order: Vec<usize> = (0..items.len()).collect();
            for i in (1..order.len()).rev() {
                let r = philox4x32_10([perm, i as u32, 0, 0], key)[0] as usize % (i + 1);
                order.swap(i, r);
            }
            for idx in order {
                let (fmt, ref bytes) = items[idx];
                let dig = stage_primary(&root, fmt, "payload.bin", bytes);
                promote_with(&root, fmt, dig, &mirror_hooks()).unwrap();
            }
            let td = tree_digest(&root.join("exchange"));
            if let Some(exp) = expected {
                assert_eq!(td, exp);
            } else {
                expected = Some(td);
            }
            let _ = fs::remove_dir_all(&root);
        }
    }
}
