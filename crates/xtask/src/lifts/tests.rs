//! Fixture origin repositories are made with real git under the OS temp directory (left for the OS to clear; tests
//! delete nothing). Remotes are local bare repositories reached by file://. Goldens are injected (`Options.golden`);
//! the e2e (crates/xtask/tests/check_lifts_e2e.rs) runs real `cargo test` goldens.

use super::*;
use crate::stack::{ClosureId as StackClosure, Digest32, Pin, Posture, Sha256, StackLock};
use crate::testkit::splitmix;
use std::sync::atomic::{AtomicU64, Ordering};

static N: AtomicU64 = AtomicU64::new(0);

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "fforest-bd017-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&d).expect("temp dir");
    fs::canonicalize(&d).expect("canonical")
}

fn write(p: &Path, bytes: impl AsRef<[u8]>) {
    fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
    fs::write(p, bytes).expect("write");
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
        .output()
        .expect("git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

const ORIGIN_A: &str = "//! fs-a: a fixture origin file.\npub fn answer() -> u32 {\n    42\n}\n// excluded: the lift drops this line\npub fn double(x: u32) -> u32 {\n    2 * x\n}\n";
const LICENSE: &str = "MIT License (fixture)\n";
const PATH_A: &str = "crates/fs-a/src/lib.rs";
const TARGET: &str = "crates/fixture-lift/src/lifted.rs";

/// An origin repository (work tree and bare remote with `main`) holding `crates/fs-a/src/lib.rs` and a LICENSE.
struct Origin {
    work: PathBuf,
    bare: PathBuf,
    commit: String,
    tree: String,
}

impl Origin {
    fn new() -> Origin {
        let (work, bare) = (tmp("origin"), tmp("bare"));
        git(
            &work,
            &["init", "--quiet", "--object-format=sha1", "-b", "main"],
        );
        git(
            &bare,
            &["init", "--quiet", "--bare", "--object-format=sha1"],
        );
        write(&work.join(PATH_A), ORIGIN_A);
        write(&work.join("LICENSE"), LICENSE);
        let mut o = Origin {
            work,
            bare,
            commit: String::new(),
            tree: String::new(),
        };
        o.commit("first");
        o
    }

    fn commit(&mut self, msg: &str) {
        git(&self.work, &["add", "-A"]);
        git(
            &self.work,
            &["commit", "--quiet", "--allow-empty", "-m", msg],
        );
        git(
            &self.work,
            &[
                "push",
                "--quiet",
                self.bare.to_str().expect("utf-8"),
                "main",
            ],
        );
        self.commit = git(&self.work, &["rev-parse", "HEAD"]);
        self.tree = git(&self.work, &["rev-parse", "HEAD^{tree}"]);
    }

    fn blob(&self, path: &str) -> String {
        git(&self.work, &["rev-parse", &format!("HEAD:{path}")])
    }
}

/// The header patch for fs-a: the four header lines, and origin line 5 removed.
fn patch1(commit: &str, id: &str) -> String {
    let h = header(
        "frankensim",
        PATH_A,
        commit,
        &sha256::hex(LICENSE.as_bytes()),
        id,
        &[(5, 5)],
    );
    format!(
        "--- a/{PATH_A}\n+++ b/{TARGET}\n@@ -1,6 +1,9 @@\n+{}\n+{}\n+{}\n+{}\n //! fs-a: a fixture origin file.\n pub fn answer() -> u32 {{\n     42\n }}\n-// excluded: the lift drops this line\n pub fn double(x: u32) -> u32 {{\n",
        h[0], h[1], h[2], h[3]
    )
}

/// A second patch on patch 1's output: `2 * x` (line 10 there) becomes `x + x`.
const PATCH2: &str = "--- a/crates/fixture-lift/src/lifted.rs\n+++ b/crates/fixture-lift/src/lifted.rs\n@@ -10,1 +10,1 @@\n-    2 * x\n+    x + x\n";

fn place_patch(root: &Path, text: &str) -> String {
    let hex = sha256::hex(text.as_bytes());
    write(&root.join(PATCHES).join(format!("{hex}.patch")), text);
    hex
}

fn fsim_row(pin: Pin) -> FoundationRow {
    FoundationRow {
        id: "FF-SIM-00".into(),
        repo: "frankensim".into(),
        posture: Posture::Lift,
        closure: Some(StackClosure::Main),
        pin,
        crates: vec![],
        features: vec![],
        confined_to: vec![],
        licence_text_header: "MIT License".into(),
        licence_ruling: None,
        admitted: None,
        exit_condition: "permanent".into(),
    }
}

fn git_pin(commit: &str, tree: &str, retrieval: Retrieval) -> Pin {
    Pin::GitRev {
        pin: GitPin {
            commit: full_id(commit).expect("commit"),
            tree: full_id(tree).expect("tree"),
            tag: Some("untagged".into()),
            retrieval,
        },
        fallback: "analogue with its own known answers".into(),
    }
}

fn lock(rows: &[FoundationRow]) -> Vec<u8> {
    toml::to_canonical(&stack::encode(&StackLock {
        foundations: rows.to_vec(),
        archive_licences: vec![],
    }))
}

fn lift_row(o: &Origin, blob: &str, edits: Vec<String>) -> LiftRow {
    LiftRow {
        id: "L-01".into(),
        origin: "frankensim".into(),
        rev: full_id(&o.commit).expect("rev"),
        target: "fixture-lift::lifted".into(),
        golden: "tests::golden".into(),
        unlock: Milestone::M0,
        files: vec![LiftFile {
            path: PATH_A.into(),
            blob: full_id(blob).expect("blob"),
            edits,
            excluded_ranges: vec![(5, 5)],
        }],
    }
}

fn registry_bytes(reg: &LiftRegistry) -> Vec<u8> {
    toml::to_canonical(&encode(reg))
}

/// A tree with the fixture crate, its contract citing L-01, the replayed target, and the header patch placed.
struct Tree {
    root: PathBuf,
    origin: Origin,
    reg: LiftRegistry,
    stack: Vec<u8>,
}

fn replayed(patches: &[String]) -> Vec<u8> {
    let p: Vec<Vec<u8>> = patches.iter().map(|t| t.clone().into_bytes()).collect();
    replay(ORIGIN_A.as_bytes(), &p, &[(5, 5)])
        .expect("replay")
        .1
}

fn tree(retrieval: impl FnOnce(&Origin) -> Retrieval) -> Tree {
    let origin = Origin::new();
    let root = tmp("tree");
    let p1 = patch1(&origin.commit, "L-01");
    let hex = place_patch(&root, &p1);
    write(&root.join(TARGET), replayed(&[p1]));
    write(
        &root.join("crates/fixture-lift/Cargo.toml"),
        "[package]\nname = \"fixture-lift\"\n",
    );
    write(
        &root.join("crates/fixture-lift/CONTRACT.md"),
        "## Stack, lifts and analogues\n\nLift L-01.\n",
    );
    let r = retrieval(&origin);
    let stack = lock(&[fsim_row(git_pin(&origin.commit, &origin.tree, r))]);
    let reg = LiftRegistry {
        lifts: vec![lift_row(&origin, &origin.blob(PATH_A), vec![hex])],
        analogues: vec![],
    };
    Tree {
        root,
        origin,
        reg,
        stack,
    }
}

fn remote(o: &Origin) -> Retrieval {
    Retrieval::RemoteRef {
        remote: format!("file://{}", o.bare.display()),
        refname: "refs/heads/main".into(),
    }
}

fn ok_golden(_: &Path, _: &str, _: &str, _: &[&str]) -> Result<String, Check> {
    Ok(String::new())
}

fn opts<'a>(golden: GoldenFn<'a>, origin: Option<PathBuf>) -> Options<'a> {
    Options {
        git: Git {
            allow_protocol: Some("file".into()),
            ..Git::default()
        },
        origin,
        golden,
    }
}

fn run(t: &Tree, golden: GoldenFn) -> Outcome {
    evaluate(
        &t.root,
        &registry_bytes(&t.reg),
        &t.stack,
        Milestone::M0,
        &opts(golden, None),
    )
}

fn has(o: &Outcome, code: u16, needle: &str) {
    assert!(
        o.findings
            .iter()
            .any(|f| f.code == code && f.to_string().contains(needle)),
        "expected {code} containing `{needle}`: {:#?}",
        o.findings
    );
}

// ------------------------------------------------------------------------------------------------ format

#[test]
fn lifts_toml_round_trips() {
    let bytes = fs::read(repo().join(REGISTRY)).expect("registry");
    let reg = parse(&bytes).expect("the real registry decodes");
    let again = parse(&toml::to_canonical(&encode(&reg))).expect("canonical decodes");
    assert_eq!(again, reg);
}

fn one_lift() -> String {
    String::from_utf8(registry_bytes(&LiftRegistry {
        lifts: vec![LiftRow {
            id: "L-01".into(),
            origin: "frankensim".into(),
            rev: full_id("f2cc89fb856c8a187c5ff93f786ab399ffb9fa87").expect("rev"),
            target: "fforest-core::lift::hash".into(),
            golden: "lift::hash::tests::golden_l01".into(),
            unlock: Milestone::M0,
            files: vec![LiftFile {
                path: "crates/fs-blake3/src/lib.rs".into(),
                blob: full_id("5cf0614a86d6ec7cf17a43b0e345ef74a6575a50").expect("blob"),
                edits: vec!["ab".repeat(32)],
                excluded_ranges: vec![(29, 29)],
            }],
        }],
        analogues: vec![],
    }))
    .expect("utf-8")
}

fn refused(text: &str) -> Vec<Finding> {
    parse(text.as_bytes()).expect_err("refused")
}

#[test]
fn duplicate_lift_id_refused() {
    let one = one_lift();
    let two = format!(
        "{one}{}",
        one.replace("crates/fs-blake3", "crates/fs-other")
    );
    assert!(
        refused(&two)
            .iter()
            .any(|f| f.code == 519 && f.message == "duplicate id `L-01`"),
        "{:?}",
        refused(&two)
    );
}

#[test]
fn abbreviated_rev_and_blob_refused_529() {
    let one = one_lift();
    let r = refused(&one.replace("f2cc89fb856c8a187c5ff93f786ab399ffb9fa87", "f2cc89fb85"));
    assert!(
        r.iter()
            .any(|f| f.code == 529 && f.message.contains("`rev` \"f2cc89fb85\" is abbreviated")),
        "abbreviated_rev_refused: {r:?}"
    );
    let r = refused(&one.replace("5cf0614a86d6ec7cf17a43b0e345ef74a6575a50", "5cf0614a"));
    assert!(
        r.iter()
            .any(|f| f.code == 529 && f.message.contains("`blob` \"5cf0614a\" is abbreviated")),
        "abbreviated_blob_refused: {r:?}"
    );
    let r = refused(&one.replace("f2cc89fb856c8a187c5ff93f786ab399ffb9fa87", "v1.2.0"));
    assert!(
        r.iter()
            .any(|f| f.code == 529 && f.message.contains("a tag or branch name is not a pin")),
        "{r:?}"
    );
}

#[test]
fn bad_unlock_and_origin_refused() {
    let one = one_lift();
    assert!(
        refused(&one.replace("unlock = \"M0\"", "unlock = \"M5\""))
            .iter()
            .any(|f| f.message.contains("is not M0…M4"))
    );
    assert!(
        refused(&one.replace("unlock = \"M0\"", "unlock = \"none\""))
            .iter()
            .any(|f| f.message.contains("is not M0…M4"))
    );
    let r = refused(&one.replace("origin = \"frankensim\"", "origin = \"mining\""));
    assert!(
        r.iter().any(|f| f
            .message
            .contains("lifts come from `frankensim` only (ADR-LIFT-01)")),
        "{r:?}"
    );
    let r = refused(&one.replace("id = \"L-01\"", "id = \"L-1\""));
    assert!(
        r.iter().any(|f| f.message.contains("`id` must be `L-nn`")),
        "{r:?}"
    );
    let r = refused(&one.replace("golden = ", "colour = \"x\"\ngolden = "));
    assert!(
        r.iter()
            .any(|f| f.message.contains("unknown field `colour`")),
        "{r:?}"
    );
}

#[test]
fn analogue_unlock_none_accepted() {
    let row = |target: &str, unlock: &str| {
        format!(
            "[[analogue]]\nid = \"A-05\"\norigin = \"frankensim\"\npattern = \"fs-assimilate EnSRF\"\ntarget = \"{target}\"\nreason = \"r\"\nunlock = \"{unlock}\"\n"
        )
    };
    let reg = parse(row("none", "none").as_bytes()).expect("none/none");
    assert_eq!(reg.analogues[0].unlock, None);
    assert!(
        parse(row("fforest-hazard", "M2").as_bytes()).is_ok(),
        "a bare crate target"
    );
    assert!(
        refused(&row("fforest-x::y", "none"))
            .iter()
            .any(|f| f.message.contains("an unbuilt target is \"none\""))
    );
    assert!(refused(&row("none", "M0")).iter().any(|f| {
        f.message
            .contains("`target` is \"none\" but `unlock` names a milestone")
    }));
}

#[test]
fn excluded_range_overlap_refused() {
    let one = one_lift();
    let r = refused(&one.replace("[\"29–29\"]", "[\"10–20\", \"20–30\"]"));
    assert!(
        r.iter().any(|f| f
            .message
            .contains("excluded ranges 10–20 and 20–30 overlap")),
        "{r:?}"
    );
    let r = refused(&one.replace("[\"29–29\"]", "[\"30–29\"]"));
    assert!(
        r.iter()
            .any(|f| f.message.contains("is not \"a–b\" with 1 ≤ a ≤ b")),
        "{r:?}"
    );
    let r = refused(&one.replace("[\"29–29\"]", "[\"29-29\"]"));
    assert!(
        r.iter().any(|f| f.message.contains("is not \"a–b\"")),
        "a hyphen is not the en dash: {r:?}"
    );
}

#[test]
fn multi_file_lift_one_file_row_each() {
    let one = one_lift();
    let file = "[[lift.file]]\npath = \"crates/fs-math/src/dd.rs\"\nblob = \"1111111111111111111111111111111111111111\"\nedits = [\"cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd\"]\nexcluded_ranges = []\n";
    let reg = parse(format!("{one}{file}").as_bytes()).expect("two files");
    assert_eq!(
        reg.lifts[0]
            .files
            .iter()
            .map(|f| f.path.as_str())
            .collect::<Vec<_>>(),
        ["crates/fs-blake3/src/lib.rs", "crates/fs-math/src/dd.rs"]
    );
    let dup = file.replace("crates/fs-math/src/dd.rs", "crates/fs-blake3/src/lib.rs");
    assert!(
        refused(&format!("{one}{dup}"))
            .iter()
            .any(|f| f.message.contains("has two `[[lift.file]]` rows"))
    );
}

#[test]
fn example_golden_uses_crates_paths() {
    let reg = parse(EXAMPLE.as_bytes()).expect("the FMT-LIFT-1 example decodes");
    assert_eq!(reg.lifts[0].files[0].path, "crates/fs-eproc/src/lib.rs");
    assert_eq!(reg.lifts[0].files[0].excluded_ranges, [(506, 842)]);
}

// ------------------------------------------------------------------------------------------------ replay

#[test]
fn clean_replay_passes() {
    let t = tree(remote);
    let o = run(&t, &ok_golden);
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(o.lifts[0].status, "verified", "{:?}", o.lifts[0]);
    assert!(
        t.root.join(ORIGINS).join("frankensim.git/HEAD").is_file(),
        "origin_read_from_bare_mirror"
    );
    assert_eq!(o.exit(), 0);
}

#[test]
fn partial_mirror_offline_requires_both_source_and_licence_and_preserves_drift() {
    let url = "https://example.invalid/fixture.git";
    let mut t = tree(|_| Retrieval::RemoteRef {
        remote: url.into(),
        refname: "refs/heads/main".into(),
    });
    // Real filtered fetch over a local transport. Point the promisor at
    // the blocked transport only when exercising the offline checker.
    git(
        &t.origin.bare,
        &["config", "uploadpack.allowFilter", "true"],
    );
    let local = format!("file://{}", t.origin.bare.display());
    let mirror = t.root.join(ORIGINS).join("frankensim.git");
    git(
        &t.root,
        &[
            "clone",
            "--quiet",
            "--bare",
            "--branch",
            "main",
            "--filter=blob:none",
            &local,
            mirror.to_str().unwrap(),
        ],
    );
    let never = |_: &Path, _: &str, _: &str, _: &[&str]| -> Result<String, Check> {
        panic!("must not run a golden when replay is incomplete")
    };
    for (path, detail) in [
        (PATH_A, "cannot read blob"),
        ("LICENSE", "cannot read LICENSE"),
    ] {
        git(&mirror, &["remote", "set-url", "origin", url]);
        let o = run(&t, &never);
        assert_eq!(o.exit(), 5, "{o:?}");
        assert!(o.findings.is_empty());
        assert_eq!(o.lifts[0].status, "unchecked");
        assert!(o.lifts[0].note.contains(detail), "{o:?}");
        assert!(
            gate_measure(
                &t.root,
                &o,
                Milestone::M0,
                &opts(&never, None),
                &[],
                &in_process(&never)
            )
            .unwrap_err()
            .contains("L-01 unchecked")
        );
        // Even with missing bytes we can see a wrong blob id in the tree.
        let saved = t.reg.lifts[0].files[0].blob;
        t.reg.lifts[0].files[0].blob = full_id(&t.origin.blob("LICENSE")).unwrap();
        let wrong = run(&t, &never);
        assert_eq!(wrong.exit(), 8);
        has(&wrong, 519, "an origin byte changed");
        t.reg.lifts[0].files[0].blob = saved;
        git(&mirror, &["remote", "set-url", "origin", &local]);
        git(&mirror, &["cat-file", "blob", &t.origin.blob(path)]);
    }
    git(&mirror, &["remote", "set-url", "origin", url]);
    assert_eq!(run(&t, &ok_golden).exit(), 0);
}

