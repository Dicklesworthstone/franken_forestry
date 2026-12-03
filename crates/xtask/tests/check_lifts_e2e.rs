//! BD-017 e2e: the real `xtask check-lifts` and `xtask check-contracts` on the real tree (exit 0, L-08 `verified`
//! from FF-SIM-00's RemoteRef), then on fixture trees built under `target/e2e/check_lifts/<run>/`: an
//! origin repository with a bare file:// remote, the header patch, a fixture crate whose golden really runs through
//! `cargo test -p fixture-lift --locked -- --exact tests::golden` (passing, then failing), a changed origin byte, a
//! changed target byte, a renamed patch, a header edit, a byte planted in a copy of `crates/xtask/src/blake3.rs` replayed from
//! its own origin blob, an Unverified pin replayed with `--origin` (candidate), a dangling `L-99` citation and an
//! uncited A-03. Only the real-tree check-lifts step touches the network (it fetches FF-SIM-00 from GitHub once per
//! origin mirror). Each step prints one `LIFTS-E2E <json>` line; `bash e2e/check_lifts.sh`
//! collects them into `${E2E_LOG_DIR:-target/e2e}/check_lifts.ndjson`. `input_sha256` is the SHA-256 of the target
//! file (or contract) under test.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::gates::Milestone;
use xtask::lifts::{self, LiftFile, LiftRegistry, LiftRow, PATCHES, REGISTRY};
use xtask::pins::Git;
use xtask::stack::{self, ClosureId, FoundationRow, GitPin, Pin, Posture, Retrieval, StackLock};
use xtask::{allowlist, contracts, refusals, sha256, toml};

#[path = "support/undo_lift.rs"]
mod undo;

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

fn write(p: &Path, bytes: impl AsRef<[u8]>) {
    fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
    fs::write(p, bytes).expect("write");
}

fn copy(from_root: &Path, to_root: &Path, rel: &str) {
    write(
        &to_root.join(rel),
        fs::read(from_root.join(rel)).expect(rel),
    );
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

/// An origin repository (work tree, bare remote with `main`): (work, remote url, commit, tree).
fn origin_repo(base: &Path, files: &[(&str, &[u8])]) -> (PathBuf, String, String, String) {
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
    for (rel, bytes) in files {
        write(&work.join(rel), bytes);
    }
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "--quiet", "-m", "origin"]);
    git(
        &work,
        &["push", "--quiet", bare.to_str().expect("utf-8"), "main"],
    );
    let (c, t) = (
        git(&work, &["rev-parse", "HEAD"]),
        git(&work, &["rev-parse", "HEAD^{tree}"]),
    );
    (work, format!("file://{}", bare.display()), c, t)
}

