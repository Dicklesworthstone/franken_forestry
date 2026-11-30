//! Name checks: `xtask check-names` (§6.1 ADR-NAME-01, BD-002; lesson L10). Every failure refuses
//! FFOREST-REF-523 NotOnAllowlist (exit 8) naming the file, line and name or string:
//!
//! - a package of kind Product, Worker or Research (or of no listed kind) whose name lacks the `fforest-` prefix;
//! - a Tooling package or bin other than exactly `xtask`;
//! - a bin that the active FMT-ALLOW-1 row's `bins` does not list for its package and closure (`fforestd` stays
//!   reserved until an amendment adds it);
//! - a retired-prefix string in a scanned file: the tracked (`git ls-files`) `Cargo.toml`, `*.rs`,
//!   `registries/*.toml`, `CONTRACT.md` and `.cargo/config.toml` files, never `planning/`, other `docs/` files or
//!   `tests/planted/` (B3D-WP-00-02).
//!
//! Unlock and count rules belong to `xtask check-allowlist` (BD-004); this check owns name shape and bin admission by
//! name. Both read the same `kinds` and `bins` (review A02). This file builds the retired prefixes from split literals
//! so it passes its own scan.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::allowlist::{self, AllowError, AllowFile, ArtifactKind, MilestoneAllowlist, Package};

/// The retired crate prefix (§6.1 Rejected), as a split literal.
pub const OLD_CRATE_PREFIX: &str = concat!("ff", "or-");
/// The retired refusal-code prefix, as a split literal.
pub const OLD_REFUSAL_PREFIX: &str = concat!("FF", "OR-REF-");
pub const PREFIX: &str = "fforest-";
/// The one Tooling package and bin.
pub const TOOLING: &str = "xtask";
/// Bins reserved until an amendment admits them (§31.8).
pub const RESERVED_BINS: [&str; 1] = ["fforestd"];

/// Whether a repository-relative path is in the scan set (B3D-WP-00-02). The caller passes tracked files only.
pub fn in_scan_set(path: &str) -> bool {
    if path.starts_with("planning/") || path.starts_with("tests/planted/") {
        return false;
    }
    let name = path.rsplit('/').next().unwrap_or(path);
    if path.starts_with("docs/") {
        return name == "CONTRACT.md";
    }
    let registry = path
        .strip_prefix("registries/")
        .is_some_and(|rest| !rest.contains('/') && rest.ends_with(".toml"));
    name == "Cargo.toml"
        || name == "CONTRACT.md"
        || name.ends_with(".rs")
        || registry
        || path == ".cargo/config.toml"
        || path.ends_with("/.cargo/config.toml")
}

fn tool_error(message: impl Into<String>) -> AllowError {
    AllowError {
        code: None,
        message: format!("check-names: {}", message.into()),
    }
}

