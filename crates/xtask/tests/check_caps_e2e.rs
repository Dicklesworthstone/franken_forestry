//! BD-013 e2e: the real `xtask check-caps` over a copy of the repository (exit 0, `--json` decoding as canonical P-8
//! with no findings), then over fresh copies with one fixture case each from `crates/xtask/tests/fixtures/caps/<case>/`
//! overlaid: `*.fixture` files replace the copy's file of that name without the suffix (manifests that add
//! dependencies), `*.append` files are appended to it (`Cargo.lock` packages, `franken-stack.lock` rows) and every
//! other file is copied in place. Planted cases expect exit 8 and exactly the listed FFOREST-REF-516 lines on stderr
//! (file, line, canonical path, the path as written, owning module, layer and rule); clean cases expect exit 0.
//!
//! Cases: runtime-only (asupersync direct and aliased, open_child_region), RNG (rand, rand_core::OsRng, getrandom,
//! fastrand aliased), clock (direct, aliased), thread (spawn, Builder type, aliased Builder::new, scope), process
//! (direct and through a re-export), S0/K I/O (env, fs aliased, net, test-only network, production fixture read),
//! the four B3D-WP-00-33 predicates as planted and clean pairs (fixture reads; entropy providers; build scripts;
//! threads, whose clean side is fforest-runtime), the three fforest-claim capability paths (planted and clean), and
//! fsqlite, nix, Ed25519 and fnx confinement (planted and clean). FF-ED25519-00 is a fixture row (the lock has none
//! yet); nix and fnx run against the real FF-NIX-00 and FF-NX-00 rows.
//!
//! Each step prints one `CAPS-E2E <json>` line; `bash e2e/check_caps.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/check_caps.ndjson`. `input_sha256` is the SHA-256 over the case's fixture files
//! (sorted by path, each as path, NUL, bytes, NUL); for the real-tree step, over the copy's `franken-stack.lock` and
//! `registries/layers.toml`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::layers::LAYERS_TOML;
use xtask::{p8, sha256};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const FIXTURES: &str = "crates/xtask/tests/fixtures/caps";
const STACK_LOCK: &str = "franken-stack.lock";
const REFUSAL: &str = "FFOREST-REF-516 CxOutsideRuntime: ";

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

/// Every file under `root/rel`, repository-relative and sorted (hidden directories and `target` skipped).
fn files_under(root: &Path, rel: &str, out: &mut Vec<String>) {
    let mut entries: Vec<_> = fs::read_dir(root.join(rel))
        .expect("readable dir")
        .map(|e| e.expect("entry"))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if e.file_type().expect("file type").is_dir() {
            if !name.starts_with('.') && name != "target" {
                files_under(root, &child, out);
            }
        } else {
            out.push(child);
        }
    }
}

/// What check-caps reads: the workspace manifests and locks, every package directory (`ingest/` included), the
/// toolchain pin, the layer registry and the stack lock.
fn clean_copy(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after 1970")
        .as_nanos();
    let dst = std::env::temp_dir().join(format!("ffcaps-e2e-{tag}-{}-{nanos}", std::process::id()));
    let repo = repo();
    let mut files: Vec<String> = [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        LAYERS_TOML,
        STACK_LOCK,
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let mut tops: Vec<_> = fs::read_dir(&repo)
        .expect("repo")
        .map(|e| e.expect("entry"))
        .collect();
    tops.sort_by_key(|e| e.file_name());
    for e in tops {
        let name = e.file_name().to_string_lossy().into_owned();
        if e.file_type().expect("file type").is_dir()
            && !name.starts_with('.')
            && (name == "crates" || repo.join(&name).join("Cargo.toml").is_file())
        {
            files_under(&repo, &name, &mut files);
        }
    }
    for f in files {
        let to = dst.join(&f);
        fs::create_dir_all(to.parent().expect("a parent")).expect("mkdir");
        fs::copy(repo.join(&f), to).expect("copy");
    }
    dst
}

/// Overlay fixture `case` onto `tree`; returns the fixture files (fixture-relative, sorted).
fn overlay(tree: &Path, case: &str) -> Vec<String> {
    let src = repo().join(FIXTURES);
    let mut files = Vec::new();
    files_under(&src, case, &mut files);
    assert!(!files.is_empty(), "fixture {case} is empty");
    for f in &files {
        let rel = f.strip_prefix(&format!("{case}/")).expect("under the case");
        let bytes = fs::read(src.join(f)).expect("fixture");
        if let Some(target) = rel.strip_suffix(".append") {
            let path = tree.join(target);
            let mut body = fs::read(&path).expect("file to append to");
            body.extend(bytes);
            fs::write(path, body).expect("append");
        } else {
            let to = tree.join(rel.strip_suffix(".fixture").unwrap_or(rel));
            fs::create_dir_all(to.parent().expect("a parent")).expect("mkdir");
            fs::write(to, bytes).expect("overlay");
        }
    }
    files
}

fn digest(parts: Vec<(String, Vec<u8>)>) -> String {
    let mut parts = parts;
    parts.sort();
    let mut bytes = Vec::new();
    for (path, body) in parts {
        bytes.extend(path.as_bytes());
        bytes.push(0);
        bytes.extend(body);
        bytes.push(0);
    }
    sha256::hex(&bytes)
}

enum Expect {
    /// Exit 0 and no 516 line; with `json`, stdout is canonical P-8 with an empty `findings`.
    Clean { json: bool },
    /// Exit 8 and exactly these 516 lines (each needle is contained in exactly one line).
    Refused(&'static [&'static str]),
}

