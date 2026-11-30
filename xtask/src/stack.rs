//! `franken-stack.lock` (FMT-STACK-1, §30.6–§30.8; BD-010): the typed `FoundationRow` and `[[archive_licence]]`
//! reader and writer over xtask's §30.6 TOML subset, and `xtask check-stack`.
//!
//! TOML spelling (B3D-WP-00-16): a unit variant is its name; a data enum is a table whose `kind` is the variant name,
//! with the variant's fields as keys; a struct-valued field is a subtable named after the field. Retrieval mixes unit
//! and data variants, so it is always a table (`kind = "Unverified"`). An absent Option is an absent key. Git ids are
//! bare lowercase hex (40 = SHA-1, 64 = SHA-256); `Sha256` and `Digest32` are 64 lowercase hex digits and never all
//! zero ("Rows without a build never fabricate CAS evidence").
//!
//! Refusals: 518 DependencyRowIncomplete (exit 8) for row defects, 526 OracleToolUnpinned (exit 6) for a host tool
//! that differs from its FF-ORA row, 527 for a file outside the subset, 529 PinUnretrievable for a git id that is abbreviated, not hex
//! (a tag or branch name) or missing.

use crate::sha256;
use crate::toml::{self, Document, Table, Value};
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const LOCK: &str = "franken-stack.lock";
/// BLAKE3 derive_key contexts of `Pin::Binary { digest, exit_table }` (B3D-WP-00-16; BD-502's FaPin uses the same).
pub const BINARY_DOMAIN: &str = "FMT-STACK-1/binary";
pub const EXIT_TABLE_DOMAIN: &str = "FMT-STACK-1/exit-table";

pub const ROW_INCOMPLETE: u16 = 518;
pub const TOOL_UNPINNED: u16 = 526;
pub const OUTSIDE_SUBSET: u16 = 527;
pub const UNRETRIEVABLE: u16 = 529;

fn code_name(code: u16) -> &'static str {
    match code {
        ROW_INCOMPLETE => "DependencyRowIncomplete",
        TOOL_UNPINNED => "OracleToolUnpinned",
        OUTSIDE_SUBSET => "RegistryOutsideSubset",
        UNRETRIEVABLE => "PinUnretrievable",
        _ => "Unknown",
    }
}

fn code_exit(code: u16) -> u8 {
    if code == TOOL_UNPINNED { 6 } else { 8 }
}

macro_rules! unit_enum {
    ($name:ident { $($v:ident),* $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($v),* }
        impl $name {
            pub const ALL: &[$name] = &[$($name::$v),*];
            pub fn as_str(self) -> &'static str {
                match self { $($name::$v => stringify!($v)),* }
            }
            pub fn parse(s: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|v| v.as_str() == s)
            }
        }
    };
}

unit_enum!(Posture {
    Consume,
    Lift,
    Data,
    Worker,
    Oracle,
    Pattern
});
unit_enum!(ClosureId {
    Main,
    Ingest,
    WorkerFsim,
    Mcp,
    ExternalFa,
    Experimental
});
unit_enum!(ProbeConfig {
    Production,
    Test,
    Ingest,
    Worker
});

/// A full git object id (P-10); abbreviated ids do not decode (529).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitObjectId {
    Sha1([u8; 20]),
    Sha256([u8; 32]),
}

/// SHA-256 of raw external bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sha256(pub [u8; 32]);

