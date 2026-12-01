//! BD-022 e2e: the committed `registries/card_conventions.toml` against the golden, then the string-level basis
//! fixture with the row removed (FFOREST-REF-531) and restored (`"Moisture.DryBasis"`, 10,800 MPa at 12%). Each step
//! prints one `CARDCONV-E2E <json>` line carrying `input_hex`, the bytes of the registry file the step used;
//! `bash e2e/card_conventions.sh` replaces it with `input_sha256` and collects the lines into
//! `${E2E_LOG_DIR:-target/e2e}/card_conventions.ndjson`. The test fails when any step fails.

use fforest_core::card_conventions::{
    CARD_CONVENTIONS_TOML, CardBasisUnmapped, CardConventionRow, basis_for, load_card_conventions,
    to_canonical,
};

const PACK: &str = "spruce-sitka-fpl-gtr282";
const AXIS: &str = "moisture_content";

/// `registries/card_conventions.toml` as committed, embedded: fforest-core is S0, whose tests read no files at run
/// time (INV-CX-1, B3D-WP-00-33; `include_bytes!` is always allowed).
const COMMITTED: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../registries/card_conventions.toml"
));

fn fixture(name: &str) -> Vec<u8> {
    let bytes: &[u8] = match name {
        "golden.toml" => include_bytes!("fixtures/card_conventions/golden.toml"),
        "sitka_manifest_line10.tsv" => {
            include_bytes!("fixtures/card_conventions/sitka_manifest_line10.tsv")
        }
        "sitka_moe.tsv" => include_bytes!("fixtures/card_conventions/sitka_moe.tsv"),
        other => panic!("no embedded fixture `{other}`"),
    };
    bytes.to_vec()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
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

/// The basis fixture (string table `sitka_moe.tsv`): the 12% bending MOE under the registered basis.
fn moe_at_12(rows: &[CardConventionRow]) -> Result<Option<String>, CardBasisUnmapped> {
    let basis = basis_for(rows, PACK, AXIS)?;
    let table = String::from_utf8(fixture("sitka_moe.tsv")).unwrap();
    Ok(table.lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        (f[0] == basis && f[5] == "modulus_of_elasticity_bending")
            .then(|| format!("{} {}", f[6], f[7]))
    }))
}

fn emit(step: &str, input: &[u8], expected: &str, observed: &str, pass: bool, code: i32) -> bool {
    println!(
        "CARDCONV-E2E {{\"bead\":\"BD-022\",\"step\":{},\"input_hex\":\"{}\",\"expected\":{},\"observed\":{},\
         \"verdict\":\"{}\",\"exit_code\":{code}}}",
        json_str(step),
        hex(input),
        json_str(expected),
        json_str(observed),
        if pass { "pass" } else { "fail" },
    );
    pass
}

#[test]
fn card_conventions_e2e() {
    assert_eq!(CARD_CONVENTIONS_TOML, "registries/card_conventions.toml");
    let committed = COMMITTED.to_vec();
    let golden = fixture("golden.toml");
    let mut ok = true;

    // 1. The committed registry loads and re-encodes to the golden's canonical bytes.
    let rows = load_card_conventions(&committed);
    let canon = rows.as_ref().map(|r| to_canonical(r));
    let pass = canon.as_ref().is_ok_and(|c| *c == golden);
    let observed = match &canon {
        Ok(c) => format!(
            "canonical {} bytes, {}",
            c.len(),
            if pass {
                "equal to the golden"
            } else {
                "differ"
            }
        ),
        Err(e) => e.to_string(),
    };
    ok &= emit(
        "registry_round_trips_golden",
        &committed,
        "canonical bytes equal golden.toml",
        &observed,
        pass,
        0,
    );

    // 2. The row removed: the basis fixture returns 531.
    let text = String::from_utf8(committed.clone()).unwrap();
    let removed = committed[..text.find("[[convention]]").unwrap()].to_vec();
    let rows = load_card_conventions(&removed).unwrap();
    let (observed, pass, code) = match moe_at_12(&rows) {
        Err(e) => (e.to_string(), e.code() == 531, e.exit()),
        Ok(v) => (format!("selected {v:?}"), false, 0),
    };
    ok &= emit(
        "basis_fixture_without_row",
        &removed,
        "FFOREST-REF-531 CardBasisUnmapped",
        &observed,
        pass,
        code,
    );

    // 3. The row restored: dry basis, 10,800 MPa at 12%.
    let rows = load_card_conventions(&committed).unwrap();
    let basis = basis_for(&rows, PACK, AXIS).map(str::to_owned);
    let moe = moe_at_12(&rows);
    let pass = basis.as_deref() == Ok("Moisture.DryBasis")
        && moe
            .as_ref()
            .is_ok_and(|v| v.as_deref() == Some("10800 MPa"));
    let observed = format!("basis {basis:?}; 12% MOE {moe:?}");
    ok &= emit(
        "basis_fixture_with_row",
        &committed,
        "basis \"Moisture.DryBasis\"; 12% MOE 10800 MPa",
        &observed,
        pass,
        0,
    );
    assert!(ok, "a BD-022 e2e step failed (see the CARDCONV-E2E lines)");
}