fn json_ok(stdout: &str) -> Result<String, String> {
    let bytes = stdout.trim_end_matches('\n').as_bytes();
    let value = p8::decode(bytes).map_err(|e| format!("--json is not canonical P-8: {e:?}"))?;
    let p8::Value::Object(map) = value else {
        return Err("--json is not an object".to_owned());
    };
    match (map.get("findings"), map.get("packages")) {
        (Some(p8::Value::Array(f)), Some(p8::Value::Int(n))) if f.is_empty() && *n > 0 => {
            Ok(format!("--json canonical P-8, {n} packages, 0 findings"))
        }
        other => Err(format!("--json findings/packages: {other:?}")),
    }
}

const RUNTIME_ONLY: &[&str] = &[
    "crates/fforest-market/src/lib.rs:3: `asupersync::Cx::current` (written `asupersync::Cx::current`) in fforest-market (K2): runtime-only",
    "crates/fforest-market/src/alias.rs:1: `asupersync` (written `asupersync`) in fforest-market::alias (K2): runtime-only",
    "crates/fforest-market/src/alias.rs:3: `asupersync::Cx::current` (written `a::Cx::current`) in fforest-market::alias (K2): runtime-only",
    "crates/fforest-market/src/lib.rs:6: `fforest-runtime::open_child_region` (written `fforest_runtime::open_child_region`) in fforest-market (K2): runtime-only: open_child_region",
];
const RNG: &[&str] = &[
    "crates/fforest-growth/src/lib.rs:1: `fastrand` (written `fastrand`) in fforest-growth (K1): runtime-only: entropy",
    "crates/fforest-growth/src/lib.rs:3: `getrandom::getrandom` (written `getrandom::getrandom`) in fforest-growth (K1): runtime-only: entropy",
    "crates/fforest-growth/src/lib.rs:4: `rand_core::OsRng` (written `rand_core::OsRng`) in fforest-growth (K1): runtime-only: entropy",
    "crates/fforest-growth/src/lib.rs:5: `fastrand::alphanumeric` (written `f::alphanumeric`) in fforest-growth (K1): runtime-only: entropy",
    "crates/fforest-growth/src/lib.rs:6: `rand::random` (written `rand::random`) in fforest-growth (K1): runtime-only: entropy",
];
const CLOCK: &[&str] = &[
    "ingest/crates/fforest-ingest/src/sources.rs:2: `std::time::SystemTime::now` (written `std::time::SystemTime::now`) in fforest-ingest::sources (V): clock",
    "crates/fforest-growth/src/lib.rs:3: `std::time::Instant::now` (written `I::now`) in fforest-growth (K1): clock",
];
const THREAD: &[&str] = &[
    "crates/fforest-growth/src/lib.rs:3: `std::thread::Builder` (written `std::thread::Builder`) in fforest-growth (K1): runtime-only: threads",
    "crates/fforest-growth/src/lib.rs:6: `std::thread::spawn` (written `std::thread::spawn`) in fforest-growth (K1): runtime-only: threads",
    "crates/fforest-growth/src/lib.rs:7: `std::thread::Builder::new` (written `t::Builder::new`) in fforest-growth (K1): runtime-only: threads",
    "crates/fforest-growth/src/lib.rs:8: `std::thread::scope` (written `std::thread::scope`) in fforest-growth (K1): runtime-only: threads",
];
const PROCESS: &[&str] = &[
    "crates/fforest-growth/src/lib.rs:3: `std::process::Command::new` (written `std::process::Command::new`) in fforest-growth (K1): process",
    "crates/fforest-growth/src/helper.rs:1: `std::process::Command` (written `std::process::Command`) in fforest-growth::helper (K1): process",
    "crates/fforest-growth/src/lib.rs:4: `std::process::Command::new` (written `helper::Command::new`) in fforest-growth (K1): process",
];
const S0K_IO: &[&str] = &[
    "crates/fforest-growth/src/lib.rs:2: `std::env::var` (written `std::env::var`) in fforest-growth (K1): s0k-io: environment reads",
    "crates/fforest-growth/src/lib.rs:5: `std::fs::read` (written `std::fs::read`) in fforest-growth (K1): s0k-io: file I/O in S0/K production code",
    "crates/fforest-growth/src/lib.rs:11: `std::net::TcpListener::bind` (written `std::net::TcpListener::bind`) in fforest-growth::tests (K1): s0k-io: network",
    "crates/fforest-claim/src/lib.rs:1: `std::fs` (written `std::fs`) in fforest-claim (K0): s0k-io: file I/O in S0/K production code",
    "crates/fforest-claim/src/lib.rs:3: `std::fs::read` (written `f::read`) in fforest-claim (K0): s0k-io: file I/O in S0/K production code",
    "crates/fforest-landbase/src/lib.rs:2: `std::net::TcpStream::connect` (written `std::net::TcpStream::connect`) in fforest-landbase (K0): s0k-io: network",
];
const FIXTURE_REFUSED: &[&str] = &[
    "crates/fforest-growth/src/lib.rs:3: `std::fs::read` (written `std::fs::read`) in fforest-growth (K1): s0k-io: file I/O in a pub #[cfg(test)] item",
    "crates/fforest-growth/src/lib.rs:8: `std::fs::read` (written `std::fs::read`) in fforest-growth::tests (K1): s0k-io: not a local fixture file",
    "crates/fforest-growth/src/lib.rs:11: `std::fs::read` (written `std::fs::read`) in fforest-growth::tests (K1): s0k-io: not a local fixture file",
    "crates/fforest-growth/src/lib.rs:14: `std::fs::read` (written `std::fs::read`) in fforest-growth::tests (K1): s0k-io: not a local fixture file",
    "crates/fforest-growth/src/lib.rs:18: `std::env::var_os` (written `std::env::var_os`) in fforest-growth (K1): s0k-io: environment reads",
];
const ENTROPY_REFUSED: &[&str] = &[
    "crates/fforest-growth/src/lib.rs:1: `std::collections::hash_map::RandomState` (written `std::collections::hash_map::RandomState`) in fforest-growth (K1): entropy-provider",
    "crates/fforest-growth/src/lib.rs:3: `std::collections::hash_map::RandomState::new` (written `R::new`) in fforest-growth (K1): entropy-provider",
    "crates/fforest-growth/src/lib.rs:4: `std::hash::RandomState::new` (written `std::hash::RandomState::new`) in fforest-growth (K1): entropy-provider",
    "crates/fforest-growth/src/lib.rs:5: `ahash-like::seed` (written `ahash_like::seed`) in fforest-growth (K1): entropy-provider",
];
const BUILD_SCRIPT: &[&str] = &[
    "crates/fforest-core/build.rs:1: `fforest-core::build-script-build` (written `crates/fforest-core/build.rs`) in fforest-core (S0): build-script",
    "crates/fforest-claim/gen.rs:1: `fforest-claim::build-script-gen` (written `crates/fforest-claim/gen.rs`) in fforest-claim (K0): build-script",
];
const CAPABILITY_REFUSED: &[&str] = &[
    "crates/fforest-claim/src/lib.rs:23: `fforest-claim::CalibrationEvidence::verified` (written `CalibrationEvidence::verified`) in fforest-claim (K0): capability-path: CalibrationEvidence::verified only in fforest-ledger, fforest-verify",
    "crates/fforest-growth/src/lib.rs:3: `fforest-claim::CalibrationEvidence::verified` (written `fforest_claim::CalibrationEvidence::verified`) in fforest-growth (K1): capability-path: CalibrationEvidence::verified",
    "crates/fforest-growth/src/lib.rs:7: `fforest-claim::TransformCap::leaf` (written `caps::T::leaf`) in fforest-growth (K1): capability-path: TransformCap::leaf only in fforest-ingest, fforest-ledger, fforest-landbase::coverage",
    "crates/fforest-cli/src/lib.rs:3: `fforest-claim::VerifiedHumanAct::verified` (written `V::verified`) in fforest-cli (U): capability-path: VerifiedHumanAct::verified only in fforest-ledger::humanact",
    "crates/fforest-verify/src/lib.rs:2: `fforest-claim::VerifiedHumanAct::verified` (written `fforest_claim::VerifiedHumanAct::verified`) in fforest-verify (K4): capability-path: VerifiedHumanAct::verified",
    "crates/fforest-ledger/src/witness.rs:2: `fforest-claim::VerifiedHumanAct::verified` (written `fforest_claim::VerifiedHumanAct::verified`) in fforest-ledger::witness (S1): capability-path: VerifiedHumanAct::verified",
    "crates/fforest-landbase/src/view.rs:2: `fforest-claim::TransformCap::leaf` (written `fforest_claim::TransformCap::leaf`) in fforest-landbase::view (K0): capability-path: TransformCap::leaf",
];
const FSQLITE_REFUSED: &[&str] = &[
    "ingest/crates/fforest-ingest/src/mirror.rs:1: `fsqlite` (written `fsqlite`) in fforest-ingest::mirror (V): confined:FF-SQL-00: outside its confined_to [fforest-geo::gpkg, fforest-ingest::sources]",
    "ingest/crates/fforest-ingest/src/mirror.rs:2: `fsqlite::Connection` (written `sql::Connection`) in fforest-ingest::mirror (V): confined:FF-SQL-00",
    "ingest/crates/fforest-ingest/src/mirror.rs:3: `fsqlite::Connection::open_in_memory` (written `sql::Connection::open_in_memory`) in fforest-ingest::mirror (V): confined:FF-SQL-00",
];
const NIX_REFUSED: &[&str] = &[
    "crates/fforest-gym/src/arena.rs:2: `nix::unistd::getpid` (written `nix::unistd::getpid`) in fforest-gym::arena (E): confined:FF-NIX-00: outside its confined_to [fforest-gym::peer, fforest-ledger::ledger::apfs]",
];
const ED25519_REFUSED: &[&str] = &[
    "crates/fforest-ledger/src/store.rs:2: `ed25519-dalek::VerifyingKey::from_bytes` (written `ed25519_dalek::VerifyingKey::from_bytes`) in fforest-ledger::store (S1): confined:FF-ED25519-00: outside its confined_to [fforest-gym::arena, fforest-ledger::witness, fforest-ledger::humanact, fforest-ledger::recovery_drill]",
];
const FNX_REFUSED: &[&str] = &[
    "crates/fforest-market/src/contracts.rs:2: `fnx-algorithms::dijkstra` (written `fnx_algorithms::dijkstra`) in fforest-market::contracts (K2): confined:FF-NX-00: outside its confined_to [fforest-market::woodflow, fforest-market::market]",
];

