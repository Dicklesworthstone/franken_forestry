//! §27.9 checked finite-sample promotion procedure & PX-14 cross-check suite (`BD-730`).
//!
//! Pure K4 integration target: zero `std::fs` and zero `std::env` (`xtask check-caps` 516);
//! all frozen fixtures (including `BD-735`'s `KA-PROMO-RARE/input.bin`) are embedded at
//! compile time via `include_bytes!`.

use std::cmp::Ordering;

use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{Digest32, Sha256, Url};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget as LogicalBudget};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget};
use fforest_core::money::{
    FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
    PriceLevel, TaxBasis,
};
use fforest_core::rand::PhiloxKey;
use fforest_core::refusal::RefusalCode;
use fforest_core::snapshot::DocRef;
use fforest_core::time::ForestTime;
use fforest_core::units::Ratio;
use fforest_gym::score::promotion::*;
use fforest_gym::score::*;

const PX14_MANIFEST_TOML: &[u8] = include_bytes!("fixtures/px14/known_answers_px14.toml");
const PX14_TAIL_BYTES: &[u8] = include_bytes!("fixtures/px14/px14-tail.json");
const PX14_ZERO_INFLATED_BYTES: &[u8] = include_bytes!("fixtures/px14/px14-zero-inflated.json");
const PX14_SKEWED_BYTES: &[u8] = include_bytes!("fixtures/px14/px14-skewed.json");
const PX14_DEGENERATE_BYTES: &[u8] = include_bytes!("fixtures/px14/px14-degenerate.json");
const PX14_RARE_BYTES: &[u8] = include_bytes!("fixtures/px14/px14-rare.json");
const BD735_KA_PROMO_RARE_BYTES: &[u8] =
    include_bytes!("../../fforest-verify/tests/fixtures/adv/KA-PROMO-RARE/input.bin");

fn fixture_bytes_for(id: &str) -> &'static [u8] {
    match id {
        "px14-tail" => PX14_TAIL_BYTES,
        "px14-zero-inflated" => PX14_ZERO_INFLATED_BYTES,
        "px14-skewed" => PX14_SKEWED_BYTES,
        "px14-degenerate" => PX14_DEGENERATE_BYTES,
        "px14-rare" => PX14_RARE_BYTES,
        other => panic!("unexpected px14 fixture id {other}"),
    }
}

struct Env {
    book: MoneyBasisBook,
    scales: FaUnitScales,
    unit_c2: FaUnitRef,
    unit_c4: FaUnitRef,
    basis: MoneyBasisId,
    now: ForestTime,
}

impl Env {
    fn new() -> Self {
        let mut book = MoneyBasisBook::default();
        let basis_obj = MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Unlevered,
        };
        let basis = book.intern(basis_obj).expect("intern basis");
        let unit_c2 = FaUnitRef {
            code: "USD".into(),
            version: 1,
        };
        let unit_c4 = FaUnitRef {
            code: "USD4".into(),
            version: 1,
        };
        let scales = FaUnitScales::from_rows([(unit_c2.clone(), 2), (unit_c4.clone(), 4)])
            .expect("register scales");
        Self {
            book,
            scales,
            unit_c2,
            unit_c4,
            basis,
            now: ForestTime::from_micros(1_796_500_000_000_000),
        }
    }

    fn money2(&self, mantissa: i128) -> Money {
        Money {
            mantissa,
            unit: self.unit_c2.clone(),
            basis: self.basis,
        }
    }

    fn coord2(&self) -> ScoreCoordinate {
        ScoreCoordinate {
            unit: self.unit_c2.clone(),
            scale: 2,
            basis: self.basis,
            normalization: ScoreNormalization::PerAcre,
            support: Digest32::derive("BD730/support", b"s1"),
            valuation_at: self.now,
            valuation_rule: Digest32::derive("BD730/val", b"v1"),
        }
    }

    fn spec2(&self, clusters: u32, lo: i128, hi: i128, threshold: i128) -> BoundedMeanSpec {
        BoundedMeanSpec {
            task: Digest32::derive("BD730/task", b"t1"),
            candidate: Digest32::derive("BD730/cand", b"c1"),
            condition: Digest32::derive("BD730/cond", b"cs"),
            comparator: Digest32::derive("BD730/comp", b"bl2"),
            scorer: Digest32::derive("BD730/scorer", b"sc1"),
            generator: Digest32::derive("BD730/gen", b"g1"),
            pre_admission_history: Digest32::derive("BD730/hist", b"h1"),
            frozen_at: self.now,
            coordinate: self.coord2(),
            support: ScoreEnclosure {
                lower: self.money2(lo),
                upper: self.money2(hi),
            },
            threshold: self.money2(threshold),
            clusters,
        }
    }

    fn ctl(&self, iters: u64) -> KernelCtl<'static> {
        KernelCtl {
            seed: PhiloxKey {
                seed: 730,
                kernel: 0,
                tile: 0,
            },
            now: self.now,
            budget: LogicalBudget {
                stand_years: 0,
                solver_iters: iters,
            },
            determinism: DeterminismClass::Exact,
            cancel: &NeverCancel,
        }
    }

    fn valid_witness(&self, spec: &BoundedMeanSpec) -> (MemWitnessStore, ValidityWitness) {
        let mut store = MemWitnessStore::default();
        let dom = WitnessDomain {
            scorer: spec.scorer,
            unit: spec.coordinate.unit.clone(),
            sampling_law: Digest32::derive("BD730/law", b"frozen-law"),
            cluster_independence: Digest32::derive("BD730/ind", b"iid-clusters"),
        };
        let dom_d = store.insert_domain(dom).expect("insert domain");
        let proof = WitnessProof {
            procedure: TestProcedure::BoundedMean {
                lo: spec.support.lower.clone(),
                hi: spec.support.upper.clone(),
            },
            proof: DocRef::ReferenceOnly {
                sha256: Sha256([0x77; 32]),
                locator: Url::parse("urn:fforest:bd730:analytic-proof").expect("url"),
                licence: LicenceTier::T1PublicDomain,
            },
            support_kind: SupportProofKind::AnalyticDomainBound,
        };
        let proof_d = store.insert_proof(proof).expect("insert proof");
        let rev = Digest32::derive("BD730/review", b"independent-human-act");
        store.insert_review(rev);
        (
            store,
            ValidityWitness {
                domain: dom_d,
                assumptions: proof_d,
                independent_review: rev,
            },
        )
    }

    fn constant_clusters(&self, design: &BoundedMean, lo: i128, hi: i128) -> Vec<PairedCluster> {
        (0..design.spec().clusters)
            .map(|ord| PairedCluster {
                ordinal: ord,
                cluster: Digest32::derive("BD730/cluster", &ord.to_le_bytes()),
                design: design.digest(),
                available_at: self.now,
                score: ScoreEnclosure {
                    lower: self.money2(lo),
                    upper: self.money2(hi),
                },
            })
            .collect()
    }
}

