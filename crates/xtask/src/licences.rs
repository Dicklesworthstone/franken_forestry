//! §30.7 G-RIDER `xtask check-licences` and FMT-DISTTGT-1 `registries/distribution_targets.toml` (BD-015, layer T).
//!
//! **Internal mode**, `xtask check-licences [--root DIR] [--crate-dir DIR]...`. Every external package of every
//! participating workspace lock is read from Cargo's registry cache (`$CARGO_HOME/registry/cache/<index>/
//! <name>-<version>.crate`, or the given `--crate-dir`s) and must hash to its Cargo.lock checksum. A rider crate is
//! identified as BD-014 does: a root `LICENSE*`/`LICENCE*` member, or the manifest's `license-file` member, that is
//! the shared 73-line LICENSE or carries the 51 rider lines, whatever the manifest's licence field says. A rider crate
//! needs an `[[archive_licence]]` row. Every row's archive must hash to `archive_sha256`; an `archive` row's
//! `member_path` must be in it with `member_sha256`; and every rider-carrying licence member's lines 12–62 (LF bytes)
//! must hash to the pinned rider. Refusals are FFOREST-REF-518 DependencyRowIncomplete (exit 8). A missing `.crate`
//! or an unreadable input exits 5 with no refusal code, never 0. `repo_licence_sha256` is admission evidence
//! (BD-014) and is not refetched (B3D-WP-00-34 (4)).
//!
//! **Release mode**, `xtask check-licences [--root DIR] --artifact PATH --target TARGET`, refuses FFOREST-REF-269
//! RiderConditionUnmet (exit 7) once per failing condition: any `held` archive row (every release is blocked,
//! B3D-WP-00-34 (1)); a target with no `[[target]]` row (the M0 allowlist is empty); artifact bytes other than the
//! row's `artifact_sha256`; approval bytes at `approval_path` missing or other than `approval_sha256`;
//! `restricted_party = true` (the owner's recorded finding: xtask screens no names); a container other than plain tar,
//! tar.gz or zip with stored/deflate members (B3D-WP-00-34 (2)); a member escaping the archive; no root LICENSE
//! member or more than one (`LICENSE`, or `<dir>/LICENSE` when every member sits under one top-level `<dir>/`,
//! B3D-WP-00-34 (3)); and a root LICENSE whose lines 12–62 do not hash to the rider. Owner clearance under
//! OPEN-AUTH-1 is not available at M0, so only the byte checks run.
//!
//! Archives are read in memory with xtask's own std code (`inflate`): nothing is extracted to disk.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::deny::{self, LICENSE_SHA256, LockPackage, RIDER_SHA256};
use crate::stack::{self, ArchiveLicence, Disposition};
use crate::toml::{self, Value};
use crate::{allowlist, inflate, sha256};

pub const TARGETS: &str = "registries/distribution_targets.toml";
pub const RIDER_REFUSAL: &str = "FFOREST-REF-269 RiderConditionUnmet";
pub const ROW_REFUSAL: &str = "FFOREST-REF-518 DependencyRowIncomplete";
pub const RIDER_EXIT: u8 = 7;
pub const ROW_EXIT: u8 = 8;
pub const LOAD_EXIT: u8 = 5;
/// The rider's place in the shared LICENSE: lines 12–62, 1-based and inclusive, LF bytes included.
pub const RIDER_FIRST_LINE: usize = 12;
pub const RIDER_LAST_LINE: usize = 62;
pub const USAGE: &str = "usage: xtask check-licences [--root DIR] [--crate-dir DIR]...\n       \
                         xtask check-licences [--root DIR] --artifact PATH --target TARGET";

/// An input the check cannot read: exit 5, no refusal code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError(pub String);

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ------------------------------------------------------------------------------------------------ FMT-DISTTGT-1

/// One owner-approved distribution target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub target: String,
    pub artifact_sha256: String,
    pub approval_sha256: String,
    pub approval_path: String,
    pub restricted_party: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Targets {
    pub version: u32,
    pub targets: Vec<Target>,
}

const TARGET_KEYS: [&str; 5] = [
    "target",
    "artifact_sha256",
    "approval_sha256",
    "approval_path",
    "restricted_party",
];

