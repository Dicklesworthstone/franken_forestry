//! Fixture repositories are made with real git under the OS temp directory (left for the OS to clear; tests delete
//! nothing). Every remote is a local bare repository reached by path or file://; nothing touches the network.

use super::*;
use crate::stack::{Admission, Digest32, Sha256, StackLock};
use crate::testkit::splitmix;
use std::process::Stdio;

static N: AtomicU64 = AtomicU64::new(0);

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "fforest-bd012-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&d).expect("temp dir");
    fs::canonicalize(&d).expect("canonical temp dir")
}

/// Git for fixtures: the check's isolated runner plus the fixture identity.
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
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?} in {}: {}",
        dir.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// A work repository with one commit of `files` and a bare remote it pushed `main` to.
struct Fixture {
    work: PathBuf,
    bare: PathBuf,
}

impl Fixture {
    fn new(sha256: bool, files: &[(&str, &str)]) -> Fixture {
        let format = if sha256 {
            "--object-format=sha256"
        } else {
            "--object-format=sha1"
        };
        let work = tmp("work");
        let bare = tmp("bare");
        git(&work, &["init", "--quiet", format, "-b", "main"]);
        git(&bare, &["init", "--quiet", "--bare", format]);
        let f = Fixture { work, bare };
        f.commit(files, "first");
        git(
            &f.work,
            &["push", "--quiet", f.bare.to_str().expect("utf-8"), "main"],
        );
        f
    }

    fn commit(&self, files: &[(&str, &str)], msg: &str) -> (String, String) {
        for (rel, text) in files {
            let p = self.work.join(rel);
            fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
            fs::write(&p, text).expect("write");
        }
        git(&self.work, &["add", "-A"]);
        git(
            &self.work,
            &["commit", "--quiet", "--allow-empty", "-m", msg],
        );
        self.head()
    }

    fn head(&self) -> (String, String) {
        (
            git(&self.work, &["rev-parse", "HEAD"]),
            git(&self.work, &["rev-parse", "HEAD^{tree}"]),
        )
    }

    fn remote(&self) -> String {
        format!("file://{}", self.bare.display())
    }

    /// `git bundle create` of `refname` into `<root>/docs/delivery/bundles/<sha256>.bundle`; returns the SHA-256.
    fn bundle_into(&self, root: &Path, refname: &str) -> String {
        let scratch = tmp("bundle-out").join("x.bundle");
        git(
            &self.work,
            &[
                "bundle",
                "create",
                scratch.to_str().expect("utf-8"),
                refname,
            ],
        );
        let bytes = fs::read(&scratch).expect("bundle");
        let sha = sha256::hex(&bytes);
        let dir = root.join(BUNDLES);
        fs::create_dir_all(&dir).expect("bundles dir");
        fs::write(dir.join(format!("{sha}.bundle")), bytes).expect("place bundle");
        sha
    }
}

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
        .collect()
}

fn gid(hex: &str) -> GitObjectId {
    let b = bytes(hex);
    if b.len() == 20 {
        GitObjectId::Sha1(b.try_into().expect("20 bytes"))
    } else {
        GitObjectId::Sha256(b.try_into().expect("a git id is 20 or 32 bytes"))
    }
}

fn sha(hex: &str) -> Sha256 {
    Sha256(bytes(hex).try_into().expect("a SHA-256 is 32 bytes"))
}

fn pin(commit: &str, tree: &str, retrieval: Retrieval) -> GitPin {
    GitPin {
        commit: gid(commit),
        tree: gid(tree),
        tag: Some("untagged".into()),
        retrieval,
    }
}

fn row(id: &str, closure: Option<ClosureId>, crates: &[&str], pin: Pin) -> FoundationRow {
    FoundationRow {
        id: id.into(),
        repo: "fixture".into(),
        posture: if matches!(pin, Pin::Export { .. }) {
            Posture::Worker
        } else {
            Posture::Consume
        },
        closure,
        pin,
        crates: crates.iter().map(|c| (*c).to_owned()).collect(),
        features: vec![],
        confined_to: vec![],
        licence_text_header: "MIT License".into(),
        licence_ruling: None,
        admitted: None,
        exit_condition: "permanent".into(),
    }
}

fn crates_io(exact: &str) -> Pin {
    Pin::CratesIo {
        exact: exact.into(),
    }
}

fn git_rev(p: GitPin) -> Pin {
    Pin::GitRev {
        pin: p,
        fallback: "vendor the last release".into(),
    }
}

fn lock_bytes(rows: &[FoundationRow]) -> Vec<u8> {
    toml::to_canonical(&stack::encode(&StackLock {
        foundations: rows.to_vec(),
        archive_licences: vec![],
    }))
}

