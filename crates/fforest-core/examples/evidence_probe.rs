//! BD-733 E2E probe: §36.1 EvidenceOutcome, KillAssessment, BandEvidence classifier,
//! edge KATs, FMT-GATEREC-1 wire digests, and programs.toml spelling validation.
//! Emits 9 canonical NDJSON lines to stdout. Exits 0 iff all 9 pass, 8 otherwise.

use fforest_core::{
    canonical::{self, Value, obj},
    evidence_outcome::{
        BandEvidence, EvidenceOutcome, KILL_ASSESSMENT_DOMAIN, KillAssessment, SUPPORT_DOMAIN,
        classify, default_practical_band, support_digest,
    },
    ids::{Digest32, KillId},
    sha256::sha256,
    units::{Interval, Ratio},
};

fn emit(
    step: &str,
    input: &str,
    expected: &str,
    observed: &str,
    ok: bool,
    exit_code: u8,
) -> bool {
    let line = canonical::encode(&obj([
        ("bead", Value::str("BD-733")),
        ("exit_code", Value::Int(i128::from(exit_code))),
        ("expected", Value::str(expected)),
        ("input_sha256", Value::str(sha256(input.as_bytes()).to_string())),
        ("observed", Value::str(observed)),
        ("step", Value::str(step)),
        ("verdict", Value::str(if ok { "pass" } else { "fail" })),
    ]))
    .expect("valid probe ndjson");
    println!("{}", String::from_utf8(line).expect("utf-8"));
    ok
}

fn iv(a: i64, b: i64, c: i64, d: i64) -> Interval<Ratio> {
    Interval::new(Ratio::new(a, b).unwrap(), Ratio::new(c, d).unwrap()).unwrap()
}

fn ev(interval: Interval<Ratio>, ctrl: bool, mech: bool, data: bool) -> BandEvidence {
    BandEvidence {
        interval,
        band: default_practical_band(),
        controls_usable: ctrl,
        mechanism_valid: mech,
        data_available: data,
    }
}