fn is_hex64(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A repository-relative path: non-empty `/`-separated components, none empty, `.` or `..`, and no backslash.
pub fn is_repo_path(p: &str) -> bool {
    !p.is_empty()
        && !p.contains('\\')
        && p.split('/').all(|c| !c.is_empty() && c != "." && c != "..")
}

/// Decode FMT-DISTTGT-1: `version = 1` and unique, typed `[[target]]` rows.
pub fn parse_targets(bytes: &[u8]) -> Result<Targets, String> {
    let doc = toml::parse(TARGETS, bytes).map_err(|v| v.to_string())?;
    if let Some((k, _)) = doc
        .root
        .entries
        .iter()
        .find(|(k, _)| k != "version" && k != "target")
    {
        return Err(format!(
            "{TARGETS}: unexpected key `{k}` (FMT-DISTTGT-1 has `version` and [[target]])"
        ));
    }
    match doc.root.get("version") {
        Some(Value::Int(1)) => {}
        Some(v) => return Err(format!("{TARGETS}: `version` must be 1, found {v:?}")),
        None => return Err(format!("{TARGETS}: `version = 1` is missing")),
    }
    let items: &[Value] = match doc.root.get("target") {
        None => &[],
        Some(Value::Array(items)) => items,
        Some(_) => return Err(format!("{TARGETS}: `target` must be [[target]] tables")),
    };
    let mut out = Targets {
        version: 1,
        targets: Vec::new(),
    };
    let mut seen = BTreeSet::new();
    for (i, item) in items.iter().enumerate() {
        let at = format!("{TARGETS}: target[{i}]");
        let Value::Table(t) = item else {
            return Err(format!("{at} is not a table"));
        };
        if let Some((k, _)) = t
            .entries
            .iter()
            .find(|(k, _)| !TARGET_KEYS.contains(&k.as_str()))
        {
            return Err(format!("{at}: unexpected key `{k}`"));
        }
        let text = |key: &str| match t.get(key) {
            Some(Value::Str(s)) => Ok(s.clone()),
            Some(v) => Err(format!("{at}: `{key}` must be a string, found {v:?}")),
            None => Err(format!("{at}: `{key}` is missing")),
        };
        let target = text("target")?;
        if target.is_empty() {
            return Err(format!("{at}: `target` is empty"));
        }
        let mut digests = Vec::new();
        for key in ["artifact_sha256", "approval_sha256"] {
            let v = text(key)?;
            if !is_hex64(&v) {
                return Err(format!(
                    "{at}: `{key}` must be 64 lowercase hex digits, found `{v}`"
                ));
            }
            digests.push(v);
        }
        let approval_path = text("approval_path")?;
        if !is_repo_path(&approval_path) {
            return Err(format!(
                "{at}: `approval_path` must be a repository path, found `{approval_path}`"
            ));
        }
        let restricted_party = match t.get("restricted_party") {
            Some(Value::Bool(b)) => *b,
            Some(v) => {
                return Err(format!(
                    "{at}: `restricted_party` must be a bool, found {v:?}"
                ));
            }
            None => return Err(format!("{at}: `restricted_party` is missing")),
        };
        if !seen.insert(target.clone()) {
            return Err(format!("{at}: duplicate target `{target}`"));
        }
        let approval_sha256 = digests.pop().unwrap_or_default();
        let artifact_sha256 = digests.pop().unwrap_or_default();
        out.targets.push(Target {
            target,
            artifact_sha256,
            approval_sha256,
            approval_path,
            restricted_party,
        });
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------ archives

/// The containers `--artifact` reads (B3D-WP-00-34 (2)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Tar,
    TarGz,
    Zip,
}

fn is_tar(bytes: &[u8]) -> bool {
    bytes.get(257..262) == Some(b"ustar".as_slice())
}

/// The container of `bytes`, or the name of a format that is not read.
pub fn sniff(bytes: &[u8]) -> Result<Format, String> {
    const XZ: &[u8] = &[0xFD, b'7', b'z', b'X', b'Z', 0];
    const SEVEN_Z: &[u8] = &[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C];
    const ZSTD: &[u8] = &[0x28, 0xB5, 0x2F, 0xFD];
    if bytes.starts_with(&[0x1f, 0x8b]) {
        Ok(Format::TarGz)
    } else if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06") {
        Ok(Format::Zip)
    } else if bytes.starts_with(XZ) {
        Err("xz".to_owned())
    } else if bytes.starts_with(b"BZh") {
        Err("bzip2".to_owned())
    } else if bytes.starts_with(ZSTD) {
        Err("zstd".to_owned())
    } else if bytes.starts_with(SEVEN_Z) {
        Err("7z".to_owned())
    } else if is_tar(bytes) {
        Ok(Format::Tar)
    } else {
        Err("an unrecognised format".to_owned())
    }
}

/// A member name inside the archive: `./` and empty components dropped; an absolute path, a `..` component, a
/// backslash or a drive prefix escapes the archive and refuses.
pub fn normalise(name: &str) -> Result<String, String> {
    let escapes = name.starts_with('/')
        || name.contains('\\')
        || name.as_bytes().get(1) == Some(&b':')
        || name.split('/').any(|c| c == "..");
    if escapes {
        return Err(format!(
            "member `{name}` escapes the archive (absolute path, `..`, `\\` or a drive prefix)"
        ));
    }
    let parts: Vec<&str> = name
        .split('/')
        .filter(|c| !c.is_empty() && *c != ".")
        .collect();
    if parts.is_empty() {
        return Err(format!("member `{name}` has an empty name"));
    }
    Ok(parts.join("/"))
}

fn le16(b: &[u8], at: usize) -> Result<usize, String> {
    b.get(at..at + 2)
        .map(|x| usize::from(u16::from_le_bytes([x[0], x[1]])))
        .ok_or_else(|| "zip: truncated record".to_owned())
}

fn le32(b: &[u8], at: usize) -> Result<u32, String> {
    b.get(at..at + 4)
        .map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]))
        .ok_or_else(|| "zip: truncated record".to_owned())
}

