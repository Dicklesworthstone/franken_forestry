use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{
    VALID_KINDS, check_against_contract, extract_listing, listing_digest, parse_contract_freeze,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn scratch_dir(tag: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("xtask_api_listing_{tag}_{pid}_{n}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

fn rustdoc_json_for_files(crate_name: &str, files: &[(&str, &str)]) -> Vec<u8> {
    let dir = scratch_dir(crate_name);
    for (rel, content) in files {
        let p = dir.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("create parent");
        }
        fs::write(&p, content).expect("write fixture file");
    }
    let out_dir = dir.join("doc_out");
    fs::create_dir_all(&out_dir).expect("create doc_out");

    let status = Command::new("rustdoc")
        .args([
            "--edition=2024",
            "--crate-name",
            crate_name,
            "--crate-type=lib",
            "-Z",
            "unstable-options",
            "--output-format",
            "json",
            "-o",
        ])
        .arg(&out_dir)
        .arg(dir.join("src/lib.rs"))
        .output()
        .expect("invoke rustdoc");

    assert!(
        status.status.success(),
        "rustdoc failed for {crate_name}: {}",
        String::from_utf8_lossy(&status.stderr)
    );

    let json_path = out_dir.join(format!("{crate_name}.json"));
    let bytes = fs::read(&json_path).expect("read emitted rustdoc json");
    let _ = fs::remove_dir_all(&dir);
    bytes
}

const NINE_KINDS_FIXTURE: &str = r#"
//! SECRET_CRATE_DOC_SENTINEL must never appear in listing.

/// SECRET_MOD_DOC_SENTINEL
pub mod sub {
    /// SECRET_INNER_DOC_SENTINEL
    pub fn helper(
        a: i32,
        b: &str,
    ) -> i64 {
        i64::from(a) + b.len() as i64
    }
}

/// SECRET_STRUCT_DOC_SENTINEL
pub struct Widget<
    T: Clone,
> {
    pub value: T,
    secret_field: u64,
}

impl<T: Clone> Widget<T> {
    /// SECRET_METHOD_DOC_SENTINEL
    pub fn new(value: T) -> Self {
        Self { value, secret_field: 0 }
    }

    pub const TAG: u32 = 7;

    fn internal_helper(&self) -> u64 {
        self.secret_field
    }
}

/// SECRET_ENUM_DOC_SENTINEL
pub enum Mode {
    Fast,
    Bounded(u32),
    Named { limit: usize },
}

/// SECRET_TRAIT_DOC_SENTINEL
pub trait Runner {
    type Output;
    const LIMIT: usize = 4;
    fn run(&self) -> Self::Output;
}

/// SECRET_TYPE_DOC_SENTINEL
pub type Alias<T> = Result<T, Mode>;

/// SECRET_CONST_DOC_SENTINEL
pub const MAX_ITEMS: usize = 64;

/// SECRET_STATIC_DOC_SENTINEL
pub static BANNER: &str = "fforest";

/// SECRET_MACRO_DOC_SENTINEL
#[macro_export]
macro_rules! emit_tag {
    ($x:expr) => {
        $x
    };
}

/// SECRET_FN_DOC_SENTINEL
pub fn compute(
    x: i32,
    y: i32,
) -> Alias<i32> {
    Ok(x + y)
}

fn hidden_fn() -> u8 { 1 }
pub(crate) fn crate_only_fn() -> u8 { 2 }
struct HiddenStruct { _x: u8 }
mod hidden_mod {
    pub fn unreachable_fn() {}
}
"#;

#[test]
fn api_listing_line_format() {
    let json = rustdoc_json_for_files("nine_kinds", &[("src/lib.rs", NINE_KINDS_FIXTURE)]);
    let bytes = extract_listing(&json).expect("extract listing");
    let text = std::str::from_utf8(&bytes).expect("utf-8");

    assert!(!text.is_empty());
    assert!(
        !text.contains("SECRET_"),
        "doc text leaked into listing:\n{text}"
    );

    let mut seen_kinds = BTreeSet::new();
    for line in text.lines() {
        let mut parts = line.splitn(3, ' ');
        let kind = parts.next().expect("kind");
        let path = parts.next().expect("path");
        let sig = parts.next().expect("signature");

        assert!(
            VALID_KINDS.contains(&kind),
            "unexpected kind `{kind}` in line `{line}`"
        );
        assert!(
            path.starts_with("nine_kinds::"),
            "path must start with crate name: `{line}`"
        );
        assert!(!sig.is_empty(), "empty signature in line `{line}`");
        assert!(
            !sig.contains("  ") && !sig.contains('\t') && !sig.contains('\n'),
            "uncollapsed whitespace in signature: `{line}`"
        );
        seen_kinds.insert(kind);
    }

    for required in VALID_KINDS {
        assert!(
            seen_kinds.contains(required),
            "missing required kind `{required}` in listing:\n{text}"
        );
    }
}

#[test]
fn api_listing_sorted_lf() {
    let json = rustdoc_json_for_files("sorted_lf", &[("src/lib.rs", NINE_KINDS_FIXTURE)]);
    let bytes = extract_listing(&json).expect("extract listing");
    assert!(!bytes.contains(&b'\r'), "CR byte found in listing");
    assert!(bytes.ends_with(b"\n"), "listing must be LF-terminated");

    let text = std::str::from_utf8(&bytes).expect("valid utf-8");
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.len() >= 9);
    for pair in lines.windows(2) {
        assert!(
            pair[0].as_bytes() < pair[1].as_bytes(),
            "lines not strictly bytewise sorted: `{}` vs `{}`",
            pair[0],
            pair[1]
        );
    }
}

#[test]
fn api_listing_sha256_fips() {
    // FIPS 180-4 test vectors (must match fforest-core::sha256 with no forestry crate import).
    assert_eq!(
        listing_digest(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        listing_digest(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        listing_digest(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        listing_digest(
            b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu"
        ),
        "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1"
    );
    assert_eq!(
        listing_digest(&[b'a'; 1_000_000]),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );

    // Verify xtask takes no forestry crate dependency.
    let cargo_toml =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
            .expect("read xtask Cargo.toml");
    assert!(
        !cargo_toml.contains("fforest-core") && !cargo_toml.contains("fforest-claim"),
        "xtask must take no forestry crate dependency"
    );
}

#[test]
fn authz_freeze_checks_parent_slice_and_exact_module_paths() {
    let slice = "fn fforest_core::authz::Error::code fn() -> u8\nmod fforest_core::authz mod\n";
    let core = format!(
        "fn fforest_core::another fn() -> fforest_core::authz::Error\n{slice}mod fforest_core::authzz mod\n"
    );
    let parent = listing_digest(core.as_bytes());
    let digest = listing_digest(slice.as_bytes());
    let md = format!(
        "## Public types and formats\napi-listing fforest-core sha256:{parent}\n\
         api-listing fforest-core::authz sha256:{digest}\n\n```api-listing\n{slice}```\n"
    );
    let check = |text: &str| super::check_authz(core.as_bytes(), &parent, text);
    check(&md).unwrap();
    assert!(
        check(&md.replace(&parent, &digest))
            .unwrap_err()
            .contains("parent")
    );
    assert!(
        check(&md.replace(&digest, &parent))
            .unwrap_err()
            .contains("sha256")
    );
    assert!(check(&md.replace("::code fn()", "::other fn()")).is_err());
    assert!(check(md.split("```").next().unwrap()).is_err());
}

#[test]
fn api_listing_check_detects_mismatch() {
    let listing = b"fn sample::alpha fn() -> u32\nstruct sample::Beta struct;\n";
    let digest = listing_digest(listing);

    let good_contract = format!(
        "# sample contract\n\n\
         ## Purpose, layer, closure and unlock\n\nTest.\n\n\
         ## Ownership and exclusions\n\nTest.\n\n\
         ## Public types and formats\n\n\
         Frozen M0 digest: `api-listing sample sha256:{digest}`\n\n\
         ```api-listing\n\
         fn sample::alpha fn() -> u32\n\
         struct sample::Beta struct;\n\
         ```\n\n\
         ## Invariants and guards\n\nTest.\n"
    );

    let (parsed_digest, parsed_block) =
        parse_contract_freeze(&good_contract, "sample").expect("parse good contract");
    assert_eq!(parsed_digest, digest);
    assert_eq!(parsed_block.as_deref(), Some(listing.as_slice()));
    assert_eq!(
        check_against_contract("sample", listing, &good_contract).expect("matching check"),
        digest
    );

    // 1. Edited digest triggers mismatch error.
    let flipped = format!(
        "{}{}",
        if digest.starts_with('0') { '1' } else { '0' },
        &digest[1..]
    );
    let bad_digest_contract = good_contract.replace(&digest, &flipped);
    let err = check_against_contract("sample", listing, &bad_digest_contract)
        .expect_err("edited digest must fail");
    assert!(err.contains("mismatch"), "unexpected error: {err}");

    // 2. Edited embedded listing block triggers mismatch error even when digest matches.
    let bad_block_contract = good_contract.replace("-> u32", "-> u64");
    let err = check_against_contract("sample", listing, &bad_block_contract)
        .expect_err("edited embedded listing must fail");
    assert!(err.contains("embedded block mismatch"), "unexpected error: {err}");

    // 3. Missing digest line fails.
    let missing_contract = "# sample\n\n## Public types and formats\n\nNo digest.\n";
    assert!(check_against_contract("sample", listing, missing_contract).is_err());

    // 4. Digest outside `## Public types and formats` is not accepted.
    let wrong_section = format!(
        "# sample\n\n## Public types and formats\n\nEmpty.\n\n## Verbs and gates\n\n`api-listing sample sha256:{digest}`\n"
    );
    assert!(check_against_contract("sample", listing, &wrong_section).is_err());
}

#[test]
fn api_listing_private_items_absent() {
    let json = rustdoc_json_for_files("priv_check", &[("src/lib.rs", NINE_KINDS_FIXTURE)]);
    let bytes = extract_listing(&json).expect("extract listing");
    let text = std::str::from_utf8(&bytes).expect("utf-8");

    for forbidden in [
        "hidden_fn",
        "crate_only_fn",
        "HiddenStruct",
        "hidden_mod",
        "unreachable_fn",
        "secret_field",
        "internal_helper",
    ] {
        assert!(
            !text.contains(forbidden),
            "private item `{forbidden}` leaked into listing:\n{text}"
        );
    }
}

#[test]
fn api_listing_deterministic_and_reorder_invariant() {
    let mod_a = r#"
pub struct Alpha { pub x: i32 }
pub fn first(a: Alpha) -> i32 { a.x }
"#;
    let mod_b = r#"
pub enum Beta { One, Two(u8) }
pub const K: u32 = 9;
"#;

    let order_1 = rustdoc_json_for_files(
        "det_check",
        &[
            ("src/lib.rs", "pub mod a;\npub mod b;\npub use a::Alpha;\npub use b::Beta;\n"),
            ("src/a.rs", mod_a),
            ("src/b.rs", mod_b),
        ],
    );
    let run_1a = extract_listing(&order_1).expect("run 1a");
    let run_1b = extract_listing(&order_1).expect("run 1b");
    assert_eq!(run_1a, run_1b, "two extractions on same tree must match bytewise");

    // Reorder module declarations, re-exports, and items inside files + add doc comments & extra whitespace.
    let mod_a_reordered = r#"
/// doc added
pub fn first(
    a: Alpha,
) -> i32 {
    a.x
}
/// another doc
pub struct Alpha {
    pub x: i32,
}
"#;
    let mod_b_reordered = r#"
pub const K: u32 = 9;
pub enum Beta {
    One,
    Two(u8),
}
"#;
    let order_2 = rustdoc_json_for_files(
        "det_check",
        &[
            ("src/lib.rs", "pub use b::Beta;\npub mod b;\npub use a::Alpha;\npub mod a;\n"),
            ("src/b.rs", mod_b_reordered),
            ("src/a.rs", mod_a_reordered),
        ],
    );
    let run_2 = extract_listing(&order_2).expect("run 2");

    assert_eq!(
        run_1a,
        run_2,
        "reordering source files/items or adding docs/whitespace must not change listing:\n--- run 1 ---\n{}\n--- run 2 ---\n{}",
        String::from_utf8_lossy(&run_1a),
        String::from_utf8_lossy(&run_2)
    );
    assert_eq!(listing_digest(&run_1a), listing_digest(&run_2));
}
