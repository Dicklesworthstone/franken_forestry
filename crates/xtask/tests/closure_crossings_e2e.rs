//! BD-016 e2e: the real `xtask check-crossings` and `xtask check-formats`.
//!
//! (1) Both checks on the real tree exit 0, and `registries/crossings.toml` has 16 `[[crossing]]` rows. (2) A synthetic
//! fixture tree in a temp dir (main: fforest-core, fforest-ledger, fforest-gym; ingest: fforest-ingest reaching
//! fforest-core by path; the repository's crossings.toml, franken-stack.lock and plan parts) passes both checks, and
//! each planted defect refuses with exactly one line carrying its code (exit 8): a main→ingest Cargo edge, fsqlite in
//! main's lock, an ingest→ledger path dependency, a never-named path, an unknown ClosureId and a duplicate crossing row
//! (522); an FA package in ingest's lock (563); a sibling type in a format (520).
//!
//! Each step prints one `CROSSINGS-E2E <json>` line; `bash e2e/closure_crossings.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/closure_crossings.ndjson`. `input_sha256` is the SHA-256 of crossings.toml for the
//! real-tree steps, else of the fixture tree (each file as path, NUL, bytes, NUL, in path order).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::sha256;

const BIN: &str = env!("CARGO_BIN_EXE_xtask");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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

const MANIFEST: &str = "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n";
const FSQLITE_LOCK: &str = "\n[[package]]\nname = \"fsqlite\"\nversion = \"0.6.2\"\n\
source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
checksum = \"0000000000000000000000000000000000000000000000000000000000000000\"\n";
const FA_LOCK: &str = "\n[[package]]\nname = \"fa-core\"\nversion = \"0.1.0\"\n\
source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
checksum = \"0000000000000000000000000000000000000000000000000000000000000000\"\n";

fn manifest(name: &str, deps: &str) -> String {
    let mut m = MANIFEST.replace("{name}", name);
    if !deps.is_empty() {
        m.push_str("\n[dependencies]\n");
        m.push_str(deps);
    }
    m
}

/// The clean fixture tree: (repository-relative path, bytes).
fn base() -> Vec<(String, Vec<u8>)> {
    let lock = |names: &[&str]| {
        let mut s = "version = 4\n".to_owned();
        for n in names {
            s.push_str(&format!(
                "\n[[package]]\nname = \"{n}\"\nversion = \"0.0.0\"\n"
            ));
        }
        s.into_bytes()
    };
    let mut files: Vec<(String, Vec<u8>)> = vec![
        (
            "Cargo.toml".into(),
            b"[workspace]\nresolver = \"3\"\nmembers = [\"crates/fforest-core\", \"crates/fforest-ledger\", \"crates/fforest-gym\"]\n\
              exclude = [\"ingest\"]\n"
                .to_vec(),
        ),
        ("Cargo.lock".into(), lock(&["fforest-core", "fforest-gym", "fforest-ledger"])),
        ("crates/fforest-core/Cargo.toml".into(), manifest("fforest-core", "").into_bytes()),
        (
            "crates/fforest-core/src/lib.rs".into(),
            b"/// FMT-LB-1 sealed landbase (fixture).\npub struct Sealed {\n    pub cells: Vec<u32>,\n}\n".to_vec(),
        ),
        ("crates/fforest-ledger/Cargo.toml".into(), manifest("fforest-ledger", "").into_bytes()),
        ("crates/fforest-ledger/src/lib.rs".into(), b"pub fn post() {}\n".to_vec()),
        (
            "crates/fforest-gym/Cargo.toml".into(),
            manifest("fforest-gym", "fforest-core = { path = \"../fforest-core\" }\n").into_bytes(),
        ),
        ("crates/fforest-gym/src/lib.rs".into(), b"pub use fforest_core::Sealed;\n".to_vec()),
        (
            "ingest/Cargo.toml".into(),
            b"[workspace]\nresolver = \"3\"\nmembers = [\"crates/fforest-ingest\"]\n".to_vec(),
        ),
        ("ingest/Cargo.lock".into(), lock(&["fforest-core", "fforest-ingest"])),
        (
            "ingest/crates/fforest-ingest/Cargo.toml".into(),
            manifest("fforest-ingest", "fforest-core = { path = \"../../../crates/fforest-core\" }\n").into_bytes(),
        ),
        ("ingest/crates/fforest-ingest/src/lib.rs".into(), b"pub fn leaf() {}\n".to_vec()),
    ];
    for rel in ["registries/crossings.toml", "franken-stack.lock"] {
        files.push((
            rel.into(),
            fs::read(repo().join(rel)).expect("repository file"),
        ));
    }
    let parts = repo().join("planning/plan_parts");
    let mut names: Vec<String> = fs::read_dir(&parts)
        .expect("plan parts")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for n in names {
        files.push((
            format!("planning/plan_parts/{n}"),
            fs::read(parts.join(&n)).expect("part"),
        ));
    }
    files
}

