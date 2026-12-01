//! Fixture and unit tests for the §30.6 registry reader (BD-028). This file is byte-identical in both readers
//! (`fforest-core::registry::tests` and `xtask::toml::tests`). Both embed the one fixture corpus under
//! `crates/fforest-core/tests/fixtures/registry/` (see `FILES`), so the two readers are held to the same committed canonical
//! goldens and the same `expect.tsv` refusals. Fixture tests print `OBSERVED <fixture> <result>` for
//! `e2e/registry_subset.sh`.

use super::*;

/// Repository files the tests read, embedded at compile time: fforest-core is S0, whose tests read no files at run
/// time (INV-CX-1, B3D-WP-00-33; `include_bytes!` is always allowed). Paths are repository-relative, and each reader's
/// crate sits one level below the repository root. `crates/xtask/tests/registry_corpus.rs` checks this table against the
/// corpus directory on disk.
macro_rules! repo_files {
    ($($path:literal,)*) => {
        &[$(($path, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../", $path)) as &[u8]),)*]
    };
}

const FILES: &[(&str, &[u8])] = repo_files![
    "crates/fforest-core/tests/fixtures/registry/array_subtable.canonical.toml",
    "crates/fforest-core/tests/fixtures/registry/array_subtable.toml",
    "crates/fforest-core/tests/fixtures/registry/array_table_collision.toml",
    "crates/fforest-core/tests/fixtures/registry/binary_integer.toml",
    "crates/fforest-core/tests/fixtures/registry/digit_separator.toml",
    "crates/fforest-core/tests/fixtures/registry/duplicate_key.toml",
    "crates/fforest-core/tests/fixtures/registry/duplicate_table.toml",
    "crates/fforest-core/tests/fixtures/registry/expect.tsv",
    "crates/fforest-core/tests/fixtures/registry/hex_integer.toml",
    "crates/fforest-core/tests/fixtures/registry/inf.toml",
    "crates/fforest-core/tests/fixtures/registry/inline_table.toml",
    "crates/fforest-core/tests/fixtures/registry/invalid_utf8.toml",
    "crates/fforest-core/tests/fixtures/registry/leading_plus_float.toml",
    "crates/fforest-core/tests/fixtures/registry/leading_plus_integer.toml",
    "crates/fforest-core/tests/fixtures/registry/minus_inf.toml",
    "crates/fforest-core/tests/fixtures/registry/multiline_array.canonical.toml",
    "crates/fforest-core/tests/fixtures/registry/multiline_array.toml",
    "crates/fforest-core/tests/fixtures/registry/multiline_basic.toml",
    "crates/fforest-core/tests/fixtures/registry/multiline_literal.toml",
    "crates/fforest-core/tests/fixtures/registry/nan.toml",
    "crates/fforest-core/tests/fixtures/registry/octal_integer.toml",
    "crates/fforest-core/tests/fixtures/registry/plus_inf.toml",
    "crates/fforest-core/tests/fixtures/registry/quoted_date.canonical.toml",
    "crates/fforest-core/tests/fixtures/registry/quoted_date.toml",
    "crates/fforest-core/tests/fixtures/registry/quoted_key.toml",
    "crates/fforest-core/tests/fixtures/registry/registry_minimal.canonical.toml",
    "crates/fforest-core/tests/fixtures/registry/registry_minimal.toml",
    "crates/fforest-core/tests/fixtures/registry/unquoted_date.toml",
    "crates/fforest-core/tests/fixtures/registry/unquoted_datetime.toml",
    "crates/fforest-core/tests/fixtures/registry/unquoted_time.toml",
    "crates/fforest-core/src/registry.rs",
    "crates/xtask/src/toml.rs",
    "crates/fforest-core/src/registry/tests.rs",
    "crates/xtask/src/toml/tests.rs",
    "crates/fforest-core/src/registry/prop.rs",
    "crates/xtask/src/toml/prop.rs",
    "Cargo.lock",
    "crates/xtask/Cargo.toml",
    "crates/fforest-core/Cargo.toml",
];

const CORPUS: &str = "crates/fforest-core/tests/fixtures/registry";

fn corpus(name: &str) -> String {
    format!("{CORPUS}/{name}")
}

fn read(path: &str) -> Vec<u8> {
    FILES
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, b)| b.to_vec())
        .unwrap_or_else(|| panic!("{path} is not embedded in FILES"))
}

/// One row of `expect.tsv`: fixture file, the test that covers it, and `ok` or `527@<line> <Construct>`.
struct Row {
    fixture: String,
    test: String,
    expect: String,
}

fn rows() -> Vec<Row> {
    let text = String::from_utf8(read(&corpus("expect.tsv"))).expect("expect.tsv is UTF-8");
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let cols: Vec<&str> = l.split('\t').collect();
            assert_eq!(
                cols.len(),
                3,
                "expect.tsv row needs 3 tab-separated columns: {l:?}"
            );
            Row {
                fixture: cols[0].to_owned(),
                test: cols[1].to_owned(),
                expect: cols[2].to_owned(),
            }
        })
        .collect()
}