/// The steps in order: (name, fixture case or `None` for the unmodified copy, expectation).
const STEPS: [(&str, Option<&str>, Expect); 20] = [
    ("clean_tree", None, Expect::Clean { json: true }),
    (
        "runtime_only",
        Some("runtime_only"),
        Expect::Refused(RUNTIME_ONLY),
    ),
    ("rng", Some("rng"), Expect::Refused(RNG)),
    ("clock", Some("clock"), Expect::Refused(CLOCK)),
    ("thread", Some("thread"), Expect::Refused(THREAD)),
    ("process", Some("process"), Expect::Refused(PROCESS)),
    ("s0k_io", Some("s0k_io"), Expect::Refused(S0K_IO)),
    (
        "fixture_refused",
        Some("fixture_refused"),
        Expect::Refused(FIXTURE_REFUSED),
    ),
    (
        "fixture_clean",
        Some("fixture_clean"),
        Expect::Clean { json: false },
    ),
    (
        "entropy_refused",
        Some("entropy_refused"),
        Expect::Refused(ENTROPY_REFUSED),
    ),
    (
        "entropy_clean",
        Some("entropy_clean"),
        Expect::Clean { json: false },
    ),
    (
        "build_script_refused",
        Some("build_script_refused"),
        Expect::Refused(BUILD_SCRIPT),
    ),
    (
        "capability_refused",
        Some("capability_refused"),
        Expect::Refused(CAPABILITY_REFUSED),
    ),
    (
        "capability_clean",
        Some("capability_clean"),
        Expect::Clean { json: false },
    ),
    (
        "fsqlite_refused",
        Some("fsqlite_refused"),
        Expect::Refused(FSQLITE_REFUSED),
    ),
    (
        "nix_refused",
        Some("nix_refused"),
        Expect::Refused(NIX_REFUSED),
    ),
    (
        "ed25519_refused",
        Some("ed25519_refused"),
        Expect::Refused(ED25519_REFUSED),
    ),
    (
        "fnx_refused",
        Some("fnx_refused"),
        Expect::Refused(FNX_REFUSED),
    ),
    (
        "confinement_clean",
        Some("confinement_clean"),
        Expect::Clean { json: false },
    ),
    (
        "exceptions_clean",
        Some("exceptions_clean"),
        Expect::Clean { json: false },
    ),
];