#[test]
fn changed_origin_byte_refuses_519() {
    let mut t = tree(remote);
    let old_blob = t.origin.blob(PATH_A);
    write(&t.origin.work.join(PATH_A), ORIGIN_A.replace("42", "43"));
    t.origin.commit("one byte");
    t.stack = lock(&[fsim_row(git_pin(
        &t.origin.commit,
        &t.origin.tree,
        remote(&t.origin),
    ))]);
    t.reg.lifts[0].rev = full_id(&t.origin.commit).expect("rev");
    assert_eq!(pins::hex_id(&t.reg.lifts[0].files[0].blob), old_blob);
    let o = run(&t, &ok_golden);
    has(
        &o,
        519,
        &format!("the row says {old_blob}: an origin byte changed"),
    );
    assert_eq!(o.exit(), 8);
}

#[test]
fn changed_target_byte_refuses_519() {
    let t = tree(remote);
    let mut bytes = fs::read(t.root.join(TARGET)).expect("target");
    let at = bytes.len() - 3;
    bytes[at] ^= 1;
    write(&t.root.join(TARGET), &bytes);
    let o = run(&t, &ok_golden);
    has(
        &o,
        519,
        &format!("`{TARGET}` differs from the replayed origin at byte {at}"),
    );
    assert_eq!(o.lifts[0].status, "refused");
}

#[test]
fn excluded_range_applied() {
    let (path, bytes) = replay(
        ORIGIN_A.as_bytes(),
        &[patch1(&"0".repeat(40), "L-01").into_bytes()],
        &[(5, 5)],
    )
    .expect("replay");
    assert_eq!(path, TARGET);
    let text = String::from_utf8(bytes).expect("utf-8");
    assert!(!text.contains("excluded: the lift drops this line"));
    assert_eq!(text.lines().count(), 8 - 1 + 4);
}

#[test]
fn excluded_line_survives_refuses_519() {
    let e = replay(
        ORIGIN_A.as_bytes(),
        &[patch1(&"0".repeat(40), "L-01").into_bytes()],
        &[(5, 6)],
    )
    .expect_err("line 6 survives");
    assert_eq!(
        e,
        "origin line 6 lies in an excluded range but survives the patches"
    );
}

#[test]
fn edits_applied_in_order() {
    let p1 = patch1(&"0".repeat(40), "L-01");
    let (_, bytes) = replay(
        ORIGIN_A.as_bytes(),
        &[p1.clone().into_bytes(), PATCH2.as_bytes().to_vec()],
        &[(5, 5)],
    )
    .expect("in order");
    assert!(
        String::from_utf8(bytes)
            .expect("utf-8")
            .contains("    x + x\n")
    );
    let e = replay(
        ORIGIN_A.as_bytes(),
        &[PATCH2.as_bytes().to_vec(), p1.into_bytes()],
        &[(5, 5)],
    )
    .expect_err("reversed");
    assert!(e.starts_with("patch 1: hunk @@ -10,1 +10,1 @@"), "{e}");
}

#[test]
fn patch_name_hash_mismatch_refuses_519() {
    let mut t = tree(remote);
    let p1 = fs::read(
        t.root
            .join(PATCHES)
            .join(format!("{}.patch", t.reg.lifts[0].files[0].edits[0])),
    )
    .expect("patch");
    let renamed = "cd".repeat(32);
    write(&t.root.join(PATCHES).join(format!("{renamed}.patch")), p1);
    t.reg.lifts[0].files[0].edits = vec![renamed.clone()];
    let o = run(&t, &ok_golden);
    has(
        &o,
        519,
        &format!("patch `{PATCHES}/{renamed}.patch` has SHA-256"),
    );
}

#[test]
fn hunk_context_differs_refuses_519() {
    let p = patch1(&"0".repeat(40), "L-01")
        .replace(" pub fn answer() -> u32 {", " pub fn answer() -> u64 {");
    let e = replay(ORIGIN_A.as_bytes(), &[p.into_bytes()], &[(5, 5)]).expect_err("context");
    assert_eq!(
        e,
        "patch 1: hunk @@ -1,6 +1,9 @@: line 2 differs from the hunk's context (zero fuzz)"
    );
    // Zero offset: the same hunk stated one line late does not slide into place.
    let shifted = PATCH2.replace("@@ -10,1 +10,1 @@", "@@ -11,1 +11,1 @@");
    let p1 = patch1(&"0".repeat(40), "L-01");
    let e = replay(
        ORIGIN_A.as_bytes(),
        &[p1.into_bytes(), shifted.into_bytes()],
        &[(5, 5)],
    )
    .expect_err("offset");
    assert!(e.contains("differs from the hunk's context"), "{e}");
}

#[test]
fn patches_name_different_targets_refused_519() {
    let p2 = PATCH2.replace(
        "+++ b/crates/fixture-lift/src/lifted.rs",
        "+++ b/elsewhere/src/lifted.rs",
    );
    let e = replay(
        ORIGIN_A.as_bytes(),
        &[
            patch1(&"0".repeat(40), "L-01").into_bytes(),
            p2.into_bytes(),
        ],
        &[(5, 5)],
    )
    .expect_err("targets");
    assert!(e.contains("one file's patches name one target"), "{e}");
}

#[test]
fn header_mismatch_refuses_519_on_each_line() {
    for (k, from, to) in [
        (1, "//! Provenance: frankensim", "//! Provenance: mining"),
        (
            2,
            "//! Licence: LICENSE sha256 ",
            "//! Licence: LICENSE sha256 0",
        ),
        (
            3,
            "//! Changes: registries/lifts.toml L-01",
            "//! Changes: registries/lifts.toml L-02",
        ),
        (4, "//! Excluded: 5–5", "//! Excluded: none"),
    ] {
        let t = tree(remote);
        let text = fs::read_to_string(t.root.join(TARGET)).expect("target");
        write(&t.root.join(TARGET), text.replacen(from, to, 1));
        let o = run(&t, &ok_golden);
        has(&o, 519, &format!("header line {k} is"));
    }
}

#[test]
fn header_rebuilt_from_row() {
    let h = header(
        "frankensim",
        "crates/fs-eproc/src/lib.rs",
        "ab",
        "cd",
        "L-04",
        &[(506, 842), (900, 901)],
    );
    assert_eq!(
        h,
        [
            "//! Provenance: frankensim crates/fs-eproc/src/lib.rs @ ab",
            "//! Licence: LICENSE sha256 cd",
            "//! Changes: registries/lifts.toml L-04",
            "//! Excluded: 506–842, 900–901",
        ]
    );
    assert_eq!(
        header("frankensim", "p", "r", "l", "L-03", &[])[3],
        "//! Excluded: none"
    );
}

// ------------------------------------------------------------------------------------------------ goldens

const ONE_OK: &str = "     Running unittests src/lib.rs\n\nrunning 1 test\ntest tests::golden ... ok\n\ntest result: ok. 1 passed; 0 failed\n\nrunning 0 tests\n";

#[test]
fn golden_pass_reported() {
    assert_eq!(golden_verdict(true, ONE_OK, "tests::golden"), Ok(()));
    let t = tree(remote);
    let seen = std::cell::RefCell::new(Vec::new());
    let g = |m: &Path, k: &str, n: &str, _: &[&str]| {
        seen.borrow_mut()
            .push((m.to_path_buf(), k.to_owned(), n.to_owned()));
        Ok(String::new())
    };
    let o = run(&t, &g);
    assert_eq!(
        seen.into_inner(),
        [(
            t.root.join("Cargo.toml"),
            "fixture-lift".to_owned(),
            "tests::golden".to_owned()
        )]
    );
    assert!(
        o.lifts[0].note.contains("golden `tests::golden` agree"),
        "{:?}",
        o.lifts[0]
    );
}

#[test]
fn golden_failure_refuses_519() {
    let out = "running 1 test\ntest tests::golden ... FAILED\n\ntest result: FAILED. 0 passed; 1 failed\n";
    assert_eq!(
        golden_verdict(false, out, "tests::golden"),
        Err("the golden failed: test tests::golden ... FAILED".into())
    );
    let t = tree(remote);
    let g =
        |_: &Path, _: &str, _: &str, _: &[&str]| Err(Check::Refused("the golden failed".into()));
    let o = run(&t, &g);
    has(&o, 519, "L-01 golden `tests::golden`: the golden failed");
}

#[test]
fn golden_zero_tests_ran_refuses_519() {
    let out = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out\n";
    assert_eq!(
        golden_verdict(true, out, "tests::gone"),
        Err("no test ran: `--exact tests::gone` names no test of the crate".into())
    );
    let build = "error[E0425]: cannot find value `x`\nerror: could not compile `fixture-lift`\n";
    assert!(
        golden_verdict(false, build, "tests::golden")
            .expect_err("build")
            .starts_with("cargo test failed before the golden ran")
    );
}

#[test]
fn golden_two_tests_ran_refuses_519() {
    let out = format!("{ONE_OK}running 1 test\ntest tests::golden ... ok\n");
    assert_eq!(
        golden_verdict(true, &out, "tests::golden"),
        Err("2 tests ran: `--exact tests::golden` must select exactly one".into())
    );
}

#[test]
fn init_mirror_creates_reuses_and_repairs() {
    let staging_left = |parent: &Path| {
        fs::read_dir(parent)
            .expect("parent")
            .flatten()
            .any(|e| e.file_name().to_string_lossy().contains(".init-"))
    };
    // Missing: created by the staging rename.
    let parent = tmp("mirror-new");
    let mirror = parent.join("frankensim.git");
    init_mirror(&Git::default(), &mirror, "--object-format=sha1").expect("creates");
    assert!(mirror.join("HEAD").is_file());
    assert!(!staging_left(&parent));
    // Another run already made it (the lost race): its repository is kept as it is, and the staging copy is gone.
    fs::write(mirror.join("description"), "the winner's mirror\n").expect("mark");
    init_mirror(&Git::default(), &mirror, "--object-format=sha1").expect("reuses");
    assert_eq!(
        fs::read_to_string(mirror.join("description")).expect("description"),
        "the winner's mirror\n"
    );
    assert!(!staging_left(&parent));
    // An empty directory (a bare `create_dir_all` from an older run) is replaced by the staged repository.
    let parent = tmp("mirror-empty");
    let mirror = parent.join("frankensim.git");
    fs::create_dir_all(&mirror).expect("empty dir");
    init_mirror(&Git::default(), &mirror, "--object-format=sha1").expect("fills");
    assert!(mirror.join("HEAD").is_file());
    // An interrupted init (non-empty, no HEAD) is re-initialised in place.
    let parent = tmp("mirror-partial");
    let mirror = parent.join("frankensim.git");
    write(&mirror.join("objects/info/keep"), "");
    init_mirror(&Git::default(), &mirror, "--object-format=sha1").expect("repairs");
    assert!(mirror.join("HEAD").is_file());
    assert!(mirror.join("objects/info/keep").is_file());
    assert!(!staging_left(&parent));
}

#[test]
fn golden_unreachable_is_unchecked_not_pass() {
    let t = tree(remote);
    let g = |_: &Path, _: &str, _: &str, _: &[&str]| {
        Err(Check::Unchecked(
            "cargo test for the golden: timed out after 900s".into(),
        ))
    };
    let o = run(&t, &g);
    assert!(o.findings.is_empty());
    assert_eq!((o.lifts[0].status, o.exit()), ("unchecked", 5));
}

/// A stand-in `cargo` (a shell script given as the program) for [`cargo_golden_via`]: the real spawn, wait and output
/// capture run, only the program differs.
///
/// A child `sh` writes and chmods the script, so no descriptor of this process ever has it open for writing: another
/// test thread's fork would inherit such a descriptor, and exec of the script then fails with ETXTBSY ("Text file
/// busy", os error 26; 1 of 6 `lifts::` runs on a Linux rch worker, 2026-12-04).
fn stand_in_cargo(tag: &str, body: &str) -> PathBuf {
    let p = tmp(tag).join("cargo");
    let st = std::process::Command::new("/bin/sh")
        .args([
            "-c",
            r#"printf '#!/bin/sh\n%s\n' "$2" > "$1" && chmod 755 "$1""#,
            "sh",
        ])
        .arg(&p)
        .arg(body)
        .status()
        .expect("sh");
    assert!(st.success(), "writing the stand-in cargo: {st}");
    p
}

fn golden_via(cargo: &Path) -> Result<String, Check> {
    cargo_golden_via(
        cargo.as_os_str(),
        Path::new("Cargo.toml"),
        "fixture-lift",
        "tests::golden",
        &[],
    )
}

#[test]
fn golden_build_limits_optimization_overrides_to_the_test_and_its_dependencies() {
    let core = "profile.test.package.fforest-core.opt-level=0";
    let verify = "profile.test.package.fforest-verify.opt-level=0";
    let xtask = "profile.dev.package.xtask.opt-level=0";
    for (krate, profiles) in [
        ("fforest-core", vec![core]),
        ("fforest-verify", vec![core, verify]),
        ("xtask", vec![xtask]),
        ("fforest-geo", vec![]),
        ("fixture-lift", vec![]),
    ] {
        let mut cmd = Command::new("cargo");
        golden_build(&mut cmd, krate);
        let mut want = vec!["test", "-j", "2"];
        for profile in profiles {
            want.extend(["--config", profile]);
        }
        assert_eq!(cmd.get_args().collect::<Vec<_>>(), want, "{krate}");
    }
}

#[test]
fn golden_build_runner_refusal_is_unchecked_not_drift() {
    // The rch refusal observed on mac-arm64-01 on 2026-12-03, which check-lifts used to report as 519 LiftDrift.
    let rch = stand_in_cargo(
        "runner-102",
        "echo '[RCH] remote required; refusing local fallback (no admissible workers: insufficient_total_slots=4)' >&2\nexit 102",
    );
    match golden_via(&rch) {
        Err(Check::Unchecked(m)) => {
            assert!(
                m.starts_with("the build runner stopped the golden's cargo (exit 102): cargo test failed before the golden ran: ")
                    && m.contains("[RCH] remote required"),
                "{m}"
            );
        }
        other => panic!("want Unchecked, got {other:?}"),
    }
    let killed = stand_in_cargo("runner-signal", "kill -9 $$");
    match golden_via(&killed) {
        Err(Check::Unchecked(m)) => assert!(
            m.starts_with("the build runner stopped the golden's cargo (signal): "),
            "{m}"
        ),
        other => panic!("want Unchecked, got {other:?}"),
    }
    // Unchecked rows exit 5 and raise no finding (golden_unreachable_is_unchecked_not_pass).
    let t = tree(remote);
    let g = |_: &Path, _: &str, _: &str, _: &[&str]| golden_via(&rch);
    let o = run(&t, &g);
    assert!(o.findings.is_empty(), "{:?}", o.findings);
    assert_eq!((o.lifts[0].status, o.exit()), ("unchecked", 5));
}

#[test]
fn golden_cargo_build_error_still_refuses_519() {
    let broken = stand_in_cargo(
        "cargo-101",
        "echo 'error[E0425]: cannot find value `x`' >&2\necho 'error: could not compile `fixture-lift`' >&2\nexit 101",
    );
    match golden_via(&broken) {
        Err(Check::Refused(m)) => assert!(
            m.starts_with("cargo test failed before the golden ran: ")
                && m.contains("could not compile `fixture-lift`"),
            "{m}"
        ),
        other => panic!("want Refused, got {other:?}"),
    }
    let t = tree(remote);
    let g = |_: &Path, _: &str, _: &str, _: &[&str]| golden_via(&broken);
    let o = run(&t, &g);
    has(
        &o,
        519,
        "L-01 golden `tests::golden`: cargo test failed before the golden ran",
    );
    // A passing stand-in run is still a pass through the same path.
    let passing = stand_in_cargo("cargo-0", &format!("printf '%s' '{ONE_OK}'"));
    assert_eq!(golden_via(&passing).expect("pass"), ONE_OK);
}

#[test]
fn cargo_failed_classifies_exits() {
    let m = || "m".to_owned();
    assert_eq!(cargo_failed(Some(101), m()), Check::Refused("m".into()));
    assert_eq!(cargo_failed(Some(0), m()), Check::Refused("m".into()));
    for c in [1, 2, 102, 103, 120, 124, 137] {
        assert_eq!(
            cargo_failed(Some(c), m()),
            Check::Unchecked(format!(
                "the build runner stopped the golden's cargo (exit {c}): m"
            ))
        );
    }
    assert_eq!(
        cargo_failed(None, m()),
        Check::Unchecked("the build runner stopped the golden's cargo (signal): m".into())
    );
}

// ------------------------------------------------------------------------------------------------ origins

#[test]
fn lift_file_path_unresolved_refuses_519() {
    let mut t = tree(remote);
    t.reg.lifts[0].files[0].path = "fs-a/src/lib.rs".into();
    let o = run(&t, &ok_golden);
    has(&o, 519, "`fs-a/src/lib.rs` does not resolve at");
}

#[test]
fn bundle_retrieval_fills_mirror() {
    let made = std::cell::RefCell::new(Vec::new());
    let t = tree(|o| {
        let scratch = tmp("bundle").join("x.bundle");
        git(
            &o.work,
            &["bundle", "create", scratch.to_str().expect("utf-8"), "main"],
        );
        let bytes = fs::read(&scratch).expect("bundle");
        let sha = hex_bytes(&sha256::hex(&bytes))
            .try_into()
            .expect("32 bytes");
        *made.borrow_mut() = bytes;
        Retrieval::Bundle {
            sha256: Sha256(sha),
            cas: Digest32([7; 32]),
        }
    });
    let bytes = made.into_inner();
    write(
        &t.root
            .join(pins::BUNDLES)
            .join(format!("{}.bundle", sha256::hex(&bytes))),
        &bytes,
    );
    let o = run(&t, &ok_golden);
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(o.lifts[0].status, "verified");
    assert!(t.root.join(ORIGINS).join("frankensim.git/HEAD").is_file());
}