/// The files `git ls-files` lists under `root`, repository-relative.
pub fn tracked_files(root: &Path) -> Result<Vec<String>, AllowError> {
    let out = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
        .map_err(|e| tool_error(format!("git ls-files in `{}`: {e}", root.display())))?;
    if !out.status.success() {
        return Err(tool_error(format!(
            "git ls-files in `{}` failed (the scan set is the tracked files): {}",
            root.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let mut files: Vec<String> = out
        .stdout
        .split(|b| *b == 0)
        .filter(|f| !f.is_empty())
        .map(|f| String::from_utf8_lossy(f).into_owned())
        .collect();
    files.sort();
    Ok(files)
}

/// The retired-prefix hits in one file's text: one 523 per occurrence, naming `file:line` and the string.
pub fn string_hits(file: &str, text: &str) -> Vec<AllowError> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let mut hits: Vec<(usize, &str)> = Vec::new();
        for pat in [OLD_CRATE_PREFIX, OLD_REFUSAL_PREFIX] {
            hits.extend(line.match_indices(pat).map(|(at, _)| (at, pat)));
        }
        hits.sort_unstable();
        for (at, _) in hits {
            let token: String = line[at..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            out.push(allowlist::not_on_allowlist(format!(
                "{file}:{}: retired name `{token}` (crates are `fforest-*` and refusal codes `FFOREST-REF-nnn`; \
                 ADR-NAME-01)",
                i + 1
            )));
        }
    }
    out
}

/// `file:line` of the first line of `text` containing `needle`, or `file` alone.
fn locate(file: &str, text: Option<&str>, needle: &str) -> String {
    text.and_then(|t| t.lines().position(|l| l.contains(needle)))
        .map_or_else(|| file.to_owned(), |i| format!("{file}:{}", i + 1))
}

/// Name shape and bin admission for every package against the active row. `read` returns a repository file's text
/// (used only to point a refusal at the manifest line).
pub fn package_rules(
    row: &MilestoneAllowlist,
    packages: &[Package],
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<AllowError> {
    let mut out = Vec::new();
    let row_bins: BTreeSet<(&str, &str)> = row
        .bins
        .iter()
        .map(|(c, b)| (c.as_str(), b.as_str()))
        .collect();
    for p in packages {
        let manifest = if p.dir.is_empty() {
            "Cargo.toml".to_owned()
        } else {
            format!("{}/Cargo.toml", p.dir)
        };
        let text = read(&manifest);
        let at = |needle: &str| locate(&manifest, text.as_deref(), needle);
        let kind = row.kinds.get(&p.name).copied();
        let name_at = at(&format!("name = \"{}\"", p.name));
        match kind {
            Some(ArtifactKind::Tooling) if p.name != TOOLING => out.push(allowlist::not_on_allowlist(format!(
                "{name_at}: Tooling package `{}`: the only Tooling package is `{TOOLING}` (§6.1)",
                p.name
            ))),
            Some(ArtifactKind::Tooling) => {}
            _ if !p.name.starts_with(PREFIX) => out.push(allowlist::not_on_allowlist(format!(
                "{name_at}: package `{}` ({}) lacks the `{PREFIX}` prefix (§6.1)",
                p.name,
                kind.map_or_else(|| "no listed kind".to_owned(), |k| format!("kind {k}"))
            ))),
            _ => {}
        }
        for b in &p.bins {
            let bin_at = at(&format!("name = \"{b}\""));
            let listed = row_bins.contains(&(p.name.as_str(), b.as_str()));
            let message = if kind == Some(ArtifactKind::Tooling) && b != TOOLING {
                Some(format!(
                    "{bin_at}: bin `{b}` of Tooling package `{}`: the only Tooling bin is `{TOOLING}` (§6.1)",
                    p.name
                ))
            } else if !listed && RESERVED_BINS.contains(&b.as_str()) {
                Some(format!(
                    "{bin_at}: bin `{b}` of `{}` is reserved until an amendment admits it (§31.8)",
                    p.name
                ))
            } else if !listed {
                Some(format!(
                    "{bin_at}: bin `{b}` of `{}` ({} closure) is not allowlisted at {} (`bins` lists [crate, bin] \
                     pairs per milestone, §31.8)",
                    p.name, p.closure, row.milestone
                ))
            } else if row.closure_of(&p.name) != Some(p.closure) {
                Some(format!(
                    "{bin_at}: bin `{b}` of `{}` is allowlisted for the {} closure, but the package sits in the {} \
                     closure",
                    p.name,
                    row.closure_of(&p.name)
                        .map_or_else(|| "no".to_owned(), |c| c.to_string()),
                    p.closure
                ))
            } else {
                None
            };
            out.extend(message.map(allowlist::not_on_allowlist));
        }
    }
    out
}

/// The result of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub packages: usize,
    pub bins: usize,
    /// The scanned files (tracked and in the scan set), repository-relative.
    pub scanned: Vec<String>,
    pub refusals: Vec<AllowError>,
}

/// The retired-prefix hits over `files` (repository-relative; filtered here to the scan set).
pub fn scan(root: &Path, files: &[String]) -> (Vec<String>, Vec<AllowError>) {
    let scanned: Vec<String> = files.iter().filter(|f| in_scan_set(f)).cloned().collect();
    let mut refusals = Vec::new();
    for f in &scanned {
        // A tracked file deleted from the working tree has nothing to scan.
        if let Ok(bytes) = fs::read(root.join(f)) {
            refusals.extend(string_hits(f, &String::from_utf8_lossy(&bytes)));
        }
    }
    (scanned, refusals)
}

/// Run the check over the tree at `root`: the active row of `registries/allowlist.toml`, `cargo metadata` of every
/// present workspace, and the tracked scan set.
pub fn check(root: &Path) -> Result<Outcome, AllowError> {
    let bytes = fs::read(root.join(allowlist::ALLOWLIST_TOML))
        .map_err(|e| tool_error(format!("`{}`: {e}", allowlist::ALLOWLIST_TOML)))?;
    let file: AllowFile = allowlist::parse_allowlist(allowlist::ALLOWLIST_TOML, &bytes)?;
    let row = file.row(file.active).ok_or_else(|| {
        allowlist::not_on_allowlist(format!(
            "active = \"{}\" has no [[allow]] row in {}",
            file.active,
            allowlist::ALLOWLIST_TOML
        ))
    })?;
    let packages = allowlist::packages(root)?;
    let read = |rel: &str| fs::read_to_string(root.join(rel)).ok();
    let mut refusals = package_rules(row, &packages, &read);
    let (scanned, hits) = scan(root, &tracked_files(root)?);
    refusals.extend(hits);
    Ok(Outcome {
        packages: packages.len(),
        bins: packages.iter().map(|p| p.bins.len()).sum(),
        scanned,
        refusals,
    })
}

/// `xtask check-names [--root DIR]`: 0 clean, 8 on any 523, 5 on an unreadable input or failed tool, 2 usage.
pub fn check_command(args: &[String]) -> u8 {
    let root = match args {
        [] => PathBuf::from("."),
        [flag, dir] if flag == "--root" => PathBuf::from(dir),
        _ => {
            eprintln!("usage: xtask check-names [--root DIR]");
            return 2;
        }
    };
    match check(&root) {
        Err(e) => {
            eprintln!("{e}");
            e.exit()
        }
        Ok(o) if o.refusals.is_empty() => {
            println!(
                "check-names: ok: {} packages, {} bins, {} files scanned",
                o.packages,
                o.bins,
                o.scanned.len()
            );
            0
        }
        Ok(o) => {
            for r in &o.refusals {
                eprintln!("{r}");
            }
            allowlist::EXIT_CODE
        }
    }
}

#[cfg(test)]
mod tests;