fn zip_method(m: usize) -> String {
    match m {
        12 => "bzip2".to_owned(),
        14 => "LZMA".to_owned(),
        93 => "zstd".to_owned(),
        95 => "xz".to_owned(),
        m => format!("method {m}"),
    }
}

/// The file members of a zip archive, read through its central directory: stored (0) and deflate (8) only, each
/// checked against its size and CRC-32. ZIP64, encryption and other compression methods refuse.
pub fn zip_files(data: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let last = data
        .len()
        .checked_sub(22)
        .ok_or("zip: shorter than an end record")?;
    let floor = last.saturating_sub(0xFFFF);
    let eocd = (floor..=last)
        .rev()
        .find(|&i| data[i..].starts_with(b"PK\x05\x06"))
        .ok_or("zip: no end-of-central-directory record")?;
    let entries = le16(data, eocd + 10)?;
    let cd_offset = le32(data, eocd + 16)?;
    if entries == 0xFFFF || cd_offset == u32::MAX {
        return Err("zip: ZIP64 archives are not read".to_owned());
    }
    let mut pos = cd_offset as usize;
    let mut out = Vec::new();
    for _ in 0..entries {
        if !data
            .get(pos..)
            .is_some_and(|d| d.starts_with(b"PK\x01\x02"))
        {
            return Err("zip: bad central directory entry".to_owned());
        }
        let (flags, method) = (le16(data, pos + 8)?, le16(data, pos + 10)?);
        let crc = le32(data, pos + 16)?;
        let (csize, size) = (le32(data, pos + 20)?, le32(data, pos + 24)?);
        let (nlen, xlen, clen) = (
            le16(data, pos + 28)?,
            le16(data, pos + 30)?,
            le16(data, pos + 32)?,
        );
        let local = le32(data, pos + 42)?;
        let raw_name = data
            .get(pos + 46..pos + 46 + nlen)
            .ok_or("zip: truncated member name")?;
        let name = String::from_utf8(raw_name.to_vec())
            .map_err(|_| "zip: a member name is not UTF-8".to_owned())?;
        pos += 46 + nlen + xlen + clen;
        if [csize, size, local].contains(&u32::MAX) {
            return Err("zip: ZIP64 archives are not read".to_owned());
        }
        if flags & 1 != 0 {
            return Err(format!("zip: member `{name}` is encrypted"));
        }
        if name.ends_with('/') {
            continue;
        }
        let local = local as usize;
        if !data
            .get(local..)
            .is_some_and(|d| d.starts_with(b"PK\x03\x04"))
        {
            return Err(format!("zip: member `{name}` has no local header"));
        }
        let start = local + 30 + le16(data, local + 26)? + le16(data, local + 28)?;
        let raw = data
            .get(start..start + csize as usize)
            .ok_or_else(|| format!("zip: member `{name}` ends early"))?;
        let body = match method {
            0 => raw.to_vec(),
            8 => inflate::inflate(raw)?.0,
            m => {
                return Err(format!(
                    "zip: member `{name}` uses {} compression (only stored and deflate are read)",
                    zip_method(m)
                ));
            }
        };
        if body.len() != size as usize || inflate::crc32(&body) != crc {
            return Err(format!(
                "zip: member `{name}` fails its size or CRC-32 check"
            ));
        }
        out.push((name, body));
    }
    Ok(out)
}

