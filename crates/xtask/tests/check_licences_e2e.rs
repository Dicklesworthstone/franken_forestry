//! BD-015 e2e: the real `xtask check-licences`.
//!
//! Internal mode: the real tree (exit 0); BD-014's fixture lock and `.crate`s (crates/xtask/tests/fixtures/deny) served from
//! a temporary `CARGO_HOME` registry cache, with its held row (exit 0), without any row (FFOREST-REF-518, exit 8), and
//! with an empty `CARGO_HOME` (exit 5, no refusal code).
//!
//! Release mode, `--artifact <path> --target fixture-target`: against the real M0 registry (269, exit 7: the
//! allowlist is empty); then against a temporary root whose `registries/distribution_targets.toml` lists the target
//! with the artifact's SHA-256 and an approval file. Clean tar.gz and zip-deflate artifacts pass (exit 0); a riderless
//! artifact, an altered rider, a held archive row, wrong approval bytes, a Restricted Party, an xz archive, two root
//! LICENSE candidates and a path-traversal member each refuse with exactly one FFOREST-REF-269 line (exit 7).
//! Artifacts are written by crates/xtask/tests/support/archive_writer.rs, which shares no code with the readers under test;
//! the rider text is the repository's LICENSE, whose SHA-256 is asserted first.
//!
//! Each step prints one `LICENCES-E2E <json>` line; `bash e2e/check_licences.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/check_licences.ndjson`. `input_sha256` is the SHA-256 of the artifact under test, or
//! for internal steps of the locks under test (`Cargo.lock` then `franken-stack.lock`, each as path, NUL, bytes,
//! NUL).

#[path = "support/archive_writer.rs"]
mod writer;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::deny::LICENSE_SHA256;
use xtask::sha256;

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const TARGET: &str = "fixture-target";
const APPROVAL_PATH: &str = "docs/delivery/approvals/fixture-target.txt";
const APPROVAL: &[u8] = b"owner approval for fixture-target (e2e fixture)\n";
const R269: &str = "FFOREST-REF-269 RiderConditionUnmet: ";
const R518: &str = "FFOREST-REF-518 DependencyRowIncomplete: ";
const HELD_ROW: &str = "\n[[archive_licence]]\npackage = \"rider-fixture@0.1.0\"\n\
archive_sha256 = \"26ad406141ad181aadeaff582bfc7f30fc8bca1ec983afda4fd442d3384bfb11\"\n\
repo_licence_sha256 = \"32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509\"\n\
manifest_licence = \"MIT\"\ndisposition = \"held\"\n";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn licence() -> Vec<u8> {
    let bytes = fs::read(repo().join("LICENSE")).expect("LICENSE");
    assert_eq!(sha256::hex(&bytes), LICENSE_SHA256, "the rider fixture");
    bytes
}

/// UTC `YYYY-MM-DDTHH:MM:SSZ` from the system clock (civil-from-days, std only).
fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after 1970")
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

/// A fresh temporary directory (left in place).
fn temp(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after 1970")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "fflicences-e2e-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("mkdir");
    fs::write(path, bytes).expect("write");
}

/// A CARGO_HOME whose registry cache holds BD-014's fixture `.crate`s (or nothing).
fn cargo_home(tag: &str, with_crates: bool) -> PathBuf {
    let home = temp(&format!("{tag}-home"));
    let cache = home.join("registry/cache/index.crates.io-fixture");
    fs::create_dir_all(&cache).expect("mkdir");
    if with_crates {
        let src = repo().join("crates/xtask/tests/fixtures/deny/crates");
        let mut names: Vec<_> = fs::read_dir(&src)
            .expect("fixture crates")
            .map(|e| e.expect("entry").file_name())
            .collect();
        names.sort();
        for n in names {
            fs::copy(src.join(&n), cache.join(&n)).expect("copy crate");
        }
    }
    home
}

/// A repository root holding BD-014's fixture lock and the given stack lock.
fn internal_root(tag: &str, stack: &[u8]) -> PathBuf {
    let root = temp(tag);
    let fx = repo().join("crates/xtask/tests/fixtures/deny/clean");
    write(&root.join("Cargo.toml"), b"[workspace]\n");
    write(
        &root.join("Cargo.lock"),
        &fs::read(fx.join("Cargo.lock")).expect("fixture lock"),
    );
    write(&root.join("franken-stack.lock"), stack);
    root
}

fn locks_digest(root: &Path) -> String {
    let mut bytes = Vec::new();
    for rel in ["Cargo.lock", "franken-stack.lock"] {
        bytes.extend(rel.as_bytes());
        bytes.push(0);
        bytes.extend(fs::read(root.join(rel)).expect("lock"));
        bytes.push(0);
    }
    sha256::hex(&bytes)
}

struct Release {
    restricted: bool,
    approval_matches: bool,
    held: bool,
}

const LISTED: Release = Release {
    restricted: false,
    approval_matches: true,
    held: false,
};

