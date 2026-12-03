//! `deny.toml` and `xtask check-deny` (BD-014; §30.6 P-2/P-7, §30.7, LEAD DECISION B3D-WP-00-17). The check reads
//! main's `Cargo.lock`, `deny.toml` and the FMT-STACK-1 `[[archive_licence]]` rows of `franken-stack.lock` itself
//! (cargo-deny is never run) and refuses FFOREST-REF-518 DependencyRowIncomplete (exit 8) for:
//!
//! - **Duplicates (P-2, P-7).** A crate name with two or more lock entries (different versions or sources) needs
//!   exactly one `[[bans.skip]]` table naming every one of its `name@version` ids, one `->`-joined `paths` chain per
//!   id from a workspace member, and a `retire` rule. Refused: an unskipped duplicate, a surplus skip, a skip whose
//!   ids differ from the lock's, an unproved skip (a chain not starting at a workspace member, or a hop that is not
//!   an edge of the `cargo metadata --locked` resolve graph), and a skip table missing a key or naming one id.
//! - **Rider crates (§30.7).** A package is a rider crate when a root `LICENSE*`/`LICENCE*` file in its `.crate`
//!   archive is the shared 73-line LICENSE or contains the 51 rider lines, whatever its manifest licence field says.
//!   It must be admitted by name in `[licenses] rider` and have an `[[archive_licence]]` row with its package id
//!   (`name@version`) and the archive's SHA-256. Refused: no row, a row whose archive_sha256 differs, a duplicate
//!   (package, archive_sha256) row, a rider crate not admitted by name, and an admitted name that is no rider crate.
//! - **Unreadable licences (fail closed).** An external package whose `.crate` archive is missing, unreadable, or
//!   differs from its lock checksum: its licence bytes cannot be checked, so it is refused rather than passed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::stack::{self, ArchiveLicence};
use crate::toml::{self, Table, Value};
use crate::{inflate, p8, sha256};

pub const LOCK: &str = "Cargo.lock";
pub const DENY: &str = "deny.toml";
/// FFOREST-REF-518 DependencyRowIncomplete (§30.9).
pub const REFUSAL_CODE: u16 = 518;
pub const EXIT_CODE: u8 = 8;
/// §30.7 FACT: the shared 73-line LICENSE and its 51-line rider (`asupersync v0.7.0:LICENSE:12–62`, LF included).
pub const LICENSE_SHA256: &str = "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509";
pub const RIDER_SHA256: &str = "f96c1ed70c33ff04100c64c15be59c886a39fd3c2b4ea0bef3f886c587e60053";
pub const RIDER_LINES: usize = 51;

/// One 518 refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal(pub String);

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-{REFUSAL_CODE} DependencyRowIncomplete: {}",
            self.0
        )
    }
}

/// An input that could not be read (exit 5) or is not in its format (exit 8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub exit: u8,
    pub message: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

fn form(message: String) -> LoadError {
    LoadError {
        exit: EXIT_CODE,
        message,
    }
}

fn read(path: &Path) -> Result<Vec<u8>, LoadError> {
    fs::read(path).map_err(|e| LoadError {
        exit: 5,
        message: format!("`{}`: {e}", path.display()),
    })
}

// ------------------------------------------------------------------------------------------------ Cargo.lock

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockPackage {
    pub name: String,
    pub version: String,
    pub source: Option<String>,
    pub checksum: Option<String>,
}

impl LockPackage {
    /// The `name@version` package id the skips and archive rows use.
    pub fn id(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }
}

