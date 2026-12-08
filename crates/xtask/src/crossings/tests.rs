//! `xtask::crossings` tests. The evaluator tests build workspaces in memory; `edge_checked_at_every_configured_target`
//! and `temp_workspaces_load_through_cargo_metadata` write temp-dir workspaces (left in place) and read them through
//! the real `cargo metadata` path. Registry tests read the repository's crossings.toml, plan parts and stack lock.

use super::*;

const AS_SET: [&str; 2] = ["asupersync", "asupersync-*"];
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

fn as_set() -> Vec<String> {
    AS_SET.iter().map(|s| (*s).to_owned()).collect()
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn dep(package: &str, kind: DepKind, path: Option<&str>) -> WsDep {
    WsDep {
        package: package.to_owned(),
        kind,
        target: None,
        path: path.map(str::to_owned),
    }
}

fn path_dep(package: &str, path: &str) -> WsDep {
    dep(package, DepKind::Normal, Some(path))
}

fn member(name: &str, dir: &str, deps: Vec<WsDep>) -> Member {
    Member {
        name: name.to_owned(),
        dir: dir.to_owned(),
        deps,
        sources: vec![(format!("{dir}/src/lib.rs"), "pub fn f() {}\n".to_owned())],
    }
}

fn pkg(name: &str, version: &str, source: Option<&str>) -> LockPackage {
    LockPackage {
        name: name.to_owned(),
        version: version.to_owned(),
        source: source.map(str::to_owned),
        checksum: source.map(|_| "0".repeat(64)),
    }
}

fn path_pkgs(names: &[&str]) -> Vec<LockPackage> {
    names.iter().map(|n| pkg(n, "0.0.0", None)).collect()
}

/// Main (core, claim, landbase, ledger, runtime, gym with asupersync), ingest (ingest → core/claim/landbase and its own
/// geo crate), worker-fsim and mcp (each reaching core by path).
fn clean() -> Vec<Workspace> {
    let mut main_lock = path_pkgs(&[
        "fforest-core",
        "fforest-claim",
        "fforest-landbase",
        "fforest-ledger",
        "fforest-runtime",
        "fforest-gym",
    ]);
    main_lock.push(pkg("asupersync", "0.7.0", Some(CRATES_IO)));
    vec![
        Workspace {
            closure: ClosureId::Main,
            members: vec![
                member("fforest-core", "fforest-core", vec![]),
                member(
                    "fforest-claim",
                    "fforest-claim",
                    vec![path_dep("fforest-core", "fforest-core")],
                ),
                member("fforest-landbase", "fforest-landbase", vec![]),
                member(
                    "fforest-ledger",
                    "fforest-ledger",
                    vec![path_dep("fforest-core", "fforest-core")],
                ),
                member(
                    "fforest-runtime",
                    "fforest-runtime",
                    vec![dep("asupersync", DepKind::Normal, None)],
                ),
                member(
                    "fforest-gym",
                    "fforest-gym",
                    vec![
                        path_dep("fforest-runtime", "fforest-runtime"),
                        dep("fforest-core", DepKind::Dev, Some("fforest-core")),
                    ],
                ),
            ],
            lock: main_lock,
        },
        Workspace {
            closure: ClosureId::Ingest,
            members: vec![
                member("fforest-geo", "ingest/fforest-geo", vec![]),
                member(
                    "fforest-ingest",
                    "ingest/fforest-ingest",
                    vec![
                        path_dep("fforest-core", "fforest-core"),
                        path_dep("fforest-claim", "fforest-claim"),
                        path_dep("fforest-landbase", "fforest-landbase"),
                        path_dep("fforest-geo", "ingest/fforest-geo"),
                    ],
                ),
            ],
            lock: path_pkgs(&[
                "fforest-geo",
                "fforest-ingest",
                "fforest-core",
                "fforest-claim",
                "fforest-landbase",
            ]),
        },
        Workspace {
            closure: ClosureId::WorkerFsim,
            members: vec![member(
                "fforest-worker",
                "worker-fsim/fforest-worker",
                vec![path_dep("fforest-core", "fforest-core")],
            )],
            lock: path_pkgs(&["fforest-worker", "fforest-core"]),
        },
        Workspace {
            closure: ClosureId::Mcp,
            members: vec![member(
                "fforest-mcp",
                "mcp/fforest-mcp",
                vec![path_dep("fforest-core", "fforest-core")],
            )],
            lock: path_pkgs(&["fforest-mcp", "fforest-core"]),
        },
    ]
}

fn ws_mut(w: &mut [Workspace], c: ClosureId) -> &mut Workspace {
    w.iter_mut()
        .find(|x| x.closure == c)
        .expect("closure present")
}

fn member_mut<'a>(w: &'a mut [Workspace], c: ClosureId, name: &str) -> &'a mut Member {
    ws_mut(w, c)
        .members
        .iter_mut()
        .find(|m| m.name == name)
        .expect("member present")
}

