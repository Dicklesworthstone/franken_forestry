//! Integration tests for `BD-220` / `ff-bd-220-j407`: `DecisionCard` (`FMT-DECCARD-1`),
//! headline KA, dominance KA, weighted SSD, tail KA, slate freeze, and golden round-trip.

use std::collections::BTreeSet;

use fforest_core::data_contract::{
    CaptureCosts, CaptureMechanism, CaptureParty, CvarLimit, MandateKind, ObjectiveAmount,
    ObjectiveDenominator, ObjectiveUnit, ObjectiveValue, RiskPreference, ValueBridge,
    ValueBridgeInput,
};
use fforest_core::ids::{
    CardId, ClaimId, ClaimRef, Digest32, EstimatorId, GateId, GateRef, MeasurementId,
    ObligationRef, PolicyRef, QuoteBookId, RealizationSetId, RightsBundleRef, RoleId,
};
use fforest_core::money::{
    FaUnitRef, Financing, Money, MoneyBasis, MoneyBasisId, PriceLevel, TaxBasis,
};
use fforest_core::refusal;
use fforest_core::time::ForestTime;
use fforest_core::units::{Color, EvidenceClass, Interval, Ratio};
use fforest_growth::inventory::voi::{VoiEstimate, VoiVerdict, VoiWhy};
use fforest_market::market::WorldConditionId;
use fforest_market::value::cards::{
    AltId, AltKind, Alternative, AlternativeDraws, CardBuildGuard, CardTier, DecisionCard,
    DecisionCardDraft, DominanceFlag, EstimatorPath, Headline, HeadlineChoice,
    MAX_ONE_SCREEN_SUMMARY_BYTES, NextExperiment, PricingMode, RegretTable, ReleasePath,
    TailField, card_refusal_matches, compute_slate_digest, evaluate_slate_headline,
    exact_var_and_cvar, render_one_screen_summary, ssd_dominates,
};

fn r(n: i64, d: i64) -> Ratio {
    Ratio::new(n, d).expect("ratio")
}

fn usd(cents: i128) -> Money {
    Money {
        mantissa: cents,
        unit: FaUnitRef {
            code: "USD".to_owned(),
            version: 1,
        },
        basis: MoneyBasisId(Digest32([0x11; 32])),
    }
}

fn claim(seed: u8) -> ClaimRef {
    ClaimRef {
        id: ClaimId(Digest32([seed; 32])),
        assessment: Some(Digest32([seed.wrapping_add(1); 32])),
    }
}

