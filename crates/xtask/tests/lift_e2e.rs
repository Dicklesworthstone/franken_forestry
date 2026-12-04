//! BD-440 (L-01, fs-blake3 → `fforest-core::lift::hash`) and BD-442 (L-03, fs-rand philox →
//! `fforest-core::lift::philox`) e2e: the real rows, patches, headers and `xtask check-lifts` on the real tree (the rows
//! are `verified` from FF-SIM-00's RemoteRef, FrankenSim's `main` on GitHub, and each golden corpus's `<id>/origin_generator` results
//! row is met), then fixture trees under `target/e2e/lift/<run>/`. Each fixture tree holds a copy of fforest-core whose
//! two lifted files are re-headered for a fixture origin repository (file:// bare remote) carrying the real origin bytes,
//! which the steps rebuild from the committed targets by undoing the declared transform: the fixture rows keep the real
//! rows' blob ids, so a wrong rebuild cannot pass. The clean fixture replays both lifts and runs each real golden once
//! through `cargo test -p fforest-core --locked -- --exact`; each planted copy (a target byte, a patch whose bytes do
//! not hash to its name, a differing hunk context, `pub mod identity;` kept, a header edit, an altered blob, a short
//! origin path, a golden matching no test) refuses FFOREST-REF-519 with exit 8, and an Unverified pin replayed with
//! `--origin` stays `candidate`. Only the real-tree check-lifts steps touch the network (they fetch FF-SIM-00 into
//! `target/xtask/origins/frankensim.git` once per mirror); no fixture step does. Each step prints one `LIFT-E2E <json>` line;
//! `bash e2e/wp14_lift_l01.sh` and `bash e2e/wp14_lift_l03.sh` collect them. `input_sha256` is the SHA-256 of the file
//! under test.
//!
//! BD-441 (L-02, fs-math det, det/extended, dd, eft, payne → `fforest-core::lift::{det, dd, eft, payne}`) runs the same
//! way over its five files (two patches each but eft.rs: the header, then the `crate::` path rewrites). Its origins are
//! rebuilt by applying every registered patch in reverse, last first; its fixture rows keep the pinned blob ids too.
//! `bash e2e/wp14_lift_l02.sh` collects its steps.
//!
//! BD-443 (L-04, fs-eproc lib.rs, bernoulli.rs, hardening.rs → `fforest-verify::monitors::eproc`) runs over its three
//! files the same way (lib.rs: header, `det` rewrite, removal of lines 506–842; bernoulli.rs: header, `det` rewrite;
//! hardening.rs: header, `super::` and `det` rewrites). Its fixture trees are two-member workspaces (fforest-core,
//! which `lift::det` lives in, and fforest-verify, which the golden runs in). `bash e2e/wp14_lift_l04.sh` collects
//! its steps.
//!
//! BD-445 (L-06, fs-rand qmc.rs → `fforest-core::lift::qmc`) runs over its one file and two patches (the header with
//! the removal of lines 1–29, 32–46 and 218–972; the Owen re-key of B3D-WP-14-05). Its origin is rebuilt by undoing
//! both registered patches and must hash to the pinned blob. Beyond the clean golden it runs every
//! `lift::golden::l06_` test in the replayed target at 1 and 4 test threads (Owen own-seed stability; fforest-core may
//! not spawn threads itself) and the 12-axis growth fixture; its planted copies keep the excluded
//! `use crate::{Stream, StreamKey, …}` import, change one Joe–Kuo byte, alter the blob, rewrite a path no patch
//! declares, edit the header or shorten the origin path. `bash e2e/wp14_lift_l06.sh` collects its steps.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::gates::Milestone;
use xtask::lifts::{self, LiftFile, LiftRegistry, LiftRow, PATCHES, REGISTRY};
use xtask::pins::Git;
use xtask::stack::{self, ClosureId, FoundationRow, GitPin, Pin, Posture, Retrieval, StackLock};
use xtask::{allowlist, planted, sha256, toml};

#[path = "support/undo_lift.rs"]
mod undo;

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const LICENSE: &[u8] = b"MIT License (fixture origin licence for the BD-440/BD-442 e2e)\n";
const CORE: &str = "fforest-core";
/// Where the core crate sits, in the repository and in every fixture tree.
const CORE_DIR: &str = "crates/fforest-core";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    xtask::drift::probe::utc_second(i64::try_from(secs).expect("secs"))
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn write(p: &Path, bytes: impl AsRef<[u8]>) {
    fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
    fs::write(p, bytes).expect("write");
}

fn read(p: &Path) -> Vec<u8> {
    fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Git::default()
        .cmd()
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
        .output()
        .expect("git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// The steps' log: one `LIFT-E2E` line per step.
struct Log {
    bead: &'static str,
    failed: Vec<String>,
}

impl Log {
    fn step(
        &mut self,
        name: &str,
        input: &Path,
        expected: &str,
        observed: &str,
        pass: bool,
        exit: Option<i32>,
    ) {
        self.step_inputs(name, &[input.to_path_buf()], expected, observed, pass, exit);
    }

    /// One step whose `input_sha256` is the SHA-256 of its input files concatenated in path order ("absent" when one
    /// cannot be read).
    fn step_inputs(
        &mut self,
        name: &str,
        inputs: &[PathBuf],
        expected: &str,
        observed: &str,
        pass: bool,
        exit: Option<i32>,
    ) {
        let mut paths = inputs.to_vec();
        paths.sort();
        let bytes: Option<Vec<u8>> = paths
            .iter()
            .map(|p| fs::read(p).ok())
            .collect::<Option<Vec<_>>>()
            .map(|parts| parts.concat());
        let digest = bytes.map_or_else(|| "absent".to_owned(), |b| sha256::hex(&b));
        println!(
            "LIFT-E2E {{\"ts\":{},\"bead\":{},\"step\":{},\"input_sha256\":{},\"expected\":{},\"observed\":{},\"verdict\":{},\"exit_code\":{}}}",
            json_str(&timestamp()),
            json_str(self.bead),
            json_str(name),
            json_str(&digest),
            json_str(expected),
            json_str(observed),
            json_str(if pass { "pass" } else { "fail" }),
            exit.map_or_else(|| "null".to_owned(), |c| c.to_string())
        );
        if !pass {
            self.failed.push(name.to_owned());
        }
    }
}

/// `xtask check-lifts --json` in `root` (with `extra` args); (exit, stdout, stderr).
/// `xtask check-lifts --json` on the real tree, with the network: FF-SIM-00's RemoteRef is fetched into the
/// repository's `target/xtask/origins/frankensim.git` when that mirror lacks the pin (never `--offline`, so the step
/// cannot pass on a mirror an earlier run left and fails `unchecked` where GitHub cannot be reached).
fn check_lifts_real_tree(target: &Path) -> (i32, String, String) {
    let root = repo();
    let out = Command::new(BIN)
        .args([
            "check-lifts",
            "--root",
            root.to_str().expect("utf-8"),
            "--json",
        ])
        .current_dir(&root)
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("run xtask");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn check_lifts(root: &Path, extra: &[&str], target: &Path) -> (i32, String, String) {
    let out = Command::new(BIN)
        .arg("check-lifts")
        .args([
            "--root",
            root.to_str().expect("utf-8"),
            "--offline",
            "--json",
        ])
        .args(extra)
        .current_dir(root)
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("run xtask");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A lift as the fixture writes it.
#[derive(Clone)]
struct Spec {
    id: &'static str,
    origin_path: &'static str,
    target_rel: &'static str,
    module: &'static str,
    golden: &'static str,
    ranges: Vec<(u32, u32)>,
    blob: String,
    origin: Vec<u8>,
    /// The registered patch's hunks after the header hunk (L-01: `pub mod identity;` and the A/B timing test removed).
    tail_hunk: Option<String>,
}

fn real_row(id: &str) -> LiftRow {
    let reg = lifts::parse(&read(&repo().join(REGISTRY))).expect("lifts.toml parses");
    reg.lifts
        .into_iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("no {id} row"))
}

fn first_lines(text: &str, n: usize) -> Vec<String> {
    text.split('\n').take(n).map(str::to_owned).collect()
}

/// The one registered patch of a lift's one file.
fn registered_patch(row: &LiftRow) -> String {
    assert_eq!(row.files[0].edits.len(), 1, "{}: one patch", row.id);
    let name = format!("{}.patch", row.files[0].edits[0]);
    String::from_utf8(read(&repo().join(PATCHES).join(name))).expect("a UTF-8 patch")
}

/// The origin bytes rebuilt from the committed target and its registered patch. The fixture row keeps the pinned blob
/// id, so a wrong rebuild fails the clean fixture.
fn rebuilt_origin(target: &[u8], patch: &str) -> Vec<u8> {
    undo::undo_lift(target, patch.as_bytes())
}

/// The registered patch's hunks after its header hunk, if any.
fn after_header_hunk(patch: &str) -> Option<String> {
    let first = patch.find("\n@@ ").expect("a header hunk") + 1;
    patch[first..]
        .find("\n@@ ")
        .map(|i| patch[first + i + 1..].to_owned())
}

fn specs() -> Vec<Spec> {
    let core = repo().join(CORE_DIR);
    let l01 = real_row("L-01");
    let l03 = real_row("L-03");
    let (p01, p03) = (registered_patch(&l01), registered_patch(&l03));
    vec![
        Spec {
            id: "L-01",
            origin_path: "crates/fs-blake3/src/lib.rs",
            target_rel: "crates/fforest-core/src/lift/hash.rs",
            module: "lift::hash",
            golden: "lift::golden::l01_blake3_matches_origin",
            ranges: vec![(29, 29), (642, 761)],
            blob: xtask::pins::hex_id(&l01.files[0].blob),
            origin: rebuilt_origin(&read(&core.join("src/lift/hash.rs")), &p01),
            tail_hunk: after_header_hunk(&p01),
        },
        Spec {
            id: "L-03",
            origin_path: "crates/fs-rand/src/philox.rs",
            target_rel: "crates/fforest-core/src/lift/philox.rs",
            module: "lift::philox",
            golden: "lift::golden::l03_philox_matches_origin",
            ranges: vec![],
            blob: xtask::pins::hex_id(&l03.files[0].blob),
            origin: rebuilt_origin(&read(&core.join("src/lift/philox.rs")), &p03),
            tail_hunk: after_header_hunk(&p03),
        },
    ]
}

/// The header patch of one lifted file for a fixture origin at `commit`: four header lines added above the origin's
/// first three.
fn header_patch(
    id: &str,
    origin_path: &str,
    target_rel: &str,
    origin: &[u8],
    commit: &str,
    ranges: &[(u32, u32)],
) -> String {
    let h = lifts::header(
        "frankensim",
        origin_path,
        commit,
        &sha256::hex(LICENSE),
        id,
        ranges,
    );
    let origin = String::from_utf8_lossy(origin).into_owned();
    let ctx: String = first_lines(&origin, 3)
        .iter()
        .map(|l| format!(" {l}\n"))
        .collect();
    format!(
        "--- a/{origin_path}\n+++ b/{target_rel}\n@@ -1,3 +1,7 @@\n+{}\n+{}\n+{}\n+{}\n{ctx}",
        h[0], h[1], h[2], h[3]
    )
}

/// The lift's patch for a fixture origin at `commit`: the header hunk (and L-01's removal hunk).
fn patch(s: &Spec, commit: &str) -> String {
    format!(
        "{}{}",
        header_patch(
            s.id,
            s.origin_path,
            s.target_rel,
            &s.origin,
            commit,
            &s.ranges
        ),
        s.tail_hunk.clone().unwrap_or_default()
    )
}

/// One planted mutation of a fixture tree.
type Plant = Box<dyn Fn(&mut Written)>;

/// One fixture lift as written: its row, patch text and name, and target bytes.
struct Written {
    row: LiftRow,
    patch: String,
    patch_name: String,
    target: Vec<u8>,
}

fn written(s: &Spec, commit: &str) -> Written {
    let p = patch(s, commit);
    let (_, target) = lifts::replay(&s.origin, &[p.as_bytes().to_vec()], &s.ranges)
        .expect("the fixture patch replays");
    let name = sha256::hex(p.as_bytes());
    Written {
        row: LiftRow {
            id: s.id.into(),
            origin: "frankensim".into(),
            rev: lifts::full_id(commit).expect("rev"),
            target: format!("{CORE}::{}", s.module),
            golden: s.golden.into(),
            unlock: Milestone::M0,
            files: vec![LiftFile {
                path: s.origin_path.into(),
                blob: lifts::full_id(&s.blob).expect("blob"),
                edits: vec![name.clone()],
                excluded_ranges: s.ranges.clone(),
            }],
        },
        patch: p,
        patch_name: name,
        target,
    }
}

/// The fixture origin: both rebuilt origin files and the fixture LICENSE, pushed to a bare repo.
struct Origin {
    work: PathBuf,
    url: String,
    commit: String,
    tree: String,
}

fn origin_repo(base: &Path, specs: &[Spec]) -> Origin {
    let files: Vec<(&str, &[u8])> = specs
        .iter()
        .map(|s| (s.origin_path, s.origin.as_slice()))
        .collect();
    origin_repo_files(base, &files)
}

/// A fixture origin holding `files` (repository-root path, bytes) and the fixture LICENSE, pushed to a bare repo.
fn origin_repo_files(base: &Path, files: &[(&str, &[u8])]) -> Origin {
    let (work, bare) = (base.join("work"), base.join("bare.git"));
    fs::create_dir_all(&work).expect("work");
    fs::create_dir_all(&bare).expect("bare");
    git(
        &work,
        &["init", "--quiet", "--object-format=sha1", "-b", "main"],
    );
    git(
        &bare,
        &["init", "--quiet", "--bare", "--object-format=sha1"],
    );
    for (path, bytes) in files {
        write(&work.join(path), bytes);
    }
    write(&work.join("LICENSE"), LICENSE);
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "--quiet", "-m", "origin"]);
    git(
        &work,
        &["push", "--quiet", bare.to_str().expect("utf-8"), "main"],
    );
    Origin {
        commit: git(&work, &["rev-parse", "HEAD"]),
        tree: git(&work, &["rev-parse", "HEAD^{tree}"]),
        url: format!("file://{}", bare.display()),
        work,
    }
}

fn stack_lock(root: &Path, o: &Origin, retrieval: Retrieval) {
    let row = FoundationRow {
        id: "FF-SIM-00".into(),
        repo: "frankensim".into(),
        posture: Posture::Lift,
        closure: Some(ClosureId::Main),
        pin: Pin::GitRev {
            pin: GitPin {
                commit: lifts::full_id(&o.commit).expect("commit"),
                tree: lifts::full_id(&o.tree).expect("tree"),
                tag: Some("untagged".into()),
                retrieval,
            },
            fallback: "analogue with its own known answers".into(),
        },
        crates: vec![],
        features: vec![],
        confined_to: vec![],
        licence_text_header: "MIT License".into(),
        licence_ruling: None,
        admitted: None,
        exit_condition: "permanent".into(),
    };
    write(
        &root.join(stack::LOCK),
        toml::to_canonical(&stack::encode(&StackLock {
            foundations: vec![row],
            archive_licences: vec![],
        })),
    );
}

fn remote_ref(o: &Origin) -> Retrieval {
    Retrieval::RemoteRef {
        remote: o.url.clone(),
        refname: "refs/heads/main".into(),
    }
}

/// Files outside fforest-core that its build embeds at compile time: the library and its tests `include_*!` registries
/// (`../registries/units.toml`, `verbs.toml`, …), and the registry tests embed the xtask TOML reader. Only the lift
/// goldens run in a fixture, but the whole test build must compile, so every registry is copied (except the lift rows
/// and patches the fixture writes itself) together with these xtask files.
const CORE_XTASK_EMBEDS: &[&str] = &[
    "crates/xtask/Cargo.toml",
    "crates/xtask/src/toml.rs",
    "crates/xtask/src/toml/prop.rs",
    "crates/xtask/src/toml/tests.rs",
];

/// Repository paths outside fforest-core that its sources embed with a literal relative `include_bytes!("…")` or
/// `include_str!("…")` (resolved against the embedding file, `..` applied lexically), other than registries, which
/// [`tree_parts`] copies itself. They are read from the tree rather than listed, so a new embed (for example
/// BD-700's goldens under `tests/golden/data_contract/`) cannot leave the fixture crate uncompilable.
fn outside_core_embeds() -> Vec<String> {
    let mut out = std::collections::BTreeSet::new();
    for rel in planted::files_under(&repo().join(CORE_DIR)) {
        if !rel.ends_with(".rs") {
            continue;
        }
        let Ok(text) = fs::read_to_string(repo().join(CORE_DIR).join(&rel)) else {
            continue;
        };
        let file = format!("{CORE_DIR}/{rel}");
        let dir: Vec<&str> = file.split('/').collect();
        let dir = &dir[..dir.len() - 1];
        for mac in ["include_bytes!(\"", "include_str!(\""] {
            let mut rest = text.as_str();
            while let Some(at) = rest.find(mac) {
                rest = &rest[at + mac.len()..];
                let Some(end) = rest.find('"') else { break };
                let mut parts: Vec<&str> = dir.to_vec();
                for c in rest[..end].split('/') {
                    match c {
                        "." | "" => {}
                        ".." => {
                            parts.pop();
                        }
                        c => parts.push(c),
                    }
                }
                let path = parts.join("/");
                if !path.starts_with(&format!("{CORE_DIR}/"))
                    && !path.starts_with("registries/")
                    && repo().join(&path).is_file()
                {
                    out.insert(path);
                }
            }
        }
    }
    out.into_iter().collect()
}

/// A fixture tree: a one-member workspace holding a copy of fforest-core with the `lifts` written into it, their
/// rows, patches, the FF-SIM-00 lock row and the allowlist.
fn tree(root: &Path, lifts_w: &[Written], o: &Origin, retrieval: Retrieval) {
    let rows: Vec<LiftRow> = lifts_w.iter().map(|w| w.row.clone()).collect();
    let patches: Vec<(String, String)> = lifts_w
        .iter()
        .map(|w| (w.patch_name.clone(), w.patch.clone()))
        .collect();
    let targets: Vec<(&str, Vec<u8>)> = lifts_w
        .iter()
        .map(|w| (specs_target(&w.row.id), w.target.clone()))
        .collect();
    tree_parts(root, &rows, &patches, &targets, o, retrieval);
}

/// A fixture tree from its parts: `rows`, `patches` (name, text) and `targets` (repository path, bytes).
fn tree_parts(
    root: &Path,
    rows: &[LiftRow],
    patches: &[(String, String)],
    targets: &[(&str, Vec<u8>)],
    o: &Origin,
    retrieval: Retrieval,
) {
    for rel in planted::files_under(&repo().join(CORE_DIR)) {
        write(
            &root.join(CORE_DIR).join(&rel),
            read(&repo().join(CORE_DIR).join(&rel)),
        );
    }
    for rel in planted::files_under(&repo().join("registries")) {
        if rel == "lifts.toml" || rel.starts_with("lift_patches/") {
            continue;
        }
        write(
            &root.join("registries").join(&rel),
            read(&repo().join("registries").join(&rel)),
        );
    }
    for rel in CORE_XTASK_EMBEDS {
        write(&root.join(rel), read(&repo().join(rel)));
    }
    for rel in outside_core_embeds() {
        write(&root.join(&rel), read(&repo().join(&rel)));
    }
    write(
        &root.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/fforest-core\"]\n\n[workspace.package]\nedition = \"2024\"\nversion = \"0.0.0\"\npublish = false\n",
    );
    write(
        &root.join("Cargo.lock"),
        "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"fforest-core\"\nversion = \"0.0.0\"\n",
    );
    for (name, text) in patches {
        write(&root.join(PATCHES).join(format!("{name}.patch")), text);
    }
    for (rel, bytes) in targets {
        write(&root.join(rel), bytes);
    }
    write(
        &root.join(REGISTRY),
        toml::to_canonical(&lifts::encode(&LiftRegistry {
            lifts: rows.to_vec(),
            analogues: vec![],
        })),
    );
    stack_lock(root, o, retrieval);
    write(
        &root.join(allowlist::ALLOWLIST_TOML),
        read(&repo().join(allowlist::ALLOWLIST_TOML)),
    );
}

fn specs_target(id: &str) -> &'static str {
    if id == "L-01" {
        "crates/fforest-core/src/lift/hash.rs"
    } else {
        "crates/fforest-core/src/lift/philox.rs"
    }
}