/// Exactly one finding, with `code` and containing `needle`.
fn only(f: &[Finding], code: u16, needle: &str) {
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(f[0].code, code, "{f:#?}");
    assert!(f[0].message.contains(needle), "`{needle}` not in {f:#?}");
}

// ---- 522: Cargo edges out of main ----

#[test]
fn clean_closures_pass() {
    assert_eq!(evaluate(&clean(), &as_set()), Vec::<Finding>::new());
}

#[test]
fn main_depends_on_ingest_refuses_522() {
    let mut w = clean();
    member_mut(&mut w, ClosureId::Main, "fforest-gym")
        .deps
        .push(path_dep("fforest-ingest", "ingest/fforest-ingest"));
    only(
        &evaluate(&w, &as_set()),
        522,
        "main crate `fforest-gym` has a normal edge to ingest crate `fforest-ingest`",
    );
}

#[test]
fn main_dev_dep_on_worker_refuses_522() {
    let mut w = clean();
    member_mut(&mut w, ClosureId::Main, "fforest-ledger")
        .deps
        .push(dep("fforest-worker", DepKind::Dev, None));
    only(
        &evaluate(&w, &as_set()),
        522,
        "main crate `fforest-ledger` has a dev edge to worker-fsim crate `fforest-worker`",
    );
}

#[test]
fn main_build_dep_on_mcp_refuses_522() {
    let mut w = clean();
    member_mut(&mut w, ClosureId::Main, "fforest-core")
        .deps
        .push(dep("fforest-mcp", DepKind::Build, Some("mcp/fforest-mcp")));
    only(
        &evaluate(&w, &as_set()),
        522,
        "main crate `fforest-core` has a build edge to mcp crate `fforest-mcp`",
    );
}

#[test]
fn main_path_into_sealed_root_refuses_522_without_a_member_name() {
    // The ingest workspace need not be loaded: a path under ingest/ is enough.
    let mut w = clean();
    w.retain(|x| x.closure == ClosureId::Main);
    member_mut(&mut w, ClosureId::Main, "fforest-gym")
        .deps
        .push(path_dep("fforest-sources", "ingest/fforest-sources"));
    only(
        &evaluate(&w, &as_set()),
        522,
        "to ingest crate `fforest-sources`",
    );
}