fn build_ka_draft(tier: CardTier, next_exp: NextExperiment) -> DecisionCardDraft {
    let alts = vec![
        Alternative {
            id: AltId("do_nothing".to_owned()),
            kind: AltKind::DoNothing,
            recourse: PolicyRef(Digest32([0x01; 32])),
            obligations: vec![],
            rights_retained: vec![RightsBundleRef(Digest32([0x02; 32]))],
        },
        Alternative {
            id: AltId("buy_cruise".to_owned()),
            kind: AltKind::BuyEvidence(MeasurementId::new("cruise-20plot").expect("meas")),
            recourse: PolicyRef(Digest32([0x03; 32])),
            obligations: vec![],
            rights_retained: vec![RightsBundleRef(Digest32([0x04; 32]))],
        },
        Alternative {
            id: AltId("alt_c".to_owned()),
            kind: AltKind::Plan,
            recourse: PolicyRef(Digest32([0x05; 32])),
            obligations: vec![ObligationRef(Digest32([0x06; 32]))],
            rights_retained: vec![RightsBundleRef(Digest32([0x07; 32]))],
        },
    ];
    let slate = compute_slate_digest(&alts);
    let zero = usd(0);
    let vb = ValueBridge::new(ValueBridgeInput {
        baseline: Digest32([0x51; 32]),
        mechanism: CaptureMechanism::DeliveredSale,
        physical: claim(0x52),
        total_surplus: usd(100_000),
        owner_allocation: usd(100_000),
        owner_cash: usd(100_000),
        costs_and_risk: CaptureCosts {
            implementation: usd(10_000),
            transaction: zero.clone(),
            working_capital: zero.clone(),
            financing: zero.clone(),
            inventory_exposure: zero.clone(),
            counterparty_risk: zero,
        },
        net_after_costs_and_risk: usd(90_000),
        party_splits: vec![(CaptureParty::Landowner, usd(100_000))],
        capture_evidence: EvidenceClass::ModelledUncalibrated,
    })
    .unwrap();
    let voi = VoiEstimate {
        measurement: MeasurementId::new("cruise-20plot").expect("meas"),
        problem: Digest32([0x31; 32]),
        set: RealizationSetId(Digest32([0x32; 32])),
        size: 20,
        n: 64,
        looks: 1,
        evsi: usd(45_000),
        delay: usd(2_000),
        cost: usd(15_000),
        net: usd(28_000),
        se: usd(3_000),
        degenerate: 0,
        verdict: VoiVerdict::Buy,
    };
    let summary = render_one_screen_summary(
        &CardId::new("CARD-E2E-01").expect("id"),
        &[(AltId("alt_c".to_owned()), ObligationRef(Digest32([0x06; 32])))],
        &[(AltId("alt_c".to_owned()), ReleasePath::Mandate)],
        "Strategic KA slate C@1.0 A@2.0",
        "decision://detail/card-e2e-01",
    );
    DecisionCardDraft {
        id: CardId::new("CARD-E2E-01").expect("id"),
        track: fforest_core::claim::Track::Qualified,
        question: "Sabine Pine stand thinning decision".to_owned(),
        owner: RoleId::new("owner").expect("role"),
        as_known_at: ForestTime::from_micros(1_700_000_000_000_000),
        tier,
        parents: vec![Digest32([0x10; 32])],
        alternatives: alts,
        headline: Headline {
            choice: HeadlineChoice::Chosen(AltId("alt_c".to_owned())),
            ev: claim(0x21),
            cvar: claim(0x22),
            limit: CvarLimit {
                alpha: r(1, 2),
                max_loss: ObjectiveValue {
                    unit: ObjectiveUnit {
                        mandate: MandateKind::Reit,
                        horizon: Interval::new(
                            ForestTime::from_micros(0),
                            ForestTime::from_micros(1_000),
                        )
                        .unwrap(),
                        basis: MoneyBasis {
                            level: PriceLevel::Nominal,
                            tax: TaxBasis::PreTax,
                            financing: Financing::Unlevered,
                        },
                        denominator: ObjectiveDenominator::AggregateEquity,
                    },
                    amount: ObjectiveAmount::Currency(usd(100_000)),
                },
                cohort_ref_shares: None,
            },
            loo_stable: vec![
                (AltId("do_nothing".to_owned()), true),
                (AltId("buy_cruise".to_owned()), true),
                (AltId("alt_c".to_owned()), false),
            ],
            slate,
        },
        gross_opportunity: vec![(AltId("alt_c".to_owned()), claim(0x23))],
        value_bridges: vec![(AltId("alt_c".to_owned()), vb)],
        implementation_cost: vec![(AltId("alt_c".to_owned()), usd(10_000))],
        condition_matrix: vec![],
        dominance_flags: vec![(
            AltId("do_nothing".to_owned()),
            DominanceFlag::SsdDominated {
                by: AltId("alt_c".to_owned()),
            },
        )],
        capital_shadow_price: None,
        regret: RegretTable { rows: vec![] },
        flips: vec![],
        voi: vec![voi],
        next_experiment: Some(next_exp),
        risk_preference: RiskPreference::MinimaxVsStatusQuo,
        tail: TailField::Estimated {
            risk_preference: RiskPreference::MinimaxVsStatusQuo,
            var95: Box::new(claim(0x71)),
            cvar95: Box::new(claim(0x72)),
            breach_prob: Box::new(claim(0x73)),
            bounds: Box::new(claim(0x74)),
            estimator: EstimatorId::new("evt-tail-v1").expect("est"),
        },
        evidence_class: Some(EvidenceClass::ModelledUncalibrated),
        uu: vec![],
        monitors: vec![],
        kill_gates: vec![GateRef::new("GATE-VAL-01").expect("gate")],
        forecasts: vec![],
        blocking_obligations: vec![(
            AltId("alt_c".to_owned()),
            ObligationRef(Digest32([0x06; 32])),
        )],
        required_release_path: vec![(AltId("alt_c".to_owned()), ReleasePath::Mandate)],
        one_screen_summary: summary,
        colour: Color::Estimated {
            estimator: EstimatorId::new("evt-tail-v1").expect("est"),
            dispersion: None,
        },
        signoffs: vec![],
        refusals: vec![],
    }
}