fn offline() -> Git {
    Git {
        allow_protocol: Some("file".into()),
        ..Git::default()
    }
}

fn judge(root: &Path, rows: &[FoundationRow], ws: &[Workspace]) -> Outcome {
    evaluate(root, &lock_bytes(rows), ws, &offline())
}

fn codes(o: &Outcome) -> Vec<u16> {
    o.findings.iter().map(|f| f.code).collect()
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

const SCI: &[&str] = &["fsci-*"];

fn dep(name: &str, req: &str) -> Dependency {
    Dependency {
        name: name.into(),
        rename: None,
        req: req.into(),
        source: Some("registry+https://github.com/rust-lang/crates.io-index".into()),
        path: None,
    }
}

fn path_dep(name: &str, path: &Path) -> Dependency {
    Dependency {
        name: name.into(),
        rename: None,
        req: "*".into(),
        source: None,
        path: Some(path.to_path_buf()),
    }
}

/// A workspace of one member `app` (its manifest written under `root/<dir>`) with `deps` and `lock`.
fn ws(root: &Path, closure: ClosureId, deps: Vec<Dependency>, lock: Vec<LockPackage>) -> Workspace {
    let dir = root.join(workspace_root(closure).unwrap_or("")).join("app");
    fs::create_dir_all(&dir).expect("member dir");
    let lines: String = deps
        .iter()
        .map(|d| format!("{} = \"{}\"\n", d.name, d.req))
        .collect();
    fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname = \"app\"\n\n[dependencies]\n{lines}"),
    )
    .expect("manifest");
    Workspace {
        closure,
        members: vec![Member {
            name: "app".into(),
            manifest: dir.join("Cargo.toml"),
            deps,
        }],
        lock,
    }
}

fn locked(name: &str, version: &str, source: &str) -> LockPackage {
    LockPackage {
        name: name.into(),
        version: version.into(),
        source: Some(source.into()),
        checksum: None,
    }
}

const REG: &str = "registry+https://github.com/rust-lang/crates.io-index";
const C40: &str = "0123456789abcdef0123456789abcdef01234567";
const T40: &str = "89abcdef0123456789abcdef0123456789abcdef";

// ------------------------------------------------------------------------------------------------ P-1

#[test]
fn unpinned_suite_version_refuses_518() {
    let root = tmp("p1");
    let rows = [row(
        "FF-SCI-00",
        Some(ClosureId::Main),
        SCI,
        crates_io("=0.5.1"),
    )];
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::Main,
            vec![dep("fsci-linalg", "^0.5")],
            vec![],
        )],
    );
    has(
        &o,
        518,
        "app/Cargo.toml:5 (Main workspace, package app, dependency `fsci-linalg`): unpinned suite version: `fsci-linalg` = \"^0.5\"; FF-SCI-00 pins =0.5.1",
    );
    assert_eq!(o.exit(), 8);
}

#[test]
fn crates_family_marks_suite_package() {
    assert!(crate_matches("fsci-*", "fsci-linalg"));
    assert!(
        !crate_matches("fsci-*", "fsci"),
        "a family names `fsci-<x>`, not `fsci`"
    );
    assert!(!crate_matches("fsci-*", "fscipy"));
    let rows = [row(
        "FF-SCI-00",
        Some(ClosureId::Main),
        SCI,
        crates_io("=0.5.1"),
    )];
    assert_eq!(
        suite_row(&rows, ClosureId::Main, "fsci-linalg").map(|r| r.id.as_str()),
        Some("FF-SCI-00")
    );
    assert!(
        suite_row(&rows, ClosureId::Ingest, "fsci-linalg").is_none(),
        "a Main row does not cover Ingest"
    );
}

#[test]
fn exact_pin_from_row_passes() {
    let root = tmp("p1");
    let rows = [row(
        "FF-SCI-00",
        Some(ClosureId::Main),
        SCI,
        crates_io("=0.5.1"),
    )];
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::Main,
            vec![dep("fsci-linalg", "=0.5.1"), dep("serde", "^1")],
            vec![locked("fsci-linalg", "0.5.1", REG)],
        )],
    );
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(o.exit(), 0);
}

