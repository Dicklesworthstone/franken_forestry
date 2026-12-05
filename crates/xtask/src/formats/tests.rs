//! `xtask::formats` tests over in-memory workspaces of Rust sources.

use super::*;
use crate::allowlist::ClosureId;
use crate::crossings::Member;

fn ws(crates: &[(&str, &[(&str, &str)])]) -> Vec<Workspace> {
    vec![Workspace {
        closure: ClosureId::Main,
        members: crates
            .iter()
            .map(|(name, files)| Member {
                name: (*name).to_owned(),
                dir: format!("crates/{name}"),
                deps: Vec::new(),
                sources: files
                    .iter()
                    .map(|(f, t)| (format!("crates/{name}/src/{f}"), (*t).to_owned()))
                    .collect(),
            })
            .collect(),
        lock: Vec::new(),
    }]
}

fn check(crates: &[(&str, &[(&str, &str)])]) -> Vec<Finding> {
    evaluate(&index(&ws(crates))).1
}

fn only(f: &[Finding], needle: &str) {
    assert_eq!(f.len(), 1, "{f:#?}");
    assert!(f[0].message.contains(needle), "`{needle}` not in {f:#?}");
    assert!(
        f[0].line()
            .starts_with("FFOREST-REF-520 SiblingTypeInFormat: ")
    );
}

#[test]
fn format_field_asupersync_type_refuses_520() {
    let src = "/// The sealed landbase (FMT-LB-1).\n#[derive(Debug)]\npub struct Sealed {\n    pub at: asupersync::time::Instant,\n}\n";
    only(
        &check(&[("fforest-core", &[("lib.rs", src)])]),
        "FMT-LB-1 format type `Sealed` (crates/fforest-core/src/lib.rs:3) reaches asupersync type `asupersync::time::Instant` at `Sealed.at`",
    );
}

#[test]
fn format_field_fsqlite_type_refuses_520() {
    let src = "use fsqlite::Row as SqlRow;\n/// FMT-CORPUS-1 record\npub enum Record {\n    Plot { id: u32, row: SqlRow },\n    Empty,\n}\n";
    only(
        &check(&[("fforest-core", &[("lib.rs", src)])]),
        "reaches fsqlite type `fsqlite::Row` at `Record.Plot.row`",
    );
}

#[test]
fn format_field_fs_crate_type_refuses_520() {
    let src = "/// FMT-SURF-1\npub struct Surface(pub u64, pub fs_exec::Grid);\n";
    only(
        &check(&[("fforest-core", &[("lib.rs", src)])]),
        "reaches FrankenSim type `fs_exec::Grid` at `Surface.1`",
    );
}

#[test]
fn format_field_fastmcp_and_fa_types_refuse_520() {
    let src = "/// FMT-ENV-1\npub struct Envelope { pub req: fastmcp::Request }\n\
               /// FMT-FAINTENT-1\npub type Intent = fa_types::Intent;\n";
    let f = check(&[("fforest-core", &[("lib.rs", src)])]);
    assert_eq!(f.len(), 2, "{f:#?}");
    assert!(f.iter().any(|x| {
        x.message
            .contains("fastmcp type `fastmcp::Request` at `Envelope.req`")
    }));
    assert!(
        f.iter()
            .any(|x| x.message.contains("FA type `fa_types::Intent` at `Intent`"))
    );
}

#[test]
fn nested_generic_sibling_type_refuses_520() {
    let src = "use std::collections::BTreeMap;\n/// FMT-MILLU-1\npub struct Universe {\n    \
               pub rows: Option<BTreeMap<String, Vec<(u8, fsqlite::Value)>>>,\n    pub ok: [u8; 32],\n}\n";
    only(
        &check(&[("fforest-core", &[("lib.rs", src)])]),
        "reaches fsqlite type `fsqlite::Value` at `Universe.rows`",
    );
}

#[test]
fn reached_type_without_doc_comment_still_checked_520() {
    let outer = "use crate::inner::Inner;\n/// FMT-SNAP-1 snapshot\npub struct Snapshot { pub inner: Vec<Inner> }\n";
    let inner = "pub struct Inner { pub deep: Deep }\npub struct Deep { pub cx: asupersync::Cx }\n";
    only(
        &check(&[("fforest-core", &[("lib.rs", outer), ("inner.rs", inner)])]),
        "reaches asupersync type `asupersync::Cx` at `Snapshot.inner -> Inner.deep -> Deep.cx` (crates/fforest-core/src/inner.rs:2)",
    );
}

#[test]
fn reached_across_crates_520() {
    let core = "/// FMT-LB-1\npub struct Lb { pub claim: fforest_claim::Claim }\n";
    let claim = "pub struct Claim { pub at: asupersync_time::Stamp }\n";
    only(
        &check(&[
            ("fforest-core", &[("lib.rs", core)]),
            ("fforest-claim", &[("lib.rs", claim)]),
        ]),
        "at `Lb.claim -> Claim.at` (crates/fforest-claim/src/lib.rs:1)",
    );
}

#[test]
fn glob_import_from_sibling_refuses_520() {
    let src = "use fsqlite::prelude::*;\n/// FMT-DATASRC-1\npub struct Src { pub v: Value, pub n: u64 }\n";
    only(
        &check(&[("fforest-core", &[("lib.rs", src)])]),
        "reaches fsqlite type `fsqlite::*::Value` at `Src.v`",
    );
}

