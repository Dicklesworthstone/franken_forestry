//! BD-012 e2e: the real `xtask check-pins` and `xtask check-features` on the real tree (exit 0), then on fixture trees
//! built under `target/e2e/check_pins/<run>/` with real git repositories and real cargo workspaces (read by the
//! binary's own `cargo metadata --no-deps --offline`), one done_when case each. Every remote is a local bare
//! repository reached by file://; the offline step passes `--offline`, so git refuses https before connecting. Only
//! `real_tree_pins` touches the network: it clones FrankenSim from GitHub to verify FF-SIM-00 (P-10 RemoteRef). Each step prints one `PINS-E2E <json>` line; `bash e2e/check_pins.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/check_pins.ndjson`. `input_sha256` is the SHA-256 of the manifest, lock or bundle under
//! test.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use xtask::pins::{BUNDLES, Git, VENDOR};
use xtask::sha256;
use xtask::stack::{
    self, ClosureId, Digest32, FoundationRow, GitObjectId, GitPin, Pin, Posture, Retrieval, Sha256,
    StackLock,
};
use xtask::toml;

const BIN: &str = env!("CARGO_BIN_EXE_xtask");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs() as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn write(p: &Path, text: &str) {
    fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
    fs::write(p, text).expect("write");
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

fn gid(hex: &str) -> GitObjectId {
    let b: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
        .collect();
    if b.len() == 20 {
        GitObjectId::Sha1(b.try_into().expect("20"))
    } else {
        GitObjectId::Sha256(b.try_into().expect("32"))
    }
}

fn row(id: &str, closure: ClosureId, crates: &[&str], pin: Pin) -> FoundationRow {
    FoundationRow {
        id: id.into(),
        repo: "fixture".into(),
        posture: if matches!(pin, Pin::Export { .. }) {
            Posture::Worker
        } else {
            Posture::Consume
        },
        closure: Some(closure),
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

fn git_pin(commit: &str, tree: &str, retrieval: Retrieval) -> GitPin {
    GitPin {
        commit: gid(commit),
        tree: gid(tree),
        tag: Some("untagged".into()),
        retrieval,
    }
}

fn git_rev(commit: &str, tree: &str, retrieval: Retrieval) -> Pin {
    Pin::GitRev {
        pin: git_pin(commit, tree, retrieval),
        fallback: "vendor the last release".into(),
    }
}

fn stack_lock(dir: &Path, rows: &[FoundationRow]) {
    let bytes = toml::to_canonical(&stack::encode(&StackLock {
        foundations: rows.to_vec(),
        archive_licences: vec![],
    }));
    fs::create_dir_all(dir).expect("dir");
    fs::write(dir.join(stack::LOCK), bytes).expect("stack lock");
}

/// A cargo workspace at `dir` with one member `app` declaring `deps` (lines of `[dependencies]`).
fn workspace(dir: &Path, deps: &str) -> PathBuf {
    write(
        &dir.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = [\"app\"]\n",
    );
    write(&dir.join("app/src/lib.rs"), "");
    let manifest = dir.join("app/Cargo.toml");
    write(
        &manifest,
        &format!(
            "[package]\nname = \"app\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\n{deps}"
        ),
    );
    manifest
}

fn crate_dir(dir: &Path, name: &str) {
    write(
        &dir.join("Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"0.5.1\"\nedition = \"2024\"\n"),
    );
    write(&dir.join("src/lib.rs"), "");
}

/// A fixture repository with a bare remote that has `main`: (work, bare, commit, tree).
fn fixture_repo(base: &Path, files: &[(&str, &str)]) -> (PathBuf, PathBuf, String, String) {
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
    for (rel, text) in files {
        write(&work.join(rel), text);
    }
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "--quiet", "-m", "fixture"]);
    git(
        &work,
        &["push", "--quiet", bare.to_str().expect("utf-8"), "main"],
    );
    let (c, t) = (
        git(&work, &["rev-parse", "HEAD"]),
        git(&work, &["rev-parse", "HEAD^{tree}"]),
    );
    (work, bare, c, t)
}

fn bundle(work: &Path, root: &Path) -> (String, PathBuf) {
    fs::create_dir_all(root).expect("root");
    let tmp = root.join("x.bundle.tmp");
    git(
        work,
        &["bundle", "create", tmp.to_str().expect("utf-8"), "main"],
    );
    let bytes = fs::read(&tmp).expect("bundle");
    let s = sha256::hex(&bytes);
    let p = root.join(BUNDLES).join(format!("{s}.bundle"));
    fs::create_dir_all(p.parent().expect("parent")).expect("dir");
    fs::write(&p, bytes).expect("place");
    (s, p)
}

fn sha(hex: &str) -> Sha256 {
    let b: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
        .collect();
    Sha256(b.try_into().expect("32"))
}

fn export(work: &Path, rev: &str, dir: &Path) {
    fs::create_dir_all(dir).expect("vendor");
    let archive = Git::default()
        .cmd()
        .arg("-C")
        .arg(work)
        .args(["archive", "--format=tar", rev])
        .output()
        .expect("archive");
    assert!(archive.status.success());
    // `--ignore-zeros`: read to EOF, so macOS bsdtar does not exit before the archive's padding is written (EPIPE).
    let mut tar = Command::new("tar")
        .args(["-x", "--ignore-zeros", "-C"])
        .arg(dir)
        .stdin(Stdio::piped())
        .spawn()
        .expect("tar");
    std::io::Write::write_all(tar.stdin.as_mut().expect("stdin"), &archive.stdout).expect("feed");
    assert!(tar.wait().expect("tar").success());
}

struct Step {
    name: &'static str,
    cmd: &'static str,
    root: PathBuf,
    extra: Vec<&'static str>,
    exit: i32,
    /// Text a `check-<cmd>: ` stderr line (or, for exit 0/5, the stdout summary) must contain.
    needle: String,
    input: PathBuf,
}

const C40: &str = "0123456789abcdef0123456789abcdef01234567";
const T40: &str = "89abcdef0123456789abcdef0123456789abcdef";

#[test]
fn check_pins_e2e() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let run = repo()
        .join("target/e2e/check_pins")
        .join(format!("{}-{nanos}", std::process::id()));
    fs::create_dir_all(&run).expect("run dir");
    let run = fs::canonicalize(&run).expect("canonical");
    let dir = |s: &str| run.join(s);
    let mut steps = Vec::new();
    let step = |name, cmd, root: PathBuf, exit, needle: &str, input: PathBuf| Step {
        name,
        cmd,
        root,
        extra: vec![],
        exit,
        needle: needle.to_owned(),
        input,
    };
    steps.push(step(
        "real_tree_pins",
        "check-pins",
        repo(),
        0,
        "check-pins: ok: ",
        repo().join("franken-stack.lock"),
    ));
    steps.push(step(
        "real_tree_features",
        "check-features",
        repo(),
        0,
        "check-features: ok: ",
        repo().join("Cargo.toml"),
    ));

    // P-1: a worker path into a locked export is accepted; an edited export is not.
    let (work, _, c, t) = fixture_repo(
        &dir("sim"),
        &[
            (
                "crates/fsim-core/Cargo.toml",
                "[package]\nname = \"fsim-core\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("crates/fsim-core/src/lib.rs", "pub fn f() {}\n"),
            ("README.md", "frankensim fixture\n"),
        ],
    );
    for (name, edit) in [
        ("worker_path_accepted", false),
        ("vendor_tree_mismatch_518", true),
    ] {
        let root = dir(name);
        let ws = root.join("worker-fsim");
        export(&work, &c, &ws.join("vendor/frankensim"));
        if edit {
            fs::write(
                ws.join("vendor/frankensim/README.md"),
                "frankensim fixturE\n",
            )
            .expect("edit");
        }
        workspace(
            &ws,
            "fsim-core = { path = \"../vendor/frankensim/crates/fsim-core\" }\n",
        );
        let revs = vec![(
            "frankensim".to_owned(),
            git_pin(&c, &t, Retrieval::Unverified),
        )];
        stack_lock(
            &root,
            &[row(
                "FF-SIM-00",
                ClosureId::WorkerFsim,
                &["fsim-*"],
                Pin::Export { revs },
            )],
        );
        let input = ws.join("vendor/frankensim/README.md");
        steps.push(if edit {
            step(name, "check-pins", root, 8, &format!("FFOREST-REF-518 DependencyRowIncomplete: FF-SIM-00 ({c}) export `{VENDOR}/frankensim`"), input)
        } else {
            step(name, "check-pins", root, 0, "check-pins: ok: ", ws.join("app/Cargo.toml"))
        });
    }

    // P-1 refusals (518) on the main workspace.
    let sci = row(
        "FF-SCI-00",
        ClosureId::Main,
        &["fsci-*"],
        Pin::CratesIo {
            exact: "=0.5.1".into(),
        },
    );
    let cases: Vec<(&'static str, String, Vec<FoundationRow>, &str)> = vec![
        (
            "unpinned_suite_518",
            "fsci-linalg = \"0.5\"\n".into(),
            vec![sci.clone()],
            "unpinned suite version: `fsci-linalg` = \"^0.5\"; FF-SCI-00 pins =0.5.1",
        ),
        (
            "unregistered_git_rev_518",
            format!("fsim-core = {{ git = \"file:///fixture/frankensim\", rev = \"{C40}\" }}\n"),
            vec![],
            "unregistered git revision: `fsim-core`",
        ),
        (
            "suite_path_outside_worker_518",
            "fsci-linalg = { path = \"../third_party/fsci-linalg\" }\n".into(),
            vec![sci],
            "suite path outside worker-fsim",
        ),
        (
            "sibling_working_tree_518",
            "helper = { path = \"../../sibling\" }\n".into(),
            vec![],
            "a path to a sibling working tree",
        ),
        (
            "asupersync_unpinned_518",
            "asupersync = \"0.7\"\n".into(),
            vec![row(
                "FF-AS-00",
                ClosureId::Main,
                &["asupersync", "asupersync-*"],
                Pin::CratesIo {
                    exact: "=0.7.0".into(),
                },
            )],
            "unpinned suite version: `asupersync` = \"^0.7\"; FF-AS-00 pins =0.7.0",
        ),
        (
            "nix_unpinned_518",
            "nix = \"0.29\"\n".into(),
            vec![row(
                "FF-NIX-00",
                ClosureId::Main,
                &["nix"],
                Pin::CratesIo {
                    exact: "=0.29.0".into(),
                },
            )],
            "unpinned suite version: `nix` = \"^0.29\"; FF-NIX-00 pins =0.29.0",
        ),
        (
            "ed25519_unpinned_518",
            "ed25519-dalek = \"2\"\n".into(),
            vec![row(
                "FF-ED25519-00",
                ClosureId::Main,
                &["ed25519-dalek"],
                Pin::CratesIo {
                    exact: "=2.1.1".into(),
                },
            )],
            "unpinned suite version: `ed25519-dalek` = \"^2\"; FF-ED25519-00 pins =2.1.1",
        ),
    ];
    // One sibling working tree beside the fixture roots (outside each of them).
    crate_dir(&run.join("sibling"), "helper");
    git(&run.join("sibling"), &["init", "--quiet"]);
    for (name, deps, rows, needle) in cases {
        let root = dir(name);
        let manifest = workspace(&root, &deps);
        crate_dir(&root.join("third_party/fsci-linalg"), "fsci-linalg");
        stack_lock(&root, &rows);
        let dep = deps.split_whitespace().next().unwrap_or("");
        let needle = format!(
            "FFOREST-REF-518 DependencyRowIncomplete: app/Cargo.toml:7 (Main workspace, package app, dependency `{dep}`): {needle}"
        );
        steps.push(step(name, "check-pins", root, 8, &needle, manifest));
    }

    // P-5 (517).
    for (name, pkg, file) in [
        ("feature_in_growth_517", "fforest-growth", "src/lib.rs"),
        ("feature_in_xtask_517", "xtask", "src/main.rs"),
    ] {
        let root = dir(name);
        write(
            &root.join("Cargo.toml"),
            &format!("[workspace]\nresolver = \"3\"\nmembers = [\"{pkg}\"]\n"),
        );
        write(
            &root.join(pkg).join("Cargo.toml"),
            &format!("[package]\nname = \"{pkg}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"),
        );
        write(
            &root.join(pkg).join(file),
            "//! fixture\n#![feature(portable_simd)]\n",
        );
        let input = root.join(pkg).join(file);
        steps.push(step(name, "check-features", root, 8, &format!("FFOREST-REF-517 FeatureGateInForestry: {pkg}/{file}:2: `#![feature(portable_simd)]`"), input));
    }

    // P-10 (529) and the passes.
    let (work, bare, c, t) = fixture_repo(&dir("fa"), &[("README.md", "fa fixture\n")]);
    let remote = format!("file://{}", bare.display());
    let rr = |refname: &str| Retrieval::RemoteRef {
        remote: remote.clone(),
        refname: refname.into(),
    };
    git(&work, &["checkout", "--quiet", "-b", "local-only"]);
    write(&work.join("local.txt"), "never pushed\n");
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "--quiet", "-m", "local"]);
    let (lc, lt) = (
        git(&work, &["rev-parse", "HEAD"]),
        git(&work, &["rev-parse", "HEAD^{tree}"]),
    );
    git(&work, &["checkout", "--quiet", "main"]);
    let p10: Vec<(&'static str, i32, Pin, &str)> = vec![
        (
            "pushed_branch_passes",
            0,
            git_rev(&c, &t, rr("refs/heads/main")),
            "check-pins: ok: ",
        ),
        (
            "unreachable_commit_529",
            8,
            git_rev(&lc, &lt, rr("refs/heads/main")),
            "FFOREST-REF-529 PinUnretrievable: FF-FA-00 (",
        ),
        (
            "missing_bundle_529",
            8,
            git_rev(
                &c,
                &t,
                Retrieval::Bundle {
                    sha256: sha(&"ab".repeat(32)),
                    cas: Digest32([7; 32]),
                },
            ),
            "cannot be read",
        ),
    ];
    for (name, exit, p, needle) in p10 {
        let root = dir(name);
        stack_lock(&root, &[row("FF-FA-00", ClosureId::Main, &[], p)]);
        steps.push(step(
            name,
            "check-pins",
            root.clone(),
            exit,
            needle,
            root.join(stack::LOCK),
        ));
    }
    for (name, corrupt) in [
        ("verified_bundle_passes", false),
        ("bundle_sha256_mismatch_529", true),
    ] {
        let root = dir(name);
        let (s, path) = bundle(&work, &root);
        if corrupt {
            let mut b = fs::read(&path).expect("bundle");
            let n = b.len();
            b[n - 1] ^= 0xff;
            fs::write(&path, b).expect("corrupt");
        }
        stack_lock(
            &root,
            &[row(
                "FF-FA-00",
                ClosureId::Main,
                &[],
                git_rev(
                    &c,
                    &t,
                    Retrieval::Bundle {
                        sha256: sha(&s),
                        cas: Digest32([7; 32]),
                    },
                ),
            )],
        );
        let (exit, needle) = if corrupt {
            (8, format!("the row says {s}"))
        } else {
            (0, "check-pins: ok: ".to_owned())
        };
        steps.push(Step {
            name,
            cmd: "check-pins",
            root,
            extra: vec![],
            exit,
            needle,
            input: path,
        });
    }
    let root = dir("abbreviated_rev_529");
    stack_lock(
        &root,
        &[row(
            "FF-FA-00",
            ClosureId::Main,
            &[],
            git_rev(&c, &t, rr("refs/heads/main")),
        )],
    );
    let text = fs::read_to_string(root.join(stack::LOCK))
        .expect("lock")
        .replace(
            &format!("commit = \"{c}\""),
            &format!("commit = \"{}\"", &c[..12]),
        );
    fs::write(root.join(stack::LOCK), text).expect("abbreviate");
    steps.push(step(
        "abbreviated_rev_529",
        "check-pins",
        root.clone(),
        8,
        "is abbreviated: a git pin is a full object id (P-10)",
        root.join(stack::LOCK),
    ));
    let root = dir("offline_remote_ref_exits_5");
    let https = Retrieval::RemoteRef {
        remote: "https://example.invalid/owner/repo.git".into(),
        refname: "refs/heads/main".into(),
    };
    stack_lock(
        &root,
        &[row(
            "FF-FA-00",
            ClosureId::Main,
            &[],
            git_rev(C40, T40, https),
        )],
    );
    steps.push(Step {
        name: "offline_remote_ref_exits_5",
        cmd: "check-pins",
        root: root.clone(),
        extra: vec!["--offline"],
        exit: 5,
        needle: "check-pins: unchecked (network unavailable; this never passes)".into(),
        input: root.join(stack::LOCK),
    });

    let mut failed = Vec::new();
    for s in &steps {
        let out = Command::new(BIN)
            .arg(s.cmd)
            .arg("--root")
            .arg(&s.root)
            .args(&s.extra)
            .output()
            .expect("run xtask");
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let prefix = format!("{}: ", s.cmd);
        let found = if s.exit == 8 {
            stderr
                .lines()
                .any(|l| l.starts_with(&prefix) && l.contains(&s.needle))
        } else {
            stdout.lines().any(|l| l.contains(&s.needle))
        };
        let no_code = s.exit != 5 || !format!("{stdout}{stderr}").contains("FFOREST-REF-");
        let pass = code == s.exit && found && no_code;
        let observed = format!(
            "{}; {}",
            stdout.lines().last().unwrap_or(""),
            stderr
                .lines()
                .filter(|l| l.starts_with(&prefix))
                .take(2)
                .collect::<Vec<_>>()
                .join(" | ")
        );
        println!(
            "PINS-E2E {{\"ts\":{},\"bead\":\"BD-012\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\"observed\":{},\
             \"verdict\":\"{}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(s.name),
            sha256::hex(&fs::read(&s.input).unwrap_or_default()),
            json_str(&format!("exit {}, `{}`", s.exit, s.needle)),
            json_str(&observed),
            if pass { "pass" } else { "fail" },
        );
        if !pass {
            failed.push(format!(
                "{}: exit {code}\nstdout:\n{stdout}\nstderr:\n{stderr}",
                s.name
            ));
        }
    }
    assert!(failed.is_empty(), "failed steps:\n{}", failed.join("\n"));
    let _ = fs::remove_dir_all(&run);
}