#[test]
fn unverified_origin_reports_candidate() {
    let t = tree(|_| Retrieval::Unverified);
    let o = run(&t, &ok_golden);
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(o.lifts[0].status, "candidate");
    assert!(
        o.lifts[0].note.contains("P-10 Unverified pin")
            && o.lifts[0].note.contains("origin objects unavailable"),
        "{:?}",
        o.lifts[0]
    );
    assert!(
        !t.root.join(ORIGINS).exists(),
        "an Unverified pin fills no mirror"
    );
}

#[test]
fn unverified_with_origin_flag_is_candidate() {
    let t = tree(|_| Retrieval::Unverified);
    let o = evaluate(
        &t.root,
        &registry_bytes(&t.reg),
        &t.stack,
        Milestone::M0,
        &opts(&ok_golden, Some(t.origin.work.clone())),
    );
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(
        o.lifts[0].status, "candidate",
        "replayed from --origin, never a pass"
    );
    assert!(
        o.lifts[0].note.contains("replayed 1 files"),
        "{:?}",
        o.lifts[0]
    );
    // Drift is still caught at a candidate pin.
    let mut bytes = fs::read(t.root.join(TARGET)).expect("target");
    bytes[200] ^= 1;
    write(&t.root.join(TARGET), &bytes);
    let o = evaluate(
        &t.root,
        &registry_bytes(&t.reg),
        &t.stack,
        Milestone::M0,
        &opts(&ok_golden, Some(t.origin.work.clone())),
    );
    has(&o, 519, "at byte 200");
}

#[test]
fn rev_off_the_pin_refuses_519_and_no_row_is_candidate() {
    let mut t = tree(remote);
    t.reg.lifts[0].rev = full_id(&"1".repeat(40)).expect("rev");
    let o = run(&t, &ok_golden);
    has(
        &o,
        519,
        "is not a FMT-STACK-1 pin of `frankensim` (FF-SIM-00 ",
    );
    t.stack = lock(&[]);
    let o = run(&t, &ok_golden);
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(o.lifts[0].status, "candidate");
    assert!(
        o.lifts[0]
            .note
            .contains("no FMT-STACK-1 row for repo `frankensim` yet")
    );
}

// ------------------------------------------------------------------------------------------------ L-08

fn real_registry() -> LiftRegistry {
    parse(&fs::read(repo().join(REGISTRY)).expect("registry")).expect("decodes")
}

#[test]
fn l08_row_registered() {
    let reg = real_registry();
    let l08 = reg.lifts.iter().find(|l| l.id == "L-08").expect("L-08");
    assert_eq!(
        (l08.target.as_str(), l08.golden.as_str(), l08.unlock),
        ("xtask::blake3", "blake3_b3sum::golden_l08", Milestone::M0)
    );
    assert_eq!(
        pins::hex_id(&l08.rev),
        "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87"
    );
    assert_eq!(l08.files.len(), 1);
    assert_eq!(l08.files[0].path, "crates/fs-blake3/src/lib.rs");
    assert_eq!(
        l08.files[0].excluded_ranges,
        [(29, 29), (642, 761)],
        "`pub mod identity` at lib.rs:29 and the #[ignore]d timing A/B test at 642–761"
    );
}

/// Undo a header-first lift: drop the target's four header lines and put back, at its origin line, every line the
/// patch removes. The callers check the result against the pinned blob id, so a wrong rebuild cannot pass.
fn undo_lift(target: &[u8], patch: &[u8]) -> Vec<u8> {
    let p = parse_patch(patch).expect("the registered patch parses");
    let mut lines: Vec<Vec<u8>> = target
        .split_inclusive(|&b| b == b'\n')
        .skip(4)
        .map(<[u8]>::to_vec)
        .collect();
    for h in &p.hunks {
        let mut at = if h.old_len == 0 {
            h.old_start
        } else {
            h.old_start - 1
        };
        for (tag, text) in &h.lines {
            match tag {
                b'-' => {
                    lines.insert(at, text.clone());
                    at += 1;
                }
                b' ' => at += 1,
                _ => {}
            }
        }
    }
    lines.concat()
}

/// The origin rebuilt from the target by undoing L-08's registered patch.
pub(crate) fn l08_origin() -> Vec<u8> {
    let reg = real_registry();
    let f = &reg
        .lifts
        .iter()
        .find(|l| l.id == "L-08")
        .expect("L-08")
        .files[0];
    assert_eq!(f.edits.len(), 1, "L-08 has one patch");
    let patch =
        fs::read(repo().join(PATCHES).join(format!("{}.patch", f.edits[0]))).expect("patch");
    let target = fs::read(repo().join("crates/xtask/src/blake3.rs")).expect("target");
    undo_lift(&target, &patch)
}

#[test]
fn l08_replays_to_the_real_target() {
    let reg = real_registry();
    let f = &reg
        .lifts
        .iter()
        .find(|l| l.id == "L-08")
        .expect("L-08")
        .files[0];
    // A git blob id is the SHA-1 of the bytes: this rebuilt origin IS FrankenSim's blob at the pin.
    let origin = l08_origin();
    let mut object = format!("blob {}\0", origin.len()).into_bytes();
    object.extend_from_slice(&origin);
    assert_eq!(crate::sha1::hex(&object), pins::hex_id(&f.blob));
    let patches: Vec<Vec<u8>> = f
        .edits
        .iter()
        .map(|e| {
            let b = fs::read(repo().join(PATCHES).join(format!("{e}.patch"))).expect("patch");
            assert_eq!(&sha256::hex(&b), e, "the patch hashes to its name");
            b
        })
        .collect();
    let (path, bytes) = replay(&origin, &patches, &f.excluded_ranges).expect("replay");
    let target = fs::read(repo().join("crates/xtask/src/blake3.rs")).expect("target");
    assert_eq!(path, "crates/xtask/src/blake3.rs");
    assert_eq!(first_difference(&bytes, &target), None);
    // LICENSE sha256 read from the FrankenSim clone at f2cc89fb (`git show <rev>:LICENSE | shasum -a 256`).
    let licence = "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509";
    let h = header(
        "frankensim",
        &f.path,
        "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87",
        licence,
        "L-08",
        &f.excluded_ranges,
    );
    let text = String::from_utf8(target).expect("utf-8");
    assert_eq!(
        text.lines().take(4).collect::<Vec<_>>(),
        h.iter().map(String::as_str).collect::<Vec<_>>()
    );
}

#[test]
fn planted_xtask_blake3_byte_change_refuses_519() {
    // The e2e plants the byte in a copy and runs the real check; here the replay itself pins the offset.
    let reg = real_registry();
    let f = &reg
        .lifts
        .iter()
        .find(|l| l.id == "L-08")
        .expect("L-08")
        .files[0];
    let patches: Vec<Vec<u8>> = f
        .edits
        .iter()
        .map(|e| fs::read(repo().join(PATCHES).join(format!("{e}.patch"))).expect("patch"))
        .collect();
    let (_, bytes) = replay(&l08_origin(), &patches, &f.excluded_ranges).expect("replay");
    let mut planted = fs::read(repo().join("crates/xtask/src/blake3.rs")).expect("target");
    planted[5000] ^= 0x20;
    assert_eq!(first_difference(&bytes, &planted), Some(5000));
}

/// The real registry and lock, offline, in a fresh tree: FF-SIM-00's RemoteRef cannot be fetched, so every lift is
/// `unchecked`, nothing is refused, and the run exits 5 (it never passes). The fresh root keeps the outcome independent
/// of an origin mirror that a networked run may have filled under the repository's own `target/`; the networked run,
/// where every lift is `verified`, is check_lifts_e2e's and lift_e2e's.
#[test]
fn real_registry_offline_is_unchecked_and_never_passes() {
    let read = |rel: &str| fs::read(repo().join(rel)).expect(rel);
    let active =
        allowlist::parse_allowlist(allowlist::ALLOWLIST_TOML, &read(allowlist::ALLOWLIST_TOML))
            .expect("allowlist")
            .active;
    let golden = |_: &Path, _: &str, _: &str, _: &[&str]| -> Result<String, Check> {
        Err(Check::Refused(
            "no golden runs without origin objects".into(),
        ))
    };
    let o = evaluate(
        &analogue_tree(),
        &read(REGISTRY),
        &read(stack::LOCK),
        active,
        &opts(&golden, None),
    );
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(
        o.lifts
            .iter()
            .map(|l| (l.id.as_str(), l.status))
            .collect::<Vec<_>>(),
        [
            ("L-08", "unchecked"),
            ("L-01", "unchecked"),
            ("L-03", "unchecked"),
            ("L-02", "unchecked"),
            ("L-04", "unchecked"),
            ("L-06", "unchecked"),
            ("L-05", "unchecked")
        ]
    );
    assert_eq!(o.exit(), 5);
    assert!(
        report(&o)
            .contains("7 lifts (0 verified, 0 candidate, 7 unchecked), 5 analogues, 25 patches"),
        "{}",
        report(&o)
    );
}

/// Every lift's rev is FF-SIM-00's pin, retrieved from FrankenSim's `main` on its declared remote, and the pin's tree
/// is the tree each golden generator exported (`archive_tree`).
#[test]
fn real_lock_pins_every_lift_at_the_frankensim_remote_ref() {
    let lock = fs::read(repo().join(stack::LOCK)).expect("lock");
    let rows = stack::decode(&toml::parse(stack::LOCK, &lock).expect("parses"))
        .expect("decodes")
        .foundations;
    let reg = real_registry();
    assert_eq!(reg.lifts.len(), 7);
    for l in &reg.lifts {
        let PinMatch::Found(row, pin) = origin_pin(&rows, &l.origin, &l.rev) else {
            panic!("{}: no FMT-STACK-1 pin for its rev", l.id);
        };
        assert_eq!(row.id, "FF-SIM-00", "{}", l.id);
        assert_eq!(
            pin.retrieval,
            Retrieval::RemoteRef {
                remote: "https://github.com/Dicklesworthstone/frankensim.git".into(),
                refname: "refs/heads/main".into(),
            },
            "{}",
            l.id
        );
        assert_eq!(
            pins::hex_id(&pin.tree),
            "a74928e5e67135f4d5436ccd67fbb3fb20f8fc0b"
        );
    }
    for id in ["L-01", "L-02", "L-03", "L-04", "L-05", "L-06"] {
        assert!(
            String::from_utf8_lossy(&golden_file(id, "generator.json"))
                .contains("\"archive_tree\":\"a74928e5e67135f4d5436ccd67fbb3fb20f8fc0b\""),
            "{id}"
        );
    }
}

// ------------------------------------------------------------------------------------------------ analogues

#[test]
fn five_analogue_rows_seeded() {
    let reg = real_registry();
    let got: Vec<(&str, &str, Option<Milestone>)> = reg
        .analogues
        .iter()
        .map(|a| (a.id.as_str(), a.target.as_str(), a.unlock))
        .collect();
    assert_eq!(
        got,
        [
            ("A-01", "fforest-claim::claim", Some(Milestone::M0)),
            ("A-02", "fforest-hazard::contrast", Some(Milestone::M2)),
            ("A-03", "fforest-growth::inventory", Some(Milestone::M0)),
            ("A-04", "fforest-market::value", Some(Milestone::M0)),
            ("A-05", "none", None),
        ]
    );
}

#[test]
fn m0_analogue_citations_written() {
    for (id, target, contract) in [
        (
            "A-01",
            "fforest-claim::claim",
            "crates/fforest-claim/CONTRACT.md",
        ),
        (
            "A-03",
            "fforest-growth::inventory",
            "crates/fforest-growth/src/inventory/CONTRACT.md",
        ),
        (
            "A-04",
            "fforest-market::value",
            "crates/fforest-market/src/value/CONTRACT.md",
        ),
        ("L-08", "xtask::blake3", "crates/xtask/CONTRACT.md"),
        (
            "L-01",
            "fforest-core::lift::hash",
            "crates/fforest-core/CONTRACT.md",
        ),
    ] {
        assert_eq!(
            target_contract(&repo(), target).as_deref(),
            Some(contract),
            "{id}"
        );
        let text = fs::read_to_string(repo().join(contract)).expect("contract");
        assert!(
            tokens(&text).iter().any(|(_, t)| t == id),
            "{contract} cites {id}"
        );
    }
}

/// A tree with the real registry, the CONTRACT.md files of every M0 target (lift and analogue), and their crate
/// manifests.
fn analogue_tree() -> PathBuf {
    let root = tmp("analogues");
    for rel in [
        "crates/fforest-core/CONTRACT.md",
        "crates/fforest-core/Cargo.toml",
        "crates/fforest-verify/CONTRACT.md",
        "crates/fforest-verify/Cargo.toml",
        "crates/fforest-claim/CONTRACT.md",
        "crates/fforest-claim/Cargo.toml",
        "crates/fforest-growth/src/inventory/CONTRACT.md",
        "crates/fforest-growth/Cargo.toml",
        "crates/fforest-market/src/value/CONTRACT.md",
        "crates/fforest-market/Cargo.toml",
        "crates/xtask/CONTRACT.md",
        "crates/xtask/Cargo.toml",
    ] {
        write(&root.join(rel), fs::read(repo().join(rel)).expect(rel));
    }
    root
}

#[test]
fn analogue_uncited_at_active_unlock_refuses_525() {
    let root = analogue_tree();
    let p = root.join("crates/fforest-growth/src/inventory/CONTRACT.md");
    write(
        &p,
        fs::read_to_string(&p)
            .expect("contract")
            .replace("A-03", "the EVPI analogue"),
    );
    let (f, _) = judge_citations(&root, &real_registry(), Milestone::M0);
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(
        f[0].to_string(),
        "FFOREST-REF-525 ContractIncomplete: registries/lifts.toml A-03 (analogue, unlock M0, active M0): \
         crates/fforest-growth/src/inventory/CONTRACT.md does not cite A-03"
    );
}

#[test]
fn analogue_not_yet_unlocked_needs_no_citation() {
    let (f, notes) = judge_citations(&analogue_tree(), &real_registry(), Milestone::M0);
    assert!(
        f.is_empty(),
        "A-02 (M2) and A-05 (none) need no citation at M0: {f:#?}"
    );
    assert!(
        notes.contains(
            &"analogue A-02 fforest-hazard::contrast unlock M2: not yet unlocked (active M0)"
                .to_owned()
        )
    );
    // At M2 A-02 must be cited, and its crate does not exist yet.
    let (f, _) = judge_citations(&analogue_tree(), &real_registry(), Milestone::M2);
    assert!(
        f.iter()
            .any(|x| x.message == "target `fforest-hazard::contrast` names no crate in the tree"),
        "{f:#?}"
    );
}

#[test]
fn citation_tokens_need_word_boundaries() {
    let t = "L-08, A-01…A-05; GATE-A-01 XL-08 L-080 A-1 (L-02)\nA-04.";
    let got: Vec<(u32, String)> = tokens(t);
    assert_eq!(
        got,
        [
            (1, "L-08".into()),
            (1, "A-01".into()),
            (1, "A-05".into()),
            (1, "L-02".into()),
            (2, "A-04".into())
        ]
    );
}

// ------------------------------------------------------------------------------------------------ property

#[test]
fn property_replay_is_deterministic_and_every_flip_is_found() {
    // Seed 0x00FF_0017: random origins of 5..40 lines, one header patch dropping a random excluded line; replay twice
    // gives identical bytes, and flipping any byte of the target is reported at that offset.
    let mut state = 0x00FF_0017_u64;
    for _ in 0..40 {
        let n = 5 + (splitmix(&mut state) % 36) as usize;
        let lines: Vec<String> = (0..n)
            .map(|i| format!("line {i} {:x}\n", splitmix(&mut state) % 1000))
            .collect();
        let origin = lines.concat();
        let x = 1 + (splitmix(&mut state) % n as u64) as usize;
        let h = header(
            "frankensim",
            "crates/p.rs",
            "r",
            "l",
            "L-09",
            &[(x as u32, x as u32)],
        );
        let mut patch = format!(
            "--- a/crates/p.rs\n+++ b/t/src/p.rs\n@@ -1,{n} +1,{} @@\n",
            n + 3
        );
        for l in &h {
            patch.push_str(&format!("+{l}\n"));
        }
        for (i, l) in lines.iter().enumerate() {
            patch.push(if i + 1 == x { '-' } else { ' ' });
            patch.push_str(l);
        }
        let once = replay(
            origin.as_bytes(),
            &[patch.clone().into_bytes()],
            &[(x as u32, x as u32)],
        )
        .expect("replay");
        let twice = replay(
            origin.as_bytes(),
            &[patch.into_bytes()],
            &[(x as u32, x as u32)],
        )
        .expect("replay");
        assert_eq!(once, twice);
        let k = (splitmix(&mut state) % once.1.len() as u64) as usize;
        let mut flipped = once.1.clone();
        flipped[k] ^= 1 + (splitmix(&mut state) % 255) as u8;
        assert_eq!(first_difference(&once.1, &flipped), Some(k));
    }
}

// ------------------------------------------------------------------------------- origin_generator (B3D-WP-14-60)

fn gen_row(id: &str) -> LiftRow {
    LiftRow {
        id: id.into(),
        origin: "frankensim".into(),
        rev: full_id("f2cc89fb856c8a187c5ff93f786ab399ffb9fa87").expect("rev"),
        target: "fforest-core::lift::hash".into(),
        golden: "lift::golden::l01_blake3_matches_origin".into(),
        unlock: Milestone::M0,
        files: vec![],
    }
}

