#![forbid(unsafe_code)]
//! Integration tests for `BD-146` (`KILL-GEO-1` month-9 checkpoint, `B3D-WP-04-86`, `-87`,
//! `-112`, `B3D-WP-06b-01`). Implements all 14 spec-named tests.

#[path = "common/mod.rs"]
mod common;
#[path = "kill_geo_1_support/mod.rs"]
mod kill_geo_1_support;

use std::collections::BTreeMap;

use fforest_core::canonical::{self, Value};
use fforest_core::cas;
use fforest_core::evidence_outcome::{EvidenceOutcome, KILL_ASSESSMENT_DOMAIN};
use fforest_core::ids::{AoaId, Digest32, LandbaseId, Principal, SessionId};
use fforest_core::refusal::REF_240;
use fforest_core::time::ForestTime;
use fforest_core::units::EvidenceClass;
use fforest_landbase::{Producer, encode};
use kill_geo_1_support::{
    GateRecordInput, GateVerdict, KILL_GEO_1_GATES, KILL_GEO_1_ID, evaluate_kill_geo_1,
    verify_oracle_fallback, write_decision_entry_once,
};

const CUTOFF_US: i64 = 1_800_000_000_000_000;
const BEFORE_US: i64 = 1_790_000_000_000_000;
const AFTER_US: i64 = 1_810_000_000_000_000;

fn author() -> Principal {
    Principal::Agent {
        program: "kill-geo-1-test".to_owned(),
        model: "m2".to_owned(),
        version: "1".to_owned(),
        session: SessionId::new("kill-geo-1-test").expect("session"),
    }
}

fn oracle_id() -> LandbaseId {
    LandbaseId(Digest32::derive("TEST/fs1-oracle", b"sabine-pine-fs1"))
}

fn four_records(verdicts: [GateVerdict; 4]) -> Vec<GateRecordInput> {
    KILL_GEO_1_GATES
        .iter()
        .zip(verdicts)
        .map(|(&g, v)| {
            GateRecordInput::signed(
                g,
                "M2",
                "m2-month9",
                1,
                "build-host-1",
                v,
                ForestTime::from_micros(BEFORE_US),
            )
        })
        .collect()
}

#[test]
fn kill_not_fired_when_all_four_pass() {
    let recs = four_records([GateVerdict::Pass; 4]);
    let dec = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("all pass");
    assert!(!dec.fired);
    assert_eq!(dec.outcome, EvidenceOutcome::ConfirmedUseful);
    assert!(dec.assessment.reentry.is_none());
}

#[test]
fn kill_fires_on_fail() {
    let recs = four_records([
        GateVerdict::Pass,
        GateVerdict::Fail,
        GateVerdict::Pass,
        GateVerdict::Pass,
    ]);
    let dec = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("one fail");
    assert!(dec.fired);
    assert_eq!(dec.outcome, EvidenceOutcome::ConfirmedHarmful);
    assert!(dec.assessment.reentry.is_some());
}

#[test]
fn kill_fires_on_pending() {
    let recs = four_records([
        GateVerdict::Pass,
        GateVerdict::Pass,
        GateVerdict::Pending,
        GateVerdict::Pass,
    ]);
    let dec = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("one pending");
    assert!(dec.fired);
    assert_eq!(dec.outcome, EvidenceOutcome::BlockedByData);
}

#[test]
fn kill_fires_on_indeterminate() {
    let recs = four_records([
        GateVerdict::Pass,
        GateVerdict::Pass,
        GateVerdict::Pass,
        GateVerdict::Indeterminate,
    ]);
    let dec = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("one indeterminate");
    assert!(dec.fired);
    assert_eq!(dec.outcome, EvidenceOutcome::InsufficientEvidence);
}

#[test]
fn kill_fires_on_missing_record() {
    let mut recs = four_records([GateVerdict::Pass; 4]);
    recs.pop(); // Drop GATE-LB-04
    let dec = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("missing record");
    assert!(dec.fired);
    assert_eq!(dec.outcome, EvidenceOutcome::BlockedByData);
}