#[test]
fn edge_checked_at_every_configured_target() {
    for target in [
        "cfg(windows)",
        "cfg(target_arch = \"wasm32\")",
        "x86_64-unknown-linux-gnu",
    ] {
        let mut w = clean();
        let mut d = dep(
            "fforest-ingest",
            DepKind::Normal,
            Some("ingest/fforest-ingest"),
        );
        d.target = Some(target.to_owned());
        member_mut(&mut w, ClosureId::Main, "fforest-gym")
            .deps
            .push(d);
        only(
            &evaluate(&w, &as_set()),
            522,
            &format!("normal edge under [target.'{target}'] to ingest crate `fforest-ingest`"),
        );
    }
    // Through the real loader: a dependency under a platform table cargo would never build on this host.
    let root = temp_tree(
        "target-edge",
        &[(
            "crates/fforest-gym/Cargo.toml",
            "[package]\nname = \"fforest-gym\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
             [target.'cfg(target_os = \"none\")'.dependencies]\n\
             fforest-ingest = { path = \"../../ingest/crates/fforest-ingest\" }\n",
        )],
    );
    let w = load_workspaces(&root).expect("loads");
    only(
        &evaluate(&w, &as_set()),
        522,
        "main crate `fforest-gym` has a normal edge under [target.'cfg(target_os = \"none\")'] to ingest crate `fforest-ingest`",
    );
}

// ---- 522: banned crates in main's lock ----

#[test]
fn fsqlite_in_main_refuses_522() {
    let mut w = clean();
    ws_mut(&mut w, ClosureId::Main)
        .lock
        .push(pkg("fsqlite", "0.6.2", Some(CRATES_IO)));
    only(
        &evaluate(&w, &as_set()),
        522,
        "`fsqlite@0.6.2` (fsqlite) is in main's Cargo.lock, outside FF-AS-00's set [asupersync, asupersync-*]",
    );
}

#[test]
fn fs_crate_in_main_refuses_522() {
    let mut w = clean();
    ws_mut(&mut w, ClosureId::Main).lock.push(pkg(
        "fs-exec",
        "0.1.0",
        Some("git+https://example.invalid/fs"),
    ));
    only(
        &evaluate(&w, &as_set()),
        522,
        "`fs-exec@0.1.0` (FrankenSim)",
    );
}

#[test]
fn fastmcp_in_main_refuses_522() {
    let mut w = clean();
    ws_mut(&mut w, ClosureId::Main)
        .lock
        .push(pkg("fastmcp-core", "0.2.0", Some(CRATES_IO)));
    only(
        &evaluate(&w, &as_set()),
        522,
        "`fastmcp-core@0.2.0` (fastmcp)",
    );
}

#[test]
fn geo_ffi_in_main_refuses_522() {
    for (name, family) in [
        ("gdal-sys", "GDAL FFI"),
        ("proj-sys", "PROJ FFI"),
        ("pdal", "PDAL FFI"),
        ("geo-types", "external geo (UA-SUITE-2)"),
    ] {
        let mut w = clean();
        ws_mut(&mut w, ClosureId::Main)
            .lock
            .push(pkg(name, "1.0.0", Some(CRATES_IO)));
        only(
            &evaluate(&w, &as_set()),
            522,
            &format!("`{name}@1.0.0` ({family})"),
        );
    }
}

#[test]
fn banned_name_in_ff_as_00_set_passes() {
    let mut w = clean();
    ws_mut(&mut w, ClosureId::Main)
        .lock
        .push(pkg("fsqlite", "0.6.2", Some(CRATES_IO)));
    let mut set = as_set();
    set.push("fsqlite".to_owned());
    assert_eq!(evaluate(&w, &set), Vec::<Finding>::new());
}

#[test]
fn banned_crate_outside_main_is_not_522() {
    // fsqlite belongs to ingest (§30.5): only main's lock is screened.
    let mut w = clean();
    ws_mut(&mut w, ClosureId::Ingest)
        .lock
        .push(pkg("fsqlite", "0.6.2", Some(CRATES_IO)));
    assert_eq!(evaluate(&w, &as_set()), Vec::<Finding>::new());
}

// ---- 522: path dependencies out of ingest, worker-fsim and mcp ----

#[test]
fn ingest_path_dep_on_ledger_refuses_522() {
    let mut w = clean();
    member_mut(&mut w, ClosureId::Ingest, "fforest-ingest")
        .deps
        .push(path_dep("fforest-ledger", "fforest-ledger"));
    only(
        &evaluate(&w, &as_set()),
        522,
        "ingest crate `fforest-ingest` has a path dependency (normal edge) on `fforest-ledger` at `fforest-ledger`",
    );
}

#[test]
fn mcp_path_dep_on_runtime_refuses_522() {
    let mut w = clean();
    member_mut(&mut w, ClosureId::Mcp, "fforest-mcp")
        .deps
        .push(dep(
            "fforest-runtime",
            DepKind::Dev,
            Some("fforest-runtime"),
        ));
    only(
        &evaluate(&w, &as_set()),
        522,
        "mcp crate `fforest-mcp` has a path dependency (dev edge) on `fforest-runtime`",
    );
}

#[test]
fn worker_path_dep_into_ingest_refuses_522() {
    let mut w = clean();
    member_mut(&mut w, ClosureId::WorkerFsim, "fforest-worker")
        .deps
        .push(path_dep("fforest-geo", "ingest/fforest-geo"));
    only(
        &evaluate(&w, &as_set()),
        522,
        "worker-fsim crate `fforest-worker` has a path dependency",
    );
}

#[test]
fn ingest_path_dep_on_core_claim_landbase_passes() {
    let w = clean();
    let deps = &w[1].members[1].deps;
    for c in S0_K0 {
        assert!(deps.iter().any(|d| d.package == c), "{c} reached");
    }
    assert_eq!(evaluate(&w, &as_set()), Vec::<Finding>::new());
}

// ---- 522: INV-CX-4 never-named paths ----

#[test]
fn never_named_franken_kernel_cx_refuses_522() {
    let cases = [
        (
            "pub fn f(_: &franken_kernel::Cx) {}\n",
            "franken_kernel::Cx",
        ),
        ("use fs_exec::Cx;\n", "fs_exec::Cx"),
        (
            "use fsqlite_types::{cx::{Cx as C}, Row};\n",
            "fsqlite_types::cx::Cx",
        ),
        (
            "fn g() { let _ = ::franken_evidence::Ledger::new(); }\n",
            "franken_evidence",
        ),
        ("extern crate franken_decision;\n", "franken_decision"),
        ("use franken_kernel::{self, Cx};\n", "franken_kernel::Cx"),
    ];
    for (src, path) in cases {
        let mut w = clean();
        member_mut(&mut w, ClosureId::Ingest, "fforest-ingest").sources = vec![(
            "ingest/crates/fforest-ingest/src/lib.rs".to_owned(),
            format!("// header\n{src}"),
        )];
        only(
            &evaluate(&w, &as_set()),
            522,
            &format!(
                "`ingest/crates/fforest-ingest/src/lib.rs:2` names `{path}`, an INV-CX-4 never-named path"
            ),
        );
    }
}

#[test]
fn aliased_never_named_refuses_522() {
    for (src, path) in [
        ("use fs_exec as fx;\npub fn h(_: &fx::Cx) {}\n", "fs_exec::Cx"),
        (
            "use fsqlite_types::cx as fcx;\npub fn i(_: &fcx::Cx) {}\n",
            "fsqlite_types::cx::Cx",
        ),
        (
            "use franken_kernel as fk;\nuse fk::Cx as K;\n",
            "franken_kernel::Cx",
        ),
    ] {
        let mut w = clean();
        member_mut(&mut w, ClosureId::Ingest, "fforest-ingest").sources = vec![(
            "ingest/crates/fforest-ingest/src/lib.rs".to_owned(),
            format!("// header\n{src}"),
        )];
        only(
            &evaluate(&w, &as_set()),
            522,
            &format!(
                "`ingest/crates/fforest-ingest/src/lib.rs:3` names `{path}`, an INV-CX-4 never-named path"
            ),
        );
    }
}

#[test]
fn never_named_skips_comments_literals_and_other_cx() {
    let src = "// franken_kernel::Cx\n/* fs_exec::Cx */\nconst S: &str = \"franken_evidence\";\n\
               use asupersync::Cx;\nfn f(_: &crate::franken_kernel::Cx) {}\nuse franken_kernel::Other;\n";
    assert_eq!(never_named(src), Vec::<(usize, String)>::new());
}

// ---- 563: FA ----

#[test]
fn fa_crate_link_refuses_563() {
    for name in ["fa", "fa-core"] {
        let mut w = clean();
        ws_mut(&mut w, ClosureId::Main)
            .lock
            .push(pkg(name, "0.1.0", Some(CRATES_IO)));
        only(
            &evaluate(&w, &as_set()),
            563,
            &format!("`{name}@0.1.0` is in Cargo.lock: FA is never linked (GATE-FA-02)"),
        );
    }
}

#[test]
fn fa_repo_package_in_ingest_lock_refuses_563() {
    let mut w = clean();
    ws_mut(&mut w, ClosureId::Ingest).lock.push(pkg(
        "intent-schema",
        "0.3.0",
        Some("git+https://example.invalid/owner/FA.git?rev=abc#abcdef"),
    ));
    only(
        &evaluate(&w, &as_set()),
        563,
        "`intent-schema@0.3.0` is in ingest/Cargo.lock",
    );
    let near = pkg(
        "fab",
        "1.0.0",
        Some("git+https://example.invalid/owner/FAB.git#0"),
    );
    assert!(!is_fa(&near), "`fab` from FAB is not FA's");
}

// ---- FMT-CROSS-1 ----

fn known() -> BTreeSet<String> {
    known_formats(&repo()).expect("plan parts and stack lock load")
}

fn real_bytes() -> Vec<u8> {
    fs::read(repo().join(CROSSINGS)).expect("crossings.toml")
}

fn real_rows() -> Vec<Crossing> {
    let k = known();
    let (rows, defects) = parse_crossings(&real_bytes(), &|f| k.contains(f));
    assert_eq!(defects, Vec::<Finding>::new());
    rows
}

fn encode(rows: &[Crossing]) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    rows.iter()
        .map(|r| {
            let f: Vec<String> = r.formats.iter().map(|x| q(x)).collect();
            format!(
                "[[crossing]]\ncrossing = {}\nfrom = {}\nto = {}\nformats = [{}]\nowner = {}\n\n",
                q(&r.crossing),
                q(r.from.name()),
                q(r.to.name()),
                f.join(", "),
                q(&r.owner)
            )
        })
        .collect()
}

