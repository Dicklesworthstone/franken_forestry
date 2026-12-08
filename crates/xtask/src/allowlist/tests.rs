use super::*;
use std::sync::atomic::{AtomicU32, Ordering};

// ------------------------------------------------------------------------------------------------ helpers

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn committed() -> AllowFile {
    parse_allowlist(
        ALLOWLIST_TOML,
        &fs::read(repo().join(ALLOWLIST_TOML)).unwrap(),
    )
    .unwrap()
}

fn s(items: &[&str]) -> Vec<String> {
    items.iter().map(|x| (*x).to_owned()).collect()
}

const M01_MAIN: [&str; 11] = [
    "fforest-claim",
    "fforest-cli",
    "fforest-core",
    "fforest-growth",
    "fforest-gym",
    "fforest-landbase",
    "fforest-ledger",
    "fforest-market",
    "fforest-runtime",
    "fforest-verify",
    "xtask",
];

fn pkg(closure: ClosureId, name: &str, bins: &[&str]) -> Package {
    let dir = match closure.root() {
        Some("") | None => name.to_owned(),
        Some(r) => format!("{r}/{name}"),
    };
    Package {
        closure,
        name: name.to_owned(),
        dir,
        bins: s(bins),
    }
}

/// The clean M0 tree: 11 main crates (xtask declares bin xtask) and 2 ingest crates, every one a member.
fn clean_inventory() -> Inventory {
    let mut inv = Inventory::default();
    for name in M01_MAIN {
        let bins: &[&str] = if name == "xtask" { &["xtask"] } else { &[] };
        inv.packages.push(pkg(ClosureId::Main, name, bins));
    }
    for name in ["fforest-geo", "fforest-ingest"] {
        inv.packages.push(pkg(ClosureId::Ingest, name, &[]));
    }
    inv.crate_dirs = inv
        .packages
        .iter()
        .map(|p| CrateDir {
            closure: p.closure,
            dir: p.dir.clone(),
            name: Some(p.name.clone()),
        })
        .collect();
    inv
}

fn none(_: &str) -> Option<Vec<u8>> {
    None
}

