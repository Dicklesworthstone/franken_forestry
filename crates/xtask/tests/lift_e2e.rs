//! BD-440 (L-01, fs-blake3 → `fforest-core::lift::hash`) and BD-442 (L-03, fs-rand philox →
//! `fforest-core::lift::philox`) e2e: the real rows, patches, headers and `xtask check-lifts` on the real tree (the rows
//! are `candidate` while FF-SIM-00 is not a retrievable pin, and each golden corpus's `<id>/origin_generator` results
//! row is met), then fixture trees under `target/e2e/lift/<run>/`. Each fixture tree holds a copy of fforest-core whose
//! two lifted files are re-headered for a fixture origin repository (file:// bare remote) carrying the real origin bytes,
//! which the steps rebuild from the committed targets by undoing the declared transform: the fixture rows keep the real
//! rows' blob ids, so a wrong rebuild cannot pass. The clean fixture replays both lifts and runs each real golden once
//! through `cargo test -p fforest-core --locked -- --exact`; each planted copy (a target byte, a patch whose bytes do
//! not hash to its name, a differing hunk context, `pub mod identity;` kept, a header edit, an altered blob, a short
//! origin path, a golden matching no test) refuses FFOREST-REF-519 with exit 8, and an Unverified pin replayed with
//! `--origin` stays `candidate`. No step touches the network. Each step prints one `LIFT-E2E <json>` line;
//! `bash e2e/wp14_lift_l01.sh` and `bash e2e/wp14_lift_l03.sh` collect them. `input_sha256` is the SHA-256 of the file
//! under test.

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
        let digest = fs::read(input).map_or_else(|_| "absent".to_owned(), |b| sha256::hex(&b));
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

/// The lift's patch for a fixture origin at `commit`: the header hunk (and L-01's removal hunk).
fn patch(s: &Spec, commit: &str) -> String {
    let h = lifts::header(
        "frankensim",
        s.origin_path,
        commit,
        &sha256::hex(LICENSE),
        s.id,
        &s.ranges,
    );
    let origin = String::from_utf8_lossy(&s.origin).into_owned();
    let ctx: String = first_lines(&origin, 3)
        .iter()
        .map(|l| format!(" {l}\n"))
        .collect();
    format!(
        "--- a/{}\n+++ b/{}\n@@ -1,3 +1,7 @@\n+{}\n+{}\n+{}\n+{}\n{ctx}{}",
        s.origin_path,
        s.target_rel,
        h[0],
        h[1],
        h[2],
        h[3],
        s.tail_hunk.clone().unwrap_or_default()
    )
}

/// One fixture lift as written: its row, patch text and name, and target bytes.
/// One planted mutation of a fixture tree.
type Plant = Box<dyn Fn(&mut Written)>;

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
    for s in specs {
        write(&work.join(s.origin_path), &s.origin);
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

/// A fixture tree: a one-member workspace holding a copy of fforest-core with the `lifts` written into it, their
/// rows, patches, the FF-SIM-00 lock row and the allowlist.
fn tree(root: &Path, lifts_w: &[Written], o: &Origin, retrieval: Retrieval) {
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
    write(
        &root.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/fforest-core\"]\n\n[workspace.package]\nedition = \"2024\"\nversion = \"0.0.0\"\npublish = false\n",
    );
    write(
        &root.join("Cargo.lock"),
        "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"fforest-core\"\nversion = \"0.0.0\"\n",
    );
    for w in lifts_w {
        write(
            &root.join(PATCHES).join(format!("{}.patch", w.patch_name)),
            &w.patch,
        );
        let rel = specs_target(&w.row.id);
        write(&root.join(rel), &w.target);
    }
    write(
        &root.join(REGISTRY),
        toml::to_canonical(&lifts::encode(&LiftRegistry {
            lifts: lifts_w.iter().map(|w| w.row.clone()).collect(),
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
    let (exit, out, err) = check_lifts(&repo(), &[], target_dir);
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
        &format!("`xtask check-lifts` on the real tree exits 0; {} `candidate` while FF-SIM-00 is not retrievable; results row {}/origin_generator met", s.id, s.id),
        &format!("exit {exit}; {st}; generator row met {gen_met}; stderr {}", err.trim()),
        exit == 0 && st.starts_with("candidate") && gen_met,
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
}
