//! FMT-DRIFT-1 decoding; the record/probe verification itself is tested in `verbs::tests` (drift_output_*).

use super::*;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/verbs")
            .join(name),
    )
    .expect(name)
}

#[test]
fn record_and_probe_round_trip_to_their_bytes() {
    let (r, p) = (fixture("drift_record.json"), fixture("drift_probe.json"));
    let rec = decode_record(&r).expect("record");
    assert_eq!(p8::encode(&record_json(&rec)).expect("p8"), r);
    assert_eq!(
        p8::encode(&probe_json(&decode_probe(&p).expect("probe"))).expect("p8"),
        p
    );
    assert_eq!(
        (rec.quarter, rec.moves.len(), rec.moves[0].kind),
        (1, 3, MoveKind::NewTag)
    );
}

#[test]
fn repin_decision_round_trips() {
    let mut rec = decode_record(&fixture("drift_record.json")).expect("record");
    rec.moves[0].decision = DriftDecision::RePin {
        rows: vec!["FF-ASUP-00".into()],
        gates: vec!["ab".repeat(32)],
        reason: "admitted".into(),
    };
    let bytes = p8::encode(&record_json(&rec)).expect("p8");
    assert_eq!(decode_record(&bytes).expect("decodes"), rec);
}

#[test]
fn malformed_records_refused() {
    let r = String::from_utf8(fixture("drift_record.json")).expect("utf-8");
    let cases = [
        (
            r.replacen("\"NewTag\"", "\"Moved\"", 1),
            "record move 1 `kind` \"Moved\" is not a MoveKind",
        ),
        (
            r.replacen("\"quarter\":1", "\"quarter\":1,\"zone\":2", 1),
            "record has keys [at, moves, probe, quarter, zone]",
        ),
        (
            r.replacen("\"probe\":\"9d", "\"probe\":\"9D", 1),
            "record `probe` \"9D",
        ),
        (
            r.replacen("{\"NoOp\":", "{\"Hold\":", 1),
            "record move 1 `decision` is not {\"NoOp\":…} or {\"RePin\":…}",
        ),
        (
            r.replacen("{\"anchor\"", " {\"anchor\"", 1),
            "FFOREST-REF-218 DigestMismatch: P-8 byte",
        ),
    ];
    for (text, needle) in cases {
        let e = decode_record(text.as_bytes()).expect_err(needle);
        assert!(e.contains(needle), "{e} / {needle}");
    }
}

#[test]
fn at_and_quarter_checked() {
    let p = decode_probe(&fixture("drift_probe.json")).expect("probe");
    let mut rec = decode_record(&fixture("drift_record.json")).expect("record");
    rec.at = "2026-11-30 00:00:00".into();
    rec.quarter = 0;
    let f = verify(&rec, &p);
    assert!(
        f.iter()
            .any(|m| m.contains("not RFC 3339 UTC to the second")),
        "{f:?}"
    );
    assert!(f.iter().any(|m| m.contains("`quarter` is 0")), "{f:?}");
}