/// BLAKE3 derive_key in a named domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Digest32(pub [u8; 32]);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Retrieval {
    RemoteRef {
        remote: String,
        refname: String,
    },
    Bundle {
        sha256: Sha256,
        cas: Digest32,
    },
    /// Never admits.
    Unverified,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitPin {
    pub commit: GitObjectId,
    pub tree: GitObjectId,
    pub tag: Option<String>,
    pub retrieval: Retrieval,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pin {
    CratesIo {
        exact: String,
    },
    GitRev {
        pin: GitPin,
        fallback: String,
    },
    Export {
        revs: Vec<(String, GitPin)>,
    },
    /// `digest` and `exit_table` are absent until built; an admitted Binary row needs both (518).
    Binary {
        pin: GitPin,
        digest: Option<Digest32>,
        exit_table: Option<Digest32>,
    },
    /// `sum` is absent until built; an Oracle run needs it (526).
    Tool {
        ver: String,
        sum: Option<Sha256>,
    },
}

impl Pin {
    /// The git pins of this row: a GitRev or Binary pin, or every Export rev.
    pub fn git_pins(&self) -> Vec<&GitPin> {
        match self {
            Pin::GitRev { pin, .. } | Pin::Binary { pin, .. } => vec![pin],
            Pin::Export { revs } => revs.iter().map(|(_, p)| p).collect(),
            Pin::CratesIo { .. } | Pin::Tool { .. } => Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureProbe {
    pub closure: ClosureId,
    pub config: ProbeConfig,
    pub features: Digest32,
    pub build_s: u32,
    pub run_ms: u64,
    pub peak_rss_kib: u64,
    pub binary: Digest32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admission {
    /// Consume: the lock line, written `<package> <version>`; otherwise the bound proof.
    pub artifact: String,
    /// GateRecordId (FMT-GATEREC-1, BD-007).
    pub gate: Digest32,
    /// P-11: at least one compiled probe per configuration used.
    pub probes: Vec<ClosureProbe>,
}

/// One `[[foundation]]` row: one (id, posture, closure); rows of one id share their pin group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundationRow {
    pub id: String,
    /// The repository name; for an Oracle row, the tool's executable name on the host.
    pub repo: String,
    pub posture: Posture,
    pub closure: Option<ClosureId>,
    pub pin: Pin,
    /// P-1: Cargo.lock package names, exact or a `name-*` family.
    pub crates: Vec<String>,
    pub features: Vec<String>,
    pub confined_to: Vec<String>,
    pub licence_text_header: String,
    pub licence_ruling: Option<String>,
    pub admitted: Option<Admission>,
    pub exit_condition: String,
}

impl FoundationRow {
    pub fn label(&self) -> String {
        format!(
            "{} ({}, {})",
            self.id,
            self.posture.as_str(),
            self.closure.map_or("none", ClosureId::as_str)
        )
    }

    fn key(&self) -> (String, Posture, Option<ClosureId>) {
        (self.id.clone(), self.posture, self.closure)
    }
}

/// §30.7 `[[archive_licence]]`. `disposition = "archive"` requires `member_path` and `member_sha256`; `"held"` takes
/// neither and blocks release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveLicence {
    pub package: String,
    pub archive_sha256: Sha256,
    pub repo_licence_sha256: Sha256,
    pub manifest_licence: String,
    pub disposition: Disposition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Disposition {
    Held,
    Archive {
        member_path: String,
        member_sha256: Sha256,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StackLock {
    pub foundations: Vec<FoundationRow>,
    pub archive_licences: Vec<ArchiveLicence>,
}

/// The §30.5 Exit condition of a row: "none" for Oracle and Pattern rows, else its closure's cell.
pub fn expected_exit_condition(posture: Posture, closure: Option<ClosureId>) -> &'static str {
    if matches!(posture, Posture::Oracle | Posture::Pattern) {
        return "none";
    }
    match closure {
        Some(ClosureId::Main) => "permanent",
        Some(ClosureId::Ingest) => "GATE-INT-FSQL-01",
        Some(ClosureId::WorkerFsim) => "GATE-FSIM-01",
        Some(ClosureId::Mcp) => "UA-FMCP-1",
        Some(ClosureId::ExternalFa) | None => "none",
        Some(ClosureId::Experimental) => "never in a release closure; moves by §31.8 amendment",
    }
}

/// `derive_key("FMT-STACK-1/binary", bytes)`.
pub fn binary_digest(bytes: &[u8]) -> Digest32 {
    Digest32(crate::blake3::hash_domain(BINARY_DOMAIN, bytes).0)
}

/// `derive_key("FMT-STACK-1/exit-table", bytes)`.
pub fn exit_table_digest(bytes: &[u8]) -> Digest32 {
    Digest32(crate::blake3::hash_domain(EXIT_TABLE_DOMAIN, bytes).0)
}

/// The §30.6 rows held out of the real lock because a value they require does not exist yet (B3D-WP-00-31 (2), (3);
/// B3D-WP-00-46). `xtask check-stack` lists each one; none is written with an invented value.
pub const WITHHELD: &[(&str, &str, &str, &str)] = &[
    (
        "FF-SIM-00",
        "Lift",
        "Main",
        "GitPin.tree: the owner's tree id (B3D-WP-00-31 (2), B3D-WP-02a-28)",
    ),
    (
        "FF-SIM-00",
        "Lift",
        "Ingest",
        "GitPin.tree: the owner's tree id (B3D-WP-00-31 (2), B3D-WP-02a-28)",
    ),
    (
        "FF-SIM-00",
        "Data",
        "Main",
        "GitPin.tree: the owner's tree id; the constellation sibling revs [U]",
    ),
    (
        "FF-SIM-00",
        "Worker",
        "WorkerFsim",
        "GitPin.tree: the owner's tree id (B3D-WP-00-31 (2), B3D-WP-02a-28)",
    ),
    (
        "FF-FA-00",
        "Worker",
        "ExternalFa",
        "GitPin.tree: the owner's tree id (B3D-WP-00-31 (2), B3D-WP-02a-28)",
    ),
    (
        "FF-NIX-00",
        "Consume",
        "Main",
        "Pin::CratesIo.exact: the owner's M0-freeze pin (B3D-WP-00-46)",
    ),
    (
        "FF-ED25519-00",
        "Consume",
        "Main",
        "the crate name and Pin::CratesIo.exact: the owner's M0-freeze pin",
    ),
    (
        "FF-ORA-GDAL",
        "Oracle",
        "none",
        "Pin::Tool.ver [U] (B3D-WP-00-31 (3))",
    ),
    (
        "FF-ORA-PROJ",
        "Oracle",
        "none",
        "Pin::Tool.ver [U] (B3D-WP-00-31 (3))",
    ),
    (
        "FF-ORA-PDAL",
        "Oracle",
        "none",
        "Pin::Tool.ver [U] (B3D-WP-00-31 (3))",
    ),
    (
        "FF-ORA-SQLITE3",
        "Oracle",
        "none",
        "Pin::Tool.ver [U] (B3D-WP-00-31 (3))",
    ),
    (
        "FF-ORA-FVS",
        "Oracle",
        "none",
        "licence_text_header: FVS's LICENSE first line at tag 2027.1.1 (C009)",
    ),
    (
        "FF-ORA-HIGHS",
        "Oracle",
        "none",
        "Pin::Tool.ver: §30.6 states no version",
    ),
    (
        "FF-ORA-CURL",
        "Oracle",
        "none",
        "Pin::Tool.ver: §30.6 states no version",
    ),
    (
        "FF-ORA-BSDTAR",
        "Oracle",
        "none",
        "Pin::Tool.ver: §30.6 states no version",
    ),
    (
        "FF-ORA-PDFTOTEXT",
        "Oracle",
        "none",
        "Pin::Tool.ver: §30.6 states no version",
    ),
    (
        "FF-PAT-* (mining lock)",
        "Pattern",
        "none",
        "the named git revision [U]",
    ),
    (
        "FF-PAT-* (lifts)",
        "Pattern",
        "none",
        "the named git revision [U]",
    ),
    (
        "FF-PAT-* (deny)",
        "Pattern",
        "none",
        "the named git revision [U]",
    ),
    (
        "FF-PAT-* (region model)",
        "Pattern",
        "none",
        "the named git revision [U]",
    ),
];

/// Unknown values on rows that are in the real lock (written as the closest true value, listed here).
pub const PRESENT_UNKNOWNS: &[(&str, &str)] = &[(
    "FF-SCI-00",
    "confined_to: §30.6 says \"named modules\"; the modules are not named yet, so the list is empty",
)];

// ---- decode ----

/// A decode failure: the refusal code, where, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError {
    pub code: u16,
    pub at: String,
    pub message: String,
}

type R<T> = Result<T, DecodeError>;

fn bad<T>(code: u16, at: &str, message: impl Into<String>) -> R<T> {
    Err(DecodeError {
        code,
        at: at.to_owned(),
        message: message.into(),
    })
}

fn only(t: &Table, at: &str, keys: &[&str]) -> R<()> {
    match t.entries.iter().find(|(k, _)| !keys.contains(&k.as_str())) {
        Some((k, _)) => bad(ROW_INCOMPLETE, at, format!("unknown key `{k}`")),
        None => Ok(()),
    }
}

fn opt_str(t: &Table, at: &str, key: &str) -> R<Option<String>> {
    match t.get(key) {
        None => Ok(None),
        Some(Value::Str(s)) => Ok(Some(s.clone())),
        Some(other) => bad(
            ROW_INCOMPLETE,
            at,
            format!("`{key}` must be a string, found {other:?}"),
        ),
    }
}

fn req_str(t: &Table, at: &str, key: &str) -> R<String> {
    opt_str(t, at, key)?.map_or_else(|| bad(ROW_INCOMPLETE, at, format!("missing `{key}`")), Ok)
}

fn req_int<T: TryFrom<i64>>(t: &Table, at: &str, key: &str) -> R<T> {
    match t.get(key) {
        Some(Value::Int(i)) => T::try_from(*i).map_or_else(
            |_| bad(ROW_INCOMPLETE, at, format!("`{key}` {i} is out of range")),
            Ok,
        ),
        Some(other) => bad(
            ROW_INCOMPLETE,
            at,
            format!("`{key}` must be an integer, found {other:?}"),
        ),
        None => bad(ROW_INCOMPLETE, at, format!("missing `{key}`")),
    }
}

fn req_strs(t: &Table, at: &str, key: &str) -> R<Vec<String>> {
    match t.get(key) {
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| match v {
                Value::Str(s) => Ok(s.clone()),
                other => bad(
                    ROW_INCOMPLETE,
                    at,
                    format!("`{key}` entries must be strings, found {other:?}"),
                ),
            })
            .collect(),
        Some(other) => bad(
            ROW_INCOMPLETE,
            at,
            format!("`{key}` must be an array, found {other:?}"),
        ),
        None => bad(ROW_INCOMPLETE, at, format!("missing `{key}`")),
    }
}

fn opt_table<'t>(t: &'t Table, at: &str, key: &str) -> R<Option<&'t Table>> {
    match t.get(key) {
        None => Ok(None),
        Some(Value::Table(sub)) => Ok(Some(sub)),
        Some(other) => bad(
            ROW_INCOMPLETE,
            at,
            format!("`{key}` must be a table, found {other:?}"),
        ),
    }
}

fn req_table<'t>(t: &'t Table, at: &str, key: &str) -> R<&'t Table> {
    opt_table(t, at, key)?.map_or_else(
        || bad(ROW_INCOMPLETE, at, format!("missing table `{key}`")),
        Ok,
    )
}