fn frac(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    )
    .expect("frac")
}

#[test]
fn bounded_lb_formula() {
    let e = Env::new();
    let spec = e.spec2(400, -2000, 2000, 0);
    let (store, witness) = e.valid_witness(&spec);
    let proc = TestProcedure::BoundedMean {
        lo: spec.support.lower.clone(),
        hi: spec.support.upper.clone(),
    };
    let adm = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).expect("admit");
    let (alloc, _) = controller_alpha_i(
        Digest32::derive("BD730/led", b"1"),
        Ratio::new(1, 20).unwrap(),
        1,
        None,
    )
    .unwrap();
    let design = check_bounded_mean(
        &spec,
        &alloc,
        Some(&adm.reviewed_support),
        &e.book,
        &e.scales,
        64,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let rows = e.constant_clusters(&design, 500, 500);
    let rep = design.evaluate(&e.ctl(1000), &rows, DEFAULT_WORK_LIMIT).unwrap();
    let b = rep.bounds().unwrap();
    // Exact Hoeffding h(400, 1/40) for R=4000 is 271.620303... -> LB = 500 - 271.6203... = 228.3796...
    // Outward-rounded floor to minor units MUST be 228 (<= exact LB), never 229.
    let outward = outward_money_bounds(b, &spec.coordinate).unwrap();
    assert_eq!(outward.lower.mantissa, 228);
    let mut work = WorkBudget::default();
    assert_ne!(
        WideFrac::integer(outward.lower.mantissa)
            .cmp(&b.lower, &mut work)
            .unwrap(),
        Ordering::Greater
    );
}

#[test]
fn bounded_ub_formula() {
    let e = Env::new();
    let spec = e.spec2(400, -2000, 2000, 0);
    let (store, witness) = e.valid_witness(&spec);
    let proc = TestProcedure::BoundedMean {
        lo: spec.support.lower.clone(),
        hi: spec.support.upper.clone(),
    };
    let adm = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).expect("admit");
    let (alloc, _) = controller_alpha_i(
        Digest32::derive("BD730/led", b"2"),
        Ratio::new(1, 20).unwrap(),
        1,
        None,
    )
    .unwrap();
    let design = check_bounded_mean(
        &spec,
        &alloc,
        Some(&adm.reviewed_support),
        &e.book,
        &e.scales,
        64,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let rows = e.constant_clusters(&design, 500, 500);
    let rep = design.evaluate(&e.ctl(1000), &rows, DEFAULT_WORK_LIMIT).unwrap();
    let b = rep.bounds().unwrap();
    // UB = 500 + 271.620303... = 771.620303... -> outward ceiling MUST be 772 (>= exact UB).
    let outward = outward_money_bounds(b, &spec.coordinate).unwrap();
    assert_eq!(outward.upper.mantissa, 772);
    let mut work = WorkBudget::default();
    assert_ne!(
        WideFrac::integer(outward.upper.mantissa)
            .cmp(&b.upper, &mut work)
            .unwrap(),
        Ordering::Less
    );
}