/// The `[[package]]` rows of a v3/v4 `Cargo.lock`.
pub fn parse_lock(file: &str, bytes: &[u8]) -> Result<Vec<LockPackage>, LoadError> {
    let doc = toml::parse(file, bytes).map_err(|v| form(v.to_string()))?;
    let bad = |m: String| form(format!("{file}: {m}"));
    if let Some((k, _)) = doc
        .root
        .entries
        .iter()
        .find(|(k, _)| k != "version" && k != "package")
    {
        return Err(bad(format!(
            "unexpected top-level key `{k}` (a v3/v4 lock has `version` and [[package]])"
        )));
    }
    if !matches!(doc.root.get("version"), Some(Value::Int(3 | 4))) {
        return Err(bad("lock `version` must be 3 or 4".to_owned()));
    }
    let items: &[Value] = match doc.root.get("package") {
        None => &[],
        Some(Value::Array(items)) => items,
        Some(_) => return Err(bad("`package` must be [[package]] tables".to_owned())),
    };
    let mut out = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let Value::Table(t) = item else {
            return Err(bad(format!("package[{i}] is not a table")));
        };
        let mut text = BTreeMap::new();
        for (k, v) in &t.entries {
            match (k.as_str(), v) {
                ("name" | "version" | "source" | "checksum", Value::Str(s)) => {
                    text.insert(k.as_str(), s.clone());
                }
                ("dependencies", Value::Array(_)) => {}
                _ => return Err(bad(format!("package[{i}]: unexpected `{k}` = {v:?}"))),
            }
        }
        let (Some(name), Some(version)) = (text.remove("name"), text.remove("version")) else {
            return Err(bad(format!("package[{i}] lacks `name` or `version`")));
        };
        out.push(LockPackage {
            name,
            version,
            source: text.remove("source"),
            checksum: text.remove("checksum"),
        });
    }
    Ok(out)
}

/// Every crate name with two or more lock entries, with its distinct ids (sorted), by name.
pub fn duplicates(lock: &[LockPackage]) -> Vec<(String, Vec<String>)> {
    let mut by_name: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for p in lock {
        by_name.entry(&p.name).or_default().insert(p.id());
        *count.entry(&p.name).or_default() += 1;
    }
    by_name
        .into_iter()
        .filter(|(n, _)| count[n] > 1)
        .map(|(n, ids)| (n.to_owned(), ids.into_iter().collect()))
        .collect()
}

// ------------------------------------------------------------------------------------------------ deny.toml

/// One `[[bans.skip]]` table. A table with a form problem is kept (so its crate does not also read as unskipped)
/// with `form_ok` false; only well-formed skips are matched and proved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skip {
    pub ids: Vec<String>,
    pub paths: Vec<String>,
    pub retire: String,
    /// The crate all `ids` name, when they parse as `name@version` of one name.
    pub name: Option<String>,
    pub form_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DenyFile {
    pub skips: Vec<Skip>,
    /// `[licenses] rider`: rider crates admitted by name.
    pub rider: Vec<String>,
}