fn refusals(file: &AllowFile, inv: &Inventory) -> Vec<String> {
    evaluate(file, inv, &none)
        .refusals
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Exactly one 523, and it names `needle`.
fn refused_naming(file: &AllowFile, inv: &Inventory, needle: &str) {
    let r = refusals(file, inv);
    assert!(!r.is_empty(), "expected a 523 naming {needle}");
    assert!(
        r.iter()
            .all(|l| l.starts_with("FFOREST-REF-523 NotOnAllowlist: ")),
        "{r:?}"
    );
    assert!(
        r.iter().any(|l| l.contains(needle)),
        "no refusal names {needle}: {r:?}"
    );
}

fn row_mut(file: &mut AllowFile, m: Milestone) -> &mut MilestoneAllowlist {
    file.rows.iter_mut().find(|r| r.milestone == m).unwrap()
}

const M1_ADR: &[u8] = b"fixture: owner-ratified M1 milestone-close ADR\n";

/// The committed file with `active = "M1"` and an approval on the M1 row, plus a reader serving that file.
fn at_m1() -> (AllowFile, impl Fn(&str) -> Option<Vec<u8>>) {
    let mut file = committed();
    file.active = Milestone::M1;
    row_mut(&mut file, Milestone::M1).approval = Some(Approval {
        path: "docs/adr/m1.md".to_owned(),
        sha256: sha256::digest(M1_ADR),
    });
    (file, |p: &str| {
        (p == "docs/adr/m1.md").then(|| M1_ADR.to_vec())
    })
}

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir =
        std::env::temp_dir().join(format!("ffallow-{tag}-{}-{nanos}-{n}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// A real fixture tree: a main workspace of `main` crates under `crates/` and an ingest workspace of `ingest` crates
/// under `ingest/crates/` (each a library; `bins` adds [[bin]] targets), with `allow` as registries/allowlist.toml.
fn tree(
    tag: &str,
    main: &[&str],
    ingest: &[&str],
    bins: &[(&str, &str)],
    allow: &AllowFile,
) -> PathBuf {
    let root = temp_dir(tag);
    let crate_at = |dir: &str, name: &str| {
        let mut manifest = format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n"
        );
        for (_, b) in bins.iter().filter(|(c, _)| *c == name) {
            manifest.push_str(&format!(
                "\n[[bin]]\nname = \"{b}\"\npath = \"src/bin/{b}.rs\"\n"
            ));
            write(&root, &format!("{dir}/src/bin/{b}.rs"), "fn main() {}\n");
        }
        write(&root, &format!("{dir}/Cargo.toml"), &manifest);
        write(&root, &format!("{dir}/src/lib.rs"), "\n");
    };
    let members = |names: &[&str]| {
        names
            .iter()
            .map(|n| format!("\"crates/{n}\""))
            .collect::<Vec<_>>()
            .join(", ")
    };
    write(
        &root,
        "Cargo.toml",
        &format!(
            "[workspace]\nresolver = \"2\"\nmembers = [{}]\nexclude = [\"ingest\", \"worker-fsim\", \"mcp\", \"experimental\"]\n",
            members(main)
        ),
    );
    for name in main {
        crate_at(&format!("crates/{name}"), name);
    }
    if !ingest.is_empty() {
        write(
            &root,
            "ingest/Cargo.toml",
            &format!(
                "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
                members(ingest)
            ),
        );
        for name in ingest {
            crate_at(&format!("ingest/crates/{name}"), name);
        }
    }
    fs::create_dir_all(root.join("registries")).unwrap();
    fs::write(root.join(ALLOWLIST_TOML), to_toml(allow)).unwrap();
    root
}

fn clean_tree(tag: &str) -> PathBuf {
    tree(
        tag,
        &M01_MAIN,
        &["fforest-geo", "fforest-ingest"],
        &[("xtask", "xtask")],
        &committed(),
    )
}

fn check_lines(root: &Path) -> Vec<String> {
    check(root)
        .unwrap()
        .refusals
        .iter()
        .map(ToString::to_string)
        .collect()
}

// ------------------------------------------------------------------------------------------------ committed file

/// The committed allowlist is the §31.4 atlas, stated here independently of the file.
#[test]
fn allowlist_golden_round_trips() {
    let bytes = fs::read(repo().join(ALLOWLIST_TOML)).unwrap();
    let file = parse_allowlist(ALLOWLIST_TOML, &bytes).unwrap();
    assert_eq!(
        String::from_utf8(to_toml(&file)).unwrap(),
        String::from_utf8(bytes.clone()).unwrap(),
        "the committed allowlist is canonical"
    );
    assert_eq!(
        (file.active, file.implemented.as_slice()),
        (Milestone::M0, &[][..])
    );
    assert_eq!(
        file.alarm,
        WipAlarm {
            after: Milestone::M1,
            max_active: 8,
            window_days: 14
        }
    );
    assert_eq!(
        file.rows.iter().map(|r| r.milestone).collect::<Vec<_>>(),
        Milestone::ALL
    );
    let m2_main = [
        "fforest-authd",
        "fforest-authz",
        "fforest-belief",
        "fforest-cards",
        "fforest-effects",
        "fforest-field",
        "fforest-hazard",
        "fforest-mill",
        "fforest-obligations",
        "fforest-schedule",
        "fforest-score",
        "fforest-value",
        "fforest-woodflow",
    ];
    for r in &file.rows {
        let k = r.milestone as usize;
        let mut main = s(&M01_MAIN);
        if k >= 2 {
            main.extend(s(&m2_main));
        }
        if k >= 3 {
            main.extend(s(&["fforest-bench-pnwbc", "fforest-carbon"]));
        }
        if k >= 4 {
            main.extend(s(&[
                "fforest-acctpack",
                "fforest-capital",
                "fforest-fa-bridge",
            ]));
        }
        main.sort();
        assert_eq!(r.crates[&ClosureId::Main], main, "{} main", r.milestone);
        assert_eq!(
            r.crates[&ClosureId::Ingest],
            s(&["fforest-geo", "fforest-ingest"])
        );
        let m2 = k >= 2;
        assert_eq!(
            r.crates[&ClosureId::Mcp],
            if m2 { s(&["fforest-mcp"]) } else { vec![] }
        );
        assert_eq!(
            r.crates[&ClosureId::WorkerFsim],
            if m2 {
                s(&["fforest-fsim-worker"])
            } else {
                vec![]
            }
        );
        assert_eq!(
            r.crates[&ClosureId::ExternalFa],
            Vec::<String>::new(),
            "FA's graph holds no forestry crate"
        );
        assert_eq!(r.crates.len(), 6, "one array per closure");
        assert_eq!(r.max_main_crates, (k <= 1).then_some(12));
        assert_eq!(r.verb_milestone_ceiling, r.milestone);
        assert_eq!(
            r.approval, None,
            "owner input: no milestone-close ADR is ratified yet"
        );
        assert!(
            r.amendments.is_empty(),
            "OPEN-SCOPE-1 default: slot 12 unused"
        );
        for (name, kind) in &r.kinds {
            let want = match (name.as_str(), r.closure_of(name)) {
                ("xtask", _) => ArtifactKind::Tooling,
                (_, Some(ClosureId::WorkerFsim)) => ArtifactKind::Worker,
                (_, Some(ClosureId::Experimental)) => ArtifactKind::Research,
                (_, Some(_)) => ArtifactKind::Product,
                (_, None) => panic!("{name} has a kind but no closure"),
            };
            assert_eq!(*kind, want, "{} kind of {name}", r.milestone);
        }
        let listed: usize = r.crates.values().map(Vec::len).sum();
        assert_eq!(
            r.kinds.len(),
            listed,
            "{}: one kind per listed crate",
            r.milestone
        );
    }
    let m0 = file.row(Milestone::M0).unwrap();
    assert_eq!(
        m0.bins,
        vec![
            ("fforest-cli".to_owned(), "fforest".to_owned()),
            ("fforest-gym".to_owned(), "fforest-sealer".to_owned()),
            ("fforest-ingest".to_owned(), "fforest-ingest".to_owned()),
            ("xtask".to_owned(), "xtask".to_owned()),
        ],
        "the four M0 bins (B3D-WP-00-28, B3D-WP-03-40)"
    );
    for m in [Milestone::M2, Milestone::M3, Milestone::M4] {
        let bins = &file.row(m).unwrap().bins;
        for b in ["fforest-authd", "fforest-mcp", "fforest-fsim-worker"] {
            assert!(bins.contains(&(b.to_owned(), b.to_owned())), "{m} bin {b}");
        }
    }

    // The golden fixture: the same rows with owner-approval fields on M1–M4 and a slot-12 amendment on M1.
    let gbytes = fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/allowlist/golden.toml"),
    )
    .unwrap();
    let golden = parse_allowlist("golden.toml", &gbytes).unwrap();
    assert_eq!(
        String::from_utf8(to_toml(&golden)).unwrap(),
        String::from_utf8(gbytes).unwrap()
    );
    for (g, c) in golden.rows.iter().zip(&file.rows) {
        let mut stripped = g.clone();
        stripped.approval = None;
        stripped.amendments.clear();
        assert_eq!(
            &stripped, c,
            "golden {} differs from the committed row beyond approvals",
            g.milestone
        );
        assert_eq!(
            g.approval.is_some(),
            g.milestone > Milestone::M0,
            "{}",
            g.milestone
        );
    }
    let m1 = golden.row(Milestone::M1).unwrap();
    assert_eq!(m1.amendments.len(), 1);
    assert_eq!(m1.amendments[0].krate, "fforest-slot12");
}

#[test]
fn no_gate_record_field() {
    for path in [
        repo().join(ALLOWLIST_TOML),
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/allowlist/golden.toml"),
    ] {
        let text = fs::read_to_string(&path).unwrap();
        assert!(
            !text.to_lowercase().contains("gate_record"),
            "{}",
            path.display()
        );
        assert!(!text.contains("GateRecordId ="), "{}", path.display());
    }
    let text = String::from_utf8(to_toml(&committed())).unwrap().replacen(
        "verb_milestone_ceiling = \"M0\"",
        "verb_milestone_ceiling = \"M0\"\ngate_record_id = \"00\"",
        1,
    );
    let e = parse_allowlist("t", text.as_bytes()).unwrap_err();
    assert_eq!(e.code, Some(523));
    assert!(
        e.message
            .contains("`gate_record_id` is not an FMT-ALLOW-1 field"),
        "{e}"
    );
}

#[test]
fn closure_keys_are_variant_names() {
    let text = String::from_utf8(to_toml(&committed())).unwrap();
    assert!(text.contains("[allow.crates]\nMain = ["));
    let lower = text.replacen("[allow.crates]\nMain = [", "[allow.crates]\nmain = [", 1);
    let e = parse_allowlist("t", lower.as_bytes()).unwrap_err();
    assert!(
        e.message
            .contains("key `main` is not a ClosureId variant name"),
        "{e}"
    );
    let kind = text.replacen("xtask = \"Tooling\"", "xtask = \"tooling\"", 1);
    assert!(
        parse_allowlist("t", kind.as_bytes())
            .unwrap_err()
            .message
            .contains("not an ArtifactKind variant name")
    );
    // Lists are sorted and unique: a duplicated crate refuses rather than double-counting a slot.
    let dup = text.replacen(
        "\"fforest-claim\", \"fforest-cli\"",
        "\"fforest-claim\", \"fforest-claim\"",
        1,
    );
    assert!(
        parse_allowlist("t", dup.as_bytes())
            .unwrap_err()
            .message
            .contains("out of order or duplicated")
    );
    // A file outside the §30.6 subset is the reader's 527.
    let inline = text.replacen("implemented = []", "implemented = { a = 1 }", 1);
    assert_eq!(
        parse_allowlist("t", inline.as_bytes()).unwrap_err().code,
        Some(527)
    );
}

#[test]
fn m0_row_boundaries_are_the_seven() {
    let file = committed();
    let mut seven = s(&[
        "fforest-core::authz",
        "fforest-growth::inventory",
        "fforest-growth::cards",
        "fforest-market::woodflow",
        "fforest-market::value",
        "fforest-market::regime",
        "fforest-gym::arena",
    ]);
    seven.sort();
    assert_eq!(file.row(Milestone::M0).unwrap().boundaries, seven);
    assert_eq!(
        file.row(Milestone::M1).unwrap().boundaries,
        seven,
        "M1 keeps the M0 crate set"
    );
    for m in [Milestone::M2, Milestone::M3, Milestone::M4] {
        assert_eq!(
            file.row(m).unwrap().boundaries,
            s(&["fforest-gym::arena"]),
            "{m}"
        );
    }
    for r in &file.rows {
        for b in &r.boundaries {
            let krate = b.split("::").next().unwrap();
            assert_eq!(
                r.closure_of(krate),
                Some(ClosureId::Main),
                "{b}: its crate is on the row"
            );
        }
    }
}

/// `token` occurs in `hay` with no word character (or `extra_left`) before it and no word character or `-` after.
fn mentions(hay: &str, token: &str, extra_left: &[char]) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    hay.match_indices(token).any(|(i, _)| {
        let before = hay[..i].chars().next_back();
        let after = hay[i + token.len()..].chars().next();
        before.is_none_or(|c| !word(c) && c != '-' && !extra_left.contains(&c))
            && after.is_none_or(|c| !word(c) && c != '-')
    })
}

