//! BD-030 e2e probe (`ids_probe`): exercises `fforest_core::{ids,sha256,authz,data_contract}`
//! with zero `std::{env,fs,net,time}` capabilities (INV-CX-1).
//! Reads one step name from stdin and exits 0 on pass or the refusal's exit code on expected failure.
#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::authz::{Label, LabelTier, StatutoryFlag, WorldKind};
use fforest_core::data_contract::{
    AllowedUse, LicenceJoinError, LicenceSet, LicenceTierKey, SourceObligation,
};
use fforest_core::ids::{
    Anchor, AnchorError, CELL_EVID, CELL_FCST, CELL_OBL, Digest32, IdError, IdGrammar, LedgerCell,
    Sha256, TenantId, expect_kind, load_id_rows, parse_typed, resolve_digest_prefix,
};
use fforest_core::canonical::{Value, encode, obj};
use fforest_core::refusal::RefusalCode;
use fforest_core::sha256::sha256;

const IDS_TOML: &str = include_str!("../../../registries/ids.toml");

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn run_step(step: &str) -> (u8, String) {
    let rows = match load_id_rows(IDS_TOML) {
        Ok(r) => r,
        Err(e) => return (8, format!("load_id_rows failed: {e:?}")),
    };
    match step {
        "parse_each_kind" => {
            let mut count = 0usize;
            for r in rows.iter().filter(|r| r.prefix.is_some()) {
                let body = match r.grammar {
                    IdGrammar::Hex => "0123456789abcdef".repeat(4),
                    IdGrammar::Slug => "syn-tenant".to_owned(),
                    IdGrammar::Key => "retained-key-1".to_owned(),
                    IdGrammar::Uint => "42".to_owned(),
                };
                let s = format!("{}-{body}", r.prefix.as_deref().unwrap());
                match parse_typed(&s, &rows).and_then(|p| expect_kind(&p, &r.type_name).map(|_| p)) {
                    Ok(_) => count += 1,
                    Err(e) => return (2, format!("parse {s}: {e:?}")),
                }
            }
            (0, format!("parsed={count}"))
        }
        "wrong_kind" => {
            let s = format!("C-{}", "11".repeat(32));
            let p = parse_typed(&s, &rows).expect("valid C- id");
            let err = expect_kind(&p, "ForecastId").unwrap_err();
            if err.code() == RefusalCode(110) {
                (2, format!("FFOREST-REF-110 {err:?}"))
            } else {
                (8, format!("unexpected: {err:?}"))
            }
        }
        "short_digest" => {
            let a = Digest32([0x11; 32]);
            let err = resolve_digest_prefix("11111111111", &[a]).unwrap_err();
            if matches!(err, IdError::TooShort { digits: 11 }) && err.code() == RefusalCode(110) {
                (2, format!("FFOREST-REF-110 {err:?}"))
            } else {
                (8, format!("unexpected: {err:?}"))
            }
        }
        "ambiguous_digest" => {
            let a = Digest32([0x11; 32]);
            let mut b = a;
            b.0[31] = 0x22;
            let err = resolve_digest_prefix("111111111111", &[a, b]).unwrap_err();
            if matches!(err, IdError::Ambiguous { matches: 2 }) && err.code() == RefusalCode(110) {
                (2, format!("FFOREST-REF-110 {err:?}"))
            } else {
                (8, format!("unexpected: {err:?}"))
            }
        }
        "ids_toml_dup_prefix" => {
            let bad = "[[id]]\ntype_name = \"ClaimId\"\nstorage = \"digest\"\ngrammar = \"hex\"\nprefix = \"C\"\n\
                       [[id]]\ntype_name = \"OtherId\"\nstorage = \"digest\"\ngrammar = \"hex\"\nprefix = \"C\"\n";
            let err = load_id_rows(bad).unwrap_err();
            if err.code() == RefusalCode(218) {
                (8, format!("FFOREST-REF-218 {err:?}"))
            } else {
                (2, format!("unexpected: {err:?}"))
            }
        }
        "ids_toml_explain_without_prefix" => {
            let bad = "[[id]]\ntype_name = \"ClaimId\"\nstorage = \"digest\"\ngrammar = \"hex\"\nexplain = \"claim why\"\n";
            let err = load_id_rows(bad).unwrap_err();
            if err.code() == RefusalCode(218) {
                (8, format!("FFOREST-REF-218 {err:?}"))
            } else {
                (2, format!("unexpected: {err:?}"))
            }
        }
        "anchor_golden_empty" => {
            let enc = Anchor::default().encode();
            let hex = hex_bytes(&enc);
            if hex == "00000000" && Anchor::decode(&enc).is_ok() {
                (0, format!("empty={hex}"))
            } else {
                (8, format!("unexpected empty anchor: {hex}"))
            }
        }
        "anchor_golden_sorted" => {
            let a = Anchor::new(vec![
                (CELL_EVID, 0x0807060504030201, Digest32([0xaa; 32])),
                (CELL_FCST, 7, Digest32([0xbb; 32])),
                (CELL_OBL, u64::MAX, Digest32([0xcc; 32])),
            ])
            .expect("valid anchor");
            let enc = a.encode();
            let back = Anchor::decode(&enc).expect("decode");
            if enc.len() == 130 && back == a {
                (0, format!("len=130 digest={}", a.digest().to_hex()))
            } else {
                (8, format!("unexpected sorted anchor len={}", enc.len()))
            }
        }
        "anchor_reject_order" => {
            let err = Anchor::new(vec![
                (CELL_OBL, 1, Digest32([0xaa; 32])),
                (CELL_EVID, 1, Digest32([0xbb; 32])),
            ])
            .unwrap_err();
            if matches!(err, AnchorError::OutOfOrder { .. }) && err.code() == RefusalCode(218) {
                (8, format!("FFOREST-REF-218 {err:?}"))
            } else {
                (2, format!("unexpected: {err:?}"))
            }
        }
        "anchor_reject_duplicate" => {
            let err = Anchor::new(vec![
                (CELL_EVID, 1, Digest32([0xaa; 32])),
                (CELL_EVID, 2, Digest32([0xbb; 32])),
            ])
            .unwrap_err();
            if matches!(err, AnchorError::Duplicate { .. }) && err.code() == RefusalCode(218) {
                (8, format!("FFOREST-REF-218 {err:?}"))
            } else {
                (2, format!("unexpected: {err:?}"))
            }
        }
        "anchor_reject_short" => {
            let err = Anchor::decode(&[1, 0, 0, 0, 1, 0]).unwrap_err();
            if err.code() == RefusalCode(218) {
                (8, format!("FFOREST-REF-218 {err:?}"))
            } else {
                (2, format!("unexpected: {err:?}"))
            }
        }
        "anchor_reject_trailing" => {
            let err = Anchor::decode(&[0, 0, 0, 0, 0]).unwrap_err();
            if matches!(err, AnchorError::Trailing { extra: 1 }) && err.code() == RefusalCode(218) {
                (8, format!("FFOREST-REF-218 {err:?}"))
            } else {
                (2, format!("unexpected: {err:?}"))
            }
        }
        "anchor_reject_cell0" => {
            let mut bytes = Anchor::new(vec![(CELL_EVID, 3, Digest32([1; 32]))])
                .unwrap()
                .encode();
            bytes[4..6].copy_from_slice(&0u16.to_le_bytes());
            let err = Anchor::decode(&bytes).unwrap_err();
            if err.code() == RefusalCode(218) {
                (8, format!("FFOREST-REF-218 {err:?}"))
            } else {
                (2, format!("unexpected: {err:?}"))
            }
        }
        "ledger_cell_unlisted_cli" => {
            let err = "9".parse::<LedgerCell>().unwrap_err();
            if err.code() == RefusalCode(110) {
                (2, format!("FFOREST-REF-110 {err:?}"))
            } else {
                (8, format!("unexpected: {err:?}"))
            }
        }
        "sha256_fips_abc" => {
            let hex = sha256(b"abc").to_hex();
            if hex == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" {
                (0, format!("sha256(abc)={hex}"))
            } else {
                (8, format!("wrong sha256: {hex}"))
            }
        }
        "world_join_table" => {
            let t = TenantId::new("syn-a").unwrap();
            let r = WorldKind::Real { tenant: t.clone() };
            let s = WorldKind::Shadow { tenant: t };
            if r.join(&r).is_some() && s.join(&s).is_some() && r.join(&s).is_none() {
                (0, "Real+Real=Some Shadow+Shadow=Some Shadow+Real=None".into())
            } else {
                (8, "world_join_table mismatch".into())
            }
        }
        "label_join" => {
            let mut a = Label::public();
            a.tier = LabelTier::Internal;
            a.statutory.insert(StatutoryFlag::FiaTpoProtected);
            let mut b = Label::public();
            b.tier = LabelTier::Mnpi;
            b.statutory.insert(StatutoryFlag::ParcelPiiStripped);
            let j = a.join(&b).expect("join");
            if j.tier == LabelTier::Mnpi && j.statutory.len() == 2 {
                (0, "tier=Mnpi statutory=2".into())
            } else {
                (8, format!("unexpected label join: {j:?}"))
            }
        }
        "licence_conflict" => {
            let mk = |ver: &str| SourceObligation {
                terms_sha256: Sha256([0x11; 32]),
                terms_version: ver.into(),
                tier: LicenceTierKey::T2,
                uses: BTreeSet::from([AllowedUse::Ingest]),
                isolation: None,
                notice: None,
                entitlement: None,
                lineage: vec![],
            };
            let mut a = LicenceSet::empty();
            a.sources.insert("s1".into(), mk("v1"));
            let mut b = LicenceSet::empty();
            b.sources.insert("s1".into(), mk("v2"));
            match a.join(&b) {
                Err(LicenceJoinError::ConflictingObligation { source_id }) if source_id == "s1" => {
                    (7, "ConflictingObligation(s1)".into())
                }
                other => (8, format!("unexpected licence_conflict: {other:?}")),
            }
        }
        "l01_vector" => {
            let hex = Digest32::derive("BLAKE3 2019-12-27 16:29:52 test vectors context", b"").to_hex();
            if hex == "2cc39783c223154fea8dfb7c1b1660f2ac2dcbd1c1de8277b0b0dd39b7e50d7d" {
                (0, format!("l01={hex}"))
            } else {
                (8, format!("wrong l01 vector: {hex}"))
            }
        }
        other => (2, format!("unknown ids_probe step: {other}")),
    }
}