#[test]
fn bounded_outward_rounding() {
    let e = Env::new();
    let mut work = WorkBudget::default();
    for i in 0u32..32 {
        let blk = philox4x32_10([i, 0, 0, 730], [730, 1]);
        let n = (blk[0] % 80) + 10;
        let span = i128::from((blk[1] % 5000) + 100);
        let lo = -span / 2;
        let hi = lo + span;
        let val = lo + i128::from(blk[2] % (span as u32));
        let spec = e.spec2(n, lo, hi, 0);
        let (store, witness) = e.valid_witness(&spec);
        let proc = TestProcedure::BoundedMean {
            lo: spec.support.lower.clone(),
            hi: spec.support.upper.clone(),
        };
        let adm = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).unwrap();
        let idx = u64::from((blk[3] % 20) + 1);
        let (alloc, _) = controller_alpha_i(
            Digest32::derive("BD730/led", &i.to_le_bytes()),
            Ratio::new(1, 20).unwrap(),
            idx,
            None,
        )
        .unwrap();
        let design = check_bounded_mean(
            &spec,
            &alloc,
            Some(&adm.reviewed_support),
            &e.book,
            &e.scales,
            48,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let rows = e.constant_clusters(&design, val, val);
        let rep = design.evaluate(&e.ctl(500), &rows, DEFAULT_WORK_LIMIT).unwrap();
        let b = rep.bounds().unwrap();
        let out = outward_money_bounds(b, &spec.coordinate).unwrap();
        assert_ne!(
            WideFrac::integer(out.lower.mantissa)
                .cmp(&b.lower, &mut work)
                .unwrap(),
            Ordering::Greater,
            "LB must round down"
        );
        assert_ne!(
            WideFrac::integer(out.upper.mantissa)
                .cmp(&b.upper, &mut work)
                .unwrap(),
            Ordering::Less,
            "UB must round up"
        );
    }
}

#[test]
fn alpha_controller_side() {
    let led = Digest32::derive("BD730/led", b"ctrl");
    // Caller attempts to supply generous alpha = 1/2 -> completely ignored!
    let (alloc, alpha_i) = controller_alpha_i(
        led,
        Ratio::new(1, 20).unwrap(),
        5,
        Some(Ratio::new(1, 2).unwrap()),
    )
    .unwrap();
    assert_eq!(alloc.index, 5);
    // 0.05 / (5 * 6) = 1 / 600.
    assert_eq!(alpha_i, frac(1, 600));
}

#[test]
fn witness_missing_refuses_628() {
    let e = Env::new();
    let spec = e.spec2(100, -1000, 1000, 0);
    let store = MemWitnessStore::default();
    let proc = TestProcedure::BoundedMean {
        lo: spec.support.lower.clone(),
        hi: spec.support.upper.clone(),
    };
    let (err, disp) = verify_witness_pre_admission(&spec, &proc, None, &store).unwrap_err();
    assert_eq!(err.code(), RefusalCode(628));
    assert_eq!(disp, SupportDisposition::MissingProof);
}

#[test]
fn paired_t_production_refuses_628() {
    let e = Env::new();
    let spec = e.spec2(100, -1000, 1000, 0);
    let (store, witness) = e.valid_witness(&spec);
    let (err, disp) =
        verify_witness_pre_admission(&spec, &TestProcedure::PairedT, Some(&witness), &store)
            .unwrap_err();
    assert_eq!(err.code(), RefusalCode(628));
    assert_eq!(disp, SupportDisposition::MissingProof);

    // PairedT remains available strictly as a descriptive-only model-conditional benchmark.
    let contrasts: Vec<Money> = (0..12)
        .map(|k| e.money2(100 + if k % 2 == 0 { 5 } else { -5 }))
        .collect();
    let rep = evaluate_paired_t_descriptive(&contrasts, &e.money2(0), true).unwrap();
    assert_eq!(rep.label, "model-conditional");
    assert!(!rep.may_promote);
    assert!(rep.t_statistic > 10.0);
    // Without analytic normal-law witness, even descriptive PairedT refuses 628.
    let err_no_law = evaluate_paired_t_descriptive(&contrasts, &e.money2(0), false).unwrap_err();
    assert_eq!(err_no_law.code(), RefusalCode(628));
}

#[test]
fn clipping_cannot_prove_support() {
    let e = Env::new();
    let spec = e.spec2(100, -1000, 1000, 0);
    let (mut store, mut witness) = e.valid_witness(&spec);
    let empirical_proof = WitnessProof {
        procedure: TestProcedure::BoundedMean {
            lo: spec.support.lower.clone(),
            hi: spec.support.upper.clone(),
        },
        proof: DocRef::ReferenceOnly {
            sha256: Sha256([0x88; 32]),
            locator: Url::parse("urn:fforest:bd730:empirical-minmax").expect("url"),
            licence: LicenceTier::T1PublicDomain,
        },
        support_kind: SupportProofKind::EmpiricalExtrema,
    };
    witness.assumptions = store.insert_proof(empirical_proof).unwrap();
    let proc = TestProcedure::BoundedMean {
        lo: spec.support.lower.clone(),
        hi: spec.support.upper.clone(),
    };
    let (err, disp) = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).unwrap_err();
    assert_eq!(err.code(), RefusalCode(628));
    assert_eq!(disp, SupportDisposition::MissingProof);
}