/// A tree with an `fforest-core` crate whose L-01 golden directory holds `origin` and the generator.json `generator`
/// makes from origin's BLAKE3 (none when it returns an empty string).
fn gen_tree(origin: &[u8], generator: &dyn Fn(&str) -> String) -> PathBuf {
    let root = tmp("gen");
    write(
        &root.join("crates/fforest-core/Cargo.toml"),
        "[package]\nname = \"fforest-core\"\n",
    );
    let dir = root
        .join("crates/fforest-core")
        .join(GOLDEN_DIR)
        .join("L-01");
    write(&dir.join("inputs.json"), "{}");
    write(&dir.join("origin.json"), origin);
    let g = generator(&blake3::hash_bytes(origin).to_hex());
    if !g.is_empty() {
        write(&dir.join("generator.json"), g);
    }
    root
}

fn generator_json(digest: &str) -> String {
    format!(
        "{{\"archive_tree\":\"{}\",\"argv\":[\"bash\",\"crates/xtask/golden_gen/run.sh\",\"L-01\"],\"stdout_blake3\":\"{digest}\",\"toolchain\":\"nightly-2026-07-06\"}}",
        "a".repeat(40)
    )
}

fn judged(root: &Path) -> (GeneratorRow, Option<Finding>) {
    judge_generator(root, &gen_row("L-01")).expect("a corpus, so a row")
}

#[test]
fn generator_row_met_when_digest_is_origin_json() {
    let root = gen_tree(b"{\"hash_bytes\":[]}", &generator_json);
    let (row, f) = judged(&root);
    assert_eq!(row.id, "L-01/origin_generator");
    assert_eq!(
        row.stdout_blake3,
        blake3::hash_bytes(b"{\"hash_bytes\":[]}").to_hex()
    );
    assert!(row.met && f.is_none(), "{f:?}");
}

#[test]
fn generator_digest_mismatch_unmet_519() {
    let root = gen_tree(b"{\"hash_bytes\":[]}", &|_| generator_json(&"0".repeat(64)));
    let (row, f) = judged(&root);
    assert!(!row.met);
    let f = f.expect("a finding");
    assert_eq!(f.code, LIFT_DRIFT);
    assert!(
        f.message.contains("not origin.json's BLAKE3"),
        "{}",
        f.message
    );
}

#[test]
fn generator_not_canonical_or_wrong_keys_unmet_519() {
    let spaced = |d: &str| generator_json(d).replace(",\"argv\"", ", \"argv\"");
    let extra =
        |d: &str| generator_json(d).replace("{\"archive_tree\"", "{\"a\":1,\"archive_tree\"");
    let missing = |d: &str| format!("{{\"stdout_blake3\":\"{d}\"}}");
    let bad_tree = |d: &str| generator_json(d).replace(&"a".repeat(40), "abc");
    let empty_argv = |d: &str| {
        generator_json(d).replace(
            "[\"bash\",\"crates/xtask/golden_gen/run.sh\",\"L-01\"]",
            "[]",
        )
    };
    for (case, make, needle) in [
        (
            "whitespace",
            &spaced as &dyn Fn(&str) -> String,
            "canonical P-8",
        ),
        ("extra key", &extra, "want exactly"),
        ("missing keys", &missing, "want exactly"),
        ("short tree", &bad_tree, "archive_tree"),
        ("empty argv", &empty_argv, "argv"),
    ] {
        let (row, f) = judged(&gen_tree(b"{}", make));
        let f = f.unwrap_or_else(|| panic!("{case}: no finding"));
        assert!(
            !row.met && f.code == LIFT_DRIFT && f.message.contains(needle),
            "{case}: {}",
            f.message
        );
    }
}

#[test]
fn generator_missing_unmet_519() {
    let (row, f) = judged(&gen_tree(b"{}", &|_| String::new()));
    assert!(!row.met && f.is_some_and(|f| f.message.contains("B3D-WP-14-60")));
}

#[test]
fn no_corpus_no_generator_row() {
    let root = tmp("gen-none");
    write(
        &root.join("crates/fforest-core/Cargo.toml"),
        "[package]\nname = \"fforest-core\"\n",
    );
    assert!(judge_generator(&root, &gen_row("L-01")).is_none());
}

#[test]
fn generator_rows_in_json_report() {
    let o = Outcome {
        generators: vec![GeneratorRow {
            id: "L-01/origin_generator".into(),
            argv: r#"["generate","L-01"]"#.into(),
            stdout_blake3: "0".repeat(64),
            met: true,
        }],
        ..Outcome::default()
    };
    let text = String::from_utf8(json_report(&o)).expect("utf-8");
    assert!(text.contains(&format!(
        "\"results\":[[\"L-01/origin_generator\",\"{}\",true]]",
        "0".repeat(64)
    )));
    assert!(report(&o).contains("result L-01/origin_generator"));
}

// ------------------------------------------------------- the committed L-01 / L-03 corpora (BD-440, BD-442)

fn real_lift(id: &str) -> LiftRow {
    parse(&fs::read(repo().join(REGISTRY)).expect("lifts.toml"))
        .expect("lifts.toml parses")
        .lifts
        .into_iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("no {id} row"))
}

/// A committed golden file of lift `id`, read from its row's target crate.
fn golden_file(id: &str, name: &str) -> Vec<u8> {
    let row = real_lift(id);
    let krate = row.target.split("::").next().expect("a target crate");
    let (dir, _) = crate_location(&repo(), krate).expect("the target crate is in the tree");
    let p = repo().join(dir).join(GOLDEN_DIR).join(id).join(name);
    fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn golden_files_p8_canonical(id: &str) {
    for name in ["inputs.json", "origin.json", "generator.json"] {
        let bytes = golden_file(id, name);
        let v = p8::decode(&bytes).unwrap_or_else(|e| panic!("{id}/{name}: {e}"));
        assert_eq!(
            p8::encode(&v).expect("encodes"),
            bytes,
            "{id}/{name} re-encodes to itself"
        );
    }
}

#[test]
fn l01_golden_files_p8_canonical() {
    golden_files_p8_canonical("L-01");
}

#[test]
fn l03_golden_files_p8_canonical() {
    golden_files_p8_canonical("L-03");
}

#[test]
fn l01_vector_file_sha256_pinned() {
    // The official BLAKE3 test_vectors.json (35 cases), every hash and derive_key output checked against
    // b3sum 1.8.7 when it was vendored.
    assert_eq!(
        sha256::hex(&golden_file("L-01", "test_vectors.json")),
        "dcb91ea8accc77e6d6e632af7cdc1a99a9f3ae78cf648da595c7d064db32f624"
    );
}

fn generator_json_matches_origin(id: &str) {
    let (row, f) = judge_generator(&repo(), &real_lift(id)).expect("a committed corpus");
    assert_eq!(row.id, format!("{id}/origin_generator"));
    assert!(row.met && f.is_none(), "{f:?}");
    assert_eq!(
        row.stdout_blake3,
        blake3::hash_bytes(&golden_file(id, "origin.json")).to_hex()
    );
    let generator = String::from_utf8(golden_file(id, "generator.json")).expect("utf-8");
    assert!(generator.contains(&format!(
        "\"argv\":[\"bash\",\"crates/xtask/golden_gen/run.sh\",\"{id}\"]"
    )));
    assert!(generator.contains("\"toolchain\":\"nightly-2026-07-06\""));
}

#[test]
fn l01_generator_json_matches_origin() {
    generator_json_matches_origin("L-01");
}

#[test]
fn l03_generator_json_matches_origin() {
    generator_json_matches_origin("L-03");
}

// ----------------------------------------------------------------------------------------------- L-02 (BD-441)

/// L-02's files in row order: origin path, target path, patch count (header, then path rewrites when the file has any).
const L02_FILES: [(&str, &str, usize); 5] = [
    (
        "crates/fs-math/src/det.rs",
        "crates/fforest-core/src/lift/det.rs",
        2,
    ),
    (
        "crates/fs-math/src/det/extended.rs",
        "crates/fforest-core/src/lift/det/extended.rs",
        2,
    ),
    (
        "crates/fs-math/src/dd.rs",
        "crates/fforest-core/src/lift/dd.rs",
        2,
    ),
    (
        "crates/fs-math/src/eft.rs",
        "crates/fforest-core/src/lift/eft.rs",
        1,
    ),
    (
        "crates/fs-math/src/payne.rs",
        "crates/fforest-core/src/lift/payne.rs",
        2,
    ),
];

#[test]
fn l02_row_registered() {
    let r = real_lift("L-02");
    assert_eq!(
        (r.target.as_str(), r.golden.as_str(), r.unlock),
        (
            "fforest-core::lift::det",
            "lift::golden::l02_det_matches_origin",
            Milestone::M0
        )
    );
    assert_eq!(
        pins::hex_id(&r.rev),
        "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87"
    );
    assert_eq!(
        r.files
            .iter()
            .map(|f| (f.path.as_str(), f.edits.len()))
            .collect::<Vec<_>>(),
        L02_FILES.map(|(o, _, n)| (o, n))
    );
    assert!(r.files.iter().all(|f| f.excluded_ranges.is_empty()));
}

fn file_patches(f: &LiftFile) -> Vec<Vec<u8>> {
    f.edits
        .iter()
        .map(|e| {
            let b = fs::read(repo().join(PATCHES).join(format!("{e}.patch"))).expect("patch");
            assert_eq!(&sha256::hex(&b), e, "the patch hashes to its name");
            b
        })
        .collect()
}

/// A patch read backwards: its new side becomes the old one.
fn reversed(p: &Patch) -> Patch {
    let flip = |t: u8| match t {
        b'+' => b'-',
        b'-' => b'+',
        t => t,
    };
    Patch {
        old_path: p.new_path.clone(),
        new_path: p.old_path.clone(),
        hunks: p
            .hunks
            .iter()
            .map(|h| Hunk {
                old_start: h.new_start,
                old_len: h.new_len,
                new_start: h.old_start,
                new_len: h.old_len,
                lines: h.lines.iter().map(|(t, l)| (flip(*t), l.clone())).collect(),
            })
            .collect(),
    }
}

/// Each target undone through its patches (last first) is the origin blob the row pins, and replaying the patches
/// forward gives the target back, header included.
#[test]
fn l02_replays_to_the_real_targets() {
    let r = real_lift("L-02");
    for (f, (_, target_path, _)) in r.files.iter().zip(L02_FILES) {
        let patches = file_patches(f);
        let target = fs::read(repo().join(target_path)).expect("target");
        let mut lines = origin_lines(&target);
        for p in patches.iter().rev() {
            let p = parse_patch(p).expect("parses");
            lines = apply(&lines, &reversed(&p)).expect("the reversed patch applies");
        }
        let origin: Vec<u8> = lines.into_iter().flat_map(|(l, _)| l).collect();
        // A git blob id is SHA-1 over `blob <length>\0` and the bytes: this rebuilt origin IS FrankenSim's blob at the
        // pin.
        let mut object = format!("blob {}\0", origin.len()).into_bytes();
        object.extend_from_slice(&origin);
        assert_eq!(
            crate::sha1::hex(&object),
            pins::hex_id(&f.blob),
            "{}",
            f.path
        );
        let (path, bytes) = replay(&origin, &patches, &f.excluded_ranges).expect("replay");
        assert_eq!(path, target_path);
        assert_eq!(first_difference(&bytes, &target), None, "{}", f.path);
        let h = header(
            "frankensim",
            &f.path,
            &pins::hex_id(&r.rev),
            "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509",
            "L-02",
            &[],
        );
        let text = String::from_utf8(target).expect("utf-8");
        assert_eq!(
            text.lines().take(4).collect::<Vec<_>>(),
            h.iter().map(String::as_str).collect::<Vec<_>>()
        );
    }
}

/// B3D-WP-14-02: each file's first patch only adds the four header lines; its second (when present) only turns
/// `crate::X` paths into `crate::lift::X`, line for line, and nothing else differs from the origin.
#[test]
fn l02_patches_prefix_only() {
    let r = real_lift("L-02");
    let mut rewrites = 0;
    for f in &r.files {
        let patches = file_patches(f);
        let head = parse_patch(&patches[0]).expect("header patch");
        assert_eq!(head.hunks.len(), 1, "{}", f.path);
        let lines = &head.hunks[0].lines;
        assert!(lines.iter().all(|(t, _)| *t != b'-'), "{}", f.path);
        let added: Vec<&Vec<u8>> = lines
            .iter()
            .filter(|(t, _)| *t == b'+')
            .map(|(_, l)| l)
            .collect();
        assert_eq!(added.len(), 4, "{}", f.path);
        assert!(added[0].starts_with(b"//! Provenance: frankensim "));
        for p in &patches[1..] {
            for h in &parse_patch(p).expect("rewrite patch").hunks {
                let side = |tag: u8| -> Vec<String> {
                    h.lines
                        .iter()
                        .filter(|(t, _)| *t == tag)
                        .map(|(_, l)| String::from_utf8(l.clone()).expect("utf-8"))
                        .collect()
                };
                let (minus, plus) = (side(b'-'), side(b'+'));
                assert_eq!(
                    minus.len(),
                    plus.len(),
                    "{}: a hunk adds or drops lines",
                    f.path
                );
                for (m, p) in minus.iter().zip(&plus) {
                    assert_ne!(m, p);
                    assert_eq!(
                        &p.replace("crate::lift::", "crate::"),
                        m,
                        "{}: {p:?}",
                        f.path
                    );
                    rewrites += p.matches("crate::lift::").count();
                }
            }
        }
    }
    // det.rs 15 (payne ×4, dd ×10, eft ×1), det/extended.rs 2, dd.rs 1, payne.rs 1.
    assert_eq!(rewrites, 19);
}

#[test]
fn l02_golden_files_p8_canonical() {
    golden_files_p8_canonical("L-02");
}

#[test]
fn l02_generator_json_matches_origin() {
    generator_json_matches_origin("L-02");
}

/// A planted generator.json whose stdout_blake3 is not origin.json's makes the `L-02/origin_generator` row unmet (519).
#[test]
fn l02_generator_mismatch_unmet_519() {
    let root = tmp("gen-l02");
    write(
        &root.join("crates/fforest-core/Cargo.toml"),
        "[package]\nname = \"fforest-core\"\n",
    );
    let dir = root
        .join("crates/fforest-core")
        .join(GOLDEN_DIR)
        .join("L-02");
    for name in ["inputs.json", "origin.json"] {
        write(&dir.join(name), golden_file("L-02", name));
    }
    let digest = blake3::hash_bytes(&golden_file("L-02", "origin.json")).to_hex();
    let g = String::from_utf8(golden_file("L-02", "generator.json")).expect("utf-8");
    assert!(g.contains(&digest));
    write(
        &dir.join("generator.json"),
        g.replace(&digest, &"0".repeat(64)),
    );
    let (row, f) = judge_generator(&root, &real_lift("L-02")).expect("a corpus, so a row");
    assert_eq!(row.id, "L-02/origin_generator");
    assert!(!row.met);
    assert_eq!(f.expect("a finding").code, LIFT_DRIFT);
}

// ----------------------------------------------------------------------------------------------- L-04 (BD-443)

/// L-04's files in row order: origin path, target path, patch count (header; then lib.rs's `det` rewrite and test
/// module removal, bernoulli.rs's `det` rewrite, hardening.rs's two path rewrites).
const L04_FILES: [(&str, &str, usize); 3] = [
    (
        "crates/fs-eproc/src/lib.rs",
        "crates/fforest-verify/src/monitors/eproc.rs",
        3,
    ),
    (
        "crates/fs-eproc/src/bernoulli.rs",
        "crates/fforest-verify/src/monitors/eproc/bernoulli.rs",
        2,
    ),
    (
        "crates/fs-eproc/src/hardening.rs",
        "crates/fforest-verify/src/monitors/eproc/hardening.rs",
        2,
    ),
];

#[test]
fn l04_row_registered() {
    let r = real_lift("L-04");
    assert_eq!(
        (r.target.as_str(), r.golden.as_str(), r.unlock),
        (
            "fforest-verify::monitors::eproc",
            "monitors::eproc_golden::l04_paths_match_origin",
            Milestone::M0
        )
    );
    assert_eq!(
        pins::hex_id(&r.rev),
        "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87"
    );
    assert_eq!(
        r.files
            .iter()
            .map(|f| (f.path.as_str(), f.edits.len()))
            .collect::<Vec<_>>(),
        L04_FILES.map(|(o, _, n)| (o, n))
    );
    assert_eq!(
        r.files
            .iter()
            .map(|f| f.excluded_ranges.clone())
            .collect::<Vec<_>>(),
        [vec![(506, 842)], vec![], vec![]]
    );
}

/// Each target undone through its patches (last first) is the origin blob the row pins (lib.rs's removed test module
/// comes back from its patch), and replaying the patches forward under the row's excluded range gives the target back,
/// header included.
#[test]
fn l04_replays_to_the_real_targets() {
    let r = real_lift("L-04");
    for (f, (_, target_path, _)) in r.files.iter().zip(L04_FILES) {
        let patches = file_patches(f);
        let target = fs::read(repo().join(target_path)).expect("target");
        let mut lines = origin_lines(&target);
        for p in patches.iter().rev() {
            let p = parse_patch(p).expect("parses");
            lines = apply(&lines, &reversed(&p)).expect("the reversed patch applies");
        }
        let origin: Vec<u8> = lines.into_iter().flat_map(|(l, _)| l).collect();
        let mut object = format!("blob {}\0", origin.len()).into_bytes();
        object.extend_from_slice(&origin);
        assert_eq!(
            crate::sha1::hex(&object),
            pins::hex_id(&f.blob),
            "{}",
            f.path
        );
        let (path, bytes) = replay(&origin, &patches, &f.excluded_ranges).expect("replay");
        assert_eq!(path, target_path);
        assert_eq!(first_difference(&bytes, &target), None, "{}", f.path);
        let h = header(
            "frankensim",
            &f.path,
            &pins::hex_id(&r.rev),
            "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509",
            "L-04",
            &f.excluded_ranges,
        );
        let text = String::from_utf8(target).expect("utf-8");
        assert_eq!(
            text.lines().take(4).collect::<Vec<_>>(),
            h.iter().map(String::as_str).collect::<Vec<_>>()
        );
    }
}

/// No origin line of lib.rs 506–842 survives: the target is the header, then origin lines 1–505 (line 32 rewritten),
/// and nothing after.
#[test]
fn l04_excluded_absent() {
    let r = real_lift("L-04");
    let f = &r.files[0];
    let patches = file_patches(f);
    let target = fs::read(repo().join(L04_FILES[0].1)).expect("target");
    let mut lines = origin_lines(&target);
    for p in patches.iter().rev() {
        lines = apply(&lines, &reversed(&parse_patch(p).expect("parses"))).expect("applies");
    }
    let origin: Vec<Vec<u8>> = lines.into_iter().map(|(l, _)| l).collect();
    assert_eq!(origin.len(), 842);
    assert_eq!(origin[505], b"#[cfg(test)]\n");
    let target: Vec<&[u8]> = target.split_inclusive(|&b| b == b'\n').collect();
    assert_eq!(target.len(), 4 + 505);
    for (n, (o, t)) in origin[..505].iter().zip(&target[4..]).enumerate() {
        if n + 1 == 32 {
            assert_eq!(
                (o.as_slice(), *t),
                (
                    b"use fs_math::det;\n".as_slice(),
                    b"use fforest_core::lift::det;\n".as_slice()
                )
            );
        } else {
            assert_eq!(o.as_slice(), *t, "origin line {}", n + 1);
        }
    }
}

/// The hunk text of a rewrite patch: its (removed, added) line pairs.
fn rewrites(patch: &[u8]) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for h in &parse_patch(patch).expect("rewrite patch").hunks {
        let side = |tag: u8| -> Vec<String> {
            h.lines
                .iter()
                .filter(|(t, _)| *t == tag)
                .map(|(_, l)| String::from_utf8(l.clone()).expect("utf-8"))
                .collect()
        };
        let (minus, plus) = (side(b'-'), side(b'+'));
        assert_eq!(
            minus.len(),
            plus.len(),
            "a rewrite hunk adds or drops lines"
        );
        pairs.extend(minus.into_iter().zip(plus));
    }
    pairs
}