#[test]
fn kill_missing_record_counts_pending() {
    // 1. One missing + three Pass => BlockedByData.
    let mut recs = four_records([GateVerdict::Pass; 4]);
    recs.remove(2); // Drop GATE-GEO-03
    let dec = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("missing counts pending");
    assert_eq!(dec.outcome, EvidenceOutcome::BlockedByData);
    assert_eq!(dec.gate_verdicts["GATE-GEO-03"], (None, GateVerdict::Pending));

    // 2. One missing + one Fail => ConfirmedHarmful (Fail outranks Pending).
    let mut recs2 = four_records([
        GateVerdict::Fail,
        GateVerdict::Pass,
        GateVerdict::Pass,
        GateVerdict::Pass,
    ]);
    recs2.remove(3); // Drop GATE-LB-04
    let dec2 = evaluate_kill_geo_1(
        &recs2,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("fail outranks missing");
    assert_eq!(dec2.outcome, EvidenceOutcome::ConfirmedHarmful);
}

#[test]
fn not_applicable_record_refused_240() {
    let recs = four_records([
        GateVerdict::NotApplicable,
        GateVerdict::Pass,
        GateVerdict::Pass,
        GateVerdict::Pass,
    ]);
    let err = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect_err("NotApplicable must be refused 240");
    assert_eq!(err.code(), REF_240);
}

#[test]
fn kill_ignores_records_after_month_9() {
    // GATE-GEO-01 failed before month 9, then got a late Pass after month 9: checkpoint still fires!
    let mut recs = four_records([
        GateVerdict::Fail,
        GateVerdict::Pass,
        GateVerdict::Pass,
        GateVerdict::Pass,
    ]);
    recs.push(GateRecordInput::signed(
        "GATE-GEO-01",
        "M2",
        "m2-month9",
        2,
        "build-host-1",
        GateVerdict::Pass,
        ForestTime::from_micros(AFTER_US),
    ));
    let dec = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("ignore post-cutoff");
    assert!(dec.fired);
    assert_eq!(dec.outcome, EvidenceOutcome::ConfirmedHarmful);
}

#[test]
fn kill_outcome_precedence() {
    let cutoff = ForestTime::from_micros(CUTOFF_US);
    // Fail + Pending => ConfirmedHarmful
    let r1 = four_records([
        GateVerdict::Fail,
        GateVerdict::Pending,
        GateVerdict::Indeterminate,
        GateVerdict::Pass,
    ]);
    assert_eq!(
        evaluate_kill_geo_1(&r1, cutoff, oracle_id(), "2026-12-29", &author())
            .unwrap()
            .outcome,
        EvidenceOutcome::ConfirmedHarmful
    );

    // Pending + Indeterminate => BlockedByData
    let r2 = four_records([
        GateVerdict::Pass,
        GateVerdict::Pending,
        GateVerdict::Indeterminate,
        GateVerdict::Pass,
    ]);
    assert_eq!(
        evaluate_kill_geo_1(&r2, cutoff, oracle_id(), "2026-12-29", &author())
            .unwrap()
            .outcome,
        EvidenceOutcome::BlockedByData
    );

    // Indeterminate alone => InsufficientEvidence
    let r3 = four_records([
        GateVerdict::Pass,
        GateVerdict::Pass,
        GateVerdict::Indeterminate,
        GateVerdict::Pass,
    ]);
    assert_eq!(
        evaluate_kill_geo_1(&r3, cutoff, oracle_id(), "2026-12-29", &author())
            .unwrap()
            .outcome,
        EvidenceOutcome::InsufficientEvidence
    );

    // Four Pass => ConfirmedUseful with reentry = None
    let r4 = four_records([GateVerdict::Pass; 4]);
    let d4 = evaluate_kill_geo_1(&r4, cutoff, oracle_id(), "2026-12-29", &author()).unwrap();
    assert_eq!(d4.outcome, EvidenceOutcome::ConfirmedUseful);
    assert!(d4.assessment.reentry.is_none());
}

#[test]
fn kill_assessment_fields() {
    let recs = four_records([
        GateVerdict::Fail,
        GateVerdict::Pass,
        GateVerdict::Pass,
        GateVerdict::Pass,
    ]);
    let dec = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("eval");
    assert_eq!(dec.assessment.kill.as_str(), KILL_GEO_1_ID);
    assert_eq!(
        dec.assessment_digest,
        Digest32::derive(KILL_ASSESSMENT_DOMAIN, &dec.assessment_bytes)
    );
    assert_eq!(
        dec.assessment.support,
        cas::root(&dec.support_bytes).expect("support cas root")
    );
    assert!(dec.assessment.material_band.is_none());
    assert!(dec.assessment.additional_evidence_cost.is_none());
    assert!(dec.assessment.research_option_value.is_none());
    assert_eq!(dec.assessment.disposition, dec.decision_entry_root);
    assert!(dec.assessment.reentry.is_some());
}

#[test]
fn decision_log_entry_shape() {
    let recs = four_records([GateVerdict::Pass; 4]);
    let dec = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("eval");
    let val = canonical::decode(&dec.decision_entry_bytes).expect("canonical P-8 decision entry");
    let Value::Object(entries) = &val else {
        panic!("expected P-8 object");
    };
    let keys: Vec<&str> = entries.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "author",
            "bead",
            "date",
            "id",
            "inputs",
            "outcome",
            "subject",
            "supersedes"
        ]
    );
    assert_eq!(val.get("bead"), Some(&Value::str("BD-146")));
    assert_eq!(val.get("supersedes"), Some(&Value::Null));

    // Verify inputs are strictly sorted unique hex digests.
    let Value::Array(inputs) = val.get("inputs").expect("inputs") else {
        panic!("expected inputs array");
    };
    let strs: Vec<&str> = inputs.iter().map(|v| v.as_str().expect("str")).collect();
    for w in strs.windows(2) {
        assert!(w[0].as_bytes() < w[1].as_bytes(), "inputs must be strictly sorted unique");
    }

    // Write once succeeds; second write to the same path refuses 240.
    let mut store = BTreeMap::new();
    let p = "docs/delivery/decisions/2026-12-29-kill-geo-1.json";
    write_decision_entry_once(&mut store, p, &dec.decision_entry_bytes).expect("first write");
    let err = write_decision_entry_once(&mut store, p, &dec.decision_entry_bytes)
        .expect_err("second write to same path must refuse 240");
    assert_eq!(err.code(), REF_240);
}