#[test]
fn crossings_toml_round_trips() {
    let rows = real_rows();
    let k = known();
    let (again, defects) = parse_crossings(encode(&rows).as_bytes(), &|f| k.contains(f));
    assert_eq!(defects, Vec::<Finding>::new());
    assert_eq!(again, rows);
}

#[test]
fn crossings_has_sixteen_rows() {
    let rows = real_rows();
    assert_eq!(rows.len(), 16);
    let tables: BTreeSet<&str> = rows.iter().map(|r| r.crossing.as_str()).collect();
    assert_eq!(tables.len(), 14, "14 INV-SUB-1 table rows");
    for two_way in ["FA intent, plan and reply JSON", "CLI envelope"] {
        let dirs: Vec<(ClosureId, ClosureId)> = rows
            .iter()
            .filter(|r| r.crossing == two_way)
            .map(|r| (r.from, r.to))
            .collect();
        assert_eq!(dirs.len(), 2, "{two_way}");
        assert_eq!(dirs[0], (dirs[1].1, dirs[1].0), "{two_way} both ways");
    }
    let text = String::from_utf8(real_bytes()).expect("utf-8");
    assert_eq!(text.matches("\n[[crossing]]\n").count(), 16);
}

fn row(rows: &[Crossing], crossing: &str) -> Crossing {
    let hits: Vec<&Crossing> = rows
        .iter()
        .filter(|r| r.crossing.starts_with(crossing))
        .collect();
    assert_eq!(hits.len(), 1, "{crossing}");
    hits[0].clone()
}

