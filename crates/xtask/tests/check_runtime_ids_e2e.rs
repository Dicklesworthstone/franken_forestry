//! BD-011 e2e: the real `xtask check-runtime-ids`. First the real tree (main and ingest participate; exit 0, and the
//! `--json` report decodes as P-8 with five workspaces), then fixture roots built at test time from the real
//! `franken-stack.lock` (FF-AS-00 as committed, a candidate; or the same row with an admission) with a `Cargo.lock`
//! and a recorded `cargo metadata` document per workspace (`--metadata-dir`, no network): a second runtime in main
//! (515), fsqlite in main (515), an origin mismatch (518), an FA package `fa-core` (563), then `fa_core` and `FA-core`
//! (563 each), a zero-id main with the candidate row (exit 0) and with an admitted row (515). Each step prints one
//! `RUNTIME-E2E <json>` line; `bash e2e/check_runtime_ids.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/check_runtime_ids.ndjson`. `input_sha256` is the SHA-256 of the Cargo.lock under test.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::stack::{self, Admission, ClosureId, ClosureProbe, Digest32, ProbeConfig};
use xtask::{p8, sha256, toml};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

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
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[derive(Clone)]
struct P {
    name: String,
    version: String,
    source: Option<String>,
}

fn reg(name: &str, version: &str) -> P {
    P {
        name: name.into(),
        version: version.into(),
        source: Some(CRATES_IO.into()),
    }
}

fn path(name: &str) -> P {
    P {
        name: name.into(),
        version: "0.1.0".into(),
        source: None,
    }
}