/// Archive members: (normalised path, bytes), in archive order.
pub type Members = Vec<(String, Vec<u8>)>;

/// The normalised file members of a tar, tar.gz or zip archive, in archive order.
pub fn members(bytes: &[u8]) -> Result<(Format, Members), String> {
    let format = sniff(bytes)
        .map_err(|f| format!("{f} archives are not read (only tar, tar.gz and zip)"))?;
    let raw = match format {
        Format::Tar => inflate::tar_files(bytes)?,
        Format::TarGz => {
            let tar = inflate::gunzip(bytes)?;
            if !is_tar(&tar) {
                return Err("a gzip stream that holds no tar is not read".to_owned());
            }
            inflate::tar_files(&tar)?
        }
        Format::Zip => zip_files(bytes)?,
    };
    let mut out = Vec::with_capacity(raw.len());
    for (name, body) in raw {
        out.push((normalise(&name)?, body));
    }
    Ok((format, out))
}

/// The root LICENSE member (B3D-WP-00-34 (3)): `LICENSE`, or `<dir>/LICENSE` when every member sits under one
/// top-level directory `<dir>/`. None, or more than one, refuses.
pub fn root_licence(files: &[(String, Vec<u8>)]) -> Result<&[u8], String> {
    let tops: BTreeSet<&str> = files
        .iter()
        .map(|(n, _)| n.split_once('/').map_or("", |(d, _)| d))
        .collect();
    let want = match tops.first() {
        Some(dir) if tops.len() == 1 && !dir.is_empty() => format!("{dir}/LICENSE"),
        _ => "LICENSE".to_owned(),
    };
    let hits: Vec<&[u8]> = files
        .iter()
        .filter(|(n, _)| *n == want)
        .map(|(_, b)| b.as_slice())
        .collect();
    match hits.as_slice() {
        [one] => Ok(one),
        [] => Err(format!(
            "missing rider: no root LICENSE member (looked for `{want}`)"
        )),
        many => Err(format!(
            "{} root LICENSE candidates `{want}`; exactly one is required",
            many.len()
        )),
    }
}

/// Lines 12–62 of `text`, LF bytes included; `None` when it has fewer than 62 LF-terminated lines.
pub fn rider_slice(text: &[u8]) -> Option<&[u8]> {
    let mut starts = vec![0usize];
    starts.extend(
        text.iter()
            .enumerate()
            .filter(|(_, b)| **b == b'\n')
            .map(|(i, _)| i + 1),
    );
    let from = *starts.get(RIDER_FIRST_LINE - 1)?;
    let to = *starts.get(RIDER_LAST_LINE)?;
    Some(&text[from..to])
}

/// Whether lines 12–62 of `text` hash to the pinned rider.
pub fn rider_intact(text: &[u8]) -> bool {
    rider_slice(text).is_some_and(|s| sha256::hex(s) == RIDER_SHA256)
}

// ------------------------------------------------------------------------------------------------ .crate archives

