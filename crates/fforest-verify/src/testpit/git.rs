//! Git object lookup helper for layer-T verification (`BD-270`, `BD-271`, INV-CX-1).
//!
//! `xtask check-caps` permits `std::process::Command` in `fforest-verify::testpit` and forbids it
//! in `fforest-verify::gates`. All git object queries (`commit -> tree`, `commit:path -> bytes`)
//! therefore live here.

use std::path::Path;
use std::process::Command;

use fforest_core::assurance::GitObjectId;
use fforest_core::refusal::{REF_240, Refusal};

fn refusal_240(locator: &str) -> Refusal {
    Refusal::at(REF_240, locator).expect("built-in refusal 240")
}

/// Resolve the tree object id recorded inside commit `commit` via `git cat-file -p <commit>`.
pub fn commit_tree(repo_root: &Path, commit: &GitObjectId) -> Result<GitObjectId, Refusal> {
    let hex = commit.to_hex();
    let out = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["cat-file", "-p", &hex])
        .output()
        .map_err(|_| refusal_240("gates.git.commit_tree"))?;
    if !out.status.success() {
        return Err(refusal_240("gates.git.commit_tree"));
    }
    let text = std::str::from_utf8(&out.stdout).map_err(|_| refusal_240("gates.git.commit_tree"))?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("tree ") {
            return GitObjectId::parse(rest.trim())
                .ok_or_else(|| refusal_240("gates.git.commit_tree"));
        }
        if line.is_empty() {
            break;
        }
    }
    Err(refusal_240("gates.git.commit_tree"))
}

/// Read the raw blob bytes of `rel_path` as it stood at `commit` via `git cat-file -p <commit>:<path>`.
pub fn file_at_commit(
    repo_root: &Path,
    commit: &GitObjectId,
    rel_path: &str,
) -> Result<Vec<u8>, Refusal> {
    if rel_path.is_empty() || rel_path.starts_with('/') || rel_path.contains("..") {
        return Err(refusal_240("gates.git.path"));
    }
    let spec = format!("{}:{rel_path}", commit.to_hex());
    let out = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["cat-file", "-p", &spec])
        .output()
        .map_err(|_| refusal_240("gates.git.blob"))?;
    if !out.status.success() {
        return Err(refusal_240("gates.git.blob"));
    }
    Ok(out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn real_git_cat_file_helper_works() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/tmp_gates_git")
            .join(format!("repo-{}", std::process::id()));
        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
        fs::create_dir_all(dir.join("registries")).unwrap();
        let toml = b"[[gate]]\nid = \"GATE-GIT-01\"\n";
        fs::write(dir.join("registries/gates.toml"), toml).unwrap();

        let run_git = |args: &[&str]| -> String {
            let out = Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(args)
                .output()
                .expect("git");
            assert!(out.status.success(), "git {args:?} failed");
            String::from_utf8(out.stdout).unwrap().trim().to_owned()
        };
        run_git(&["init", "-q"]);
        run_git(&["config", "user.email", "test@example.com"]);
        run_git(&["config", "user.name", "Test"]);
        run_git(&["add", "registries/gates.toml"]);
        run_git(&["commit", "-q", "-m", "init"]);
        let commit_hex = run_git(&["rev-parse", "HEAD"]);
        let tree_hex = run_git(&["rev-parse", "HEAD^{tree}"]);
        let commit = GitObjectId::parse(&commit_hex).unwrap();
        let tree = GitObjectId::parse(&tree_hex).unwrap();

        assert_eq!(commit_tree(&dir, &commit).unwrap(), tree);
        let blob = file_at_commit(&dir, &commit, "registries/gates.toml").unwrap();
        assert_eq!(blob.as_slice(), toml);
    }
}