#[test]
fn data_leaf_result_row_listed() {
    let r = row(&real_rows(), "data-leaf result line");
    assert_eq!((r.from, r.to), (ClosureId::Ingest, ClosureId::Main));
    assert_eq!(
        (r.formats.as_slice(), r.owner.as_str()),
        (&["FMT-DATASRC-1".to_owned()][..], "P5B §33.7")
    );
}

#[test]
fn millkey_row_main_to_ingest_listed() {
    let r = row(&real_rows(), "mill rank key and sealed haul cells");
    assert_eq!((r.from, r.to), (ClosureId::Main, ClosureId::Ingest));
    assert_eq!(
        (r.formats.as_slice(), r.owner.as_str()),
        (&["FMT-MILLKEY-1".to_owned()][..], "P4 §27.7, P5B §33.8")
    );
}

#[test]
fn presale_row_ingest_to_main_listed() {
    let r = row(&real_rows(), "pre-sale package classifications");
    assert_eq!((r.from, r.to), (ClosureId::Ingest, ClosureId::Main));
    assert_eq!(
        (r.formats.as_slice(), r.owner.as_str()),
        (&["FMT-PRESALE-1".to_owned()][..], "P5B §33.8")
    );
}

#[test]
fn fa_row_names_ff_fa_00() {
    let rows = real_rows();
    let fa: Vec<&Crossing> = rows
        .iter()
        .filter(|r| r.crossing == "FA intent, plan and reply JSON")
        .collect();
    assert_eq!(fa.len(), 2);
    for r in fa {
        assert_eq!(r.formats, ["FMT-FAINTENT-1", "FF-FA-00"]);
        assert!(r.from == ClosureId::ExternalFa || r.to == ClosureId::ExternalFa);
    }
    assert!(
        known().contains("FF-FA-00"),
        "FF-FA-00 is a withheld FMT-STACK-1 row"
    );
}