#[test]
fn asupersync_unpinned_518() {
    let root = tmp("p1");
    let rows = [row(
        "FF-AS-00",
        Some(ClosureId::Main),
        &["asupersync", "asupersync-*"],
        crates_io("=0.7.0"),
    )];
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::Main,
            vec![dep("asupersync", "^0.7")],
            vec![],
        )],
    );
    has(
        &o,
        518,
        "unpinned suite version: `asupersync` = \"^0.7\"; FF-AS-00 pins =0.7.0",
    );
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::Main,
            vec![dep("asupersync", "=0.7.0")],
            vec![locked("asupersync", "0.7.1", REG)],
        )],
    );
    has(&o, 518, "`asupersync` is locked at 0.7.1");
    assert_eq!(codes(&o), [518]);
}

#[test]
fn nix_unpinned_518_and_row_pin_read_passes() {
    let root = tmp("p1");
    let rows = [row(
        "FF-NIX-00",
        Some(ClosureId::Main),
        &["nix"],
        crates_io("=0.29.0"),
    )];
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::Main,
            vec![dep("nix", "^0.29")],
            vec![],
        )],
    );
    has(
        &o,
        518,
        "unpinned suite version: `nix` = \"^0.29\"; FF-NIX-00 pins =0.29.0",
    );
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::Main,
            vec![dep("nix", "=0.29.0")],
            vec![locked("nix", "0.28.0", REG)],
        )],
    );
    has(&o, 518, "`nix` is locked at 0.28.0");
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::Main,
            vec![dep("nix", "=0.29.0")],
            vec![locked("nix", "0.29.0", REG)],
        )],
    );
    assert!(
        o.findings.is_empty(),
        "nix_row_pin_read_passes: {:#?}",
        o.findings
    );
}

#[test]
fn ed25519_unpinned_518() {
    let root = tmp("p1");
    let rows = [row(
        "FF-ED25519-00",
        Some(ClosureId::Main),
        &["ed25519-dalek"],
        crates_io("=2.1.1"),
    )];
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::Main,
            vec![dep("ed25519-dalek", "2")],
            vec![],
        )],
    );
    has(
        &o,
        518,
        "unpinned suite version: `ed25519-dalek` = \"2\"; FF-ED25519-00 pins =2.1.1",
    );
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::Main,
            vec![dep("ed25519-dalek", "=2.1.1")],
            vec![locked("ed25519-dalek", "2.1.0", REG)],
        )],
    );
    has(&o, 518, "`ed25519-dalek` is locked at 2.1.0");
}

#[test]
fn nix_and_ed25519_dependency_without_row_refuses_518() {
    let root = tmp("p1");
    let o = judge(
        &root,
        &[],
        &[ws(
            &root,
            ClosureId::Main,
            vec![
                dep("nix", "=0.29.0"),
                dep("ed25519", "=2.2.3"),
                dep("ed25519-compact", "=2.1.1"),
            ],
            vec![],
        )],
    );
    has(&o, 518, "`nix` needs its FF-NIX-00 FMT-STACK-1 row");
    has(&o, 518, "`ed25519` needs its FF-ED25519-00 FMT-STACK-1 row");
    has(
        &o,
        518,
        "`ed25519-compact` needs its FF-ED25519-00 FMT-STACK-1 row",
    );
    assert_eq!(o.findings.len(), 3);
}

#[test]
fn unregistered_git_rev_refuses_518() {
    let root = tmp("p1");
    let git_dep = |rev: &str| Dependency {
        name: "fsim-core".into(),
        rename: None,
        req: "*".into(),
        source: Some(format!("git+file:///fixture/frankensim?rev={rev}")),
        path: None,
    };
    let o = judge(
        &root,
        &[],
        &[ws(&root, ClosureId::Main, vec![git_dep(C40)], vec![])],
    );
    has(
        &o,
        518,
        "unregistered git revision: `fsim-core` from `git+file:///fixture/frankensim",
    );
    let rows = [row(
        "FF-SIM-01",
        Some(ClosureId::Main),
        &["fsim-*"],
        git_rev(pin(C40, T40, Retrieval::Unverified)),
    )];
    let o = judge(
        &root,
        &rows,
        &[ws(&root, ClosureId::Main, vec![git_dep(C40)], vec![])],
    );
    assert!(
        o.findings.is_empty(),
        "the registered rev passes: {:#?}",
        o.findings
    );
    let other = "1111111111111111111111111111111111111111";
    let o = judge(
        &root,
        &rows,
        &[ws(&root, ClosureId::Main, vec![git_dep(other)], vec![])],
    );
    has(&o, 518, "FF-SIM-01 registers 0123456789abcdef");
}

#[test]
fn git_package_matching_no_row_refuses_518() {
    let root = tmp("p1");
    let src = format!("git+https://example.invalid/x?rev={C40}#{C40}");
    let o = judge(
        &root,
        &[],
        &[ws(
            &root,
            ClosureId::Main,
            vec![],
            vec![locked("stray", "0.1.0", &src)],
        )],
    );
    has(&o, 518, "unregistered git revision: git-sourced `stray`");
}