/// B3D-WP-00-14 from the committed plan, bead table and bead milestones: an App. H.1 path belongs to the lowest milestone
/// among beads whose title or done_when names the path (or its FMT id), else among the BD ids on its H.1 row.
fn derived_registries() -> BTreeMap<Milestone, Vec<String>> {
    // The milestone of each BD bead: planning/beads/br_idmap.tsv (plan_id, br_id, wp, milestone), the source of the br
    // m0–m4 labels; `.beads/` itself does not reach the build runners.
    let mut milestone = BTreeMap::new();
    let idmap = fs::read_to_string(repo().join("planning/beads/br_idmap.tsv")).unwrap();
    for line in idmap.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0].starts_with("BD-") {
            milestone.insert(
                f[0].to_owned(),
                Milestone::parse(f[3]).unwrap_or_else(|| panic!("br_idmap {line}")),
            );
        }
    }
    assert_eq!(milestone.len(), 624, "every BD bead has a milestone");
    let tsv = fs::read_to_string(repo().join("planning/beads/beads.tsv")).unwrap();
    let beads: Vec<(String, String)> = tsv
        .lines()
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 5, "beads.tsv row {l:.40}");
            (f[0].to_owned(), format!("{}\n{}", f[2], f[4]))
        })
        .collect();
    let plan =
        fs::read_to_string(repo().join("COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md")).unwrap();
    let h1 = &plan
        [plan.find("### H.1 Registries").unwrap()..plan.find("### H.2 Persisted formats").unwrap()];
    let mut out: BTreeMap<Milestone, Vec<String>> =
        Milestone::ALL.iter().map(|m| (*m, Vec::new())).collect();
    for line in h1.lines().filter(|l| l.starts_with("| `")) {
        let rest = &line[3..];
        let path = &rest[..rest.find('`').unwrap()];
        let after = &rest[path.len() + 1..];
        let fmt = after
            .strip_prefix(" (")
            .and_then(|a| a.split_once(')'))
            .map(|(f, _)| f)
            .filter(|f| f.starts_with("FMT-"));
        let hits: Vec<Milestone> = beads
            .iter()
            .filter(|(_, text)| {
                mentions(text, path, &['/', '.']) || fmt.is_some_and(|f| mentions(text, f, &[]))
            })
            .filter_map(|(id, _)| milestone.get(id).copied())
            .collect();
        let first = hits.into_iter().min().or_else(|| {
            line.match_indices("BD-")
                .filter_map(|(i, _)| {
                    let digits: String = line[i + 3..]
                        .chars()
                        .take_while(char::is_ascii_digit)
                        .collect();
                    milestone.get(&format!("BD-{digits}")).copied()
                })
                .min()
        });
        let first = first.unwrap_or_else(|| panic!("{path}: no bead names it"));
        out.get_mut(&first).unwrap().push(path.to_owned());
    }
    for v in out.values_mut() {
        v.sort();
    }
    out
}

#[test]
fn registries_paths_by_first_creating_bead() {
    let derived = derived_registries();
    let total: usize = derived.values().map(Vec::len).sum();
    assert_eq!(total, 53, "every App. H.1 path is assigned once");
    let file = committed();
    for r in &file.rows {
        assert_eq!(
            r.registries, derived[&r.milestone],
            "{} registries",
            r.milestone
        );
    }
    let m0 = &file.row(Milestone::M0).unwrap().registries;
    for p in [
        "registries/allowlist.toml",
        "registries/gates.toml",
        "registries/refusals.toml",
        "franken-stack.lock",
    ] {
        assert!(m0.contains(&p.to_owned()), "{p} is due at M0");
    }
    assert!(
        file.row(Milestone::M4)
            .unwrap()
            .registries
            .contains(&"registries/tax_rules.toml".to_owned())
    );
}

#[test]
fn slice_bin_rows_m1_to_m4() {
    let file = committed();
    let pair = ("fforest-slice".to_owned(), "fforest-slice".to_owned());
    for r in &file.rows {
        let has = r.milestone >= Milestone::M1;
        assert_eq!(r.bins.contains(&pair), has, "{} bins", r.milestone);
        assert_eq!(
            r.crates[&ClosureId::Experimental] == s(&["fforest-slice"]),
            has,
            "{}",
            r.milestone
        );
    }
    let (file, read) = at_m1();
    let mut inv = clean_inventory();
    inv.packages.push(pkg(
        ClosureId::Experimental,
        "fforest-slice",
        &["fforest-slice"],
    ));
    assert!(evaluate(&file, &inv, &read).refusals.is_empty());
    inv.packages
        .last_mut()
        .unwrap()
        .bins
        .push("fforest-slice-extra".to_owned());
    let r = evaluate(&file, &inv, &read).refusals;
    assert_eq!(r.len(), 1);
    assert!(
        r[0].message
            .contains("bin target `fforest-slice-extra` of `fforest-slice`"),
        "{}",
        r[0]
    );
}

// ------------------------------------------------------------------------------------------------ members and bins

#[test]
fn m0_bins_allowed() {
    let mut inv = clean_inventory();
    for p in &mut inv.packages {
        match p.name.as_str() {
            "fforest-cli" => p.bins = s(&["fforest"]),
            "fforest-gym" => p.bins = s(&["fforest-sealer"]),
            "fforest-ingest" => p.bins = s(&["fforest-ingest"]),
            _ => {}
        }
    }
    let out = evaluate(&committed(), &inv, &none);
    assert!(out.refusals.is_empty(), "{:?}", out.refusals);
    assert_eq!(
        (out.main.len(), out.ingest.len(), out.cap),
        (11, 2, Some(12))
    );
    // fforest-ingest's bin declared by a main-closure crate is not the listed pair.
    inv.packages
        .iter_mut()
        .find(|p| p.name == "fforest-core")
        .unwrap()
        .bins = s(&["fforest-ingest"]);
    refused_naming(
        &committed(),
        &inv,
        "bin target `fforest-ingest` of `fforest-core`",
    );
}

#[test]
fn m2_bins_refused_at_m0() {
    for (closure, name) in [
        (ClosureId::Main, "fforest-authd"),
        (ClosureId::Mcp, "fforest-mcp"),
        (ClosureId::WorkerFsim, "fforest-fsim-worker"),
    ] {
        let mut inv = clean_inventory();
        inv.packages.push(pkg(closure, name, &[name]));
        let r = refusals(&committed(), &inv);
        assert!(
            r.iter()
                .any(|l| l.contains(&format!("workspace member `{name}`"))),
            "{r:?}"
        );
        assert!(
            r.iter()
                .any(|l| l.contains(&format!("bin target `{name}`"))),
            "{r:?}"
        );
    }
}

#[test]
fn experimental_counts_apart() {
    let (file, read) = at_m1();
    let mut inv = clean_inventory();
    inv.packages
        .push(pkg(ClosureId::Experimental, "fforest-slice", &[]));
    let out = evaluate(&file, &inv, &read);
    assert!(out.refusals.is_empty(), "{:?}", out.refusals);
    assert_eq!((out.main.len(), out.experimental.len()), (11, 1));
}

#[test]
fn product_in_experimental_refused() {
    let (mut file, read) = at_m1();
    row_mut(&mut file, Milestone::M1)
        .kinds
        .insert("fforest-slice".to_owned(), ArtifactKind::Product);
    let mut inv = clean_inventory();
    inv.packages
        .push(pkg(ClosureId::Experimental, "fforest-slice", &[]));
    let r = evaluate(&file, &inv, &read).refusals;
    assert_eq!(r.len(), 1);
    assert!(
        r[0].message
            .contains("`fforest-slice` is Product, which the Experimental closure does not admit")
    );
}

