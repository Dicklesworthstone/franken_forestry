use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;
use crate::stack::{Admission, Digest32, Posture, StackLock};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A fresh directory under the system temp dir (left in place; tests never delete).
fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("ffrt-{tag}-{}-{nanos}-{n}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn reg(name: &str, version: &str) -> PkgId {
    PkgId {
        name: name.into(),
        version: version.into(),
        source: Some(CRATES_IO[0].into()),
    }
}

fn path(name: &str) -> PkgId {
    PkgId {
        name: name.into(),
        version: "0.1.0".into(),
        source: None,
    }
}

fn git(name: &str, version: &str, url: &str) -> PkgId {
    PkgId {
        name: name.into(),
        version: version.into(),
        source: Some(format!("git+{url}?rev=abc1234#{}", "ab".repeat(20))),
    }
}

/// A resolve graph: members and (package, dependencies, features) nodes.
#[derive(Clone, Default)]
struct G {
    members: Vec<PkgId>,
    nodes: Vec<(PkgId, Vec<PkgId>, Vec<String>)>,
}

impl G {
    fn member(mut self, p: PkgId, deps: &[PkgId]) -> G {
        self.members.push(p.clone());
        self.nodes.push((p, deps.to_vec(), vec![]));
        self
    }
    fn node(mut self, p: PkgId, deps: &[PkgId], features: &[&str]) -> G {
        self.nodes.push((
            p,
            deps.to_vec(),
            features.iter().map(|f| (*f).to_owned()).collect(),
        ));
        self
    }
    fn lock(&self) -> Vec<deny::LockPackage> {
        self.nodes
            .iter()
            .map(|(p, _, _)| deny::LockPackage {
                name: p.name.clone(),
                version: p.version.clone(),
                source: p.source.clone(),
                checksum: None,
            })
            .collect()
    }
    fn meta(&self) -> Metadata {
        Metadata {
            members: self.members.clone(),
            nodes: self
                .nodes
                .iter()
                .map(|(p, d, f)| (p.clone(), (d.clone(), f.clone())))
                .collect(),
        }
    }
    /// `cargo metadata --format-version 1` shape (ids in cargo's `<source>#<name>@<version>` form).
    fn json(&self) -> Vec<u8> {
        let raw = |p: &PkgId| {
            format!(
                "{}#{}@{}",
                p.source.as_deref().unwrap_or("path+file:///ws"),
                p.name,
                p.version
            )
        };
        let s = p8::Value::str;
        let doc = p8::Value::object([
            (
                "packages",
                p8::Value::Array(
                    self.nodes
                        .iter()
                        .map(|(p, _, _)| {
                            p8::Value::object([
                                ("id", s(raw(p))),
                                ("name", s(p.name.clone())),
                                ("source", p.source.clone().map_or(p8::Value::Null, s)),
                                ("version", s(p.version.clone())),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "resolve",
                p8::Value::object([(
                    "nodes",
                    p8::Value::Array(
                        self.nodes
                            .iter()
                            .map(|(p, d, f)| {
                                p8::Value::object([
                                    (
                                        "dependencies",
                                        p8::Value::Array(d.iter().map(|x| s(raw(x))).collect()),
                                    ),
                                    (
                                        "features",
                                        p8::Value::Array(f.iter().map(|x| s(x.clone())).collect()),
                                    ),
                                    ("id", s(raw(p))),
                                ])
                            })
                            .collect(),
                    ),
                )]),
            ),
            (
                "workspace_members",
                p8::Value::Array(self.members.iter().map(|m| s(raw(m))).collect()),
            ),
        ]);
        p8::encode(&doc).unwrap()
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
}

fn row(
    id: &str,
    repo: &str,
    closure: ClosureId,
    exact: &str,
    crates: &[&str],
    features: &[&str],
) -> FoundationRow {
    FoundationRow {
        id: id.into(),
        repo: repo.into(),
        posture: Posture::Consume,
        closure: Some(closure),
        pin: Pin::CratesIo {
            exact: exact.into(),
        },
        crates: crates.iter().map(|c| (*c).to_owned()).collect(),
        features: features.iter().map(|c| (*c).to_owned()).collect(),
        confined_to: vec![],
        licence_text_header: "MIT License".into(),
        licence_ruling: None,
        admitted: None,
        exit_condition: stack::expected_exit_condition(Posture::Consume, Some(closure)).into(),
    }
}

/// FF-AS-00 (candidate unless `admitted`), FF-SQL-00 and an FF-FA-00 row naming repository `franken_fa`.
fn rows(admitted: bool) -> Vec<FoundationRow> {
    let mut as00 = row(
        "FF-AS-00",
        "asupersync",
        ClosureId::Main,
        "=0.7.0",
        &["asupersync", "asupersync-*"],
        &["slim-runtime-profile"],
    );
    if admitted {
        as00.admitted = Some(Admission {
            artifact: "asupersync 0.7.0".into(),
            gate: Digest32([7; 32]),
            probes: vec![],
        });
    }
    vec![
        as00,
        row(
            "FF-SQL-00",
            "frankensqlite",
            ClosureId::Ingest,
            "=0.5.1",
            &["fsqlite", "fsqlite-*"],
            &[],
        ),
        row(
            "FF-FA-00",
            "franken_fa",
            ClosureId::ExternalFa,
            "=0.0.0",
            &["fa-*"],
            &[],
        ),
    ]
}

const MAIN: Workspace = WORKSPACES[0];
const INGEST: Workspace = WORKSPACES[1];

fn run(ws: &Workspace, g: &G, admitted: bool) -> (Report, Vec<Finding>) {
    check_workspace(ws, &g.lock(), &g.meta(), &rows(admitted))
}

fn codes(f: &[Finding]) -> Vec<u16> {
    f.iter().map(|x| x.code).collect()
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

#[test]
fn clean_main_and_ingest_pass() {
    let main = G::default()
        .member(path("fforest-core"), &[reg("serde", "1.0.0")])
        .node(reg("serde", "1.0.0"), &[], &[]);
    let (r, f) = run(&MAIN, &main, false);
    assert!(f.is_empty(), "{f:?}");
    assert_eq!(r.ids, Some(vec![]));
    let (r, f) = run(&INGEST, &ingest_ok(), false);
    assert!(f.is_empty(), "{f:?}");
    assert_eq!(r.ids, Some(vec![reg("asupersync", "0.6.2")]));
    // Main with its one admitted-shape runtime passes too.
    assert!(run(&MAIN, &main_one(), true).1.is_empty());
}

#[test]
fn second_runtime_in_main_refuses_515() {
    let g = main_one()
        .member(path("fforest-io"), &[reg("old-io", "1.0.0")])
        .node(reg("old-io", "1.0.0"), &[reg("asupersync", "0.6.2")], &[])
        .node(reg("asupersync", "0.6.2"), &[], &[]);
    let (_, f) = run(&MAIN, &g, false);
    assert_eq!(f[0].code, 515, "{f:?}");
    assert!(
        f[0].message.starts_with("2 asupersync package ids"),
        "{}",
        f[0]
    );
    assert!(
        f[0].to_string()
            .starts_with("FFOREST-REF-515 SecondRuntimeId: main: ")
    );
}

#[test]
fn fsqlite_in_main_refuses_515() {
    // Beside main's own runtime: two ids, and fsqlite named as the carrier.
    let g = main_one()
        .member(path("fforest-geo"), &[reg("fsqlite", "0.5.1")])
        .node(reg("fsqlite", "0.5.1"), &[reg("asupersync", "0.6.2")], &[])
        .node(reg("asupersync", "0.6.2"), &[], &[]);
    let (_, f) = run(&MAIN, &g, false);
    let carrier: Vec<&Finding> = f
        .iter()
        .filter(|x| {
            x.code == 515
                && x.message
                    .contains("fsqlite 0.5.1 (FF-SQL-00, Ingest closure) brings its own runtime")
        })
        .collect();
    assert_eq!(carrier.len(), 1, "{f:?}");
    assert!(
        f.iter()
            .any(|x| x.code == 515 && x.message.starts_with("2 asupersync"))
    );
    // Without main's own runtime (FF-AS-00 still a candidate) fsqlite in main still refuses 515.
    let alone = G::default()
        .member(path("fforest-geo"), &[reg("fsqlite", "0.5.1")])
        .node(reg("fsqlite", "0.5.1"), &[reg("asupersync", "0.6.2")], &[])
        .node(reg("asupersync", "0.6.2"), &[], &[]);
    assert!(
        run(&MAIN, &alone, false)
            .1
            .iter()
            .any(|x| x.code == 515 && x.message.contains("fsqlite"))
    );
}

#[test]
fn ingest_two_runtimes_refuses_515() {
    let g = ingest_ok()
        .member(path("fforest-extra"), &[reg("asupersync", "0.7.0")])
        .node(reg("asupersync", "0.7.0"), &[], &[]);
    let (_, f) = run(&INGEST, &g, false);
    assert!(
        f.iter().any(|x| x.code == 515 && x.workspace == "ingest"),
        "{f:?}"
    );
}

#[test]
fn origin_mismatch_refuses_518() {
    let a = git("asupersync", "0.7.0", "https://github.com/x/asupersync");
    let g = G::default()
        .member(path("fforest-runtime"), std::slice::from_ref(&a))
        .node(a, &[], &["slim-runtime-profile"]);
    let (_, f) = run(&MAIN, &g, false);
    assert_eq!(codes(&f), vec![518], "{f:?}");
    assert!(
        f[0].message.contains("is not crates.io") && f[0].message.contains("FF-AS-00 pin"),
        "{}",
        f[0]
    );
    assert!(
        f[0].message
            .ends_with("via fforest-runtime 0.1.0 -> asupersync 0.7.0"),
        "{}",
        f[0]
    );
}

#[test]
fn version_mismatch_refuses_518() {
    // Ingest's runtime comes from fsqlite 0.5.2, but FF-SQL-00 pins =0.5.1.
    let g = G::default()
        .member(path("fforest-ingest"), &[reg("fsqlite", "0.5.2")])
        .node(reg("fsqlite", "0.5.2"), &[reg("asupersync", "0.6.3")], &[])
        .node(reg("asupersync", "0.6.3"), &[], &[]);
    let (_, f) = run(&INGEST, &g, false);
    assert_eq!(codes(&f), vec![518], "{f:?}");
    assert!(
        f[0].message.contains("version 0.5.2 is not =0.5.1")
            && f[0].message.contains("it carries asupersync 0.6.3")
    );
    // A main runtime at another version refuses too.
    let g = G::default()
        .member(path("fforest-runtime"), &[reg("asupersync", "0.7.1")])
        .node(reg("asupersync", "0.7.1"), &[], &["slim-runtime-profile"]);
    assert_eq!(codes(&run(&MAIN, &g, false).1), vec![518]);
    // A runtime in ingest that fsqlite does not carry has no row to answer to.
    let stray = G::default()
        .member(path("fforest-ingest"), &[reg("asupersync", "0.6.2")])
        .node(reg("asupersync", "0.6.2"), &[], &[]);
    let (_, f) = run(&INGEST, &stray, false);
    assert!(
        f[0].code == 518
            && f[0]
                .message
                .contains("is not brought in by FF-SQL-00's crates"),
        "{f:?}"
    );
}

#[test]
fn feature_mismatch_refuses_518() {
    let g = G::default()
        .member(path("fforest-runtime"), &[reg("asupersync", "0.7.0")])
        .node(
            reg("asupersync", "0.7.0"),
            &[],
            &["default", "slim-runtime-profile"],
        );
    let (_, f) = run(&MAIN, &g, false);
    assert_eq!(codes(&f), vec![518], "{f:?}");
    assert!(
        f[0].message
            .contains("resolved features [default, slim-runtime-profile]"),
        "{}",
        f[0]
    );
    // Missing the named feature is a mismatch as well.
    let bare = G::default()
        .member(path("fforest-runtime"), &[reg("asupersync", "0.7.0")])
        .node(reg("asupersync", "0.7.0"), &[], &[]);
    assert_eq!(codes(&run(&MAIN, &bare, false).1), vec![518]);
}

#[test]
fn fa_package_refuses_563() {
    let g = ingest_ok()
        .member(path("fforest-bridge"), &[reg("fa-core", "1.0.0")])
        .node(reg("fa-core", "1.0.0"), &[], &[]);
    let (_, f) = run(&INGEST, &g, false);
    assert_eq!(codes(&f), vec![563], "{f:?}");
    assert!(
        f[0].to_string()
            .starts_with("FFOREST-REF-563 FaLinkRefused: ingest: fa-core 1.0.0"),
        "{}",
        f[0]
    );
    assert!(
        f[0].message
            .contains("via fforest-bridge 0.1.0 -> fa-core 1.0.0")
    );
}

#[test]
fn fa_repo_source_refuses_563() {
    let p = git(
        "geo-kernel",
        "0.3.0",
        "https://github.com/someone/franken_fa.git",
    );
    let g = ingest_ok()
        .member(path("fforest-bridge"), std::slice::from_ref(&p))
        .node(p, &[], &[]);
    let (_, f) = run(&INGEST, &g, false);
    assert_eq!(codes(&f), vec![563], "{f:?}");
    assert!(f[0].message.contains("from the FA repository"), "{}", f[0]);
    // Another repository whose name merely contains it does not match.
    let q = git(
        "geo-kernel",
        "0.3.0",
        "https://github.com/someone/franken_fa_tools",
    );
    let g = ingest_ok()
        .member(path("fforest-bridge"), std::slice::from_ref(&q))
        .node(q, &[], &[]);
    assert!(run(&INGEST, &g, false).1.is_empty());
}

#[test]
fn fa_normalised_name_refuses_563() {
    for name in ["fa_core", "FA-core", "fa", "Fa_Linalg"] {
        let g =
            ingest_ok()
                .member(path("x"), &[reg(name, "1.0.0")])
                .node(reg(name, "1.0.0"), &[], &[]);
        assert_eq!(codes(&run(&INGEST, &g, false).1), vec![563], "{name}");
    }
    for name in ["fax", "sofa-core", "faker", "f-a"] {
        let g =
            ingest_ok()
                .member(path("x"), &[reg(name, "1.0.0")])
                .node(reg(name, "1.0.0"), &[], &[]);
        assert!(run(&INGEST, &g, false).1.is_empty(), "{name}");
    }
}

/// A fixture root: franken-stack.lock from `rows`, main and ingest workspaces (Cargo.toml + Cargo.lock) and recorded
/// metadata under `<root>/metadata/`.
fn root_with(main: &G, ingest: Option<&G>, rows: &[FoundationRow]) -> PathBuf {
    let root = temp_dir("root");
    // The FF-FA-00 stand-in (a Consume row) is for check_workspace only; the plan's FF-FA-00 is a Worker GitRev row.
    let lock = StackLock {
        foundations: rows
            .iter()
            .filter(|r| r.id != "FF-FA-00")
            .cloned()
            .collect(),
        archive_licences: vec![],
    };
    fs::write(
        root.join(stack::LOCK),
        toml::to_canonical(&stack::encode(&lock)),
    )
    .unwrap();
    fs::create_dir_all(root.join("metadata")).unwrap();
    for (ws, g) in [("main", Some(main)), ("ingest", ingest)] {
        let Some(g) = g else { continue };
        let dir = if ws == "main" {
            root.clone()
        } else {
            root.join(ws)
        };
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Cargo.toml"), "[workspace]\n").unwrap();
        fs::write(dir.join("Cargo.lock"), g.lock_toml()).unwrap();
        fs::write(root.join("metadata").join(format!("{ws}.json")), g.json()).unwrap();
    }
    root
}

#[test]
fn absent_workspaces_skipped() {
    let root = root_with(&main_one(), Some(&ingest_ok()), &rows(false));
    let o = check(&root, Some(&root.join("metadata"))).unwrap();
    assert!(o.findings.is_empty(), "{:?}", o.findings);
    let skipped: Vec<&str> = o
        .reports
        .iter()
        .filter(|r| r.ids.is_none())
        .map(|r| r.workspace)
        .collect();
    assert_eq!(skipped, vec!["mcp", "worker-fsim", "experimental"]);
    assert_eq!(o.reports[1].ids, Some(vec![reg("asupersync", "0.6.2")]));
    // A participating workspace without its recorded metadata is an unreadable input (exit 5 in the command).
    let bare = root_with(&main_one(), None, &rows(false));
    fs::create_dir_all(bare.join("ingest")).unwrap();
    fs::write(bare.join("ingest/Cargo.toml"), "[workspace]\n").unwrap();
    fs::write(bare.join("ingest/Cargo.lock"), "version = 4\n").unwrap();
    assert!(
        check(&bare, Some(&bare.join("metadata")))
            .unwrap_err()
            .0
            .contains("ingest.json")
    );
}

#[test]
fn candidate_ff_as_00_zero_ids_passes() {
    let (r, f) = run(
        &MAIN,
        &G::default().member(path("fforest-core"), &[]),
        false,
    );
    assert!(f.is_empty() && r.rule == "at most one", "{f:?}");
}

#[test]
fn admitted_ff_as_00_zero_ids_refuses_515() {
    let (r, f) = run(&MAIN, &G::default().member(path("fforest-core"), &[]), true);
    assert_eq!(codes(&f), vec![515], "{f:?}");
    assert!(
        f[0].message.contains("main resolves no asupersync id")
            && f[0].message.contains("FF-AS-00"),
        "{}",
        f[0]
    );
    assert_eq!(r.rule, "exactly one (FF-AS-00 admitted)");
}

#[test]
fn admitted_ff_as_00_one_id_passes() {
    assert!(run(&MAIN, &main_one(), true).1.is_empty());
}

#[test]
fn admitted_ff_as_00_two_ids_refuses_515() {
    let g = main_one()
        .member(path("fforest-io"), &[reg("asupersync", "0.7.1")])
        .node(reg("asupersync", "0.7.1"), &[], &["slim-runtime-profile"]);
    assert!(
        run(&MAIN, &g, true)
            .1
            .iter()
            .any(|x| x.code == 515 && x.message.starts_with("2 asupersync"))
    );
}

#[test]
fn candidate_two_ids_still_refuses_515() {
    // The same version from two sources is two package ids.
    let other = git("asupersync", "0.7.0", "https://github.com/x/asupersync");
    let g = main_one()
        .member(path("fforest-io"), std::slice::from_ref(&other))
        .node(other, &[], &["slim-runtime-profile"]);
    let (_, f) = run(&MAIN, &g, false);
    assert!(
        f.iter()
            .any(|x| x.code == 515 && x.message.starts_with("2 asupersync")),
        "{f:?}"
    );
}

#[test]
fn report_names_paths() {
    let g = main_one()
        .member(path("fforest-geo"), &[reg("gdal-lite", "0.2.0")])
        .node(reg("gdal-lite", "0.2.0"), &[reg("fsqlite", "0.5.1")], &[])
        .node(reg("fsqlite", "0.5.1"), &[reg("asupersync", "0.6.2")], &[])
        .node(reg("asupersync", "0.6.2"), &[], &[]);
    let f = run(&MAIN, &g, false).1;
    let two = f
        .iter()
        .find(|x| x.message.starts_with("2 asupersync"))
        .unwrap();
    assert!(
        two.message
            .contains("via fforest-runtime 0.1.0 -> asupersync 0.7.0"),
        "{}",
        two.message
    );
    assert!(
        two.message.contains(
            "via fforest-geo 0.1.0 -> gdal-lite 0.2.0 -> fsqlite 0.5.1 -> asupersync 0.6.2"
        ),
        "{}",
        two.message
    );
}

#[test]
fn parse_metadata_round_trips_the_fixture_shape() {
    let g = ingest_ok().node(reg("serde", "1.0.0"), &[], &["std"]);
    assert_eq!(parse_metadata(&g.json()).unwrap(), g.meta());
    assert!(
        parse_metadata(b"{\"packages\":[]}")
            .unwrap_err()
            .contains("workspace_members")
    );
    assert!(is_repo_source(
        "git+https://h/o/franken_fa.git?branch=main#abc",
        "franken_fa"
    ));
    assert!(!is_repo_source(
        "registry+https://github.com/rust-lang/crates.io-index",
        "franken_fa"
    ));
}

#[test]
fn json_report_is_p8() {
    let root = root_with(&main_one(), Some(&ingest_ok()), &rows(false));
    let o = check(&root, Some(&root.join("metadata"))).unwrap();
    let bytes = json_report(&o);
    let v = p8::decode(&bytes).unwrap();
    let ws = v.get("workspaces").and_then(p8::Value::as_array).unwrap();
    assert_eq!(ws.len(), 5);
    assert_eq!(ws[0].get("verdict").and_then(p8::Value::as_str), Some("ok"));
    assert_eq!(ws[2].get("ids"), Some(&p8::Value::Null));
}

/// xorshift64: a fixed-seed generator for the property test (no dependency).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[test]
fn property_id_count_and_unrelated_package_metamorphic() {
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    for round in 0..60 {
        // Random asupersync triples (some repeated) behind random intermediate crates.
        let mut g = G::default();
        let mut triples = BTreeSet::new();
        for i in 0..1 + rng.below(4) {
            let v = format!("0.{}.{}", 6 + rng.below(2), rng.below(3));
            let a = if rng.below(3) == 0 {
                git("asupersync", &v, "https://github.com/x/asupersync")
            } else {
                reg("asupersync", &v)
            };
            let mid = reg(&format!("mid-{i}"), "1.0.0");
            g = g
                .member(path(&format!("fforest-m{i}")), std::slice::from_ref(&mid))
                .node(mid, std::slice::from_ref(&a), &["slim-runtime-profile"]);
            if triples.insert(a.clone()) {
                g = g.node(a, &[], &["slim-runtime-profile"]);
            }
        }
        let admitted = rng.below(2) == 0;
        let (r, f) = run(&MAIN, &g, admitted);
        assert_eq!(
            r.ids.as_ref().unwrap().len(),
            triples.len(),
            "round {round}"
        );
        // Adding an unrelated package (member or transitive) never changes the findings.
        let u = reg(&format!("unrelated-{}", rng.below(1000)), "2.0.0");
        let g2 = g
            .clone()
            .member(path("fforest-extra"), std::slice::from_ref(&u))
            .node(u, &[], &["default"]);
        assert_eq!(run(&MAIN, &g2, admitted).1, f, "round {round}");
    }
}

// ------------------------------------------------------------------------------------------------ GATE-FA-02 (BD-500)

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn in_process_check(scratch: &Path, args: &[String]) -> Result<controls::Output, String> {
    let mut metadata_dir: Option<PathBuf> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--metadata-dir"
            && let Some(d) = it.next()
        {
            metadata_dir = Some(scratch.join(d));
        }
    }
    match check(scratch, metadata_dir.as_deref()) {
        Ok(o) => {
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            for r in &o.reports {
                match &r.ids {
                    None => stdout
                        .extend_from_slice(format!("check-runtime-ids: {}: {}\n", r.workspace, r.rule).as_bytes()),
                    Some(ids) => stdout.extend_from_slice(
                        format!(
                            "check-runtime-ids: {}: {} asupersync id(s) [{}]; row {} ({}); {}\n",
                            r.workspace,
                            ids.len(),
                            ids.iter()
                                .map(ToString::to_string)
                                .collect::<Vec<_>>()
                                .join(", "),
                            r.row,
                            r.rule,
                            if r.refusals == 0 { "ok" } else { "refused" }
                        )
                        .as_bytes(),
                    ),
                }
            }
            for f in &o.findings {
                stderr.extend_from_slice(format!("{f}\n").as_bytes());
            }
            Ok(controls::Output {
                exit: if o.findings.is_empty() { 0 } else { 8 },
                stdout,
                stderr,
            })
        }
        Err(e) => Ok(controls::Output {
            exit: 5,
            stdout: Vec::new(),
            stderr: format!("check-runtime-ids: {e}\n").into_bytes(),
        }),
    }
}

#[test]
fn gate_fa_02_fa_dash_in_market_refuses_563() {
    let g = main_one()
        .member(path("fforest-market"), &[path("fa-core")])
        .node(path("fa-core"), &[], &[]);
    let (_, f) = run(&MAIN, &g, false);
    assert!(
        f.iter().any(|x| x.code == FA_LINK
            && x.message.contains("fforest-market")
            && x.message.contains("fa-core")),
        "{f:?}"
    );
}

#[test]
fn gate_fa_02_fa_exact_name_refuses_563() {
    let g = main_one()
        .member(path("fforest-core"), &[path("fa")])
        .node(path("fa"), &[], &[]);
    let (_, f) = run(&MAIN, &g, false);
    assert!(
        f.iter()
            .any(|x| x.code == FA_LINK && x.message.contains("fa 0.1.0")),
        "{f:?}"
    );
}

#[test]
fn gate_fa_02_fa_repo_source_refuses_563() {
    let books = git("books-ledger", "0.1.0", "https://github.com/x/franken_fa");
    let g = main_one()
        .member(path("fforest-core"), std::slice::from_ref(&books))
        .node(books, &[], &[]);
    let (_, f) = run(&MAIN, &g, false);
    assert!(
        f.iter().any(|x| x.code == FA_LINK
            && x.message.contains("books-ledger")
            && x.message.contains("from the FA repository")),
        "{f:?}"
    );
}

#[test]
fn gate_fa_02_fa_in_ingest_lock_refuses_563() {
    let g = ingest_ok()
        .member(path("fforest-ingest"), &[path("fa-sync")])
        .node(path("fa-sync"), &[], &[]);
    let (_, f) = run(&INGEST, &g, false);
    assert!(
        f.iter().any(|x| x.code == FA_LINK
            && x.workspace == "ingest"
            && x.message.contains("fa-sync")),
        "{f:?}"
    );
}

#[test]
fn gate_fa_02_fa_transitive_refuses_563() {
    let g = main_one()
        .member(path("fforest-core"), &[path("timber-helper")])
        .node(path("timber-helper"), &[path("fa-util")], &[])
        .node(path("fa-util"), &[], &[]);
    let (_, f) = run(&MAIN, &g, false);
    assert!(
        f.iter().any(|x| x.code == FA_LINK
            && x.message.contains("fa-util")
            && x.message.contains("timber-helper")),
        "{f:?}"
    );
}

#[test]
fn gate_fa_02_lookalike_names_pass() {
    let g = main_one()
        .member(path("fforest-core"), &[path("fast-float"), path("faust")])
        .node(path("fast-float"), &[], &[])
        .node(path("faust"), &[], &[]);
    let (_, f) = run(&MAIN, &g, false);
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn normalised_fa_names_refuse_563() {
    for name in ["fa_core", "FA-core", "FA_CORE", "Fa"] {
        let g = main_one()
            .member(path("fforest-core"), &[path(name)])
            .node(path(name), &[], &[]);
        let (_, f) = run(&MAIN, &g, false);
        assert!(
            f.iter().any(|x| x.code == FA_LINK && x.message.contains(name)),
            "{name}: {f:?}"
        );
    }
}

#[test]
fn prop_fa_match_is_name_or_source() {
    let mut rng = Rng(0x5000_fa02_b3d1_6020);
    let alphabet: &[u8] = b"abcfFA-_01";
    let fa_repo = "franken_fa";
    for _ in 0..250 {
        let len = 1 + (rng.below(10) as usize);
        let mut name = String::with_capacity(len);
        for _ in 0..len {
            name.push(alphabet[rng.below(alphabet.len() as u64) as usize] as char);
        }
        let from_fa_repo = rng.below(5) == 0;
        let source = if from_fa_repo {
            Some(format!("git+https://github.com/org/{fa_repo}.git#0123456789abcdef0123456789abcdef01234567"))
        } else if rng.below(2) == 0 {
            Some(CRATES_IO[0].to_owned())
        } else {
            None
        };
        let norm = name.to_lowercase().replace('_', "-");
        let want = norm == "fa" || norm.starts_with("fa-") || from_fa_repo;
        let pkg = PkgId {
            name: name.clone(),
            version: "0.1.0".to_owned(),
            source,
        };
        let g = main_one()
            .member(path("fforest-core"), std::slice::from_ref(&pkg))
            .node(pkg, &[], &[]);
        let (_, f) = run(&MAIN, &g, false);
        let got = f.iter().any(|x| x.code == FA_LINK);
        assert_eq!(got, want, "name={name:?} from_fa_repo={from_fa_repo}");
    }
}

#[test]
fn fa02_slot_registered_before_run() {
    let bytes = fs::read(repo().join(gates::GATES_TOML)).expect("gates.toml");
    let rows = gates::parse_gates(gates::GATES_TOML, &bytes).expect("parse gates.toml");
    let row = rows.iter().find(|g| g.id == "GATE-FA-02").expect("GATE-FA-02");
    assert_eq!(row.claim, gates::ClaimType::Discipline);
    assert!(row.arms.is_empty());
    assert!(row.alpha.is_none());
    assert!(row.operating_curve.is_empty());
    assert_eq!(
        row.runs,
        vec![gates::GateRun::new(gates::Milestone::M0, "repo")]
    );
}

#[test]
fn gate_fa_02_clean_tree_zero_fa_packages() {
    let o = check(&repo(), None).expect("check repo");
    assert!(o.findings.is_empty(), "{:?}", o.findings);
    assert!(o.reports.iter().any(|r| r.workspace == "main" && r.ids.is_some()));
}

#[test]
fn gate_fa_02_measure_document_canonical() {
    let doc1 = gate_measure(&repo(), &GATE_CONTROLS, &in_process_check).expect("measure 1");
    let doc2 = gate_measure(&repo(), &GATE_CONTROLS, &in_process_check).expect("measure 2");
    assert_eq!(doc1.controls.len(), GATE_CONTROLS.len());
    assert!(
        doc1.controls
            .iter()
            .all(|c| c.expected == i64::from(FA_LINK) && c.observed == Some(i64::from(FA_LINK)) && c.exit == 8),
        "{:#?}",
        doc1.controls
    );
    assert!(doc1.results.iter().all(|(_, _, met)| *met), "{:#?}", doc1.results);
    assert_eq!(
        gates::encode_measure_doc(&doc1),
        gates::encode_measure_doc(&doc2),
        "measurement document must be byte-identical across re-runs"
    );
    let encoded = gates::encode_measure_doc(&doc1);
    assert!(p8::decode(&encoded).is_ok(), "measurement doc must be P-8 canonical");
}