/// A root listing TARGET for `artifact`; returns (root, artifact path).
fn release_root(tag: &str, artifact: &[u8], r: &Release) -> (PathBuf, PathBuf) {
    let root = temp(tag);
    let mut stack = fs::read(repo().join("franken-stack.lock")).expect("stack lock");
    if r.held {
        stack.extend(HELD_ROW.as_bytes());
    }
    write(&root.join("franken-stack.lock"), &stack);
    let registry = format!(
        "version = 1\n[[target]]\ntarget = \"{TARGET}\"\nartifact_sha256 = \"{}\"\napproval_sha256 = \"{}\"\n\
         approval_path = \"{APPROVAL_PATH}\"\nrestricted_party = {}\n",
        sha256::hex(artifact),
        sha256::hex(APPROVAL),
        r.restricted
    );
    write(
        &root.join("registries/distribution_targets.toml"),
        registry.as_bytes(),
    );
    let approval: &[u8] = if r.approval_matches {
        APPROVAL
    } else {
        b"some other approval\n"
    };
    write(&root.join(APPROVAL_PATH), approval);
    let path = root.join("out/artifact");
    write(&path, artifact);
    (root, path)
}

enum Expect {
    /// Exit 0, no refusal line, the summary line contains the text.
    Clean(&'static str),
    /// Exit 7 and exactly one 269 line, containing the text.
    Refused269(&'static str),
    /// Exit 8 and exactly one 518 line, containing the text.
    Refused518(&'static str),
    /// Exit 5 and no `FFOREST-REF-` token at all.
    Unreadable,
}

struct Step {
    name: &'static str,
    args: Vec<String>,
    cargo_home: Option<PathBuf>,
    input: String,
    expect: Expect,
}

fn internal_step(name: &'static str, root: &Path, home: PathBuf, expect: Expect) -> Step {
    Step {
        name,
        args: vec!["--root".to_owned(), root.display().to_string()],
        cargo_home: Some(home),
        input: locks_digest(root),
        expect,
    }
}

fn release_step(name: &'static str, artifact: Vec<u8>, r: &Release, expect: Expect) -> Step {
    let (root, path) = release_root(name, &artifact, r);
    Step {
        name,
        args: vec![
            "--root".to_owned(),
            root.display().to_string(),
            "--artifact".to_owned(),
            path.display().to_string(),
            "--target".to_owned(),
            TARGET.to_owned(),
        ],
        cargo_home: None,
        input: sha256::hex(&artifact),
        expect,
    }
}

fn steps() -> Vec<Step> {
    let l = licence();
    let good = writer::tar(&[
        ("fforest-0.1.0/LICENSE", &l),
        ("fforest-0.1.0/bin/fforest", b"\x7fELF"),
    ]);
    let clean_stack =
        fs::read(repo().join("crates/xtask/tests/fixtures/deny/clean/franken-stack.lock"))
            .expect("fixture stack lock");
    let mut altered = l.clone();
    let line30 = l
        .iter()
        .enumerate()
        .filter(|(_, b)| **b == b'\n')
        .nth(28)
        .map(|(i, _)| i + 1)
        .expect("line 30");
    let letter = (line30..l.len())
        .find(|&i| l[i].is_ascii_alphabetic())
        .expect("a letter on line 30");
    altered[letter] ^= 0x20;
    let real = repo();
    let m0_artifact = good.clone();
    let m0_path = temp("release-m0").join("artifact.tar");
    write(&m0_path, &m0_artifact);
    vec![
        Step {
            name: "internal_real_tree",
            args: vec!["--root".to_owned(), real.display().to_string()],
            cargo_home: None,
            input: {
                let mut b = Vec::new();
                for rel in ["Cargo.lock", "franken-stack.lock"] {
                    b.extend(rel.as_bytes());
                    b.push(0);
                    b.extend(fs::read(real.join(rel)).expect("lock"));
                    b.push(0);
                }
                sha256::hex(&b)
            },
            expect: Expect::Clean(
                "check-licences: ok: 179 external packages, 1 rider crates, 1 archive rows, 0 findings",
            ),
        },
        internal_step(
            "internal_clean_held_row",
            &internal_root("internal-clean", &clean_stack),
            cargo_home("internal-clean", true),
            Expect::Clean(
                "check-licences: ok: 5 external packages, 1 rider crates, 1 archive rows",
            ),
        ),
        internal_step(
            "internal_missing_archive_row",
            &internal_root("internal-missing", b""),
            cargo_home("internal-missing", true),
            Expect::Refused518(
                "rider crate `rider-fixture@0.1.0` (LICENSE) has no [[archive_licence]] row (missing archive row)",
            ),
        ),
        internal_step(
            "internal_empty_cargo_home",
            &internal_root("internal-empty", &clean_stack),
            cargo_home("internal-empty", false),
            Expect::Unreadable,
        ),
        Step {
            name: "release_m0_empty_allowlist",
            args: vec![
                "--root".to_owned(),
                real.display().to_string(),
                "--artifact".to_owned(),
                m0_path.display().to_string(),
                "--target".to_owned(),
                TARGET.to_owned(),
            ],
            cargo_home: None,
            input: sha256::hex(&m0_artifact),
            expect: Expect::Refused269(
                "target `fixture-target` is not listed: the M0 allowlist registries/distribution_targets.toml is empty",
            ),
        },
        release_step(
            "release_clean_tar_gz",
            writer::gzip(&good),
            &LISTED,
            Expect::Clean("check-licences: release ok"),
        ),
        release_step(
            "release_clean_zip_deflate",
            writer::zip(&[("LICENSE", &l), ("bin/fforest", b"\x7fELF")], true),
            &LISTED,
            Expect::Clean("check-licences: release ok"),
        ),
        release_step(
            "release_riderless",
            writer::tar(&[("fforest-0.1.0/bin/fforest", b"\x7fELF")]),
            &LISTED,
            Expect::Refused269(
                "missing rider: no root LICENSE member (looked for `fforest-0.1.0/LICENSE`)",
            ),
        ),
        release_step(
            "release_altered_rider",
            writer::tar(&[("LICENSE", &altered), ("bin/fforest", b"x")]),
            &LISTED,
            Expect::Refused269("missing or altered rider: the root LICENSE's lines 12–62"),
        ),
        release_step(
            "release_held_archive",
            good.clone(),
            &Release {
                held: true,
                ..LISTED
            },
            Expect::Refused269(
                "held archive blocks every release: [[archive_licence]] `rider-fixture@0.1.0` held",
            ),
        ),
        release_step(
            "release_unapproved_target",
            good.clone(),
            &Release {
                approval_matches: false,
                ..LISTED
            },
            Expect::Refused269(
                "unapproved target `fixture-target`: `docs/delivery/approvals/fixture-target.txt` has SHA-256",
            ),
        ),
        release_step(
            "release_restricted_party",
            good.clone(),
            &Release {
                restricted: true,
                ..LISTED
            },
            Expect::Refused269("target `fixture-target` is a Restricted Party"),
        ),
        release_step(
            "release_xz_archive",
            [&[0xFD, b'7', b'z', b'X', b'Z', 0][..], &good].concat(),
            &LISTED,
            Expect::Refused269("artifact: xz archives are not read (only tar, tar.gz and zip)"),
        ),
        release_step(
            "release_two_licence_candidates",
            writer::tar(&[("LICENSE", &l), ("bin/fforest", b"x"), ("./LICENSE", &l)]),
            &LISTED,
            Expect::Refused269("2 root LICENSE candidates `LICENSE`; exactly one is required"),
        ),
        release_step(
            "release_path_traversal_member",
            writer::tar(&[("LICENSE", &l), ("../escape", b"x")]),
            &LISTED,
            Expect::Refused269("member `../escape` escapes the archive"),
        ),
    ]
}

#[test]
fn check_licences_e2e() {
    let mut failed = Vec::new();
    for step in steps() {
        let mut cmd = Command::new(BIN);
        cmd.arg("check-licences").args(&step.args);
        if let Some(home) = &step.cargo_home {
            cmd.env("CARGO_HOME", home);
        }
        let out = cmd.output().expect("run xtask");
        let code = out.status.code().unwrap_or(-1);
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let lines: Vec<&str> = stderr.lines().collect();
        let refusals: Vec<&str> = lines
            .iter()
            .filter(|l| l.starts_with("FFOREST-REF-"))
            .copied()
            .collect();
        let summary = lines
            .iter()
            .find(|l| l.starts_with("check-licences: "))
            .copied()
            .unwrap_or("");
        let one = |prefix: &str, needle: &str| {
            refusals.len() == 1 && refusals[0].starts_with(prefix) && refusals[0].contains(needle)
        };
        let (expected, pass) = match &step.expect {
            Expect::Clean(text) => (
                format!("exit 0, no refusal line, `{text}`"),
                code == 0 && refusals.is_empty() && summary.contains(text),
            ),
            Expect::Refused269(text) => (
                format!("exit 7 and exactly one FFOREST-REF-269 line containing `{text}`"),
                code == 7 && one(R269, text),
            ),
            Expect::Refused518(text) => (
                format!("exit 8 and exactly one FFOREST-REF-518 line containing `{text}`"),
                code == 8 && one(R518, text),
            ),
            Expect::Unreadable => (
                "exit 5 and no FFOREST-REF- token (a missing .crate is not a refusal)".to_owned(),
                code == 5 && !stderr.contains("FFOREST-REF-"),
            ),
        };
        let observed = lines.join(" | ");
        let verdict = if pass { "pass" } else { "fail" };
        println!(
            "LICENCES-E2E {{\"ts\":{},\"bead\":\"BD-015\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{verdict}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(step.name),
            step.input,
            json_str(&expected),
            json_str(&observed),
        );
        if !pass {
            failed.push(step.name);
        }
    }
    assert!(failed.is_empty(), "failed steps: {failed:?}");
}