/// B3D-WP-14-02: the patches carry the header, the three `fs_math::det` → `fforest_core::lift::det` rewrites, the
/// hardening.rs `crate::` → `super::` rewrite and lib.rs's 506–842 removal, and nothing else.
#[test]
fn l04_patches_declared_transforms_only() {
    let r = real_lift("L-04");
    let mut det_rewrites = Vec::new();
    for (k, f) in r.files.iter().enumerate() {
        let patches = file_patches(f);
        let head = parse_patch(&patches[0]).expect("header patch");
        assert_eq!(head.hunks.len(), 1, "{}", f.path);
        let lines = &head.hunks[0].lines;
        assert!(lines.iter().all(|(t, _)| *t != b'-'), "{}", f.path);
        assert_eq!(
            lines.iter().filter(|(t, _)| *t == b'+').count(),
            4,
            "{}",
            f.path
        );
        for (m, p) in rewrites(&patches[1]) {
            if m.contains("fs_math::det") {
                assert_eq!(
                    p,
                    m.replace("fs_math::det", "fforest_core::lift::det"),
                    "{}",
                    f.path
                );
                det_rewrites.push((k, m));
            } else {
                assert_eq!(
                    (k, p.replacen("use super::", "use crate::", 1)),
                    (2, m),
                    "{}",
                    f.path
                );
            }
        }
        if k == 0 {
            let cut = parse_patch(&patches[2]).expect("removal patch");
            assert_eq!(cut.hunks.len(), 1);
            let removed = cut.hunks[0]
                .lines
                .iter()
                .filter(|(t, _)| *t == b'-')
                .count();
            let added = cut.hunks[0]
                .lines
                .iter()
                .filter(|(t, _)| *t == b'+')
                .count();
            assert_eq!((removed, added), (842 - 506 + 1, 0));
        }
    }
    assert_eq!(
        det_rewrites,
        [
            (0, "use fs_math::det;\n".to_owned()),
            (1, "use fs_math::det;\n".to_owned()),
            (
                2,
                "        let drifted = log_e >= -fs_math::det::ln(self.alpha);\n".to_owned()
            )
        ]
    );
}

/// hardening.rs:23's hunk changes only `crate::` to `super::` (crate is now fforest-verify).
#[test]
fn l04_hardening_use_crate_becomes_super() {
    let r = real_lift("L-04");
    let pairs = rewrites(&file_patches(&r.files[2])[1]);
    let (m, p) = pairs
        .iter()
        .find(|(m, _)| m.starts_with("use crate::"))
        .expect("the use line's hunk");
    assert_eq!(
        m,
        "use crate::{BettingEProcess, assert_valid_alpha, combine_average, e_benjamini_hochberg};\n"
    );
    assert_eq!(p, &m.replacen("use crate::", "use super::", 1));
}

#[test]
fn l04_golden_files_p8_canonical() {
    golden_files_p8_canonical("L-04");
}

#[test]
fn l04_generator_json_matches_origin() {
    generator_json_matches_origin("L-04");
}

/// A planted generator.json whose stdout_blake3 is not origin.json's makes the `L-04/origin_generator` row unmet (519).
#[test]
fn l04_generator_mismatch_unmet_519() {
    let root = tmp("gen-l04");
    write(
        &root.join("crates/fforest-verify/Cargo.toml"),
        "[package]\nname = \"fforest-verify\"\n",
    );
    let dir = root
        .join("crates/fforest-verify")
        .join(GOLDEN_DIR)
        .join("L-04");
    for name in ["inputs.json", "origin.json"] {
        write(&dir.join(name), golden_file("L-04", name));
    }
    let digest = blake3::hash_bytes(&golden_file("L-04", "origin.json")).to_hex();
    let g = String::from_utf8(golden_file("L-04", "generator.json")).expect("utf-8");
    assert!(g.contains(&digest));
    write(
        &dir.join("generator.json"),
        g.replace(&digest, &"0".repeat(64)),
    );
    let (row, f) = judge_generator(&root, &real_lift("L-04")).expect("a corpus, so a row");
    assert_eq!(row.id, "L-04/origin_generator");
    assert!(!row.met);
    assert_eq!(f.expect("a finding").code, LIFT_DRIFT);
}

// ----------------------------------------------------------------------------------------------- L-06 (BD-445)

const L06_TARGET: &str = "crates/fforest-core/src/lift/qmc.rs";
/// The kept origin lines at the pin: `MAX_SOBOL_DIM` (30–31) and `JOE_KUO`, `BITS`, `Sobol` and `owen_scramble`
/// (47–217).
const L06_KEPT: [(u32, u32); 2] = [(30, 31), (47, 217)];
/// The origin's `owen_scramble` lines the re-key patch changes: the `StreamKey` construction (200–204, removed) and the
/// `Stream::at` draw (212, rewritten).
const L06_STREAM_KEY: (usize, usize) = (200, 204);
const L06_DRAW: usize = 212;

/// qmc.rs at the pin: the target with both registered patches undone, last first.
fn l06_origin() -> Vec<Vec<u8>> {
    let r = real_lift("L-06");
    let mut lines = origin_lines(&fs::read(repo().join(L06_TARGET)).expect("target"));
    for p in file_patches(&r.files[0]).iter().rev() {
        lines = apply(&lines, &reversed(&parse_patch(p).expect("parses"))).expect("applies");
    }
    lines.into_iter().map(|(l, _)| l).collect()
}

#[test]
fn l06_row_registered() {
    let r = real_lift("L-06");
    assert_eq!(
        (r.target.as_str(), r.golden.as_str(), r.unlock),
        (
            "fforest-core::lift::qmc",
            "lift::golden::l06_sobol_matches_origin",
            Milestone::M0
        )
    );
    assert_eq!(
        pins::hex_id(&r.rev),
        "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87"
    );
    assert_eq!(r.files.len(), 1);
    let f = &r.files[0];
    assert_eq!(
        (f.path.as_str(), pins::hex_id(&f.blob), f.edits.len()),
        (
            "crates/fs-rand/src/qmc.rs",
            "85b397a29245f21ffc314961024bb3fd81645f30".to_owned(),
            2
        )
    );
    assert_eq!(f.excluded_ranges, [(1, 29), (32, 46), (218, 972)]);
}

/// The target undone through its two patches (last first) is the blob the row pins, and replaying them forward under
/// the row's excluded ranges gives the target back, header included.
#[test]
fn l06_replays_to_the_real_target() {
    let r = real_lift("L-06");
    let f = &r.files[0];
    let origin: Vec<u8> = l06_origin().concat();
    let mut object = format!("blob {}\0", origin.len()).into_bytes();
    object.extend_from_slice(&origin);
    assert_eq!(crate::sha1::hex(&object), pins::hex_id(&f.blob));
    let target = fs::read(repo().join(L06_TARGET)).expect("target");
    let (path, bytes) = replay(&origin, &file_patches(f), &f.excluded_ranges).expect("replay");
    assert_eq!(path, L06_TARGET);
    assert_eq!(first_difference(&bytes, &target), None);
    let h = header(
        "frankensim",
        &f.path,
        &pins::hex_id(&r.rev),
        "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509",
        "L-06",
        &f.excluded_ranges,
    );
    let text = String::from_utf8(target).expect("utf-8");
    assert_eq!(
        text.lines().take(4).collect::<Vec<_>>(),
        h.iter().map(String::as_str).collect::<Vec<_>>()
    );
    assert_eq!(
        h[3],
        "//! Excluded: 1\u{2013}29, 32\u{2013}46, 218\u{2013}972"
    );
}

/// The excluded ranges are the complement of the kept lines 30–31 and 47–217 in the 972-line origin, and the target is
/// the header and then exactly the kept lines, except `owen_scramble`'s `StreamKey` construction (gone) and its draw
/// (re-keyed).
#[test]
fn l06_excluded_ranges_complement_kept() {
    let r = real_lift("L-06");
    let origin = l06_origin();
    assert_eq!(origin.len(), 972);
    let kept = |n: u32| L06_KEPT.iter().any(|&(a, b)| a <= n && n <= b);
    let mut complement: Vec<(u32, u32)> = Vec::new();
    for n in (1..=972u32).filter(|&n| !kept(n)) {
        match complement.last_mut() {
            Some(last) if last.1 + 1 == n => last.1 = n,
            _ => complement.push((n, n)),
        }
    }
    assert_eq!(complement, r.files[0].excluded_ranges);
    assert_eq!(
        origin[29],
        b"/// Maximum embedded dimension of the v1 table.\n"
    );
    assert_eq!(
        origin[198],
        b"fn owen_scramble(x: u32, seed: u64, dim: u32) -> u32 {\n"
    );
    assert_eq!(origin[216], b"}\n");
    let target = fs::read(repo().join(L06_TARGET)).expect("target");
    let target: Vec<&[u8]> = target.split_inclusive(|&b| b == b'\n').collect();
    let expected: Vec<&[u8]> = (1..=972usize)
        .filter(|&n| kept(n as u32) && !(L06_STREAM_KEY.0..=L06_STREAM_KEY.1).contains(&n))
        .map(|n| origin[n - 1].as_slice())
        .collect();
    assert_eq!(target.len(), 4 + expected.len());
    assert_eq!(expected.len(), 2 + 171 - 5);
    let differing: Vec<(&[u8], &[u8])> = expected
        .iter()
        .zip(&target[4..])
        .filter(|(o, t)| o != t)
        .map(|(o, t)| (*o, *t))
        .collect();
    assert_eq!(
        differing,
        [(
            origin[L06_DRAW - 1].as_slice(),
            b"        let flip = crate::lift::philox::philox4x32_10([idx as u32, (idx >> 32) as u32, dim, 0x0E11], [seed as u32, (seed >> 32) as u32])[0] & 1;\n".as_slice()
        )]
    );
    assert_eq!(
        origin[L06_DRAW - 1],
        b"        let flip = Stream::at(key, idx)[0] & 1;\n"
    );
}

/// B3D-WP-14-02, -05: patch 1 adds the four header lines and removes exactly the excluded lines; patch 2 (after its
/// description preamble) removes the `StreamKey` construction and rewrites the one `Stream::at` draw, nothing else.
#[test]
fn l06_patches_declared_transforms_only() {
    let r = real_lift("L-06");
    let f = &r.files[0];
    let patches = file_patches(f);
    let origin = l06_origin();
    let excluded = |n: usize| {
        f.excluded_ranges
            .iter()
            .any(|&(a, b)| a as usize <= n && n <= b as usize)
    };
    let first = parse_patch(&patches[0]).expect("patch 1");
    let mut removed = Vec::new();
    let mut added = Vec::new();
    for h in &first.hunks {
        let mut n = h.old_start;
        for (tag, text) in &h.lines {
            match tag {
                b'-' => {
                    assert_eq!(text, &origin[n - 1], "patch 1 removes origin line {n}");
                    removed.push(n);
                    n += 1;
                }
                b' ' => n += 1,
                _ => added.push(String::from_utf8(text.clone()).expect("utf-8")),
            }
        }
    }
    assert_eq!(
        removed,
        (1..=972).filter(|&n| excluded(n)).collect::<Vec<_>>()
    );
    assert_eq!(added.len(), 4);
    assert!(added.iter().all(|l| l.starts_with("//! ")));
    let text = String::from_utf8(patches[1].clone()).expect("utf-8");
    let (preamble, _) = text
        .split_once("\n--- a/")
        .expect("a preamble before the diff");
    assert!(preamble.starts_with("L-06 Owen re-key (LEAD DECISION B3D-WP-14-05)."));
    let second = parse_patch(&patches[1]).expect("patch 2");
    let side = |tag: u8| -> Vec<String> {
        second
            .hunks
            .iter()
            .flat_map(|h| &h.lines)
            .filter(|(t, _)| *t == tag)
            .map(|(_, l)| String::from_utf8(l.clone()).expect("utf-8"))
            .collect()
    };
    let stream_key: Vec<String> = origin[L06_STREAM_KEY.0 - 1..L06_STREAM_KEY.1]
        .iter()
        .map(|l| String::from_utf8(l.clone()).expect("utf-8"))
        .collect();
    let mut minus = stream_key.clone();
    minus.push(String::from_utf8(origin[L06_DRAW - 1].clone()).expect("utf-8"));
    assert_eq!(side(b'-'), minus);
    assert_eq!(stream_key[0], "    let key = StreamKey {\n");
    assert_eq!(
        side(b'+'),
        [
            "        let flip = crate::lift::philox::philox4x32_10([idx as u32, (idx >> 32) as u32, dim, 0x0E11], [seed as u32, (seed >> 32) as u32])[0] & 1;\n"
        ]
    );
}

#[test]
fn l06_golden_files_p8_canonical() {
    golden_files_p8_canonical("L-06");
    let bytes = golden_file("L-06", "twelve_axis.json");
    let v = p8::decode(&bytes).expect("twelve_axis.json");
    assert_eq!(p8::encode(&v).expect("encodes"), bytes);
}

#[test]
fn l06_generator_json_matches_origin() {
    generator_json_matches_origin("L-06");
}

/// A planted generator.json whose stdout_blake3 is not origin.json's makes the `L-06/origin_generator` row unmet (519).
#[test]
fn l06_generator_mismatch_unmet_519() {
    let root = tmp("gen-l06");
    write(
        &root.join("crates/fforest-core/Cargo.toml"),
        "[package]\nname = \"fforest-core\"\n",
    );
    let dir = root
        .join("crates/fforest-core")
        .join(GOLDEN_DIR)
        .join("L-06");
    for name in ["inputs.json", "origin.json"] {
        write(&dir.join(name), golden_file("L-06", name));
    }
    let digest = blake3::hash_bytes(&golden_file("L-06", "origin.json")).to_hex();
    let g = String::from_utf8(golden_file("L-06", "generator.json")).expect("utf-8");
    assert!(g.contains(&digest));
    write(
        &dir.join("generator.json"),
        g.replace(&digest, &"0".repeat(64)),
    );
    let (row, f) = judge_generator(&root, &real_lift("L-06")).expect("a corpus, so a row");
    assert_eq!(row.id, "L-06/origin_generator");
    assert!(!row.met);
    assert_eq!(f.expect("a finding").code, LIFT_DRIFT);
}

// ------------------------------------------------------------------------------------------- GATE-LIFT-01 (BD-446)

/// What each fixture golden prints after its comparisons (the registered denominators of L-01, L-02 and L-06), labels
/// out of order on purpose: the measurement sorts them.
const FIXTURE_CASES: &str = "GOLDEN-CASES L-01 official_vectors=35 inputs=10000 cases=10035\n\
GOLDEN-CASES L-02 trig_args_above_trig_domain=5000 sum_vectors=10000 trig_args=10000 cases=20000\n\
GOLDEN-CASES L-06 cases=117408 points=10000 dims=10 owen_seeds=16 owen_points_per_seed=1088\n";

/// The marker line `l06_owen_own_seed_stable` prints, as a fixture golden repeats it.
const OWEN_MARKER: &str =
    "L06-OWEN-STABLE {\"seeds\":16,\"points_per_seed\":1088,\"blake3\":\"ab\"}";

/// A golden that passes with libtest's `--show-output` shape and the fixture case lines, unless the tree it builds
/// holds `crates/fixture-lift/GOLDEN_FAILS` (a planted failing golden). It logs each call's test and extra arguments.
fn cases_golden<'a>(
    calls: &'a std::cell::RefCell<Vec<(String, Vec<String>)>>,
    owen: &'a dyn Fn(&[&str]) -> String,
) -> impl Fn(&Path, &str, &str, &[&str]) -> Result<String, Check> + 'a {
    move |manifest: &Path, _: &str, test: &str, extra: &[&str]| {
        calls.borrow_mut().push((
            test.to_owned(),
            extra.iter().map(|s| (*s).to_owned()).collect(),
        ));
        let root = manifest.parent().unwrap_or(Path::new("."));
        if root.join("crates/fixture-lift/GOLDEN_FAILS").is_file() {
            return Err(Check::Refused(format!(
                "the golden failed: test {test} ... FAILED"
            )));
        }
        Ok(format!(
            "running 1 test\ntest {test} ... ok\n\nsuccesses:\n\n---- {test} stdout ----\n{FIXTURE_CASES}{}\n\n\
             successes:\n    {test}\n\ntest result: ok. 1 passed; 0 failed\n",
            owen(extra)
        ))
    }
}