#[test]
fn check_caps_e2e() {
    let mut failed = Vec::new();
    for (name, case, expect) in STEPS {
        let tree = clean_copy(name);
        let parts = match case {
            Some(case) => overlay(&tree, case)
                .into_iter()
                .map(|f| {
                    let body = fs::read(repo().join(FIXTURES).join(&f)).expect("fixture");
                    (format!("{FIXTURES}/{f}"), body)
                })
                .collect(),
            None => [STACK_LOCK, LAYERS_TOML]
                .iter()
                .map(|p| ((*p).to_owned(), fs::read(tree.join(p)).expect("input")))
                .collect(),
        };
        let input = digest(parts);
        let mut cmd = Command::new(BIN);
        cmd.args(["check-caps", "--root"]).arg(&tree);
        if matches!(expect, Expect::Clean { json: true }) {
            cmd.arg("--json");
        }
        let out = cmd.output().expect("run xtask");
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let refusals: Vec<&str> = stderr.lines().filter(|l| l.starts_with(REFUSAL)).collect();
        let summary = stderr
            .lines()
            .find(|l| l.starts_with("check-caps: "))
            .unwrap_or("")
            .to_owned();
        let (expected, pass, observed) = match expect {
            Expect::Clean { json } => {
                let checked = if json {
                    json_ok(&stdout)
                } else {
                    Ok(String::new())
                };
                let pass = code == 0
                    && refusals.is_empty()
                    && summary.starts_with("check-caps: ok: ")
                    && checked.is_ok();
                let observed = match (&checked, refusals.first()) {
                    (Err(e), _) => format!("{summary} | {e}"),
                    (Ok(_), Some(r)) => format!("{summary} | {r}"),
                    (Ok(j), None) if !j.is_empty() => format!("{summary} | {j}"),
                    _ => summary.clone(),
                };
                let text = if json {
                    "exit 0, `check-caps: ok`, no 516 line, --json canonical P-8 with 0 findings"
                } else {
                    "exit 0, `check-caps: ok`, no 516 line"
                };
                (text.to_owned(), pass, observed)
            }
            Expect::Refused(needles) => {
                let unmatched: Vec<&str> = needles
                    .iter()
                    .filter(|n| refusals.iter().filter(|l| l.contains(*n)).count() != 1)
                    .copied()
                    .collect();
                let extra: Vec<&str> = refusals
                    .iter()
                    .filter(|l| !needles.iter().any(|n| l.contains(n)))
                    .copied()
                    .collect();
                let pass = code == 8
                    && unmatched.is_empty()
                    && extra.is_empty()
                    && refusals.len() == needles.len();
                let observed = if pass {
                    format!("{} | {}", summary, refusals.join(" | "))
                } else {
                    format!(
                        "{summary} | unmatched: [{}] | extra: [{}]",
                        unmatched.join(" ; "),
                        extra.join(" ; ")
                    )
                };
                (
                    format!(
                        "exit 8 and exactly {} FFOREST-REF-516 lines: {}",
                        needles.len(),
                        needles.join(" | ")
                    ),
                    pass,
                    observed,
                )
            }
        };
        let verdict = if pass { "pass" } else { "fail" };
        println!(
            "CAPS-E2E {{\"ts\":{},\"bead\":\"BD-013\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{verdict}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(name),
            input,
            json_str(&expected),
            json_str(&observed),
        );
        if pass {
            let _ = fs::remove_dir_all(&tree);
        } else {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed steps: {failed:?}");
}