const ROW: &str = "[[crossing]]\ncrossing = \"sealed Landbase\"\nfrom = \"Ingest\"\nto = \"Main\"\n\
                   formats = [\"FMT-LB-1\"]\nowner = \"P3A §13\"\n";

fn defects(text: &str) -> Vec<Finding> {
    let k = known();
    parse_crossings(text.as_bytes(), &|f| k.contains(f)).1
}

#[test]
fn unknown_closure_id_refuses_522() {
    let d = defects(&ROW.replace("from = \"Ingest\"", "from = \"Ingress\""));
    only(
        &d,
        522,
        "unknown ClosureId `Ingress` in `from` (one of Main, Ingest, WorkerFsim, Mcp, ExternalFa, Experimental)",
    );
    let d = defects(&ROW.replace("to = \"Main\"", "to = \"main\""));
    only(&d, 522, "unknown ClosureId `main` in `to`");
}

#[test]
fn unregistered_format_id_refuses_522() {
    let d = defects(&ROW.replace("FMT-LB-1", "FMT-NOPE-1"));
    only(
        &d,
        522,
        "format `FMT-NOPE-1` names no registered FMT id (App. H.2) or FF-* stack row",
    );
    let d = defects(&ROW.replace("\"FMT-LB-1\"", "\"FMT-LB-1\", \"FF-XX-00\""));
    only(&d, 522, "format `FF-XX-00`");
}

#[test]
fn duplicate_crossing_row_refuses_522() {
    let d = defects(&format!("{ROW}\n{ROW}"));
    only(
        &d,
        522,
        "crossing[1]: duplicate row (`sealed Landbase`, Ingest → Main)",
    );
    // The same crossing in the other direction is a second row, not a duplicate.
    let back = ROW.replace(
        "from = \"Ingest\"\nto = \"Main\"",
        "from = \"Main\"\nto = \"Ingest\"",
    );
    assert_eq!(defects(&format!("{ROW}\n{back}")), Vec::<Finding>::new());
}