/// `$CARGO_HOME/registry/cache/*`: the index directories Cargo caches `.crate` archives in.
pub fn cache_dirs(cargo_home: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(cargo_home.join("registry").join("cache"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs
}

/// `$CARGO_HOME`, else `$HOME/.cargo`.
pub fn cargo_home() -> Option<PathBuf> {
    std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")))
}

fn find_crate(dirs: &[PathBuf], name: &str, version: &str) -> Result<Vec<u8>, LoadError> {
    let file = format!("{name}-{version}.crate");
    for d in dirs {
        if let Ok(bytes) = fs::read(d.join(&file)) {
            return Ok(bytes);
        }
    }
    let looked: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
    Err(LoadError(format!(
        "no `{file}` in the registry cache [{}] (fetch it with cargo, or pass --crate-dir)",
        looked.join(", ")
    )))
}

/// The licence-relevant members of a `.crate` under `<name>-<version>/`, keyed by their path below it.
/// Validates every member's normalised path identically to [`members`] without copying unrelated files.
fn crate_files(
    name: &str,
    version: &str,
    bytes: &[u8],
    extra: &BTreeSet<&str>,
) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let format = sniff(bytes)
        .map_err(|f| format!("{f} archives are not read (only tar, tar.gz and zip)"))?;
    if format != Format::TarGz {
        return Err(format!("a `.crate` is a tar.gz, not {format:?}"));
    }
    let tar = inflate::gunzip(bytes)?;
    if !is_tar(&tar) {
        return Err("a gzip stream that holds no tar is not read".to_owned());
    }
    let root = format!("{name}-{version}/");
    let mut out = BTreeMap::new();
    inflate::tar_visit(&tar, |raw_name, body| {
        let norm = normalise(&raw_name)?;
        if let Some(rel) = norm.strip_prefix(&root) {
            let upper = rel.to_ascii_uppercase();
            let root_licence = !rel.contains('/')
                && (upper.starts_with("LICENSE") || upper.starts_with("LICENCE"));
            if rel == "Cargo.toml" || root_licence || extra.contains(rel) {
                out.insert(rel.to_owned(), body.to_vec());
            }
        }
        Ok(())
    })?;
    if let Some(named) = out
        .get("Cargo.toml")
        .and_then(|m| license_file(m))
        .and_then(|p| normalise(&p).ok())
        && !out.contains_key(&named)
    {
        inflate::tar_visit(&tar, |raw_name, body| {
            let norm = normalise(&raw_name)?;
            if norm.strip_prefix(&root) == Some(named.as_str()) {
                out.insert(named.clone(), body.to_vec());
            }
            Ok(())
        })?;
    }
    Ok(out)
}

/// `license-file` in the `[package]` table of a `.crate`'s normalised `Cargo.toml` (a line scan: cargo writes it as
/// one basic string).
pub fn license_file(manifest: &[u8]) -> Option<String> {
    let mut in_package = false;
    for line in String::from_utf8_lossy(manifest).lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_package = l == "[package]";
            continue;
        }
        let value = l
            .strip_prefix("license-file")
            .map(str::trim_start)
            .and_then(|r| r.strip_prefix('='))
            .map(str::trim)
            .and_then(|v| v.strip_prefix('"'))
            .and_then(|v| v.strip_suffix('"'));
        if in_package && let Some(v) = value {
            return Some(v.to_owned());
        }
    }
    None
}

/// The licence members of a crate that carry the rider (the shared LICENSE, or the 51 rider lines anywhere): root
/// `LICENSE*`/`LICENCE*` files and the `license-file` member, read from the archive and not from the manifest's
/// licence field.
pub fn rider_members(files: &BTreeMap<String, Vec<u8>>) -> Vec<(&str, &[u8])> {
    let named = files
        .get("Cargo.toml")
        .and_then(|m| license_file(m))
        .and_then(|p| normalise(&p).ok());
    files
        .iter()
        .filter(|(path, _)| {
            let upper = path.to_ascii_uppercase();
            let root_licence = !path.contains('/')
                && (upper.starts_with("LICENSE") || upper.starts_with("LICENCE"));
            root_licence || named.as_deref() == Some(path.as_str())
        })
        .filter(|(_, body)| sha256::hex(body) == LICENSE_SHA256 || deny::has_rider(body))
        .map(|(p, b)| (p.as_str(), b.as_slice()))
        .collect()
}

// ------------------------------------------------------------------------------------------------ internal mode

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Internal {
    /// External packages read from the cache.
    pub packages: usize,
    /// `[[archive_licence]]` rows checked.
    pub rows: usize,
    /// Rider crates: (package id, rider-carrying member).
    pub riders: Vec<(String, String)>,
    /// 518 messages.
    pub findings: Vec<String>,
}