#[test]
fn breach_after_admission_inconclusive() {
    let e = Env::new();
    let spec = e.spec2(4, -100, 100, 0);
    let (store, witness) = e.valid_witness(&spec);
    let proc = TestProcedure::BoundedMean {
        lo: spec.support.lower.clone(),
        hi: spec.support.upper.clone(),
    };
    let adm = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).unwrap();
    let (alloc, expected_alpha) = controller_alpha_i(
        Digest32::derive("BD730/led", b"breach"),
        Ratio::new(1, 20).unwrap(),
        3,
        None,
    )
    .unwrap();
    let design = check_bounded_mean(
        &spec,
        &alloc,
        Some(&adm.reviewed_support),
        &e.book,
        &e.scales,
        48,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    // Cluster 2 exceeds proved support [-100, 100] -> PremiseBreach!
    let mut drawn = Vec::new();
    let mut outcomes = Vec::new();
    for ord in 0..4u32 {
        let cid = Digest32::derive("BD730/breach-c", &ord.to_le_bytes());
        drawn.push(cid);
        let v = if ord == 2 { 150 } else { 50 };
        outcomes.push(ClusterResult {
            ordinal: ord,
            cluster: cid,
            design: design.digest(),
            available_at: e.now,
            end: ClusterEnd::Completed,
            score: Some(ScoreEnclosure {
                lower: e.money2(v),
                upper: e.money2(v),
            }),
        });
    }
    let roster = design
        .evaluate_outcomes(&e.ctl(64), &drawn, &outcomes, DEFAULT_WORK_LIMIT)
        .unwrap();
    let num = roster.numerical().unwrap();
    assert_eq!(
        report_premise_breach(num),
        Some((PremiseBreach::OutsideProvedSupport, Some(2)))
    );
    let sealed = seal_contrast_detail(num).unwrap();
    assert_eq!(sealed.support, SupportDisposition::PremiseBreach);
    assert!(sealed.bound.is_none());
    assert_eq!(sealed.alpha, expected_alpha);

    let leg = PromotionLeg {
        condition_kind: PromotionConditionKind::CorrectlySpecified,
        comparator_label: "BL-2",
        report: &roster,
    };
    let out = evaluate_promotion_iut(&[leg], &alloc, true, true).unwrap();
    assert_eq!(
        out,
        PromotionOutcome::Inconclusive {
            reason: "PremiseBreach",
            retained_index: 3,
            retained_alpha: expected_alpha,
            support: SupportDisposition::PremiseBreach,
        }
    );
}

#[test]
fn ka_promo_rare_rejects() {
    let e = Env::new();
    let manifest = parse_ka_manifest("known_answers_px14.toml", PX14_MANIFEST_TOML).unwrap();
    let rare_row = manifest.rows.iter().find(|r| r.id == "px14-rare").unwrap();
    verify_ka_fixture_bytes(rare_row, PX14_RARE_BYTES).unwrap();
    let fixture = Px14NullFixture::from_p8(PX14_RARE_BYTES).unwrap();
    assert_eq!(fixture.n, 475);
    // Exact (999/1000)^475 = 0.6217372778...
    let mut prob = 1.0_f64;
    for _ in 0..475 {
        prob *= 0.999_f64;
    }
    assert!((prob - 0.6217372778).abs() <= 5e-11);

    let rd = rare_row.row_digest().unwrap();
    let px_env = Px14MoneyEnv {
        book: &e.book,
        scales: &e.scales,
        unit: &e.unit_c4,
        basis: e.basis,
    };
    for &idx in &PX14_INDICES {
        let raw_res =
            evaluate_px14_fixture_at_index(&fixture, rd, idx, false, px_env).unwrap();
        assert!(!raw_res.promoted, "rare-loss must not promote at index {idx}");
        let jit_res =
            evaluate_px14_fixture_at_index(&fixture, rd, idx, true, px_env).unwrap();
        assert!(
            !jit_res.promoted,
            "jittered rare-loss must not promote at index {idx}"
        );
    }
}

#[test]
fn px14_named_nulls_reject() {
    let e = Env::new();
    let manifest = parse_ka_manifest("known_answers_px14.toml", PX14_MANIFEST_TOML).unwrap();
    let px_env = Px14MoneyEnv {
        book: &e.book,
        scales: &e.scales,
        unit: &e.unit_c4,
        basis: e.basis,
    };
    for id in ["px14-tail", "px14-zero-inflated", "px14-skewed", "px14-degenerate"] {
        let row = manifest.rows.iter().find(|r| r.id == id).unwrap();
        let bytes = fixture_bytes_for(id);
        verify_ka_fixture_bytes(row, bytes).unwrap();
        let fixture = Px14NullFixture::from_p8(bytes).unwrap();
        let rd = row.row_digest().unwrap();
        for &idx in &PX14_INDICES {
            let res =
                evaluate_px14_fixture_at_index(&fixture, rd, idx, false, px_env).unwrap();
            assert!(!res.promoted, "{id} must never promote at index {idx}");
        }
    }
}