fn fsim_lock(dir: &Path, commit: &str, tree: &str, retrieval: Retrieval) {
    let pin = GitPin {
        commit: lifts::full_id(commit).expect("commit"),
        tree: lifts::full_id(tree).expect("tree"),
        tag: Some("untagged".into()),
        retrieval,
    };
    let row = FoundationRow {
        id: "FF-SIM-00".into(),
        repo: "frankensim".into(),
        posture: Posture::Lift,
        closure: Some(ClosureId::Main),
        pin: Pin::GitRev {
            pin,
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
    let bytes = toml::to_canonical(&stack::encode(&StackLock {
        foundations: vec![row],
        archive_licences: vec![],
    }));
    write(&dir.join(stack::LOCK), bytes);
}

fn remote_ref(url: &str) -> Retrieval {
    Retrieval::RemoteRef {
        remote: url.to_owned(),
        refname: "refs/heads/main".into(),
    }
}

const ORIGIN_A: &str = "//! fs-a: a fixture origin file.\npub fn answer() -> u32 {\n    42\n}\n// excluded: the lift drops this line\npub fn double(x: u32) -> u32 {\n    2 * x\n}\n";
const LICENSE: &[u8] = b"MIT License (fixture)\n";
const PATH_A: &str = "crates/fs-a/src/lib.rs";
const TARGET: &str = "crates/fixture-lift/src/lifted.rs";
const LOCK: &str = "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"fixture-lift\"\nversion = \"0.1.0\"\n";

fn header_patch(commit: &str) -> String {
    let h = lifts::header(
        "frankensim",
        PATH_A,
        commit,
        &sha256::hex(LICENSE),
        "L-01",
        &[(5, 5)],
    );
    format!(
        "--- a/{PATH_A}\n+++ b/{TARGET}\n@@ -1,6 +1,9 @@\n+{}\n+{}\n+{}\n+{}\n //! fs-a: a fixture origin file.\n pub fn answer() -> u32 {{\n     42\n }}\n-// excluded: the lift drops this line\n pub fn double(x: u32) -> u32 {{\n",
        h[0], h[1], h[2], h[3]
    )
}

/// A fixture tree: workspace, fixture crate (golden expecting `want`), contract, registry, patch, lock and allowlist.
fn lift_tree(
    root: &Path,
    commit: &str,
    blob: &str,
    want: u32,
    patch: &str,
    edit_name: Option<&str>,
) {
    write(
        &root.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/fixture-lift\"]\n",
    );
    write(&root.join("Cargo.lock"), LOCK);
    write(
        &root.join("crates/fixture-lift/Cargo.toml"),
        "[package]\nname = \"fixture-lift\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    write(
        &root.join("crates/fixture-lift/src/lib.rs"),
        format!(
            "pub mod lifted;\n\n#[cfg(test)]\nmod tests {{\n    #[test]\n    fn golden() {{\n        assert_eq!(crate::lifted::answer(), {want});\n        assert_eq!(crate::lifted::double(21), 42);\n    }}\n}}\n"
        ),
    );
    write(
        &root.join("crates/fixture-lift/CONTRACT.md"),
        "## Stack, lifts and analogues\n\nLift L-01.\n",
    );
    let hex = sha256::hex(patch.as_bytes());
    let name = edit_name.map_or_else(|| hex.clone(), str::to_owned);
    write(&root.join(PATCHES).join(format!("{name}.patch")), patch);
    let (_, bytes) = lifts::replay(ORIGIN_A.as_bytes(), &[patch.as_bytes().to_vec()], &[(5, 5)])
        .expect("replay");
    write(&root.join(TARGET), bytes);
    let reg = LiftRegistry {
        lifts: vec![LiftRow {
            id: "L-01".into(),
            origin: "frankensim".into(),
            rev: lifts::full_id(commit).expect("rev"),
            target: "fixture-lift::lifted".into(),
            golden: "tests::golden".into(),
            unlock: Milestone::M0,
            files: vec![LiftFile {
                path: PATH_A.into(),
                blob: lifts::full_id(blob).expect("blob"),
                edits: vec![name],
                excluded_ranges: vec![(5, 5)],
            }],
        }],
        analogues: vec![],
    };
    write(
        &root.join(REGISTRY),
        toml::to_canonical(&lifts::encode(&reg)),
    );
    copy(&repo(), root, allowlist::ALLOWLIST_TOML);
}

struct Step {
    name: &'static str,
    cmd: &'static str,
    root: PathBuf,
    extra: Vec<String>,
    exit: i32,
    /// Exit 8: a `check-*:` stderr line (or check-contracts' bare refusal line) must contain it; else a stdout line.
    needle: String,
    input: PathBuf,
}

fn step(
    name: &'static str,
    cmd: &'static str,
    root: &Path,
    exit: i32,
    needle: &str,
    input: PathBuf,
) -> Step {
    Step {
        name,
        cmd,
        root: root.to_path_buf(),
        extra: vec![],
        exit,
        needle: needle.to_owned(),
        input,
    }
}

#[test]
fn check_lifts_e2e() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let run = repo()
        .join("target/e2e/check_lifts")
        .join(format!("{}-{nanos}", std::process::id()));
    fs::create_dir_all(&run).expect("run dir");
    let run = fs::canonicalize(&run).expect("canonical");
    let dir = |s: &str| run.join(s);
    let mut steps = Vec::new();

    steps.push(step(
        "real_tree_lifts",
        "check-lifts",
        &repo(),
        0,
        "lift L-08 xtask::blake3 verified: FF-SIM-00 retrievable; replayed",
        repo().join("crates/xtask/src/blake3.rs"),
    ));
    steps.push(step(
        "real_tree_contracts",
        "check-contracts",
        &repo(),
        0,
        "check-contracts: ok: ",
        repo().join(REGISTRY),
    ));

    // The fixture origin and its pinned, retrievable FF-SIM-00 row.
    let (work, url, c, t) = origin_repo(
        &dir("origin"),
        &[(PATH_A, ORIGIN_A.as_bytes()), ("LICENSE", LICENSE)],
    );
    let blob = git(&work, &["rev-parse", &format!("HEAD:{PATH_A}")]);
    let patch = header_patch(&c);
    for (name, want, exit, needle) in [
        ("clean_fixture_verified", 42, 0, "lift L-01 fixture-lift::lifted verified: FF-SIM-00 retrievable; replayed 1 files, header and golden `tests::golden` agree".to_owned()),
        ("golden_failure_519", 43, 8, "FFOREST-REF-519 LiftDrift: L-01 golden `tests::golden`: the golden failed: test tests::golden ... FAILED".to_owned()),
    ] {
        let root = dir(name);
        lift_tree(&root, &c, &blob, want, &patch, None);
        fsim_lock(&root, &c, &t, remote_ref(&url));
        steps.push(step(name, "check-lifts", &root, exit, &needle, root.join(TARGET)));
    }

    // A changed origin byte: a second commit, the row still naming the first blob.
    let o2 = dir("origin2");
    let (work2, url2, _, _) =
        origin_repo(&o2, &[(PATH_A, ORIGIN_A.as_bytes()), ("LICENSE", LICENSE)]);
    let old_blob = git(&work2, &["rev-parse", &format!("HEAD:{PATH_A}")]);
    write(&work2.join(PATH_A), ORIGIN_A.replace("42", "43"));
    git(&work2, &["commit", "--quiet", "-am", "one byte"]);
    git(
        &work2,
        &[
            "push",
            "--quiet",
            o2.join("bare.git").to_str().expect("utf-8"),
            "main",
        ],
    );
    let (c2, t2) = (
        git(&work2, &["rev-parse", "HEAD"]),
        git(&work2, &["rev-parse", "HEAD^{tree}"]),
    );
    let root = dir("changed_origin_byte_519");
    lift_tree(&root, &c2, &old_blob, 42, &header_patch(&c2), None);
    fsim_lock(&root, &c2, &t2, remote_ref(&url2));
    steps.push(step(
        "changed_origin_byte_519",
        "check-lifts",
        &root,
        8,
        &format!("the row says {old_blob}: an origin byte changed"),
        root.join(TARGET),
    ));

    // A changed target byte, a renamed patch, a header edit.
    let root = dir("changed_target_byte_519");
    lift_tree(&root, &c, &blob, 42, &patch, None);
    fsim_lock(&root, &c, &t, remote_ref(&url));
    let mut bytes = fs::read(root.join(TARGET)).expect("target");
    let off = bytes.len() - 4;
    bytes[off] ^= 1;
    write(&root.join(TARGET), &bytes);
    steps.push(step(
        "changed_target_byte_519",
        "check-lifts",
        &root,
        8,
        &format!("`{TARGET}` differs from the replayed origin at byte {off}"),
        root.join(TARGET),
    ));

    let root = dir("renamed_patch_519");
    let renamed = "cd".repeat(32);
    lift_tree(&root, &c, &blob, 42, &patch, Some(&renamed));
    fsim_lock(&root, &c, &t, remote_ref(&url));
    steps.push(step(
        "renamed_patch_519",
        "check-lifts",
        &root,
        8,
        &format!(
            "patch `{PATCHES}/{renamed}.patch` has SHA-256 {}: its bytes do not hash to its name",
            sha256::hex(patch.as_bytes())
        ),
        root.join(TARGET),
    ));

    let root = dir("header_edit_519");
    lift_tree(&root, &c, &blob, 42, &patch, None);
    fsim_lock(&root, &c, &t, remote_ref(&url));
    let text = fs::read_to_string(root.join(TARGET))
        .expect("target")
        .replacen("lifts.toml L-01", "lifts.toml L-02", 1);
    write(&root.join(TARGET), text);
    steps.push(step("header_edit_519", "check-lifts", &root, 8, "header line 3 is \"//! Changes: registries/lifts.toml L-02\", the row gives \"//! Changes: registries/lifts.toml L-01\"", root.join(TARGET)));

    // L-08: a copy of crates/xtask/src/blake3.rs with one planted byte, replayed from the origin rebuilt by undoing the registered
    // patch. That rebuilt file is FrankenSim's blob (5cf0614a…), so only the planted byte (and the fixture rev and LICENSE in
    // the header) differ: the step expects the first difference at byte 5000.
    let target = fs::read_to_string(repo().join("crates/xtask/src/blake3.rs")).expect("blake3.rs");
    let l08 = lifts::parse(&fs::read(repo().join(REGISTRY)).expect("registry"))
        .expect("registry decodes")
        .lifts
        .into_iter()
        .find(|l| l.id == "L-08")
        .expect("L-08");
    assert_eq!(l08.files[0].edits.len(), 1, "L-08 has one patch");
    let l08_patch = fs::read(
        repo()
            .join(PATCHES)
            .join(format!("{}.patch", l08.files[0].edits[0])),
    )
    .expect("L-08 patch");
    let origin =
        String::from_utf8(undo::undo_lift(target.as_bytes(), &l08_patch)).expect("UTF-8 origin");
    let (_, url8, c8, t8) = origin_repo(
        &dir("origin-l08"),
        &[
            ("crates/fs-blake3/src/lib.rs", origin.as_bytes()),
            ("LICENSE", LICENSE),
        ],
    );
    let root = dir("planted_blake3_byte_519");
    let mut reg = lifts::parse(&fs::read(repo().join(REGISTRY)).expect("registry"))
        .expect("registry decodes");
    reg.analogues.clear();
    reg.lifts.retain(|l| l.id == "L-08");
    reg.lifts[0].rev = lifts::full_id(&c8).expect("rev");
    for e in &reg.lifts[0].files[0].edits {
        copy(&repo(), &root, &format!("{PATCHES}/{e}.patch"));
    }
    write(
        &root.join(REGISTRY),
        toml::to_canonical(&lifts::encode(&reg)),
    );
    copy(&repo(), &root, allowlist::ALLOWLIST_TOML);
    copy(&repo(), &root, "crates/xtask/Cargo.toml");
    copy(&repo(), &root, "crates/xtask/CONTRACT.md");
    let mut planted = target.clone().into_bytes();
    planted[5000] ^= 0x20;
    write(&root.join("crates/xtask/src/blake3.rs"), &planted);
    fsim_lock(&root, &c8, &t8, remote_ref(&url8));
    steps.push(step(
        "planted_blake3_byte_519",
        "check-lifts",
        &root,
        8,
        "`crates/xtask/src/blake3.rs` differs from the replayed origin at byte 5000",
        root.join("crates/xtask/src/blake3.rs"),
    ));

    // An Unverified pin replayed from --origin: candidate, never a pass; its golden still runs.
    let root = dir("unverified_origin_candidate");
    lift_tree(&root, &c, &blob, 42, &patch, None);
    fsim_lock(&root, &c, &t, Retrieval::Unverified);
    let mut s = step(
        "unverified_origin_candidate",
        "check-lifts",
        &root,
        0,
        "lift L-01 fixture-lift::lifted candidate: FF-SIM-00 is a P-10 Unverified pin (local unpublished commit); replayed 1 files",
        root.join(TARGET),
    );
    s.extra = vec!["--origin".into(), work.display().to_string()];
    steps.push(s);

    // check-contracts: a dangling L-99.
    let root = dir("dangling_l99_525");
    for rel in [
        allowlist::ALLOWLIST_TOML,
        refusals::REGISTRY,
        REGISTRY,
        xtask::verbs::REGISTRY,
        contracts::TEMPLATE,
    ] {
        copy(&repo(), &root, rel);
    }
    for rel in contracts::contract_files(&repo()) {
        copy(&repo(), &root, &rel);
    }
    let verify = root.join("crates/fforest-verify/CONTRACT.md");
    let text = fs::read_to_string(&verify).expect("contract") + "\nLift L-99.\n";
    let n = text.lines().count();
    write(&verify, &text);
    steps.push(step(
        "dangling_l99_525",
        "check-contracts",
        &root,
        8,
        &format!("crates/fforest-verify/CONTRACT.md:{n}: dangling lift citation `L-99`"),
        verify,
    ));

    // check-lifts: A-03's citation removed from the inventory contract (unlock M0, active M0).
    let root = dir("a03_uncited_525");
    for rel in [REGISTRY, stack::LOCK, allowlist::ALLOWLIST_TOML] {
        copy(&repo(), &root, rel);
    }
    for rel in fs::read_dir(repo().join(PATCHES))
        .expect("patches")
        .flatten()
        .map(|e| format!("{PATCHES}/{}", e.file_name().to_string_lossy()))
    {
        copy(&repo(), &root, &rel);
    }
    for k in ["fforest-claim", "fforest-growth", "fforest-market", "xtask"] {
        copy(&repo(), &root, &format!("crates/{k}/Cargo.toml"));
    }
    for rel in [
        "crates/fforest-claim/CONTRACT.md",
        "crates/fforest-growth/src/inventory/CONTRACT.md",
        "crates/fforest-market/src/value/CONTRACT.md",
        "crates/xtask/CONTRACT.md",
    ] {
        copy(&repo(), &root, rel);
    }
    let inv = root.join("crates/fforest-growth/src/inventory/CONTRACT.md");
    write(
        &inv,
        fs::read_to_string(&inv)
            .expect("contract")
            .replace("A-03", "the EVPI analogue"),
    );
    steps.push(step("a03_uncited_525", "check-lifts", &root, 8, "FFOREST-REF-525 ContractIncomplete: registries/lifts.toml A-03 (analogue, unlock M0, active M0): crates/fforest-growth/src/inventory/CONTRACT.md does not cite A-03", inv));

    let mut failed = Vec::new();
    for s in &steps {
        // Each fixture workspace builds its golden in its own target dir: two fixtures with the same layout share
        // cargo's stable package hash, so in one shared dir the second would reuse the first's test binary.
        let mut cmd = Command::new(BIN);
        if s.root != repo() {
            cmd.env("CARGO_TARGET_DIR", s.root.join("target"));
        }
        let out = cmd
            .arg(s.cmd)
            .arg("--root")
            .arg(&s.root)
            .args(&s.extra)
            .output()
            .expect("run xtask");
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let found = if s.exit == 8 {
            stderr
                .lines()
                .any(|l| l.contains("FFOREST-REF-") && l.contains(&s.needle))
        } else {
            stdout.lines().any(|l| l.contains(&s.needle))
        };
        let pass = code == s.exit && found;
        let observed = format!(
            "{}; {}",
            stdout.lines().last().unwrap_or(""),
            stderr
                .lines()
                .filter(|l| l.contains("FFOREST-REF-"))
                .take(3)
                .collect::<Vec<_>>()
                .join(" | ")
        );
        println!(
            "LIFTS-E2E {{\"ts\":{},\"bead\":\"BD-017\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\"observed\":{},\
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