/// The lift's status and note in a `--json` report.
fn status_of(json: &str, id: &str) -> String {
    let v = xtask::p8::decode(json.trim_end().as_bytes()).ok();
    let lifts = match v {
        Some(xtask::p8::Value::Object(m)) => m.get("lifts").cloned(),
        _ => None,
    };
    let Some(xtask::p8::Value::Array(rows)) = lifts else {
        return "no report".into();
    };
    rows.iter()
        .find_map(|r| match r {
            xtask::p8::Value::Object(m)
                if m.get("id") == Some(&xtask::p8::Value::Str(id.to_owned())) =>
            {
                let s = |k: &str| match m.get(k) {
                    Some(xtask::p8::Value::Str(s)) => s.clone(),
                    _ => String::new(),
                };
                Some(format!("{}: {}", s("status"), s("note")))
            }
            _ => None,
        })
        .unwrap_or_else(|| format!("no {id} row"))
}

fn run_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let run = repo()
        .join("target/e2e/lift")
        .join(format!("{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&run).expect("run dir");
    fs::canonicalize(&run).expect("canonical")
}

/// Real-tree steps shared by both lifts: row fields, patch digests, check-lifts, the rebuilt header.
fn real_tree_steps(log: &mut Log, s: &Spec, target_dir: &Path) {
    let row = real_row(s.id);
    let f = &row.files[0];
    let ok = xtask::pins::hex_id(&row.rev) == "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87"
        && row.unlock == Milestone::M0
        && row.target == format!("{CORE}::{}", s.module)
        && row.golden == s.golden
        && row.files.len() == 1
        && f.path == s.origin_path
        && f.excluded_ranges == s.ranges
        && f.edits.len() == 1;
    log.step(
        "row_fields",
        &repo().join(REGISTRY),
        &format!(
            "{} row: rev f2cc89fb… (40 hex), unlock M0, target {CORE}::{}, golden {}, one file {} with excluded {:?} and one edit",
            s.id, s.module, s.golden, s.origin_path, s.ranges
        ),
        &format!(
            "rev {}, unlock {:?}, target {}, golden {}, files {:?}",
            xtask::pins::hex_id(&row.rev),
            row.unlock,
            row.target,
            row.golden,
            row.files.iter().map(|f| (&f.path, &f.excluded_ranges, f.edits.len())).collect::<Vec<_>>()
        ),
        ok,
        None,
    );
    let patch_path = repo().join(PATCHES).join(format!("{}.patch", f.edits[0]));
    let digest = sha256::hex(&fs::read(&patch_path).unwrap_or_default());
    log.step(
        "patch_digest",
        &patch_path,
        "the patch file's SHA-256 equals its name",
        &format!("name {}, SHA-256 {digest}", f.edits[0]),
        digest == f.edits[0],
        None,
    );
    let (exit, out, err) = check_lifts_real_tree(target_dir);
    let prefix = format!("[\"{}/origin_generator\",", s.id);
    let gen_met = out.contains(&prefix)
        && out
            .split(&prefix)
            .nth(1)
            .is_some_and(|r| r.split(']').next().is_some_and(|x| x.ends_with("true")));
    let st = status_of(&out, s.id);
    log.step(
        "check_lifts",
        &repo().join(s.target_rel),
        &format!("`xtask check-lifts` on the real tree exits 0; {} `verified` (FF-SIM-00 fetched from FrankenSim's `main`, replayed, golden agrees); results row {}/origin_generator met", s.id, s.id),
        &format!("exit {exit}; {st}; generator row met {gen_met}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("verified") && st.contains("agree") && gen_met,
        Some(exit),
    );
    let target = String::from_utf8_lossy(&read(&repo().join(s.target_rel))).into_owned();
    let l08_licence = first_lines(
        &String::from_utf8_lossy(&read(&repo().join("crates/xtask/src/blake3.rs"))),
        2,
    )[1]
    .clone();
    let licence = l08_licence
        .trim_start_matches("//! Licence: LICENSE sha256 ")
        .to_owned();
    let rebuilt = lifts::header(
        "frankensim",
        s.origin_path,
        "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87",
        &licence,
        s.id,
        &s.ranges,
    );
    let head = first_lines(&target, 4);
    log.step(
        "header_rebuild",
        &repo().join(s.target_rel),
        "the target's first four lines equal the header rebuilt from the row (licence digest: L-08's, the same origin LICENSE at the same rev)",
        &format!("{head:?}"),
        head == rebuilt,
        None,
    );
}

/// The fixture steps for lift `id` (each planted copy changes only that lift).
fn fixture(log: &mut Log, id: &str, run: &Path, target_dir: &Path) {
    let all = specs();
    let o = origin_repo(&run.join("origin"), &all);
    let clean: Vec<Written> = all.iter().map(|s| written(s, &o.commit)).collect();
    let me = all.iter().position(|s| s.id == id).expect("spec");
    let s = &all[me];
    let tgt = |root: &Path| root.join(s.target_rel);

    // Clean: both replay; each golden runs once (exactly one test, passing).
    let root = run.join("clean");
    tree(&root, &clean, &o, remote_ref(&o));
    let (exit, out, err) = check_lifts(&root, &[], target_dir);
    let st = status_of(&out, id);
    log.step(
        "golden_once",
        &tgt(&root),
        &format!("clean fixture: exit 0; {id} verified, replayed, and its golden `{}` ran exactly once and passed", s.golden),
        &format!("exit {exit}; {st}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("verified") && st.contains(&format!("golden `{}` agree", s.golden)),
        Some(exit),
    );

    // Planted copies: each refuses 519 (exit 8) naming the lift.
    let mut planted: Vec<(String, Plant, &str)> = vec![
        (
            format!(
                "{}_planted_target_byte_refuses_519",
                id.to_lowercase().replace('-', "")
            ),
            Box::new(|w: &mut Written| {
                let at = w.target.len() / 2;
                w.target[at] ^= 0x01;
            }),
            "differs from the replayed origin",
        ),
        (
            format!(
                "{}_planted_patch_name_mismatch_refuses_519",
                id.to_lowercase().replace('-', "")
            ),
            Box::new(|w: &mut Written| {
                let wrong = sha256::hex(b"not this patch");
                w.patch_name = wrong.clone();
                w.row.files[0].edits = vec![wrong];
            }),
            "do not hash to its name",
        ),
        (
            format!(
                "{}_planted_header_edit_refuses_519",
                id.to_lowercase().replace('-', "")
            ),
            Box::new(|w: &mut Written| {
                let text = String::from_utf8_lossy(&w.target).replacen(
                    "//! Changes: registries/lifts.toml",
                    "//! Changes: registries/lifts.toml (edited)",
                    1,
                );
                w.target = text.into_bytes();
            }),
            "",
        ),
        (
            format!(
                "{}_origin_path_unresolved_refuses_519",
                id.to_lowercase().replace('-', "")
            ),
            Box::new(|w: &mut Written| {
                let short = w.row.files[0].path.trim_start_matches("crates/").to_owned();
                w.row.files[0].path = short;
            }),
            "does not resolve",
        ),
        (
            format!(
                "{}_golden_zero_match_refuses_519",
                id.to_lowercase().replace('-', "")
            ),
            Box::new(|w: &mut Written| {
                w.row.golden = "lift::golden::no_such_golden".into();
            }),
            "golden",
        ),
    ];
    if id == "L-01" {
        planted.push((
            "l01_planted_context_mismatch_refuses_519".into(),
            Box::new(|w: &mut Written| {
                w.patch = w.patch.replacen(
                    " use core::fmt;\n",
                    " use core::fmt; // changed context\n",
                    1,
                );
                w.patch_name = sha256::hex(w.patch.as_bytes());
                w.row.files[0].edits = vec![w.patch_name.clone()];
            }),
            "",
        ));
        planted.push((
            "l01_planted_identity_line_survives_refuses_519".into(),
            Box::new(|w: &mut Written| {
                // The identity hunk cut out: `pub mod identity;` (excluded line 29) survives the replay. The A/B
                // hunk still applies; its new side moves down by the one line now kept.
                let start = w
                    .patch
                    .find("@@ -26,7 +30,6 @@")
                    .expect("the identity hunk");
                let end = start
                    + 1
                    + w.patch[start + 1..]
                        .find("\n@@ ")
                        .expect("the A/B hunk follows")
                    + 1;
                w.patch.replace_range(start..end, "");
                w.patch = w
                    .patch
                    .replacen("@@ -639,126 +642,6 @@", "@@ -639,126 +643,6 @@", 1);
                w.patch_name = sha256::hex(w.patch.as_bytes());
                w.row.files[0].edits = vec![w.patch_name.clone()];
                let text = String::from_utf8_lossy(&w.target).into_owned();
                let mut lines: Vec<&str> = text.split('\n').collect();
                lines.insert(4 + 28, "pub mod identity;");
                w.target = lines.join("\n").into_bytes();
            }),
            "origin line 29 lies in an excluded range but survives the patches",
        ));
    } else {
        planted.push((
            "l03_planted_altered_blob_refuses_519".into(),
            Box::new(|w: &mut Written| {
                w.row.files[0].blob = lifts::full_id(&"0".repeat(40)).expect("blob");
            }),
            "an origin byte changed",
        ));
    }
    for (name, plant, needle) in planted {
        let root = run.join(&name);
        let mut lifts_w: Vec<Written> = all.iter().map(|s| written(s, &o.commit)).collect();
        plant(&mut lifts_w[me]);
        tree(&root, &lifts_w, &o, remote_ref(&o));
        let (exit, out, err) = check_lifts(&root, &[], target_dir);
        let line = err
            .lines()
            .find(|l| l.contains("FFOREST-REF-519") && l.contains(id))
            .unwrap_or("")
            .to_owned();
        log.step(
            &name,
            &tgt(&root),
            &format!(
                "exit 8; a check-lifts line FFOREST-REF-519 naming {id}{}",
                if needle.is_empty() {
                    String::new()
                } else {
                    format!(" ({needle})")
                }
            ),
            &format!(
                "exit {exit}; {}; {}",
                status_of(&out, id),
                if line.is_empty() {
                    err.trim().to_owned()
                } else {
                    line.clone()
                }
            ),
            exit == 8 && !line.is_empty() && line.contains(needle),
            Some(exit),
        );
    }

    // An Unverified pin replayed with --origin: candidate, never verified.
    let root = run.join("unverified");
    tree(&root, &clean, &o, Retrieval::Unverified);
    let (exit, out, err) = check_lifts(
        &root,
        &["--origin", o.work.to_str().expect("utf-8")],
        target_dir,
    );
    let st = status_of(&out, id);
    log.step(
        &format!("{}_unverified_pin_reports_candidate", id.to_lowercase().replace('-', "")),
        &tgt(&root),
        "Unverified FF-SIM-00 replayed with --origin: exit 0, status candidate (replayed, golden run), never verified",
        &format!("exit {exit}; {st}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("candidate") && st.contains("agree"),
        Some(exit),
    );
}

fn finish(log: &Log) {
    assert!(log.failed.is_empty(), "failed steps: {:?}", log.failed);
}

#[test]
fn lift_l01_e2e() {
    let mut log = Log {
        bead: "BD-440",
        failed: vec![],
    };
    let run = run_dir("l01");
    let target_dir = run.join("cargo-target");
    let s = specs().into_iter().find(|s| s.id == "L-01").expect("L-01");
    real_tree_steps(&mut log, &s, &target_dir);
    // L-08 agreement: the L-01 target and crates/xtask/src/blake3.rs differ only in line 3.
    let a = String::from_utf8_lossy(&read(&repo().join(s.target_rel))).into_owned();
    let b = String::from_utf8_lossy(&read(&repo().join("crates/xtask/src/blake3.rs"))).into_owned();
    let (la, lb): (Vec<&str>, Vec<&str>) = (a.split('\n').collect(), b.split('\n').collect());
    let differ: Vec<usize> = (0..la.len().max(lb.len()))
        .filter(|&i| la.get(i) != lb.get(i))
        .map(|i| i + 1)
        .collect();
    log.step(
        "l08_agreement",
        &repo().join(s.target_rel),
        "the L-01 target and crates/xtask/src/blake3.rs (L-08) differ only in line 3 (`//! Changes:`)",
        &format!(
            "differing lines {differ:?}; line 3: {:?} vs {:?}",
            la.get(2),
            lb.get(2)
        ),
        differ == [3],
        None,
    );
    fixture(&mut log, "L-01", &run, &target_dir);
    finish(&log);
    let _ = fs::remove_dir_all(&run);
}

#[test]
fn lift_l03_e2e() {
    let mut log = Log {
        bead: "BD-442",
        failed: vec![],
    };
    let run = run_dir("l03");
    let target_dir = run.join("cargo-target");
    let s = specs().into_iter().find(|s| s.id == "L-03").expect("L-03");
    real_tree_steps(&mut log, &s, &target_dir);
    fixture(&mut log, "L-03", &run, &target_dir);
    // The three Random123 known answers, run as the lifted inline test in the fixture's clean tree.
    let clean = run.join("clean");
    let out = Command::new(env!("CARGO"))
        .args([
            "test",
            "--locked",
            "--offline",
            "-p",
            CORE,
            "--manifest-path",
        ])
        .arg(clean.join("Cargo.toml"))
        .args([
            "--",
            "--exact",
            "lift::philox::tests::random123_known_answers",
            // The test prints its `philox-kat` NDJSON line; libtest captures a passing test's output without this.
            "--nocapture",
        ])
        .current_dir(&clean)
        .env("CARGO_TARGET_DIR", &target_dir)
        .output()
        .expect("cargo test");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let ran = text
        .lines()
        .filter(|l| l.starts_with("test result: ok. 1 passed"))
        .count();
    log.step(
        "kat_vectors",
        &clean.join("crates/fforest-core/src/lift/philox.rs"),
        "the lifted `random123_known_answers` (three Random123 philox4x32-10 vectors) runs once and passes",
        &format!(
            "exit {:?}; {}",
            out.status.code(),
            text.lines().filter(|l| l.starts_with("test ") || l.contains("philox-kat")).collect::<Vec<_>>().join(" | ")
        ),
        out.status.success() && ran == 1 && text.contains("philox-kat"),
        out.status.code(),
    );
    finish(&log);
    let _ = fs::remove_dir_all(&run);
}

// ----------------------------------------------------------------------------------------------- L-02 (BD-441)

/// L-02's files in row order: step name, origin path, target path.
const L02: [(&str, &str, &str); 5] = [
    (
        "det",
        "crates/fs-math/src/det.rs",
        "crates/fforest-core/src/lift/det.rs",
    ),
    (
        "det_extended",
        "crates/fs-math/src/det/extended.rs",
        "crates/fforest-core/src/lift/det/extended.rs",
    ),
    (
        "dd",
        "crates/fs-math/src/dd.rs",
        "crates/fforest-core/src/lift/dd.rs",
    ),
    (
        "eft",
        "crates/fs-math/src/eft.rs",
        "crates/fforest-core/src/lift/eft.rs",
    ),
    (
        "payne",
        "crates/fs-math/src/payne.rs",
        "crates/fforest-core/src/lift/payne.rs",
    ),
];
const L02_GOLDEN: &str = "lift::golden::l02_det_matches_origin";
const PIN: &str = "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87";

/// One L-02 file as the fixture uses it.
struct L02File {
    origin_path: &'static str,
    target_rel: &'static str,
    blob: String,
    /// The committed target with every registered patch applied in reverse, last first.
    origin: Vec<u8>,
    /// The registered patches after the header patch (the `crate::` path rewrites), used unchanged by the fixture.
    rewrites: Vec<String>,
}

/// `p` read backwards: its new side becomes the old one.
fn reversed(p: &lifts::Patch) -> lifts::Patch {
    let flip = |t: u8| match t {
        b'+' => b'-',
        b'-' => b'+',
        t => t,
    };
    lifts::Patch {
        old_path: p.new_path.clone(),
        new_path: p.old_path.clone(),
        hunks: p
            .hunks
            .iter()
            .map(|h| lifts::Hunk {
                old_start: h.new_start,
                old_len: h.new_len,
                new_start: h.old_start,
                new_len: h.old_len,
                lines: h.lines.iter().map(|(t, l)| (flip(*t), l.clone())).collect(),
            })
            .collect(),
    }
}

fn l02_files() -> Vec<L02File> {
    let row = real_row("L-02");
    assert_eq!(row.files.len(), L02.len());
    row.files
        .iter()
        .zip(L02)
        .map(|(f, (_, origin_path, target_rel))| {
            assert_eq!(f.path, origin_path, "row order");
            let patches: Vec<String> = f
                .edits
                .iter()
                .map(|e| {
                    String::from_utf8(read(&repo().join(PATCHES).join(format!("{e}.patch"))))
                        .expect("a UTF-8 patch")
                })
                .collect();
            let mut lines = lifts::origin_lines(&read(&repo().join(target_rel)));
            for p in patches.iter().rev() {
                let p = lifts::parse_patch(p.as_bytes()).expect("the registered patch parses");
                lines = lifts::apply(&lines, &reversed(&p)).expect("the registered patch undoes");
            }
            L02File {
                origin_path,
                target_rel,
                blob: xtask::pins::hex_id(&f.blob),
                origin: lines.into_iter().flat_map(|(l, _)| l).collect(),
                rewrites: patches[1..].to_vec(),
            }
        })
        .collect()
}

/// The L-02 fixture as written: its row, its patches (name, text) and its five targets (path, bytes).
struct L02Written {
    row: LiftRow,
    patches: Vec<(String, String)>,
    targets: Vec<(&'static str, Vec<u8>)>,
}

impl L02Written {
    fn patch_text(&self, file: usize, k: usize) -> String {
        let name = &self.row.files[file].edits[k];
        self.patches
            .iter()
            .find(|(n, _)| n == name)
            .expect("the patch")
            .1
            .clone()
    }

    /// Replace patch `k` of `file` by `text`, named `name` (its SHA-256 when none).
    fn set_patch(&mut self, file: usize, k: usize, text: String, name: Option<String>) {
        let old = self.row.files[file].edits[k].clone();
        let name = name.unwrap_or_else(|| sha256::hex(text.as_bytes()));
        let at = self
            .patches
            .iter()
            .position(|(n, _)| *n == old)
            .expect("the patch");
        self.patches[at] = (name.clone(), text);
        self.row.files[file].edits[k] = name;
    }
}

fn l02_written(files: &[L02File], commit: &str) -> L02Written {
    let (mut patches, mut targets, mut row_files) = (Vec::new(), Vec::new(), Vec::new());
    for f in files {
        let mut texts = vec![header_patch(
            "L-02",
            f.origin_path,
            f.target_rel,
            &f.origin,
            commit,
            &[],
        )];
        texts.extend(f.rewrites.iter().cloned());
        let bytes: Vec<Vec<u8>> = texts.iter().map(|t| t.clone().into_bytes()).collect();
        let (path, target) =
            lifts::replay(&f.origin, &bytes, &[]).expect("the fixture patches replay");
        assert_eq!(path, f.target_rel);
        let names: Vec<String> = texts.iter().map(|t| sha256::hex(t.as_bytes())).collect();
        row_files.push(LiftFile {
            path: f.origin_path.into(),
            blob: lifts::full_id(&f.blob).expect("blob"),
            edits: names.clone(),
            excluded_ranges: vec![],
        });
        patches.extend(names.into_iter().zip(texts));
        targets.push((f.target_rel, target));
    }
    L02Written {
        row: LiftRow {
            id: "L-02".into(),
            origin: "frankensim".into(),
            rev: lifts::full_id(commit).expect("rev"),
            target: format!("{CORE}::lift::det"),
            golden: L02_GOLDEN.into(),
            unlock: Milestone::M0,
            files: row_files,
        },
        patches,
        targets,
    }
}

fn l02_tree(root: &Path, w: &L02Written, o: &Origin, retrieval: Retrieval) {
    tree_parts(
        root,
        std::slice::from_ref(&w.row),
        &w.patches,
        &w.targets,
        o,
        retrieval,
    );
}

/// The first FFOREST-REF-519 line of `err` naming L-02 and holding every one of `needles`.
fn l02_refusal(err: &str, needles: &[String]) -> Option<String> {
    err.lines()
        .find(|l| {
            l.contains("FFOREST-REF-519")
                && l.contains("L-02")
                && needles.iter().all(|n| l.contains(n.as_str()))
        })
        .map(str::to_owned)
}

/// Real-tree steps: the row, the nine patch digests, check-lifts, and each file's rebuilt header.
fn l02_real_tree_steps(log: &mut Log, target_dir: &Path) {
    let row = real_row("L-02");
    let edits: Vec<usize> = row.files.iter().map(|f| f.edits.len()).collect();
    let ok = xtask::pins::hex_id(&row.rev) == PIN
        && row.unlock == Milestone::M0
        && row.target == format!("{CORE}::lift::det")
        && row.golden == L02_GOLDEN
        && row
            .files
            .iter()
            .map(|f| f.path.as_str())
            .eq(L02.iter().map(|(_, o, _)| *o))
        && row.files.iter().all(|f| f.excluded_ranges.is_empty())
        && edits == [2, 2, 2, 1, 2];
    log.step(
        "row_fields",
        &repo().join(REGISTRY),
        &format!("L-02 row: rev {PIN}, unlock M0, target {CORE}::lift::det, golden {L02_GOLDEN}, five files (det, det/extended, dd, eft, payne) with excluded [] and 2, 2, 2, 1, 2 patches"),
        &format!(
            "rev {}, unlock {:?}, target {}, golden {}, files {:?}",
            xtask::pins::hex_id(&row.rev),
            row.unlock,
            row.target,
            row.golden,
            row.files.iter().map(|f| (&f.path, &f.excluded_ranges, f.edits.len())).collect::<Vec<_>>()
        ),
        ok,
        None,
    );
    let mut bad = Vec::new();
    let mut patch_paths = Vec::new();
    for e in row.files.iter().flat_map(|f| &f.edits) {
        let p = repo().join(PATCHES).join(format!("{e}.patch"));
        if sha256::hex(&fs::read(&p).unwrap_or_default()) != *e {
            bad.push(e.clone());
        }
        patch_paths.push(p);
    }
    log.step_inputs(
        "patch_digests",
        &patch_paths,
        "each of the nine registered patch files' SHA-256 equals its name",
        &format!(
            "{} patches; not hashing to their names: {bad:?}",
            patch_paths.len()
        ),
        patch_paths.len() == 9 && bad.is_empty(),
        None,
    );
    let (exit, out, err) = check_lifts_real_tree(target_dir);
    let prefix = "[\"L-02/origin_generator\",";
    let gen_met = out
        .split(prefix)
        .nth(1)
        .is_some_and(|r| r.split(']').next().is_some_and(|x| x.ends_with("true")));
    let st = status_of(&out, "L-02");
    let mut inputs: Vec<PathBuf> = L02.iter().map(|(_, _, t)| repo().join(t)).collect();
    inputs.push(repo().join(REGISTRY));
    log.step_inputs(
        "check_lifts",
        &inputs,
        "`xtask check-lifts` on the real tree exits 0; L-02 `verified` (FF-SIM-00 fetched from FrankenSim's `main`, replayed, golden agrees); results row L-02/origin_generator met",
        &format!("exit {exit}; {st}; generator row met {gen_met}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("verified") && st.contains("agree") && gen_met,
        Some(exit),
    );
    let licence = first_lines(
        &String::from_utf8_lossy(&read(&repo().join("crates/xtask/src/blake3.rs"))),
        2,
    )[1]
    .trim_start_matches("//! Licence: LICENSE sha256 ")
    .to_owned();
    for (short, origin_path, target_rel) in L02 {
        let rebuilt = lifts::header("frankensim", origin_path, PIN, &licence, "L-02", &[]);
        let head = first_lines(&String::from_utf8_lossy(&read(&repo().join(target_rel))), 4);
        log.step(
            &format!("headers_rebuild_{short}"),
            &repo().join(target_rel),
            "the target's first four lines equal the header rebuilt from the row (licence digest: L-08's, the same origin LICENSE at the same rev)",
            &format!("{head:?}"),
            head == rebuilt,
            None,
        );
    }
}

/// The fixture steps: the clean replay and golden, the planted copies, an Unverified pin, the lifted inline tests.
fn l02_fixture(log: &mut Log, run: &Path, target_dir: &Path) {
    let files = l02_files();
    let refs: Vec<(&str, &[u8])> = files
        .iter()
        .map(|f| (f.origin_path, f.origin.as_slice()))
        .collect();
    let o = origin_repo_files(&run.join("origin"), &refs);
    let clean = l02_written(&files, &o.commit);

    let root = run.join("clean");
    l02_tree(&root, &clean, &o, remote_ref(&o));
    let (exit, out, err) = check_lifts(&root, &[], target_dir);
    let st = status_of(&out, "L-02");
    log.step_inputs(
        "golden_once",
        &L02.iter().map(|(_, _, t)| root.join(t)).collect::<Vec<_>>(),
        &format!("clean fixture: exit 0; L-02 verified, its five files replayed, and its golden `{L02_GOLDEN}` ran exactly once and passed"),
        &format!("exit {exit}; {st}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("verified") && st.contains(&format!("golden `{L02_GOLDEN}` agree")),
        Some(exit),
    );

    // (step, plant, the planted file relative to the fixture root, needles of the refusal line).
    type L02Plant = Box<dyn Fn(&mut L02Written)>;
    let mut planted: Vec<(String, L02Plant, &str, Vec<String>)> = Vec::new();
    for (k, (short, origin_path, _)) in L02.into_iter().enumerate() {
        planted.push((
            format!("l02_planted_altered_blob_{short}_refuses_519"),
            Box::new(move |w: &mut L02Written| {
                w.row.files[k].blob = lifts::full_id(&"0".repeat(40)).expect("blob");
            }),
            REGISTRY,
            vec![origin_path.into(), "an origin byte changed".into()],
        ));
    }
    planted.push((
        "l02_planted_payne_byte_refuses_519".into(),
        Box::new(|w: &mut L02Written| {
            let t = &mut w.targets[4].1;
            let at = t.len() / 2;
            t[at] ^= 0x01;
        }),
        L02[4].2,
        vec![L02[4].2.into(), "differs from the replayed origin".into()],
    ));
    planted.push((
        "l02_planted_patch_name_mismatch_refuses_519".into(),
        Box::new(|w: &mut L02Written| {
            let text = w.patch_text(0, 1);
            w.set_patch(0, 1, text, Some(sha256::hex(b"not this patch")));
        }),
        REGISTRY,
        vec![L02[0].1.into(), "do not hash to its name".into()],
    ));
    planted.push((
        "l02_planted_context_mismatch_refuses_519".into(),
        Box::new(|w: &mut L02Written| {
            let text = w.patch_text(0, 1);
            let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
            let k = lines
                .iter()
                .position(|l| l.starts_with(' '))
                .expect("a context line in det.rs's rewrite patch");
            lines[k].push_str(" // changed context");
            w.set_patch(0, 1, lines.join("\n"), None);
        }),
        REGISTRY,
        vec![L02[0].1.into(), "zero fuzz".into()],
    ));
    planted.push((
        "l02_planted_header_edit_refuses_519".into(),
        Box::new(|w: &mut L02Written| {
            let t = &mut w.targets[2].1;
            let text = String::from_utf8_lossy(t).replacen(
                "//! Changes: registries/lifts.toml",
                "//! Changes: registries/lifts.toml (edited)",
                1,
            );
            *t = text.into_bytes();
        }),
        L02[2].2,
        vec![L02[2].2.into(), "header line 3".into()],
    ));
    // A path change no patch declares: eft.rs has only its header patch, and its test module's `use super::*;`
    // becomes the equivalent `use crate::lift::eft::*;` (it still compiles; only the replay can tell).
    planted.push((
        "l02_undeclared_rewrite_refuses_519".into(),
        Box::new(|w: &mut L02Written| {
            let t = &mut w.targets[3].1;
            let text = String::from_utf8_lossy(t).into_owned();
            assert_eq!(text.matches("    use super::*;\n").count(), 1);
            *t = text
                .replacen("    use super::*;\n", "    use crate::lift::eft::*;\n", 1)
                .into_bytes();
        }),
        L02[3].2,
        vec![L02[3].2.into(), "differs from the replayed origin".into()],
    ));
    // The short label the bead names: `fs-math/src/det.rs`, not a repository-root path.
    planted.push((
        "l02_origin_path_unresolved_refuses_519".into(),
        Box::new(|w: &mut L02Written| {
            w.row.files[0].path = "fs-math/src/det.rs".into();
        }),
        REGISTRY,
        vec!["fs-math/src/det.rs".into(), "does not resolve".into()],
    ));
    for (name, plant, input, needles) in planted {
        let root = run.join(&name);
        let mut w = l02_written(&files, &o.commit);
        plant(&mut w);
        l02_tree(&root, &w, &o, remote_ref(&o));
        let (exit, out, err) = check_lifts(&root, &[], target_dir);
        let line = l02_refusal(&err, &needles);
        log.step(
            &name,
            &root.join(input),
            &format!("exit 8; a check-lifts line FFOREST-REF-519 naming L-02 and {needles:?}"),
            &format!(
                "exit {exit}; {}; {}",
                status_of(&out, "L-02"),
                line.clone().unwrap_or_else(|| err.trim().to_owned())
            ),
            exit == 8 && line.is_some(),
            Some(exit),
        );
    }

    let root = run.join("unverified");
    l02_tree(&root, &clean, &o, Retrieval::Unverified);
    let (exit, out, err) = check_lifts(
        &root,
        &["--origin", o.work.to_str().expect("utf-8")],
        target_dir,
    );
    let st = status_of(&out, "L-02");
    log.step(
        "l02_unverified_pin_reports_candidate",
        &root.join(L02[0].2),
        "Unverified FF-SIM-00 replayed with --origin: exit 0, status candidate (replayed, golden run), never verified",
        &format!("exit {exit}; {st}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("candidate") && st.contains("agree"),
        Some(exit),
    );

    // The lifted inline tests of eft.rs (3), dd.rs (5) and det/extended.rs (3), run in the clean fixture's replayed
    // targets.
    let clean_root = run.join("clean");
    let out = Command::new(env!("CARGO"))
        .args([
            "test",
            "--locked",
            "--offline",
            "-p",
            CORE,
            "--lib",
            "--manifest-path",
        ])
        .arg(clean_root.join("Cargo.toml"))
        .args([
            "--",
            "lift::eft::tests::",
            "lift::dd::tests::",
            "lift::det::extended::tests::",
        ])
        .current_dir(&clean_root)
        .env("CARGO_TARGET_DIR", target_dir)
        .output()
        .expect("cargo test");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let ok_lines: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("test lift::") && l.ends_with(" ... ok"))
        .collect();
    let per = |m: &str| {
        ok_lines
            .iter()
            .filter(|l| l.starts_with(&format!("test lift::{m}::tests::")))
            .count()
    };
    let counts = (per("eft"), per("dd"), per("det::extended"));
    log.step(
        "l02_inline_tests",
        &clean_root.join("crates/fforest-core/src/lift/dd.rs"),
        "the lifted inline tests pass in the replayed targets: eft.rs 3, dd.rs 5, det/extended.rs 3 (11 in all, none failed)",
        &format!(
            "exit {:?}; passed (eft, dd, det::extended) = {counts:?}; {}",
            out.status.code(),
            text.lines()
                .filter(|l| l.starts_with("test result:"))
                .collect::<Vec<_>>()
                .join(" | ")
        ),
        out.status.success() && counts == (3, 5, 3) && text.contains("test result: ok. 11 passed"),
        out.status.code(),
    );
}

#[test]
fn lift_l02_e2e() {
    let mut log = Log {
        bead: "BD-441",
        failed: vec![],
    };
    let run = run_dir("l02");
    let target_dir = run.join("cargo-target");
    l02_real_tree_steps(&mut log, &target_dir);
    l02_fixture(&mut log, &run, &target_dir);
    finish(&log);
    let _ = fs::remove_dir_all(&run);
}

// ----------------------------------------------------------------------------------------------- L-04 (BD-443)

/// L-04's files in row order: step name, origin path, target path.
const L04: [(&str, &str, &str); 3] = [
    (
        "lib",
        "crates/fs-eproc/src/lib.rs",
        "crates/fforest-verify/src/monitors/eproc.rs",
    ),
    (
        "bernoulli",
        "crates/fs-eproc/src/bernoulli.rs",
        "crates/fforest-verify/src/monitors/eproc/bernoulli.rs",
    ),
    (
        "hardening",
        "crates/fs-eproc/src/hardening.rs",
        "crates/fforest-verify/src/monitors/eproc/hardening.rs",
    ),
];
const L04_GOLDEN: &str = "monitors::eproc_golden::l04_paths_match_origin";
const VERIFY: &str = "fforest-verify";
const VERIFY_DIR: &str = "crates/fforest-verify";
/// lib.rs's excluded range: the inline `#[cfg(test)]` module.
const L04_EXCLUDED: (u32, u32) = (506, 842);

/// One L-04 file as the fixture uses it (the L-02 shape plus its excluded ranges).
struct L04File {
    origin_path: &'static str,
    target_rel: &'static str,
    blob: String,
    ranges: Vec<(u32, u32)>,
    /// The committed target with every registered patch applied in reverse, last first.
    origin: Vec<u8>,
    /// The registered patches after the header patch, used unchanged by the fixture.
    rewrites: Vec<String>,
}

fn l04_files() -> Vec<L04File> {
    let row = real_row("L-04");
    assert_eq!(row.files.len(), L04.len());
    row.files
        .iter()
        .zip(L04)
        .map(|(f, (_, origin_path, target_rel))| {
            assert_eq!(f.path, origin_path, "row order");
            let patches: Vec<String> = f
                .edits
                .iter()
                .map(|e| {
                    String::from_utf8(read(&repo().join(PATCHES).join(format!("{e}.patch"))))
                        .expect("a UTF-8 patch")
                })
                .collect();
            let mut lines = lifts::origin_lines(&read(&repo().join(target_rel)));
            for p in patches.iter().rev() {
                let p = lifts::parse_patch(p.as_bytes()).expect("the registered patch parses");
                lines = lifts::apply(&lines, &reversed(&p)).expect("the registered patch undoes");
            }
            L04File {
                origin_path,
                target_rel,
                blob: xtask::pins::hex_id(&f.blob),
                ranges: f.excluded_ranges.clone(),
                origin: lines.into_iter().flat_map(|(l, _)| l).collect(),
                rewrites: patches[1..].to_vec(),
            }
        })
        .collect()
}

/// The L-04 fixture as written: its row, patches (name, text), targets (path, bytes) and the origins they replay.
struct L04Written {
    row: LiftRow,
    patches: Vec<(String, String)>,
    targets: Vec<(&'static str, Vec<u8>)>,
    origins: Vec<Vec<u8>>,
}

impl L04Written {
    fn patch_text(&self, file: usize, k: usize) -> String {
        let name = &self.row.files[file].edits[k];
        self.patches
            .iter()
            .find(|(n, _)| n == name)
            .expect("the patch")
            .1
            .clone()
    }

    /// Replace patch `k` of `file` by `text` (named by its SHA-256), and the target by that file's patches replayed
    /// with no excluded-range check: the target is what the patches make, whatever the row declares.
    fn set_patch_and_target(&mut self, file: usize, k: usize, text: String) {
        let old = self.row.files[file].edits[k].clone();
        let name = sha256::hex(text.as_bytes());
        let at = self
            .patches
            .iter()
            .position(|(n, _)| *n == old)
            .expect("the patch");
        self.patches[at] = (name.clone(), text);
        self.row.files[file].edits[k] = name;
        let texts: Vec<Vec<u8>> = (0..self.row.files[file].edits.len())
            .map(|j| self.patch_text(file, j).into_bytes())
            .collect();
        let (_, target) =
            lifts::replay(&self.origins[file], &texts, &[]).expect("the planted patches replay");
        self.targets[file].1 = target;
    }
}

fn l04_written(files: &[L04File], commit: &str) -> L04Written {
    let (mut patches, mut targets, mut row_files) = (Vec::new(), Vec::new(), Vec::new());
    for f in files {
        let mut texts = vec![header_patch(
            "L-04",
            f.origin_path,
            f.target_rel,
            &f.origin,
            commit,
            &f.ranges,
        )];
        texts.extend(f.rewrites.iter().cloned());
        let bytes: Vec<Vec<u8>> = texts.iter().map(|t| t.clone().into_bytes()).collect();
        let (path, target) =
            lifts::replay(&f.origin, &bytes, &f.ranges).expect("the fixture patches replay");
        assert_eq!(path, f.target_rel);
        let names: Vec<String> = texts.iter().map(|t| sha256::hex(t.as_bytes())).collect();
        row_files.push(LiftFile {
            path: f.origin_path.into(),
            blob: lifts::full_id(&f.blob).expect("blob"),
            edits: names.clone(),
            excluded_ranges: f.ranges.clone(),
        });
        patches.extend(names.into_iter().zip(texts));
        targets.push((f.target_rel, target));
    }
    L04Written {
        row: LiftRow {
            id: "L-04".into(),
            origin: "frankensim".into(),
            rev: lifts::full_id(commit).expect("rev"),
            target: format!("{VERIFY}::monitors::eproc"),
            golden: L04_GOLDEN.into(),
            unlock: Milestone::M0,
            files: row_files,
        },
        patches,
        targets,
        origins: files.iter().map(|f| f.origin.clone()).collect(),
    }
}

/// A two-member fixture workspace: fforest-verify (its lifted targets then overwritten by the fixture's) beside the
/// fforest-core copy `tree_parts` writes.
fn l04_tree(root: &Path, w: &L04Written, o: &Origin, retrieval: Retrieval) {
    for rel in planted::files_under(&repo().join(VERIFY_DIR)) {
        write(
            &root.join(VERIFY_DIR).join(&rel),
            read(&repo().join(VERIFY_DIR).join(&rel)),
        );
    }
    tree_parts(
        root,
        std::slice::from_ref(&w.row),
        &w.patches,
        &w.targets,
        o,
        retrieval,
    );
    write(
        &root.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"3\"\nmembers = [\"{CORE_DIR}\", \"{VERIFY_DIR}\"]\n\n[workspace.package]\nedition = \"2024\"\nversion = \"0.0.0\"\npublish = false\n"
        ),
    );
    write(
        &root.join("Cargo.lock"),
        format!(
            "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"{CORE}\"\nversion = \"0.0.0\"\n\n[[package]]\nname = \"{VERIFY}\"\nversion = \"0.0.0\"\ndependencies = [\n \"{CORE}\",\n]\n"
        ),
    );
}

/// The first FFOREST-REF-519 line of `err` naming L-04 and holding every one of `needles`.
fn l04_refusal(err: &str, needles: &[String]) -> Option<String> {
    err.lines()
        .find(|l| {
            l.contains("FFOREST-REF-519")
                && l.contains("L-04")
                && needles.iter().all(|n| l.contains(n.as_str()))
        })
        .map(str::to_owned)
}

/// Real-tree steps: the row, the seven patch digests, check-lifts, each file's rebuilt header, the excluded lines'
/// absence and the dependency graph.
fn l04_real_tree_steps(log: &mut Log, target_dir: &Path) {
    let row = real_row("L-04");
    let edits: Vec<usize> = row.files.iter().map(|f| f.edits.len()).collect();
    let ranges: Vec<Vec<(u32, u32)>> = row
        .files
        .iter()
        .map(|f| f.excluded_ranges.clone())
        .collect();
    let ok = xtask::pins::hex_id(&row.rev) == PIN
        && row.unlock == Milestone::M0
        && row.target == format!("{VERIFY}::monitors::eproc")
        && row.golden == L04_GOLDEN
        && row
            .files
            .iter()
            .map(|f| f.path.as_str())
            .eq(L04.iter().map(|(_, o, _)| *o))
        && ranges == [vec![L04_EXCLUDED], vec![], vec![]]
        && edits == [3, 2, 2];
    log.step(
        "row_fields",
        &repo().join(REGISTRY),
        &format!("L-04 row: rev {PIN}, unlock M0, target {VERIFY}::monitors::eproc, golden {L04_GOLDEN}, three files (lib.rs excluded 506–842; bernoulli.rs, hardening.rs none) with 3, 2, 2 patches"),
        &format!(
            "rev {}, unlock {:?}, target {}, golden {}, files {:?}",
            xtask::pins::hex_id(&row.rev),
            row.unlock,
            row.target,
            row.golden,
            row.files.iter().map(|f| (&f.path, &f.excluded_ranges, f.edits.len())).collect::<Vec<_>>()
        ),
        ok,
        None,
    );
    let mut bad = Vec::new();
    let mut patch_paths = Vec::new();
    for e in row.files.iter().flat_map(|f| &f.edits) {
        let p = repo().join(PATCHES).join(format!("{e}.patch"));
        if sha256::hex(&fs::read(&p).unwrap_or_default()) != *e {
            bad.push(e.clone());
        }
        patch_paths.push(p);
    }
    log.step_inputs(
        "patch_digests",
        &patch_paths,
        "each of the seven registered patch files' SHA-256 equals its name",
        &format!(
            "{} patches; not hashing to their names: {bad:?}",
            patch_paths.len()
        ),
        patch_paths.len() == 7 && bad.is_empty(),
        None,
    );
    let (exit, out, err) = check_lifts_real_tree(target_dir);
    let prefix = "[\"L-04/origin_generator\",";
    let gen_met = out
        .split(prefix)
        .nth(1)
        .is_some_and(|r| r.split(']').next().is_some_and(|x| x.ends_with("true")));
    let st = status_of(&out, "L-04");
    let mut inputs: Vec<PathBuf> = L04.iter().map(|(_, _, t)| repo().join(t)).collect();
    inputs.push(repo().join(REGISTRY));
    log.step_inputs(
        "check_lifts",
        &inputs,
        "`xtask check-lifts` on the real tree exits 0; L-04 `verified` (FF-SIM-00 fetched from FrankenSim's `main`, replayed, golden agrees); results row L-04/origin_generator met",
        &format!("exit {exit}; {st}; generator row met {gen_met}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("verified") && st.contains("agree") && gen_met,
        Some(exit),
    );
    let licence = first_lines(
        &String::from_utf8_lossy(&read(&repo().join("crates/xtask/src/blake3.rs"))),
        2,
    )[1]
    .trim_start_matches("//! Licence: LICENSE sha256 ")
    .to_owned();
    for ((short, origin_path, target_rel), r) in L04.into_iter().zip(&ranges) {
        let rebuilt = lifts::header("frankensim", origin_path, PIN, &licence, "L-04", r);
        let head = first_lines(&String::from_utf8_lossy(&read(&repo().join(target_rel))), 4);
        log.step(
            &format!("headers_rebuild_{short}"),
            &repo().join(target_rel),
            "the target's first four lines equal the header rebuilt from the row (lib.rs: `Excluded: 506–842`; licence digest: L-08's, the same origin LICENSE at the same rev)",
            &format!("{head:?}"),
            head == rebuilt,
            None,
        );
    }
    // The excluded lines are absent: the lib.rs target is the header and origin lines 1–505 (line 32 rewritten to
    // L-02's `det`), nothing after; the origin is rebuilt by undoing the registered patches, so it is the pinned blob
    // (the xtask unit test l04_replays_to_the_real_targets checks its SHA-1).
    let lib = &l04_files()[0];
    let origin: Vec<&[u8]> = lib.origin.split_inclusive(|&b| b == b'\n').collect();
    let target_bytes = read(&repo().join(L04[0].2));
    let target: Vec<&[u8]> = target_bytes.split_inclusive(|&b| b == b'\n').collect();
    let kept = target.len() == 4 + 505
        && origin.len() == 842
        && (1..=505).all(|n| {
            let (o, t) = (origin[n - 1], target[n + 3]);
            if n == 32 {
                o == b"use fs_math::det;\n" && t == b"use fforest_core::lift::det;\n"
            } else {
                o == t
            }
        });
    // Distinctive: an excluded line no kept line (1–505) repeats, such as `use fs_rand::StreamKey;`.
    let kept_lines: std::collections::BTreeSet<&[u8]> = origin.iter().take(505).copied().collect();
    let distinctive: Vec<&[u8]> = origin
        .iter()
        .skip(505)
        .copied()
        .filter(|l| !kept_lines.contains(l))
        .collect();
    let survivors = distinctive.iter().filter(|l| target.contains(l)).count();
    log.step(
        "excluded_absent",
        &repo().join(L04[0].2),
        "lib.rs target = header + origin lines 1–505 (line 32 → `use fforest_core::lift::det;`), nothing after; none of the excluded lines 506–842 that no kept line repeats appears in it",
        &format!(
            "target {} lines, origin {} lines, prefix kept {kept}; distinctive excluded lines {}, present {survivors}",
            target.len(),
            origin.len(),
            distinctive.len()
        ),
        kept && distinctive.len() > 100 && survivors == 0,
        None,
    );
    let out = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--offline",
            "--manifest-path",
        ])
        .arg(repo().join("Cargo.toml"))
        .current_dir(repo())
        .output()
        .expect("cargo metadata");
    let meta = String::from_utf8_lossy(&out.stdout);
    // Package names only. In format-version 1 a package object opens `{"name":"<package>","version":"`; target and
    // dependency objects carry a `"name"` too, and asupersync's test targets (`fs_copy`, `fs_uring`, …) are not
    // FrankenSim packages. fforest-verify is found by the same scan, so a scan that matched nothing fails the step.
    let packages: Vec<&str> = meta
        .split("{\"name\":\"")
        .skip(1)
        .filter_map(|s| s.split_once("\",\"version\":\"").map(|(n, _)| n))
        .filter(|n| !n.contains('"'))
        .collect();
    let verify_listed = packages.contains(&"fforest-verify");
    let fs_crates: Vec<&str> = packages
        .iter()
        .copied()
        .filter(|n| n.starts_with("fs-") || n.starts_with("fs_"))
        .collect();
    log.step(
        "graph_no_fs_crates",
        &repo().join("Cargo.lock"),
        "`cargo metadata --locked --offline` of the workspace lists fforest-verify and no `fs-*` (FrankenSim) package",
        &format!(
            "exit {:?}; {} packages; fforest-verify listed {verify_listed}; fs-* packages {fs_crates:?}",
            out.status.code(),
            packages.len()
        ),
        out.status.success() && verify_listed && fs_crates.is_empty(),
        out.status.code(),
    );
}

/// The fixture steps: the clean replay and golden, the planted copies, an Unverified pin, the lifted inline test.
fn l04_fixture(log: &mut Log, run: &Path, target_dir: &Path) {
    let files = l04_files();
    let refs: Vec<(&str, &[u8])> = files
        .iter()
        .map(|f| (f.origin_path, f.origin.as_slice()))
        .collect();
    let o = origin_repo_files(&run.join("origin"), &refs);
    let clean = l04_written(&files, &o.commit);

    let root = run.join("clean");
    l04_tree(&root, &clean, &o, remote_ref(&o));
    let (exit, out, err) = check_lifts(&root, &[], target_dir);
    let st = status_of(&out, "L-04");
    log.step_inputs(
        "golden_once",
        &L04.iter().map(|(_, _, t)| root.join(t)).collect::<Vec<_>>(),
        &format!("clean fixture: exit 0; L-04 verified, its three files replayed (lib.rs under its excluded range), and its golden `{L04_GOLDEN}` ran exactly once and passed"),
        &format!("exit {exit}; {st}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("verified") && st.contains(&format!("golden `{L04_GOLDEN}` agree")),
        Some(exit),
    );

    // (step, plant, the planted file relative to the fixture root, needles of the refusal line).
    type L04Plant = Box<dyn Fn(&mut L04Written)>;
    let mut planted: Vec<(String, L04Plant, &str, Vec<String>)> = Vec::new();
    // lib.rs's removal patch keeps its first line (`#[cfg(test)]`, origin line 506) as context: the target holds it,
    // and the row still excludes 506–842.
    planted.push((
        "l04_planted_excluded_line_survives_refuses_519".into(),
        Box::new(|w: &mut L04Written| {
            let text = w.patch_text(0, 2);
            let (head, body) = text.split_once("\n@@ ").expect("a hunk");
            let (range, rest) = body.split_once(" @@\n").expect("a hunk header");
            let (old, new) = range.split_once(" +").expect("old and new ranges");
            let (start, len) = new.split_once(',').expect("a new range with a length");
            let len: usize = len.parse().expect("a length");
            assert_eq!(rest.matches("\n-#[cfg(test)]\n").count(), 1);
            let rest = rest.replacen("\n-#[cfg(test)]\n", "\n #[cfg(test)]\n", 1);
            w.set_patch_and_target(
                0,
                2,
                format!("{head}\n@@ {old} +{start},{} @@\n{rest}", len + 1),
            );
        }),
        L04[0].2,
        vec![
            L04[0].1.into(),
            "origin line 506 lies in an excluded range but survives".into(),
        ],
    ));
    // A path change no patch declares: bernoulli.rs's kept test module's `use super::*;` becomes the equivalent
    // `use crate::monitors::eproc::bernoulli::*;` (it still compiles; only the replay can tell).
    planted.push((
        "l04_planted_undeclared_rewrite_refuses_519".into(),
        Box::new(|w: &mut L04Written| {
            let t = &mut w.targets[1].1;
            let text = String::from_utf8_lossy(t).into_owned();
            assert_eq!(text.matches("    use super::*;\n").count(), 1);
            *t = text
                .replacen(
                    "    use super::*;\n",
                    "    use crate::monitors::eproc::bernoulli::*;\n",
                    1,
                )
                .into_bytes();
        }),
        L04[1].2,
        vec![L04[1].2.into(), "differs from the replayed origin".into()],
    ));
    planted.push((
        "l04_planted_hardening_byte_refuses_519".into(),
        Box::new(|w: &mut L04Written| {
            let t = &mut w.targets[2].1;
            let at = t.len() / 2;
            t[at] ^= 0x01;
        }),
        L04[2].2,
        vec![L04[2].2.into(), "differs from the replayed origin".into()],
    ));
    for (k, (short, origin_path, _)) in L04.into_iter().enumerate() {
        planted.push((
            format!("l04_planted_altered_blob_{short}_refuses_519"),
            Box::new(move |w: &mut L04Written| {
                w.row.files[k].blob = lifts::full_id(&"0".repeat(40)).expect("blob");
            }),
            REGISTRY,
            vec![origin_path.into(), "an origin byte changed".into()],
        ));
    }
    // The header's `Excluded:` line is rebuilt from the row: claiming `none` on lib.rs refuses.
    planted.push((
        "l04_planted_header_edit_refuses_519".into(),
        Box::new(|w: &mut L04Written| {
            let t = &mut w.targets[0].1;
            let text = String::from_utf8_lossy(t).replacen(
                "//! Excluded: 506–842\n",
                "//! Excluded: none\n",
                1,
            );
            *t = text.into_bytes();
        }),
        L04[0].2,
        vec![L04[0].2.into(), "header line 4".into()],
    ));
    // The §31.7 short label `fs-eproc/src/lib.rs`, not the repository-root path.
    planted.push((
        "l04_origin_path_unresolved_refuses_519".into(),
        Box::new(|w: &mut L04Written| {
            w.row.files[0].path = "fs-eproc/src/lib.rs".into();
        }),
        REGISTRY,
        vec!["fs-eproc/src/lib.rs".into(), "does not resolve".into()],
    ));
    for (name, plant, input, needles) in planted {
        let root = run.join(&name);
        let mut w = l04_written(&files, &o.commit);
        plant(&mut w);
        l04_tree(&root, &w, &o, remote_ref(&o));
        let (exit, out, err) = check_lifts(&root, &[], target_dir);
        let line = l04_refusal(&err, &needles);
        log.step(
            &name,
            &root.join(input),
            &format!("exit 8; a check-lifts line FFOREST-REF-519 naming L-04 and {needles:?}"),
            &format!(
                "exit {exit}; {}; {}",
                status_of(&out, "L-04"),
                line.clone().unwrap_or_else(|| err.trim().to_owned())
            ),
            exit == 8 && line.is_some(),
            Some(exit),
        );
    }

    let root = run.join("unverified");
    l04_tree(&root, &clean, &o, Retrieval::Unverified);
    let (exit, out, err) = check_lifts(
        &root,
        &["--origin", o.work.to_str().expect("utf-8")],
        target_dir,
    );
    let st = status_of(&out, "L-04");
    log.step(
        "l04_unverified_pin_reports_candidate",
        &root.join(L04[0].2),
        "Unverified FF-SIM-00 replayed with --origin: exit 0, status candidate (replayed, golden run), never verified",
        &format!("exit {exit}; {st}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("candidate") && st.contains("agree"),
        Some(exit),
    );

    // bernoulli.rs's lifted inline test, run in the clean fixture's replayed target.
    let clean_root = run.join("clean");
    let out = Command::new(env!("CARGO"))
        .args([
            "test",
            "--locked",
            "--offline",
            "-p",
            VERIFY,
            "--lib",
            "--manifest-path",
        ])
        .arg(clean_root.join("Cargo.toml"))
        .args(["--", "monitors::eproc::bernoulli::tests::"])
        .current_dir(&clean_root)
        .env("CARGO_TARGET_DIR", target_dir)
        .output()
        .expect("cargo test");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    log.step(
        "l04_inline_tests",
        &clean_root.join(L04[1].2),
        "the lifted bernoulli.rs inline test (numerical_envelope_refuses_without_mutating_the_checkpoint) passes in the replayed target",
        &format!(
            "exit {:?}; {}",
            out.status.code(),
            text.lines()
                .filter(|l| l.starts_with("test ") && l.contains("bernoulli"))
                .chain(text.lines().filter(|l| l.starts_with("test result:")))
                .collect::<Vec<_>>()
                .join(" | ")
        ),
        out.status.success()
            && text.contains("test monitors::eproc::bernoulli::tests::numerical_envelope_refuses_without_mutating_the_checkpoint ... ok")
            && text.contains("test result: ok. 1 passed"),
        out.status.code(),
    );
}

#[test]
fn lift_l04_e2e() {
    let mut log = Log {
        bead: "BD-443",
        failed: vec![],
    };
    let run = run_dir("l04");
    let target_dir = run.join("cargo-target");
    l04_real_tree_steps(&mut log, &target_dir);
    l04_fixture(&mut log, &run, &target_dir);
    finish(&log);
    let _ = fs::remove_dir_all(&run);
}

// ----------------------------------------------------------------------------------------------- L-06 (BD-445)

const L06_ORIGIN: &str = "crates/fs-rand/src/qmc.rs";
const L06_TARGET: &str = "crates/fforest-core/src/lift/qmc.rs";
const L06_GOLDEN: &str = "lift::golden::l06_sobol_matches_origin";
const L06_EXCLUDED: [(u32, u32); 3] = [(1, 29), (32, 46), (218, 972)];
/// The kept origin lines: `MAX_SOBOL_DIM` (30–31) and `JOE_KUO` through `owen_scramble` (47–217).
const L06_KEPT: [(u32, u32); 2] = [(30, 31), (47, 217)];
/// The re-key: the `StreamKey` construction (origin lines 200–204) goes and the draw (line 212) is rewritten.
const L06_STREAM_KEY: (usize, usize) = (200, 204);
const L06_DRAW: usize = 212;
const L06_REKEYED: &str = "        let flip = crate::lift::philox::philox4x32_10([idx as u32, (idx >> 32) as u32, dim, 0x0E11], [seed as u32, (seed >> 32) as u32])[0] & 1;\n";
/// The origin's import (lines 24–28), excluded.
const L06_IMPORT: [&str; 5] = [
    "use crate::{\n",
    "    Stream, StreamKey,\n",
    "    cbc::{CbcAdmissionError, CbcBudget, CbcProblem},\n",
    "    cbc_exec::{CbcControl, CbcExecError, CbcExecutor, CbcRunStatus, CbcTileShape},\n",
    "};\n",
];
/// The fforest-core unit tests named `lift::golden::l06_*`.
const L06_CORE_TESTS: usize = 17;

/// L-06's one file as the fixture uses it: the pinned blob id, the origin rebuilt by undoing both registered patches
/// (last first), and the registered patches (header and exclusions; the Owen re-key).
struct L06File {
    blob: String,
    origin: Vec<u8>,
    patches: Vec<String>,
}

fn l06_file() -> L06File {
    let row = real_row("L-06");
    let f = &row.files[0];
    let patches: Vec<String> = f
        .edits
        .iter()
        .map(|e| {
            String::from_utf8(read(&repo().join(PATCHES).join(format!("{e}.patch"))))
                .expect("a UTF-8 patch")
        })
        .collect();
    let mut lines = lifts::origin_lines(&read(&repo().join(L06_TARGET)));
    for p in patches.iter().rev() {
        let p = lifts::parse_patch(p.as_bytes()).expect("the registered patch parses");
        lines = lifts::apply(&lines, &reversed(&p)).expect("the registered patch undoes");
    }
    L06File {
        blob: xtask::pins::hex_id(&f.blob),
        origin: lines.into_iter().flat_map(|(l, _)| l).collect(),
        patches,
    }
}

/// The L-06 fixture as written: its row, patch texts in edit order, target and the origin they replay.
struct L06Written {
    row: LiftRow,
    patches: Vec<String>,
    target: Vec<u8>,
    origin: Vec<u8>,
}

impl L06Written {
    fn named(&self) -> Vec<(String, String)> {
        self.patches
            .iter()
            .map(|t| (sha256::hex(t.as_bytes()), t.clone()))
            .collect()
    }

    /// Replace the patches by `texts` (each named by its SHA-256) and the target by their replay with no
    /// excluded-range check: the target is what the patches make, whatever the row declares.
    fn set_patches_and_target(&mut self, texts: Vec<String>) {
        self.row.files[0].edits = texts.iter().map(|t| sha256::hex(t.as_bytes())).collect();
        let bytes: Vec<Vec<u8>> = texts.iter().map(|t| t.clone().into_bytes()).collect();
        self.target = lifts::replay(&self.origin, &bytes, &[])
            .expect("the planted patches replay")
            .1;
        self.patches = texts;
    }
}

/// The registered header-and-exclusion patch with its four header lines rebuilt for a fixture origin at `commit`.
fn l06_fixture_first_patch(registered: &str, commit: &str) -> String {
    let real = first_lines(&String::from_utf8_lossy(&read(&repo().join(L06_TARGET))), 4);
    let fixture = lifts::header(
        "frankensim",
        L06_ORIGIN,
        commit,
        &sha256::hex(LICENSE),
        "L-06",
        &L06_EXCLUDED,
    );
    let mut text = registered.to_owned();
    for (r, f) in real.iter().zip(&fixture) {
        let (from, to) = (format!("\n+{r}\n"), format!("\n+{f}\n"));
        assert_eq!(text.matches(&from).count(), 1, "{r}");
        text = text.replacen(&from, &to, 1);
    }
    text
}

fn l06_written(f: &L06File, commit: &str) -> L06Written {
    let texts = vec![
        l06_fixture_first_patch(&f.patches[0], commit),
        f.patches[1].clone(),
    ];
    let bytes: Vec<Vec<u8>> = texts.iter().map(|t| t.clone().into_bytes()).collect();
    let (path, target) =
        lifts::replay(&f.origin, &bytes, &L06_EXCLUDED).expect("the fixture patches replay");
    assert_eq!(path, L06_TARGET);
    L06Written {
        row: LiftRow {
            id: "L-06".into(),
            origin: "frankensim".into(),
            rev: lifts::full_id(commit).expect("rev"),
            target: format!("{CORE}::lift::qmc"),
            golden: L06_GOLDEN.into(),
            unlock: Milestone::M0,
            files: vec![LiftFile {
                path: L06_ORIGIN.into(),
                blob: lifts::full_id(&f.blob).expect("blob"),
                edits: texts.iter().map(|t| sha256::hex(t.as_bytes())).collect(),
                excluded_ranges: L06_EXCLUDED.to_vec(),
            }],
        },
        patches: texts,
        target,
        origin: f.origin.clone(),
    }
}

fn l06_tree(root: &Path, w: &L06Written, o: &Origin, retrieval: Retrieval) {
    tree_parts(
        root,
        std::slice::from_ref(&w.row),
        &w.named(),
        &[(L06_TARGET, w.target.clone())],
        o,
        retrieval,
    );
}

/// The first FFOREST-REF-519 line of `err` naming L-06 and holding every one of `needles`.
fn l06_refusal(err: &str, needles: &[&str]) -> Option<String> {
    err.lines()
        .find(|l| {
            l.contains("FFOREST-REF-519")
                && l.contains("L-06")
                && needles.iter().all(|n| l.contains(n))
        })
        .map(str::to_owned)
}

/// `text` with every hunk header `@@ -a,b +c,d @@` replaced by `f(k, [a, b, c, d])`, k counting the hunks.
fn l06_hunk_headers(text: &str, f: impl Fn(usize, [usize; 4]) -> [usize; 4]) -> String {
    let mut out = String::new();
    let mut k = 0;
    for line in text.split_inclusive('\n') {
        let Some(rest) = line.strip_prefix("@@ -") else {
            out.push_str(line);
            continue;
        };
        let (ranges, tail) = rest.split_once(" @@").expect("a hunk header");
        let (old, new) = ranges.split_once(" +").expect("old and new ranges");
        let pair = |r: &str| -> [usize; 2] {
            let (s, l) = r.split_once(',').expect("start,len");
            [s.parse().expect("a start"), l.parse().expect("a length")]
        };
        let ([a, b], [c, d]) = (pair(old), pair(new));
        let [a, b, c, d] = f(k, [a, b, c, d]);
        out.push_str(&format!("@@ -{a},{b} +{c},{d} @@{tail}"));
        k += 1;
    }
    out
}

/// A step's marker line (`<marker> {...}`) wherever libtest's own output put it on its line.
fn l06_marker(text: &str, marker: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.find(marker).map(|i| l[i..].to_owned()))
        .collect()
}

/// Real-tree steps: the row, both patch digests, the kept and excluded lines at the pin, check-lifts, the header.
fn l06_real_tree_steps(log: &mut Log, target_dir: &Path) {
    let row = real_row("L-06");
    let ok = xtask::pins::hex_id(&row.rev) == PIN
        && row.unlock == Milestone::M0
        && row.target == format!("{CORE}::lift::qmc")
        && row.golden == L06_GOLDEN
        && row.files.len() == 1
        && row.files[0].path == L06_ORIGIN
        && row.files[0].excluded_ranges == L06_EXCLUDED
        && row.files[0].edits.len() == 2;
    log.step(
        "row_fields",
        &repo().join(REGISTRY),
        &format!("L-06 row: rev {PIN}, unlock M0, target {CORE}::lift::qmc, golden {L06_GOLDEN}, one file {L06_ORIGIN} excluded 1–29, 32–46, 218–972, two patches (header and exclusions; the Owen re-key)"),
        &format!(
            "rev {}, unlock {:?}, target {}, golden {}, files {:?}",
            xtask::pins::hex_id(&row.rev),
            row.unlock,
            row.target,
            row.golden,
            row.files.iter().map(|f| (&f.path, &f.excluded_ranges, f.edits.len())).collect::<Vec<_>>()
        ),
        ok,
        None,
    );
    let mut bad = Vec::new();
    let mut patch_paths = Vec::new();
    for e in &row.files[0].edits {
        let p = repo().join(PATCHES).join(format!("{e}.patch"));
        if sha256::hex(&fs::read(&p).unwrap_or_default()) != *e {
            bad.push(e.clone());
        }
        patch_paths.push(p);
    }
    log.step_inputs(
        "patch_digests",
        &patch_paths,
        "each of the two registered patch files' SHA-256 equals its name",
        &format!(
            "{} patches; not hashing to their names: {bad:?}",
            patch_paths.len()
        ),
        patch_paths.len() == 2 && bad.is_empty(),
        None,
    );

    // The kept lines at the pin: the origin rebuilt from the target is the pinned blob (SHA-1 over the git blob
    // object), the excluded ranges are the complement of 30–31 and 47–217 in its 972 lines, and the target is the
    // header and exactly those lines, but for the re-key.
    let file = l06_file();
    let mut object = format!("blob {}\0", file.origin.len()).into_bytes();
    object.extend_from_slice(&file.origin);
    let blob_ok = xtask::sha1::hex(&object) == file.blob;
    let origin: Vec<&[u8]> = file.origin.split_inclusive(|&b| b == b'\n').collect();
    let kept = |n: usize| {
        L06_KEPT
            .iter()
            .any(|&(a, b)| a as usize <= n && n <= b as usize)
    };
    let mut complement: Vec<(u32, u32)> = Vec::new();
    for n in (1..=origin.len()).filter(|&n| !kept(n)) {
        let n = u32::try_from(n).expect("a line number");
        match complement.last_mut() {
            Some(last) if last.1 + 1 == n => last.1 = n,
            _ => complement.push((n, n)),
        }
    }
    let target_bytes = read(&repo().join(L06_TARGET));
    let target: Vec<&[u8]> = target_bytes.split_inclusive(|&b| b == b'\n').collect();
    let expected: Vec<&[u8]> = (1..=origin.len())
        .filter(|&n| kept(n) && !(L06_STREAM_KEY.0..=L06_STREAM_KEY.1).contains(&n))
        .map(|n| origin[n - 1])
        .collect();
    let differing: Vec<(&[u8], &[u8])> = expected
        .iter()
        .zip(target.iter().skip(4))
        .filter(|(o, t)| o != t)
        .map(|(o, t)| (*o, *t))
        .collect();
    let rekey_only = differing == [(origin[L06_DRAW - 1], L06_REKEYED.as_bytes())]
        && origin[L06_DRAW - 1] == b"        let flip = Stream::at(key, idx)[0] & 1;\n";
    // Distinctive excluded lines (no kept line repeats them), the `Stream, StreamKey` import among them: none survives.
    let kept_set: std::collections::BTreeSet<&[u8]> = (1..=origin.len())
        .filter(|&n| kept(n))
        .map(|n| origin[n - 1])
        .collect();
    let distinctive: Vec<&[u8]> = (1..=origin.len())
        .filter(|&n| !kept(n))
        .map(|n| origin[n - 1])
        .filter(|l| !kept_set.contains(l))
        .collect();
    let survivors = distinctive.iter().filter(|l| target.contains(l)).count();
    let import_excluded = L06_IMPORT
        .iter()
        .all(|l| distinctive.contains(&l.as_bytes()));
    log.step(
        "excluded_ranges_complement",
        &repo().join(L06_TARGET),
        "at the pin (origin rebuilt from the target, SHA-1 = the row's blob 85b397a2…, 972 lines) the row's excluded ranges are the complement of the kept lines 30–31 and 47–217; the target is the header and exactly those lines, but for the re-key (StreamKey lines 200–204 gone, line 212's draw rewritten); no distinctive excluded line (the `use crate::{Stream, StreamKey, …}` import among them) survives",
        &format!(
            "blob matches {blob_ok}; origin {} lines; complement {complement:?}; target {} lines for {} kept; differing kept lines {}; re-key only {rekey_only}; distinctive excluded {}, surviving {survivors}; import excluded {import_excluded}",
            origin.len(),
            target.len(),
            expected.len(),
            differing.len(),
            distinctive.len()
        ),
        blob_ok
            && origin.len() == 972
            && complement == L06_EXCLUDED
            && target.len() == 4 + expected.len()
            && expected.len() == 168
            && rekey_only
            && distinctive.len() > 500
            && survivors == 0
            && import_excluded,
        None,
    );

    let (exit, out, err) = check_lifts_real_tree(target_dir);
    let prefix = "[\"L-06/origin_generator\",";
    let gen_met = out
        .split(prefix)
        .nth(1)
        .is_some_and(|r| r.split(']').next().is_some_and(|x| x.ends_with("true")));
    let st = status_of(&out, "L-06");
    log.step_inputs(
        "check_lifts",
        &[repo().join(L06_TARGET), repo().join(REGISTRY)],
        "`xtask check-lifts` on the real tree exits 0; L-06 `verified` (FF-SIM-00 fetched from FrankenSim's `main`, replayed under its excluded ranges, golden agrees); results row L-06/origin_generator met",
        &format!("exit {exit}; {st}; generator row met {gen_met}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("verified") && st.contains("agree") && gen_met,
        Some(exit),
    );
    let licence = first_lines(
        &String::from_utf8_lossy(&read(&repo().join("crates/xtask/src/blake3.rs"))),
        2,
    )[1]
    .trim_start_matches("//! Licence: LICENSE sha256 ")
    .to_owned();
    let rebuilt = lifts::header(
        "frankensim",
        L06_ORIGIN,
        PIN,
        &licence,
        "L-06",
        &L06_EXCLUDED,
    );
    let head = first_lines(&String::from_utf8_lossy(&target_bytes), 4);
    log.step(
        "header_rebuild",
        &repo().join(L06_TARGET),
        "the target's first four lines equal the header rebuilt from the row (`Excluded: 1–29, 32–46, 218–972`; licence digest: L-08's, the same origin LICENSE at the same rev)",
        &format!("{head:?}"),
        head == rebuilt,
        None,
    );
}

/// `cargo test` of fforest-core's library in the fixture tree `root` with `args` after `--`; (exit, stdout + stderr).
fn l06_core_tests(root: &Path, target_dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO"))
        .args([
            "test",
            "--locked",
            "--offline",
            "-p",
            CORE,
            "--lib",
            "--manifest-path",
        ])
        .arg(root.join("Cargo.toml"))
        .arg("--")
        .args(args)
        .current_dir(root)
        .env("CARGO_TARGET_DIR", target_dir)
        .output()
        .expect("cargo test");
    (
        out.status.code(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// The `test result:` line without its timing.
fn l06_result(text: &str) -> String {
    text.lines()
        .find(|l| l.starts_with("test result:"))
        .map(|l| l.split("; finished").next().unwrap_or(l).to_owned())
        .unwrap_or_default()
}

/// The fixture steps: the clean replay and golden, Owen stability, the 12-axis fixture, the planted copies and an
/// Unverified pin.
fn l06_fixture(log: &mut Log, run: &Path, target_dir: &Path) {
    let file = l06_file();
    let o = origin_repo_files(&run.join("origin"), &[(L06_ORIGIN, file.origin.as_slice())]);
    let clean = l06_written(&file, &o.commit);

    let root = run.join("clean");
    l06_tree(&root, &clean, &o, remote_ref(&o));
    let (exit, out, err) = check_lifts(&root, &[], target_dir);
    let st = status_of(&out, "L-06");
    log.step(
        "golden_once",
        &root.join(L06_TARGET),
        &format!("clean fixture: exit 0; L-06 verified, replayed under its excluded ranges, and its golden `{L06_GOLDEN}` ran exactly once and passed"),
        &format!("exit {exit}; {st}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("verified") && st.contains(&format!("golden `{L06_GOLDEN}` agree")),
        Some(exit),
    );

    // Owen own-seed stability: every `lift::golden::l06_` test in the replayed target, at 1 and at 4 test threads;
    // `l06_owen_own_seed_stable` checks two runs and two evaluation layouts against the origin's streams and prints a
    // digest of all 16, which must agree between the thread counts.
    let threads = |n: &str| {
        l06_core_tests(
            &root,
            target_dir,
            &["lift::golden::l06_", "--test-threads", n, "--nocapture"],
        )
    };
    let ((c1, t1), (c4, t4)) = (threads("1"), threads("4"));
    let (m1, m4) = (
        l06_marker(&t1, "L06-OWEN-STABLE "),
        l06_marker(&t4, "L06-OWEN-STABLE "),
    );
    let want_result = format!("test result: ok. {L06_CORE_TESTS} passed; 0 failed");
    log.step(
        "owen_stability",
        &root.join(L06_TARGET),
        &format!("the {L06_CORE_TESTS} `lift::golden::l06_` tests pass at --test-threads 1 and 4; `l06_owen_own_seed_stable` (two runs, one lane vs four, each stream the origin's) prints one identical L06-OWEN-STABLE digest in both"),
        &format!(
            "exit {c1:?} / {c4:?}; {} / {}; markers {m1:?} / {m4:?}",
            l06_result(&t1),
            l06_result(&t4)
        ),
        c1 == Some(0)
            && c4 == Some(0)
            && l06_result(&t1).starts_with(&want_result)
            && l06_result(&t4).starts_with(&want_result)
            && m1.len() == 1
            && m1 == m4,
        c4.or(c1),
    );

    let (c, t) = l06_core_tests(
        &root,
        target_dir,
        &[
            "--exact",
            "lift::golden::l06_twelve_axis_fixture",
            "lift::golden::l06_twelve_axis_keys_recorded",
            "--nocapture",
        ],
    );
    let marker = l06_marker(&t, "L06-TWELVE-AXIS ");
    log.step_inputs(
        "twelve_axis",
        &[
            root.join(L06_TARGET),
            root.join(CORE_DIR).join("tests/golden/lift/L-06/twelve_axis.json"),
        ],
        "the 12-axis growth fixture: axes 1–10 from one Sobol::scrambled(10, seed) (never an 11th dimension; Sobol::new(11) panics with the origin's message), axes 11–12 from lift::philox under the fixture's recorded keys; both twelve-axis tests pass",
        &format!("exit {c:?}; {}; {marker:?}", l06_result(&t)),
        c == Some(0)
            && l06_result(&t).starts_with("test result: ok. 2 passed; 0 failed")
            && marker
                == ["L06-TWELVE-AXIS {\"axes\":12,\"qmc_axes\":10,\"philox_axes\":2,\"points\":8,\"sobol_11_panics\":true}"],
        c,
    );

    // (step, plant, the planted file relative to the fixture root, needles of the refusal line).
    type L06Plant = Box<dyn Fn(&mut L06Written)>;
    let planted: Vec<(&str, L06Plant, &str, Vec<&str>)> = vec![
        // The origin's `use crate::{Stream, StreamKey, …}` import (lines 24–28) kept as context by patch 1: every
        // later hunk moves down five lines, the patches still replay, and the row still excludes 1–29.
        (
            "planted_import",
            Box::new(|w: &mut L06Written| {
                let removed: String = L06_IMPORT.iter().map(|l| format!("-{l}")).collect();
                let context: String = L06_IMPORT.iter().map(|l| format!(" {l}")).collect();
                assert_eq!(w.patches[0].matches(&removed).count(), 1);
                let first = w.patches[0].replacen(&removed, &context, 1);
                let first = l06_hunk_headers(&first, |k, [a, b, c, d]| {
                    if k == 0 {
                        [a, b, c, d + 5]
                    } else {
                        [a, b, c + 5, d]
                    }
                });
                let second =
                    l06_hunk_headers(&w.patches[1], |_, [a, b, c, d]| [a + 5, b, c + 5, d]);
                w.set_patches_and_target(vec![first, second]);
                let text = String::from_utf8_lossy(&w.target).into_owned();
                assert!(
                    text.contains(&L06_IMPORT.concat()),
                    "the import survives in the planted target"
                );
            }),
            L06_TARGET,
            vec![
                L06_ORIGIN,
                "origin line 24 lies in an excluded range but survives the patches",
            ],
        ),
        // One byte of the Joe–Kuo table (m = 13 → 15, still odd and < 2^4, so `Sobol::new` accepts it).
        (
            "l06_planted_joe_kuo_byte_refuses_519",
            Box::new(|w: &mut L06Written| {
                let text = String::from_utf8_lossy(&w.target).into_owned();
                assert_eq!(text.matches("    (4, 4, &[1, 3, 5, 13]),\n").count(), 1);
                w.target = text
                    .replacen(
                        "    (4, 4, &[1, 3, 5, 13]),\n",
                        "    (4, 4, &[1, 3, 5, 15]),\n",
                        1,
                    )
                    .into_bytes();
            }),
            L06_TARGET,
            vec![L06_TARGET, "differs from the replayed origin"],
        ),
        (
            "l06_planted_altered_blob_refuses_519",
            Box::new(|w: &mut L06Written| {
                w.row.files[0].blob = lifts::full_id(&"0".repeat(40)).expect("blob");
            }),
            REGISTRY,
            vec![L06_ORIGIN, "an origin byte changed"],
        ),
        // A path change no patch declares: the re-keyed draw through the equivalent `super::philox` (it compiles; only
        // the replay can tell).
        (
            "l06_planted_undeclared_rewrite_refuses_519",
            Box::new(|w: &mut L06Written| {
                let text = String::from_utf8_lossy(&w.target).into_owned();
                assert_eq!(
                    text.matches("crate::lift::philox::philox4x32_10(").count(),
                    1
                );
                w.target = text
                    .replacen(
                        "crate::lift::philox::philox4x32_10(",
                        "super::philox::philox4x32_10(",
                        1,
                    )
                    .into_bytes();
            }),
            L06_TARGET,
            vec![L06_TARGET, "differs from the replayed origin"],
        ),
        // The header's `Excluded:` line is rebuilt from the row: claiming `none` refuses.
        (
            "l06_planted_header_edit_refuses_519",
            Box::new(|w: &mut L06Written| {
                let text = String::from_utf8_lossy(&w.target).replacen(
                    "//! Excluded: 1–29, 32–46, 218–972\n",
                    "//! Excluded: none\n",
                    1,
                );
                w.target = text.into_bytes();
            }),
            L06_TARGET,
            vec![L06_TARGET, "header line 4"],
        ),
        // The §31.7 short label `fs-rand/src/qmc.rs`, not the repository-root path.
        (
            "l06_origin_path_unresolved_refuses_519",
            Box::new(|w: &mut L06Written| {
                w.row.files[0].path = "fs-rand/src/qmc.rs".into();
            }),
            REGISTRY,
            vec!["fs-rand/src/qmc.rs", "does not resolve"],
        ),
    ];
    for (name, plant, input, needles) in planted {
        let root = run.join(name);
        let mut w = l06_written(&file, &o.commit);
        plant(&mut w);
        l06_tree(&root, &w, &o, remote_ref(&o));
        let (exit, out, err) = check_lifts(&root, &[], target_dir);
        let line = l06_refusal(&err, &needles);
        log.step(
            name,
            &root.join(input),
            &format!("exit 8; a check-lifts line FFOREST-REF-519 naming L-06 and {needles:?}"),
            &format!(
                "exit {exit}; {}; {}",
                status_of(&out, "L-06"),
                line.clone().unwrap_or_else(|| err.trim().to_owned())
            ),
            exit == 8 && line.is_some(),
            Some(exit),
        );
    }

    let root = run.join("unverified");
    l06_tree(&root, &clean, &o, Retrieval::Unverified);
    let (exit, out, err) = check_lifts(
        &root,
        &["--origin", o.work.to_str().expect("utf-8")],
        target_dir,
    );
    let st = status_of(&out, "L-06");
    log.step(
        "l06_unverified_pin_reports_candidate",
        &root.join(L06_TARGET),
        "Unverified FF-SIM-00 replayed with --origin: exit 0, status candidate (replayed, golden run), never verified",
        &format!("exit {exit}; {st}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("candidate") && st.contains("agree"),
        Some(exit),
    );
}

#[test]
fn lift_l06_e2e() {
    let mut log = Log {
        bead: "BD-445",
        failed: vec![],
    };
    let run = run_dir("l06");
    let target_dir = run.join("cargo-target");
    l06_real_tree_steps(&mut log, &target_dir);
    l06_fixture(&mut log, &run, &target_dir);
    finish(&log);
    let _ = fs::remove_dir_all(&run);
}
