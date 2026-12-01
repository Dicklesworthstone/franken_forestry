//! FMT-CARDCONV-1 unit tests (BD-022). The fixtures under `crates/fforest-core/tests/fixtures/card_conventions/` record the
//! pinned FrankenSim bytes so no clone is needed: `sitka_manifest_line10.tsv` is line 10 of
//! `data/matdb/seed-v1/spruce-sitka-fpl-gtr282/manifest.tsv` and `sitka_moe.tsv` holds lines 49, 61 and 64 of its
//! `properties.tsv`, both at FF-SIM-00 `f2cc89fb856c8a187c5ff93f786ab399ffb9fa87` (`git show <pin>:<path> | sed -n 10p`).

use super::*;

const PACK: &str = "spruce-sitka-fpl-gtr282";
const AXIS: &str = "moisture_content";

/// `registries/card_conventions.toml` as committed, embedded: fforest-core is S0, whose tests read no files at run
/// time (INV-CX-1, B3D-WP-00-33; `include_bytes!` is always allowed). `committed_path_is_the_constant` binds this path
/// to CARD_CONVENTIONS_TOML.
const COMMITTED: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../registries/card_conventions.toml"
));

fn fixture(name: &str) -> Vec<u8> {
    let bytes: &[u8] = match name {
        "golden.toml" => include_bytes!("../../tests/fixtures/card_conventions/golden.toml"),
        "sitka_manifest_line10.tsv" => {
            include_bytes!("../../tests/fixtures/card_conventions/sitka_manifest_line10.tsv")
        }
        "sitka_moe.tsv" => include_bytes!("../../tests/fixtures/card_conventions/sitka_moe.tsv"),
        other => panic!("no embedded fixture `{other}`"),
    };
    bytes.to_vec()
}

#[test]
fn committed_path_is_the_constant() {
    assert_eq!(CARD_CONVENTIONS_TOML, "registries/card_conventions.toml");
}

fn golden() -> Vec<u8> {
    fixture("golden.toml")
}

fn row(pack: &str, axis: &str, basis: &str, citation: &str) -> CardConventionRow {
    CardConventionRow {
        pack: pack.to_owned(),
        axis: axis.to_owned(),
        basis: basis.to_owned(),
        citation: citation.to_owned(),
    }
}

fn toml_row(pack: &str, axis: &str, basis: &str, citation: &str) -> String {
    format!(
        "[[convention]]\npack = \"{pack}\"\naxis = \"{axis}\"\nbasis = \"{basis}\"\ncitation = \"{citation}\"\n"
    )
}

fn malformed_reason(bytes: &[u8]) -> String {
    match load_card_conventions(bytes) {
        Err(RegistryError::Malformed { reason, .. }) => reason,
        other => panic!("expected a malformed-row refusal, got {other:?}"),
    }
}

/// The string-level basis fixture: the Sitka MOE entries keyed by basis string (`sitka_moe.tsv`: basis, the
/// properties.tsv line number, then that line's tab-separated fields). Returns the selected value and unit.
fn moe_at_12(rows: &[CardConventionRow]) -> Result<Option<String>, CardBasisUnmapped> {
    let basis = basis_for(rows, PACK, AXIS)?;
    let table = String::from_utf8(fixture("sitka_moe.tsv")).unwrap();
    Ok(table.lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        (f[0] == basis && f[5] == "modulus_of_elasticity_bending")
            .then(|| format!("{} {}", f[6], f[7]))
    }))
}

#[test]
fn m0_golden_one_row() {
    let rows = load_card_conventions(&golden()).unwrap();
    assert_eq!(
        rows,
        vec![row(
            PACK,
            AXIS,
            "Moisture.DryBasis",
            "spruce-sitka-fpl-gtr282/manifest.tsv:10"
        )]
    );
}