fn strings(v: &Value) -> Option<Vec<String>> {
    match v {
        Value::Array(items) => items
            .iter()
            .map(|i| match i {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => None,
    }
}

fn hops(path: &str) -> Vec<&str> {
    path.split("->").map(str::trim).collect()
}

fn parse_skip(t: &Table) -> (Skip, Vec<String>) {
    let mut problems = Vec::new();
    for (k, _) in &t.entries {
        if !matches!(k.as_str(), "ids" | "paths" | "retire") {
            problems.push(format!(
                "unknown key `{k}`; a skip has exactly `ids`, `paths` and `retire`"
            ));
        }
    }
    let ids = match t.get("ids").map(strings) {
        None => {
            problems
                .push("has no `ids` (every `name@version` id of the duplicated crate)".to_owned());
            Vec::new()
        }
        Some(None) => {
            problems.push("`ids` is not an array of strings".to_owned());
            Vec::new()
        }
        Some(Some(ids)) => ids,
    };
    let names: BTreeSet<Option<&str>> = ids
        .iter()
        .map(|id| {
            id.split_once('@')
                .filter(|(n, v)| !n.is_empty() && !v.is_empty())
                .map(|(n, _)| n)
        })
        .collect();
    let name = match names.iter().collect::<Vec<_>>().as_slice() {
        [Some(n)] => Some((*n).to_owned()),
        _ => None,
    };
    if !ids.is_empty() && name.is_none() {
        problems.push(format!(
            "ids {ids:?} are not `name@version` ids of one crate"
        ));
    }
    if ids.len() == 1 {
        problems.push(format!(
            "names one id ({}); a skip names every id of a duplicated crate, two or more",
            ids[0]
        ));
    }
    if ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
        problems.push("repeats an id".to_owned());
    }
    let paths = match t.get("paths").map(strings) {
        None => {
            problems.push(
                "has no `paths` (per id, one `->`-joined package-id chain from a workspace member)"
                    .to_owned(),
            );
            Vec::new()
        }
        Some(None) => {
            problems.push("`paths` is not an array of strings".to_owned());
            Vec::new()
        }
        Some(Some(paths)) => paths,
    };
    if t.get("paths").is_some() && paths.len() != ids.len() {
        problems.push(format!(
            "has {} paths for {} ids; one path per id, in id order",
            paths.len(),
            ids.len()
        ));
    } else {
        for (i, (p, id)) in paths.iter().zip(&ids).enumerate() {
            let last = hops(p).last().copied().unwrap_or("");
            if last != id {
                problems.push(format!(
                    "path #{} ends at `{last}`, not at its id `{id}`",
                    i + 1
                ));
            }
        }
    }
    let retire = match t.get("retire") {
        Some(Value::Str(s)) if !s.trim().is_empty() => s.clone(),
        _ => {
            problems.push("has no `retire` retirement rule".to_owned());
            String::new()
        }
    };
    let form_ok = problems.is_empty();
    (
        Skip {
            ids,
            paths,
            retire,
            name,
            form_ok,
        },
        problems,
    )
}

/// `deny.toml` and the refusals its form earns. A file outside the TOML subset is a LoadError (exit 8).
pub fn parse_deny(file: &str, bytes: &[u8]) -> Result<(DenyFile, Vec<Refusal>), LoadError> {
    let doc = toml::parse(file, bytes).map_err(|v| form(v.to_string()))?;
    let mut out = DenyFile::default();
    let mut refusals = Vec::new();
    let mut refuse = |m: String| refusals.push(Refusal(format!("{file}: {m}")));
    for (k, _) in &doc.root.entries {
        if k != "bans" && k != "licenses" {
            refuse(format!(
                "unknown top-level key `{k}` (deny.toml has [bans] and [licenses])"
            ));
        }
    }
    match doc.root.get("bans") {
        Some(Value::Table(bans)) => {
            for (k, _) in &bans.entries {
                if k != "multiple-versions" && k != "skip" {
                    refuse(format!("[bans]: unknown key `{k}`"));
                }
            }
            if !matches!(bans.get("multiple-versions"), Some(Value::Str(s)) if s == "deny") {
                refuse("[bans] must set multiple-versions = \"deny\" (P-2: unskipped duplicates are denied)".to_owned());
            }
            let tables: Vec<&Table> = match bans.get("skip") {
                None => Vec::new(),
                Some(Value::Array(items)) => items
                    .iter()
                    .filter_map(|v| match v {
                        Value::Table(t) => Some(t),
                        _ => None,
                    })
                    .collect(),
                Some(_) => {
                    refuse("[bans] `skip` must be [[bans.skip]] tables".to_owned());
                    Vec::new()
                }
            };
            for (i, t) in tables.into_iter().enumerate() {
                let (skip, problems) = parse_skip(t);
                let who = skip.name.clone().unwrap_or_else(|| "?".to_owned());
                for p in problems {
                    refuse(format!("[[bans.skip]] #{} ({who}) {p}", i + 1));
                }
                out.skips.push(skip);
            }
        }
        _ => refuse("has no [bans] table (multiple-versions = \"deny\")".to_owned()),
    }
    match doc.root.get("licenses") {
        None => {}
        Some(Value::Table(lic)) => {
            for (k, v) in &lic.entries {
                match (k.as_str(), strings(v)) {
                    ("rider", Some(names)) => out.rider = names,
                    _ => refuse(format!("[licenses]: `{k}` must be `rider` = [crate names]")),
                }
            }
        }
        Some(_) => refuse("`licenses` must be a table".to_owned()),
    }
    Ok((out, refusals))
}

// ------------------------------------------------------------------------------------------------ resolve graph

/// The `cargo metadata --locked` resolve graph in `name@version` ids.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Graph {
    pub members: BTreeSet<String>,
    pub edges: BTreeSet<(String, String)>,
}