#[test]
fn decision_cards_end_to_end_six_steps_and_ka_controls() {
    let strat = CardTier::Strategic {
        conditions: vec![WorldConditionId(Digest32([0x40; 32]))],
    };
    let voi = VoiEstimate {
        measurement: MeasurementId::new("cruise-20plot").expect("meas"),
        problem: Digest32([0x31; 32]),
        set: RealizationSetId(Digest32([0x32; 32])),
        size: 20,
        n: 64,
        looks: 1,
        evsi: usd(45_000),
        delay: usd(2_000),
        cost: usd(15_000),
        net: usd(28_000),
        se: usd(3_000),
        degenerate: 0,
        verdict: VoiVerdict::Buy,
    };

    // 1. build_strategic + byte-exact FMT-DECCARD-1 roundtrip
    let card_sel = DecisionCard::build(
        build_ka_draft(strat.clone(), NextExperiment::Selected(voi.clone())),
        &CardBuildGuard::default(),
    )
    .unwrap();
    let bytes_sel = card_sel.to_p8_bytes();
    assert_eq!(DecisionCard::from_p8_bytes(&bytes_sel).unwrap(), card_sel);

    // 2. build_quote_unadmitted -> 162/.ref162 (exit 3)
    let q_unadm = CardTier::QuoteHorizon {
        until: ForestTime::from_micros(1_760_000_000_000_000),
        pricing: PricingMode::QuoteBook(QuoteBookId(Digest32([0x88; 32]))),
    };
    let e162 = DecisionCard::build(
        build_ka_draft(q_unadm, NextExperiment::Selected(voi.clone())),
        &CardBuildGuard::default(),
    )
    .unwrap_err();
    assert!(card_refusal_matches(&e162, 162));
    assert_eq!(e162.exit().0, 3);

    // 3. summary <= 4,096 B with blockers first
    assert!(card_sel.one_screen_summary.len() <= MAX_ONE_SCREEN_SUMMARY_BYTES);
    assert!(card_sel.one_screen_summary.starts_with("BLOCKERS=1 RELEASES=1"));

    // 4. stale_parent -> 192/.ref192 (exit 6)
    let e192 = DecisionCard::build(
        build_ka_draft(strat.clone(), NextExperiment::Selected(voi.clone())),
        &CardBuildGuard {
            active_parents: Some(BTreeSet::new()),
            ..CardBuildGuard::default()
        },
    )
    .unwrap_err();
    assert!(card_refusal_matches(&e192, 192));
    assert_eq!(e192.exit().0, 6);

    // 5. missing_baseline -> 195/.ref195 (exit 3)
    let mut d195 = build_ka_draft(strat.clone(), NextExperiment::Selected(voi.clone()));
    d195.alternatives.retain(|a| !matches!(a.kind, AltKind::DoNothing));
    d195.headline.slate = compute_slate_digest(&d195.alternatives);
    let e195 = DecisionCard::build(d195, &CardBuildGuard::default()).unwrap_err();
    assert!(card_refusal_matches(&e195, 195));
    assert_eq!(e195.exit().0, 3);

    // 6. voi_golden: Selected + NoPositiveVoi{Some} round-trip byte-identically
    let card_nopos = DecisionCard::build(
        build_ka_draft(
            strat,
            NextExperiment::NoPositiveVoi {
                reason: "wait_beats_signal".to_owned(),
                best_checked: Some(VoiEstimate {
                    verdict: VoiVerdict::Indeterminate {
                        lo: usd(-500),
                        hi: usd(1_500),
                        why: VoiWhy::ParticleDegenerate,
                    },
                    ..voi
                }),
            },
        ),
        &CardBuildGuard::default(),
    )
    .unwrap();
    let bytes_nopos = card_nopos.to_p8_bytes();
    assert_eq!(DecisionCard::from_p8_bytes(&bytes_nopos).unwrap(), card_nopos);

    // Verify mandate no-estimator 193 and exact tail & weighted SSD KAs.
    let mut d193 = build_ka_draft(
        CardTier::Strategic { conditions: vec![] },
        NextExperiment::NoPositiveVoi {
            reason: "none".to_owned(),
            best_checked: None,
        },
    );
    d193.tail = TailField::Indeterminate {
        risk_preference: RiskPreference::MinimaxVsStatusQuo,
        path: EstimatorPath {
            required_gate: GateId::new("GATE-VAL-01").expect("gate"),
            missing_inputs: vec!["tail_draws".to_owned()],
        },
    };
    let e193 = DecisionCard::build(
        d193,
        &CardBuildGuard {
            mandate_eligible: true,
            ..CardBuildGuard::default()
        },
    )
    .unwrap_err();
    assert!(card_refusal_matches(&e193, 193));
    assert_eq!(e193.exit().0, 3);

    let (var95, cvar95) = exact_var_and_cvar(
        &[r(0, 1), r(1_000_000, 1)],
        &[r(96, 100), r(4, 100)],
        r(95, 100),
    )
    .unwrap();
    assert_eq!(var95, r(0, 1));
    assert_eq!(cvar95, r(800_000, 1));
    assert!(ssd_dominates(&[r(1, 1), r(5, 1)], &[r(0, 1), r(8, 1)], &[r(3, 4), r(1, 4)]).unwrap());
    let h = evaluate_slate_headline(
        &[r(5, 1), r(5, 1), r(5, 1), r(5, 1)],
        &[
            AlternativeDraws {
                id: AltId("A".to_owned()),
                payoffs: vec![r(2, 1), r(10, 1), r(5, 1), r(6, 1)],
                tail_indeterminate: false,
            },
            AlternativeDraws {
                id: AltId("C".to_owned()),
                payoffs: vec![r(3, 1), r(6, 1), r(6, 1), r(6, 1)],
                tail_indeterminate: false,
            },
        ],
        &[r(1, 4), r(1, 4), r(1, 4), r(1, 4)],
        r(1, 2),
        r(1, 1),
    )
    .unwrap();
    assert_eq!(h.choice, HeadlineChoice::Chosen(AltId("C".to_owned())));
    let mut bad = bytes_sel;
    bad[0] ^= 0xFF;
    assert_eq!(DecisionCard::from_p8_bytes(&bad).unwrap_err().code(), refusal::REF_218);
}