#[test]
fn m0_golden_round_trips_bytes() {
    let g = golden();
    assert_eq!(to_canonical(&load_card_conventions(&g).unwrap()), g);
    assert_eq!(
        registry::to_canonical(&registry::parse("golden.toml", &g).unwrap()),
        g,
        "BD-028 canonical form"
    );
    // The committed registry is the golden under a header comment.
    let committed = COMMITTED.to_vec();
    assert_eq!(to_canonical(&load_card_conventions(&committed).unwrap()), g);
}

#[test]
fn axis_is_manifest_line_10_byte_for_byte() {
    let line = String::from_utf8(fixture("sitka_manifest_line10.tsv")).unwrap();
    assert_eq!(
        line,
        "axis\tmoisture_content\tmoisture_content\tdimensional\n"
    );
    let f: Vec<&str> = line.trim_end_matches('\n').split('\t').collect();
    assert_eq!(
        (f[0], f[3]),
        ("axis", "dimensional"),
        "a dimensional moisture axis (§32.6 S-1)"
    );
    let rows = load_card_conventions(&golden()).unwrap();
    assert_eq!(rows[0].axis.as_bytes(), f[1].as_bytes());
}

#[test]
fn round_trips_pack_axis_basis_citation() {
    let base = row("pack-a", "axis_a", "Dimensional", "pack-a/manifest.tsv:3");
    let variants = [
        row("pack-b", "axis_a", "Dimensional", "pack-b/manifest.tsv:3"),
        row("pack-a", "axis_b", "Dimensional", "pack-a/manifest.tsv:3"),
        row(
            "pack-a",
            "axis_a",
            "Gravity.AtMoisture.3/25",
            "pack-a/manifest.tsv:3",
        ),
        row("pack-a", "axis_a", "Dimensional", "pack-a/manifest.tsv:41"),
    ];
    for r in std::iter::once(&base).chain(&variants) {
        let bytes = to_canonical(std::slice::from_ref(r));
        assert_eq!(load_card_conventions(&bytes).unwrap(), vec![r.clone()]);
        let text = toml_row(&r.pack, &r.axis, &r.basis, &r.citation);
        assert_eq!(bytes, text.as_bytes(), "keys in FMT-CARDCONV-1 order");
    }
}

#[test]
fn citation_format_pack_manifest_line() {
    for good in [
        "p/manifest.tsv:1",
        "p/manifest.tsv:10",
        "p/manifest.tsv:999",
    ] {
        assert!(
            load_card_conventions(toml_row("p", "a", "Dimensional", good).as_bytes()).is_ok(),
            "{good}"
        );
    }
    for bad in [
        "p/manifest.tsv:0",
        "p/manifest.tsv:-1",
        "p/manifest.tsv:010",
        "p/manifest.tsv:",
        "p/manifest.tsv:1x",
        "p/properties.tsv:10",
        "q/manifest.tsv:10",
        "manifest.tsv:10",
        "p/manifest.tsv",
    ] {
        let reason = malformed_reason(toml_row("p", "a", "Dimensional", bad).as_bytes());
        assert!(
            reason.contains("is not \"p/manifest.tsv:<line>\" with a positive line"),
            "{bad}: {reason}"
        );
    }
}

#[test]
fn duplicate_pack_axis_refused() {
    let text = toml_row("p", "a", "Dimensional", "p/manifest.tsv:1")
        + &toml_row("p", "a", "Moisture.WetBasis", "p/manifest.tsv:2");
    let e = load_card_conventions(text.as_bytes()).unwrap_err();
    assert_eq!(e.code(), None);
    assert!(
        e.to_string()
            .contains("row 2: duplicate (pack, axis) = (`p`, `a`)"),
        "{e}"
    );
    let other_axis = toml_row("p", "a", "Dimensional", "p/manifest.tsv:1")
        + &toml_row("p", "b", "Dimensional", "p/manifest.tsv:2");
    assert_eq!(
        load_card_conventions(other_axis.as_bytes()).unwrap().len(),
        2
    );
}