/// A resolve graph: members, and (package, dependencies, features) nodes.
#[derive(Clone, Default)]
struct G {
    members: Vec<P>,
    nodes: Vec<(P, Vec<P>, Vec<&'static str>)>,
}

impl G {
    fn member(mut self, p: P, deps: &[P]) -> G {
        self.members.push(p.clone());
        self.nodes.push((p, deps.to_vec(), vec![]));
        self
    }
    fn node(mut self, p: P, deps: &[P], features: &[&'static str]) -> G {
        self.nodes.push((p, deps.to_vec(), features.to_vec()));
        self
    }
    fn lock_toml(&self) -> String {
        let mut s = String::from("version = 4\n");
        for (p, _, _) in &self.nodes {
            s.push_str(&format!(
                "\n[[package]]\nname = \"{}\"\nversion = \"{}\"\n",
                p.name, p.version
            ));
            if let Some(src) = &p.source {
                s.push_str(&format!("source = \"{src}\"\n"));
            }
        }
        s
    }
    /// The `cargo metadata --format-version 1` shape (ids in cargo's `<source>#<name>@<version>` form).
    fn metadata(&self) -> Vec<u8> {
        let raw = |p: &P| {
            format!(
                "{}#{}@{}",
                p.source.as_deref().unwrap_or("path+file:///ws"),
                p.name,
                p.version
            )
        };
        let s = |x: &str| p8::Value::str(x);
        let packages = self
            .nodes
            .iter()
            .map(|(p, _, _)| {
                p8::Value::object([
                    ("id", s(&raw(p))),
                    ("name", s(&p.name)),
                    ("source", p.source.as_deref().map_or(p8::Value::Null, s)),
                    ("version", s(&p.version)),
                ])
            })
            .collect();
        let nodes = self
            .nodes
            .iter()
            .map(|(p, d, f)| {
                p8::Value::object([
                    (
                        "dependencies",
                        p8::Value::Array(d.iter().map(|x| s(&raw(x))).collect()),
                    ),
                    (
                        "features",
                        p8::Value::Array(f.iter().map(|x| s(x)).collect()),
                    ),
                    ("id", s(&raw(p))),
                ])
            })
            .collect();
        p8::encode(&p8::Value::object([
            ("packages", p8::Value::Array(packages)),
            (
                "resolve",
                p8::Value::object([("nodes", p8::Value::Array(nodes))]),
            ),
            (
                "workspace_members",
                p8::Value::Array(self.members.iter().map(|m| s(&raw(m))).collect()),
            ),
        ]))
        .expect("encode")
    }
}

/// Main with fforest-runtime -> asupersync 0.7.0 (crates.io, slim-runtime-profile).
fn main_one() -> G {
    G::default()
        .member(path("fforest-runtime"), &[reg("asupersync", "0.7.0")])
        .node(reg("asupersync", "0.7.0"), &[], &["slim-runtime-profile"])
}

/// Ingest with fforest-ingest -> fsqlite 0.5.1 -> asupersync 0.6.2.
fn ingest_ok() -> G {
    G::default()
        .member(path("fforest-ingest"), &[reg("fsqlite", "0.5.1")])
        .node(
            reg("fsqlite", "0.5.1"),
            &[reg("asupersync", "0.6.2")],
            &["default"],
        )
        .node(reg("asupersync", "0.6.2"), &[], &["default"])
}

/// (step, stack lock, main, ingest, expected exit, required text, also-required text).
type Case<'a> = (&'a str, &'a [u8], G, Option<G>, i32, &'a str, &'a str);

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn xtask(args: &[String]) -> Run {
    let out = Command::new(BIN).args(args).output().expect("xtask");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// A fixture root: `stack_lock`, main (and ingest) workspaces with Cargo.toml + Cargo.lock, and recorded metadata
/// under `<root>/metadata/`. Returns the root and main's Cargo.lock bytes.
fn fixture(
    run: &Path,
    tag: &str,
    stack_lock: &[u8],
    main: &G,
    ingest: Option<&G>,
) -> (PathBuf, Vec<u8>) {
    let root = run.join(tag);
    fs::create_dir_all(root.join("metadata")).expect("root");
    fs::write(root.join(stack::LOCK), stack_lock).expect("stack lock");
    let mut main_lock = Vec::new();
    for (ws, g) in [("main", Some(main)), ("ingest", ingest)] {
        let Some(g) = g else { continue };
        let dir = if ws == "main" {
            root.clone()
        } else {
            root.join(ws)
        };
        fs::create_dir_all(&dir).expect("ws");
        fs::write(dir.join("Cargo.toml"), "[workspace]\n").expect("toml");
        fs::write(dir.join("Cargo.lock"), g.lock_toml()).expect("lock");
        fs::write(
            root.join("metadata").join(format!("{ws}.json")),
            g.metadata(),
        )
        .expect("meta");
        if ws == "main" {
            main_lock = g.lock_toml().into_bytes();
        }
    }
    (root, main_lock)
}

fn check(root: &Path) -> Run {
    xtask(&[
        "check-runtime-ids".into(),
        "--root".into(),
        root.display().to_string(),
        "--metadata-dir".into(),
        root.join("metadata").display().to_string(),
    ])
}

#[derive(Default)]
struct Log {
    failed: Vec<String>,
}

impl Log {
    fn emit(&mut self, step: &str, input: &[u8], expected: &str, r: &Run, pass: bool) {
        println!(
            "RUNTIME-E2E {{\"ts\":{},\"bead\":\"BD-011\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{}\",\"exit_code\":{}}}",
            json_str(&timestamp()),
            json_str(step),
            sha256::hex(input),
            json_str(expected),
            json_str(&format!(
                "exit {}; stdout: {}; stderr: {}",
                r.code,
                r.stdout.lines().take(2).collect::<Vec<_>>().join(" | "),
                r.stderr.trim()
            )),
            if pass { "pass" } else { "fail" },
            r.code
        );
        if !pass {
            self.failed.push(format!(
                "{step}: exit {}\nstdout:\n{}\nstderr:\n{}",
                r.code, r.stdout, r.stderr
            ));
        }
    }
}

#[test]
fn check_runtime_ids_e2e() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    // Left in place; tests never delete.
    let run = std::env::temp_dir().join(format!("ffrt-e2e-{}-{nanos}", std::process::id()));
    let mut log = Log::default();

    // 1. The real tree (cargo metadata runs for real): exit 0; the --json report is P-8 with five workspaces.
    let r = xtask(&[
        "check-runtime-ids".into(),
        "--root".into(),
        repo.display().to_string(),
    ]);
    let j = xtask(&[
        "check-runtime-ids".into(),
        "--root".into(),
        repo.display().to_string(),
        "--json".into(),
    ]);
    let report = p8::decode(j.stdout.trim_end().as_bytes()).ok();
    let pass = r.code == 0
        && r.stdout.contains("check-runtime-ids: main: ")
        && r.stdout.contains("check-runtime-ids: ingest: ")
        && r.stdout.lines().filter(|l| l.ends_with("; ok")).count() == 2
        && j.code == 0
        && report.as_ref().is_some_and(|v| {
            v.get("workspaces")
                .and_then(p8::Value::as_array)
                .is_some_and(|w| w.len() == 5)
                && v.get("findings")
                    .and_then(p8::Value::as_array)
                    .is_some_and(<[p8::Value]>::is_empty)
        });
    log.emit(
        "real_tree_exits_0",
        &fs::read(repo.join("Cargo.lock")).unwrap_or_default(),
        "exit 0, main and ingest ok, --json P-8 with 5 workspaces and no findings",
        &r,
        pass,
    );

    // The committed stack lock (FF-AS-00 a candidate) and the same lock with FF-AS-00 admitted.
    let candidate = fs::read(repo.join(stack::LOCK)).expect("franken-stack.lock");
    let mut lock =
        stack::decode(&toml::parse(stack::LOCK, &candidate).expect("parse")).expect("decode");
    for row in lock.foundations.iter_mut().filter(|r| r.id == "FF-AS-00") {
        row.admitted = Some(Admission {
            artifact: "asupersync 0.7.0".into(),
            gate: Digest32([7; 32]),
            probes: vec![ClosureProbe {
                closure: ClosureId::Main,
                config: ProbeConfig::Production,
                features: Digest32([1; 32]),
                build_s: 1,
                run_ms: 1,
                peak_rss_kib: 1,
                binary: Digest32([2; 32]),
            }],
        });
    }
    let admitted = toml::to_canonical(&stack::encode(&lock));

    let fa = |name: &str| {
        ingest_ok()
            .member(path("fforest-bridge"), &[reg(name, "1.0.0")])
            .node(reg(name, "1.0.0"), &[], &[])
    };
    let git_as = P {
        name: "asupersync".into(),
        version: "0.7.0".into(),
        source: Some(format!(
            "git+https://github.com/x/asupersync?rev=abc#{}",
            "ab".repeat(20)
        )),
    };
    let zero = G::default().member(path("fforest-core"), &[]);
    let cases: Vec<Case> = vec![
        (
            "second_runtime_in_main_515",
            &candidate,
            main_one()
                .member(path("fforest-io"), &[reg("old-io", "1.0.0")])
                .node(reg("old-io", "1.0.0"), &[reg("asupersync", "0.6.2")], &[])
                .node(reg("asupersync", "0.6.2"), &[], &[]),
            Some(ingest_ok()),
            8,
            "FFOREST-REF-515 SecondRuntimeId: main: 2 asupersync package ids",
            "via fforest-io 0.1.0 -> old-io 1.0.0 -> asupersync 0.6.2",
        ),
        (
            "fsqlite_in_main_515",
            &candidate,
            main_one()
                .member(path("fforest-geo"), &[reg("fsqlite", "0.5.1")])
                .node(reg("fsqlite", "0.5.1"), &[reg("asupersync", "0.6.2")], &[])
                .node(reg("asupersync", "0.6.2"), &[], &[]),
            Some(ingest_ok()),
            8,
            "FFOREST-REF-515 SecondRuntimeId: main: fsqlite 0.5.1 (FF-SQL-00, Ingest closure) brings its own runtime",
            "via fforest-geo 0.1.0 -> fsqlite 0.5.1 -> asupersync 0.6.2",
        ),
        (
            "origin_mismatch_518",
            &candidate,
            G::default()
                .member(path("fforest-runtime"), std::slice::from_ref(&git_as))
                .node(git_as, &[], &["slim-runtime-profile"]),
            Some(ingest_ok()),
            8,
            "FFOREST-REF-518 DependencyRowIncomplete: main: asupersync 0.7.0 (git+",
            "is not crates.io (FF-AS-00 pin)",
        ),
        (
            "fa_package_563",
            &candidate,
            zero.clone(),
            Some(fa("fa-core")),
            8,
            "FFOREST-REF-563 FaLinkRefused: ingest: fa-core 1.0.0",
            "via fforest-bridge 0.1.0 -> fa-core 1.0.0",
        ),
        (
            "fa_core_563",
            &candidate,
            zero.clone(),
            Some(fa("fa_core")),
            8,
            "FFOREST-REF-563 FaLinkRefused: ingest: fa_core 1.0.0",
            "use fforest-fa-bridge",
        ),
        (
            "FA_core_563",
            &candidate,
            zero.clone(),
            Some(fa("FA-core")),
            8,
            "FFOREST-REF-563 FaLinkRefused: ingest: FA-core 1.0.0",
            "use fforest-fa-bridge",
        ),
        (
            "candidate_zero_ids_exit_0",
            &candidate,
            zero.clone(),
            Some(ingest_ok()),
            0,
            "check-runtime-ids: main: 0 asupersync id(s) []; row FF-AS-00 (at most one); ok",
            "",
        ),
        (
            "admitted_zero_ids_515",
            &admitted,
            zero,
            Some(ingest_ok()),
            8,
            "FFOREST-REF-515 SecondRuntimeId: main: main resolves no asupersync id, but the admitted FF-AS-00 row",
            "",
        ),
    ];
    for (step, stack_lock, main, ingest, exit, want, also) in cases {
        let (root, main_lock) = fixture(&run, step, stack_lock, &main, ingest.as_ref());
        let r = check(&root);
        let text = format!("{}{}", r.stdout, r.stderr);
        let pass = r.code == exit
            && text.contains(want)
            && text.contains(also)
            && (exit != 0 || r.stderr.is_empty());
        log.emit(
            step,
            &main_lock,
            &format!("exit {exit}, `{want}`"),
            &r,
            pass,
        );
    }

    assert!(
        log.failed.is_empty(),
        "failed steps:\n{}",
        log.failed.join("\n")
    );
    let _ = fs::remove_dir_all(&run);
}