/// An array of tables; an absent key or `[]` is empty.
fn tables<'t>(t: &'t Table, at: &str, key: &str) -> R<Vec<&'t Table>> {
    match t.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| match v {
                Value::Table(sub) => Ok(sub),
                other => bad(
                    ROW_INCOMPLETE,
                    at,
                    format!("`{key}` must be [[{key}]] tables, found {other:?}"),
                ),
            })
            .collect(),
        Some(other) => bad(
            ROW_INCOMPLETE,
            at,
            format!("`{key}` must be [[{key}]] tables, found {other:?}"),
        ),
    }
}

fn hex_bytes<const N: usize>(s: &str, at: &str, key: &str) -> R<[u8; N]> {
    if s.len() != 2 * N
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return bad(
            ROW_INCOMPLETE,
            at,
            format!("`{key}` {s:?} is not {} lowercase hex digits", 2 * N),
        );
    }
    let mut out = [0u8; N];
    for (o, pair) in out.iter_mut().zip(s.as_bytes().as_chunks::<2>().0) {
        let digit = |b: u8| {
            if b.is_ascii_digit() {
                b - b'0'
            } else {
                b - b'a' + 10
            }
        };
        *o = (digit(pair[0]) << 4) | digit(pair[1]);
    }
    if out.iter().all(|b| *b == 0) {
        return bad(
            ROW_INCOMPLETE,
            at,
            format!("`{key}` is all zeros: rows without a build never fabricate CAS evidence"),
        );
    }
    Ok(out)
}

fn git_id(s: &str, at: &str, key: &str) -> R<GitObjectId> {
    if s.bytes().any(|b| b.is_ascii_uppercase()) {
        return bad(
            ROW_INCOMPLETE,
            at,
            format!("`{key}` {s:?} has uppercase hex; git ids are lowercase"),
        );
    }
    match s.len() {
        40 => hex_bytes::<20>(s, at, key).map(GitObjectId::Sha1),
        64 => hex_bytes::<32>(s, at, key).map(GitObjectId::Sha256),
        n if n < 40 && s.bytes().all(|b| b.is_ascii_hexdigit()) => bad(
            UNRETRIEVABLE,
            at,
            format!("`{key}` {s:?} is abbreviated: a git pin is a full object id (P-10)"),
        ),
        _ => bad(
            UNRETRIEVABLE,
            at,
            format!(
                "`{key}` {s:?} is not a full 40- or 64-hex git id: a tag or branch name is not a pin (P-10)"
            ),
        ),
    }
}

fn sha(t: &Table, at: &str, key: &str) -> R<Sha256> {
    hex_bytes(&req_str(t, at, key)?, at, key).map(Sha256)
}

fn digest(t: &Table, at: &str, key: &str) -> R<Digest32> {
    hex_bytes(&req_str(t, at, key)?, at, key).map(Digest32)
}