#[test]
fn registry_outside_subset_refuses_522_once() {
    let d = defects(&format!("{ROW}crossing = 1 2\n"));
    only(&d, 522, "registries/crossings.toml:7:");
    assert!(
        d[0].message.ends_with("(outside the §30.6 subset)"),
        "{d:#?}"
    );
    assert!(
        !d[0].line().contains("FFOREST-REF-527"),
        "one code per line: {d:#?}"
    );
}

#[test]
fn registry_shape_refuses_522() {
    for (text, needle) in [
        (
            ROW.replace("owner = \"P3A §13\"\n", ""),
            "`owner` is missing",
        ),
        (
            ROW.replace("formats = [\"FMT-LB-1\"]", "formats = []"),
            "`formats` is empty",
        ),
        (
            ROW.replace("formats = [\"FMT-LB-1\"]", "formats = \"FMT-LB-1\""),
            "`formats` must be an array",
        ),
        (format!("{ROW}note = \"x\"\n"), "unexpected key `note`"),
        (format!("version = 1\n{ROW}"), "unexpected key `version`"),
    ] {
        let d = defects(&text);
        only(&d, 522, needle);
    }
}

// ---- property: determinism and planted-defect removal ----

/// Plant defect `n` (0..8) into `w`.
fn plant(w: &mut [Workspace], n: usize) {
    match n {
        0 => member_mut(w, ClosureId::Main, "fforest-gym")
            .deps
            .push(path_dep("fforest-ingest", "ingest/fforest-ingest")),
        1 => ws_mut(w, ClosureId::Main)
            .lock
            .push(pkg("fsqlite", "0.6.2", Some(CRATES_IO))),
        2 => member_mut(w, ClosureId::Ingest, "fforest-ingest")
            .deps
            .push(path_dep("fforest-ledger", "fforest-ledger")),
        3 => member_mut(w, ClosureId::Mcp, "fforest-mcp").sources.push((
            "mcp/fforest-mcp/src/cx.rs".to_owned(),
            "use franken_kernel::Cx;\n".to_owned(),
        )),
        4 => ws_mut(w, ClosureId::WorkerFsim)
            .lock
            .push(pkg("fa-cli", "0.1.0", Some(CRATES_IO))),
        5 => member_mut(w, ClosureId::Main, "fforest-ledger")
            .deps
            .push(dep("fforest-worker", DepKind::Build, None)),
        6 => ws_mut(w, ClosureId::Main)
            .lock
            .push(pkg("gdal-sys", "0.9.0", Some(CRATES_IO))),
        _ => member_mut(w, ClosureId::WorkerFsim, "fforest-worker")
            .deps
            .push(path_dep("fforest-runtime", "fforest-runtime")),
    }
}

#[test]
fn property_deterministic_and_clean_after_removal() {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let mask = (state % 256) as usize;
        let mut w = clean();
        let planted: Vec<usize> = (0..8).filter(|n| mask & (1 << n) != 0).collect();
        for &n in &planted {
            plant(&mut w, n);
        }
        let (a, b) = (evaluate(&w, &as_set()), evaluate(&w, &as_set()));
        assert_eq!(a, b, "deterministic");
        assert_eq!(
            a.len(),
            planted.len(),
            "one finding per planted defect {planted:?}: {a:#?}"
        );
        let mut sorted = a.clone();
        sorted.sort();
        assert_eq!(a, sorted, "sorted output");
        assert_eq!(
            evaluate(&clean(), &as_set()),
            Vec::<Finding>::new(),
            "defects removed"
        );
    }
}

// ---- the real loader ----