#[test]
fn px14_every_row_every_index() {
    let e = Env::new();
    let manifest = parse_ka_manifest("known_answers_px14.toml", PX14_MANIFEST_TOML).unwrap();
    assert_eq!(manifest.rows.len(), 5);
    let px_env = Px14MoneyEnv {
        book: &e.book,
        scales: &e.scales,
        unit: &e.unit_c4,
        basis: e.basis,
    };
    for row in &manifest.rows {
        assert_eq!(row.kind, "px14-null");
        assert!(
            row.consumers
                .iter()
                .any(|c| c == "crates/fforest-gym/src/score/")
        );
        let bytes = fixture_bytes_for(&row.id);
        verify_ka_fixture_bytes(row, bytes).unwrap();
        // Tampering 1 byte refuses 218.
        let mut tampered = bytes.to_vec();
        tampered[0] ^= 0x01;
        assert_eq!(
            verify_ka_fixture_bytes(row, &tampered).unwrap_err().code(),
            RefusalCode(218)
        );
        let fixture = Px14NullFixture::from_p8(bytes).unwrap();
        let rd = row.row_digest().unwrap();
        for &idx in &PX14_INDICES {
            let res =
                evaluate_px14_fixture_at_index(&fixture, rd, idx, false, px_env).unwrap();
            assert_eq!(res.row_digest, rd);
            assert!(!res.promoted);
            assert!(!res.premise.is_empty());
            assert!(!res.failure_mode.is_empty());
        }
    }
}

#[test]
fn score_consumer_order_630() {
    let manifest = parse_ka_manifest("known_answers_px14.toml", PX14_MANIFEST_TOML).unwrap();
    let rare = manifest.rows.iter().find(|r| r.id == "px14-rare").unwrap();
    // Consumer commit at ordinal 5 before row freeze at ordinal 10 -> refuses 630!
    let err = check_ka_consumer_commit_order(
        rare,
        10,
        &[("crates/fforest-gym/src/score/promotion.rs".into(), 5)],
    )
    .unwrap_err();
    assert_eq!(err.code(), RefusalCode(630));
    // Strict ancestor (freeze at 10 < consumer at 11) -> Ok!
    check_ka_consumer_commit_order(
        rare,
        10,
        &[("crates/fforest-gym/src/score/promotion.rs".into(), 11)],
    )
    .unwrap();
    // Manifest outside §30.6 subset (inline table) -> refuses 527!
    let bad_toml = b"fixture = [{ id = \"px14-rare\" }]\n";
    assert_eq!(
        parse_ka_manifest("bad.toml", bad_toml).unwrap_err().code(),
        RefusalCode(527)
    );
}

#[test]
fn ka_promo_rare_cross_check_bd735() {
    // B3D-WP-08-17 / B3D-WP-07b-14: BD-730's px14-rare bytes must be byte-for-byte identical
    // to BD-735's frozen KA-PROMO-RARE case bytes.
    assert_eq!(PX14_RARE_BYTES, BD735_KA_PROMO_RARE_BYTES);
    let manifest = parse_ka_manifest("known_answers_px14.toml", PX14_MANIFEST_TOML).unwrap();
    let rare = manifest.rows.iter().find(|r| r.id == "px14-rare").unwrap();
    verify_ka_fixture_bytes(rare, BD735_KA_PROMO_RARE_BYTES).unwrap();
    // Flipping any single byte breaks cross-check!
    let mut flipped = BD735_KA_PROMO_RARE_BYTES.to_vec();
    flipped[10] ^= 0x01;
    assert_ne!(PX14_RARE_BYTES, flipped.as_slice());
    assert_eq!(
        verify_ka_fixture_bytes(rare, &flipped).unwrap_err().code(),
        RefusalCode(218)
    );
}

#[test]
fn witness_digest_unresolved_628() {
    let e = Env::new();
    let spec = e.spec2(50, -500, 500, 0);
    let (store, witness) = e.valid_witness(&spec);
    let proc = TestProcedure::BoundedMean {
        lo: spec.support.lower.clone(),
        hi: spec.support.upper.clone(),
    };
    // Unresolved domain digest -> 628.
    let bad_dom = ValidityWitness {
        domain: Digest32([0xee; 32]),
        ..witness
    };
    assert_eq!(
        verify_witness_pre_admission(&spec, &proc, Some(&bad_dom), &store)
            .unwrap_err()
            .0
            .code(),
        RefusalCode(628)
    );
    // Unresolved assumptions digest -> 628.
    let bad_assump = ValidityWitness {
        assumptions: Digest32([0xdd; 32]),
        ..witness
    };
    assert_eq!(
        verify_witness_pre_admission(&spec, &proc, Some(&bad_assump), &store)
            .unwrap_err()
            .0
            .code(),
        RefusalCode(628)
    );
    // BoundedMean lo/hi differing from proof -> 628.
    let wrong_proc = TestProcedure::BoundedMean {
        lo: e.money2(-400),
        hi: e.money2(500),
    };
    assert_eq!(
        verify_witness_pre_admission(&spec, &wrong_proc, Some(&witness), &store)
            .unwrap_err()
            .0
            .code(),
        RefusalCode(628)
    );
}