#[test]
fn forged_record_refused_240() {
    let mut recs = four_records([GateVerdict::Pass; 4]);
    // Tamper body bytes without updating GateRecordId -> must refuse 240!
    recs[0].body_bytes.push(b' ');
    let err = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect_err("forged record must refuse 240");
    assert_eq!(err.code(), REF_240);
}

#[test]
fn fallback_verified_oracle_transferred() {
    let mut a = common::build_lb1_min_artifact();
    a.manifest.producer = Producer::ExternalOracle {
        tool: "gdal".to_owned(),
        version: "3.9.0".to_owned(),
    };
    for r in &mut a.tables.areas {
        r.area.class = EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0; 32])),
        };
    }
    let sealed = encode(&a).expect("encode oracle");
    let (tool, version) =
        verify_oracle_fallback(&sealed.bytes, &sealed.id).expect("oracle fallback verified");
    assert_eq!(tool, "gdal");
    assert_eq!(version, "3.9.0");

    // Negative check: an FforestGeo artifact is NOT a valid oracle-lane fallback (240).
    let geo_sealed = common::build_lb1_min_sealed();
    let err = verify_oracle_fallback(&geo_sealed.bytes, &geo_sealed.id)
        .expect_err("fforest-geo must not pass oracle fallback check");
    assert_eq!(err.code(), REF_240);
}

#[test]
fn kill_assessment_digest_stable() {
    let recs = four_records([
        GateVerdict::Fail,
        GateVerdict::Pending,
        GateVerdict::Pass,
        GateVerdict::Pass,
    ]);
    let d1 = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("eval 1");
    let d2 = evaluate_kill_geo_1(
        &recs,
        ForestTime::from_micros(CUTOFF_US),
        oracle_id(),
        "2026-12-29",
        &author(),
    )
    .expect("eval 2");
    assert_eq!(d1.assessment_bytes, d2.assessment_bytes);
    assert_eq!(d1.assessment_digest, d2.assessment_digest);
    assert_eq!(d1.assessment.digest().expect("digest"), d1.assessment_digest);
}