fn opt_digest(t: &Table, at: &str, key: &str) -> R<Option<Digest32>> {
    opt_str(t, at, key)?
        .map(|s| hex_bytes(&s, at, key).map(Digest32))
        .transpose()
}

fn unit<T>(t: &Table, at: &str, key: &str, parse: fn(&str) -> Option<T>) -> R<T> {
    let s = req_str(t, at, key)?;
    parse(&s).map_or_else(
        || {
            bad(
                ROW_INCOMPLETE,
                at,
                format!("`{key}` {s:?} is not a known variant"),
            )
        },
        Ok,
    )
}

fn decode_retrieval(t: &Table, at: &str) -> R<Retrieval> {
    match req_str(t, at, "kind")?.as_str() {
        "RemoteRef" => {
            only(t, at, &["kind", "remote", "refname"])?;
            Ok(Retrieval::RemoteRef {
                remote: req_str(t, at, "remote")?,
                refname: req_str(t, at, "refname")?,
            })
        }
        "Bundle" => {
            only(t, at, &["kind", "sha256", "cas"])?;
            Ok(Retrieval::Bundle {
                sha256: sha(t, at, "sha256")?,
                cas: digest(t, at, "cas")?,
            })
        }
        "Unverified" => {
            only(t, at, &["kind"])?;
            Ok(Retrieval::Unverified)
        }
        other => bad(
            ROW_INCOMPLETE,
            at,
            format!("retrieval kind {other:?} is not RemoteRef, Bundle or Unverified"),
        ),
    }
}

fn decode_git_pin(t: &Table, at: &str) -> R<GitPin> {
    only(t, at, &["commit", "tree", "tag", "retrieval"])?;
    // P-10: a git pin is a full commit id with its tree id; a missing one is unretrievable (529), not a mere row gap.
    let id = |key: &str| match opt_str(t, at, key)? {
        Some(s) => git_id(&s, at, key),
        None => bad(
            UNRETRIEVABLE,
            at,
            format!("missing `{key}`: a git pin is a full commit id with its tree id (P-10)"),
        ),
    };
    Ok(GitPin {
        commit: id("commit")?,
        tree: id("tree")?,
        tag: opt_str(t, at, "tag")?,
        retrieval: decode_retrieval(req_table(t, at, "retrieval")?, &format!("{at}.retrieval"))?,
    })
}

fn decode_pin(t: &Table, at: &str) -> R<Pin> {
    let sub = |key: &str| format!("{at}.{key}");
    match req_str(t, at, "kind")?.as_str() {
        "CratesIo" => {
            only(t, at, &["kind", "exact"])?;
            Ok(Pin::CratesIo {
                exact: req_str(t, at, "exact")?,
            })
        }
        "GitRev" => {
            only(t, at, &["kind", "fallback", "pin"])?;
            Ok(Pin::GitRev {
                fallback: req_str(t, at, "fallback")?,
                pin: decode_git_pin(req_table(t, at, "pin")?, &sub("pin"))?,
            })
        }
        "Export" => {
            only(t, at, &["kind", "revs"])?;
            let revs = tables(t, at, "revs")?
                .into_iter()
                .enumerate()
                .map(|(i, r)| {
                    let at = format!("{at}.revs[{i}]");
                    only(r, &at, &["name", "pin"])?;
                    Ok((
                        req_str(r, &at, "name")?,
                        decode_git_pin(req_table(r, &at, "pin")?, &format!("{at}.pin"))?,
                    ))
                })
                .collect::<R<Vec<_>>>()?;
            Ok(Pin::Export { revs })
        }
        "Binary" => {
            only(t, at, &["kind", "digest", "exit_table", "pin"])?;
            Ok(Pin::Binary {
                digest: opt_digest(t, at, "digest")?,
                exit_table: opt_digest(t, at, "exit_table")?,
                pin: decode_git_pin(req_table(t, at, "pin")?, &sub("pin"))?,
            })
        }
        "Tool" => {
            only(t, at, &["kind", "ver", "sum"])?;
            let sum = opt_str(t, at, "sum")?
                .map(|s| hex_bytes(&s, at, "sum").map(Sha256))
                .transpose()?;
            Ok(Pin::Tool {
                ver: req_str(t, at, "ver")?,
                sum,
            })
        }
        other => bad(
            ROW_INCOMPLETE,
            at,
            format!("pin kind {other:?} is not CratesIo, GitRev, Export, Binary or Tool"),
        ),
    }
}

fn decode_probe(t: &Table, at: &str) -> R<ClosureProbe> {
    only(
        t,
        at,
        &[
            "closure",
            "config",
            "features",
            "build_s",
            "run_ms",
            "peak_rss_kib",
            "binary",
        ],
    )?;
    Ok(ClosureProbe {
        closure: unit(t, at, "closure", ClosureId::parse)?,
        config: unit(t, at, "config", ProbeConfig::parse)?,
        features: digest(t, at, "features")?,
        build_s: req_int(t, at, "build_s")?,
        run_ms: req_int(t, at, "run_ms")?,
        peak_rss_kib: req_int(t, at, "peak_rss_kib")?,
        binary: digest(t, at, "binary")?,
    })
}

fn decode_admission(t: &Table, at: &str) -> R<Admission> {
    only(t, at, &["artifact", "gate", "probes"])?;
    if t.get("probes").is_none() {
        return bad(ROW_INCOMPLETE, at, "missing `probes`");
    }
    let probes = tables(t, at, "probes")?
        .into_iter()
        .enumerate()
        .map(|(i, p)| decode_probe(p, &format!("{at}.probes[{i}]")))
        .collect::<R<Vec<_>>>()?;
    Ok(Admission {
        artifact: req_str(t, at, "artifact")?,
        gate: digest(t, at, "gate")?,
        probes,
    })
}

const ROW_KEYS: [&str; 12] = [
    "id",
    "repo",
    "posture",
    "closure",
    "crates",
    "features",
    "confined_to",
    "licence_text_header",
    "licence_ruling",
    "exit_condition",
    "pin",
    "admitted",
];

