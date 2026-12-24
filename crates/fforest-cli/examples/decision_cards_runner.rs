//! Repeatable E2E runner for `BD-220` / `ff-bd-220-j407` (`e2e/decision_cards.sh`).

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fforest_core::canonical::{self, Value};
use fforest_core::claim::Track;
use fforest_core::data_contract::{
    CaptureCosts, CaptureMechanism, CaptureParty, CvarLimit, MandateKind, ObjectiveAmount,
    ObjectiveDenominator, ObjectiveUnit, ObjectiveValue, RiskPreference, ValueBridge,
    ValueBridgeInput,
};
use fforest_core::ids::{
    CardId, ClaimId, ClaimRef, Digest32, EstimatorId, GateRef, MeasurementId, ObligationRef,
    PolicyRef, QuoteBookId, RealizationSetId, RightsBundleRef, RoleId,
};
use fforest_core::money::{
    FaUnitRef, Financing, Money, MoneyBasis, MoneyBasisId, PriceLevel, TaxBasis,
};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use fforest_core::units::{Color, EvidenceClass, Interval, Ratio};
use fforest_growth::inventory::voi::{VoiEstimate, VoiVerdict, VoiWhy};
use fforest_market::market::WorldConditionId;
use fforest_market::value::cards::{
    AltId, AltKind, Alternative, CardBuildGuard, CardTier, DecisionCard, DecisionCardDraft,
    Headline, HeadlineChoice, MAX_ONE_SCREEN_SUMMARY_BYTES, NextExperiment, PricingMode,
    RegretTable, ReleasePath, TailField, card_refusal_matches, compute_slate_digest,
    render_one_screen_summary,
};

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

struct StepLogger<'a> {
    path: &'a Path,
    ts: &'a str,
}

impl StepLogger<'_> {
    fn log(
        &self,
        step: &str,
        input: &[u8],
        expected: &str,
        observed: &str,
        verdict: &str,
        exit_code: i64,
    ) {
        let v = canonical::obj([
            ("bead", Value::str("BD-220")),
            ("exit_code", Value::Int(i128::from(exit_code))),
            ("expected", Value::str(expected)),
            ("input_sha256", Value::str(sha256(input).to_hex())),
            ("observed", Value::str(observed)),
            ("step", Value::str(step)),
            ("ts", Value::str(self.ts)),
            ("verdict", Value::str(verdict)),
        ]);
        let mut bytes = canonical::encode(&v).expect("canonical P-8 encode");
        bytes.push(b'\n');
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.path)
            .unwrap();
        f.write_all(&bytes).unwrap();
    }
}