fn clean_rows() -> Vec<Row> {
    rows().into_iter().filter(|r| r.expect == "ok").collect()
}

fn planted_rows() -> Vec<Row> {
    rows().into_iter().filter(|r| r.expect != "ok").collect()
}

fn parse_fixture(fixture: &str) -> Result<Document, SubsetViolation> {
    parse(fixture, &read(&corpus(fixture)))
}

fn load(fixture: &str) -> Document {
    parse_fixture(fixture).unwrap_or_else(|v| panic!("{v}"))
}

/// `ok` or `527@<line> <Construct>`, the form `expect.tsv` uses.
fn observe(fixture: &str) -> String {
    match parse_fixture(fixture) {
        Ok(_) => "ok".to_owned(),
        Err(v) => format!("{}@{} {}", v.code, v.line, v.construct.name()),
    }
}

fn golden(fixture: &str) -> String {
    let name = fixture
        .strip_suffix(".toml")
        .expect("fixtures end in .toml");
    String::from_utf8(read(&corpus(&format!("{name}.canonical.toml")))).expect("goldens are UTF-8")
}

fn canonical_text(doc: &Document) -> String {
    String::from_utf8(to_canonical(doc)).expect("canonical bytes are UTF-8")
}

/// Run the `expect.tsv` row for `test`, print its observed result, and assert the expectation.
fn check_row(test: &str) {
    let row = rows()
        .into_iter()
        .find(|r| r.test == test)
        .unwrap_or_else(|| panic!("expect.tsv has no row for {test}"));
    let observed = observe(&row.fixture);
    println!("OBSERVED {} {}", row.fixture, observed);
    assert_eq!(observed, row.expect, "{}", row.fixture);
    if let Err(v) = parse_fixture(&row.fixture) {
        assert_eq!(v.file, row.fixture, "the refusal names the file");
        assert!(
            v.to_string()
                .starts_with("FFOREST-REF-527 RegistryOutsideSubset: "),
            "{v}"
        );
    }
}

fn canonical_of(src: &str) -> String {
    canonical_text(&parse("inline", src.as_bytes()).unwrap_or_else(|v| panic!("{v}")))
}

fn refusal(src: &[u8]) -> (u32, Construct) {
    let v = parse("inline", src).expect_err("outside the subset");
    assert_eq!(v.code, REFUSAL_CODE);
    (v.line, v.construct)
}

fn is_other(c: &Construct) -> bool {
    matches!(c, Construct::Other(_))
}

// ---- clean fixtures ----

#[test]
fn registry_minimal_round_trips() {
    check_row("registry_minimal_round_trips");
    assert_eq!(
        canonical_text(&load("registry_minimal.toml")),
        golden("registry_minimal.toml")
    );
}