fn decode_row(t: &Table, at: &str) -> R<FoundationRow> {
    only(t, at, &ROW_KEYS)?;
    let closure = match opt_str(t, at, "closure")? {
        None => None,
        Some(c) => Some(ClosureId::parse(&c).map_or_else(
            || {
                bad(
                    ROW_INCOMPLETE,
                    at,
                    format!("`closure` {c:?} is not a ClosureId"),
                )
            },
            Ok,
        )?),
    };
    Ok(FoundationRow {
        id: req_str(t, at, "id")?,
        repo: req_str(t, at, "repo")?,
        posture: unit(t, at, "posture", Posture::parse)?,
        closure,
        crates: req_strs(t, at, "crates")?,
        features: req_strs(t, at, "features")?,
        confined_to: req_strs(t, at, "confined_to")?,
        licence_text_header: req_str(t, at, "licence_text_header")?,
        licence_ruling: opt_str(t, at, "licence_ruling")?,
        exit_condition: req_str(t, at, "exit_condition")?,
        pin: decode_pin(req_table(t, at, "pin")?, &format!("{at}.pin"))?,
        admitted: opt_table(t, at, "admitted")?
            .map(|a| decode_admission(a, &format!("{at}.admitted")))
            .transpose()?,
    })
}

fn decode_archive(t: &Table, at: &str) -> R<ArchiveLicence> {
    only(
        t,
        at,
        &[
            "package",
            "archive_sha256",
            "repo_licence_sha256",
            "manifest_licence",
            "disposition",
            "member_path",
            "member_sha256",
        ],
    )?;
    let member_path = opt_str(t, at, "member_path")?;
    let member_sha = opt_str(t, at, "member_sha256")?;
    let disposition = match (
        req_str(t, at, "disposition")?.as_str(),
        member_path,
        member_sha,
    ) {
        ("held", None, None) => Disposition::Held,
        ("held", _, _) => {
            return bad(
                ROW_INCOMPLETE,
                at,
                "a held archive takes no member_path or member_sha256",
            );
        }
        ("archive", Some(member_path), Some(s)) => Disposition::Archive {
            member_path,
            member_sha256: Sha256(hex_bytes(&s, at, "member_sha256")?),
        },
        ("archive", _, _) => {
            return bad(
                ROW_INCOMPLETE,
                at,
                "disposition `archive` requires member_path and member_sha256",
            );
        }
        (other, _, _) => {
            return bad(
                ROW_INCOMPLETE,
                at,
                format!("disposition {other:?} is not held or archive"),
            );
        }
    };
    Ok(ArchiveLicence {
        package: req_str(t, at, "package")?,
        archive_sha256: sha(t, at, "archive_sha256")?,
        repo_licence_sha256: sha(t, at, "repo_licence_sha256")?,
        manifest_licence: req_str(t, at, "manifest_licence")?,
        disposition,
    })
}

/// Decode a parsed `franken-stack.lock`.
pub fn decode(doc: &Document) -> R<StackLock> {
    only(
        &doc.root,
        "franken-stack.lock",
        &["foundation", "archive_licence"],
    )?;
    let foundations = tables(&doc.root, "root", "foundation")?
        .into_iter()
        .enumerate()
        .map(|(i, t)| decode_row(t, &format!("foundation[{i}]")))
        .collect::<R<Vec<_>>>()?;
    let archive_licences = tables(&doc.root, "root", "archive_licence")?
        .into_iter()
        .enumerate()
        .map(|(i, t)| decode_archive(t, &format!("archive_licence[{i}]")))
        .collect::<R<Vec<_>>>()?;
    Ok(StackLock {
        foundations,
        archive_licences,
    })
}

// ---- encode ----