#[test]
fn unknown_basis_string_refused() {
    for bad in [
        "Moisture(DryBasis)",
        "Moisture.Dry",
        "moisture.drybasis",
        "DryBasis",
        "Gravity.AtMoisture",
        "Gravity.AtMoisture.12/100",
        "Gravity.AtMoisture.3/0",
        "Gravity.AtMoisture.03/25",
        "Gravity.AtMoisture.-3/25",
        "Gravity.AtMoisture.0.12",
        "",
    ] {
        let reason = malformed_reason(toml_row("p", "a", bad, "p/manifest.tsv:1").as_bytes());
        assert!(
            reason.contains("is not one of the six dotted spellings"),
            "{bad:?}: {reason}"
        );
    }
}

#[test]
fn all_six_basis_spellings_accepted() {
    for good in [
        "Dimensional",
        "Gravity.Basic",
        "Gravity.OvenDryVolume",
        "Gravity.AtMoisture.3/25",
        "Moisture.WetBasis",
        "Moisture.DryBasis",
    ] {
        let rows =
            load_card_conventions(toml_row("p", "a", good, "p/manifest.tsv:1").as_bytes()).unwrap();
        assert_eq!(rows[0].basis, good);
    }
    assert!(is_basis("Gravity.AtMoisture.0/1") && is_basis("Gravity.AtMoisture.1/1"));
}

#[test]
fn inline_table_refused_527() {
    let text = "[[convention]]\npack = \"p\"\naxis = { name = \"a\" }\nbasis = \"Dimensional\"\ncitation = \"p/manifest.tsv:1\"\n";
    let e = load_card_conventions(text.as_bytes()).unwrap_err();
    assert_eq!(e.code(), Some(527));
    assert!(matches!(e, RegistryError::Subset(_)));
    assert!(
        e.to_string().starts_with(
            "FFOREST-REF-527 RegistryOutsideSubset: registries/card_conventions.toml:3:"
        ),
        "{e}"
    );
    // Other row defects carry no code: unknown key, missing key, non-string value, a key outside [[convention]].
    for (text, needle) in [
        (toml_row("p", "a", "Dimensional", "p/manifest.tsv:1") + "note = \"x\"\n", "`note` is not an FMT-CARDCONV-1 field"),
        ("[[convention]]\npack = \"p\"\naxis = \"a\"\nbasis = \"Dimensional\"\n".to_owned(), "missing `citation`"),
        ("[[convention]]\npack = \"p\"\naxis = 1\nbasis = \"Dimensional\"\ncitation = \"p/manifest.tsv:1\"\n".to_owned(), "`axis` must be a string"),
        ("version = 1\n".to_owned(), "top-level `version` is not FMT-CARDCONV-1"),
    ] {
        assert!(malformed_reason(text.as_bytes()).contains(needle), "{needle}");
    }
}

#[test]
fn loader_takes_bytes_not_paths() {
    // The argument is the registry's bytes: a path string is just a document outside FMT-CARDCONV-1.
    let as_path = CARD_CONVENTIONS_TOML.as_bytes();
    assert!(load_card_conventions(as_path).is_err());
    let loader: fn(&[u8]) -> Result<Vec<CardConventionRow>, RegistryError> = load_card_conventions;
    assert_eq!(
        loader(b"").unwrap(),
        Vec::new(),
        "empty bytes: an empty registry"
    );
}

#[test]
fn basis_for_missing_row_returns_531() {
    let e = basis_for(&[], PACK, AXIS).unwrap_err();
    assert_eq!((e.code(), e.exit()), (531, 3));
    assert_eq!(
        e,
        CardBasisUnmapped {
            pack: PACK.to_owned(),
            axis: AXIS.to_owned()
        }
    );
    let msg = e.to_string();
    assert!(msg.starts_with("FFOREST-REF-531 CardBasisUnmapped: pack `spruce-sitka-fpl-gtr282` axis `moisture_content`"), "{msg}");
}