fn same_owen(_: &[&str]) -> String {
    OWEN_MARKER.to_owned()
}

/// A fixture tree for GATE-LIFT-01: one origin, one `[[lift]]` row per `(id, unlock)` with its own target
/// `crates/fixture-lift/src/lifted_<k>.rs` and golden `tests::golden_<k>`, the check's input files on disk
/// (registries/lifts.toml, franken-stack.lock, the real registries/allowlist.toml), a contract citing every id, and an
/// L-01 golden corpus whose generator.json is met.
fn gate_tree(rows: &[(&str, Milestone)], retrieval: impl FnOnce(&Origin) -> Retrieval) -> Tree {
    let origin = Origin::new();
    let root = tmp("gate");
    let mut reg = LiftRegistry::default();
    for (k, (id, unlock)) in rows.iter().enumerate() {
        let target = format!("crates/fixture-lift/src/lifted_{k}.rs");
        let p = patch1(&origin.commit, id).replace(TARGET, &target);
        let hex = place_patch(&root, &p);
        write(&root.join(&target), replayed(&[p]));
        let mut row = lift_row(&origin, &origin.blob(PATH_A), vec![hex]);
        row.id = (*id).to_owned();
        row.golden = format!("tests::golden_{k}");
        row.unlock = *unlock;
        reg.lifts.push(row);
    }
    write(
        &root.join("crates/fixture-lift/Cargo.toml"),
        "[package]\nname = \"fixture-lift\"\n",
    );
    let ids: Vec<&str> = rows.iter().map(|r| r.0).collect();
    write(
        &root.join("crates/fixture-lift/CONTRACT.md"),
        format!(
            "## Stack, lifts and analogues\n\nLifts {}.\n",
            ids.join(", ")
        ),
    );
    let corpus = root
        .join("crates/fixture-lift")
        .join(GOLDEN_DIR)
        .join("L-01");
    let origin_json = b"{\"hash_bytes\":[]}";
    write(&corpus.join("inputs.json"), "{}");
    write(&corpus.join("origin.json"), origin_json);
    write(
        &corpus.join("generator.json"),
        generator_json(&blake3::hash_bytes(origin_json).to_hex()),
    );
    let r = retrieval(&origin);
    let stack = lock(&[fsim_row(git_pin(&origin.commit, &origin.tree, r))]);
    write(&root.join(REGISTRY), registry_bytes(&reg));
    write(&root.join(stack::LOCK), &stack);
    write(
        &root.join(allowlist::ALLOWLIST_TOML),
        fs::read(repo().join(allowlist::ALLOWLIST_TOML)).expect("allowlist"),
    );
    Tree {
        root,
        origin,
        reg,
        stack,
    }
}

/// Plant `tests/planted/<id>/` in a fixture tree: a check-lifts 519 control with `needle`, `--lift lift`, and its overlay
/// files `(path, text)`.
fn plant(root: &Path, id: &str, lift: &str, needle: &str, overlay: &[(&str, String)]) {
    let dir = root.join(planted::DIR).join(id);
    write(
        &dir.join("expect.toml"),
        format!(
            "description = \"fixture control {id}\"\nowner_bead = \"BD-017\"\ncheck = \"check-lifts\"\ncode = 519\n\
             exit = 8\nneedle = \"{needle}\"\nargs = [\"--lift\", \"{lift}\"]\n"
        ),
    );
    for (rel, text) in overlay {
        write(&dir.join(rel), text);
    }
}

fn edit_spec(old: &str, new: &str) -> String {
    format!("@@ old\n{old}\n@@ new\n{new}\n@@ end\n")
}

/// The fixture counterparts of GATE-LIFT-01's controls on lift `id` of a [`gate_tree`] whose row `k` it is: a one-byte
/// target drift, an altered blob id, a patch keeping excluded origin line 5, a header edit and a failing golden.
fn plant_controls(t: &Tree, k: usize) -> Vec<&'static str> {
    let row = &t.reg.lifts[k];
    let id = row.id.as_str();
    let target = format!("crates/fixture-lift/src/lifted_{k}.rs");
    plant(
        &t.root,
        "fx-drift",
        id,
        &format!("`{target}` differs from the replayed origin"),
        &[(&format!("{target}.edit"), edit_spec("    42", "    43"))],
    );
    let blob = pins::hex_id(&row.files[0].blob);
    let altered = format!(
        "{}{}",
        &blob[..39],
        if blob.ends_with('0') { "1" } else { "0" }
    );
    plant(
        &t.root,
        "fx-blob",
        id,
        &format!("the row says {altered}: an origin byte changed"),
        &[(
            "registries/lifts.toml.edit",
            format!(
                "@@ after\nid = \"{id}\"\n{}",
                edit_spec(
                    &format!("blob = \"{blob}\""),
                    &format!("blob = \"{altered}\"")
                )
            ),
        )],
    );
    let p = fs::read_to_string(
        t.root
            .join(PATCHES)
            .join(format!("{}.patch", row.files[0].edits[0])),
    )
    .expect("patch");
    let kept = p
        .replace("@@ -1,6 +1,9 @@", "@@ -1,6 +1,10 @@")
        .replace("-// excluded:", " // excluded:");
    let kept_hex = sha256::hex(kept.as_bytes());
    plant(
        &t.root,
        "fx-excluded",
        id,
        "origin line 5 lies in an excluded range but survives the patches",
        &[
            (&format!("{PATCHES}/{kept_hex}.patch.plant"), kept),
            (
                "registries/lifts.toml.edit",
                edit_spec(
                    &format!("\"{}\"", row.files[0].edits[0]),
                    &format!("\"{kept_hex}\""),
                ),
            ),
        ],
    );
    plant(
        &t.root,
        "fx-header",
        id,
        &format!("`{target}` header line 3 is"),
        &[(
            &format!("{target}.edit"),
            edit_spec(
                &format!("//! Changes: registries/lifts.toml {id}"),
                &format!("//! Changes: registries/lifts.toml {id}, L-99"),
            ),
        )],
    );
    plant(
        &t.root,
        "fx-golden",
        id,
        &format!("{id} golden `{}`: the golden failed", row.golden),
        &[(
            "crates/fixture-lift/GOLDEN_FAILS.plant",
            "planted\n".to_owned(),
        )],
    );
    vec![
        "fx-drift",
        "fx-blob",
        "fx-excluded",
        "fx-header",
        "fx-golden",
    ]
}

/// Controls run in-process: check-lifts over the scratch tree with the same golden, offline (file:// only).
fn in_process<'a>(
    golden: GoldenFn<'a>,
) -> impl Fn(&Path, &[String]) -> Result<controls::Output, String> + 'a {
    move |scratch: &Path, args: &[String]| {
        let mut full = vec![
            "--root".to_owned(),
            scratch.display().to_string(),
            "--offline".to_owned(),
        ];
        full.extend(args.iter().cloned());
        let none = |_: &Path, _: &[String]| -> Result<controls::Output, String> {
            Err("a control runs no controls".into())
        };
        let (code, out, err) = command_at(&full, None, golden, &none, &[]);
        Ok(controls::Output {
            exit: i32::from(code),
            stdout: out.into_bytes(),
            stderr: err.into_bytes(),
        })
    }
}

/// check-lifts over a fixture tree as the recorder runs it (offline, `FFOREST_GATE_MEASURE` = `<root>/measure.json`):
/// (exit, stdout, stderr, the document's bytes when one was written).
fn measure(t: &Tree, golden: GoldenFn, fixtures: &[&str]) -> (u8, String, String, Option<Vec<u8>>) {
    measure_with(t, golden, fixtures, &in_process(golden))
}

fn measure_with(
    t: &Tree,
    golden: GoldenFn,
    fixtures: &[&str],
    invoke: &controls::Invoke<'_>,
) -> (u8, String, String, Option<Vec<u8>>) {
    let doc = t.root.join("measure.json");
    let args = vec![
        "--root".to_owned(),
        t.root.display().to_string(),
        "--offline".to_owned(),
    ];
    let (code, out, err) = command_at(&args, Some(&doc), golden, invoke, fixtures);
    (code, out, err, fs::read(&doc).ok())
}

fn doc_of(bytes: &Option<Vec<u8>>) -> MeasureDoc {
    gates::parse_measure_doc(bytes.as_deref().expect("a measurement document")).expect("parses")
}

fn result<'d>(doc: &'d MeasureDoc, name: &str) -> &'d (String, String, bool) {
    doc.results
        .iter()
        .find(|r| r.0 == name)
        .unwrap_or_else(|| panic!("no result {name}: {:#?}", doc.results))
}

#[test]
fn measure_doc_written_when_env_set() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let (code, out, err, bytes) = measure(&t, &g, &[]);
    assert_eq!(code, 0, "{out}{err}");
    let doc = doc_of(&bytes);
    assert_eq!((doc.n, doc.n_eff, doc.synthetic), (10_035, None, false));
    assert!(doc.results.iter().all(|r| r.2), "{:#?}", doc.results);
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &doc.results),
        gates::Verdict::Pass
    );
    // The check's own output is the plain run's, plus one summary line.
    let plain = command_at(
        &[
            "--root".to_owned(),
            t.root.display().to_string(),
            "--offline".to_owned(),
        ],
        None,
        &g,
        &|_: &Path, _: &[String]| Err("unused".to_owned()),
        &[],
    );
    assert_eq!(out, plain.1);
    assert!(err.starts_with(&plain.2));
    assert_eq!(err.lines().count(), plain.2.lines().count() + 1);
    assert!(
        err.lines()
            .last()
            .unwrap_or("")
            .starts_with("check-lifts: gate measure: L-01/pin FF-SIM-00 RemoteRef")
    );
}

#[test]
fn measure_doc_absent_without_env() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let args = vec![
        "--root".to_owned(),
        t.root.display().to_string(),
        "--offline".to_owned(),
    ];
    let (code, out, err) = command_at(&args, None, &g, &in_process(&g), &["fx-drift"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!t.root.join("measure.json").exists());
    assert!(!t.root.join(controls::SCRATCH).exists(), "no control ran");
    // Exactly the goldens ran, none of the supporting tests.
    assert_eq!(calls.borrow().len(), 1);
    let (_, rendered, _) = {
        let o = evaluate(
            &t.root,
            &registry_bytes(&t.reg),
            &t.stack,
            Milestone::M0,
            &opts(&g, None),
        );
        render(&o, false)
    };
    assert_eq!(out, rendered);
}

#[test]
fn measure_doc_is_canonical_p8() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let (_, _, _, bytes) = measure(&t, &g, &[]);
    let bytes = bytes.expect("a document");
    let v = p8::decode(&bytes).expect("P-8");
    assert_eq!(p8::encode(&v).expect("encodes"), bytes);
    assert_eq!(
        gates::encode_measure_doc(&doc_of(&Some(bytes.clone()))),
        bytes
    );
}

#[test]
fn measure_results_one_row_per_check_per_lift() {
    // L-02 and L-01 unlock at M0 (measured, by id); L-05 unlocks at M1 (judged, not measured at M0).
    let t = gate_tree(
        &[
            ("L-02", Milestone::M0),
            ("L-05", Milestone::M1),
            ("L-01", Milestone::M0),
        ],
        remote,
    );
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let (code, out, err, bytes) = measure(&t, &g, &[]);
    assert_eq!(code, 0, "{out}{err}");
    let doc = doc_of(&bytes);
    let names: Vec<&str> = doc.results.iter().map(|r| r.0.as_str()).collect();
    let checks = [
        "pin",
        "origin_blobs",
        "patches_named",
        "replay",
        "header",
        "excluded_lines",
        "golden",
        "golden_cases",
    ];
    let mut want: Vec<String> = checks.iter().map(|c| format!("L-01/{c}")).collect();
    want.push("L-01/origin_generator".to_owned());
    want.extend(checks.iter().map(|c| format!("L-02/{c}")));
    want.push("L-02/sum_dd_left_to_right".to_owned());
    assert_eq!(names, want);
    assert!(doc.results.iter().all(|r| r.2), "{:#?}", doc.results);
    let blob = t.origin.blob(PATH_A);
    assert_eq!(
        result(&doc, "L-01/origin_blobs").1,
        format!("{PATH_A}={blob}")
    );
    assert_eq!(result(&doc, "L-01/replay").1, "1/1");
    assert_eq!(result(&doc, "L-02/excluded_lines").1, "0");
    assert_eq!(
        result(&doc, "L-01/golden_cases").1,
        "cases=10035 inputs=10000 official_vectors=35"
    );
    // Thresholds: the nine counts, then each measured lift's registered denominators.
    let th: Vec<&str> = doc.thresholds.iter().map(|t| t.0.as_str()).collect();
    assert_eq!(&th[..9], &THRESHOLDS[..]);
    assert_eq!(&th[9..], ["L-01/golden_cases", "L-02/golden_cases"]);
    assert_eq!(doc.thresholds[9].1, registered("L-01").expect("L-01"));
}

#[test]
fn measure_inputs_list_every_patch_and_target() {
    let t = gate_tree(&[("L-01", Milestone::M0), ("L-02", Milestone::M0)], remote);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let doc = doc_of(&measure(&t, &g, &[]).3);
    let mut want = vec![
        REGISTRY.to_owned(),
        stack::LOCK.to_owned(),
        allowlist::ALLOWLIST_TOML.to_owned(),
        "crates/fixture-lift/src/lifted_0.rs".to_owned(),
        "crates/fixture-lift/src/lifted_1.rs".to_owned(),
        format!("crates/fixture-lift/{GOLDEN_DIR}/L-01/generator.json"),
        format!("crates/fixture-lift/{GOLDEN_DIR}/L-01/inputs.json"),
        format!("crates/fixture-lift/{GOLDEN_DIR}/L-01/origin.json"),
    ];
    for row in &t.reg.lifts {
        want.push(format!("{PATCHES}/{}.patch", row.files[0].edits[0]));
    }
    want.sort();
    assert_eq!(doc.inputs, want);
    assert!(doc.inputs.iter().all(|p| t.root.join(p).is_file()));
}

#[test]
fn measure_inputs_list_golden_files() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    // A vector file beside the corpus is an input too.
    write(
        &t.root
            .join("crates/fixture-lift")
            .join(GOLDEN_DIR)
            .join("L-01/test_vectors.json"),
        "{}",
    );
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let doc = doc_of(&measure(&t, &g, &[]).3);
    for name in [
        "generator.json",
        "inputs.json",
        "origin.json",
        "test_vectors.json",
    ] {
        let p = format!("crates/fixture-lift/{GOLDEN_DIR}/L-01/{name}");
        assert!(doc.inputs.contains(&p), "{p} not in {:?}", doc.inputs);
    }
}

#[test]
fn measure_n_equals_sum_of_denominators() {
    let t = gate_tree(
        &[
            ("L-01", Milestone::M0),
            ("L-02", Milestone::M0),
            ("L-06", Milestone::M0),
        ],
        remote,
    );
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let doc = doc_of(&measure(&t, &g, &[]).3);
    let sum: u64 = ["L-01", "L-02", "L-06"]
        .iter()
        .map(|id| cases_of(registered(id).expect("registered")))
        .sum();
    assert_eq!((doc.n, sum), (10_035 + 20_000 + 117_408, doc.n));
    for id in ["L-01", "L-02", "L-06"] {
        let r = result(&doc, &format!("{id}/golden_cases"));
        assert!(r.2 && Some(r.1.as_str()) == registered(id), "{r:?}");
    }
}

#[test]
fn golden_cases_at_another_denominator_unmet() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    let short = |manifest: &Path, _: &str, test: &str, _: &[&str]| -> Result<String, Check> {
        let _ = manifest;
        Ok(format!(
            "running 1 test\ntest {test} ... ok\nGOLDEN-CASES L-01 cases=9035 inputs=9000 official_vectors=35\n"
        ))
    };
    let (_, _, _, bytes) = measure(&t, &short, &[]);
    let doc = doc_of(&bytes);
    let r = result(&doc, "L-01/golden_cases");
    assert_eq!(
        (r.1.as_str(), r.2),
        ("cases=9035 inputs=9000 official_vectors=35", false)
    );
    // The compared cases still count; the verdict is Fail.
    assert_eq!(doc.n, 9035);
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &doc.results),
        gates::Verdict::Fail
    );
    // No line, two lines, or a malformed label: unmet, never a pass.
    for (out, why) in [
        ("running 1 test\n", "no `GOLDEN-CASES L-01` line"),
        (
            "GOLDEN-CASES L-01 cases=1\nGOLDEN-CASES L-01 cases=1\n",
            "2 `GOLDEN-CASES L-01` lines",
        ),
        ("GOLDEN-CASES L-01 cases=x\n", "is not <label>=<count>"),
        ("GOLDEN-CASES L-01 inputs=1\n", "no `cases=` label"),
    ] {
        assert!(
            golden_cases(out, "L-01").expect_err(why).contains(why),
            "{why}"
        );
    }
    assert_eq!(
        golden_cases(
            "  GOLDEN-CASES L-02 b=2 cases=3 a=1\nGOLDEN-CASES L-020 cases=9\n",
            "L-02"
        ),
        Ok("a=1 b=2 cases=3".to_owned())
    );
}