#[test]
fn suite_path_outside_worker_fsim_refuses_518() {
    let root = tmp("p1");
    let copy = root.join("third_party/fsci-linalg");
    fs::create_dir_all(&copy).expect("dir");
    let rows = [row("FF-SCI-00", None, SCI, crates_io("=0.5.1"))];
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::Main,
            vec![path_dep("fsci-linalg", &copy)],
            vec![],
        )],
    );
    has(
        &o,
        518,
        "suite path outside worker-fsim: `fsci-linalg` (FF-SCI-00)",
    );
}

#[test]
fn path_to_sibling_working_tree_refuses_518() {
    let root = tmp("p1");
    let sibling = tmp("sibling");
    let o = judge(
        &root,
        &[],
        &[ws(
            &root,
            ClosureId::Main,
            vec![path_dep("helper", &sibling)],
            vec![],
        )],
    );
    has(&o, 518, "a path to a sibling working tree: `");
    let nested = root.join("vendored/helper");
    fs::create_dir_all(nested.join(".git")).expect("nested .git");
    let o = judge(
        &root,
        &[],
        &[ws(
            &root,
            ClosureId::Main,
            vec![path_dep("helper", &nested)],
            vec![],
        )],
    );
    has(&o, 518, "is inside the git working tree");
    let member = root.join("fforest-core");
    fs::create_dir_all(&member).expect("dir");
    let o = judge(
        &root,
        &[],
        &[ws(
            &root,
            ClosureId::Main,
            vec![path_dep("fforest-core", &member)],
            vec![],
        )],
    );
    assert!(
        o.findings.is_empty(),
        "an in-repository path dependency passes: {:#?}",
        o.findings
    );
}

#[test]
fn git_rev_row_without_fallback_refuses_518() {
    let root = tmp("p1");
    let mut p = pin(C40, T40, Retrieval::Unverified);
    p.tag = None;
    let rows = [row(
        "FF-X-00",
        None,
        &[],
        Pin::GitRev {
            pin: p,
            fallback: " ".into(),
        },
    )];
    let o = judge(&root, &rows, &[]);
    has(&o, 518, "needs `tag` (or \"untagged\")");
    has(&o, 518, "needs a `fallback`");
}

#[test]
fn manifest_lines_are_found() {
    let text = "[package]\nname = \"a\"\n\n[dependencies]\nserde = \"1\"\nfoo.workspace = true\n\"bar\" = \"2\"\n\n[dev-dependencies.baz]\nversion = \"3\"\n";
    assert_eq!(manifest_line(text, "serde"), Some(5));
    assert_eq!(manifest_line(text, "foo"), Some(6));
    assert_eq!(manifest_line(text, "bar"), Some(7));
    assert_eq!(manifest_line(text, "baz"), Some(9));
    assert_eq!(manifest_line(text, "nope"), None);
}

// ------------------------------------------------------------------------------------------------ exports

/// Export `rev` of `f` with `git archive` into `root/worker-fsim/vendor/<name>/`.
fn export(f: &Fixture, root: &Path, name: &str, rev: &str) -> PathBuf {
    let dir = root.join(VENDOR).join(name);
    fs::create_dir_all(&dir).expect("vendor dir");
    let archive = Git::default()
        .cmd()
        .arg("-C")
        .arg(&f.work)
        .args(["archive", "--format=tar", rev])
        .output()
        .expect("git archive");
    assert!(archive.status.success());
    // `--ignore-zeros`: read to EOF, so macOS bsdtar does not exit before the archive's padding is written (EPIPE).
    let mut tar = Command::new("tar")
        .args(["-x", "--ignore-zeros", "-C"])
        .arg(&dir)
        .stdin(Stdio::piped())
        .spawn()
        .expect("tar");
    std::io::Write::write_all(tar.stdin.as_mut().expect("stdin"), &archive.stdout)
        .expect("feed tar");
    assert!(tar.wait().expect("tar").success());
    dir
}

const TREE_FILES: &[(&str, &str)] = &[
    ("README.md", "fixture\n"),
    ("crates/fsim-core/src/lib.rs", "pub fn f() {}\n"),
    (
        "crates/fsim-core/Cargo.toml",
        "[package]\nname = \"fsim-core\"\n",
    ),
    ("a.b", "dot sorts before slash\n"),
    ("a/x", "dir a\n"),
    ("tool.sh", "#!/bin/sh\necho hi\n"),
];