#[test]
fn basis_for_registered_row_dry_basis() {
    let rows = load_card_conventions(&golden()).unwrap();
    assert_eq!(basis_for(&rows, PACK, AXIS), Ok("Moisture.DryBasis"));
}

#[test]
fn basis_for_exact_match_only() {
    let rows = load_card_conventions(&golden()).unwrap();
    for (pack, axis) in [
        ("spruce-sitka", AXIS),
        ("spruce-sitka-fpl-gtr282x", AXIS),
        ("SPRUCE-SITKA-FPL-GTR282", AXIS),
        (PACK, "moisture"),
        (PACK, "Moisture_Content"),
        (PACK, "moisture_content "),
        (AXIS, PACK),
    ] {
        assert_eq!(
            basis_for(&rows, pack, axis).unwrap_err().code(),
            531,
            "{pack} {axis}"
        );
    }
}

#[test]
fn basis_fixture_without_row_531() {
    let committed = COMMITTED.to_vec();
    let text = String::from_utf8(committed).unwrap();
    let removed = &text[..text.find("[[convention]]").unwrap()];
    let rows = load_card_conventions(removed.as_bytes()).unwrap();
    assert!(rows.is_empty());
    assert_eq!(moe_at_12(&rows).unwrap_err().code(), 531);
}

#[test]
fn basis_fixture_with_row_moe_10800_mpa() {
    let committed = COMMITTED.to_vec();
    let rows = load_card_conventions(&committed).unwrap();
    assert_eq!(basis_for(&rows, PACK, AXIS), Ok("Moisture.DryBasis"));
    assert_eq!(
        moe_at_12(&rows).unwrap().as_deref(),
        Some("10800 MPa"),
        "the 12% MOE (properties.tsv:49)"
    );
    // The basis string is load-bearing: a wet-basis registration selects no dry-basis entry.
    let wet = vec![row(
        PACK,
        AXIS,
        "Moisture.WetBasis",
        "spruce-sitka-fpl-gtr282/manifest.tsv:10",
    )];
    assert_eq!(moe_at_12(&wet).unwrap(), None);
    // The table holds the three pinned lines (properties.tsv:49, 61, 64): 10800 MPa, 8500 MPa green, M_p 27 %.
    let table = String::from_utf8(fixture("sitka_moe.tsv")).unwrap();
    let values: Vec<(String, String)> = table
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f[1].to_owned(), format!("{} {}", f[6], f[7]))
        })
        .collect();
    assert_eq!(
        values,
        [("49", "10800 MPa"), ("61", "8500 MPa"), ("64", "27 %")]
            .map(|(a, b)| (a.to_owned(), b.to_owned()))
            .to_vec()
    );
}

/// For any set of distinct (pack, axis) rows, `basis_for` returns a row's basis iff that exact pair is present.
#[test]
fn property_basis_for_iff_present() {
    let names = ["a", "b", "ab", "A"];
    let bases = FIXED_BASES;
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..500 {
        let mut rows: Vec<CardConventionRow> = Vec::new();
        for p in names {
            for a in names {
                if next() % 3 == 0 {
                    let basis = bases[(next() % 5) as usize];
                    rows.push(row(
                        p,
                        a,
                        basis,
                        &format!("{p}/manifest.tsv:{}", next() % 50 + 1),
                    ));
                }
            }
        }
        let loaded = load_card_conventions(&to_canonical(&rows)).unwrap();
        assert_eq!(loaded, rows);
        for p in names {
            for a in names {
                let want = rows
                    .iter()
                    .find(|r| r.pack == p && r.axis == a)
                    .map(|r| r.basis.as_str());
                match basis_for(&loaded, p, a) {
                    Ok(b) => assert_eq!(Some(b), want),
                    Err(e) => assert!(want.is_none() && e.code() == 531),
                }
            }
        }
    }
}
