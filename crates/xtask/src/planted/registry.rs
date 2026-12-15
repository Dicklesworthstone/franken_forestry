//! Run-local copies of registry dependencies for the pinned nightly's
//! per-package layout. Cargo still checks every unit's fingerprint. Never
//! copy a workspace output, even if its hash matches in two checkouts.
use super::{Fixture, Path, files_under, fs};
use crate::deny::{LockPackage, parse_lock};
use std::collections::BTreeSet;
use std::io;

pub(super) const DIR: &str = "_lift_registry";
const BUILD: &str = "debug/build";
const LOCKS: [&str; 2] = ["Cargo.lock", "ingest/Cargo.lock"];

pub(super) fn eligible(fx: &Fixture) -> bool {
    !files_under(&fx.dir).iter().any(|rel| {
        let path = rel.strip_prefix("ingest/").unwrap_or(rel);
        path.starts_with(".cargo/")
            || path.starts_with("rust-toolchain.")
            || path.starts_with("franken-stack.lock.")
            || path.starts_with("build.rs.")
            || path.contains("/build.rs.")
    })
}

struct Packages {
    registry: Vec<LockPackage>,
    local: BTreeSet<String>,
}

fn packages(tree: &Path) -> Option<Packages> {
    let mut registry = Vec::new();
    let mut local = BTreeSet::new();
    for file in LOCKS {
        let bytes = fs::read(tree.join(file)).ok()?;
        for p in parse_lock(file, &bytes).ok()? {
            if p.source.as_deref() == Some("registry+https://github.com/rust-lang/crates.io-index")
                && p.checksum
                    .as_deref()
                    .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            {
                registry.push(p);
            } else {
                local.insert(p.name);
            }
        }
    }
    Some(Packages { registry, local })
}

// Move only named crates.io units out of a successful, unmodified lift
// build before discarding its target. Keep the exact lock snapshots with
// the seed. No future Cargo invocation gets this directory as its target.
pub(super) fn capture(seed: &Path, tree: &Path, target: &Path) {
    let Some(pkgs) = packages(tree) else { return };
    let staging = target.join("registry");
    let save = || -> io::Result<()> {
        fs::create_dir(&staging)?;
        fs::create_dir(staging.join("ingest"))?;
        for file in LOCKS {
            fs::copy(tree.join(file), staging.join(file))?;
        }
        let out = staging.join(BUILD);
        fs::create_dir_all(&out)?;
        for entry in fs::read_dir(target.join(BUILD))? {
            let e = entry?;
            let name = e.file_name();
            let Some(s) = name.to_str() else { continue };
            if e.file_type()?.is_dir()
                && !pkgs.local.contains(s)
                && pkgs.registry.iter().any(|p| p.name == s)
            {
                fs::rename(e.path(), out.join(name))?;
            }
        }
        fs::rename(&staging, seed)
    };
    // A failed save dies with the target. The next fixture builds cold.
    let _ = save();
}

// Hard links would let Cargo or a fixture write through to the seed.
// Preserve timestamps for Cargo's dependency freshness comparisons.
fn copy_dir(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir(dst)?;
    for entry in fs::read_dir(src)? {
        let e = entry?;
        let dest = dst.join(e.file_name());
        let ty = e.file_type()?;
        if ty.is_dir() {
            copy_dir(&e.path(), &dest)?;
        } else if ty.is_file() {
            fs::copy(e.path(), &dest)?;
            fs::File::options()
                .write(true)
                .open(dest)?
                .set_modified(e.metadata()?.modified()?)?;
        } else {
            return Err(io::Error::other("non-regular registry artifact"));
        }
    }
    Ok(())
}

pub(super) fn restore(seed: &Path, tree: &Path, target: &Path) {
    let Some(saved) = packages(seed) else { return };
    let Some(current) = packages(tree) else {
        return;
    };
    // Relocking may have added local path packages. Match every registry
    // version and checksum and exclude any new path-name collision.
    if current.registry != saved.registry {
        return;
    }
    let staging = target.with_extension("seeding");
    if fs::create_dir(&staging).is_err() {
        return;
    }
    let load = || -> io::Result<()> {
        let out = staging.join(BUILD);
        fs::create_dir_all(&out)?;
        for entry in fs::read_dir(seed.join(BUILD))? {
            let e = entry?;
            let name = e.file_name();
            if e.file_type()?.is_dir()
                && name.to_str().is_some_and(|s| {
                    !current.local.contains(s) && current.registry.iter().any(|p| p.name == s)
                })
            {
                copy_dir(&e.path(), &out.join(name))?;
            }
        }
        fs::rename(&staging, target)
    };
    // A partial copy must never be visible to Cargo.
    if load().is_err() {
        let _ = fs::remove_dir_all(staging);
    }
}