#[test]
fn measure_generator_results_row() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let doc = doc_of(&measure(&t, &g, &[]).3);
    let r = result(&doc, "L-01/origin_generator");
    assert_eq!(r.1, blake3::hash_bytes(b"{\"hash_bytes\":[]}").to_hex());
    assert!(r.2);
    assert!(doc.inputs.contains(&format!(
        "crates/fixture-lift/{GOLDEN_DIR}/L-01/generator.json"
    )));
    // A generator.json whose stdout_blake3 is not origin.json's: unmet, 519, Fail.
    write(
        &t.root
            .join("crates/fixture-lift")
            .join(GOLDEN_DIR)
            .join("L-01/generator.json"),
        generator_json(&"0".repeat(64)),
    );
    let (code, _, err, bytes) = measure(&t, &g, &[]);
    let doc = doc_of(&bytes);
    assert_eq!(code, EXIT_CODE);
    assert!(err.contains(
        "FFOREST-REF-519 LiftDrift: crates/fixture-lift/tests/golden/lift/L-01/generator.json"
    ));
    assert!(!result(&doc, "L-01/origin_generator").2);
    assert_eq!(
        gates::base_verdict(i32::from(code), &doc.controls, &doc.results),
        gates::Verdict::Fail
    );
}

#[test]
fn measure_blob_read_by_full_path() {
    let mut t = gate_tree(&[("L-01", Milestone::M0)], remote);
    // A short label, not the repository-root `crates/…` path at rev: it does not resolve.
    t.reg.lifts[0].files[0].path = "fs-a/src/lib.rs".into();
    write(&t.root.join(REGISTRY), registry_bytes(&t.reg));
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let (code, _, err, bytes) = measure(&t, &g, &[]);
    assert_eq!(code, EXIT_CODE);
    assert!(
        err.contains("`fs-a/src/lib.rs` does not resolve at"),
        "{err}"
    );
    let doc = doc_of(&bytes);
    let r = result(&doc, "L-01/origin_blobs");
    assert_eq!((r.1.as_str(), r.2), ("fs-a/src/lib.rs=not read", false));
    for check in ["replay", "header", "golden", "golden_cases"] {
        assert!(!result(&doc, &format!("L-01/{check}")).2, "{check}");
    }
    assert_eq!(result(&doc, "L-01/excluded_lines").1, "not replayed");
    // The full path reads the blob (the clean tree's own measurement).
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    let doc = doc_of(&measure(&t, &g, &[]).3);
    assert!(result(&doc, "L-01/origin_blobs").2);
}

#[test]
fn control_fixtures_observe_519_and_hold() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    let fixtures = plant_controls(&t, 0);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    // Each control scratch borrows the clean run's mirror instead of fetching.
    let mirror = Path::new(ORIGINS).join("frankensim.git/objects");
    let check = in_process(&g);
    let invoke = |scratch: &Path, args: &[String]| {
        let objects = fs::canonicalize(t.root.join(&mirror)).expect("mirror");
        let alternates = scratch.join(&mirror).join("info/alternates");
        assert_eq!(
            fs::read_to_string(alternates).expect("alternates"),
            format!("{}\n", objects.display())
        );
        check(scratch, args)
    };
    let (code, out, err, bytes) = measure_with(&t, &g, &fixtures, &invoke);
    assert_eq!(code, 0, "{out}{err}");
    let doc = doc_of(&bytes);
    let shape: Vec<(&str, i64, Option<i64>, i64)> = doc
        .controls
        .iter()
        .map(|c| (c.fixture.as_str(), c.expected, c.observed, c.exit))
        .collect();
    assert_eq!(
        shape,
        fixtures
            .iter()
            .map(|f| (*f, 519, Some(519), 8))
            .collect::<Vec<_>>()
    );
    // Each digest is the BLAKE3 of the retained log, which names the planted defect.
    let runs: Vec<PathBuf> = fs::read_dir(t.root.join(controls::SCRATCH))
        .expect("control runs")
        .flatten()
        .map(|e| e.path())
        .collect();
    assert_eq!(runs.len(), 1);
    for c in &doc.controls {
        let log = fs::read(runs[0].join(format!("{}.log", c.fixture))).expect("log");
        assert_eq!(blake3::hash_bytes(&log).0, c.digest, "{}", c.fixture);
    }
    // Only the logs stay on disk.
    let mut kept: Vec<String> = fs::read_dir(&runs[0])
        .expect("control run")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    kept.sort();
    let mut logs: Vec<String> = fixtures.iter().map(|f| format!("{f}.log")).collect();
    logs.sort();
    assert_eq!(kept, logs);
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &doc.results),
        gates::Verdict::Pass
    );
}

#[test]
fn control_excluded_line_observes_519() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    plant_controls(&t, 0);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let doc = doc_of(&measure(&t, &g, &["fx-excluded"]).3);
    assert_eq!(doc.controls[0].observed, Some(519));
    let runs: Vec<PathBuf> = fs::read_dir(t.root.join(controls::SCRATCH))
        .expect("control runs")
        .flatten()
        .map(|e| e.path())
        .collect();
    let log = fs::read_to_string(runs[0].join("fx-excluded.log")).expect("log");
    // The only refusal is the surviving line: the planted patch is well formed and hashes to its name.
    let refusals: Vec<&str> = log.lines().filter(|l| l.contains("FFOREST-REF-")).collect();
    assert_eq!(refusals.len(), 1, "{log}");
    assert!(
        refusals[0].contains("origin line 5 lies in an excluded range but survives the patches")
    );
}

#[test]
fn control_altered_blob_observes_519() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    plant_controls(&t, 0);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let doc = doc_of(&measure(&t, &g, &["fx-blob"]).3);
    assert_eq!(
        (doc.controls[0].observed, doc.controls[0].exit),
        (Some(519), 8)
    );
}

#[test]
fn control_failed_golden_makes_fail() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    plant_controls(&t, 0);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    // As a control of the clean record: the failing golden is observed (519, exit 8).
    let doc = doc_of(&measure(&t, &g, &["fx-golden"]).3);
    assert_eq!(
        (doc.controls[0].observed, doc.controls[0].exit),
        (Some(519), 8)
    );
    // In a tree where the golden fails: its results are unmet, the record is Fail, and the lift is refused (not
    // admitted).
    write(
        &t.root.join("crates/fixture-lift/GOLDEN_FAILS"),
        "planted\n",
    );
    let (code, out, err, bytes) = measure(&t, &g, &[]);
    assert_eq!(code, EXIT_CODE);
    assert!(
        out.contains("lift L-01 fixture-lift::lifted refused: golden failed"),
        "{out}"
    );
    assert!(
        err.contains("FFOREST-REF-519 LiftDrift: L-01 golden `tests::golden_0`: the golden failed")
    );
    let doc = doc_of(&bytes);
    let r = result(&doc, "L-01/golden");
    assert_eq!((r.1.as_str(), r.2), ("tests::golden_0", false));
    assert_eq!(
        result(&doc, "L-01/golden_cases").1,
        "the golden did not pass"
    );
    assert_eq!(doc.n, 0);
    assert!(result(&doc, "L-01/replay").2, "the bytes still replay");
    assert_eq!(
        gates::base_verdict(i32::from(code), &doc.controls, &doc.results),
        gates::Verdict::Fail
    );
}

#[test]
fn verdict_pass_when_all_met() {
    let t = gate_tree(&[("L-01", Milestone::M0), ("L-06", Milestone::M0)], remote);
    let fixtures = plant_controls(&t, 0);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let (code, _, _, bytes) = measure(&t, &g, &fixtures);
    let doc = doc_of(&bytes);
    assert_eq!(
        gates::base_verdict(i32::from(code), &doc.controls, &doc.results),
        gates::Verdict::Pass
    );
}

#[test]
fn verdict_fail_on_unmet_result() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    // One byte of the target drifted in the measured tree itself.
    let target = t.root.join("crates/fixture-lift/src/lifted_0.rs");
    let text = fs::read_to_string(&target).expect("target");
    write(&target, text.replace("    42", "    24"));
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let (code, _, _, bytes) = measure(&t, &g, &[]);
    let doc = doc_of(&bytes);
    assert_eq!(code, EXIT_CODE);
    assert!(!result(&doc, "L-01/replay").2);
    assert!(result(&doc, "L-01/header").2, "the header still agrees");
    assert!(
        !result(&doc, "L-01/golden").2,
        "a drifted lift runs no golden"
    );
    assert_eq!(calls.borrow().len(), 0);
    assert_eq!(
        gates::base_verdict(i32::from(code), &doc.controls, &doc.results),
        gates::Verdict::Fail
    );
}

#[test]
fn verdict_fail_on_control_miss() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    plant_controls(&t, 0);
    // A planted change check-lifts does not read: its run exits 0 and observes nothing.
    plant(
        &t.root,
        "fx-miss",
        "L-01",
        "differs from the replayed origin",
        &[(
            "crates/fixture-lift/CONTRACT.md.edit",
            edit_spec("Lifts L-01.", "Lifts L-01 (fixture)."),
        )],
    );
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let (code, _, _, bytes) = measure(&t, &g, &["fx-drift", "fx-miss"]);
    let doc = doc_of(&bytes);
    assert_eq!(code, 0);
    assert!(doc.results.iter().all(|r| r.2));
    assert_eq!(
        doc.controls
            .iter()
            .map(|c| (c.observed, c.exit))
            .collect::<Vec<_>>(),
        [(Some(519), 8), (None, 0)]
    );
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &doc.results),
        gates::Verdict::Fail
    );
}

#[test]
fn unverified_pin_records_fail_529() {
    let t = gate_tree(&[("L-01", Milestone::M0)], |_| Retrieval::Unverified);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let (code, out, err, bytes) = measure(&t, &g, &[]);
    assert_eq!(code, EXIT_CODE, "{out}{err}");
    assert!(
        err.contains("FFOREST-REF-529 PinUnretrievable: L-01 (FF-SIM-00 Unverified): GATE-LIFT-01 cannot pass"),
        "{err}"
    );
    let doc = doc_of(&bytes);
    let pin = result(&doc, "L-01/pin");
    assert_eq!((pin.1.as_str(), pin.2), ("FF-SIM-00 Unverified", false));
    assert_eq!(
        gates::base_verdict(i32::from(code), &doc.controls, &doc.results),
        gates::Verdict::Fail
    );
    // A development replay from --origin is still a candidate: the bytes may agree, the record cannot pass.
    let doc_path = t.root.join("measure-origin.json");
    let args = vec![
        "--root".to_owned(),
        t.root.display().to_string(),
        "--offline".to_owned(),
        "--origin".to_owned(),
        t.origin.work.display().to_string(),
    ];
    let (code, _, err) = command_at(&args, Some(&doc_path), &g, &in_process(&g), &[]);
    assert_eq!(code, EXIT_CODE);
    assert!(err.contains("FFOREST-REF-529"), "{err}");
    let doc = doc_of(&fs::read(&doc_path).ok());
    assert!(result(&doc, "L-01/replay").2 && !result(&doc, "L-01/pin").2);
    // Without the measurement variable the candidate is not refused (529 is check-pins').
    let plain = command_at(&args, None, &g, &in_process(&g), &[]);
    assert_eq!(plain.0, 0, "{}", plain.2);
}

#[test]
fn unchecked_lift_writes_no_document() {
    let t = gate_tree(&[("L-01", Milestone::M0)], remote);
    let g = |_: &Path, _: &str, _: &str, _: &[&str]| -> Result<String, Check> {
        Err(Check::Unchecked(
            "cargo test for the golden: timed out after 900s".into(),
        ))
    };
    let (code, _, err, bytes) = measure(&t, &g, &[]);
    assert_eq!(code, 5);
    assert!(bytes.is_none());
    assert!(
        err.contains("check-lifts: gate measure: L-01 unchecked"),
        "{err}"
    );
}

#[test]
fn lift_flag_checks_only_named_rows() {
    let t = gate_tree(&[("L-01", Milestone::M0), ("L-02", Milestone::M0)], remote);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let base = vec![
        "--root".to_owned(),
        t.root.display().to_string(),
        "--offline".to_owned(),
    ];
    let with = |extra: &[&str]| {
        let mut a = base.clone();
        a.extend(extra.iter().map(|s| (*s).to_owned()));
        a
    };
    let none =
        |_: &Path, _: &[String]| -> Result<controls::Output, String> { Err("unused".into()) };
    let (code, out, _) = command_at(&with(&["--lift", "L-02"]), None, &g, &none, &[]);
    assert_eq!(code, 0);
    assert!(
        out.contains("lift L-02 fixture-lift::lifted verified")
            && !out.contains("lift L-01 fixture-lift::lifted verified")
            && out.contains("1 lifts (1 verified"),
        "{out}"
    );
    assert_eq!(calls.borrow().len(), 1);
    let (code, _, err) = command_at(&with(&["--lift", "L-77"]), None, &g, &none, &[]);
    assert_eq!(code, 2);
    assert!(err.contains("--lift L-77: no [[lift]] row has this id"));
    // A measurement never narrows: --lift with the variable set writes no document.
    let doc = t.root.join("narrow.json");
    let (code, _, err) = command_at(&with(&["--lift", "L-02"]), Some(&doc), &g, &none, &[]);
    assert_eq!(code, 5);
    assert!(!doc.exists());
    assert!(err.contains("--lift narrows the check"), "{err}");
}

#[test]
fn l02_sum_result_is_dd_left_to_right() {
    let t = gate_tree(&[("L-02", Milestone::M0)], remote);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let doc = doc_of(&measure(&t, &g, &[]).3);
    let r = result(&doc, "L-02/sum_dd_left_to_right");
    assert!(r.2, "{r:?}");
    assert_eq!(
        r.1,
        "lift::golden::l02_sum_golden_dd_left_to_right passed at --test-threads 1 and 4"
    );
    let ran: Vec<(String, Vec<String>)> = calls.borrow().clone();
    assert_eq!(
        ran[1..],
        [
            (
                "lift::golden::l02_sum_golden_dd_left_to_right".to_owned(),
                vec!["--test-threads".to_owned(), "1".to_owned()]
            ),
            (
                "lift::golden::l02_sum_golden_dd_left_to_right".to_owned(),
                vec!["--test-threads".to_owned(), "4".to_owned()]
            ),
        ]
    );
    // When the supporting test fails, its row is unmet.
    let failing = |m: &Path, k: &str, test: &str, extra: &[&str]| -> Result<String, Check> {
        if test.ends_with("l02_sum_golden_dd_left_to_right") {
            return Err(Check::Refused(format!(
                "the golden failed: test {test} ... FAILED"
            )));
        }
        cases_golden(&calls, &same_owen)(m, k, test, extra)
    };
    let doc = doc_of(&measure(&t, &failing, &[]).3);
    let r = result(&doc, "L-02/sum_dd_left_to_right");
    assert!(
        !r.2 && r.1.contains("at --test-threads 1: the golden failed"),
        "{r:?}"
    );
}

#[test]
fn owen_own_seed_stable_two_runs_two_thread_counts() {
    let t = gate_tree(&[("L-06", Milestone::M0)], remote);
    let calls = std::cell::RefCell::new(Vec::new());
    let g = cases_golden(&calls, &same_owen);
    let doc = doc_of(&measure(&t, &g, &[]).3);
    let r = result(&doc, "L-06/owen_own_seed_stable");
    assert_eq!(
        (r.1.as_str(), r.2),
        (OWEN_MARKER.trim_start_matches("L06-OWEN-STABLE "), true)
    );
    let threads: Vec<Vec<String>> = calls
        .borrow()
        .iter()
        .filter(|c| c.0 == "lift::golden::l06_owen_own_seed_stable")
        .map(|c| c.1.clone())
        .collect();
    assert_eq!(threads, [["--test-threads", "1"], ["--test-threads", "4"]]);
    // A digest that differs between the thread counts, or a missing line, is unmet.
    let drift = |extra: &[&str]| {
        if extra.contains(&"4") {
            OWEN_MARKER.replace("\"ab\"", "\"cd\"")
        } else {
            OWEN_MARKER.to_owned()
        }
    };
    let calls2 = std::cell::RefCell::new(Vec::new());
    let g2 = cases_golden(&calls2, &drift);
    let doc = doc_of(&measure(&t, &g2, &[]).3);
    assert!(!result(&doc, "L-06/owen_own_seed_stable").2);
    let blank = |_: &[&str]| String::new();
    let calls3 = std::cell::RefCell::new(Vec::new());
    let g3 = cases_golden(&calls3, &blank);
    let doc = doc_of(&measure(&t, &g3, &[]).3);
    assert!(!result(&doc, "L-06/owen_own_seed_stable").2);
}

/// The registered denominators are §31.7's, label for label (stated here, not read from the module under test), and
/// `n` at M0 is their `cases` sum.
#[test]
fn denominators_are_section_31_7() {
    assert_eq!(
        DENOMINATORS.map(|(id, d)| (id, d)),
        [
            ("L-01", "cases=10035 inputs=10000 official_vectors=35"),
            (
                "L-02",
                "cases=20000 sum_vectors=10000 trig_args=10000 trig_args_above_trig_domain=5000"
            ),
            ("L-03", "cases=160000 draws_per_key=10000 keys=16"),
            ("L-04", "cases=1000 paths=1000"),
            (
                "L-06",
                "cases=117408 dims=10 owen_points_per_seed=1088 owen_seeds=16 points=10000"
            ),
            ("L-08", "b3sum_vectors=19 cases=10019 inputs=10000"),
        ]
    );
    for (id, d) in DENOMINATORS {
        // Each is already in the sorted form golden_cases gives.
        assert_eq!(
            golden_cases(&format!("GOLDEN-CASES {id} {d}"), id).as_deref(),
            Ok(d)
        );
    }
    assert_eq!(
        DENOMINATORS.iter().map(|(_, d)| cases_of(d)).sum::<u64>(),
        318_462
    );
    // Every M0 lift of the real registry has a denominator, and nothing else does.
    let ids: BTreeSet<String> = real_registry()
        .lifts
        .iter()
        .filter(|l| l.unlock == Milestone::M0)
        .map(|l| l.id.clone())
        .collect();
    assert_eq!(
        ids,
        DENOMINATORS
            .iter()
            .map(|(id, _)| (*id).to_owned())
            .collect()
    );
}