/// The graph of a `cargo metadata --format-version 1` document (`packages`, `workspace_members`, `resolve.nodes`).
pub fn parse_graph(bytes: &[u8]) -> Result<Graph, String> {
    let v = p8::parse_lenient(bytes).map_err(|e| format!("cargo metadata output: {e}"))?;
    let field = |o: &p8::Value, k: &str| -> Result<String, String> {
        o.get(k)
            .and_then(p8::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("cargo metadata: an entry lacks `{k}`"))
    };
    let mut short = BTreeMap::new();
    for p in v
        .get("packages")
        .and_then(p8::Value::as_array)
        .ok_or("cargo metadata: no `packages` array")?
    {
        short.insert(
            field(p, "id")?,
            format!("{}@{}", field(p, "name")?, field(p, "version")?),
        );
    }
    let id = |raw: &p8::Value| -> Result<String, String> {
        let raw = raw
            .as_str()
            .ok_or("cargo metadata: a package id is not a string")?;
        short
            .get(raw)
            .cloned()
            .ok_or_else(|| format!("cargo metadata: unknown package id `{raw}`"))
    };
    let mut g = Graph::default();
    for m in v
        .get("workspace_members")
        .and_then(p8::Value::as_array)
        .ok_or("cargo metadata: no `workspace_members`")?
    {
        g.members.insert(id(m)?);
    }
    let nodes = v
        .get("resolve")
        .and_then(|r| r.get("nodes"))
        .and_then(p8::Value::as_array)
        .ok_or("cargo metadata: no `resolve.nodes` (was --no-deps passed?)")?;
    for n in nodes {
        let from = id(n.get("id").ok_or("cargo metadata: a node lacks `id`")?)?;
        for d in n
            .get("dependencies")
            .and_then(p8::Value::as_array)
            .unwrap_or(&[])
        {
            g.edges.insert((from.clone(), id(d)?));
        }
    }
    Ok(g)
}

/// Why `path` is not a proved chain of `graph`, if it is not.
fn unproved(path: &str, graph: &Graph) -> Option<String> {
    let hops = hops(path);
    if hops.len() < 2 {
        return Some(format!("`{path}` is not a `->`-joined chain"));
    }
    if !graph.members.contains(hops[0]) {
        let members: Vec<&str> = graph.members.iter().map(String::as_str).collect();
        return Some(format!(
            "`{path}` does not start at a workspace member ({})",
            members.join(", ")
        ));
    }
    hops.windows(2)
        .find(|w| !graph.edges.contains(&(w[0].to_owned(), w[1].to_owned())))
        .map(|w| format!("`{path}`: hop `{} -> {}` is not an edge of the cargo metadata --locked resolve graph", w[0], w[1]))
}

// ------------------------------------------------------------------------------------------------ rider crates

/// Whether `text` holds the 51 rider lines (LF included) anywhere: the §30.7 window is lines 12–62 of the shared
/// LICENSE; a copy with a different header length still carries the rider.
pub fn has_rider(text: &[u8]) -> bool {
    let mut starts = vec![0];
    starts.extend(
        text.iter()
            .enumerate()
            .filter(|(_, b)| **b == b'\n')
            .map(|(i, _)| i + 1),
    );
    (0..starts.len().saturating_sub(RIDER_LINES))
        .any(|k| sha256::hex(&text[starts[k]..starts[k + RIDER_LINES]]) == RIDER_SHA256)
}

/// The root licence file of a `.crate` archive that carries the rider, if any.
pub fn rider_licence(name: &str, version: &str, archive: &[u8]) -> Result<Option<String>, String> {
    let tar = inflate::gunzip(archive)?;
    let root = format!("{name}-{version}/");
    let mut found: Option<String> = None;
    inflate::tar_visit(&tar, |path, body| {
        if found.is_some() {
            return Ok(());
        }
        let Some(rel) = path.strip_prefix(&root) else {
            return Ok(());
        };
        let upper = rel.to_ascii_uppercase();
        if rel.contains('/') || !(upper.starts_with("LICENSE") || upper.starts_with("LICENCE")) {
            return Ok(());
        }
        if sha256::hex(body) == LICENSE_SHA256 || has_rider(body) {
            found = Some(rel.to_owned());
        }
        Ok(())
    })?;
    Ok(found)
}