#[test]
fn quoted_date_is_string() {
    check_row("quoted_date_is_string");
    let doc = load("quoted_date.toml");
    assert_eq!(
        doc.root.get("expires"),
        Some(&Value::Str("2028-06-30".to_owned()))
    );
    assert_eq!(
        doc.root.get("requested"),
        Some(&Value::Str("2026-12-01".to_owned()))
    );
}

#[test]
fn array_subtable_binds_last_element() {
    check_row("array_subtable_binds_last_element");
    let doc = load("array_subtable.toml");
    let Some(Value::Array(verbs)) = doc.root.get("verb") else {
        panic!("verb is an array of tables")
    };
    let tables: Vec<&Table> = verbs
        .iter()
        .map(|v| match v {
            Value::Table(t) => t,
            other => panic!("array-of-tables element {other:?}"),
        })
        .collect();
    assert_eq!(tables.len(), 2);
    assert_eq!(
        tables[0].get("mcp"),
        None,
        "the subtable must not attach to the first element"
    );
    let Some(Value::Table(mcp)) = tables[1].get("mcp") else {
        panic!("mcp attaches to the last verb")
    };
    assert_eq!(
        mcp.get("tool"),
        Some(&Value::Str("fforest_verify".to_owned()))
    );
}

#[test]
fn multiline_array_trailing_comma_and_comments_ok() {
    check_row("multiline_array_trailing_comma_and_comments_ok");
    let doc = load("multiline_array.toml");
    let s = |x: &str| Value::Str(x.to_owned());
    assert_eq!(
        doc.root.get("layers"),
        Some(&Value::Array(vec![s("S0"), s("K4"), s("T")]))
    );
    let nested = Value::Array(vec![
        Value::Array(vec![Value::Int(1), Value::Int(2)]),
        Value::Array(vec![Value::Int(3)]),
    ]);
    assert_eq!(doc.root.get("nested"), Some(&nested));
    assert_eq!(doc.root.get("empty"), Some(&Value::Array(Vec::new())));
}

#[test]
fn golden_parse_canonical_equals_parse() {
    for row in clean_rows() {
        let doc = load(&row.fixture);
        let again = parse("canonical", &to_canonical(&doc))
            .unwrap_or_else(|v| panic!("{}: {v}", row.fixture));
        assert_eq!(again, doc, "{}", row.fixture);
    }
}

#[test]
fn golden_canonical_idempotent() {
    for row in clean_rows() {
        let once = to_canonical(&load(&row.fixture));
        let twice = to_canonical(&parse("canonical", &once).unwrap_or_else(|v| panic!("{v}")));
        assert_eq!(twice, once, "{}", row.fixture);
        let g = golden(&row.fixture);
        let from_golden = canonical_of(&g);
        assert_eq!(
            from_golden, g,
            "{}: the golden is itself canonical",
            row.fixture
        );
    }
}

// ---- canonical form ----

#[test]
fn canonical_literal_string_becomes_basic() {
    assert_eq!(
        canonical_of("p = 'C:\\dir \"x\"'\n"),
        "p = \"C:\\\\dir \\\"x\\\"\"\n"
    );
}

#[test]
fn canonical_escapes_p8_set_only() {
    let src = r#"s = "q\" b\\ \b\f\n\r\t \u0001\u001F \u007F / \u00e4 € \U0001F332""#;
    let want = r#"s = "q\" b\\ \b\f\n\r\t \u0001\u001f \u007f / ä € 🌲""#;
    assert_eq!(canonical_of(&format!("{src}\n")), format!("{want}\n"));
}

#[test]
fn canonical_integral_float_gets_dot_zero() {
    assert_eq!(
        canonical_of("x = 1e2\ny = -3.0\nz = 0.5e1\nw = 2.5\n"),
        "x = 100.0\ny = -3.0\nz = 5.0\nw = 2.5\n"
    );
}