/// The real GATE-LIFT-01 fixtures: each listed control exists under tests/planted/, names check-lifts, 519 and exit 8,
/// isolates one M0 row with `--lift`, and its overlay applies to the real tree.
#[test]
fn gate_controls_are_real_fixtures() {
    let fixtures = planted::load_fixtures(&repo()).expect("tests/planted");
    for (id, lift) in GATE_CONTROLS.iter().zip([
        "L-01", "L-02", "L-03", "L-04", "L-06", "L-08", "L-03", "L-04", "L-01", "L-03",
    ]) {
        let fx = fixtures
            .iter()
            .find_map(|f| f.as_ref().ok().filter(|f| f.id == *id))
            .unwrap_or_else(|| panic!("no fixture {id}"));
        let e = &fx.expect;
        assert_eq!(
            (e.check.as_str(), e.code, e.exit, e.pending.as_deref()),
            ("check-lifts", Some(519), 8, None),
            "{id}"
        );
        assert_eq!(e.args, ["--lift", lift], "{id}");
        assert!(e.needle.is_some(), "{id}");
        for rel in planted::overlay_files(&fx.dir).expect("overlay") {
            if let Some(target) = rel.strip_suffix(".edit") {
                let spec = fs::read_to_string(fx.dir.join(&rel)).expect("edit");
                let edits = planted::parse_edits(&spec).expect("parses");
                let old = fs::read_to_string(repo().join(target)).expect(target);
                planted::apply_edits(&old, &edits).unwrap_or_else(|e| panic!("{id} {rel}: {e}"));
            }
        }
    }
}

/// Each drift control changes exactly one byte of its lift's registered target, and nothing else.
fn drift_changes_one_target_byte(lift: &str, target: &str) {
    let id = format!("lift-drift-{}", lift.to_lowercase().replace('-', ""));
    drift_file(lift, &id, 0, target);
}

fn drift_file(lift: &str, id: &str, index: usize, target: &str) {
    let dir = repo().join(planted::DIR).join(id);
    assert_eq!(
        planted::overlay_files(&dir).expect("overlay"),
        [format!("{target}.edit")],
        "{id}"
    );
    let spec = fs::read_to_string(dir.join(format!("{target}.edit"))).expect("edit");
    let old = fs::read(repo().join(target)).expect(target);
    let new = planted::apply_edits(
        &String::from_utf8(old.clone()).expect("utf-8"),
        &planted::parse_edits(&spec).expect("parses"),
    )
    .expect("applies");
    assert_eq!(old.len(), new.len(), "{id}");
    assert_eq!(
        old.iter()
            .zip(new.as_bytes())
            .filter(|(a, b)| a != b)
            .count(),
        1,
        "{id}"
    );
    // The target is the one the row's first patch writes.
    let row = real_lift(lift);
    let first = fs::read(
        repo()
            .join(PATCHES)
            .join(format!("{}.patch", row.files[index].edits[0])),
    )
    .expect("patch");
    assert_eq!(parse_patch(&first).expect("parses").new_path, target);
    // Its needle is the refusal a one-byte change of that target gives.
    let fx = planted::load_fixtures(&repo())
        .expect("fixtures")
        .into_iter()
        .flatten()
        .find(|f| f.id == id)
        .expect("fixture");
    assert_eq!(
        fx.expect.needle.as_deref(),
        Some(format!("`{target}` differs from the replayed origin").as_str())
    );
}

#[test]
fn drift_fixture_l01_changes_one_target_byte() {
    drift_changes_one_target_byte("L-01", "crates/fforest-core/src/lift/hash.rs");
}

#[test]
fn drift_fixture_l02_changes_one_target_byte() {
    drift_changes_one_target_byte("L-02", "crates/fforest-core/src/lift/det.rs");
}

#[test]
fn drift_fixture_l03_changes_one_target_byte() {
    drift_changes_one_target_byte("L-03", "crates/fforest-core/src/lift/philox.rs");
}

#[test]
fn drift_fixture_l04_changes_one_target_byte() {
    drift_changes_one_target_byte("L-04", "crates/fforest-verify/src/monitors/eproc.rs");
}

#[test]
fn drift_fixture_l06_changes_one_target_byte() {
    drift_changes_one_target_byte("L-06", "crates/fforest-core/src/lift/qmc.rs");
}

#[test]
fn drift_fixture_l08_changes_one_target_byte() {
    drift_changes_one_target_byte("L-08", "crates/xtask/src/blake3.rs");
}

/// The excluded-line control's patch is L-04's third lib.rs patch with origin line 506 kept as context, named by its
/// SHA-256, and replayed it leaves exactly that excluded line (L-04's lib.rs excludes 506–842).
#[test]
fn excluded_line_fixture_keeps_origin_line_506() {
    let dir = repo()
        .join(planted::DIR)
        .join("lift-excluded-line-survives");
    let row = real_lift("L-04");
    let file = &row.files[0];
    assert_eq!(file.excluded_ranges, [(506, 842)]);
    let third = &file.edits[2];
    let plants: Vec<String> = planted::overlay_files(&dir)
        .expect("overlay")
        .into_iter()
        .filter(|r| r.ends_with(".patch.plant"))
        .collect();
    let [plant] = plants.as_slice() else {
        panic!("one planted patch: {plants:?}")
    };
    let bytes = fs::read(dir.join(plant)).expect("patch");
    let name = plant
        .strip_prefix(&format!("{PATCHES}/"))
        .and_then(|p| p.strip_suffix(".patch.plant"))
        .expect("a lift_patches path");
    assert_eq!(sha256::hex(&bytes), name);
    let real =
        parse_patch(&fs::read(repo().join(PATCHES).join(format!("{third}.patch"))).expect("third"))
            .expect("parses");
    let planted_patch = parse_patch(&bytes).expect("parses");
    assert_eq!(real.hunks.len(), 1);
    assert_eq!(
        (
            planted_patch.hunks[0].old_len,
            planted_patch.hunks[0].new_len
        ),
        (real.hunks[0].old_len, real.hunks[0].new_len + 1)
    );
    // Applied after patches 1 and 2 to lines numbered by origin, the kept line is origin line 506 and only it.
    let numbered: Vec<Line> = (1..=900u32)
        .map(|n| {
            let text = planted_patch.hunks[0]
                .lines
                .iter()
                .filter(|(t, _)| *t != b'+')
                .nth((n as usize).wrapping_sub(503))
                .filter(|_| (503..=842).contains(&n))
                .map_or_else(|| format!("line {n}\n").into_bytes(), |(_, l)| l.clone());
            (text, Some(n))
        })
        .collect();
    // Patch 3 sees the header's four extra lines: origin line n is its line n + 4.
    let mut shifted = vec![(b"h\n".to_vec(), None); 4];
    shifted.extend(numbered);
    let out = apply(&shifted, &planted_patch).expect("the planted patch applies with zero fuzz");
    assert_eq!(surviving(&out, &file.excluded_ranges), [506]);
    let out = apply(&shifted, &real).expect("the registered patch applies");
    assert!(surviving(&out, &file.excluded_ranges).is_empty());
}

/// B3D-WP-00F-a: GATE-LIFT-01's committed row is the row BD-007 seeded plus the (M0, repo) slot, and it is exactly what
/// `--register` writes over the seeded file.
#[test]
fn register_m0_slot_before_first_record() {
    let committed = fs::read(repo().join(gates::GATES_TOML)).expect("gates.toml");
    let rows = gates::parse_gates(gates::GATES_TOML, &committed).expect("parses");
    let row = rows
        .iter()
        .find(|r| r.id == "GATE-LIFT-01")
        .expect("the row")
        .clone();
    assert_eq!(row.runs, [gates::GateRun::new(Milestone::M0, "repo")]);
    assert_eq!(
        (row.claim, row.owner.as_str(), row.threshold.as_str()),
        (gates::ClaimType::Discipline, "31.10", "lifts equal origin")
    );
    assert!(row.arms.is_empty() && row.alpha.is_none() && row.operating_curve.is_empty());
    // The seeded file (the slot removed) registered with the row gives the committed bytes, outcome RunsAppended.
    let mut seeded = rows.clone();
    seeded
        .iter_mut()
        .find(|r| r.id == "GATE-LIFT-01")
        .expect("row")
        .runs
        .clear();
    let base = tmp("register");
    let path = base.join(gates::GATES_TOML);
    write(&path, gates::to_toml(&seeded));
    assert_eq!(
        gates::to_toml(&rows),
        committed,
        "the committed file is canonical"
    );
    assert_eq!(
        gates::register(&path, &row),
        Ok(gates::RegisterOutcome::RunsAppended(vec![
            gates::GateRun::new(Milestone::M0, "repo")
        ]))
    );
    assert_eq!(fs::read(&path).expect("written"), committed);
    // Registering it again is a duplicate (240).
    assert_eq!(gates::register(&path, &row).map_err(|e| e.code), Err(240));
}

// ----------------------------------------------------------------------------------------------- L-05 (BD-444)

/// L-05's files in row order: origin path, target path, the one line its second patch rewrites (origin, target).
const L05_FILES: [(&str, &str, &str, &str); 2] = [
    (
        "crates/fs-ivl/src/expansion.rs",
        "ingest/crates/fforest-geo/src/vector/predicates/expansion.rs",
        "use fs_math::eft::{quick_two_sum, two_prod, two_sum};\n",
        "use fforest_core::lift::eft::{quick_two_sum, two_prod, two_sum};\n",
    ),
    (
        "crates/fs-ivl/src/predicates.rs",
        "ingest/crates/fforest-geo/src/vector/predicates.rs",
        "use crate::expansion::{\n",
        "use super::expansion::{\n",
    ),
];

/// One L-05 file at the pin: its target with the registered patches undone, last first.
fn l05_origin(f: &LiftFile, target: &str) -> Vec<Vec<u8>> {
    let mut lines = origin_lines(&fs::read(repo().join(target)).expect("target"));
    for p in file_patches(f).iter().rev() {
        lines = apply(&lines, &reversed(&parse_patch(p).expect("parses"))).expect("applies");
    }
    lines.into_iter().map(|(l, _)| l).collect()
}

#[test]
fn l05_row_registered() {
    let r = real_lift("L-05");
    assert_eq!(
        (r.target.as_str(), r.golden.as_str(), r.unlock),
        (
            "fforest-geo::vector::predicates",
            "vector::golden::l05_predicates_match_origin",
            Milestone::M1
        )
    );
    assert_eq!(
        pins::hex_id(&r.rev),
        "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87"
    );
    // (origin path, blob, patch count, excluded range count): nothing of either file is excluded.
    let files: Vec<(&str, String, usize, usize)> = r
        .files
        .iter()
        .map(|f| {
            (
                f.path.as_str(),
                pins::hex_id(&f.blob),
                f.edits.len(),
                f.excluded_ranges.len(),
            )
        })
        .collect();
    assert_eq!(
        files,
        [
            (
                "crates/fs-ivl/src/expansion.rs",
                "7122e62394bc54c55ad9d987901c1eb4a33bdfdc".to_owned(),
                2,
                0
            ),
            (
                "crates/fs-ivl/src/predicates.rs",
                "1ff2cf9b5b7231f0b07cd7036ca53cb0785b0aea".to_owned(),
                2,
                0
            ),
        ]
    );
    // The ingest closure holds the target crate (§30.5).
    assert_eq!(
        crate_location(&repo(), "fforest-geo"),
        Some(("ingest/crates/fforest-geo".to_owned(), "ingest".to_owned()))
    );
}

/// Each target undone through its two patches (last first) is the blob the row pins, and replaying them forward gives
/// the target back, the four-line header first.
#[test]
fn l05_targets_replay_from_origin_blobs() {
    let r = real_lift("L-05");
    for (f, (origin_path, target, _, _)) in r.files.iter().zip(L05_FILES) {
        assert_eq!(f.path, origin_path);
        let origin: Vec<u8> = l05_origin(f, target).concat();
        let mut object = format!("blob {}\0", origin.len()).into_bytes();
        object.extend_from_slice(&origin);
        assert_eq!(
            crate::sha1::hex(&object),
            pins::hex_id(&f.blob),
            "{origin_path}"
        );
        let bytes_now = fs::read(repo().join(target)).expect("target");
        let (path, bytes) = replay(&origin, &file_patches(f), &f.excluded_ranges).expect("replay");
        assert_eq!(path, target);
        assert_eq!(first_difference(&bytes, &bytes_now), None, "{target}");
        let h = header(
            "frankensim",
            &f.path,
            &pins::hex_id(&r.rev),
            "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509",
            "L-05",
            &f.excluded_ranges,
        );
        let text = String::from_utf8(bytes_now).expect("utf-8");
        assert_eq!(
            text.lines().take(4).collect::<Vec<_>>(),
            h.iter().map(String::as_str).collect::<Vec<_>>()
        );
        assert_eq!(h[3], "//! Excluded: none");
    }
}

/// B3D-WP-14-02: after the header, each target is its origin with exactly one line changed, a path prefix
/// (`fs_math::eft` to `fforest_core::lift::eft`; `crate::expansion` to `super::expansion`).
#[test]
fn l05_patches_change_one_prefix_each() {
    let r = real_lift("L-05");
    for (f, (_, target, old, new)) in r.files.iter().zip(L05_FILES) {
        let origin = l05_origin(f, target);
        let now = fs::read(repo().join(target)).expect("target");
        let now: Vec<&[u8]> = now.split_inclusive(|&b| b == b'\n').collect();
        assert_eq!(now.len(), 4 + origin.len(), "{target}");
        let differing: Vec<(&[u8], &[u8])> = origin
            .iter()
            .zip(&now[4..])
            .filter(|(o, t)| o != t)
            .map(|(o, t)| (o.as_slice(), *t))
            .collect();
        assert_eq!(differing, [(old.as_bytes(), new.as_bytes())], "{target}");
    }
}

#[test]
fn l05_golden_files_p8_canonical() {
    golden_files_p8_canonical("L-05");
}

#[test]
fn l05_generator_json_matches_origin() {
    generator_json_matches_origin("L-05");
}

#[test]
fn l05_origin_path_unresolved_refuses_519() {
    let mut t = gate_tree(&[("L-05", Milestone::M1)], remote);
    t.reg.lifts[0].files[0].path = "fs-ivl/src/predicates.rs".into();
    let o = evaluate(
        &t.root,
        &registry_bytes(&t.reg),
        &t.stack,
        Milestone::M1,
        &opts(&ok_golden, None),
    );
    has(&o, 519, "`fs-ivl/src/predicates.rs` does not resolve at");
}

#[test]
fn l05_drift_fixtures_change_one_byte_each() {
    for (i, id) in ["lift-drift-l05-expansion", "lift-drift-l05-predicates"]
        .into_iter()
        .enumerate()
    {
        drift_file("L-05", id, i, L05_FILES[i].1);
    }
}

#[test]
fn l05_golden_requires_six_predicates_and_nine_fixtures() {
    let want = "cases=60009 fixtures=9 per_predicate=10000 predicates=6";
    assert_eq!(registered("L-05"), Some(want));
    let t = gate_tree(&[("L-05", Milestone::M1)], remote);
    let opts = opts(&ok_golden, None);
    let o = evaluate(
        &t.root,
        &registry_bytes(&t.reg),
        &t.stack,
        Milestone::M1,
        &opts,
    );
    assert!(measured_rows(&o, Milestone::M0).is_empty());
    let mut row = measured_rows(&o, Milestone::M1)[0].clone();
    for (labels, met) in [
        (want.to_owned(), true),
        (want.replace("60009", "60008"), false),
        (want.replace("fixtures=9", "fixtures=8"), false),
        (want.replace("10000", "9999"), false),
        (want.replace("predicates=6", "predicates=5"), false),
    ] {
        row.golden_run = Some(Ok(format!("GOLDEN-CASES L-05 {labels}")));
        let (results, _) = lift_results(&t.root, &o, &row, &opts);
        let count = results.iter().find(|r| r.0 == "L-05/golden_cases").unwrap();
        assert_eq!(count.2, met, "{labels}");
    }
}

#[test]
fn l05_missing_due_row_cannot_measure_a_subset() {
    let mut due: Vec<_> = DENOMINATORS
        .iter()
        .map(|(id, _)| (*id, Milestone::M0))
        .collect();
    due.push(("L-05", Milestone::M1));
    let t = gate_tree(&due, remote);
    let opts = opts(&ok_golden, None);
    let o = evaluate(
        &t.root,
        &registry_bytes(&t.reg),
        &t.stack,
        Milestone::M1,
        &opts,
    );
    assert_eq!(measured_rows(&o, Milestone::M1).len(), due.len());
    for (id, _) in due {
        let mut partial = o.clone();
        partial.measured.retain(|m| m.id != id);
        let no_controls = |_: &Path, _: &[String]| panic!("must reject the incomplete set first");
        let err =
            gate_measure(&t.root, &partial, Milestone::M1, &opts, &[], &no_controls).unwrap_err();
        assert!(
            err.contains(&format!("missing required lift {id}")),
            "{err}"
        );
    }
}

#[test]
fn l05_unverified_pin_records_fail_529() {
    let t = gate_tree(&[("L-05", Milestone::M1)], |_| Retrieval::Unverified);
    let opts = opts(&ok_golden, None);
    let o = evaluate(
        &t.root,
        &registry_bytes(&t.reg),
        &t.stack,
        Milestone::M1,
        &opts,
    );
    let findings = gate_findings(&o, Milestone::M1);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].code, 529);
    let (results, _) = lift_results(&t.root, &o, measured_rows(&o, Milestone::M1)[0], &opts);
    assert!(results.contains(&("L-05/pin".into(), "FF-SIM-00 Unverified".into(), false)));
    assert_eq!(gates::base_verdict(0, &[], &results), gates::Verdict::Fail);
}
