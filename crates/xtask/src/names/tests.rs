use super::*;
use crate::allowlist::ClosureId;
use crate::gates::Milestone;
use std::sync::atomic::{AtomicU32, Ordering};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn file() -> AllowFile {
    let bytes = fs::read(repo().join(allowlist::ALLOWLIST_TOML)).unwrap();
    allowlist::parse_allowlist("t", &bytes).unwrap()
}

fn row(m: Milestone) -> MilestoneAllowlist {
    file().row(m).unwrap().clone()
}

fn pkg(closure: ClosureId, name: &str, dir: &str, bins: &[&str]) -> Package {
    Package {
        closure,
        name: name.to_owned(),
        dir: dir.to_owned(),
        bins: bins.iter().map(|b| (*b).to_owned()).collect(),
    }
}

/// The M0 tree's packages as the allowlist lists them, with the M0 bins on their crates.
fn m0_packages() -> Vec<Package> {
    let r = row(Milestone::M0);
    let mut out = Vec::new();
    for (closure, names) in &r.crates {
        for n in names {
            let dir = match closure.root().unwrap() {
                "" => n.clone(),
                root => format!("{root}/{n}"),
            };
            let bins: Vec<&str> = r
                .bins
                .iter()
                .filter(|(c, _)| c == n)
                .map(|(_, b)| b.as_str())
                .collect();
            out.push(pkg(*closure, n, &dir, &bins));
        }
    }
    out
}

fn none(_: &str) -> Option<String> {
    None
}

fn rules(r: &MilestoneAllowlist, packages: &[Package]) -> Vec<String> {
    package_rules(r, packages, &none)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Exactly one 523 line containing every needle.
fn one_523(lines: &[String], needles: &[&str]) {
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("FFOREST-REF-523 NotOnAllowlist: "),
        "{}",
        lines[0]
    );
    for n in needles {
        assert!(lines[0].contains(n), "{n} not in {}", lines[0]);
    }
}

#[test]
fn m0_packages_pass() {
    assert_eq!(
        rules(&row(Milestone::M0), &m0_packages()),
        Vec::<String>::new()
    );
}

#[test]
fn planted_ffor_crate_fails() {
    let name = format!("{OLD_CRATE_PREFIX}growth");
    let mut p = m0_packages();
    p.push(pkg(ClosureId::Main, &name, &name, &[]));
    let manifest = format!("[package]\nname = \"{name}\"\n");
    let read = |f: &str| (f == format!("{name}/Cargo.toml")).then(|| manifest.clone());
    let r: Vec<String> = package_rules(&row(Milestone::M0), &p, &read)
        .iter()
        .map(ToString::to_string)
        .collect();
    one_523(
        &r,
        &[
            &format!("{name}/Cargo.toml:2: package `{name}`"),
            "lacks the `fforest-` prefix",
        ],
    );
    let e = &package_rules(&row(Milestone::M0), &p, &none)[0];
    assert_eq!((e.code, e.exit()), (Some(523), 8));
}

#[test]
fn planted_ffor_ref_fails() {
    let code = format!("{OLD_REFUSAL_PREFIX}601");
    let text = format!("//! x\nconst C: &str = \"{code}\";\n");
    let r: Vec<String> = string_hits("crates/fforest-core/src/lib.rs", &text)
        .iter()
        .map(ToString::to_string)
        .collect();
    one_523(
        &r,
        &[&format!(
            "crates/fforest-core/src/lib.rs:2: retired name `{code}`"
        )],
    );
    // `fforest-` and `FFOREST-REF-` contain neither pattern.
    assert!(string_hits("a.rs", "fforest-core FFOREST-REF-523 fforest_x FFOREST_X").is_empty());
}

#[test]
fn xtask_tooling_passes() {
    let r = row(Milestone::M0);
    assert_eq!(r.kinds.get("xtask"), Some(&ArtifactKind::Tooling));
    assert_eq!(
        rules(&r, &[pkg(ClosureId::Main, "xtask", "xtask", &["xtask"])]),
        Vec::<String>::new()
    );
}

#[test]
fn m2_worker_bin_passes_at_m2_only() {
    let worker = [pkg(
        ClosureId::WorkerFsim,
        "fforest-fsim-worker",
        "worker-fsim/fforest-fsim-worker",
        &["fforest-fsim-worker"],
    )];
    assert_eq!(rules(&row(Milestone::M2), &worker), Vec::<String>::new());
    for m in [Milestone::M0, Milestone::M1] {
        one_523(
            &rules(&row(m), &worker),
            &[
                "bin `fforest-fsim-worker` of `fforest-fsim-worker`",
                &format!("not allowlisted at {m}"),
            ],
        );
    }
}