fn make_executable(f: &Fixture, rel: &str) -> (String, String) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(f.work.join(rel), fs::Permissions::from_mode(0o755)).expect("chmod");
    }
    f.commit(&[], "exec bit")
}

#[test]
fn vendor_tree_id_matches_passes() {
    for sha256_format in [false, true] {
        let f = Fixture::new(sha256_format, TREE_FILES);
        let (commit, tree) = make_executable(&f, "tool.sh");
        let root = tmp("export");
        let dir = export(&f, &root, "frankensim", &commit);
        assert_eq!(
            tree_id(&dir, sha256_format).expect("hash"),
            tree,
            "git's own tree id (sha256 {sha256_format})"
        );
        let rows = [row(
            "FF-SIM-00",
            Some(ClosureId::WorkerFsim),
            &["fsim-*"],
            Pin::Export {
                revs: vec![(
                    "frankensim".into(),
                    pin(&commit, &tree, Retrieval::Unverified),
                )],
            },
        )];
        assert!(
            judge_exports(&root, &rows).is_empty(),
            "sha256 {sha256_format}"
        );
        // worker_path_into_locked_export_accepted
        let w = ws(
            &root,
            ClosureId::WorkerFsim,
            vec![path_dep("fsim-core", &dir.join("crates/fsim-core"))],
            vec![],
        );
        let o = judge(&root, &rows, &[w]);
        assert!(o.findings.is_empty(), "{:#?}", o.findings);
        assert_eq!(
            o.pins.iter().map(|p| p.status).collect::<Vec<_>>(),
            ["candidate"]
        );
    }
}

#[test]
fn worker_path_into_unlisted_vendor_dir_refuses_518() {
    let root = tmp("export");
    let dir = root.join(VENDOR).join("unlisted/crates/fsim-core");
    fs::create_dir_all(&dir).expect("dir");
    let rows = [row(
        "FF-SIM-00",
        Some(ClosureId::WorkerFsim),
        &["fsim-*"],
        Pin::Export { revs: vec![] },
    )];
    let o = judge(
        &root,
        &rows,
        &[ws(
            &root,
            ClosureId::WorkerFsim,
            vec![path_dep("fsim-core", &dir)],
            vec![],
        )],
    );
    has(&o, 518, "`worker-fsim/vendor/unlisted` is no Export rev");
}

fn export_rows(name: &str, commit: &str, tree: &str) -> [FoundationRow; 1] {
    [row(
        "FF-SIM-00",
        Some(ClosureId::WorkerFsim),
        &["fsim-*"],
        Pin::Export {
            revs: vec![(name.into(), pin(commit, tree, Retrieval::Unverified))],
        },
    )]
}

#[test]
fn vendor_file_edited_or_mode_changed_refuses_518() {
    let f = Fixture::new(false, TREE_FILES);
    let (commit, tree) = make_executable(&f, "tool.sh");
    let root = tmp("export");
    let dir = export(&f, &root, "frankensim", &commit);
    let rows = export_rows("frankensim", &commit, &tree);
    fs::write(dir.join("README.md"), "fixturf\n").expect("edit one byte");
    let found = judge_exports(&root, &rows);
    assert!(
        found
            .iter()
            .any(|x| x.code == 518 && x.message.contains("a file or mode differs")),
        "{found:#?}"
    );
    fs::write(dir.join("README.md"), "fixture\n").expect("restore");
    assert!(judge_exports(&root, &rows).is_empty());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir.join("tool.sh"), fs::Permissions::from_mode(0o644))
            .expect("chmod -x");
        assert_eq!(
            judge_exports(&root, &rows).len(),
            1,
            "vendor_mode_changed_refuses_518"
        );
    }
}

#[test]
fn export_ignore_and_export_subst_revs_refuse_518() {
    for attr in ["secret.txt export-ignore\n", "version.txt export-subst\n"] {
        let f = Fixture::new(
            false,
            &[
                (".gitattributes", attr),
                ("secret.txt", "x\n"),
                ("version.txt", "$Format:%H$\n"),
            ],
        );
        let (commit, tree) = f.head();
        let root = tmp("export");
        export(&f, &root, "frankensim", &commit);
        let found = judge_exports(&root, &export_rows("frankensim", &commit, &tree));
        assert!(
            found
                .iter()
                .any(|x| x.message.contains("names export-ignore or export-subst")),
            "{attr}: {found:#?}"
        );
    }
}

// ------------------------------------------------------------------------------------------------ P-10