#[test]
fn wrong_kind_for_closure_refused() {
    let mut file = committed();
    row_mut(&mut file, Milestone::M0)
        .kinds
        .insert("fforest-core".to_owned(), ArtifactKind::Worker);
    refused_naming(
        &file,
        &clean_inventory(),
        "`fforest-core` is Worker, which the Main closure does not admit",
    );
    let mut file = committed();
    row_mut(&mut file, Milestone::M0)
        .kinds
        .insert("fforest-cli".to_owned(), ArtifactKind::Tooling);
    refused_naming(
        &file,
        &clean_inventory(),
        "Tooling is exactly the package `xtask`",
    );
    let mut file = committed();
    row_mut(&mut file, Milestone::M0)
        .kinds
        .remove("fforest-geo");
    refused_naming(
        &file,
        &clean_inventory(),
        "`fforest-geo` has no [allow.kinds] entry",
    );
}

#[test]
fn unlisted_package_refused() {
    let mut inv = clean_inventory();
    inv.packages
        .push(pkg(ClosureId::Main, "fforest-extra", &[]));
    refused_naming(
        &committed(),
        &inv,
        "workspace member `fforest-extra` (Main closure) is not on the M0 row",
    );
    // A listed crate in the wrong closure names both closures.
    let mut inv = clean_inventory();
    inv.packages.retain(|p| p.name != "fforest-geo");
    inv.packages.push(pkg(ClosureId::Main, "fforest-geo", &[]));
    refused_naming(
        &committed(),
        &inv,
        "`fforest-geo` is in the Main closure but the M0 row lists it for Ingest",
    );
}

#[test]
fn unlisted_crate_directory_refused() {
    let root = clean_tree("cratedir");
    assert_eq!(
        check_lines(&root),
        Vec::<String>::new(),
        "the clean fixture tree passes"
    );
    write(
        &root,
        "stray/fforest-stray/Cargo.toml",
        "[package]\nname = \"fforest-stray\"\nversion = \"0.0.0\"\n",
    );
    let r = check_lines(&root);
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(
        r[0].contains("crate directory `stray/fforest-stray` package `fforest-stray`"),
        "{}",
        r[0]
    );
    // A listed crate's directory that is not a member of its workspace also refuses.
    let root = tree(
        "nonmember",
        &M01_MAIN[..10],
        &["fforest-geo", "fforest-ingest"],
        &[],
        &committed(),
    );
    write(
        &root,
        "crates/xtask/Cargo.toml",
        "[package]\nname = \"xtask\"\nversion = \"0.0.0\"\n",
    );
    let r = check_lines(&root);
    assert!(
        r.iter()
            .any(|l| l.contains("crate directory `crates/xtask` (package `xtask`) is not a member")),
        "{r:?}"
    );
    // Hidden directories, target/ and worker-fsim/vendor/ are not scanned.
    let root = clean_tree("skipped");
    for rel in [
        ".scratch/x/Cargo.toml",
        "target/y/Cargo.toml",
        "worker-fsim/vendor/z/Cargo.toml",
    ] {
        write(
            &root,
            rel,
            "[package]\nname = \"fforest-hidden\"\nversion = \"0.0.0\"\n",
        );
    }
    assert_eq!(check_lines(&root), Vec::<String>::new());
}

#[test]
fn early_carbon_crate_refused() {
    let root = clean_tree("carbon");
    write(
        &root,
        "crates/fforest-carbon/Cargo.toml",
        "[package]\nname = \"fforest-carbon\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    write(&root, "crates/fforest-carbon/src/lib.rs", "\n");
    let r = check_lines(&root);
    assert!(
        r.iter()
            .any(|l| l.contains("`fforest-carbon`") && l.contains("not on the M0 row")),
        "{r:?}"
    );
    // As a member, too.
    let mut main = M01_MAIN.to_vec();
    main.push("fforest-carbon");
    let root = tree(
        "carbonmember",
        &main,
        &["fforest-geo", "fforest-ingest"],
        &[],
        &committed(),
    );
    let r = check_lines(&root);
    assert!(
        r.iter()
            .any(|l| l.contains("workspace member `fforest-carbon`")),
        "{r:?}"
    );
}

#[test]
fn early_authd_bin_refused() {
    let root = tree(
        "authd",
        &M01_MAIN,
        &["fforest-geo", "fforest-ingest"],
        &[("xtask", "xtask"), ("fforest-core", "fforest-authd")],
        &committed(),
    );
    let r = check_lines(&root);
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(
        r[0].contains("bin target `fforest-authd` of `fforest-core`"),
        "{}",
        r[0]
    );
}

#[test]
fn committed_tree_passes() {
    let out = check(&repo()).unwrap();
    assert!(out.refusals.is_empty(), "{:?}", out.refusals);
    assert_eq!(out.active, Milestone::M0);
    assert_eq!(
        (out.main.len(), out.cap, out.ingest.len()),
        (11, Some(12), 2)
    );
    assert_eq!(out.main, s(&M01_MAIN));
    assert!(out.warnings.is_empty());
}

#[test]
fn github_workflow_refused() {
    let root = clean_tree("workflow");
    write(&root, ".github/workflows/ci.yml", "on: push\n");
    let r = check_lines(&root);
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].contains(
        "`.github/workflows/ci.yml`: a .github/workflows file without an OPEN-CI-1 amendment"
    ));
}

// ------------------------------------------------------------------------------------------------ rows, slots, approvals

#[test]
fn active_without_row_refused() {
    let mut file = committed();
    file.rows.retain(|r| r.milestone != Milestone::M1);
    file.active = Milestone::M1;
    refused_naming(
        &file,
        &clean_inventory(),
        "active = \"M1\" has no [[allow]] row",
    );
}

#[test]
fn two_rows_one_milestone_refused() {
    let mut file = committed();
    let dup = file.rows[0].clone();
    file.rows.push(dup);
    refused_naming(&file, &clean_inventory(), "two [[allow]] rows for M0");
}

#[test]
fn active_row_approval_missing_refused() {
    let (mut file, _) = at_m1();
    refused_naming(
        &file,
        &clean_inventory(),
        "approval `docs/adr/m1.md`: the approval file is missing",
    );
    row_mut(&mut file, Milestone::M1).approval = None;
    refused_naming(
        &file,
        &clean_inventory(),
        "active row M1 has no approval_path/approval_sha256",
    );
}

#[test]
fn active_row_approval_digest_mismatch_refused() {
    let (file, _) = at_m1();
    let altered = |p: &str| {
        (p == "docs/adr/m1.md")
            .then(|| b"fixture: owner-ratified M1 milestone-close ADR!\n".to_vec())
    };
    let r = evaluate(&file, &clean_inventory(), &altered).refusals;
    assert_eq!(r.len(), 1);
    assert!(r[0].message.contains("not the recorded"), "{}", r[0]);
}

#[test]
fn active_row_approval_ok_passes() {
    let (file, read) = at_m1();
    let out = evaluate(&file, &clean_inventory(), &read);
    assert!(out.refusals.is_empty(), "{:?}", out.refusals);
    assert_eq!(out.active, Milestone::M1);
}

const SLOT12_ADR: &[u8] = b"fixture: OPEN-SCOPE-1 slot-12 ratification\n";

fn with_main(file: &mut AllowFile, m: Milestone, extra: &[&str]) {
    let row = row_mut(file, m);
    let main = row.crates.get_mut(&ClosureId::Main).unwrap();
    main.extend(s(extra));
    main.sort();
    for e in extra {
        row.kinds.insert((*e).to_owned(), ArtifactKind::Product);
    }
}

#[test]
fn m1_unsigned_slot12_refused() {
    let (mut file, read) = at_m1();
    with_main(&mut file, Milestone::M1, &["fforest-slot12"]);
    let r = evaluate(&file, &clean_inventory(), &read).refusals;
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].message.contains(
        "main slot 12 on the M1 row is used without an owner-ratified [[allow.amendment]]"
    ));
    // M0 has the same cap.
    let mut file = committed();
    with_main(&mut file, Milestone::M0, &["fforest-slot12"]);
    refused_naming(&file, &clean_inventory(), "main slot 12 on the M0 row");
}