#[test]
fn clean_s0_format_passes() {
    let src = "use std::collections::BTreeMap;\nuse crate::Digest32;\n/// FMT-CAS-1 framing\n#[derive(Debug, Clone)]\n\
               pub struct Frame<T: Clone> where T: Default {\n    pub root: Digest32,\n    pub body: BTreeMap<String, Vec<T>>,\n    \
               pub cb: fn(&str) -> Option<u8>,\n}\n/// 32 bytes.\npub struct Digest32(pub [u8; 32]);\n";
    let ix = index(&ws(&[("fforest-core", &[("lib.rs", src)])]));
    let (formats, f) = evaluate(&ix);
    assert_eq!((formats, f), (1, Vec::new()));
    let frame = ix.defs.iter().find(|d| d.name == "Frame").expect("parsed");
    assert_eq!(frame.generics, ["T"]);
    assert_eq!(frame.fmt.as_deref(), Some("FMT-CAS-1"));
    assert_eq!(
        frame
            .fields
            .iter()
            .map(|f| f.0.as_str())
            .collect::<Vec<_>>(),
        ["root", "body", "cb"]
    );
}

#[test]
fn type_without_fmt_doc_comment_not_a_format() {
    let src = "/// A runtime handle, not persisted.\npub struct Handle { pub cx: asupersync::Cx }\n\
               /// FMT-LB-1 is read elsewhere; this comment names no id: FMT-, FMT-LB, FMT-lb-1.\npub struct Other { pub v: fsqlite::Value }\n";
    let ix = index(&ws(&[("fforest-runtime", &[("lib.rs", src)])]));
    let (formats, f) = evaluate(&ix);
    // `Other`'s doc names FMT-LB-1 (an id named anywhere in the doc counts); `Handle` names none.
    assert_eq!(formats, 1);
    assert_eq!(f.len(), 1, "{f:#?}");
    assert!(f[0].message.contains("`Other`"));
    let plain = "/// Not a format.\npub struct Handle { pub cx: asupersync::Cx }\n";
    assert_eq!(
        check(&[("fforest-runtime", &[("lib.rs", plain)])]),
        Vec::new()
    );
}

#[test]
fn s1_store_format_sibling_type_refuses_520() {
    // P-4's fourth kind (a format whose type lives in the S1 crate that owns its store) is still checked.
    let src = "/// FMT-LEDGER-1 entry, owned by fforest-ledger (P-4 kind 4).\npub struct Entry { pub at: asupersync::time::Time }\n";
    only(
        &check(&[("fforest-ledger", &[("lib.rs", src)])]),
        "FMT-LEDGER-1 format type `Entry` (crates/fforest-ledger/src/lib.rs:2)",
    );
}

#[test]
fn doc_attribute_and_split_docs_count() {
    let src = "#[doc = \"FMT-ENV-1 envelope\"]\npub struct A { pub x: fastmcp::X }\n\
               /// Part one.\n#[derive(Debug)]\n/// FMT-SURF-1 part two.\npub(crate) struct B { x: fs_core::Y }\n";
    let f = check(&[("fforest-core", &[("lib.rs", src)])]);
    assert_eq!(f.len(), 2, "{f:#?}");
}

#[test]
fn fmt_id_pattern() {
    assert_eq!(
        fmt_id("see FMT-MIRROR-WEEK1-1.").as_deref(),
        Some("FMT-MIRROR-WEEK1-1")
    );
    assert_eq!(fmt_id("FMT-STACK-1/binary").as_deref(), Some("FMT-STACK-1"));
    assert_eq!(fmt_id("FMT- and FMT-X and FMT-lb-1"), None);
    assert_eq!(sibling("fs_exec"), Some("FrankenSim"));
    assert_eq!(sibling("fs"), None);
    assert_eq!(sibling("fastmcp_core"), Some("fastmcp"));
    assert_eq!(sibling("fab"), None);
}

#[test]
fn deterministic_output() {
    let src = "/// FMT-LB-1\npub struct A { pub b: B, pub c: fsqlite::C }\npub struct B { pub d: asupersync::D }\n";
    let a = check(&[("fforest-core", &[("lib.rs", src)])]);
    assert_eq!(a, check(&[("fforest-core", &[("lib.rs", src)])]));
    assert_eq!(a.len(), 2);
    let clean = src
        .replace("fsqlite::C", "u8")
        .replace("asupersync::D", "u16");
    assert_eq!(
        check(&[("fforest-core", &[("lib.rs", &clean)])]),
        Vec::new()
    );
}

#[test]
fn supplied_domain_ratchet_allows_frozen_legacy_and_shrinking() {
    assert!(
        LEGACY_SUPPLIED_DOMAINS.windows(2).all(|w| w[0] < w[1]),
        "LEGACY_SUPPLIED_DOMAINS must stay strictly sorted for binary_search"
    );
    let legacy = ws(&[(
        "fforest-gym",
        &[("policy.rs", "const D: &str = \"FFOREST-SUPPLIED-POLICY-1\";\n")],
    )]);
    assert_eq!(check_supplied_domains(&legacy), Vec::<String>::new());
    let retired = ws(&[("fforest-gym", &[("policy.rs", "const D: &str = \"FMT-POLICY-1\";\n")])]);
    assert_eq!(check_supplied_domains(&retired), Vec::<String>::new());
}

#[test]
fn supplied_domain_ratchet_refuses_new_unregistered_domain() {
    let bad_dom = concat!("FFOREST-", "SUPPLIED-NEW-UNREGISTERED-1");
    let src = format!("const BAD: &str = \"{bad_dom}\";\n");
    let tree = ws(&[("fforest-market", &[("new.rs", &src)])]);
    let violations = check_supplied_domains(&tree);
    assert_eq!(violations.len(), 1, "{violations:#?}");
    assert!(violations[0].contains(bad_dom));
    assert!(violations[0].contains("crates/fforest-market/src/new.rs:1"));
}

#[test]
fn repo_supplied_domains_match_ratchet() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (code, lines) = run(&root);
    assert_eq!(code, 0, "repo check-formats failed:\n{}", lines.join("\n"));
}