fn hexs(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn git_hex(id: &GitObjectId) -> String {
    match id {
        GitObjectId::Sha1(b) => hexs(b),
        GitObjectId::Sha256(b) => hexs(b),
    }
}

#[derive(Default)]
struct T(Vec<(String, Value)>);

impl T {
    fn s(mut self, k: &str, v: &str) -> Self {
        self.0.push((k.to_owned(), Value::Str(v.to_owned())));
        self
    }
    fn opt(self, k: &str, v: Option<&str>) -> Self {
        match v {
            Some(v) => self.s(k, v),
            None => self,
        }
    }
    fn int(mut self, k: &str, v: i64) -> Self {
        self.0.push((k.to_owned(), Value::Int(v)));
        self
    }
    fn strs(mut self, k: &str, v: &[String]) -> Self {
        self.0.push((
            k.to_owned(),
            Value::Array(v.iter().map(|s| Value::Str(s.clone())).collect()),
        ));
        self
    }
    fn table(mut self, k: &str, v: Table) -> Self {
        self.0.push((k.to_owned(), Value::Table(v)));
        self
    }
    fn tables(mut self, k: &str, v: Vec<Table>) -> Self {
        self.0.push((
            k.to_owned(),
            Value::Array(v.into_iter().map(Value::Table).collect()),
        ));
        self
    }
    fn done(self) -> Table {
        Table { entries: self.0 }
    }
}

fn encode_retrieval(r: &Retrieval) -> Table {
    match r {
        Retrieval::RemoteRef { remote, refname } => T::default()
            .s("kind", "RemoteRef")
            .s("remote", remote)
            .s("refname", refname),
        Retrieval::Bundle { sha256, cas } => T::default()
            .s("kind", "Bundle")
            .s("sha256", &hexs(&sha256.0))
            .s("cas", &hexs(&cas.0)),
        Retrieval::Unverified => T::default().s("kind", "Unverified"),
    }
    .done()
}

fn encode_git_pin(p: &GitPin) -> Table {
    T::default()
        .s("commit", &git_hex(&p.commit))
        .s("tree", &git_hex(&p.tree))
        .opt("tag", p.tag.as_deref())
        .table("retrieval", encode_retrieval(&p.retrieval))
        .done()
}

fn encode_pin(p: &Pin) -> Table {
    match p {
        Pin::CratesIo { exact } => T::default().s("kind", "CratesIo").s("exact", exact),
        Pin::GitRev { pin, fallback } => T::default()
            .s("kind", "GitRev")
            .s("fallback", fallback)
            .table("pin", encode_git_pin(pin)),
        Pin::Export { revs } => T::default().s("kind", "Export").tables(
            "revs",
            revs.iter()
                .map(|(name, pin)| {
                    T::default()
                        .s("name", name)
                        .table("pin", encode_git_pin(pin))
                        .done()
                })
                .collect(),
        ),
        Pin::Binary {
            pin,
            digest,
            exit_table,
        } => T::default()
            .s("kind", "Binary")
            .opt("digest", digest.map(|d| hexs(&d.0)).as_deref())
            .opt("exit_table", exit_table.map(|d| hexs(&d.0)).as_deref())
            .table("pin", encode_git_pin(pin)),
        Pin::Tool { ver, sum } => T::default()
            .s("kind", "Tool")
            .s("ver", ver)
            .opt("sum", sum.map(|d| hexs(&d.0)).as_deref()),
    }
    .done()
}

fn encode_admission(a: &Admission) -> Table {
    let probes: Vec<Table> = a
        .probes
        .iter()
        .map(|p| {
            T::default()
                .s("closure", p.closure.as_str())
                .s("config", p.config.as_str())
                .s("features", &hexs(&p.features.0))
                .int("build_s", i64::from(p.build_s))
                .int("run_ms", i64::try_from(p.run_ms).unwrap_or(i64::MAX))
                .int(
                    "peak_rss_kib",
                    i64::try_from(p.peak_rss_kib).unwrap_or(i64::MAX),
                )
                .s("binary", &hexs(&p.binary.0))
                .done()
        })
        .collect();
    T::default()
        .s("artifact", &a.artifact)
        .s("gate", &hexs(&a.gate.0))
        .tables("probes", probes)
        .done()
}

fn encode_row(r: &FoundationRow) -> Table {
    let mut t = T::default()
        .s("id", &r.id)
        .s("repo", &r.repo)
        .s("posture", r.posture.as_str())
        .opt("closure", r.closure.map(ClosureId::as_str))
        .strs("crates", &r.crates)
        .strs("features", &r.features)
        .strs("confined_to", &r.confined_to)
        .s("licence_text_header", &r.licence_text_header)
        .opt("licence_ruling", r.licence_ruling.as_deref())
        .s("exit_condition", &r.exit_condition)
        .table("pin", encode_pin(&r.pin));
    if let Some(a) = &r.admitted {
        t = t.table("admitted", encode_admission(a));
    }
    t.done()
}

fn encode_archive(a: &ArchiveLicence) -> Table {
    let t = T::default()
        .s("package", &a.package)
        .s("archive_sha256", &hexs(&a.archive_sha256.0))
        .s("repo_licence_sha256", &hexs(&a.repo_licence_sha256.0))
        .s("manifest_licence", &a.manifest_licence);
    match &a.disposition {
        Disposition::Held => t.s("disposition", "held"),
        Disposition::Archive {
            member_path,
            member_sha256,
        } => t
            .s("disposition", "archive")
            .s("member_path", member_path)
            .s("member_sha256", &hexs(&member_sha256.0)),
    }
    .done()
}

/// The lock as a §30.6 document: `[[foundation]]` rows, then `[[archive_licence]]` rows.
pub fn encode(lock: &StackLock) -> Document {
    let mut root = T::default();
    if !lock.foundations.is_empty() {
        root = root.tables(
            "foundation",
            lock.foundations.iter().map(encode_row).collect(),
        );
    }
    if !lock.archive_licences.is_empty() {
        root = root.tables(
            "archive_licence",
            lock.archive_licences.iter().map(encode_archive).collect(),
        );
    }
    Document { root: root.done() }
}

// ---- checks ----

/// One reason check-stack refuses. `code` is None only for a non-canonical file (exit 8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub code: Option<u16>,
    pub row: Option<String>,
    pub message: String,
}

impl Finding {
    fn new(code: u16, row: &FoundationRow, message: impl Into<String>) -> Self {
        Finding {
            code: Some(code),
            row: Some(row.label()),
            message: message.into(),
        }
    }

    pub fn exit(&self) -> u8 {
        self.code.map_or(8, code_exit)
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(code) = self.code {
            write!(f, "FFOREST-REF-{code:03} {}: ", code_name(code))?;
        }
        if let Some(row) = &self.row {
            write!(f, "{row}: ")?;
        }
        write!(f, "{}", self.message)
    }
}

/// Where check-stack looks: the repository root (closure `Cargo.lock` files) and the tool search path.
#[derive(Debug, Clone)]
pub struct Host {
    pub root: PathBuf,
    pub tool_path: Vec<PathBuf>,
}

fn closure_lock(root: &Path, closure: ClosureId) -> Option<PathBuf> {
    match closure {
        ClosureId::Main => Some(root.join("Cargo.lock")),
        ClosureId::Ingest => Some(root.join("ingest").join("Cargo.lock")),
        ClosureId::Mcp => Some(root.join("mcp").join("Cargo.lock")),
        ClosureId::WorkerFsim | ClosureId::ExternalFa | ClosureId::Experimental => None,
    }
}

/// Whether `Cargo.lock` at `path` has a `[[package]]` with this name and version.
fn lock_has(path: &Path, name: &str, version: &str) -> Result<bool, String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let doc = toml::parse(&path.display().to_string(), &bytes).map_err(|v| v.to_string())?;
    let Some(Value::Array(packages)) = doc.root.get("package") else {
        return Ok(false);
    };
    Ok(packages.iter().any(|p| {
        matches!(p, Value::Table(t)
            if matches!(t.get("name"), Some(Value::Str(n)) if n == name)
                && matches!(t.get("version"), Some(Value::Str(v)) if v == version))
    }))
}