#[test]
fn m1_slot13_refused() {
    let (mut file, read) = at_m1();
    with_main(
        &mut file,
        Milestone::M1,
        &["fforest-slot12", "fforest-slot13"],
    );
    row_mut(&mut file, Milestone::M1)
        .amendments
        .push(Amendment {
            krate: "fforest-slot12".to_owned(),
            approval: Approval {
                path: "docs/adr/slot12.md".to_owned(),
                sha256: sha256::digest(SLOT12_ADR),
            },
        });
    let both = |p: &str| match p {
        "docs/adr/slot12.md" => Some(SLOT12_ADR.to_vec()),
        other => read(other),
    };
    let r = evaluate(&file, &clean_inventory(), &both).refusals;
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(
        r[0].message
            .contains("13 main crates on the M1 row exceed max_main_crates = 12"),
        "{}",
        r[0]
    );
    // No cap from M2: the slot rule ends with OPEN-SCOPE-1.
    assert_eq!(
        committed().row(Milestone::M2).unwrap().max_main_crates,
        None
    );
}

fn slot12(adr: &'static [u8]) -> (AllowFile, impl Fn(&str) -> Option<Vec<u8>>) {
    let (mut file, read) = at_m1();
    with_main(&mut file, Milestone::M1, &["fforest-slot12"]);
    row_mut(&mut file, Milestone::M1)
        .amendments
        .push(Amendment {
            krate: "fforest-slot12".to_owned(),
            approval: Approval {
                path: "docs/adr/slot12.md".to_owned(),
                sha256: sha256::digest(SLOT12_ADR),
            },
        });
    (file, move |p: &str| match p {
        "docs/adr/slot12.md" => Some(adr.to_vec()),
        other => read(other),
    })
}

#[test]
fn m1_signed_slot12_passes() {
    let (file, read) = slot12(SLOT12_ADR);
    let out = evaluate(&file, &clean_inventory(), &read);
    assert!(out.refusals.is_empty(), "{:?}", out.refusals);
    // The amendment round-trips through the TOML codec.
    let back = parse_allowlist("t", &to_toml(&file)).unwrap();
    assert_eq!(back, file);
}

#[test]
fn slot12_amendment_digest_mismatch_refused() {
    let (file, read) = slot12(b"fixture: OPEN-SCOPE-1 slot-12 ratification?\n");
    let r = evaluate(&file, &clean_inventory(), &read).refusals;
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(
        r[0].message.contains("amendment for `fforest-slot12`")
            && r[0].message.contains("not the recorded")
    );
}

#[test]
fn implemented_name_not_on_active_row_refused() {
    let mut file = committed();
    file.implemented = s(&["fforest-carbon"]);
    refused_naming(
        &file,
        &clean_inventory(),
        "`implemented` names `fforest-carbon`, which is not on the active M0 row",
    );
    file.implemented = s(&["fforest-core"]);
    assert!(refusals(&file, &clean_inventory()).is_empty());
}

// ------------------------------------------------------------------------------------------------ verb placement

fn verbs(rows: &[(&str, Milestone)]) -> Vec<(String, Milestone)> {
    rows.iter().map(|(n, m)| ((*n).to_owned(), *m)).collect()
}

fn placement(rows: &[(&str, Milestone, &[&str])]) -> Vec<u8> {
    let mut out = String::new();
    for (n, m, built) in rows {
        let b: Vec<String> = built.iter().map(|x| format!("\"{x}\"")).collect();
        out.push_str(&format!(
            "[[verb]]\nname = \"{n}\"\nmilestone = \"{m}\"\nbuilt = [{}]\n",
            b.join(", ")
        ));
    }
    out.into_bytes()
}

fn with_verbs(v: &[(&str, Milestone)], p: Option<Vec<u8>>) -> Inventory {
    let mut inv = clean_inventory();
    inv.verbs_dir = true;
    inv.verbs = verbs(v);
    inv.placement = p;
    inv
}

const FULL: &[&str] = &["dispatch", "discovery", "robot-docs"];
const LOCKED: &[&str] = &["locked-name"];

#[test]
fn m3_verb_in_dispatch_refused() {
    let inv = with_verbs(
        &[("carbon render", Milestone::M3)],
        Some(placement(&[(
            "carbon render",
            Milestone::M3,
            &["dispatch"],
        )])),
    );
    refused_naming(
        &committed(),
        &inv,
        "verb `carbon render` (M3, ceiling M0) built [\"dispatch\"]",
    );
}

#[test]
fn m3_verb_names_only_passes() {
    let inv = with_verbs(
        &[
            ("carbon render", Milestone::M3),
            ("ledger act digest", Milestone::M0),
        ],
        Some(placement(&[
            ("carbon render", Milestone::M3, LOCKED),
            ("ledger act digest", Milestone::M0, FULL),
        ])),
    );
    assert!(refusals(&committed(), &inv).is_empty());
}

#[test]
fn placement_missing_row_refused() {
    let inv = with_verbs(
        &[("a", Milestone::M0), ("b", Milestone::M0)],
        Some(placement(&[("a", Milestone::M0, FULL)])),
    );
    refused_naming(
        &committed(),
        &inv,
        "verbs.toml row `b` has no placement row (missing)",
    );
}

#[test]
fn placement_extra_row_refused() {
    let inv = with_verbs(
        &[("a", Milestone::M0)],
        Some(placement(&[
            ("a", Milestone::M0, FULL),
            ("z", Milestone::M0, FULL),
        ])),
    );
    refused_naming(
        &committed(),
        &inv,
        "placement row `z` has no verbs.toml row (extra)",
    );
}

#[test]
fn placement_stale_milestone_refused() {
    let inv = with_verbs(
        &[("a", Milestone::M1)],
        Some(placement(&[("a", Milestone::M0, FULL)])),
    );
    refused_naming(
        &committed(),
        &inv,
        "placement row `a` says M0 but verbs.toml says M1 (stale)",
    );
}

#[test]
fn placement_other_built_set_refused() {
    for built in [
        &["dispatch", "discovery"][..],
        &["robot-docs", "dispatch", "discovery"],
        &[],
        &["dispatch", "discovery", "robot-docs", "locked-name"],
    ] {
        let inv = with_verbs(
            &[("a", Milestone::M0)],
            Some(placement(&[("a", Milestone::M0, built)])),
        );
        refused_naming(&committed(), &inv, "verb `a` (M0, ceiling M0)");
    }
    // Unsorted or duplicated rows and unknown keys are format defects.
    let inv = with_verbs(
        &[("a", Milestone::M0), ("b", Milestone::M0)],
        Some(placement(&[
            ("b", Milestone::M0, FULL),
            ("a", Milestone::M0, FULL),
        ])),
    );
    refused_naming(&committed(), &inv, "out of order or duplicated");
    let mut bytes = placement(&[("a", Milestone::M0, FULL)]);
    bytes.extend(b"handler = \"x\"\n");
    let inv = with_verbs(&[("a", Milestone::M0)], Some(bytes));
    refused_naming(
        &committed(),
        &inv,
        "`handler` is not an FMT-VERBPLACE-1 field",
    );
}

#[test]
fn placement_absent_before_verbs_dir_passes() {
    let root = clean_tree("noverbs");
    assert!(!root.join(VERBS_DIR).exists());
    assert_eq!(check_lines(&root), Vec::<String>::new());
    // A verbs.toml with rows but no verbs/ directory: nothing is built yet, so no placement is required.
    write(
        &root,
        VERBS_TOML,
        "[[verb]]\nname = \"ledger act digest\"\nmilestone = \"M0\"\n",
    );
    assert_eq!(check_lines(&root), Vec::<String>::new());
}