fn main() {
    let mut ok = true;

    // 1. KA-SURF-EVIDENCE useful: [3/50, 1/10] -> ConfirmedUseful + support digest
    let e1 = ev(iv(3, 50, 1, 10), true, true, true);
    let o1 = classify(&e1);
    let d1 = support_digest(&e1).unwrap();
    let d1_want = Digest32::derive(SUPPORT_DOMAIN, &canonical::to_bytes(&e1).unwrap());
    ok &= emit(
        "ka_surf_evidence_useful",
        "[3/50,1/10]",
        &format!("ConfirmedUseful support={d1_want}"),
        &format!("{o1} support={d1}"),
        o1 == EvidenceOutcome::ConfirmedUseful && d1 == d1_want,
        0,
    );

    // 2. KA-SURF-EVIDENCE insufficient: [-1/25, 3/25] -> InsufficientEvidence
    let o2 = classify(&ev(iv(-1, 25, 3, 25), true, true, true));
    ok &= emit(
        "ka_surf_evidence_insufficient",
        "[-1/25,3/25]",
        "InsufficientEvidence",
        o2.as_str(),
        o2 == EvidenceOutcome::InsufficientEvidence,
        0,
    );

    // 3. KA-SURF-EVIDENCE equivalent: [-1/50, 1/50] -> PracticallyEquivalent
    let o3 = classify(&ev(iv(-1, 50, 1, 50), true, true, true));
    ok &= emit(
        "ka_surf_evidence_equivalent",
        "[-1/50,1/50]",
        "PracticallyEquivalent",
        o3.as_str(),
        o3 == EvidenceOutcome::PracticallyEquivalent,
        0,
    );

    // 4. Harmful: [-3/20, -3/50] -> ConfirmedHarmful
    let o4 = classify(&ev(iv(-3, 20, -3, 50), true, true, true));
    ok &= emit(
        "band_harmful",
        "[-3/20,-3/50]",
        "ConfirmedHarmful",
        o4.as_str(),
        o4 == EvidenceOutcome::ConfirmedHarmful,
        0,
    );

    // 5. B3D-WP-01b-25 closed-band edge KATs
    let k1 = classify(&ev(iv(1, 20, 1, 10), true, true, true));
    let k2 = classify(&ev(iv(-1, 20, 1, 20), true, true, true));
    let k3 = classify(&ev(iv(-1, 10, -1, 20), true, true, true));
    let k4 = classify(&ev(iv(50_001, 1_000_000, 1, 10), true, true, true));
    let ok5 = k1 == EvidenceOutcome::InsufficientEvidence
        && k2 == EvidenceOutcome::PracticallyEquivalent
        && k3 == EvidenceOutcome::InsufficientEvidence
        && k4 == EvidenceOutcome::ConfirmedUseful;
    ok &= emit(
        "edge_kats_closed_band",
        "[1/20,1/10],[-1/20,1/20],[-1/10,-1/20],[50001/1000000,1/10]",
        "InsufficientEvidence,PracticallyEquivalent,InsufficientEvidence,ConfirmedUseful",
        &format!("{k1},{k2},{k3},{k4}"),
        ok5,
        0,
    );

    // 6. Precedence: InvalidMechanism first, BlockedByData second (even with useful interval)
    let o6a = classify(&ev(iv(3, 50, 1, 10), false, false, false));
    let o6b = classify(&ev(iv(3, 50, 1, 10), false, true, true));
    let o6c = classify(&ev(iv(3, 50, 1, 10), true, true, false));
    let ok6 = o6a == EvidenceOutcome::InvalidMechanism
        && o6a.blocks_evidence_use()
        && o6b == EvidenceOutcome::BlockedByData
        && o6c == EvidenceOutcome::BlockedByData
        && !o6b.blocks_evidence_use();
    ok &= emit(
        "precedence_invalid_then_blocked",
        "mech=false,ctrl=false,data=false",
        "InvalidMechanism(blocks=true),BlockedByData,BlockedByData",
        &format!("{o6a}(blocks={}),{o6b},{o6c}", o6a.blocks_evidence_use()),
        ok6,
        0,
    );

    // 7. KillAssessment round-trip with null unknown cost/value & FMT-GATEREC-1/kill-assessment digest
    let ka = KillAssessment {
        kill: KillId("KILL-SURF-ERGO".into()),
        outcome: EvidenceOutcome::ConfirmedUseful,
        support: d1,
        material_band: None,
        additional_evidence_cost: None,
        research_option_value: None,
        disposition: Digest32([0x77; 32]),
        reentry: None,
    };
    let ka_bytes = canonical::to_bytes(&ka).unwrap();
    let ka_rt = canonical::from_bytes::<KillAssessment>(&ka_bytes).unwrap();
    let ka_dig = ka.digest().unwrap();
    let ka_want = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &ka_bytes);
    let ka_str = std::str::from_utf8(&ka_bytes).unwrap();
    let ok7 = ka_rt == ka
        && ka_dig == ka_want
        && ka_str.contains("\"additional_evidence_cost\":null")
        && ka_str.contains("\"research_option_value\":null");
    ok &= emit(
        "kill_assessment_wire_and_null_unknowns",
        "KillAssessment(KILL-SURF-ERGO)",
        &format!("roundtrip=true digest={ka_want}"),
        &format!("roundtrip={} digest={ka_dig}", ka_rt == ka),
        ok7,
        0,
    );

    // 8. Six exact programs.toml [[outcome]] spellings accepted; unknown rejected
    let all_six = EvidenceOutcome::ALL
        .iter()
        .all(|o| o.as_str().parse::<EvidenceOutcome>() == Ok(*o));
    let bad_rejected = ["useful", "confirmed_useful", "Useful", ""]
        .iter()
        .all(|s| s.parse::<EvidenceOutcome>().is_err());
    ok &= emit(
        "programs_outcome_spelling_validation",
        "6_valid+4_invalid",
        "all_six=true bad_rejected=true",
        &format!("all_six={all_six} bad_rejected={bad_rejected}"),
        all_six && bad_rejected,
        0,
    );

    // 9. Consequence lookup covers all 6 outcomes and only InvalidMechanism blocks evidence use
    let cons_ok = EvidenceOutcome::ALL
        .iter()
        .all(|o| !o.consequence().is_empty() && (o.blocks_evidence_use() == (*o == EvidenceOutcome::InvalidMechanism)));
    ok &= emit(
        "consequence_table_and_blocks_use",
        "EvidenceOutcome::ALL",
        "all_6_nonempty_and_only_invalid_blocks=true",
        &format!("ok={cons_ok}"),
        cons_ok,
        0,
    );

    if !ok {
        std::process::exit(8);
    }
}