pub fn find_tool(name: &str, path: &[PathBuf]) -> Option<PathBuf> {
    path.iter().map(|d| d.join(name)).find(|p| p.is_file())
}

/// The version check: `<tool> --version` prints `ver` as a whitespace-separated token.
fn version_matches(tool: &Path, ver: &str) -> Result<bool, String> {
    let out = Command::new(tool)
        .arg("--version")
        .output()
        .map_err(|e| format!("cannot run {}: {e}", tool.display()))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(text.split_whitespace().any(|w| w == ver))
}

/// Compare a host tool with its Tool pin: Ok(None) when it matches, Ok(Some(reason)) when it differs.
fn tool_differs(tool: &Path, ver: &str, sum: Option<&Sha256>) -> Result<Option<String>, String> {
    if let Some(sum) = sum {
        let bytes = fs::read(tool).map_err(|e| format!("cannot read {}: {e}", tool.display()))?;
        let have = sha256::hex(&bytes);
        let want = hexs(&sum.0);
        return Ok((have != want)
            .then(|| format!("{} has sha256 {have}, the row pins {want}", tool.display())));
    }
    Ok((!version_matches(tool, ver)?)
        .then(|| format!("{} --version does not print {ver}", tool.display())))
}

/// For a runner that uses an Oracle tool: its host path, or 526 (absent tool, unpinned `sum`, or a differing tool).
pub fn require_tool(row: &FoundationRow, host: &Host) -> Result<PathBuf, Finding> {
    let Pin::Tool { ver, sum } = &row.pin else {
        return Err(Finding::new(TOOL_UNPINNED, row, "not an Oracle Tool row"));
    };
    let Some(sum) = sum else {
        return Err(Finding::new(
            TOOL_UNPINNED,
            row,
            "Pin::Tool.sum is absent: an Oracle run needs its sum",
        ));
    };
    let tool = find_tool(&row.repo, &host.tool_path).ok_or_else(|| {
        Finding::new(
            TOOL_UNPINNED,
            row,
            format!(
                "`{}` is not on the tool path: install the pinned tool",
                row.repo
            ),
        )
    })?;
    match tool_differs(&tool, ver, Some(sum)) {
        Ok(None) => Ok(tool),
        Ok(Some(why)) => Err(Finding::new(TOOL_UNPINNED, row, why)),
        Err(e) => Err(Finding::new(TOOL_UNPINNED, row, e)),
    }
}

/// Every B3D-WP-00-31 (1) and B3D-WP-00-16 row rule. Returns the findings and the informational notes.
pub fn check(lock: &StackLock, host: &Host) -> (Vec<Finding>, Vec<String>) {
    let (mut out, mut notes) = (Vec::new(), Vec::new());
    let mut seen: BTreeMap<(String, Posture, Option<ClosureId>), usize> = BTreeMap::new();
    let mut groups: BTreeMap<&str, &Pin> = BTreeMap::new();
    for r in &lock.foundations {
        *seen.entry(r.key()).or_default() += 1;
        match groups.get(r.id.as_str()) {
            Some(pin) if *pin != &r.pin => {
                out.push(Finding::new(
                    ROW_INCOMPLETE,
                    r,
                    "rows of one id must share their pin group",
                ));
            }
            Some(_) => {}
            None => {
                groups.insert(&r.id, &r.pin);
            }
        }
        let want = expected_exit_condition(r.posture, r.closure);
        if r.exit_condition != want {
            out.push(Finding::new(
                ROW_INCOMPLETE,
                r,
                format!(
                    "exit_condition {:?}, §30.5 gives {want:?}",
                    r.exit_condition
                ),
            ));
        }
        if let Some(a) = &r.admitted {
            if r.pin
                .git_pins()
                .iter()
                .any(|p| p.retrieval == Retrieval::Unverified)
            {
                out.push(Finding::new(
                    ROW_INCOMPLETE,
                    r,
                    "an Unverified row carries `admitted`: Unverified never admits",
                ));
            }
            if a.probes.is_empty() {
                out.push(Finding::new(
                    ROW_INCOMPLETE,
                    r,
                    "admitted with metadata-only evidence: no compiled probe (P-11)",
                ));
            }
            if let Pin::Binary {
                digest, exit_table, ..
            } = &r.pin
                && (digest.is_none() || exit_table.is_none())
            {
                out.push(Finding::new(
                    ROW_INCOMPLETE,
                    r,
                    "an admitted Binary row needs both digest and exit_table",
                ));
            }
            if r.posture == Posture::Consume {
                match (
                    r.closure.and_then(|c| closure_lock(&host.root, c)),
                    a.artifact.split_once(' '),
                ) {
                    (None, _) => out.push(Finding::new(
                        ROW_INCOMPLETE,
                        r,
                        "an admitted Consume row needs a closure with a Cargo.lock",
                    )),
                    (_, None) => out.push(Finding::new(
                        ROW_INCOMPLETE,
                        r,
                        format!(
                            "artifact {:?} is not the lock line `<package> <version>`",
                            a.artifact
                        ),
                    )),
                    (Some(path), Some((name, version))) => match lock_has(&path, name, version) {
                        Ok(true) => {}
                        Ok(false) => out.push(Finding::new(
                            ROW_INCOMPLETE,
                            r,
                            format!(
                                "lock line `{}` is missing from {}",
                                a.artifact,
                                path.display()
                            ),
                        )),
                        Err(e) => out.push(Finding::new(
                            ROW_INCOMPLETE,
                            r,
                            format!("lock line `{}`: {e}", a.artifact),
                        )),
                    },
                }
            }
        }
        if let Pin::Tool { ver, sum } = &r.pin {
            match find_tool(&r.repo, &host.tool_path) {
                None => notes.push(format!(
                    "{}: tool `{}` is absent from the host (not a refusal)",
                    r.label(),
                    r.repo
                )),
                Some(tool) => match tool_differs(&tool, ver, sum.as_ref()) {
                    Ok(None) => {
                        notes.push(format!("{}: {} matches its row", r.label(), tool.display()))
                    }
                    Ok(Some(why)) => out.push(Finding::new(TOOL_UNPINNED, r, why)),
                    Err(e) => out.push(Finding::new(TOOL_UNPINNED, r, e)),
                },
            }
        }
    }
    for ((id, posture, closure), n) in seen {
        if n > 1 {
            out.push(Finding {
                code: Some(ROW_INCOMPLETE),
                row: Some(format!(
                    "{id} ({}, {})",
                    posture.as_str(),
                    closure.map_or("none", ClosureId::as_str)
                )),
                message: format!("{n} rows share this (id, posture, closure)"),
            });
        }
    }
    notes.extend(unknowns(lock));
    (out, notes)
}