#[test]
fn placement_required_once_verbs_dir_exists() {
    let root = clean_tree("verbsdir");
    fs::create_dir_all(root.join(VERBS_DIR)).unwrap();
    let r = check_lines(&root);
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].contains(
        "`crates/fforest-cli/src/verbs/` exists but `crates/fforest-cli/src/verbs/placement.toml` does not"
    ));
    fs::write(root.join(PLACEMENT_TOML), "").unwrap();
    assert_eq!(
        check_lines(&root),
        Vec::<String>::new(),
        "an empty placement for an empty verb registry"
    );
}

#[test]
fn placement_at_ceiling_without_adapter_locked_passes() {
    let inv = with_verbs(
        &[("a", Milestone::M0)],
        Some(placement(&[("a", Milestone::M0, LOCKED)])),
    );
    assert!(
        refusals(&committed(), &inv).is_empty(),
        "ceiling M0, an M0 row without adapter"
    );
}

#[test]
fn placement_below_ceiling_locked_refused() {
    let (file, read) = at_m1();
    let inv = with_verbs(
        &[("a", Milestone::M0)],
        Some(placement(&[("a", Milestone::M0, LOCKED)])),
    );
    let r = evaluate(&file, &inv, &read).refusals;
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(
        r[0].to_string()
            .starts_with("FFOREST-REF-523 NotOnAllowlist: ")
    );
    assert!(
        r[0].message
            .contains("verb `a` (M0, ceiling M1) built [\"locked-name\"]: below the ceiling")
    );
}

#[test]
fn placement_reads_only_name_and_milestone() {
    let plain = "[[verb]]\nname = \"a\"\nmilestone = \"M0\"\n";
    let rich = "[[verb]]\nname = \"a\"\naliases = [\"b\"]\ncluster = \"ledger\"\nmilestone = \"M0\"\nkind = \"read\"\nworlds = []\ncaveats = [\"x\"]\n";
    assert_eq!(
        read_verbs(plain.as_bytes()).unwrap(),
        read_verbs(rich.as_bytes()).unwrap()
    );
    for text in [plain, rich] {
        let mut inv = with_verbs(&[], Some(placement(&[("a", Milestone::M0, FULL)])));
        inv.verbs = read_verbs(text.as_bytes()).unwrap();
        assert!(refusals(&committed(), &inv).is_empty());
    }
}

// ------------------------------------------------------------------------------------------------ WIP alarm

const T: i64 = 1_000_000_000; // 2001-09-09: far from any wall clock the tests run under

fn at_m2() -> (AllowFile, impl Fn(&str) -> Option<Vec<u8>>) {
    let mut file = committed();
    file.active = Milestone::M2;
    row_mut(&mut file, Milestone::M2).approval = Some(Approval {
        path: "docs/adr/m2.md".to_owned(),
        sha256: sha256::digest(b"m2\n"),
    });
    (file, |p: &str| {
        (p == "docs/adr/m2.md").then(|| b"m2\n".to_vec())
    })
}

/// The clean inventory at M2 with `touched` crates last touched one day before the head commit, the rest 30 days.
fn wip_inventory(touched: &[&str]) -> Inventory {
    let mut inv = clean_inventory();
    inv.head_time = Some(T);
    for p in &inv.packages {
        let age = if touched.contains(&p.name.as_str()) {
            DAY
        } else {
            30 * DAY
        };
        inv.commit_times.insert(p.dir.clone(), vec![T - age]);
    }
    inv
}

const NINE: [&str; 9] = [
    "fforest-claim",
    "fforest-cli",
    "fforest-core",
    "fforest-growth",
    "fforest-gym",
    "fforest-landbase",
    "fforest-ledger",
    "fforest-market",
    "fforest-geo",
];

#[test]
fn wip_ninth_active_warns_exit0() {
    let (file, read) = at_m2();
    let out = evaluate(&file, &wip_inventory(&NINE), &read);
    assert!(
        out.refusals.is_empty(),
        "the alarm never blocks: {:?}",
        out.refusals
    );
    assert_eq!(out.active_crates.len(), 9);
    assert_eq!(out.warnings.len(), 1);
    assert!(
        out.warnings[0]
            .starts_with("WIP alarm: 9 active crates > 8 in the 14 days before the checked commit")
    );
    for n in NINE {
        assert!(out.warnings[0].contains(n), "{n}");
    }
    let out = evaluate(&file, &wip_inventory(&NINE[..8]), &read);
    assert!(out.warnings.is_empty(), "eight is not above the cap");
    // Before the alarm's milestone nothing is counted.
    let out = evaluate(&committed(), &wip_inventory(&NINE), &none);
    assert!(out.warnings.is_empty() && out.active_crates.is_empty());
}

#[test]
fn wip_implemented_crate_not_counted() {
    let (mut file, read) = at_m2();
    file.implemented = s(&["fforest-core"]);
    let out = evaluate(&file, &wip_inventory(&NINE), &read);
    assert_eq!(out.active_crates.len(), 8);
    assert!(!out.active_crates.contains(&"fforest-core".to_owned()));
    assert!(out.warnings.is_empty());
}

#[test]
fn wip_experimental_not_counted() {
    let (file, read) = at_m2();
    let mut inv = wip_inventory(&NINE[..8]);
    let slice = pkg(ClosureId::Experimental, "fforest-slice", &[]);
    inv.commit_times.insert(slice.dir.clone(), vec![T]);
    inv.packages.push(slice);
    let out = evaluate(&file, &inv, &read);
    assert_eq!(out.active_crates.len(), 8);
    assert!(out.warnings.is_empty());
}

