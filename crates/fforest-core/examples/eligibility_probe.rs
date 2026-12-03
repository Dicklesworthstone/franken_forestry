//! BD-734 E2E probe: §28.4 S0 RealEligibility, FMT-REALELIG-1 wire/scope digests,
//! all denial code-table cells (308/319/325/213/114), step ordering, and Shadow/Replay/Trial consumers.
//! Emits 12 canonical NDJSON lines to stdout. Exits 0 iff all 12 pass, 8 otherwise.

use fforest_core::{
    authz::{
        AnchoredTime, EligibilityDecision, EligibilityScope, EligibilitySubject, EligibilityUse,
        EligibilityVerdict, FMT_REALELIG_DOMAIN, FMT_REALELIG_SCOPE_DOMAIN, RealEligibility,
        WorldKind, check_eligibility, check_eligibility_traced,
    },
    canonical::{self, Value, obj},
    ids::{
        Anchor, AnchorPoint, AnchorRef, CELL_EVID, ClaimId, Digest32, FamilyDigest, HostId,
        PersonId, Principal, RoleId, TenantId, TruthCommitment, WorldId,
    },
    refusal,
    sha256::sha256,
    time::ForestTime,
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
        ("bead", Value::str("BD-734")),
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

fn t(s: &str) -> TenantId {
    TenantId::new(s).unwrap()
}
fn at(secs: i64) -> AnchoredTime {
    AnchoredTime {
        at: ForestTime::from_micros(secs * 1_000_000),
        witness: Some(Digest32([0x55; 32])),
    }
}
fn human() -> Principal {
    Principal::Human {
        person: PersonId("owner-1".into()),
        role: RoleId("owner".into()),
    }
}

fn main() {
    let mut ok = true;
    let w_real = WorldKind::Real { tenant: t("p-alpha") };
    let w_shadow = WorldKind::Shadow { tenant: t("p-alpha") };
    let w_shadow_other = WorldKind::Shadow { tenant: t("p-beta") };
    let anchor = Anchor::new(vec![(CELL_EVID, 1, Digest32([0xaa; 32]))]).unwrap();
    let w_replay = WorldKind::Replay {
        as_of: AnchorRef::new(AnchorPoint::new(ForestTime::EPOCH, anchor, None)),
    };
    let w_sim = WorldKind::Sim {
        world: WorldId(Digest32([0x01; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([1; 32])),
            Digest32([2; 32]),
            vec![],
            HostId::new("sealer-1").unwrap(),
        )
        .unwrap(),
    };

    let sc_data = EligibilityScope {
        tenant: t("p-alpha"),
        purpose: "shadow-ingest".into(),
        subject: EligibilitySubject::Snapshot(Digest32([1; 32])),
    };
    let sc_claim = EligibilityScope {
        tenant: t("p-alpha"),
        purpose: "valuation".into(),
        subject: EligibilitySubject::Claim(ClaimId(Digest32([2; 32]))),
    };
    let sc_act = EligibilityScope {
        tenant: t("p-alpha"),
        purpose: "trial-release".into(),
        subject: EligibilitySubject::TrialIntent(Digest32([3; 32])),
    };
    let sd = sc_data.digest().unwrap();
    let sc = sc_claim.digest().unwrap();
    let sa = sc_act.digest().unwrap();

    let d_data = EligibilityDecision {
        kind: RealEligibility::RealSourceData,
        scope: sd,
        world: w_real.clone(),
        basis: Digest32([0x33; 32]),
        approved_by: human(),
        expires_at: at(1_000),
        verdict: EligibilityVerdict::Eligible,
    };
    let d_claim = EligibilityDecision {
        kind: RealEligibility::RealOutcomeClaim,
        scope: sc,
        ..d_data.clone()
    };
    let d_act = EligibilityDecision {
        kind: RealEligibility::RealAction,
        scope: sa,
        ..d_data.clone()
    };

    // 1. Three golden FMT-REALELIG-1 records round-trip & match domain digests.
    let mut g_ok = true;
    for d in [&d_data, &d_claim, &d_act] {
        let bytes = canonical::to_bytes(d).unwrap();
        let rt = canonical::from_bytes::<EligibilityDecision>(&bytes).unwrap();
        let dig = d.digest().unwrap();
        g_ok &= rt == *d && dig == Digest32::derive(FMT_REALELIG_DOMAIN, &bytes);
    }
    let sd_want = Digest32::derive(FMT_REALELIG_SCOPE_DOMAIN, &canonical::to_bytes(&sc_data).unwrap());
    g_ok &= sd == sd_want;
    ok &= emit(
        "three_goldens_and_scope_domain",
        "RealSourceData+RealOutcomeClaim+RealAction",
        "all_3_roundtrip_and_domain_digests_match=true",
        &format!("ok={g_ok} data_digest={}", d_data.digest().unwrap()),
        g_ok,
        0,
    );

    let base_use = |kind: RealEligibility, scope: Digest32, world: &'static WorldKind| -> EligibilityUse<'static> {
        // unreachable helper placeholder
        let _ = (kind, scope, world);
        unreachable!()
    };
    let _ = base_use;
    let mk_use = |kind: RealEligibility, scope: Digest32, world| EligibilityUse {
        kind,
        scope,
        world,
        implicit_real: false,
        effect: kind == RealEligibility::RealAction,
        now: at(500),
        rights_current: true,
        revoked: false,
        deployment_open: true,
        decision_grade: kind == RealEligibility::RealOutcomeClaim,
        within_tolerance: Some(true),
        evidence_synthetic: false,
        signer_verified: Some(true),
        approver_authorized: Some(true),
    };

    // 2. Read-only Shadow & Replay consumers admit RealSourceData for same tenant (B3D-WP-19-03).
    let v_sh = check_eligibility(&d_data, &mk_use(RealEligibility::RealSourceData, sd, &w_shadow));
    let v_rp = check_eligibility(&d_data, &mk_use(RealEligibility::RealSourceData, sd, &w_replay));
    ok &= emit(
        "consumer_readonly_shadow_and_replay",
        "RealSourceData->Shadow(p-alpha)+Replay",
        "Eligible,Eligible",
        &format!("{v_sh:?},{v_rp:?}"),
        v_sh == EligibilityVerdict::Eligible && v_rp == EligibilityVerdict::Eligible,
        0,
    );

    // 3. Other-tenant Shadow -> 319; Sim/Real use world -> 308 (B3D-FINAL-24).
    let v_oth = check_eligibility(&d_data, &mk_use(RealEligibility::RealSourceData, sd, &w_shadow_other));
    let v_sim = check_eligibility(&d_data, &mk_use(RealEligibility::RealSourceData, sd, &w_sim));
    let v_rl = check_eligibility(&d_data, &mk_use(RealEligibility::RealSourceData, sd, &w_real));
    let ok3 = v_oth == EligibilityVerdict::Denied(refusal::code(319))
        && v_sim == EligibilityVerdict::Denied(refusal::code(308))
        && v_rl == EligibilityVerdict::Denied(refusal::code(308));
    ok &= emit(
        "source_data_world_and_tenant_denials",
        "Shadow(p-beta),Sim,Real",
        "319,308,308",
        &format!("{v_oth:?},{v_sim:?},{v_rl:?}"),
        ok3,
        7,
    );

    // 4. Implicit Real refuses 308.
    let mut u_imp = mk_use(RealEligibility::RealOutcomeClaim, sc, &w_real);
    u_imp.implicit_real = true;
    let v4 = check_eligibility(&d_claim, &u_imp);
    ok &= emit(
        "implicit_real_308",
        "implicit_real=true",
        "Denied(308)",
        &format!("{v4:?}"),
        v4 == EligibilityVerdict::Denied(refusal::code(308)),
        7,
    );

    // 5. Data-only record never admits RealOutcomeClaim (319) or RealAction effect (325).
    let mut u_c = mk_use(RealEligibility::RealOutcomeClaim, sd, &w_shadow);
    u_c.effect = false;
    let v5a = check_eligibility(&d_data, &u_c);
    let mut u_a = mk_use(RealEligibility::RealAction, sd, &w_shadow);
    u_a.effect = true;
    let v5b = check_eligibility(&d_data, &u_a);
    ok &= emit(
        "data_only_never_admits_other_kinds",
        "RealSourceData->Claim(319),ActionEffect(325)",
        "Denied(319),Denied(325)",
        &format!("{v5a:?},{v5b:?}"),
        v5a == EligibilityVerdict::Denied(refusal::code(319))
            && v5b == EligibilityVerdict::Denied(refusal::code(325)),
        7,
    );

    // 6. Signature/approver missing or false -> 319 (claim) / 325 (action).
    let mut u_sig = mk_use(RealEligibility::RealOutcomeClaim, sc, &w_real);
    u_sig.signer_verified = None;
    let v6a = check_eligibility(&d_claim, &u_sig);
    let mut u_app = mk_use(RealEligibility::RealAction, sa, &w_real);
    u_app.approver_authorized = Some(false);
    let v6b = check_eligibility(&d_act, &u_app);
    ok &= emit(
        "signer_and_approver_guards",
        "signer=None,approver=false",
        "Denied(319),Denied(325)",
        &format!("{v6a:?},{v6b:?}"),
        v6a == EligibilityVerdict::Denied(refusal::code(319))
            && v6b == EligibilityVerdict::Denied(refusal::code(325)),
        7,
    );

    // 7. Consumer trial release admits exact bound intent, denies different intent (325).
    let v7a = check_eligibility(&d_act, &mk_use(RealEligibility::RealAction, sa, &w_real));
    let v7b = check_eligibility(&d_act, &mk_use(RealEligibility::RealAction, Digest32([9; 32]), &w_real));
    ok &= emit(
        "consumer_trial_release_exact_scope",
        "RealAction(bound vs changed intent)",
        "Eligible,Denied(325)",
        &format!("{v7a:?},{v7b:?}"),
        v7a == EligibilityVerdict::Eligible
            && v7b == EligibilityVerdict::Denied(refusal::code(325)),
        0,
    );

    // 8. Expiry (now >= expires_at) -> 319 (claim) / 325 (action).
    let mut u_ex_c = mk_use(RealEligibility::RealOutcomeClaim, sc, &w_real);
    u_ex_c.now = at(1_000);
    let v8a = check_eligibility(&d_claim, &u_ex_c);
    let mut u_ex_a = mk_use(RealEligibility::RealAction, sa, &w_real);
    u_ex_a.now = at(1_001);
    let v8b = check_eligibility(&d_act, &u_ex_a);
    ok &= emit(
        "expiry_guards_319_and_325",
        "now>=expires_at",
        "Denied(319),Denied(325)",
        &format!("{v8a:?},{v8b:?}"),
        v8a == EligibilityVerdict::Denied(refusal::code(319))
            && v8b == EligibilityVerdict::Denied(refusal::code(325)),
        7,
    );

    // 9. Rights lapsed / revoked / deployment closed -> 319 / 325.
    let mut u_r = mk_use(RealEligibility::RealOutcomeClaim, sc, &w_real);
    u_r.revoked = true;
    let v9a = check_eligibility(&d_claim, &u_r);
    let mut u_d = mk_use(RealEligibility::RealAction, sa, &w_real);
    u_d.deployment_open = false;
    let v9b = check_eligibility(&d_act, &u_d);
    ok &= emit(
        "rights_revoked_and_deployment_closed",
        "revoked=true,deployment_open=false",
        "Denied(319),Denied(325)",
        &format!("{v9a:?},{v9b:?}"),
        v9a == EligibilityVerdict::Denied(refusal::code(319))
            && v9b == EligibilityVerdict::Denied(refusal::code(325)),
        7,
    );

    // 10. Decision-grade RealOutcomeClaim without WithinTolerance -> 213.
    let mut u_cal = mk_use(RealEligibility::RealOutcomeClaim, sc, &w_real);
    u_cal.within_tolerance = Some(false);
    let v10 = check_eligibility(&d_claim, &u_cal);
    ok &= emit(
        "outcome_claim_within_tolerance_213",
        "within_tolerance=Some(false)",
        "Denied(213)",
        &format!("{v10:?}"),
        v10 == EligibilityVerdict::Denied(refusal::code(213)),
        3,
    );

    // 11. Synthetic relabelled evidence -> 114.
    let mut u_syn = mk_use(RealEligibility::RealOutcomeClaim, sc, &w_real);
    u_syn.evidence_synthetic = true;
    let v11 = check_eligibility(&d_claim, &u_syn);
    ok &= emit(
        "synthetic_relabelled_114",
        "evidence_synthetic=true",
        "Denied(114)",
        &format!("{v11:?}"),
        v11 == EligibilityVerdict::Denied(refusal::code(114)),
        3,
    );

    // 12. Two-failure ordering: expired + missing WithinTolerance -> 319 first, trace has 213.
    let mut u_ord = mk_use(RealEligibility::RealOutcomeClaim, sc, &w_real);
    u_ord.now = at(1_000);
    u_ord.within_tolerance = None;
    let (v12, tr12) = check_eligibility_traced(&d_claim, &u_ord);
    let ok12 = v12 == EligibilityVerdict::Denied(refusal::code(319))
        && tr12 == vec![refusal::code(319), refusal::code(213)];
    ok &= emit(
        "two_failure_step_order_traced",
        "expired+no_within_tolerance",
        "Denied(319) trace=[319,213]",
        &format!("{v12:?} trace={tr12:?}"),
        ok12,
        7,
    );

    if !ok {
        std::process::exit(8);
    }
}