/// The internal check over decoded inputs. `dirs` are the cache directories `.crate` files are read from.
pub fn internal(
    rows: &[ArchiveLicence],
    packages: &[LockPackage],
    dirs: &[PathBuf],
) -> Result<Internal, LoadError> {
    let mut out = Internal::default();
    let external: BTreeMap<String, &LockPackage> = packages
        .iter()
        .filter(|p| p.source.is_some())
        .map(|p| (p.id(), p))
        .collect();
    let row_ids: BTreeSet<&str> = rows.iter().map(|r| r.package.as_str()).collect();
    let mut row_members: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for r in rows {
        if let Disposition::Archive { member_path, .. } = &r.disposition {
            row_members
                .entry(r.package.as_str())
                .or_default()
                .insert(member_path.as_str());
        }
    }
    let empty_set: BTreeSet<&str> = BTreeSet::new();
    let mut archives: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut parsed_rows: BTreeMap<String, Result<BTreeMap<String, Vec<u8>>, String>> =
        BTreeMap::new();
    for (id, p) in &external {
        let bytes = find_crate(dirs, &p.name, &p.version)?;
        let sha = sha256::hex(&bytes);
        if let Some(ck) = &p.checksum
            && *ck != sha
        {
            out.findings.push(format!(
                "`{id}`: its `.crate` has SHA-256 {sha}, but Cargo.lock's checksum is {ck}"
            ));
            continue;
        }
        let extra = row_members.get(id.as_str()).unwrap_or(&empty_set);
        let res = crate_files(&p.name, &p.version, &bytes, extra);
        match &res {
            Err(e) => out.findings.push(format!(
                "`{id}`: its `.crate` is unreadable ({e}), so its licence cannot be checked"
            )),
            Ok(files) => {
                if let Some((member, _)) = rider_members(files).first() {
                    out.riders.push((id.clone(), (*member).to_owned()));
                    if !row_ids.contains(id.as_str()) {
                        out.findings.push(format!(
                            "rider crate `{id}` ({member}) has no [[archive_licence]] row (missing archive row)"
                        ));
                    }
                }
            }
        }
        if row_ids.contains(id.as_str()) {
            parsed_rows.insert(id.clone(), res);
        }
        archives.insert(id.clone(), bytes);
    }
    out.packages = external.len();
    for r in rows {
        out.rows += 1;
        let at = format!("[[archive_licence]] `{}`", r.package);
        let Some((name, version)) = r.package.rsplit_once('@') else {
            out.findings
                .push(format!("{at}: package is not a `name@version` id"));
            continue;
        };
        let bytes = match archives.get(&r.package) {
            Some(b) => b.clone(),
            None => find_crate(dirs, name, version)?,
        };
        let (got, want) = (sha256::hex(&bytes), hex(&r.archive_sha256.0));
        if got != want {
            out.findings.push(format!(
                "{at}: archive_sha256 {want} differs from its `.crate`'s SHA-256 {got}"
            ));
            continue;
        }
        let extra = row_members.get(r.package.as_str()).unwrap_or(&empty_set);
        let files_res = match parsed_rows.get(&r.package) {
            Some(cached) => cached.clone(),
            None => crate_files(name, version, &bytes, extra),
        };
        let files = match files_res {
            Ok(f) => f,
            Err(e) => {
                out.findings
                    .push(format!("{at}: its `.crate` is unreadable ({e})"));
                continue;
            }
        };
        if let Disposition::Archive {
            member_path,
            member_sha256,
        } = &r.disposition
        {
            match files.get(member_path) {
                None => out.findings.push(format!(
                    "{at}: member_path `{member_path}` is not in the archive"
                )),
                Some(body) => {
                    let (got, want) = (sha256::hex(body), hex(&member_sha256.0));
                    if got != want {
                        out.findings.push(format!(
                            "{at}: member_sha256 {want} differs from `{member_path}`'s SHA-256 {got}"
                        ));
                    }
                }
            }
        }
        for (member, body) in rider_members(&files) {
            if !rider_intact(body) {
                out.findings.push(format!(
                    "{at}: `{member}` carries the rider, but its lines {RIDER_FIRST_LINE}–{RIDER_LAST_LINE} do not \
                     hash to the pinned rider {RIDER_SHA256}"
                ));
            }
        }
    }
    Ok(out)
}