fn git(root: &Path, args: &[&str], when: i64) {
    let date = format!("@{when} +0000");
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .env("GIT_COMMITTER_DATE", &date)
        .env("GIT_AUTHOR_DATE", &date)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn wip_window_from_commit_time() {
    let (mut file, _) = at_m2();
    file.alarm.max_active = 0; // warn on any active crate, so the warning shows exactly what was counted
    let root = tree(
        "window",
        &["fforest-claim", "fforest-core", "xtask"],
        &[],
        &[("xtask", "xtask")],
        &file,
    );
    write(&root, "docs/adr/m2.md", "m2\n");
    git(&root, &["init", "-q"], T - 30 * DAY);
    git(&root, &["add", "-A"], T - 30 * DAY);
    git(&root, &["commit", "-q", "-m", "init"], T - 30 * DAY);
    write(&root, "crates/fforest-core/src/lib.rs", "// 15 days\n");
    git(&root, &["commit", "-q", "-am", "core"], T - 15 * DAY);
    write(&root, "crates/fforest-claim/src/lib.rs", "// 13 days\n");
    git(&root, &["commit", "-q", "-am", "claim"], T - 13 * DAY);
    write(&root, "README", "head\n");
    git(&root, &["add", "-A"], T);
    git(&root, &["commit", "-q", "-m", "head"], T);
    let out = check(&root).unwrap();
    assert!(out.refusals.is_empty(), "{:?}", out.refusals);
    assert_eq!(
        out.active_crates,
        s(&["fforest-claim"]),
        "13 days counts, 15 does not, whatever the wall clock"
    );
    assert_eq!(out.warnings.len(), 1);
}

// ------------------------------------------------------------------------------------------------ property

#[test]
fn property_unlisted_name_flips_and_restores() {
    let file = committed();
    let base = clean_inventory();
    assert!(refusals(&file, &base).is_empty());
    let row = file.row(Milestone::M0).unwrap();
    let listed: BTreeSet<&str> = row.crates.values().flatten().map(String::as_str).collect();
    let all_later: BTreeSet<&str> = file
        .rows
        .iter()
        .flat_map(|r| r.crates.values().flatten())
        .map(String::as_str)
        .collect();
    let mut tried = 0;
    for name in all_later
        .difference(&listed)
        .copied()
        .chain(["fforest-zzz", "fforest-aaa"])
    {
        for closure in ClosureId::ALL
            .iter()
            .copied()
            .filter(|c| c.root().is_some())
        {
            let mut inv = base.clone();
            inv.packages.push(pkg(closure, name, &[]));
            assert!(!refusals(&file, &inv).is_empty(), "{name} in {closure}");
            inv.packages.pop();
            assert!(refusals(&file, &inv).is_empty());
            tried += 1;
        }
    }
    assert!(tried > 40, "{tried}");
    // Moving an experimental member never changes the main count.
    let (m1, read) = at_m1();
    let mut inv = clean_inventory();
    let before = evaluate(&m1, &inv, &read).main.len();
    inv.packages
        .push(pkg(ClosureId::Experimental, "fforest-slice", &[]));
    assert_eq!(evaluate(&m1, &inv, &read).main.len(), before);
}

// ------------------------------------------------------------------------------------------------ scope status and CLI

#[test]
fn scope_status_reports_the_active_row() {
    let st = scope_status(&repo()).unwrap();
    assert_eq!(
        (st.milestone, st.verb_milestone_ceiling, st.cap),
        (Milestone::M0, Milestone::M0, Some(12))
    );
    assert_eq!((st.main.len(), st.ingest.len()), (11, 2));
    assert_eq!(
        st.next_unlock,
        Some((Milestone::M1, false)),
        "M1 awaits its ratified ADR"
    );
    assert!(
        st.gates.contains(&"GATE-SCOPE-01".to_owned()),
        "{:?}",
        st.gates
    );
    assert!(st.loc.get("xtask").copied().unwrap_or(0) > 1000);
    assert!(st.refusals.is_empty());
}

#[test]
fn xtask_has_no_forestry_dependency() {
    let manifest =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    assert!(
        !manifest.contains("fforest-"),
        "xtask links no forestry crate (B3D-WP-00-10)"
    );
}

// ------------------------------------------------------------------------------------------------ GATE-SCOPE-01 (BD-023)

/// A control run in-process: the check over the scratch root, printed exactly as `check-allowlist` prints it (the
/// allowlist fixtures carry no extra `args`).
fn in_process(scratch: &Path, args: &[String]) -> Result<controls::Output, String> {
    assert!(args.is_empty(), "{args:?}");
    let (code, out, err) = report(&check(scratch));
    Ok(controls::Output {
        exit: i32::from(code),
        stdout: out.into_bytes(),
        stderr: err.into_bytes(),
    })
}

fn no_controls(_: &Path, _: &[String]) -> Result<controls::Output, String> {
    panic!("no control runs without fixtures")
}

fn measured(doc: &MeasureDoc, name: &str) -> (String, bool) {
    doc.results
        .iter()
        .find(|r| r.0 == name)
        .map(|r| (r.1.clone(), r.2))
        .unwrap_or_else(|| panic!("no result {name}: {:?}", doc.results))
}

fn owned3(items: &[(&str, &str, bool)]) -> Vec<(String, String, bool)> {
    items
        .iter()
        .map(|(a, b, c)| ((*a).to_owned(), (*b).to_owned(), *c))
        .collect()
}

#[test]
fn gate_measure_clean_m0_counts() {
    let clean = owned3(&[
        ("members_outside", "0", true),
        ("crate_dirs_outside", "0", true),
        ("bins_outside", "0", true),
        ("verbs_outside", "0", true),
        ("main_crates", "11", true),
        ("xtask_kind", "Tooling", true),
    ]);
    let thresholds = vec![
        ("outside_allowlist".to_owned(), "0".to_owned()),
        ("max_main_crates".to_owned(), "12".to_owned()),
    ];
    let fixture = gate_measure(&clean_tree("measure-clean"), "M0", &[], &no_controls).unwrap();
    let real = gate_measure(&repo(), "M0", &[], &no_controls).unwrap();
    for doc in [&fixture, &real] {
        assert_eq!(doc.results, clean);
        assert_eq!(doc.thresholds, thresholds);
        assert!(doc.controls.is_empty());
        assert_eq!((doc.n, doc.n_eff, doc.synthetic), (1, None, false));
        assert_eq!(
            gates::base_verdict(0, &doc.controls, &doc.results),
            gates::Verdict::Pass
        );
    }
    assert_eq!(
        fixture.inputs,
        s(&[
            "Cargo.toml",
            "ingest/Cargo.toml",
            "registries/allowlist.toml"
        ])
    );
    for input in [
        "Cargo.toml",
        "ingest/Cargo.toml",
        ALLOWLIST_TOML,
        VERBS_TOML,
    ] {
        assert!(real.inputs.contains(&input.to_owned()), "{:?}", real.inputs);
    }
    let mut sorted = real.inputs.clone();
    sorted.sort();
    assert_eq!(sorted, real.inputs);

    // The counts measure the tree: an unlisted member and an unlisted bin each count one, unmet.
    let mut main: Vec<&str> = M01_MAIN.to_vec();
    main.push("fforest-carbon");
    let root = tree(
        "measure-outside",
        &main,
        &["fforest-geo", "fforest-ingest"],
        &[("xtask", "xtask"), ("fforest-core", "fforest-extra")],
        &committed(),
    );
    let doc = gate_measure(&root, "M0", &[], &no_controls).unwrap();
    assert_eq!(measured(&doc, "members_outside"), ("1".to_owned(), false));
    assert_eq!(measured(&doc, "bins_outside"), ("1".to_owned(), false));
    assert_eq!(measured(&doc, "crate_dirs_outside"), ("0".to_owned(), true));
    assert_eq!(measured(&doc, "main_crates"), ("12".to_owned(), true));
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &doc.results),
        gates::Verdict::Fail
    );
}

#[test]
fn gate_measure_controls_in_order() {
    let doc = gate_measure(&repo(), "M0", &GATE_CONTROLS, &in_process).unwrap();
    let got: Vec<(&str, i64, Option<i64>, i64)> = doc
        .controls
        .iter()
        .map(|c| (c.fixture.as_str(), c.expected, c.observed, c.exit))
        .collect();
    let want: Vec<(&str, i64, Option<i64>, i64)> = GATE_CONTROLS
        .iter()
        .map(|f| (*f, 523, Some(523), 8))
        .collect();
    assert_eq!(got, want);
    assert_eq!(
        GATE_CONTROLS,
        [
            "early-carbon",
            "m3-verb-handler",
            "unlisted-bin",
            "github-workflows",
            "early-authd"
        ]
    );
    let digests: BTreeSet<[u8; 32]> = doc.controls.iter().map(|c| c.digest).collect();
    assert_eq!(digests.len(), 5, "each control's output differs");
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &doc.results),
        gates::Verdict::Pass
    );
    // Metamorphic: a second run of a control over the same tree observes the same output, digest included.
    let again = gate_measure(&repo(), "M0", &["early-carbon"], &in_process).unwrap();
    assert_eq!(again.controls, doc.controls[..1]);
    assert_eq!(again.results, doc.results);
    // A fixture that is not a check-allowlist 523 fixture is refused, not recorded.
    let err = gate_measure(&repo(), "M0", &["runtime-import-in-growth"], &in_process).unwrap_err();
    assert!(
        err.message.contains("not a check-allowlist control"),
        "{err}"
    );
    let err = gate_measure(&repo(), "M0", &["no-such-fixture"], &in_process).unwrap_err();
    assert!(err.message.contains("no such planted fixture"), "{err}");
}