#[test]
fn canonical_float_p8_vectors() {
    // The P-8 golden's numbers, plus -0.0 and a fraction.
    assert_eq!(
        canonical_of("a = [0.000001, 1e-7, 1e20, 1e21, -0.0, 1.5, 1.7976931348623157e308]\n"),
        "a = [0.000001, 1e-7, 100000000000000000000.0, 1e+21, 0.0, 1.5, 1.7976931348623157e+308]\n"
    );
}

#[test]
fn canonical_arrays_one_line() {
    assert_eq!(
        canonical_of("a = [\n  1,\n  [2, 3],\n  'x',\n]\n"),
        "a = [1, [2, 3], \"x\"]\n"
    );
}

#[test]
fn canonical_no_comments_or_blank_lines() {
    assert_eq!(
        canonical_of("# head\n\n[t]  # c\n\nk = 1 # c\n\n# tail\n"),
        "[t]\nk = 1\n"
    );
}

#[test]
fn canonical_lf_single_final_newline() {
    let doc = parse("crlf", b"a = 1\r\n[t]\r\nb = 2").unwrap_or_else(|v| panic!("{v}"));
    assert_eq!(canonical_text(&doc), "a = 1\n[t]\nb = 2\n");
    assert_eq!(canonical_of(""), "", "an empty document has no lines");
}

#[test]
fn canonical_keeps_file_order() {
    for src in [
        "z = 1\na = 2\n[y]\nk = 1\n[b]\nk = 2\n",
        "[a.b]\nx = 1\n[a]\ny = 2\n",
    ] {
        assert_eq!(canonical_of(src), src);
    }
    // Order is kept within each table; a table's subtables, and all elements of one array of tables, are written
    // together where the first of them appeared.
    assert_eq!(
        canonical_of("[[v]]\nn = 1\n[c]\n[[v]]\n"),
        "[[v]]\nn = 1\n[[v]]\n[c]\n"
    );
    assert_eq!(canonical_of("[a.x]\n[b]\n[a.y]\n"), "[a.x]\n[a.y]\n[b]\n");
}

#[test]
fn canonical_keeps_dotted_key_spelling() {
    assert_eq!(
        canonical_of("a . b = 1\nx.y.z = 2\n[t]\nm.n = 3\n"),
        "a.b = 1\nx.y.z = 2\n[t]\nm.n = 3\n"
    );
    let doc = parse("inline", b"x.y.z = 2\n").unwrap_or_else(|v| panic!("{v}"));
    assert_eq!(doc.root.get("x.y.z"), Some(&Value::Int(2)));
}

// ---- one refusal per excluded construct (planted fixtures) ----

macro_rules! fixture_tests {
    ($($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check_row(stringify!($name));
            }
        )*
    };
}

fixture_tests!(
    inline_table_refused,
    multiline_basic_refused,
    multiline_literal_refused,
    unquoted_date_refused,
    unquoted_time_refused,
    unquoted_datetime_refused,
    inf_refused,
    plus_inf_refused,
    minus_inf_refused,
    nan_refused,
    quoted_key_refused,
    digit_separator_refused,
    hex_integer_refused,
    octal_integer_refused,
    binary_integer_refused,
    leading_plus_integer_refused,
    leading_plus_float_refused,
    duplicate_key_refused,
    duplicate_table_refused,
    array_table_collision_refused,
    invalid_utf8_refused,
);

#[test]
fn no_silent_repair() {
    let planted = planted_rows();
    assert!(!planted.is_empty());
    for row in planted {
        let bytes = read(&corpus(&row.fixture));
        assert!(
            parse(&row.fixture, &bytes).is_err(),
            "{} must be refused, never repaired",
            row.fixture
        );
    }
}