fn edit(files: &mut [(String, Vec<u8>)], rel: &str, f: impl FnOnce(String) -> String) {
    let slot = files
        .iter_mut()
        .find(|(p, _)| p == rel)
        .expect("fixture file");
    let text = String::from_utf8(slot.1.clone()).expect("utf-8");
    let new = f(text.clone());
    assert_ne!(new, text, "{rel}: the plant changed nothing");
    slot.1 = new.into_bytes();
}

/// Write `files` to a fresh temp dir (left in place); returns (root, digest).
fn write_tree(tag: &str, files: &mut [(String, Vec<u8>)]) -> (PathBuf, String) {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root =
        std::env::temp_dir().join(format!("ffcross-e2e-{tag}-{}-{nanos}", std::process::id()));
    files.sort();
    let mut digest = Vec::new();
    for (rel, bytes) in files.iter() {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(&path, bytes).expect("write");
        digest.extend(rel.as_bytes());
        digest.push(0);
        digest.extend(bytes);
        digest.push(0);
    }
    (root, sha256::hex(&digest))
}

enum Expect {
    /// Exit 0, no refusal line, the summary contains the text.
    Clean(&'static str),
    /// Exit 8 and exactly one refusal line: (prefix, text it contains).
    Refused(&'static str, &'static str),
}

struct Step {
    name: &'static str,
    command: &'static str,
    root: PathBuf,
    input: String,
    expect: Expect,
}

const R522: &str = "FFOREST-REF-522 ClosureCrossing: ";

fn steps() -> Vec<Step> {
    let real = repo();
    let registry =
        sha256::hex(&fs::read(real.join("registries/crossings.toml")).expect("crossings.toml"));
    let mut out = vec![
        Step {
            name: "real_tree_check_crossings",
            command: "check-crossings",
            root: real.clone(),
            input: registry.clone(),
            expect: Expect::Clean("check-crossings: ok: 16 crossing rows"),
        },
        Step {
            name: "real_tree_check_formats",
            command: "check-formats",
            root: real,
            input: registry,
            expect: Expect::Clean("check-formats: ok: "),
        },
    ];
    type Plant = fn(&mut Vec<(String, Vec<u8>)>);
    let fixtures: [(&'static str, &'static str, Plant, Expect); 10] = [
        (
            "fixture_clean_crossings",
            "check-crossings",
            |_| {},
            Expect::Clean(
                "check-crossings: ok: 16 crossing rows; workspaces [main, ingest], 4 crates",
            ),
        ),
        (
            "fixture_clean_formats",
            "check-formats",
            |_| {},
            Expect::Clean("1 persisted-format types, 0 findings"),
        ),
        (
            "main_to_ingest_edge",
            "check-crossings",
            |f| {
                edit(f, "crates/fforest-gym/Cargo.toml", |t| {
                    t + "fforest-ingest = { path = \"../../ingest/crates/fforest-ingest\" }\n"
                })
            },
            Expect::Refused(
                R522,
                "main crate `fforest-gym` has a normal edge to ingest crate `fforest-ingest`",
            ),
        ),
        (
            "fsqlite_in_main",
            "check-crossings",
            |f| edit(f, "Cargo.lock", |t| t + FSQLITE_LOCK),
            Expect::Refused(
                R522,
                "`fsqlite@0.6.2` (fsqlite) is in main's Cargo.lock, outside FF-AS-00's set",
            ),
        ),
        (
            "ingest_path_dep_on_ledger",
            "check-crossings",
            |f| {
                edit(f, "ingest/crates/fforest-ingest/Cargo.toml", |t| {
                    t + "fforest-ledger = { path = \"../../../crates/fforest-ledger\" }\n"
                })
            },
            Expect::Refused(
                R522,
                "ingest crate `fforest-ingest` has a path dependency (normal edge) on `fforest-ledger`",
            ),
        ),
        (
            "never_named_path",
            "check-crossings",
            |f| {
                edit(f, "crates/fforest-gym/src/lib.rs", |t| {
                    t + "pub fn tick(_: &franken_kernel::Cx) {}\n"
                })
            },
            Expect::Refused(
                R522,
                "`crates/fforest-gym/src/lib.rs:2` names `franken_kernel::Cx`, an INV-CX-4 never-named path",
            ),
        ),
        (
            "unknown_closure_id",
            "check-crossings",
            |f| {
                edit(f, "registries/crossings.toml", |t| {
                    t.replacen("from = \"Ingest\"", "from = \"Ingress\"", 1)
                })
            },
            Expect::Refused(R522, "crossing[0]: unknown ClosureId `Ingress` in `from`"),
        ),
        (
            "duplicate_crossing_row",
            "check-crossings",
            |f| {
                edit(f, "registries/crossings.toml", |t| {
                    let first = t.find("\n[[crossing]]\n").expect("a row") + 1;
                    let second = t[first..].find("\n[[crossing]]\n").expect("two rows") + first + 1;
                    let row = t[first..second].to_owned();
                    t + "\n" + &row
                })
            },
            Expect::Refused(
                R522,
                "crossing[16]: duplicate row (`sealed Landbase`, Ingest → Main)",
            ),
        ),
        (
            "fa_package_in_ingest_lock",
            "check-crossings",
            |f| edit(f, "ingest/Cargo.lock", |t| t + FA_LOCK),
            Expect::Refused(
                "FFOREST-REF-563 FaLinkRefused: ",
                "`fa-core@0.1.0` is in ingest/Cargo.lock",
            ),
        ),
        (
            "sibling_type_in_format",
            "check-formats",
            |f| {
                edit(f, "crates/fforest-core/src/lib.rs", |t| {
                    t + "/// FMT-SNAP-1 (fixture).\npub struct Snap {\n    pub at: Vec<asupersync::time::Instant>,\n}\n"
                })
            },
            Expect::Refused(
                "FFOREST-REF-520 SiblingTypeInFormat: ",
                "FMT-SNAP-1 format type `Snap` (crates/fforest-core/src/lib.rs:6) reaches asupersync type `asupersync::time::Instant` at `Snap.at`",
            ),
        ),
    ];
    for (name, command, plant, expect) in fixtures {
        let mut files = base();
        plant(&mut files);
        let (root, input) = write_tree(name, &mut files);
        out.push(Step {
            name,
            command,
            root,
            input,
            expect,
        });
    }
    out
}

#[test]
fn closure_crossings_e2e() {
    let mut failed = Vec::new();
    for step in steps() {
        let out = Command::new(BIN)
            .args([step.command, "--root"])
            .arg(&step.root)
            .output()
            .expect("run xtask");
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let lines: Vec<&str> = stdout.lines().collect();
        let refusals: Vec<&str> = lines
            .iter()
            .filter(|l| l.starts_with("FFOREST-REF-"))
            .copied()
            .collect();
        let summary = lines.last().copied().unwrap_or("");
        let (expected, pass) = match &step.expect {
            Expect::Clean(text) => (
                format!("exit 0, no refusal line, summary containing `{text}`"),
                code == 0 && refusals.is_empty() && summary.contains(text),
            ),
            Expect::Refused(prefix, text) => (
                format!("exit 8 and exactly one stdout line `{prefix}…` containing `{text}`"),
                code == 8
                    && refusals.len() == 1
                    && refusals[0].starts_with(prefix)
                    && refusals[0].contains(text),
            ),
        };
        let mut observed = lines.join(" | ");
        if !stderr.trim().is_empty() {
            observed.push_str(" || stderr: ");
            observed.push_str(stderr.trim());
        }
        let verdict = if pass { "pass" } else { "fail" };
        println!(
            "CROSSINGS-E2E {{\"ts\":{},\"bead\":\"BD-016\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{verdict}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(step.name),
            step.input,
            json_str(&expected),
            json_str(&observed),
        );
        if pass {
            if step.root != repo() {
                let _ = fs::remove_dir_all(&step.root);
            }
        } else {
            failed.push(step.name);
        }
    }
    assert!(failed.is_empty(), "failed steps: {failed:?}");
}