/// Every unknown value: the withheld rows, the present rows' unknowns, and the absent-until-built fields.
pub fn unknowns(lock: &StackLock) -> Vec<String> {
    let mut out: Vec<String> = WITHHELD
        .iter()
        .map(|(id, posture, closure, missing)| {
            format!("unknown: {id} ({posture}, {closure}): withheld: {missing}")
        })
        .collect();
    for r in &lock.foundations {
        let l = r.label();
        for (id, what) in PRESENT_UNKNOWNS {
            if r.id == *id {
                out.push(format!("unknown: {l}: {what}"));
            }
        }
        for p in r.pin.git_pins() {
            if p.retrieval == Retrieval::Unverified {
                out.push(format!("unknown: {l}: retrieval Unverified (P-10 pending)"));
            }
        }
        match &r.pin {
            Pin::Binary {
                digest, exit_table, ..
            } => {
                if digest.is_none() {
                    out.push(format!(
                        "unknown: {l}: Pin::Binary.digest absent until built"
                    ));
                }
                if exit_table.is_none() {
                    out.push(format!(
                        "unknown: {l}: Pin::Binary.exit_table absent until built"
                    ));
                }
            }
            Pin::Tool { sum: None, .. } => out.push(format!(
                "unknown: {l}: Pin::Tool.sum absent until built (a run refuses 526)"
            )),
            _ => {}
        }
        if r.licence_ruling.is_none() {
            out.push(format!(
                "unknown: {l}: licence_ruling null until OPEN-SUB-RIDER is ruled"
            ));
        }
    }
    out
}

/// Parse, decode, round-trip and check one lock: (exit, findings, notes). 0 clean; 6 only a differing host tool;
/// 8 any other finding.
pub fn run_check(name: &str, bytes: &[u8], host: &Host) -> (u8, Vec<Finding>, Vec<String>) {
    let doc = match toml::parse(name, bytes) {
        Ok(doc) => doc,
        Err(v) => {
            return (
                8,
                vec![Finding {
                    code: Some(OUTSIDE_SUBSET),
                    row: None,
                    message: v.to_string(),
                }],
                Vec::new(),
            );
        }
    };
    let lock = match decode(&doc) {
        Ok(lock) => lock,
        Err(e) => {
            let f = Finding {
                code: Some(e.code),
                row: None,
                message: format!("{}: {}", e.at, e.message),
            };
            return (f.exit(), vec![f], Vec::new());
        }
    };
    let (mut findings, notes) = check(&lock, host);
    if toml::to_canonical(&encode(&lock)) != toml::to_canonical(&doc) {
        findings.insert(
            0,
            Finding {
                code: None,
                row: None,
                message: "decode then encode changes the canonical bytes".to_owned(),
            },
        );
    }
    let exit = if findings.iter().any(|f| f.exit() == 8) {
        8
    } else if findings.is_empty() {
        0
    } else {
        6
    };
    (exit, findings, notes)
}

// ---- command ----

/// `xtask check-stack [--lock <path>] [--root <dir>] [--tool-path <dir:dir…>]`: 0 clean, 6 a host tool differs
/// from its FF-ORA row, 8 any other finding, 5 an unreadable lock, 2 usage. Notes (absent tools, unknown fields) go
/// to stdout and do not change the exit.
pub fn check_command(args: &[String]) -> u8 {
    let mut opts: BTreeMap<String, String> = BTreeMap::new();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if !["--lock", "--root", "--tool-path"].contains(&flag.as_str()) {
            eprintln!("check-stack: unknown argument `{flag}`");
            return 2;
        }
        let Some(value) = it.next() else {
            eprintln!("check-stack: `{flag}` needs a value");
            return 2;
        };
        opts.insert(flag.clone(), value.clone());
    }
    let lock_path = opts.get("--lock").map_or(LOCK, String::as_str);
    let host = Host {
        root: PathBuf::from(opts.get("--root").map_or(".", String::as_str)),
        tool_path: match opts.get("--tool-path") {
            Some(p) => std::env::split_paths(p).collect(),
            None => std::env::var_os("PATH")
                .map(|p| std::env::split_paths(&p).collect())
                .unwrap_or_default(),
        },
    };
    let bytes = match fs::read(lock_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("check-stack: cannot read {lock_path}: {e}");
            return 5;
        }
    };
    let (exit, findings, notes) = run_check(lock_path, &bytes, &host);
    for n in &notes {
        println!("check-stack: note: {n}");
    }
    for f in &findings {
        eprintln!("{f}");
    }
    if exit == 0 {
        let lock = toml::parse(lock_path, &bytes)
            .ok()
            .and_then(|d| decode(&d).ok())
            .unwrap_or_default();
        let admitted = lock
            .foundations
            .iter()
            .filter(|r| r.admitted.is_some())
            .count();
        println!(
            "check-stack: ok: {lock_path}: {} rows ({} candidate, {admitted} admitted), {} archive_licence rows",
            lock.foundations.len(),
            lock.foundations.len() - admitted,
            lock.archive_licences.len()
        );
    } else {
        eprintln!("check-stack: {} finding(s) in {lock_path}", findings.len());
    }
    exit
}

#[cfg(test)]
mod tests;