fn read(root: &Path, rel: &str) -> Result<Vec<u8>, LoadError> {
    fs::read(root.join(rel)).map_err(|e| LoadError(format!("{rel}: {e}")))
}

/// Internal mode over the repository at `root`: (exit code, stderr lines).
pub fn run_internal(root: &Path, dirs: &[PathBuf]) -> (u8, Vec<String>) {
    let load = |e: LoadError| (LOAD_EXIT, vec![format!("check-licences: {e}")]);
    let bytes = match read(root, stack::LOCK) {
        Ok(b) => b,
        Err(e) => return load(e),
    };
    let decoded = toml::parse(stack::LOCK, &bytes)
        .map_err(|v| v.to_string())
        .and_then(|doc| {
            stack::decode(&doc).map_err(|e| format!("{} {}: {}", stack::LOCK, e.at, e.message))
        });
    let lock = match decoded {
        Ok(l) => l,
        Err(e) => {
            return (
                ROW_EXIT,
                vec![
                    format!("{ROW_REFUSAL}: {e}"),
                    "check-licences: refused: the stack lock is not FMT-STACK-1".to_owned(),
                ],
            );
        }
    };
    let mut packages = Vec::new();
    for ws in allowlist::ClosureId::ALL.iter().filter_map(|c| c.root()) {
        if !root.join(ws).join("Cargo.toml").is_file() {
            continue;
        }
        let rel = if ws.is_empty() {
            "Cargo.lock".to_owned()
        } else {
            format!("{ws}/Cargo.lock")
        };
        let parsed = read(root, &rel).and_then(|b| {
            deny::parse_lock(&rel, &b).map_err(|e| LoadError(format!("{rel}: {e:?}")))
        });
        match parsed {
            Ok(p) => packages.extend(p),
            Err(e) => return load(e),
        }
    }
    let o = match internal(&lock.archive_licences, &packages, dirs) {
        Ok(o) => o,
        Err(e) => return load(e),
    };
    let mut lines: Vec<String> = o
        .findings
        .iter()
        .map(|f| format!("{ROW_REFUSAL}: {f}"))
        .collect();
    let verdict = if o.findings.is_empty() {
        "ok"
    } else {
        "refused"
    };
    lines.push(format!(
        "check-licences: {verdict}: {} external packages, {} rider crates, {} archive rows, {} findings",
        o.packages,
        o.riders.len(),
        o.rows,
        o.findings.len()
    ));
    let code = if o.findings.is_empty() { 0 } else { ROW_EXIT };
    (code, lines)
}

// ------------------------------------------------------------------------------------------------ release mode