/// A temp tree: main workspace (fforest-gym unless overridden) and an ingest workspace (fforest-ingest), with locks;
/// `files` add or replace files. Left in place.
fn temp_tree(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let root = std::env::temp_dir().join(format!("ffcross-{tag}-{}-{nanos}", std::process::id()));
    let manifest = |name: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n")
    };
    let mut all: Vec<(String, String)> =
        vec![
        (
            "Cargo.toml".to_owned(),
            "[workspace]\nresolver = \"3\"\nmembers = [\"crates/fforest-gym\"]\nexclude = [\"ingest\"]\n"
                .to_owned(),
        ),
        (
            "Cargo.lock".to_owned(),
            "version = 4\n\n[[package]]\nname = \"fforest-gym\"\nversion = \"0.0.0\"\n".to_owned(),
        ),
        ("crates/fforest-gym/Cargo.toml".to_owned(), manifest("fforest-gym")),
        ("crates/fforest-gym/src/lib.rs".to_owned(), String::new()),
        (
            "ingest/Cargo.toml".to_owned(),
            "[workspace]\nresolver = \"3\"\nmembers = [\"crates/fforest-ingest\"]\n".to_owned(),
        ),
        (
            "ingest/Cargo.lock".to_owned(),
            "version = 4\n\n[[package]]\nname = \"fforest-ingest\"\nversion = \"0.0.0\"\n"
                .to_owned(),
        ),
        (
            "ingest/crates/fforest-ingest/Cargo.toml".to_owned(),
            manifest("fforest-ingest"),
        ),
        ("ingest/crates/fforest-ingest/src/lib.rs".to_owned(), String::new()),
    ];
    for (p, t) in files {
        all.retain(|(q, _)| q != p);
        all.push(((*p).to_owned(), (*t).to_owned()));
    }
    for (p, t) in all {
        let path = root.join(p);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(path, t).expect("write");
    }
    root
}

#[test]
fn temp_workspaces_load_through_cargo_metadata() {
    let root = temp_tree(
        "load",
        &[
            ("crates/fforest-gym/src/lib.rs", "mod inner;\n"),
            (
                "crates/fforest-gym/src/inner.rs",
                "pub fn f(_: &fs_exec::Cx) {}\n",
            ),
            (
                "ingest/crates/fforest-ingest/tests/t.rs",
                "use franken_decision as fd;\n",
            ),
        ],
    );
    let w = load_workspaces(&root).expect("loads");
    assert_eq!(
        w.iter().map(|x| x.closure).collect::<Vec<_>>(),
        [ClosureId::Main, ClosureId::Ingest]
    );
    assert_eq!(w[0].members[0].dir, "crates/fforest-gym");
    assert_eq!(w[1].members[0].dir, "ingest/crates/fforest-ingest");
    let f = evaluate(&w, &as_set());
    let msgs: Vec<&str> = f.iter().map(|x| x.message.as_str()).collect();
    assert_eq!(
        msgs,
        [
            "`crates/fforest-gym/src/inner.rs:1` names `fs_exec::Cx`, an INV-CX-4 never-named path",
            "`ingest/crates/fforest-ingest/tests/t.rs:1` names `franken_decision`, an INV-CX-4 never-named path",
        ]
    );
}

#[test]
fn inv_lb5_plant_also_refuses_522() {
    // Second witness required by BD-124 / B3D-WP-04-32 (3): a main crate depending on
    // ingest/fforest-geo or a main lock carrying an external geo crate refuses 522.
    let mut with_geo_dep = clean();
    with_geo_dep[0].members[2]
        .deps
        .push(path_dep("fforest-geo", "ingest/fforest-geo"));
    let f_dep = evaluate(&with_geo_dep, &as_set());
    assert!(
        !f_dep.is_empty(),
        "expected ClosureCrossing (522) for main -> ingest/fforest-geo"
    );

    let mut with_ext_geo = clean();
    with_ext_geo[0]
        .lock
        .push(pkg("geo-types", "0.7.15", Some(CRATES_IO)));
    let f_ext = evaluate(&with_ext_geo, &as_set());
    assert!(
        !f_ext.is_empty(),
        "expected ClosureCrossing (522) for external geo crate in main lock"
    );
    assert_eq!(CROSSING_REFUSAL, "FFOREST-REF-522 ClosureCrossing");
    assert!(f_dep.iter().any(|f| f.code == 522));
    assert!(f_ext.iter().any(|f| f.code == 522));
}