#[test]
fn unlisted_bin_fails() {
    let mut p = m0_packages();
    p.iter_mut()
        .find(|x| x.name == "fforest-cli")
        .unwrap()
        .bins
        .push("fforest-tool".to_owned());
    one_523(
        &rules(&row(Milestone::M0), &p),
        &[
            "bin `fforest-tool` of `fforest-cli`",
            "not allowlisted at M0",
        ],
    );
}

#[test]
fn tooling_other_than_xtask_fails() {
    let mut r = row(Milestone::M0);
    r.kinds.insert("xtask2".to_owned(), ArtifactKind::Tooling);
    one_523(
        &rules(&r, &[pkg(ClosureId::Main, "xtask2", "xtask2", &[])]),
        &[
            "Tooling package `xtask2`",
            "the only Tooling package is `xtask`",
        ],
    );
    // A Tooling bin other than `xtask`, even one the row lists.
    r.bins.push(("xtask".to_owned(), "xtask-helper".to_owned()));
    one_523(
        &rules(
            &r,
            &[pkg(
                ClosureId::Main,
                "xtask",
                "xtask",
                &["xtask", "xtask-helper"],
            )],
        ),
        &["bin `xtask-helper` of Tooling package `xtask`"],
    );
}

#[test]
fn product_without_prefix_fails() {
    let mut r = row(Milestone::M0);
    r.kinds
        .insert("forestry-core".to_owned(), ArtifactKind::Product);
    one_523(
        &rules(
            &r,
            &[pkg(ClosureId::Main, "forestry-core", "forestry-core", &[])],
        ),
        &["package `forestry-core` (kind Product) lacks the `fforest-` prefix"],
    );
    // Worker and Research too.
    for k in [ArtifactKind::Worker, ArtifactKind::Research] {
        r.kinds.insert("forestry-core".to_owned(), k);
        assert_eq!(
            rules(
                &r,
                &[pkg(ClosureId::Main, "forestry-core", "forestry-core", &[])]
            )
            .len(),
            1
        );
    }
}

#[test]
fn fforestd_reserved_fails() {
    for m in Milestone::ALL {
        let Some(r) = file().row(*m).cloned() else {
            continue;
        };
        let p = [pkg(
            ClosureId::Main,
            "fforest-cli",
            "fforest-cli",
            &["fforestd"],
        )];
        one_523(
            &rules(&r, &p),
            &["bin `fforestd` of `fforest-cli` is reserved until an amendment admits it"],
        );
    }
}

#[test]
fn adr_quotes_rejected_name() {
    let adr = "docs/adr/ADR-NAME-01.md";
    let text = fs::read_to_string(repo().join(adr)).unwrap();
    assert!(
        text.contains(OLD_CRATE_PREFIX),
        "the ADR quotes the rejected prefix"
    );
    assert!(!in_scan_set(adr));
    let (scanned, hits) = scan(&repo(), &[adr.to_owned()]);
    assert!(scanned.is_empty() && hits.is_empty());
}

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn temp_repo(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir =
        std::env::temp_dir().join(format!("ffnames-{tag}-{}-{nanos}-{n}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q"]);
    dir
}

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

#[test]
fn scan_set_is_tracked_shipped_files() {
    let planted = format!("x {OLD_CRATE_PREFIX}growth y\n");
    let root = temp_repo("scanset");
    for f in [
        "planning/x.md",
        "docs/notes.md",
        "docs/adr/x.rs",
        "tests/planted/p.rs",
        "README.md",
    ] {
        put(&root, f, &planted);
    }
    git(&root, &["add", "-A"]);
    put(&root, "src/scratch.rs", &planted); // untracked
    let (scanned, hits) = scan(&root, &tracked_files(&root).unwrap());
    assert!(scanned.is_empty(), "{scanned:?}");
    assert!(hits.is_empty());
    for f in [
        "crates/fforest-core/src/lib.rs",
        "crates/fforest-core/Cargo.toml",
        "registries/x.toml",
        "docs/templates/CONTRACT.md",
        "crates/fforest-core/CONTRACT.md",
        ".cargo/config.toml",
    ] {
        put(&root, f, &format!("ok\n{planted}"));
        git(&root, &["add", f]);
        let (scanned, hits) = scan(&root, &tracked_files(&root).unwrap());
        assert!(
            scanned.contains(&f.to_owned()),
            "{f} not scanned: {scanned:?}"
        );
        let lines: Vec<String> = hits.iter().map(ToString::to_string).collect();
        one_523(
            &lines,
            &[&format!("{f}:2: retired name `{OLD_CRATE_PREFIX}growth`")],
        );
        git(&root, &["rm", "-q", "--cached", f]);
    }
    // A nested registries directory is outside `registries/*.toml`.
    assert!(!in_scan_set("registries/sub/x.toml"));
    assert!(in_scan_set("ingest/.cargo/config.toml"));
}