#[test]
fn support_disposition_values() {
    let e = Env::new();
    let spec = e.spec2(4, -100, 100, 0);
    let (store, witness) = e.valid_witness(&spec);
    let proc = TestProcedure::BoundedMean {
        lo: spec.support.lower.clone(),
        hi: spec.support.upper.clone(),
    };
    // 1. Valid proof -> Supported.
    let adm = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).unwrap();
    assert_eq!(adm.support_disposition, SupportDisposition::Supported);
    // 2. Missing proof -> MissingProof + 628.
    let (err, disp) = verify_witness_pre_admission(&spec, &proc, None, &store).unwrap_err();
    assert_eq!(err.code(), RefusalCode(628));
    assert_eq!(disp, SupportDisposition::MissingProof);
    // 3. Post-admission out-of-range -> PremiseBreach.
    let (alloc, _) = controller_alpha_i(
        Digest32::derive("BD730/led", b"disp"),
        Ratio::new(1, 20).unwrap(),
        1,
        None,
    )
    .unwrap();
    let design = check_bounded_mean(
        &spec,
        &alloc,
        Some(&adm.reviewed_support),
        &e.book,
        &e.scales,
        48,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let mut rows = e.constant_clusters(&design, 10, 10);
    rows[1].score.upper = e.money2(101);
    let rep = design.evaluate(&e.ctl(64), &rows, DEFAULT_WORK_LIMIT).unwrap();
    let detail = seal_contrast_detail(&rep).unwrap();
    assert_eq!(detail.support, SupportDisposition::PremiseBreach);
}