#[test]
fn gate_measure_control_wrong_code_lowers_verdict() {
    let wrong = |_: &Path, _: &[String]| -> Result<controls::Output, String> {
        Ok(controls::Output {
            exit: 8,
            stdout: Vec::new(),
            stderr: b"FFOREST-REF-525 Fixture: crate directory `crates/fforest-carbon`\n".to_vec(),
        })
    };
    let doc = gate_measure(&repo(), "M0", &["early-carbon"], &wrong).unwrap();
    assert_eq!(
        (doc.controls[0].expected, doc.controls[0].observed),
        (523, Some(525))
    );
    assert!(doc.results.iter().all(|r| r.2), "{:?}", doc.results);
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &doc.results),
        gates::Verdict::Fail
    );
    assert!(
        gates::lower_verdict(
            gates::Verdict::Fail,
            Some(gates::Verdict::Pass),
            &gates::GateRun::new(Milestone::M0, "repo"),
            false
        )
        .is_err(),
        "the document cannot raise a Fail"
    );
    // A run that refuses nothing, or refuses only something other than the planted item, observes null.
    let needle = Some("fforest-carbon");
    assert_eq!(controls::observed("", needle, 0), None);
    assert_eq!(
        controls::observed(
            "FFOREST-REF-523 NotOnAllowlist: crate directory `crates/fforest-carbon` package\n",
            needle,
            0
        ),
        None
    );
    assert_eq!(
        controls::observed(
            "FFOREST-REF-523 NotOnAllowlist: `.github/workflows/ci.yml`\n",
            needle,
            8
        ),
        None
    );
    assert_eq!(
        controls::observed(
            "x\nFFOREST-REF-523 NotOnAllowlist: crate directory `crates/fforest-carbon`\n",
            needle,
            8
        ),
        Some(523)
    );
    assert_eq!(
        controls::observed("FFOREST-REF-527 Subset: bad\n", None, 8),
        Some(527)
    );
}

#[test]
fn gate_measure_doc_is_p8_canonical() {
    let mut doc = gate_measure(&clean_tree("measure-p8"), "M0", &[], &no_controls).unwrap();
    doc.controls = vec![
        gates::Control {
            fixture: "early-carbon".to_owned(),
            expected: 523,
            observed: Some(523),
            exit: 8,
            digest: [7; 32],
        },
        gates::Control {
            fixture: "unlisted-bin".to_owned(),
            expected: 523,
            observed: None,
            exit: 0,
            digest: [9; 32],
        },
    ];
    let bytes = gates::encode_measure_doc(&doc);
    let value = p8::decode(&bytes).unwrap();
    assert_eq!(p8::encode(&value).unwrap(), bytes, "canonical P-8");
    let keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "controls",
            "inputs",
            "n",
            "n_eff",
            "results",
            "synthetic",
            "thresholds"
        ]
    );
    assert_eq!(gates::parse_measure_doc(&bytes).unwrap(), doc);
    let text = String::from_utf8(bytes).unwrap();
    assert!(
        text.contains("[\"early-carbon\",523,523,8,\"0707"),
        "{text}"
    );
    assert!(
        text.contains("[\"unlisted-bin\",523,null,0,\"0909"),
        "{text}"
    );
    assert!(
        text.contains(
            "\"thresholds\":[[\"outside_allowlist\",\"0\"],[\"max_main_crates\",\"12\"]]"
        ),
        "{text}"
    );
    // The summary line names no path and no refusal code.
    let line = controls::summary("check-allowlist", &doc);
    assert!(
        !line.contains("FFOREST-REF-") && !line.contains('/'),
        "{line}"
    );
    assert!(
        line.contains("early-carbon observed 523 (expected 523) exit 8"),
        "{line}"
    );
}

#[test]
fn gate_measure_uses_active_row() {
    let (mut file, _) = at_m1();
    let m1 = row_mut(&mut file, Milestone::M1);
    m1.crates
        .get_mut(&ClosureId::Main)
        .unwrap()
        .retain(|c| c != "fforest-verify");
    m1.kinds.remove("fforest-verify");
    m1.max_main_crates = Some(11);
    let root = tree(
        "measure-m1",
        &M01_MAIN,
        &["fforest-geo", "fforest-ingest"],
        &[("xtask", "xtask")],
        &file,
    );
    fs::create_dir_all(root.join("docs/adr")).unwrap();
    fs::write(root.join("docs/adr/m1.md"), M1_ADR).unwrap();
    let m0 = gate_measure(&root, "M0", &[], &no_controls).unwrap();
    let m1 = gate_measure(&root, "M1", &[], &no_controls).unwrap();
    assert_eq!(measured(&m0, "members_outside"), ("0".to_owned(), true));
    assert_eq!(
        m0.thresholds[1],
        ("max_main_crates".to_owned(), "12".to_owned())
    );
    assert_eq!(measured(&m1, "members_outside"), ("1".to_owned(), false));
    assert_eq!(
        m1.thresholds[1],
        ("max_main_crates".to_owned(), "11".to_owned())
    );
    assert_eq!(measured(&m1, "main_crates"), ("11".to_owned(), true));
    assert!(gate_measure(&root, "M9", &[], &no_controls).is_err());
}

// ------------------------------------------------------------------------------------------------ INV-LB-5 (BD-124, B3D-WP-04-32)

#[test]
fn inv_lb5_main_crate_with_geo_dep_refuses_523() {
    let mut main = M01_MAIN.to_vec();
    main.push("fforest-geo");
    let root = tree(
        "inv-lb5-geo-in-main",
        &main,
        &["fforest-geo", "fforest-ingest"],
        &[("xtask", "xtask")],
        &committed(),
    );
    let outcome = check(&root).expect("allowlist check yields Outcome");
    assert!(
        outcome.refusals.iter().any(|r| r.code == Some(REFUSAL_CODE)),
        "expected FFOREST-REF-523, got {:?}",
        outcome.refusals
    );
    let (code, _, err) = report(&Ok(outcome));
    assert_eq!(code, EXIT_CODE);
    assert!(err.contains("FFOREST-REF-523"), "stderr={err}");
    assert!(err.contains("fforest-geo"), "stderr={err}");
}

#[test]
fn inv_lb5_main_crate_with_tiff_refuses_523() {
    let mut main = M01_MAIN.to_vec();
    main.push("tiff");
    let root = tree(
        "inv-lb5-tiff-in-main",
        &main,
        &["fforest-geo", "fforest-ingest"],
        &[("xtask", "xtask")],
        &committed(),
    );
    let outcome = check(&root).expect("allowlist check yields Outcome");
    assert!(
        outcome.refusals.iter().any(|r| r.code == Some(REFUSAL_CODE)),
        "expected FFOREST-REF-523, got {:?}",
        outcome.refusals
    );
    let (code, _, err) = report(&Ok(outcome));
    assert_eq!(code, EXIT_CODE);
    assert!(err.contains("FFOREST-REF-523"), "stderr={err}");
    assert!(err.contains("tiff"), "stderr={err}");
}

#[test]
fn check_allowlist_prints_main_crates() {
    let res = check(&repo());
    let outcome = res.as_ref().expect("repo allowlist check ok");
    assert!(outcome.refusals.is_empty(), "refusals={:?}", outcome.refusals);
    let banned = ["fforest-geo", "fforest-ingest", "tiff", "geo", "gdal", "proj", "shapefile", "las"];
    for b in banned {
        assert!(
            !outcome.main.iter().any(|c| c == b),
            "forbidden geometry crate `{b}` found in main: {:?}",
            outcome.main
        );
    }
    assert!(outcome.ingest.iter().any(|c| c == "fforest-geo"));
    assert!(outcome.ingest.iter().any(|c| c == "fforest-ingest"));
    let (code, out, _) = report(&res);
    assert_eq!(code, 0);
    let main_line = out
        .lines()
        .find(|l| l.starts_with("main: "))
        .expect("report prints main crate list");
    assert!(main_line.contains("fforest-landbase"), "main_line={main_line}");
    for b in ["fforest-geo", "fforest-ingest", "tiff", "gdal", "proj", "shapefile"] {
        assert!(!main_line.contains(b), "unexpected `{b}` in {main_line}");
    }
}
