use super::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static N: AtomicU64 = AtomicU64::new(0);

/// A fresh directory under the OS temp dir (left for the OS to clear; tests delete nothing).
fn tmp() -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "fforest-bd012-features-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&d).expect("temp dir");
    d
}

fn package(root: &Path, name: &str, files: &[(&str, &str)]) -> (String, PathBuf) {
    let dir = root.join("crates").join(name);
    for (rel, text) in files {
        let p = dir.join(rel);
        fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
        fs::write(&p, text).expect("write");
    }
    fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname = \"{name}\"\n"),
    )
    .expect("manifest");
    (name.to_owned(), dir)
}

#[test]
fn feature_in_growth_refuses_517() {
    let root = tmp();
    let pkgs = [package(
        &root,
        "fforest-growth",
        &[(
            "src/lib.rs",
            "//! growth\n#![feature(portable_simd)]\npub fn f() {}\n",
        )],
    )];
    let (files, hits) = scan(&root, &pkgs);
    assert_eq!(files, 1);
    assert_eq!(
        hits,
        vec![Hit {
            file: "crates/fforest-growth/src/lib.rs".into(),
            line: 2,
            text: "#![feature(portable_simd)]".into()
        }]
    );
    assert!(hits[0].to_string().starts_with(
        "FFOREST-REF-517 FeatureGateInForestry: crates/fforest-growth/src/lib.rs:2: "
    ));
}

#[test]
fn cfg_attr_feature_refuses_517() {
    let src = "#![cfg_attr(all(test, feature = \"nightly\"), feature(test))]\n#![cfg_attr(feature = \"x\", allow(dead_code))]\n";
    assert_eq!(
        feature_lines(src),
        vec![(
            1,
            "#![cfg_attr(all(test, feature = \"nightly\"), feature(test))]".to_owned()
        )]
    );
    assert_eq!(
        feature_lines("#!\n[feature(a, b)]\n").len(),
        1,
        "whitespace between `#!` and `[`"
    );
}

#[test]
fn feature_in_comment_ignored() {
    let src = "// #![feature(x)]\n/* #![feature(y)] /* nested #![feature(z)] */ still comment #![feature(w)] */\n\
               /// doc: #![feature(v)]\nfn f() {}\n";
    assert!(feature_lines(src).is_empty(), "{:?}", feature_lines(src));
}

#[test]
fn feature_in_string_ignored() {
    let src = "const A: &str = \"#![feature(x)]\";\nconst B: &str = r#\"#![feature(y)] \"quoted\" \"#;\n\
               const C: &[u8] = b\"#![feature(z)]\";\nconst D: char = '\"';\nfn g<'a>(x: &'a str) -> &'a str { x }\n\
               #![doc = \"feature(q)\"]\n";
    assert!(feature_lines(src).is_empty(), "{:?}", feature_lines(src));
    // Code after a char literal holding a quote still counts.
    assert_eq!(
        feature_lines("const Q: char = '\"';\n#![feature(after_char)]\n").len(),
        1
    );
}

#[test]
fn outer_attributes_and_cfg_predicates_do_not_count() {
    assert!(feature_lines("#[cfg(feature = \"x\")]\nfn a() {}\n#[cfg_attr(feature = \"y\", derive(Debug))]\nstruct S;\n").is_empty());
    assert!(feature_lines("#![cfg_attr(docsrs, doc(cfg(feature = \"z\")))]\n").is_empty());
}

#[test]
fn feature_in_xtask_refuses_517() {
    let root = tmp();
    let pkgs = [
        package(
            &root,
            "xtask",
            &[("src/main.rs", "#![feature(let_chains)]\nfn main() {}\n")],
        ),
        package(
            &root,
            "not-forestry",
            &[("src/lib.rs", "#![feature(never_type)]\n")],
        ),
    ];
    let (_, hits) = scan(&root, &pkgs);
    assert_eq!(
        hits.len(),
        1,
        "xtask is a forestry crate; a non-forestry package is not scanned: {hits:?}"
    );
    assert_eq!(hits[0].file, "crates/xtask/src/main.rs");
}

#[test]
fn fixtures_targets_and_nested_packages_are_not_crate_code() {
    let root = tmp();
    let gate = "#![feature(x)]\n";
    let pkgs = [package(
        &root,
        "fforest-core",
        &[
            ("src/lib.rs", "pub mod a;\n"),
            ("src/a.rs", "pub fn a() {}\n"),
            ("tests/fixtures/planted/lib.rs", gate),
            ("target/debug/build/out.rs", gate),
            ("nested/Cargo.toml", "[package]\nname = \"nested\"\n"),
            ("nested/src/lib.rs", gate),
            ("tests/it.rs", "#[test]\nfn t() {}\n"),
        ],
    )];
    let (files, hits) = scan(&root, &pkgs);
    assert_eq!((files, hits.len()), (3, 0), "{hits:?}");
}

#[test]
fn clean_tree_passes() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let pkgs = packages(&root).expect("cargo metadata lists the packages");
    let forestry = pkgs.iter().filter(|(n, _)| is_forestry(n)).count();
    assert!(forestry >= 11, "10 fforest-* crates and xtask, at least");
    let (files, hits) = scan(&root, &pkgs);
    assert!(files > 30, "{files}");
    assert!(hits.is_empty(), "{hits:?}");
    let json = String::from_utf8(json_report(forestry, files, &hits)).expect("utf-8");
    assert!(
        json.starts_with("{\"check\":\"check-features\"") && json.contains("\"status\":\"ok\""),
        "{json}"
    );
}