fn run_all() -> ExitCode {
    let cases: [(&str, u8, &str, &str); 19] = [
        ("parse_each_kind", 0, "parsed=22", "exit 0, all 22 prefixed id kinds parsed"),
        ("wrong_kind", 2, "FFOREST-REF-110", "exit 2, FFOREST-REF-110 on wrong kind"),
        ("short_digest", 2, "FFOREST-REF-110", "exit 2, FFOREST-REF-110 on 11-digit digest"),
        ("ambiguous_digest", 2, "FFOREST-REF-110", "exit 2, FFOREST-REF-110 on ambiguous 12-digit prefix"),
        ("ids_toml_dup_prefix", 8, "FFOREST-REF-218", "exit 8, FFOREST-REF-218 on duplicate prefix"),
        ("ids_toml_explain_without_prefix", 8, "FFOREST-REF-218", "exit 8, FFOREST-REF-218 on explain without prefix"),
        ("anchor_golden_empty", 0, "empty=00000000", "exit 0, empty FMT-ANCHOR-1 is 00000000"),
        ("anchor_golden_sorted", 0, "len=130", "exit 0, 3-row sorted FMT-ANCHOR-1 is 130 bytes"),
        ("anchor_reject_order", 8, "FFOREST-REF-218", "exit 8, FFOREST-REF-218 on unsorted anchor"),
        ("anchor_reject_duplicate", 8, "FFOREST-REF-218", "exit 8, FFOREST-REF-218 on duplicate cell"),
        ("anchor_reject_short", 8, "FFOREST-REF-218", "exit 8, FFOREST-REF-218 on short anchor"),
        ("anchor_reject_trailing", 8, "FFOREST-REF-218", "exit 8, FFOREST-REF-218 on trailing bytes"),
        ("anchor_reject_cell0", 8, "FFOREST-REF-218", "exit 8, FFOREST-REF-218 on cell 0"),
        ("ledger_cell_unlisted_cli", 2, "FFOREST-REF-110", "exit 2, FFOREST-REF-110 on unlisted LedgerCell 9"),
        ("sha256_fips_abc", 0, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", "exit 0, FIPS 180-4 sha256(abc)"),
        ("world_join_table", 0, "Shadow+Real=None", "exit 0, NL-10 WorldKind join table"),
        ("label_join", 0, "tier=Mnpi statutory=2", "exit 0, Label::join semilattice"),
        ("licence_conflict", 7, "ConflictingObligation(s1)", "exit 7, ConflictingObligation on mismatched terms"),
        ("l01_vector", 0, "2cc39783c223154fea8dfb7c1b1660f2ac2dcbd1c1de8277b0b0dd39b7e50d7d", "exit 0, L-01 BLAKE3 derive_key vector"),
    ];
    let mut failed = false;
    for (step, want_rc, needle, expected) in cases {
        let (rc, msg) = run_step(step);
        let ok = rc == want_rc && msg.contains(needle);
        if !ok {
            failed = true;
        }
        let line = obj([
            ("bead", Value::str("BD-030")),
            ("exit_code", Value::Int(i128::from(rc))),
            ("expected", Value::str(expected)),
            ("input_sha256", Value::str(sha256(step.as_bytes()).to_hex())),
            ("observed", Value::str(msg)),
            ("step", Value::str(step)),
            ("verdict", Value::str(if ok { "pass" } else { "fail" })),
        ]);
        println!(
            "{}",
            String::from_utf8(encode(&line).expect("encode")).expect("utf8")
        );
    }
    if failed { ExitCode::from(8) } else { ExitCode::SUCCESS }
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("ids_probe: stdin read failed");
        return ExitCode::from(5);
    }
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed == "all" || trimmed == "--all" {
        return run_all();
    }
    let (code, msg) = run_step(trimmed);
    if code == 0 {
        println!("{msg}");
    } else {
        eprintln!("{msg}");
    }
    ExitCode::from(code)
}