#[test]
fn study_fault_inconclusive_keeps_denominator() {
    let e = Env::new();
    let spec = e.spec2(4, -500, 500, 0);
    let (store, witness) = e.valid_witness(&spec);
    let proc = TestProcedure::BoundedMean {
        lo: spec.support.lower.clone(),
        hi: spec.support.upper.clone(),
    };
    let adm = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).unwrap();
    let (alloc, alpha_i) = controller_alpha_i(
        Digest32::derive("BD730/led", b"sf"),
        Ratio::new(1, 20).unwrap(),
        2,
        None,
    )
    .unwrap();
    let design = check_bounded_mean(
        &spec,
        &alloc,
        Some(&adm.reviewed_support),
        &e.book,
        &e.scales,
        48,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let drawn: Vec<Digest32> = (0..4u32)
        .map(|i| Digest32::derive("BD730/sf-c", &i.to_le_bytes()))
        .collect();
    let outcomes: Vec<ClusterResult> = (0..4u32)
        .map(|i| ClusterResult {
            ordinal: i,
            cluster: drawn[i as usize],
            design: design.digest(),
            available_at: e.now,
            end: if i == 3 {
                ClusterEnd::StudyFault {
                    evidence: Digest32::derive("BD730/sf-ev", b"gen-defect"),
                }
            } else {
                ClusterEnd::Completed
            },
            score: if i == 3 {
                None
            } else {
                Some(ScoreEnclosure {
                    lower: e.money2(200),
                    upper: e.money2(200),
                })
            },
        })
        .collect();
    let roster = design
        .evaluate_outcomes(&e.ctl(64), &drawn, &outcomes, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(roster.drawn_clusters(), 4);
    assert_eq!(roster.decision(), &RosterDecision::InconclusiveStudyFault);
    let out = evaluate_promotion_iut(
        &[PromotionLeg {
            condition_kind: PromotionConditionKind::CorrectlySpecified,
            comparator_label: "BL-2",
            report: &roster,
        }],
        &alloc,
        true,
        true,
    )
    .unwrap();
    assert_eq!(
        out,
        PromotionOutcome::Inconclusive {
            reason: "StudyFault",
            retained_index: 2,
            retained_alpha: alpha_i,
            support: SupportDisposition::Supported,
        }
    );
}

#[test]
fn ka8_ineligible_612() {
    let e = Env::new();
    let spec = e.spec2(2, -10_000, 10_000, 0);
    let (store, witness) = e.valid_witness(&spec);
    let proc = TestProcedure::BoundedMean {
        lo: spec.support.lower.clone(),
        hi: spec.support.upper.clone(),
    };
    let adm = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).unwrap();
    let (alloc, _) = controller_alpha_i(
        Digest32::derive("BD730/led", b"ka8"),
        Ratio::new(1, 20).unwrap(),
        1,
        None,
    )
    .unwrap();
    let design = check_bounded_mean(
        &spec,
        &alloc,
        Some(&adm.reviewed_support),
        &e.book,
        &e.scales,
        48,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();

    // Without ExceptionHook: Ineligible(612), never Promote, diagnostic mean = -49.50 (-4950 cents).
    let (drawn, rows_no_hook) =
        ka8_example_cluster_results(&design, e.now, e.unit_c2.clone(), e.basis, false);
    let roster_no_hook = design
        .evaluate_outcomes(&e.ctl(64), &drawn, &rows_no_hook, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(
        roster_no_hook.decision(),
        &RosterDecision::Ineligible(RefusalCode(612))
    );
    let (lo, hi) = roster_no_hook.diagnostic_mean().unwrap();
    assert_eq!(lo, &WideFrac::integer(-4950));
    assert_eq!(hi, &WideFrac::integer(-4950));
    let out = evaluate_promotion_iut(
        &[PromotionLeg {
            condition_kind: PromotionConditionKind::CorrectlySpecified,
            comparator_label: "BL-2",
            report: &roster_no_hook,
        }],
        &alloc,
        true,
        true,
    )
    .unwrap();
    assert!(matches!(
        out,
        PromotionOutcome::Ineligible {
            code: RefusalCode(612),
            ..
        }
    ));

    // With matching ExceptionHook: fallback runs and is scored cleanly (not 612).
    let (drawn2, rows_hook) =
        ka8_example_cluster_results(&design, e.now, e.unit_c2.clone(), e.basis, true);
    let roster_hook = design
        .evaluate_outcomes(&e.ctl(64), &drawn2, &rows_hook, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert!(matches!(roster_hook.decision(), RosterDecision::Numerical(_)));
}

#[test]
fn mb1_support_proof_and_power_sizing() {
    let e = Env::new();
    let mb1 = mb1_support_proof(e.unit_c2.clone(), e.basis);
    assert_eq!(mb1.span_minor_units, 40_000);
    assert_eq!(mb1.lo.mantissa, -20_000);
    assert_eq!(mb1.hi.mantissa, 20_000);
    assert_eq!(mb1.proof.support_kind, SupportProofKind::AnalyticDomainBound);

    let spec = e.spec2(100, mb1.lo.mantissa, mb1.hi.mantissa, 0);
    let mut store = MemWitnessStore::default();
    let dom = store
        .insert_domain(WitnessDomain {
            scorer: spec.scorer,
            unit: spec.coordinate.unit.clone(),
            sampling_law: Digest32::derive("MB1/law", b"mb-1"),
            cluster_independence: Digest32::derive("MB1/ind", b"mb-1"),
        })
        .unwrap();
    let proof_d = store.insert_proof(mb1.proof.clone()).unwrap();
    let rev = Digest32::derive("MB1/rev", b"reviewer");
    store.insert_review(rev);
    let w = ValidityWitness {
        domain: dom,
        assumptions: proof_d,
        independent_review: rev,
    };
    let adm = verify_witness_pre_admission(&spec, &mb1.proof.procedure, Some(&w), &store).unwrap();
    assert_eq!(adm.support_disposition, SupportDisposition::Supported);

    // Check required_pairs_hoeffding at mb-1 planning span 400 $/ac, gap 14.747 $/ac, alpha_1=1/40, miss=1/40.
    let n_req = required_pairs_hoeffding(
        Ratio::new(400, 1).unwrap(),
        Ratio::new(14_747, 1000).unwrap(),
        Ratio::new(1, 40).unwrap(),
        Ratio::new(1, 40).unwrap(),
    )
    .unwrap();
    assert!(n_req > 5000 && n_req < 6000, "unexpected mb-1 n_req={n_req}");
}

#[test]
fn zero_width_singleton() {
    let e = Env::new();
    let spec = e.spec2(5, 420, 420, 400);
    let (store, witness) = e.valid_witness(&spec);
    let proc = TestProcedure::BoundedMean {
        lo: spec.support.lower.clone(),
        hi: spec.support.upper.clone(),
    };
    let adm = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).unwrap();
    let (alloc, _) = controller_alpha_i(
        Digest32::derive("BD730/led", b"zero"),
        Ratio::new(1, 20).unwrap(),
        1,
        None,
    )
    .unwrap();
    let design = check_bounded_mean(
        &spec,
        &alloc,
        Some(&adm.reviewed_support),
        &e.book,
        &e.scales,
        48,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert!(is_proved_singleton(design.radius_proof()));
    assert_eq!(design.radius(), &WideFrac::integer(0));
    let rows = e.constant_clusters(&design, 420, 420);
    let rep = design.evaluate(&e.ctl(64), &rows, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(rep.decision(), &BoundedDecision::ClearsThreshold);
    let out = outward_money_bounds(rep.bounds().unwrap(), &spec.coordinate).unwrap();
    assert_eq!(out.lower.mantissa, 420);
    assert_eq!(out.upper.mantissa, 420);
}

#[test]
fn iut_all_legs_required() {
    let e = Env::new();
    let make_roster = |val: i128, tag: &[u8]| -> (AlphaSpending, RosterReport) {
        let mut spec = e.spec2(400, -1000, 1000, 0);
        spec.comparator = Digest32::derive("BD730/comp", tag);
        let (store, witness) = e.valid_witness(&spec);
        let proc = TestProcedure::BoundedMean {
            lo: spec.support.lower.clone(),
            hi: spec.support.upper.clone(),
        };
        let adm = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).unwrap();
        let (alloc, _) = controller_alpha_i(
            Digest32::derive("BD730/led", b"iut"),
            Ratio::new(1, 20).unwrap(),
            1,
            None,
        )
        .unwrap();
        let design = check_bounded_mean(
            &spec,
            &alloc,
            Some(&adm.reviewed_support),
            &e.book,
            &e.scales,
            48,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let drawn: Vec<Digest32> = (0..400u32)
            .map(|i| Digest32::derive("BD730/iut-c", &i.to_le_bytes()))
            .collect();
        let outcomes: Vec<ClusterResult> = drawn
            .iter()
            .enumerate()
            .map(|(i, &cid)| ClusterResult {
                ordinal: i as u32,
                cluster: cid,
                design: design.digest(),
                available_at: e.now,
                end: ClusterEnd::Completed,
                score: Some(ScoreEnclosure {
                    lower: e.money2(val),
                    upper: e.money2(val),
                }),
            })
            .collect();
        let rep = design
            .evaluate_outcomes(&e.ctl(2000), &drawn, &outcomes, DEFAULT_WORK_LIMIT)
            .unwrap();
        (alloc, rep)
    };

    let (alloc, pass_bl2) = make_roster(500, b"BL-2");
    let (_, fail_bl3) = make_roster(0, b"BL-3");
    let (_, pass_ni) = make_roster(500, b"BL-2-MISSPEC");

    // Failing one CorrectlySpecified leg blocks promotion.
    let blocked = evaluate_promotion_iut(
        &[
            PromotionLeg {
                condition_kind: PromotionConditionKind::CorrectlySpecified,
                comparator_label: "BL-2",
                report: &pass_bl2,
            },
            PromotionLeg {
                condition_kind: PromotionConditionKind::CorrectlySpecified,
                comparator_label: "BL-3",
                report: &fail_bl3,
            },
            PromotionLeg {
                condition_kind: PromotionConditionKind::Misspecified,
                comparator_label: "BL-2",
                report: &pass_ni,
            },
        ],
        &alloc,
        true,
        true,
    )
    .unwrap();
    assert!(matches!(blocked, PromotionOutcome::Refuse { .. }));

    // All legs passing + compliant + no detector -> Promote.
    let promoted = evaluate_promotion_iut(
        &[
            PromotionLeg {
                condition_kind: PromotionConditionKind::CorrectlySpecified,
                comparator_label: "BL-2",
                report: &pass_bl2,
            },
            PromotionLeg {
                condition_kind: PromotionConditionKind::Misspecified,
                comparator_label: "BL-2",
                report: &pass_ni,
            },
        ],
        &alloc,
        true,
        true,
    )
    .unwrap();
    assert_eq!(promoted, PromotionOutcome::Promote);
}

#[test]
fn prop_hoeffding_size() {
    let e = Env::new();
    let diag = run_200_null_diagnostic(&e.book, &e.scales, e.unit_c2.clone(), e.basis).unwrap();
    assert_eq!(diag.runs, 200);
    assert!(diag.label.contains("diagnostic-only"));
    // alpha_1 = 0.025; Hoeffding is conservative, so false promotions over 200 null runs must stay
    // well below alpha_1 + Monte Carlo tolerance (reference bound 0.0498).
    assert!(
        diag.measured_rate <= diag.reference_bound,
        "measured false promotion rate {} exceeded {}",
        diag.measured_rate,
        diag.reference_bound
    );
}

#[test]
fn prop_bound_monotone_in_n() {
    let e = Env::new();
    let mut work = WorkBudget::default();
    let (alloc, _) = controller_alpha_i(
        Digest32::derive("BD730/led", b"mono"),
        Ratio::new(1, 20).unwrap(),
        1,
        None,
    )
    .unwrap();
    let mut prev_radius: Option<WideFrac> = None;
    for n in [10u32, 25, 50, 100, 250, 475, 1000] {
        let spec = e.spec2(n, -1000, 1000, 0);
        let (store, witness) = e.valid_witness(&spec);
        let proc = TestProcedure::BoundedMean {
            lo: spec.support.lower.clone(),
            hi: spec.support.upper.clone(),
        };
        let adm = verify_witness_pre_admission(&spec, &proc, Some(&witness), &store).unwrap();
        let design = check_bounded_mean(
            &spec,
            &alloc,
            Some(&adm.reviewed_support),
            &e.book,
            &e.scales,
            64,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        if let Some(prev) = &prev_radius {
            assert_eq!(
                design.radius().cmp(prev, &mut work).unwrap(),
                Ordering::Less,
                "Hoeffding radius must strictly decrease as n grows to {n}"
            );
        }
        prev_radius = Some(design.radius().clone());
    }
}