fn hex32(b: &[u8; 32]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The registry caches cargo downloads `.crate` archives into: `$CARGO_HOME/registry/cache/*`.
pub fn default_crate_dirs() -> Vec<PathBuf> {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")));
    let Some(cache) = home.map(|h| h.join("registry").join("cache")) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = fs::read_dir(cache)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs
}

/// The `<name>-<version>.crate` archive of `p` in the first of `dirs` that has it: (path, bytes).
pub fn find_archive(dirs: &[PathBuf], p: &LockPackage) -> Result<(String, Vec<u8>), String> {
    let file = format!("{}-{}.crate", p.name, p.version);
    for d in dirs {
        if let Ok(bytes) = fs::read(d.join(&file)) {
            return Ok((d.join(&file).display().to_string(), bytes));
        }
    }
    let looked: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
    Err(format!(
        "no `{file}` in [{}] (pass --crate-dir; a git source needs its `.crate` there)",
        looked.join(", ")
    ))
}

// ------------------------------------------------------------------------------------------------ the check

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub packages: usize,
    pub external: usize,
    pub duplicates: Vec<(String, Vec<String>)>,
    pub skips: usize,
    pub proved: usize,
    /// Rider crates: (package id, archive SHA-256, licence file).
    pub riders: Vec<(String, String, String)>,
    pub refusals: Vec<Refusal>,
}

/// The archive source: `Ok((path, bytes))` or why there is none.
pub type ArchiveFn<'a> = &'a dyn Fn(&LockPackage) -> Result<(String, Vec<u8>), String>;