fn remote_row(id: &str, f: &Fixture, commit: &str, tree: &str, refname: &str) -> FoundationRow {
    row(
        id,
        None,
        &[],
        git_rev(pin(
            commit,
            tree,
            Retrieval::RemoteRef {
                remote: f.remote(),
                refname: refname.into(),
            },
        )),
    )
}

fn bundle_row(id: &str, commit: &str, tree: &str, sha256_hex: &str) -> FoundationRow {
    row(
        id,
        None,
        &[],
        git_rev(pin(
            commit,
            tree,
            Retrieval::Bundle {
                sha256: sha(sha256_hex),
                cas: Digest32([7; 32]),
            },
        )),
    )
}

#[test]
fn pushed_branch_commit_passes() {
    let f = Fixture::new(false, &[("a", "1\n")]);
    let (c, t) = f.head();
    let root = tmp("p10");
    let o = judge(
        &root,
        &[remote_row("FF-X-00", &f, &c, &t, "refs/heads/main")],
        &[],
    );
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(o.pins[0].status, "retrievable");
    assert_eq!(o.exit(), 0);
}

#[test]
fn unreachable_commit_no_bundle_refuses_529() {
    let f = Fixture::new(false, &[("a", "1\n")]);
    git(&f.work, &["checkout", "--quiet", "-b", "local-only"]);
    let (c, t) = f.commit(&[("b", "2\n")], "never pushed");
    let root = tmp("p10");
    let o = judge(
        &root,
        &[remote_row("FF-SIM-00", &f, &c, &t, "refs/heads/main")],
        &[],
    );
    has(&o, 529, "is not in a fresh clone of file://");
    assert_eq!(o.exit(), 8);
    // Present in the remote, but not reachable from the named ref.
    git(
        &f.work,
        &[
            "push",
            "--quiet",
            f.bare.to_str().expect("utf-8"),
            "local-only",
        ],
    );
    let o = judge(
        &root,
        &[remote_row("FF-SIM-00", &f, &c, &t, "refs/heads/main")],
        &[],
    );
    has(&o, 529, "is not reachable from `refs/heads/main`");
    let o = judge(
        &root,
        &[remote_row("FF-SIM-00", &f, &c, &t, "refs/heads/nope")],
        &[],
    );
    has(&o, 529, "has no ref `refs/heads/nope`");
}

#[test]
fn remote_tree_mismatch_refuses_529() {
    let f = Fixture::new(false, &[("a", "1\n")]);
    let (c, _) = f.head();
    let root = tmp("p10");
    let o = judge(
        &root,
        &[remote_row("FF-X-00", &f, &c, T40, "refs/heads/main")],
        &[],
    );
    has(&o, 529, &format!("the row says {T40}"));
}

#[test]
fn abbreviated_tag_only_and_missing_tree_refuse_529() {
    let f = Fixture::new(false, &[("a", "1\n")]);
    let (c, t) = f.head();
    let root = tmp("p10");
    let good = String::from_utf8(lock_bytes(&[remote_row(
        "FF-X-00",
        &f,
        &c,
        &t,
        "refs/heads/main",
    )]))
    .expect("utf-8");
    for (case, from, to) in [
        (
            "abbreviated",
            format!("commit = \"{c}\""),
            format!("commit = \"{}\"", &c[..12]),
        ),
        (
            "tag-only",
            format!("commit = \"{c}\""),
            "commit = \"v1.2.0\"".to_owned(),
        ),
        ("missing tree", format!("tree = \"{t}\"\n"), String::new()),
    ] {
        assert_eq!(good.matches(&from).count(), 1, "{case}");
        let o = evaluate(&root, good.replace(&from, &to).as_bytes(), &[], &offline());
        assert_eq!(codes(&o), [529], "{case}: {:#?}", o.findings);
        assert_eq!(o.exit(), 8, "{case}");
    }
}

#[test]
fn verified_bundle_passes_from_the_delivery_dir() {
    let f = Fixture::new(false, &[("a", "1\n")]);
    let (c, t) = f.head();
    let root = tmp("p10");
    let s = f.bundle_into(&root, "main");
    assert!(
        root.join(BUNDLES).join(format!("{s}.bundle")).is_file(),
        "bundle_read_from_delivery_dir"
    );
    assert!(
        !root.join("cas").exists() && !root.join(".cas").exists(),
        "cas_never_read: no CAS exists"
    );
    let o = judge(&root, &[bundle_row("FF-FA-00", &c, &t, &s)], &[]);
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(o.pins[0].status, "retrievable");
}