#[test]
fn string_arm_refuses_523() {
    let hits = string_hits(
        "registries/x.toml",
        &format!("a = \"{OLD_REFUSAL_PREFIX}700\"\n"),
    );
    assert_eq!(hits.len(), 1);
    assert_eq!((hits[0].code, hits[0].exit()), (Some(523), 8));
    // Two hits on one line are two refusals, in column order.
    let two = string_hits(
        "a.rs",
        &format!("{OLD_REFUSAL_PREFIX}1 {OLD_CRATE_PREFIX}x"),
    );
    let t: Vec<String> = two.iter().map(ToString::to_string).collect();
    assert_eq!(t.len(), 2);
    assert!(
        t[0].contains(&format!("`{OLD_REFUSAL_PREFIX}1`"))
            && t[1].contains(&format!("`{OLD_CRATE_PREFIX}x`"))
    );
}

/// The files of the scan set under `dir`, walked (rch workers carry no `.git`); hidden directories and `target`
/// skipped.
fn walk(root: &Path, rel: &str, out: &mut Vec<String>) {
    for e in fs::read_dir(root.join(rel)).unwrap().map(Result::unwrap) {
        let name = e.file_name().to_string_lossy().into_owned();
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if e.file_type().unwrap().is_dir() {
            if (!name.starts_with('.') || name == ".cargo") && name != "target" {
                walk(root, &child, out);
            }
        } else {
            out.push(child);
        }
    }
}

#[test]
fn own_source_passes_scan() {
    let mut files = Vec::new();
    walk(&repo(), "crates/xtask", &mut files);
    assert!(files.iter().any(|f| f == "crates/xtask/src/names.rs"));
    let (scanned, hits) = scan(&repo(), &files);
    assert!(scanned.len() > 20, "{}", scanned.len());
    assert!(hits.is_empty(), "{hits:?}");
    // And the whole tree's scan-set files.
    let mut all = Vec::new();
    walk(&repo(), "", &mut all);
    let (_, hits) = scan(&repo(), &all);
    assert!(hits.is_empty(), "{hits:?}");
}

#[test]
fn m0_ingest_bin_passes() {
    let ingest = pkg(
        ClosureId::Ingest,
        "fforest-ingest",
        "ingest/crates/fforest-ingest",
        &["fforest-ingest"],
    );
    assert_eq!(rules(&row(Milestone::M0), &[ingest]), Vec::<String>::new());
    // The same package and bin placed in the main closure.
    let main = pkg(
        ClosureId::Main,
        "fforest-ingest",
        "crates/fforest-ingest",
        &["fforest-ingest"],
    );
    one_523(
        &rules(&row(Milestone::M0), &[main]),
        &[
            "bin `fforest-ingest` of `fforest-ingest` is allowlisted for the Ingest closure, but the package sits in the Main",
        ],
    );
    // The same bin name on a main-closure crate.
    let cli = pkg(
        ClosureId::Main,
        "fforest-cli",
        "fforest-cli",
        &["fforest", "fforest-ingest"],
    );
    one_523(
        &rules(&row(Milestone::M0), &[cli]),
        &[
            "bin `fforest-ingest` of `fforest-cli`",
            "not allowlisted at M0",
        ],
    );
}

/// For any package name, the shape rule passes iff (kind Tooling and name `xtask`) or (kind not Tooling and the
/// name starts with `fforest-`). 3,000 xorshift names over an alphabet that reaches both forms.
#[test]
fn property_name_shape() {
    const PARTS: [&str; 10] = [
        "fforest-", "xtask", "ff", "or-", "-", "core", "a", "x", "fforest", "_",
    ];
    let base = row(Milestone::M0);
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for i in 0..3000 {
        let mut name = String::new();
        for _ in 0..(next() % 4 + 1) {
            name.push_str(PARTS[(next() % PARTS.len() as u64) as usize]);
        }
        if i % 7 == 0 {
            name = "xtask".to_owned();
        }
        let kind = [
            ArtifactKind::Tooling,
            ArtifactKind::Product,
            ArtifactKind::Worker,
            ArtifactKind::Research,
        ][(next() % 4) as usize];
        let mut r = base.clone();
        r.kinds.insert(name.clone(), kind);
        let pass = rules(&r, &[pkg(ClosureId::Main, &name, &name, &[])]).is_empty();
        let want = if kind == ArtifactKind::Tooling {
            name == "xtask"
        } else {
            name.starts_with("fforest-")
        };
        assert_eq!(pass, want, "{name} {kind}");
    }
}