/// The 269 conditions a release of `artifact` to `target` fails. `held` names the held archive rows; `approval`
/// returns the bytes at a repository path, if readable.
pub fn release(
    artifact: &[u8],
    target: &str,
    targets: Result<&Targets, &str>,
    held: &[String],
    approval: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Vec<String> {
    let mut out = Vec::new();
    if !held.is_empty() {
        out.push(format!(
            "held archive blocks every release: [[archive_licence]] {} held",
            held.join(", ")
        ));
    }
    match targets {
        Err(e) => out.push(format!("{e}; no target can be approved")),
        Ok(t) => match t.targets.iter().find(|r| r.target == target) {
            None if t.targets.is_empty() => out.push(format!(
                "target `{target}` is not listed: the M0 allowlist {TARGETS} is empty"
            )),
            None => out.push(format!("target `{target}` is not listed in {TARGETS}")),
            Some(row) => {
                let sha = sha256::hex(artifact);
                if sha != row.artifact_sha256 {
                    out.push(format!(
                        "artifact SHA-256 {sha} differs from target `{target}`'s artifact_sha256 {}",
                        row.artifact_sha256
                    ));
                }
                match approval(&row.approval_path) {
                    None => out.push(format!(
                        "unapproved target `{target}`: approval file `{}` is missing",
                        row.approval_path
                    )),
                    Some(bytes) => {
                        let got = sha256::hex(&bytes);
                        if got != row.approval_sha256 {
                            out.push(format!(
                                "unapproved target `{target}`: `{}` has SHA-256 {got}, not approval_sha256 {}",
                                row.approval_path, row.approval_sha256
                            ));
                        }
                    }
                }
                if row.restricted_party {
                    out.push(format!(
                        "target `{target}` is a Restricted Party (restricted_party = true, the owner's recorded finding)"
                    ));
                }
            }
        },
    }
    match members(artifact) {
        Err(e) => out.push(format!("artifact: {e}")),
        Ok((_, files)) => match root_licence(&files) {
            Err(e) => out.push(format!("artifact: {e}")),
            Ok(text) => {
                if !rider_intact(text) {
                    out.push(format!(
                        "artifact: missing or altered rider: the root LICENSE's lines {RIDER_FIRST_LINE}–{RIDER_LAST_LINE} \
                         (LF bytes) do not hash to {RIDER_SHA256}"
                    ));
                }
            }
        },
    }
    out
}

/// Release mode over the repository at `root`: (exit code, stderr lines).
pub fn run_release(root: &Path, artifact: &Path, target: &str) -> (u8, Vec<String>) {
    let load = |e: String| (LOAD_EXIT, vec![format!("check-licences: {e}")]);
    let bytes = match fs::read(artifact) {
        Ok(b) => b,
        Err(e) => return load(format!("{}: {e}", artifact.display())),
    };
    let mut conditions = Vec::new();
    let held = match read(root, stack::LOCK) {
        Err(e) => return load(e.0),
        Ok(b) => match toml::parse(stack::LOCK, &b)
            .map_err(|v| v.to_string())
            .and_then(|doc| {
                stack::decode(&doc).map_err(|e| format!("{} {}: {}", stack::LOCK, e.at, e.message))
            }) {
            Ok(lock) => lock
                .archive_licences
                .iter()
                .filter(|r| r.disposition == Disposition::Held)
                .map(|r| format!("`{}`", r.package))
                .collect(),
            Err(e) => {
                conditions.push(format!("{e}; held archives cannot be ruled out"));
                Vec::new()
            }
        },
    };
    let targets = match read(root, TARGETS) {
        Err(e) => return load(e.0),
        Ok(b) => parse_targets(&b),
    };
    let approval = |rel: &str| fs::read(root.join(rel)).ok();
    conditions.extend(release(
        &bytes,
        target,
        targets.as_ref().map_err(String::as_str),
        &held,
        &approval,
    ));
    let mut lines: Vec<String> = conditions
        .iter()
        .map(|c| format!("{RIDER_REFUSAL}: {c}"))
        .collect();
    if conditions.is_empty() {
        lines.push(format!(
            "check-licences: release ok: `{}` (SHA-256 {}) to target `{target}`",
            artifact.display(),
            sha256::hex(&bytes)
        ));
        (0, lines)
    } else {
        lines.push(format!(
            "check-licences: release refused: {} conditions unmet",
            conditions.len()
        ));
        (RIDER_EXIT, lines)
    }
}

/// `xtask check-licences`: internal mode exits 0, 8 (518) or 5; release mode exits 0, 7 (269) or 5; usage 2.
pub fn check_command(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let (mut crate_dirs, mut artifact, mut target) = (Vec::new(), None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() {
            "--root" | "--crate-dir" | "--artifact" | "--target" => it.next(),
            _ => {
                eprintln!("{USAGE}");
                return 2;
            }
        };
        let Some(v) = slot else {
            eprintln!("{USAGE}");
            return 2;
        };
        match a.as_str() {
            "--root" => root = PathBuf::from(v),
            "--crate-dir" => crate_dirs.push(PathBuf::from(v)),
            "--artifact" => artifact = Some(PathBuf::from(v)),
            _ => target = Some(v.clone()),
        }
    }
    let (code, lines) = match (artifact, target) {
        (Some(artifact), Some(target)) if crate_dirs.is_empty() => {
            run_release(&root, &artifact, &target)
        }
        (None, None) => {
            let dirs = if crate_dirs.is_empty() {
                cargo_home().map(|h| cache_dirs(&h)).unwrap_or_default()
            } else {
                crate_dirs
            };
            run_internal(&root, &dirs)
        }
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    for l in &lines {
        eprintln!("{l}");
    }
    code
}

#[cfg(test)]
mod tests;