#[test]
fn bundle_file_missing_refuses_529() {
    let root = tmp("p10");
    let o = judge(
        &root,
        &[bundle_row("FF-FA-00", C40, T40, &"ab".repeat(32))],
        &[],
    );
    has(
        &o,
        529,
        &format!(
            "docs/delivery/bundles/{}.bundle` cannot be read",
            "ab".repeat(32)
        ),
    );
}

#[test]
fn bundle_sha256_checked_before_verify() {
    let f = Fixture::new(false, &[("a", "1\n")]);
    let (c, t) = f.head();
    let root = tmp("p10");
    let s = f.bundle_into(&root, "main");
    let path = root.join(BUNDLES).join(format!("{s}.bundle"));
    let mut bytes = fs::read(&path).expect("bundle");
    let n = bytes.len();
    bytes[n - 1] ^= 0xff;
    fs::write(&path, &bytes).expect("corrupt");
    let o = judge(&root, &[bundle_row("FF-FA-00", &c, &t, &s)], &[]);
    has(
        &o,
        529,
        &format!("has SHA-256 {}, the row says {s}", sha256::hex(&bytes)),
    );
    assert!(
        !o.findings.iter().any(|f| f.message.contains("verify")),
        "verify never ran on mismatched bytes"
    );
}

#[test]
fn bundle_tree_mismatch_refuses_529() {
    let f = Fixture::new(false, &[("a", "1\n")]);
    let (c, _) = f.head();
    let root = tmp("p10");
    let s = f.bundle_into(&root, "main");
    let o = judge(&root, &[bundle_row("FF-FA-00", &c, T40, &s)], &[]);
    has(&o, 529, &format!("the row says {T40}"));
}

#[test]
fn sha256_object_format_repo_passes() {
    let f = Fixture::new(true, &[("a", "1\n")]);
    let (c, t) = f.head();
    assert_eq!((c.len(), t.len()), (64, 64));
    let root = tmp("p10");
    let s = f.bundle_into(&root, "main");
    let o = judge(
        &root,
        &[
            remote_row("FF-X-00", &f, &c, &t, "main"),
            bundle_row("FF-Y-00", &c, &t, &s),
        ],
        &[],
    );
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(
        o.pins.iter().map(|p| p.status).collect::<Vec<_>>(),
        ["retrievable", "retrievable"]
    );
}

#[test]
fn unverified_row_reported_candidate_and_never_admitted() {
    let root = tmp("p10");
    let mut r = row(
        "FF-SIM-00",
        None,
        &[],
        git_rev(pin(C40, T40, Retrieval::Unverified)),
    );
    let o = judge(&root, std::slice::from_ref(&r), &[]);
    assert!(o.findings.is_empty());
    assert_eq!(o.pins[0].status, "candidate");
    assert!(report(&o).contains(&format!(
        "pin FF-SIM-00 {C40} candidate (local unpublished commit)"
    )));
    r.admitted = Some(Admission {
        artifact: "fixture".into(),
        gate: Digest32([9; 32]),
        probes: vec![],
    });
    let (found, _) = judge_git_pins(&root, &[r], &offline());
    assert!(
        found
            .iter()
            .any(|f| f.code == 529 && f.message.contains("admitted at an Unverified pin")),
        "{found:#?}"
    );
}

#[test]
fn offline_remote_ref_exits_5() {
    let root = tmp("p10");
    let r = row(
        "FF-X-00",
        None,
        &[],
        git_rev(pin(
            C40,
            T40,
            Retrieval::RemoteRef {
                remote: "https://example.invalid/owner/repo.git".into(),
                refname: "refs/heads/main".into(),
            },
        )),
    );
    let o = judge(&root, &[r], &[]);
    assert!(o.findings.is_empty(), "no refusal code: {:#?}", o.findings);
    assert_eq!(o.pins[0].status, "unchecked");
    assert_eq!(o.exit(), 5, "never passes");
    assert!(!report(&o).contains("FFOREST-REF-"));
    assert!(
        String::from_utf8(json_report(&o))
            .expect("utf-8")
            .contains("\"status\":\"unchecked\"")
    );
}

#[test]
fn owner_pins_accept_push_or_bundle() {
    // Fixture stand-ins for FF-SIM-00 and FF-FA-00 (the owner's real commits are not in this repository).
    for id in ["FF-SIM-00", "FF-FA-00"] {
        let f = Fixture::new(false, &[("owner", id)]);
        let (c, t) = f.head();
        let root = tmp("owner");
        let s = f.bundle_into(&root, "main");
        let rows = [
            remote_row(id, &f, &c, &t, "refs/heads/main"),
            bundle_row(id, &c, &t, &s),
            row(id, None, &[], git_rev(pin(&c, &t, Retrieval::Unverified))),
        ];
        let (found, pins) = judge_git_pins(&root, &rows, &offline());
        assert!(found.is_empty(), "{id}: {found:#?}");
        assert_eq!(
            pins.iter().map(|p| p.status).collect::<Vec<_>>(),
            ["retrievable", "retrievable", "candidate"],
            "{id}"
        );
    }
}