#[test]
fn corpus_is_complete() {
    let rows = rows();
    // The embedded table; crates/xtask/tests/registry_corpus.rs checks it against the directory on disk.
    let prefix = format!("{CORPUS}/");
    let mut files: Vec<String> = FILES
        .iter()
        .filter_map(|(p, _)| p.strip_prefix(prefix.as_str()))
        .filter(|n| n.ends_with(".toml") && !n.ends_with(".canonical.toml"))
        .map(str::to_owned)
        .collect();
    files.sort();
    let mut listed: Vec<String> = rows.iter().map(|r| r.fixture.clone()).collect();
    listed.sort();
    assert_eq!(
        files, listed,
        "every fixture has exactly one expect.tsv row"
    );
    for row in clean_rows() {
        golden(&row.fixture);
    }
    let names = [
        "InlineTable",
        "MultilineString",
        "DateLiteral",
        "Inf",
        "Nan",
        "QuotedKey",
        "DigitSeparator",
        "NonDecimalInteger",
        "LeadingPlus",
        "DuplicateKey",
        "DuplicateTable",
        "ArrayTableCollision",
        "InvalidUtf8",
    ];
    for name in names {
        assert!(
            rows.iter().any(|r| r.expect.ends_with(&format!(" {name}"))),
            "no refused-form fixture for {name}"
        );
    }
}

// ---- two readers, one corpus ----

#[test]
fn xtask_toml_same_canonical_bytes() {
    for row in clean_rows() {
        assert_eq!(
            canonical_text(&load(&row.fixture)),
            golden(&row.fixture),
            "{}",
            row.fixture
        );
    }
}

#[test]
fn xtask_toml_same_527_cases() {
    for row in planted_rows() {
        assert_eq!(observe(&row.fixture), row.expect, "{}", row.fixture);
    }
}

#[test]
fn reader_copies_identical() {
    for (a, b) in [
        (
            "crates/fforest-core/src/registry.rs",
            "crates/xtask/src/toml.rs",
        ),
        (
            "crates/fforest-core/src/registry/tests.rs",
            "crates/xtask/src/toml/tests.rs",
        ),
        (
            "crates/fforest-core/src/registry/prop.rs",
            "crates/xtask/src/toml/prop.rs",
        ),
    ] {
        assert!(read(a) == read(b), "{a} and {b} must stay byte-identical");
    }
}

/// The packages `Cargo.lock` lists, and each one's `dependencies` strings (read with this reader).
fn lock_packages() -> Vec<(String, Vec<String>)> {
    let lock = parse("Cargo.lock", &read("Cargo.lock")).unwrap_or_else(|v| panic!("{v}"));
    let Some(Value::Array(packages)) = lock.root.get("package") else {
        panic!("Cargo.lock has no [[package]]")
    };
    packages
        .iter()
        .map(|p| {
            let Value::Table(p) = p else {
                panic!("[[package]] element {p:?}")
            };
            let Some(Value::Str(name)) = p.get("name") else {
                panic!("package without a name")
            };
            let deps = match p.get("dependencies") {
                Some(Value::Array(ds)) => ds
                    .iter()
                    .map(|d| match d {
                        Value::Str(d) => d.clone(),
                        other => panic!("dependency {other:?}"),
                    })
                    .collect(),
                _ => Vec::new(),
            };
            (name.clone(), deps)
        })
        .collect()
}

fn assert_no_dependency_tables(manifest: &str) {
    let doc = parse(manifest, &read(manifest)).unwrap_or_else(|v| panic!("{v}"));
    for (key, _) in &doc.root.entries {
        assert!(
            !key.ends_with("dependencies") && key != "target",
            "{manifest} declares [{key}]"
        );
    }
}

#[test]
fn xtask_has_no_forestry_dependency() {
    assert_no_dependency_tables("crates/xtask/Cargo.toml");
    let packages = lock_packages();
    let (_, deps) = packages
        .iter()
        .find(|(n, _)| n == "xtask")
        .expect("Cargo.lock lists xtask");
    assert!(
        deps.iter().all(|d| !d.starts_with("fforest-")),
        "xtask depends on {deps:?}"
    );
}