fn make_draft(tier: CardTier, next_exp: NextExperiment) -> DecisionCardDraft {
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
        &CardId::new("CARD-KA-E2E").expect("id"),
        &[(AltId("alt_c".to_owned()), ObligationRef(Digest32([0x06; 32])))],
        &[(AltId("alt_c".to_owned()), ReleasePath::Mandate)],
        &"🌲".repeat(1_200),
        "decision://detail/card-ka-e2e",
    );
    DecisionCardDraft {
        id: CardId::new("CARD-KA-E2E").expect("id"),
        track: Track::Qualified,
        question: "Sabine Pine stand thinning".to_owned(),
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
                alpha: Ratio::new(1, 2).unwrap(),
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
        dominance_flags: vec![],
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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: decision_cards_runner <jsonl_log> <ts> [--planted-strip-evidence]");
        return ExitCode::from(2);
    }
    let log_path = PathBuf::from(&args[1]);
    let ts = &args[2];
    let planted_strip = args.iter().any(|a| a == "--planted-strip-evidence");
    if let Some(p) = log_path.parent() {
        let _ = fs::create_dir_all(p);
    }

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
    let strat = CardTier::Strategic {
        conditions: vec![WorldConditionId(Digest32([0x40; 32]))],
    };

    let logger = StepLogger {
        path: &log_path,
        ts,
    };

    if planted_strip {
        let mut d = make_draft(strat, NextExperiment::Selected(voi));
        d.evidence_class = None;
        let refused = DecisionCard::build(d, &CardBuildGuard::default()).is_err();
        logger.log(
            "planted_strip_evidence",
            b"evidence_class=None",
            "refuse:218",
            if refused { "refuse:218" } else { "accepted" },
            if refused { "refused_as_expected" } else { "fail" },
            8,
        );
        return ExitCode::from(if refused { 8 } else { 1 });
    }

    let mut failures = 0u32;

    // 1. build_strategic
    let c1 = DecisionCard::build(
        make_draft(strat.clone(), NextExperiment::Selected(voi.clone())),
        &CardBuildGuard::default(),
    )
    .unwrap();
    let b1 = c1.to_p8_bytes();
    let s1_ok = DecisionCard::from_p8_bytes(&b1).is_ok_and(|x| x == c1);
    if !s1_ok {
        failures += 1;
    }
    logger.log(
        "build_strategic",
        &b1,
        "card_roundtrip_exit_0",
        &c1.digest.to_hex(),
        if s1_ok { "pass" } else { "fail" },
        0,
    );

    // 2. build_quote_unadmitted -> 162 (exit 3)
    let q_tier = CardTier::QuoteHorizon {
        until: ForestTime::from_micros(1_760_000_000_000_000),
        pricing: PricingMode::QuoteBook(QuoteBookId(Digest32([0x88; 32]))),
    };
    let e2 = DecisionCard::build(
        make_draft(q_tier, NextExperiment::Selected(voi.clone())),
        &CardBuildGuard::default(),
    )
    .unwrap_err();
    let s2_ok = card_refusal_matches(&e2, 162) && e2.exit().0 == 3;
    if !s2_ok {
        failures += 1;
    }
    logger.log(
        "build_quote_unadmitted",
        b"QuoteBook_without_GATE-WOOD-05",
        "FFOREST-REF-162(exit=3)",
        &format!("code={},exit={}", e2.code().0, e2.exit().0),
        if s2_ok { "pass" } else { "fail" },
        3,
    );

    // 3. summary <= 4096 B with blockers first
    let s3_ok = c1.one_screen_summary.len() <= MAX_ONE_SCREEN_SUMMARY_BYTES
        && c1.one_screen_summary.starts_with("BLOCKERS=1 RELEASES=1");
    if !s3_ok {
        failures += 1;
    }
    logger.log(
        "summary",
        c1.one_screen_summary.as_bytes(),
        "<=4096B,blockers_first",
        &format!("bytes={}", c1.one_screen_summary.len()),
        if s3_ok { "pass" } else { "fail" },
        0,
    );

    // 4. stale_parent -> 192 (exit 6)
    let e4 = DecisionCard::build(
        make_draft(strat.clone(), NextExperiment::Selected(voi.clone())),
        &CardBuildGuard {
            active_parents: Some(BTreeSet::new()),
            ..CardBuildGuard::default()
        },
    )
    .unwrap_err();
    let s4_ok = card_refusal_matches(&e4, 192) && e4.exit().0 == 6;
    if !s4_ok {
        failures += 1;
    }
    logger.log(
        "stale_parent",
        b"superseded_parent",
        "FFOREST-REF-192(exit=6)",
        &format!("code={},exit={}", e4.code().0, e4.exit().0),
        if s4_ok { "pass" } else { "fail" },
        6,
    );

    // 5. missing_baseline -> 195 (exit 3)
    let mut d5 = make_draft(strat.clone(), NextExperiment::Selected(voi.clone()));
    d5.alternatives.retain(|a| !matches!(a.kind, AltKind::DoNothing));
    d5.headline.slate = compute_slate_digest(&d5.alternatives);
    let e5 = DecisionCard::build(d5, &CardBuildGuard::default()).unwrap_err();
    let s5_ok = card_refusal_matches(&e5, 195) && e5.exit().0 == 3;
    if !s5_ok {
        failures += 1;
    }
    logger.log(
        "missing_baseline",
        b"no_DoNothing",
        "FFOREST-REF-195(exit=3)",
        &format!("code={},exit={}", e5.code().0, e5.exit().0),
        if s5_ok { "pass" } else { "fail" },
        3,
    );

    // 6. voi_golden (Selected + NoPositiveVoi{Some})
    let c6 = DecisionCard::build(
        make_draft(
            strat,
            NextExperiment::NoPositiveVoi {
                reason: "wait_beats_signal".to_owned(),
                best_checked: Some(VoiEstimate {
                    verdict: VoiVerdict::Indeterminate {
                        lo: usd(-500),
                        hi: usd(1_500),
                        why: VoiWhy::SignUnresolved,
                    },
                    ..voi
                }),
            },
        ),
        &CardBuildGuard::default(),
    )
    .unwrap();
    let b6 = c6.to_p8_bytes();
    let s6_ok = DecisionCard::from_p8_bytes(&b6).is_ok_and(|x| x == c6);
    if !s6_ok {
        failures += 1;
    }
    logger.log(
        "voi_golden",
        &b6,
        "Selected+NoPositiveVoi_exact_roundtrip",
        &c6.digest.to_hex(),
        if s6_ok { "pass" } else { "fail" },
        0,
    );

    if failures > 0 {
        return ExitCode::from(8);
    }
    let mut combined = b1;
    combined.extend_from_slice(&b6);
    println!("CANONICAL_DIGEST={}", sha256(&combined).to_hex());
    ExitCode::SUCCESS
}