#[test]
fn property_retrievable_iff_reachable_and_tree_matches() {
    // Seed 0x00FF_0012. Each trial: a small history with a side branch; push main always and side by coin; bundle
    // main or side; pick a commit, a retrieval, and whether the row's tree is corrupted.
    let mut state = 0x00FF_0012_u64;
    for trial in 0..10 {
        let f = Fixture::new(false, &[("t", "0\n")]);
        let mut main = vec![f.head()];
        for i in 0..(1 + splitmix(&mut state) % 3) {
            main.push(f.commit(&[("m", &format!("{trial}-{i}\n"))], "main"));
        }
        git(
            &f.work,
            &["push", "--quiet", f.bare.to_str().expect("utf-8"), "main"],
        );
        git(&f.work, &["checkout", "--quiet", "-b", "side"]);
        let mut side = Vec::new();
        for i in 0..(1 + splitmix(&mut state) % 2) {
            side.push(f.commit(&[("s", &format!("{trial}-{i}\n"))], "side"));
        }
        let side_pushed = splitmix(&mut state).is_multiple_of(2);
        if side_pushed {
            git(
                &f.work,
                &["push", "--quiet", f.bare.to_str().expect("utf-8"), "side"],
            );
        }
        let all: Vec<&(String, String)> = main.iter().chain(&side).collect();
        let (c, t) = all[(splitmix(&mut state) as usize) % all.len()];
        let on_main = main.iter().any(|(m, _)| m == c);
        let corrupt = splitmix(&mut state).is_multiple_of(4);
        let tree = if corrupt { T40.to_owned() } else { t.clone() };
        let root = tmp("prop");
        let (r, expect) = if splitmix(&mut state).is_multiple_of(2) {
            let refname = if splitmix(&mut state).is_multiple_of(2) {
                "refs/heads/main"
            } else {
                "refs/heads/side"
            };
            // side branched from main's tip, so a pushed side reaches every commit; main reaches only its own.
            let reachable = if refname == "refs/heads/main" {
                on_main
            } else {
                side_pushed
            };
            (
                remote_row("FF-P-00", &f, c, &tree, refname),
                reachable && !corrupt,
            )
        } else {
            let branch = if splitmix(&mut state).is_multiple_of(2) {
                "main"
            } else {
                "side"
            };
            let s = f.bundle_into(&root, branch);
            (
                bundle_row("FF-P-00", c, &tree, &s),
                (branch == "side" || on_main) && !corrupt,
            )
        };
        let o = judge(&root, std::slice::from_ref(&r), &[]);
        assert_eq!(
            o.exit() == 0,
            expect,
            "trial {trial}: commit {c} on_main {on_main} corrupt {corrupt}: {:#?}",
            o.findings
        );
        if !expect {
            assert_eq!(codes(&o), [529], "trial {trial}");
        }
    }
}

/// The real lock offline: P-1 passes, and FF-SIM-00's two Lift rows (one Export rev, `frankensim`, retrieved from
/// FrankenSim's `main`) are `unchecked`, so the run exits 5 and never passes without the network. The networked run is
/// check_pins_e2e's `real_tree_pins`.
#[test]
fn real_tree_offline_ff_sim_00_unchecked_and_passes_p1() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bytes = fs::read(root.join(stack::LOCK)).expect("stack lock");
    let wss = load_workspaces(&root).expect("cargo metadata");
    assert!(
        wss.iter().any(|w| w.closure == ClosureId::Main)
            && wss.iter().any(|w| w.closure == ClosureId::Ingest)
    );
    let o = evaluate(&root, &bytes, &wss, &offline());
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert_eq!(
        o.pins
            .iter()
            .map(|p| (
                p.row.as_str(),
                p.name.as_deref(),
                p.commit.as_str(),
                p.status
            ))
            .collect::<Vec<_>>(),
        [(
            "FF-SIM-00",
            Some("frankensim"),
            "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87",
            "unchecked"
        ); 2]
    );
    assert_eq!(o.exit(), 5);
}

#[test]
fn git_commands_ignore_the_callers_repository() {
    let cmd = Git::default().cmd();
    for name in ONE_REPOSITORY {
        assert!(
            cmd.get_envs()
                .any(|(key, value)| key == name && value.is_none()),
            "{name}"
        );
    }
}