/// Judge a lock against `deny` (and the refusals its form earned), the archive rows and the resolve graph (needed
/// only when a skip is to be proved).
pub fn evaluate(
    lock: &[LockPackage],
    deny: &DenyFile,
    rows: &[ArchiveLicence],
    graph: Option<&Graph>,
    archive: ArchiveFn<'_>,
) -> Outcome {
    let mut refusals = Vec::new();
    let mut refuse = |m: String| refusals.push(Refusal(m));
    let dups = duplicates(lock);
    let mut skips_by_name: BTreeMap<&str, Vec<&Skip>> = BTreeMap::new();
    for s in &deny.skips {
        if let Some(n) = &s.name {
            skips_by_name.entry(n).or_default().push(s);
        }
    }
    let mut proved = 0;
    for (name, ids) in &dups {
        let entries = lock.iter().filter(|p| &p.name == name).count();
        if entries > ids.len() {
            let sources: Vec<String> = lock
                .iter()
                .filter(|p| &p.name == name)
                .map(|p| format!("{} ({})", p.id(), p.source.as_deref().unwrap_or("path")))
                .collect();
            refuse(format!(
                "duplicate `{name}`: one `name@version` from two sources ({}); a skip cannot tell them apart, so one \
                 source must win",
                sources.join(", ")
            ));
            continue;
        }
        let skips = skips_by_name
            .get(name.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        match skips {
            [] => refuse(format!(
                "unskipped duplicate `{name}`: {} (add one [[bans.skip]] with these ids, a forcing path per id and a \
                 retire rule, or unify the versions)",
                ids.join(", ")
            )),
            [s] if s.form_ok => {
                let named: BTreeSet<&String> = s.ids.iter().collect();
                if named != ids.iter().collect() {
                    refuse(format!(
                        "skip for `{name}` names {:?}, but Cargo.lock has {ids:?}",
                        s.ids
                    ));
                    continue;
                }
                let Some(g) = graph else {
                    refuse(format!(
                        "skip for `{name}` cannot be proved: no cargo metadata resolve graph"
                    ));
                    continue;
                };
                let why: Vec<String> = s.paths.iter().filter_map(|p| unproved(p, g)).collect();
                if why.is_empty() {
                    proved += 1;
                } else {
                    refuse(format!("unproved skip for `{name}`: {}", why.join("; ")));
                }
            }
            [_] => {}
            many => refuse(format!(
                "{} skips for `{name}`; one skip names all of its ids",
                many.len()
            )),
        }
    }
    let dup_names: BTreeSet<&str> = dups.iter().map(|(n, _)| n.as_str()).collect();
    for (name, skips) in &skips_by_name {
        if !dup_names.contains(name) {
            for s in skips {
                refuse(format!(
                    "surplus skip for `{name}` ({}): Cargo.lock has no duplicate of it",
                    s.ids.join(", ")
                ));
            }
        }
    }
    let mut seen: BTreeMap<(&str, String), usize> = BTreeMap::new();
    for r in rows {
        *seen
            .entry((r.package.as_str(), hex32(&r.archive_sha256.0)))
            .or_default() += 1;
    }
    for ((package, sha), n) in &seen {
        if *n > 1 {
            refuse(format!(
                "{n} [[archive_licence]] rows for ({package}, {sha}); (package, archive_sha256) is unique"
            ));
        }
    }
    let mut riders = Vec::new();
    let external: Vec<&LockPackage> = lock.iter().filter(|p| p.source.is_some()).collect();
    for p in &external {
        let id = p.id();
        let (path, bytes) = match archive(p) {
            Ok(found) => found,
            Err(e) => {
                refuse(format!(
                    "`{id}`: its licence bytes cannot be checked for the rider: {e}"
                ));
                continue;
            }
        };
        let sha = sha256::hex(&bytes);
        if let Some(ck) = &p.checksum
            && *ck != sha
        {
            refuse(format!(
                "`{id}`: archive `{path}` has SHA-256 {sha}, but Cargo.lock's checksum is {ck}"
            ));
            continue;
        }
        let licence = match rider_licence(&p.name, &p.version, &bytes) {
            Ok(Some(l)) => l,
            Ok(None) => continue,
            Err(e) => {
                refuse(format!(
                    "`{id}`: archive `{path}` is unreadable ({e}), so its licence cannot be checked"
                ));
                continue;
            }
        };
        if !deny.rider.contains(&p.name) {
            refuse(format!(
                "rider crate `{id}` ({licence}) is not admitted by name in deny.toml [licenses] rider"
            ));
        }
        let mine: Vec<&ArchiveLicence> = rows.iter().filter(|r| r.package == id).collect();
        if mine.is_empty() {
            refuse(format!(
                "rider crate `{id}` ({licence}) has no [[archive_licence]] row (package = \"{id}\", archive_sha256 = \
                 \"{sha}\")"
            ));
        } else if !mine.iter().any(|r| hex32(&r.archive_sha256.0) == sha) {
            let have: Vec<String> = mine.iter().map(|r| hex32(&r.archive_sha256.0)).collect();
            refuse(format!(
                "rider crate `{id}`: [[archive_licence]] archive_sha256 {} does not match its archive's SHA-256 {sha}",
                have.join(", ")
            ));
        }
        riders.push((id, sha, licence));
    }
    let rider_names: BTreeSet<&str> = riders
        .iter()
        .filter_map(|(id, _, _)| id.split_once('@').map(|(n, _)| n))
        .collect();
    for n in &deny.rider {
        if !rider_names.contains(n.as_str()) {
            refuse(format!(
                "deny.toml [licenses] rider admits `{n}`, which is no rider crate in Cargo.lock"
            ));
        }
    }
    Outcome {
        packages: lock.len(),
        external: external.len(),
        duplicates: dups,
        skips: deny.skips.len(),
        proved,
        riders,
        refusals,
    }
}

/// Parse the three inputs and judge them; `graph` is consulted only when `deny.toml` has a skip.
pub fn run(
    lock: (&str, &[u8]),
    deny: (&str, &[u8]),
    stack_lock: (&str, &[u8]),
    graph: &dyn Fn() -> Result<Graph, LoadError>,
    archive: ArchiveFn<'_>,
) -> Result<Outcome, LoadError> {
    let packages = parse_lock(lock.0, lock.1)?;
    let (deny_file, mut form_refusals) = parse_deny(deny.0, deny.1)?;
    let doc = toml::parse(stack_lock.0, stack_lock.1).map_err(|v| form(v.to_string()))?;
    let rows = stack::decode(&doc)
        .map_err(|e| {
            form(format!(
                "{}: FFOREST-REF-{} {}: {}",
                stack_lock.0, e.code, e.at, e.message
            ))
        })?
        .archive_licences;
    let g = if deny_file.skips.iter().any(|s| s.form_ok) {
        Some(graph()?)
    } else {
        None
    };
    let mut out = evaluate(&packages, &deny_file, &rows, g.as_ref(), archive);
    form_refusals.append(&mut out.refusals);
    out.refusals = form_refusals;
    Ok(out)
}

/// `cargo metadata --locked --format-version 1 --all-features` for the workspace whose lock is `lock`.
pub fn metadata_graph(lock: &Path) -> Result<Graph, LoadError> {
    let dir = lock
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = Command::new(cargo)
        .args([
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--all-features",
            "--manifest-path",
        ])
        .arg(dir.join("Cargo.toml"))
        .output()
        .map_err(|e| LoadError {
            exit: 5,
            message: format!("cargo metadata in `{}`: {e}", dir.display()),
        })?;
    if !out.status.success() {
        return Err(LoadError {
            exit: 5,
            message: format!(
                "cargo metadata --locked in `{}` failed: {}",
                dir.display(),
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        });
    }
    parse_graph(&out.stdout).map_err(|m| LoadError {
        exit: 5,
        message: m,
    })
}

/// The stdout report: duplicate and rider lines, then the summary.
pub fn report(lock: &str, o: &Outcome) -> String {
    let mut s = String::new();
    for (name, ids) in &o.duplicates {
        s.push_str(&format!("duplicate {name}: {}\n", ids.join(", ")));
    }
    for (id, sha, licence) in &o.riders {
        s.push_str(&format!("rider {id} {sha} {licence}\n"));
    }
    let status = if o.refusals.is_empty() {
        "ok".to_owned()
    } else {
        format!("{} refusals", o.refusals.len())
    };
    s.push_str(&format!(
        "check-deny: {status}: {lock}: {} packages ({} external), {} duplicated crate names, {} skips ({} proved), {} \
         rider crates; cargo-deny not run\n",
        o.packages,
        o.external,
        o.duplicates.len(),
        o.skips,
        o.proved,
        o.riders.len()
    ));
    s
}

/// `xtask check-deny [--root DIR] [--lock PATH] [--deny PATH] [--stack PATH] [--metadata PATH] [--crate-dir DIR]...`:
/// 0 clean, 8 on any 518 (or a malformed input), 5 on an unreadable input, 2 usage.
pub fn check_command(args: &[String]) -> u8 {
    let usage = || {
        eprintln!(
            "usage: xtask check-deny [--root DIR] [--lock PATH] [--deny PATH] [--stack PATH] [--metadata PATH] \
             [--crate-dir DIR]..."
        );
        2
    };
    let mut root = PathBuf::from(".");
    let (mut lock, mut deny, mut stack_path, mut metadata) = (None, None, None, None);
    let mut crate_dirs = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let Some(v) = it.next() else { return usage() };
        match a.as_str() {
            "--root" => root = PathBuf::from(v),
            "--lock" => lock = Some(PathBuf::from(v)),
            "--deny" => deny = Some(PathBuf::from(v)),
            "--stack" => stack_path = Some(PathBuf::from(v)),
            "--metadata" => metadata = Some(PathBuf::from(v)),
            "--crate-dir" => crate_dirs.push(PathBuf::from(v)),
            _ => return usage(),
        }
    }
    let lock = lock.unwrap_or_else(|| root.join(LOCK));
    let deny = deny.unwrap_or_else(|| root.join(DENY));
    let stack_path = stack_path.unwrap_or_else(|| root.join(stack::LOCK));
    if crate_dirs.is_empty() {
        crate_dirs = default_crate_dirs();
    }
    let graph = || match &metadata {
        Some(m) => parse_graph(&read(m)?).map_err(|e| form(format!("`{}`: {e}", m.display()))),
        None => metadata_graph(&lock),
    };
    let archive = |p: &LockPackage| find_archive(&crate_dirs, p);
    let inputs = (|| Ok::<_, LoadError>((read(&lock)?, read(&deny)?, read(&stack_path)?)))();
    let outcome = inputs.and_then(|(l, d, s)| {
        let names = (
            lock.display().to_string(),
            deny.display().to_string(),
            stack_path.display().to_string(),
        );
        run(
            (&names.0, &l),
            (&names.1, &d),
            (&names.2, &s),
            &graph,
            &archive,
        )
    });
    match outcome {
        Err(e) => {
            eprintln!("check-deny: {e}");
            e.exit
        }
        Ok(o) => {
            print!("{}", report(&lock.display().to_string(), &o));
            for r in &o.refusals {
                eprintln!("check-deny: {r}");
            }
            if o.refusals.is_empty() { 0 } else { EXIT_CODE }
        }
    }
}

#[cfg(test)]
mod tests;