#[test]
fn registry_reader_is_std_only() {
    assert_no_dependency_tables("crates/fforest-core/Cargo.toml");
    let packages = lock_packages();
    let (_, deps) = packages
        .iter()
        .find(|(n, _)| n == "fforest-core")
        .expect("Cargo.lock lists fforest-core");
    assert!(deps.is_empty(), "fforest-core depends on {deps:?}");
}

// ---- other grammar edges ----

#[test]
fn violation_names_file_line_and_construct() {
    let v = parse("registries/verbs.toml", b"ok = 1\nbad = { a = 1 }\n").expect_err("inline table");
    assert_eq!(
        v.to_string(),
        "FFOREST-REF-527 RegistryOutsideSubset: registries/verbs.toml:2: InlineTable \
         (rewrite in the §30.6 registry subset)"
    );
    assert_eq!(EXIT_CODE, 8);
}

#[test]
fn dotted_and_header_conflicts_refused() {
    assert_eq!(refusal(b"a = 1\na.b = 2\n"), (2, Construct::DuplicateKey));
    assert_eq!(refusal(b"a.b = 1\na = 2\n"), (2, Construct::DuplicateKey));
    assert_eq!(
        refusal(b"[t]\nx = 1\n[t.x]\n"),
        (3, Construct::DuplicateTable)
    );
    assert_eq!(
        refusal(b"[[a]]\n[a]\n"),
        (2, Construct::ArrayTableCollision)
    );
    assert_eq!(
        refusal(b"[a.b]\n[[a]]\n"),
        (2, Construct::ArrayTableCollision)
    );
    let (line, c) = refusal(b"[t]\na.b = 1\n[t.a]\n");
    assert!(line == 3 && is_other(&c), "{line} {c}");
    let ok =
        parse("inline", b"a.b = 1\na.c = 2\n[x.y]\n[x]\nk = 1\n").unwrap_or_else(|v| panic!("{v}"));
    assert_eq!(ok.root.get("a.c"), Some(&Value::Int(2)));
}

#[test]
fn number_edges() {
    let doc = parse(
        "inline",
        b"a = 9223372036854775807\nb = -9223372036854775808\nc = 0\nd = 5e-324\n",
    )
    .unwrap_or_else(|v| panic!("{v}"));
    assert_eq!(doc.root.get("a"), Some(&Value::Int(i64::MAX)));
    assert_eq!(doc.root.get("b"), Some(&Value::Int(i64::MIN)));
    assert_eq!(doc.root.get("d"), Some(&Value::Float(5e-324)));
    for src in [
        &b"a = 9223372036854775808\n"[..],
        b"a = 012\n",
        b"a = 1e400\n",
        b"a = 1e-400\n",
        b"a = 1.\n",
    ] {
        let (line, c) = refusal(src);
        assert!(
            line == 1 && is_other(&c),
            "{} -> {line} {c}",
            String::from_utf8_lossy(src)
        );
    }
    assert_eq!(refusal(b"a = +nan\n"), (1, Construct::Nan));
    assert_eq!(refusal(b"a = -0x1\n"), (1, Construct::NonDecimalInteger));
}

#[test]
fn string_and_line_edges() {
    for src in [
        &b"s = \"\\e\"\n"[..],
        b"s = \"a\x01b\"\n",
        b"s = \"open\n",
        b"\xef\xbb\xbfa = 1\n",
        b"a = 1\rb = 2\n",
        b"a = 1 b = 2\n",
        b"a = true # \x01\n",
    ] {
        let (line, c) = refusal(src);
        assert!(
            line == 1 && is_other(&c),
            "{:?} -> {line} {c}",
            String::from_utf8_lossy(src)
        );
    }
    let doc = parse(
        "inline",
        "s = 'tab\there'\nu = \"\\U0001F332\"\n".as_bytes(),
    )
    .unwrap_or_else(|v| panic!("{v}"));
    assert_eq!(doc.root.get("s"), Some(&Value::Str("tab\there".to_owned())));
    assert_eq!(doc.root.get("u"), Some(&Value::Str("🌲".to_owned())));
}
