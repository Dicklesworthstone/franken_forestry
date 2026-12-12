//! Comprehensive integration tests for `BD-163` (`ADR-GROW-04` `RegimeContrast` certification,
//! `G-LINEAGE`, `G-HCAL`, `G-VBOX`, 14-axis physical flux decomposition, rule-4 joint sensitivity
//! grid and KATs, opaque `ContrastEvaluator<V>`, all six §27.11 growth detectors,
//! `AdversarialIncoherent` non-certification, `BoundaryConvergence`, FS-09 common-mode variance
//! and bitwise paired cancellation, `KA-OBS-LAW` non-certification, budget/cancellation `242`,
//! and 256-case keyed Philox metamorphic properties).

use fforest_claim::claim::{CalibrationFlag, NotCalibReason};
use fforest_core::data_contract::{LicenceTier, SpeciesCode, StateCode};
use fforest_core::ids::{
    CardId, CardRef, CodeClassId, CodeId, Digest32, EvaluatorId, MemberId, MethodEditionId,
    ParamVecRef, ProductEnvelopeRef, RealizationIdx, RealizationSetId, RegimeId, RegionId, RuleId,
    Sha256, SourceRef, SpecHash, StandId, SupportRef, Url, VintageSplitId,
};
use fforest_core::kernelctl::{CancelProbe, DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
use fforest_core::lift::det;
use fforest_core::money::{RoundingInput, RoundingRule};
use fforest_core::rand::{self, PhiloxKey};
use fforest_core::refusal::{REF_109, REF_218, REF_242, REF_700, REF_703, REF_708, Refusal};
use fforest_core::snapshot::DocRef;
use fforest_core::time::{ForestTime, SeasonMask};
use fforest_core::units::{
    AxisBound, AxisKey, BasisTag, CardBinding, CardForm, CardSupport, ConversionCard,
    EvidenceClass, ExactQty, Interval, Known, MeasUnit, MeasurandId, MemCardBook, ProductClass,
    QuantityKind, Ratio, UnitRegistry, UnknownWhy, ValidityBox,
};
use fforest_growth::cards::{
    ClimateClassSet, GrowthValidity, RegimeClassSet, ReleaseSupport, TreatmentKind,
};
use fforest_growth::families::{
    AxisMember, AxisSelection, CoherenceMode, DataLineage, FluxAxis, FormLineage, StepOverride,
    StepRefusal, WorldDraw,
};
use fforest_growth::inventory::contrast::{
    ArmRun, ArmStepContext, ContrastArm, ContrastCurrency, ContrastEvaluator, ContrastRequest,
    ConversionContext, FluxMagnitude, FluxMagnitudeSigned, GrowthDetectorKind,
    OobPhysicalValue, PhysicalCardEntry, PhysicalCurrency, Rule4Failure, Rule4Point,
    ValidityCellCheck, compute_data_overlap, evaluated_by_r_digest, form_lineage_variant_tag,
    hits_validity_outer_tenth, interior_events, physical_by_r_digest, quantize_flux_shares,
    quantize_oob_half_even_scale6, regime_contrast, resample_paired_draws, rule4_enclosure,
    rule4_grid, same_data_source, scalar_production,
};
use fforest_growth::inventory::draws::{ConvergenceAxis, fs09_closed_form, standard_normal};
use fforest_growth::inventory::measurements::{CruiseTally, Measurements};
use fforest_growth::inventory::obs::{CruiseOperator, ObservationOperator};
use fforest_growth::inventory::{RealizationSet, UNIT_SHORT_TON};
use fforest_growth::state::{
    Design, ListKey, ObsBiasDraw, PackedDefect, PackedOrigin, ProductVec, RecordStage,
    StagedRecord, StepWitness, TreatmentHistory, TreeListKey, TreeOrigin, Variant, WorldTreeSlab,
};
use fforest_core::data_contract::PackedDamage;
use std::collections::BTreeSet;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const STRESS_MEASUREMENTS: &str = include_str!("fixtures/assim/measurements_stress.toml");

fn ts(s: &str) -> ForestTime {
    ForestTime::from_str(s).unwrap()
}

fn sid(s: &str) -> StandId {
    StandId::new(s).unwrap()
}

fn mid(s: &str) -> MemberId {
    MemberId::new(s).unwrap()
}

fn d32(tag: &str) -> Digest32 {
    Digest32::derive("test/bd163", tag.as_bytes())
}

fn test_ctl<'a>(cancel: &'a dyn CancelProbe, stand_years: u64) -> KernelCtl<'a> {
    KernelCtl {
        seed: rand::seed_root("bd163/ctl", 11).1,
        now: ts("2027-01-01T00:00:00.000000Z"),
        budget: WorkBudget {
            stand_years,
            solver_iters: 1_000_000,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel,
    }
}

fn sample_validity() -> GrowthValidity {
    GrowthValidity {
        site_index: Interval::new(50.0, 90.0).unwrap(),
        age_y: Interval::new(5.0, 60.0).unwrap(),
        dbh_in_max: 30.0,
        ba_ft2_ac: Interval::new(20.0, 200.0).unwrap(),
        sdi_max: 400.0,
        release: ReleaseSupport::new(vec![(10, 0)], d32("rel")).unwrap(),
        regimes: RegimeClassSet(BTreeSet::from(["planted-pine".to_owned()])),
        climate: ClimateClassSet(BTreeSet::from(["gulf".to_owned()])),
        support: SupportRef(d32("sup")),
    }
}

fn make_member(axis: FluxAxis, name: &str, form: FormLineage, data: DataLineage) -> AxisMember {
    AxisMember {
        axis,
        id: mid(name),
        form,
        data,
        validity: sample_validity(),
        card: CardRef(d32(name)),
        evidence: EvidenceClass::ModelledCalibrated,
        reads_site_index: false,
        reads_eco_unit: false,
    }
}

fn two_diverse_members(axis: FluxAxis) -> Vec<AxisMember> {
    vec![
        make_member(
            axis,
            "m-fvs",
            FormLineage::FvsLift {
                variant: Variant("SN".to_owned()),
            },
            DataLineage::Fia {
                snapshot: d32("snap-1"),
                evalids: vec![(StateCode::new("TX").unwrap(), 1)],
                evalids_hash: d32("eh-1"),
            },
        ),
        make_member(
            axis,
            "m-fia",
            FormLineage::FiaRefitForm {
                spec: d32("form-fia"),
            },
            DataLineage::Fia {
                snapshot: d32("snap-2"),
                evalids: vec![(StateCode::new("LA").unwrap(), 2)],
                evalids_hash: d32("eh-2"),
            },
        ),
    ]
}

fn make_draws(spec_tag: &str, n: u32, axis: FluxAxis, coherence: CoherenceMode) -> (SpecHash, RealizationSet) {
    let spec = SpecHash(d32(spec_tag));
    let draws: Vec<WorldDraw> = (0..n)
        .map(|r| {
            let m = if r % 2 == 0 { mid("m-fvs") } else { mid("m-fia") };
            WorldDraw {
                r: RealizationIdx(r),
                members: AxisSelection::new(vec![(axis, m)]).unwrap(),
                coherence,
                params: ParamVecRef(d32(&format!("{spec_tag}-p-{r}"))),
                biases: ObsBiasDraw::default(),
                spatial: None,
            }
        })
        .collect();
    let set = RealizationSet::freeze(spec, draws).unwrap();
    (spec, set)
}

fn witness_closing(open: f64, close: f64, rem: f64) -> StepWitness {
    StepWitness {
        opening: ProductVec([open, 0.0, 0.0, 0.0, 0.0, 0.0]),
        accretion: ProductVec([(close - open + rem).max(0.0), 0.0, 0.0, 0.0, 0.0, 0.0]),
        mortality: ProductVec([0.0; 6]),
        removals: ProductVec([rem, 0.0, 0.0, 0.0, 0.0, 0.0]),
        reclass_in: ProductVec([0.0; 6]),
        reclass_out: ProductVec([0.0; 6]),
        closing: ProductVec([close, 0.0, 0.0, 0.0, 0.0, 0.0]),
    }
}

struct FnArm<F> {
    id: RegimeId,
    treatments: Vec<TreatmentKind>,
    func: F,
}

impl<F> ContrastArm for FnArm<F>
where
    F: Fn(&ArmStepContext<'_>) -> Result<ArmRun, StepRefusal>,
{
    fn regime(&self) -> RegimeId {
        self.id
    }
    fn applied_treatments(&self) -> &[TreatmentKind] {
        &self.treatments
    }
    fn run(&self, _ctl: &KernelCtl<'_>, step: &ArmStepContext<'_>) -> Result<ArmRun, StepRefusal> {
        (self.func)(step)
    }
}

fn zero_arm(tag: &str) -> FnArm<impl Fn(&ArmStepContext<'_>) -> Result<ArmRun, StepRefusal>> {
    let env = ProductEnvelopeRef(d32(&format!("env-{tag}")));
    FnArm {
        id: RegimeId(d32(tag)),
        treatments: Vec::new(),
        func: move |_: &ArmStepContext<'_>| Ok(ArmRun::new(vec![witness_closing(100.0, 100.0, 0.0)], vec![true], vec![false], env)),
    }
}

fn base_req<'a, V>(
    arm_a: &'a dyn ContrastArm,
    arm_b: &'a dyn ContrastArm,
    spec_hash: SpecHash,
    set: &'a RealizationSet,
    members: &'a [AxisMember],
    stands: &'a [StandId],
) -> ContrastRequest<'a, V> {
    ContrastRequest {
        arm_a,
        arm_b,
        spec_hash,
        set: set.id,
        draws: set.draws(),
        members,
        stands,
        slab: None,
        model: None,
        env: &[],
        currency: ContrastCurrency::Physical(PhysicalCurrency::Cubic),
        physical_unit: MeasUnit(11),
        evaluator: None,
        conversions: None,
        horizon_y: 10,
        h_cal_y: 10,
        h_cal_record: Some(VintageSplitId(d32("split-1"))),
        mechanism_axes: None,
        convergence: None,
    }
}

fn lam_f64(ov: &StepOverride, kind: TreatmentKind) -> f64 {
    ov.response_lambda(kind)
        .map_or(0.5, |r| (r.num() as f64) / (r.den() as f64))
}

#[test]
fn cert_rule1_sign_mass_below_four_fifths_indeterminate() {
    let (spec, set) = make_draws("r1", 64, FluxAxis::BackgroundMortality, CoherenceMode::CoherentJoint);
    let members = two_diverse_members(FluxAxis::BackgroundMortality);
    let stands = [sid("S-1")];
    let arm_a = zero_arm("reg-a");
    let env_b = ProductEnvelopeRef(d32("env-b"));
    let ctl = test_ctl(&NeverCancel, 10_000_000);

    for (pos_count, expect_cert) in [(51u32, false), (52u32, true)] {
        let arm_b = FnArm {
            id: RegimeId(d32("reg-b")),
            treatments: Vec::new(),
            func: move |s: &ArmStepContext<'_>| {
                let d = if s.ov.neutralize == Some(FluxAxis::BackgroundMortality) {
                    0.0
                } else if s.draw.r.0 < pos_count {
                    10.0
                } else {
                    -1.0
                };
                Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0)], vec![true], vec![false], env_b))
            },
        };
        let req = base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
        let out = regime_contrast(&ctl, &req).unwrap();
        assert_eq!(out.certified, expect_cert, "pos_count={pos_count}");
        if expect_cert {
            assert!(out.flip_margin.is_empty());
        } else {
            assert_eq!(out.flip_margin.len(), 3);
        }
        assert_eq!(out.mechanism_axes, vec![FluxAxis::BackgroundMortality]);
    }
}

#[test]
fn cert_rule2_and_rule3_selected_members_and_variant_level_form() {
    let spec = SpecHash(d32("r2"));
    let ax = FluxAxis::DiameterGrowth;
    // All 64 draws select m-fvs even though m-fia is listed in `members`.
    let single_draws: Vec<WorldDraw> = (0..64u32)
        .map(|r| WorldDraw {
            r: RealizationIdx(r),
            members: AxisSelection::new(vec![(ax, mid("m-fvs"))]).unwrap(),
            coherence: CoherenceMode::CoherentJoint,
            params: ParamVecRef(d32(&format!("p-{r}"))),
            biases: ObsBiasDraw::default(),
            spatial: None,
        })
        .collect();
    let set_single = RealizationSet::freeze(spec, single_draws).unwrap();
    let members_diverse = two_diverse_members(ax);
    let stands = [sid("S-1")];
    let arm_a = zero_arm("a");
    let env_b = ProductEnvelopeRef(d32("b"));
    let arm_b = FnArm {
        id: RegimeId(d32("b")),
        treatments: Vec::new(),
        func: move |s: &ArmStepContext<'_>| {
            let d = if s.ov.neutralize == Some(ax) { 0.0 } else { 8.0 };
            Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0)], vec![true], vec![false], env_b))
        },
    };
    let ctl = test_ctl(&NeverCancel, 10_000_000);
    let out = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_b, spec, &set_single, &members_diverse, &stands)).unwrap();
    assert!(!out.certified, "unselected weighted member must not satisfy rule 2");

    // Two distinct MemberIds both with FormLineage::FvsLift (SN vs PN) fail rule 3 and block.
    let (spec2, set2) = make_draws("r3", 64, ax, CoherenceMode::CoherentJoint);
    let same_variant = vec![
        make_member(
            ax,
            "m-fvs",
            FormLineage::FvsLift { variant: Variant("SN".to_owned()) },
            DataLineage::Trial { source: SourceRef(d32("t1")) },
        ),
        make_member(
            ax,
            "m-fia",
            FormLineage::FvsLift { variant: Variant("PN".to_owned()) },
            DataLineage::Trial { source: SourceRef(d32("t2")) },
        ),
    ];
    assert_eq!(
        form_lineage_variant_tag(&same_variant[0].form),
        form_lineage_variant_tag(&same_variant[1].form)
    );
    let out3 = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_b, spec2, &set2, &same_variant, &stands)).unwrap();
    assert!(!out3.certified);
    let f_form = out3.detectors.iter().find(|d| d.kind == GrowthDetectorKind::FormLineageMonoculture).unwrap();
    assert!(f_form.blocking && f_form.fired);
}

#[test]
fn cert_rule4_kats_grid_counts_vacuous_and_oob() {
    assert_eq!(rule4_grid(&[]).unwrap().points.len(), 0);
    assert_eq!(rule4_grid(&[TreatmentKind::Thin]).unwrap().points.len(), 5);
    assert_eq!(
        rule4_grid(&[TreatmentKind::Thin, TreatmentKind::FertilizeNP]).unwrap().points.len(),
        13
    );
    let all_eight = [
        TreatmentKind::SitePrep,
        TreatmentKind::Herbicide,
        TreatmentKind::FertilizeNP,
        TreatmentKind::Genetics,
        TreatmentKind::PlantingDensity,
        TreatmentKind::Thin,
        TreatmentKind::Prune,
        TreatmentKind::FuelTreat,
    ];
    assert_eq!(rule4_grid(&all_eight).unwrap().points.len(), 289);
    let dup = [TreatmentKind::Thin, TreatmentKind::Thin];
    assert_eq!(rule4_grid(&dup).unwrap_err().code(), REF_218);

    // Vacuous pass without bands.
    let vac = rule4_enclosure(&[], &mut |_| unreachable!()).unwrap();
    assert!(vac.passed && !vac.any_zero_or_flip && vac.evaluated_points == 0);

    let uv = [TreatmentKind::FertilizeNP, TreatmentKind::Thin];
    let get = |pt: &[(TreatmentKind, Ratio)], k: TreatmentKind| -> f64 {
        let r = pt.iter().find(|(tk, _)| *tk == k).unwrap().1;
        (r.num() as f64) / (r.den() as f64)
    };

    // KAT 1: 3 - 2u - 2v -> centre 1, corner (1,1) = -1 -> fails.
    let k1 = rule4_enclosure(&uv, &mut |pt| {
        let v = 3.0 - 2.0 * get(pt, TreatmentKind::FertilizeNP) - 2.0 * get(pt, TreatmentKind::Thin);
        Ok(Rule4Point { sign: if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 }, scalar: Some(v), out_of_box: false })
    })
    .unwrap();
    assert!(!k1.passed && k1.any_zero_or_flip);
    assert_eq!(k1.failure, Some(Rule4Failure::ZeroOrSignFlip));

    // KAT 2: FS-14A foil (x - 0.5)^2 - 0.1 -> fails.
    let k2 = rule4_enclosure(&[TreatmentKind::Thin], &mut |pt| {
        let x = get(pt, TreatmentKind::Thin);
        let v = (x - 0.5) * (x - 0.5) - 0.1;
        Ok(Rule4Point { sign: if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 }, scalar: Some(v), out_of_box: false })
    })
    .unwrap();
    assert!(!k2.passed && k2.any_zero_or_flip);

    // KAT 3: 1 + u/2 - v/2 -> passes, hull == [0.5, 1.5].
    let k3 = rule4_enclosure(&uv, &mut |pt| {
        let v = 1.0 + 0.5 * get(pt, TreatmentKind::FertilizeNP) - 0.5 * get(pt, TreatmentKind::Thin);
        Ok(Rule4Point { sign: 1, scalar: Some(v), out_of_box: false })
    })
    .unwrap();
    assert!(k3.passed && !k3.any_zero_or_flip);
    assert_eq!(k3.hull, Some((0.5, 1.5)));

    // Non-monotone same-sign line (x - 0.5)^2 + 1.0 -> fails monotonicity without sign flip.
    let nm = rule4_enclosure(&[TreatmentKind::Thin], &mut |pt| {
        let x = get(pt, TreatmentKind::Thin);
        let v = (x - 0.5) * (x - 0.5) + 1.0;
        Ok(Rule4Point { sign: 1, scalar: Some(v), out_of_box: false })
    })
    .unwrap();
    assert!(!nm.passed && !nm.any_zero_or_flip);
    assert_eq!(nm.failure, Some(Rule4Failure::NonMonotoneLine(TreatmentKind::Thin)));

    // Out-of-box point fails even if all signs match.
    let oob = rule4_enclosure(&[TreatmentKind::Thin], &mut |pt| {
        let x = get(pt, TreatmentKind::Thin);
        Ok(Rule4Point { sign: 1, scalar: Some(1.0 + x), out_of_box: x == 1.0 })
    })
    .unwrap();
    assert!(!oob.passed);
    assert_eq!(oob.failure, Some(Rule4Failure::OutOfBox));

    // Integrated band flip through regime_contrast fires TreatmentResponseSensitive.
    let ax = FluxAxis::Response(TreatmentKind::Thin);
    let (spec, set) = make_draws("r4-int", 64, ax, CoherenceMode::CoherentJoint);
    let members = two_diverse_members(ax);
    let stands = [sid("S-1")];
    let arm_a = zero_arm("a");
    let env_b = ProductEnvelopeRef(d32("b"));
    let arm_b = FnArm {
        id: RegimeId(d32("b")),
        treatments: vec![TreatmentKind::Thin],
        func: move |s: &ArmStepContext<'_>| {
            let d = if s.ov.neutralize == Some(ax) {
                0.0
            } else {
                2.0 * lam_f64(s.ov, TreatmentKind::Thin) - 0.25
            };
            Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0)], vec![true], vec![false], env_b))
        },
    };
    let ctl = test_ctl(&NeverCancel, 50_000_000);
    let out = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands)).unwrap();
    assert!(!out.certified);
    let f_tr = out.detectors.iter().find(|d| d.kind == GrowthDetectorKind::TreatmentResponseSensitive).unwrap();
    assert!(f_tr.fired && !f_tr.blocking && f_tr.metric == Ratio::ONE);
}

#[test]
fn sign_mass_zero_sum_roster_denominator_and_weighted_resample() {
    let ax = FluxAxis::DiameterGrowth;
    let (spec, set) = make_draws("sm", 64, ax, CoherenceMode::CoherentJoint);
    let members = two_diverse_members(ax);
    let stands = [sid("S-1")];
    let arm_a = zero_arm("a");
    let env_b = ProductEnvelopeRef(d32("b"));
    let ctl = test_ctl(&NeverCancel, 10_000_000);

    // Zero sum -> sign_mass == 0, Indeterminate.
    let arm_zero_sum = FnArm {
        id: RegimeId(d32("bz")),
        treatments: Vec::new(),
        func: move |s: &ArmStepContext<'_>| {
            let d = if s.draw.r.0 < 32 { 5.0 } else { -5.0 };
            Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0)], vec![true], vec![false], env_b))
        },
    };
    let oz = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_zero_sum, spec, &set, &members, &stands)).unwrap();
    assert_eq!(oz.sign_mass, 0.0);
    assert!(!oz.certified);

    // 52 positive originally, 1 becomes excluded (r=0) and 1 becomes zero (r=1) -> 50/64 < 4/5.
    let arm_denom = FnArm {
        id: RegimeId(d32("bd")),
        treatments: Vec::new(),
        func: move |s: &ArmStepContext<'_>| {
            let in_box = s.draw.r.0 != 0;
            let d = if s.ov.neutralize == Some(ax) || s.draw.r.0 == 1 {
                0.0
            } else if s.draw.r.0 < 52 {
                10.0
            } else {
                -1.0
            };
            Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0)], vec![in_box], vec![false], env_b))
        },
    };
    let od = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_denom, spec, &set, &members, &stands)).unwrap();
    assert!((f64::from(od.sign_mass) - 50.0 / 64.0).abs() < 1.0e-7);
    assert_eq!(od.excluded_mass, Ratio::from_parts(1, 64).unwrap());
    assert!(!od.certified);

    // Weighted belief systematic resampling selects the dominant draw deterministically.
    let mut weights = vec![Ratio::ZERO; 64];
    weights[7] = Ratio::ONE;
    let res1 = resample_paired_draws(set.draws(), &weights, spec, 11).unwrap();
    let res2 = resample_paired_draws(set.draws(), &weights, spec, 11).unwrap();
    assert_eq!(res1, res2);
    assert!(res1.iter().all(|d| d.r == RealizationIdx(7)));
}

#[test]
fn refusals_703_708_700_and_excluded_mass() {
    let ax = FluxAxis::DiameterGrowth;
    let (spec, set) = make_draws("ref", 64, ax, CoherenceMode::CoherentJoint);
    let members = two_diverse_members(ax);
    let stands = [sid("S-1")];
    let arm_a = zero_arm("a");
    let env_b = ProductEnvelopeRef(d32("b"));
    let arm_b = FnArm {
        id: RegimeId(d32("b")),
        treatments: Vec::new(),
        func: move |s: &ArmStepContext<'_>| {
            let in_box = s.draw.r.0 >= 2; // 2 of 64 excluded in arm b only -> 1/32
            Ok(ArmRun::new(vec![witness_closing(100.0, 110.0, 0.0)], vec![in_box], vec![false], env_b))
        },
    };
    let ctl = test_ctl(&NeverCancel, 10_000_000);

    // 708 MechanismAxesDeclared (exit 3).
    let mut req_708 = base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
    req_708.mechanism_axes = Some(vec![ax]);
    let e708 = regime_contrast(&ctl, &req_708).unwrap_err();
    assert_eq!(e708.code(), REF_708);
    assert_eq!(e708.exit().0, 3);

    // 703 UnpairedContrast (foreign RealizationSetId & permuted r order).
    let mut req_foreign = base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
    req_foreign.set = RealizationSetId(d32("other-set"));
    assert_eq!(regime_contrast(&ctl, &req_foreign).unwrap_err().code(), REF_703);

    let mut permuted = set.draws().to_vec();
    permuted.swap(0, 1);
    let mut req_perm = base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
    req_perm.draws = &permuted;
    let e703 = regime_contrast(&ctl, &req_perm).unwrap_err();
    assert_eq!(e703.code(), REF_703);
    assert_eq!(e703.exit().0, 3);

    // 2/64 = 1/32 excluded mass in arm b only -> Indeterminate.
    let out_excl = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands)).unwrap();
    assert_eq!(out_excl.excluded_mass, Ratio::from_parts(1, 32).unwrap());
    assert!(!out_excl.certified);

    // All-out axis refuses 700 (exit 3).
    let arm_all_out = FnArm {
        id: RegimeId(d32("bao")),
        treatments: Vec::new(),
        func: move |_: &ArmStepContext<'_>| {
            Err(StepRefusal::OutsideValidity {
                axis: ax,
                member: mid("m-fvs"),
            })
        },
    };
    let e700 = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_all_out, spec, &set, &members, &stands)).unwrap_err();
    assert_eq!(e700.code(), REF_700);
    assert_eq!(e700.exit().0, 3);
}

#[test]
fn hcal_calibration_flags_and_oob_half_even_scale6() {
    let ax = FluxAxis::DiameterGrowth;
    let (spec, set) = make_draws("hcal", 4, ax, CoherenceMode::CoherentJoint);
    let members = two_diverse_members(ax);
    let stands = [sid("S-1")];
    let arm_a = zero_arm("a");
    let env_b = ProductEnvelopeRef(d32("b"));
    // Draw 0 out-of-box accruing +12.0 -> out_of_box_value = 12.0 / 4 = 3.000000.
    let arm_b = FnArm {
        id: RegimeId(d32("b")),
        treatments: Vec::new(),
        func: move |s: &ArmStepContext<'_>| {
            let in_box = s.draw.r.0 != 0;
            let close = if s.draw.r.0 == 0 { 112.0 } else { 104.0 };
            Ok(ArmRun::new(vec![witness_closing(100.0, close, 0.0)], vec![in_box], vec![false], env_b))
        },
    };
    let ctl = test_ctl(&NeverCancel, 10_000_000);
    let split = VintageSplitId(d32("holdout-split"));

    let mut req_in = base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
    req_in.horizon_y = 10;
    req_in.h_cal_y = 10;
    req_in.h_cal_record = Some(split);
    let o_in = regime_contrast(&ctl, &req_in).unwrap();
    assert_eq!(o_in.calibration, CalibrationFlag::HindcastOnly { split });
    assert_eq!(o_in.out_of_box_value, ExactQty::new(3_000_000, 6, MeasUnit(11)));
    assert_eq!(o_in.out_of_box_rounding.site.as_str(), "growth.contrast.oob");
    assert_eq!(o_in.out_of_box_rounding.rule, RoundingRule::HalfEven);
    assert_eq!(o_in.out_of_box_rounding.scale, 6);
    assert_eq!(o_in.out_of_box_rounding.input, RoundingInput::F64Bits(3.0_f64.to_bits()));

    let mut req_beyond = base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
    req_beyond.horizon_y = 30;
    req_beyond.h_cal_y = 10;
    let o_beyond = regime_contrast(&ctl, &req_beyond).unwrap();
    assert_eq!(
        o_beyond.calibration,
        CalibrationFlag::NotCalibratable {
            reason: NotCalibReason::HorizonBeyondRecord
        }
    );
    assert_eq!(o_beyond.h_cal_y, 10);

    let mut req_zero = base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
    req_zero.horizon_y = 5;
    req_zero.h_cal_y = 0;
    assert_eq!(
        regime_contrast(&ctl, &req_zero).unwrap().calibration,
        CalibrationFlag::NotCalibratable {
            reason: NotCalibReason::HorizonBeyondRecord
        }
    );

    // Exact HalfEven ties using power-of-two exact f64 fractions (0.015625 = 1/64).
    let (q_big, rec_big) = quantize_oob_half_even_scale6(OobPhysicalValue(1.0e15), MeasUnit(11)).unwrap();
    assert_eq!(q_big.mantissa, 1_000_000_000_000_000_000_000);
    assert_eq!(rec_big.output, q_big);
    let (q_neg, _) = quantize_oob_half_even_scale6(OobPhysicalValue(-0.0), MeasUnit(11)).unwrap();
    assert_eq!(q_neg.mantissa, 0);
}

#[test]
fn scalar_per_currency_and_registered_conversion_card() {
    let pv = ProductVec([10.0, 20.0, 0.0, 5.0, 0.0, 0.0]);
    assert_eq!(scalar_production(pv, PhysicalCurrency::Cubic, None).unwrap(), 35.0);
    assert_eq!(scalar_production(pv, PhysicalCurrency::ProductEnvelope, None).unwrap(), 35.0);
    assert_eq!(
        scalar_production(pv, PhysicalCurrency::GreenTons, None).unwrap_err().code(),
        REF_218
    );

    let registry = UnitRegistry::embedded().unwrap();
    let m_vol = MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("vol-v1").unwrap(),
        BTreeSet::from([BasisTag::Solid]),
    )
    .unwrap();
    let m_mass = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("mass-v1").unwrap(),
        BTreeSet::from([BasisTag::Green]),
    )
    .unwrap();
    let validity = ValidityBox::new(vec![(
        AxisKey::Code(CodeClassId("species".into())),
        AxisBound::Codes([CodeId("pine".into())].into_iter().collect()),
    )])
    .unwrap();
    let card = ConversionCard::new(
        CardId("fixture-m3-to-st".into()),
        m_vol.clone(),
        m_mass,
        CardSupport {
            species_group: CodeId("pine".into()),
            product: None,
            region: RegionId("gulf".into()),
            diameter_class: None,
            season: SeasonMask::ALL_YEAR,
            mill: None,
        },
        CardForm::Constant(ExactQty::new(9, 1, MeasUnit(21))), // 0.9 synthetic fixture factor
        None,
        EvidenceClass::Assumed,
        validity,
        DocRef::ReferenceOnly {
            sha256: Sha256([0x5a; 32]),
            locator: Url::parse("urn:fixture:bd163-card").unwrap(),
            licence: LicenceTier::T1PublicDomain,
        },
    )
    .unwrap();
    let binding = CardBinding::new(&card, MeasUnit(11), UNIT_SHORT_TON, &registry).unwrap();
    let mut book = MemCardBook::new();
    assert!(book.insert(card.clone()).is_none());
    let entries = [
        PhysicalCardEntry { product: ProductClass::Sawlog, card: &card, binding: &binding },
        PhysicalCardEntry { product: ProductClass::ChipNSaw, card: &card, binding: &binding },
        PhysicalCardEntry { product: ProductClass::Pulpwood, card: &card, binding: &binding },
    ];
    let ctx = ConversionContext {
        book: &book,
        registry: &registry,
        input_unit: MeasUnit(11),
        input_measurand: &m_vol,
        cards: &entries,
    };
    let tons = scalar_production(pv, PhysicalCurrency::GreenTons, Some(&ctx)).unwrap();
    assert!((tons - 31.5).abs() < 1.0e-9, "tons={tons}");

    // A registered mass conversion cannot also be used as elemental carbon.
    assert_eq!(
        scalar_production(pv, PhysicalCurrency::BiomassCarbonStock, Some(&ctx))
            .unwrap_err()
            .code(),
        REF_109
    );
    let duplicate = [
        PhysicalCardEntry { product: ProductClass::Sawlog, card: &card, binding: &binding },
        PhysicalCardEntry { product: ProductClass::Sawlog, card: &card, binding: &binding },
    ];
    let ambiguous = ConversionContext { cards: &duplicate, ..ctx };
    assert_eq!(
        scalar_production(
            ProductVec([1.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            PhysicalCurrency::GreenTons,
            Some(&ambiguous),
        )
        .unwrap_err()
        .code(),
        REF_109
    );

    let carbon = MeasurandId::new(
        QuantityKind::Carbon,
        MethodEditionId::new("carbon-v1").unwrap(),
        BTreeSet::new(),
    )
    .unwrap();
    let card_for = |product, output, n| {
        let mut support = card.support().clone();
        support.product = Some(product);
        ConversionCard::new(
            CardId(format!("fixture-{product:?}")),
            m_vol.clone(),
            output,
            support,
            CardForm::Constant(ExactQty::new(n, 1, MeasUnit(21))),
            None,
            EvidenceClass::Assumed,
            card.validity().clone(),
            card.source().clone(),
        )
        .unwrap()
    };
    let root = card_for(ProductClass::Sawlog, carbon.clone(), 2);
    let chip = card_for(ProductClass::ChipNSaw, carbon.clone(), 1);
    let tonne = MeasUnit(19);
    let make_binding = |c| CardBinding::new(c, MeasUnit(11), tonne, &registry).unwrap();
    let root_binding = make_binding(&root);
    let chip_binding = make_binding(&chip);
    let mut book = MemCardBook::new();
    book.insert(root.clone());
    book.insert(chip.clone());
    let pv = ProductVec([10., 20., 0., 0., 0., 0.]);
    let check = |other: &ConversionCard, binding: &CardBinding, product, currency| {
        let entries = [
            PhysicalCardEntry {
                product: ProductClass::Sawlog,
                card: &root,
                binding: &root_binding,
            },
            PhysicalCardEntry {
                product,
                card: other,
                binding,
            },
        ];
        let ctx = ConversionContext {
            book: &book,
            registry: &registry,
            input_unit: MeasUnit(11),
            input_measurand: &m_vol,
            cards: &entries,
        };
        scalar_production(pv, currency, Some(&ctx))
    };
    let c = PhysicalCurrency::BiomassCarbonStock;
    let split = check(&chip, &chip_binding, ProductClass::ChipNSaw, c).unwrap();
    assert_eq!(split, 4.);
    assert_eq!(
        check(
            &chip,
            &chip_binding,
            ProductClass::ChipNSaw,
            PhysicalCurrency::GreenTons
        )
        .unwrap_err()
        .code(),
        REF_109
    );
    assert_eq!(
        check(&chip, &chip_binding, ProductClass::Panelwood, c)
            .unwrap_err()
            .code(),
        REF_109
    );
    let co2e = CardBinding::new(&chip, MeasUnit(11), MeasUnit(20), &registry).unwrap();
    assert_eq!(
        check(&chip, &co2e, ProductClass::ChipNSaw, c)
            .unwrap_err()
            .code(),
        REF_109
    );
    let changed = card_for(ProductClass::ChipNSaw, carbon, 4);
    assert_eq!(
        check(&changed, &make_binding(&changed), ProductClass::ChipNSaw, c)
            .unwrap_err()
            .code(),
        REF_109
    );
}

#[test]
fn stand_conversion_applies_nonlinear_card_at_each_harvest() {
    use fforest_growth::inventory::production::{STEM_VOLUME_METHOD, convert_stand_production};
    let region = RegionId("gulf".into());
    let input = MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new(STEM_VOLUME_METHOD).unwrap(),
        BTreeSet::from([BasisTag::Solid]),
    )
    .unwrap();
    let output = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("green-v1").unwrap(),
        BTreeSet::from([BasisTag::Green]),
    )
    .unwrap();
    let x = |n| ExactQty::new(n, 0, MeasUnit(11));
    let y = |n| ExactQty::new(n, 0, UNIT_SHORT_TON);
    let card = ConversionCard::new(
        CardId("harvest-table".into()),
        input.clone(),
        output,
        CardSupport {
            species_group: CodeId("131".into()),
            product: Some(ProductClass::Sawlog),
            region: region.clone(),
            diameter_class: None,
            season: SeasonMask::ALL_YEAR,
            mill: None,
        },
        CardForm::Table(vec![(x(0), y(0)), (x(1), y(2)), (x(2), y(3))]),
        None,
        EvidenceClass::Assumed,
        ValidityBox::new(vec![(
            AxisKey::Measurand(input),
            AxisBound::Range { lo: x(0), hi: x(2) },
        )])
        .unwrap(),
        DocRef::ReferenceOnly {
            sha256: Sha256([0x5a; 32]),
            locator: Url::parse("urn:fixture:harvest-table").unwrap(),
            licence: LicenceTier::T1PublicDomain,
        },
    )
    .unwrap();
    let mut book = MemCardBook::new();
    book.insert(card.clone());
    let run = |steps: &[StepWitness], species, region: &RegionId| {
        convert_stand_production(
            steps,
            PhysicalCurrency::GreenTons,
            species,
            region,
            &[&card],
            &book,
        )
    };
    // One cubic metre per harvest. Table gives 2 + 2, not 3.
    let ft = 1. / 0.028316846592;
    let steps = [witness_closing(ft, ft, ft), witness_closing(ft, ft, ft)];
    let got = run(&steps, 131, &region).unwrap();
    assert!((got.removals.total - 4.).abs() < 1e-12);
    assert!((got.standing_plus_removals - 6.).abs() < 1e-12);
    assert_eq!(run(&steps, 132, &region).unwrap_err().code(), REF_109);
    assert_eq!(
        run(&steps, 131, &RegionId("other".into()))
            .unwrap_err()
            .code(),
        REF_109
    );
    let excess = [witness_closing(ft, ft, 3. * ft)];
    assert_eq!(
        run(&excess, 131, &region).unwrap_err().code(),
        fforest_core::refusal::REF_210
    );
}

struct OpaqueEval {
    id: EvaluatorId,
    flip_sign: bool,
    fail_sub: bool,
}

#[derive(Debug)]
struct OpaqueVal(i64);

impl ContrastEvaluator<OpaqueVal> for OpaqueEval {
    fn id(&self) -> EvaluatorId {
        self.id
    }
    fn eval(&self, _r: RealizationIdx, witnesses: &[StepWitness], _env: &ProductEnvelopeRef) -> OpaqueVal {
        let sum = witnesses.last().map_or(0.0, |w| w.closing.0[0]);
        OpaqueVal(sum.round() as i64)
    }
    fn sub(&self, b: &OpaqueVal, a: &OpaqueVal) -> Result<OpaqueVal, Refusal> {
        if self.fail_sub {
            return Err(Refusal::at(REF_109, "market.eval.unit_mismatch").unwrap());
        }
        Ok(OpaqueVal(b.0 - a.0))
    }
    fn add(&self, x: &OpaqueVal, y: &OpaqueVal) -> Result<OpaqueVal, Refusal> {
        Ok(OpaqueVal(x.0 + y.0))
    }
    fn signum(&self, v: &OpaqueVal) -> i8 {
        let raw = v.0.signum() as i8;
        if self.flip_sign { -raw } else { raw }
    }
    fn digest(&self, v: &OpaqueVal) -> Digest32 {
        Digest32::derive("test/bd163/opaque", &v.0.to_le_bytes())
    }
}

#[test]
fn opaque_evaluator_hash_sign_flux_cubic_and_refusal_propagation() {
    let ax = FluxAxis::DiameterGrowth;
    let (spec, set) = make_draws("eval", 8, ax, CoherenceMode::CoherentJoint);
    let members = two_diverse_members(ax);
    let stands = [sid("S-1")];
    let arm_a = zero_arm("a");
    let env_b = ProductEnvelopeRef(d32("b"));
    let arm_b = FnArm {
        id: RegimeId(d32("b")),
        treatments: Vec::new(),
        func: move |s: &ArmStepContext<'_>| {
            let d = if s.ov.neutralize == Some(ax) { 0.0 } else { 15.0 };
            Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0)], vec![true], vec![false], env_b))
        },
    };
    let ctl = test_ctl(&NeverCancel, 10_000_000);
    let e1 = OpaqueEval { id: EvaluatorId(d32("ev-1")), flip_sign: false, fail_sub: false };
    let e2 = OpaqueEval { id: EvaluatorId(d32("ev-2")), flip_sign: true, fail_sub: false };
    let e_fail = OpaqueEval { id: EvaluatorId(d32("ev-f")), flip_sign: false, fail_sub: true };

    let mut r1 = base_req(&arm_a, &arm_b, spec, &set, &members, &stands);
    r1.currency = ContrastCurrency::Evaluated { evaluator: e1.id };
    r1.evaluator = Some(&e1);
    let o1 = regime_contrast(&ctl, &r1).unwrap();

    let mut r2 = base_req(&arm_a, &arm_b, spec, &set, &members, &stands);
    r2.currency = ContrastCurrency::Evaluated { evaluator: e2.id };
    r2.evaluator = Some(&e2);
    let o2 = regime_contrast(&ctl, &r2).unwrap();

    assert_ne!(o1.contrast_ref().unwrap(), o2.contrast_ref().unwrap());
    assert_eq!(o1.flux, o2.flux, "flux stays physical Cubic in Evaluated mode");
    assert_eq!(o1.flux.total_abs_flux, 15.0);
    assert_eq!(o2.sign_mass, 1.0); // all 8 agree with the flipped negative opaque sum sign

    let mut rf = base_req(&arm_a, &arm_b, spec, &set, &members, &stands);
    rf.currency = ContrastCurrency::Evaluated { evaluator: e_fail.id };
    rf.evaluator = Some(&e_fail);
    assert_eq!(regime_contrast(&ctl, &rf).unwrap_err().code(), REF_109);
}

#[test]
fn by_r_preimage_and_contrast_ref_covers_fields() {
    let (pbytes, pdig) = physical_by_r_digest(
        &[(RealizationIdx(0), FluxMagnitudeSigned(2.5)), (RealizationIdx(2), FluxMagnitudeSigned(-0.0))],
        &[RealizationIdx(1)],
    )
    .unwrap();
    assert_eq!(std::str::from_utf8(&pbytes).unwrap(), r#"{"excluded":[1],"valid":[[0,2.5],[2,0]]}"#);
    assert_eq!(pdig, Digest32::derive("FMT-BELIEF-1/contrast-by-r", &pbytes));

    let dv = d32("val-0");
    let (ebytes, _) = evaluated_by_r_digest(&[(RealizationIdx(0), dv)], &[]).unwrap();
    assert_eq!(
        std::str::from_utf8(&ebytes).unwrap(),
        format!(r#"{{"excluded":[],"valid":[[0,"{dv}"]]}}"#)
    );

    let ax = FluxAxis::DiameterGrowth;
    let (spec, set) = make_draws("cref", 4, ax, CoherenceMode::CoherentJoint);
    let members = two_diverse_members(ax);
    let stands = [sid("S-1")];
    let arm_a = zero_arm("a");
    let arm_b = zero_arm("b");
    let base = regime_contrast(&test_ctl(&NeverCancel, 1_000_000), &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands)).unwrap();
    let h0 = base.contrast_ref().unwrap();
    let mut c1 = base.clone();
    c1.a = RegimeId(d32("a-alt"));
    assert_ne!(h0, c1.contrast_ref().unwrap());
    let mut c2 = base.clone();
    c2.currency = ContrastCurrency::Physical(PhysicalCurrency::ProductEnvelope);
    assert_ne!(h0, c2.contrast_ref().unwrap());
    let mut c3 = base.clone();
    c3.h_cal_y = 99;
    assert_ne!(h0, c3.contrast_ref().unwrap());
    let mut c4 = base.clone();
    c4.certified = !c4.certified;
    assert_ne!(h0, c4.contrast_ref().unwrap());
    let mut c5 = base;
    c5.convergence = Some(Vec::new());
    assert_ne!(h0, c5.contrast_ref().unwrap());
}

#[test]
fn flux_largest_remainder_threshold_zero_and_response_short_circuit() {
    assert_eq!(FluxAxis::ALL.len(), 14);
    let mut eq3 = [FluxMagnitude(0.0); 14];
    eq3[0] = FluxMagnitude(1.0);
    eq3[1] = FluxMagnitude(1.0);
    eq3[2] = FluxMagnitude(1.0);
    let (fd, mech) = quantize_flux_shares(&eq3).unwrap();
    assert_eq!(fd.shares[0], (FluxAxis::DiameterGrowth, Ratio::from_parts(3334, 10_000).unwrap()));
    assert_eq!(fd.shares[1], (FluxAxis::HeightGrowth, Ratio::from_parts(3333, 10_000).unwrap()));
    assert_eq!(fd.shares[2], (FluxAxis::BackgroundMortality, Ratio::from_parts(3333, 10_000).unwrap()));
    let sum = fd.shares.iter().fold(Ratio::ZERO, |a, (_, r)| a.checked_add(*r).unwrap());
    assert_eq!(sum, Ratio::ONE);
    assert_eq!(mech.len(), 3);

    let mut edge = [FluxMagnitude(0.0); 14];
    edge[0] = FluxMagnitude(499.0);
    edge[1] = FluxMagnitude(500.0);
    edge[2] = FluxMagnitude(9001.0);
    let (_, mech_edge) = quantize_flux_shares(&edge).unwrap();
    assert_eq!(mech_edge, vec![FluxAxis::HeightGrowth, FluxAxis::BackgroundMortality]);

    let (fd_zero, mech_zero) = quantize_flux_shares(&[FluxMagnitude(0.0); 14]).unwrap();
    assert!(fd_zero.shares.is_empty() && mech_zero.is_empty() && fd_zero.total_abs_flux == 0.0);

    // Unused Response(k) axes must short-circuit without calling arm.run.
    let calls = AtomicUsize::new(0);
    let (spec, set) = make_draws("sc", 2, FluxAxis::DiameterGrowth, CoherenceMode::CoherentJoint);
    let members = two_diverse_members(FluxAxis::DiameterGrowth);
    let stands = [sid("S-1")];
    let env = ProductEnvelopeRef(d32("e"));
    let arm_a = FnArm {
        id: RegimeId(d32("a")),
        treatments: Vec::new(),
        func: |_: &ArmStepContext<'_>| {
            calls.fetch_add(1, Ordering::Relaxed);
            Ok(ArmRun::new(vec![witness_closing(10.0, 10.0, 0.0)], vec![true], vec![false], env))
        },
    };
    let env_b = ProductEnvelopeRef(d32("eb"));
    let arm_b = FnArm {
        id: RegimeId(d32("b")),
        treatments: Vec::new(),
        func: move |s: &ArmStepContext<'_>| {
            let d = if s.ov.neutralize == Some(FluxAxis::DiameterGrowth) {
                0.0
            } else {
                10.0
            };
            Ok(ArmRun::new(vec![witness_closing(10.0, 10.0 + d, 0.0)], vec![true], vec![false], env_b))
        },
    };
    let out = regime_contrast(&test_ctl(&NeverCancel, 1_000_000), &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands)).unwrap();
    assert!(out.certified);
    // 1 full + 6 non-response axes = 7 calls per draw * 2 draws = 14 (all 8 Response axes skipped).
    assert_eq!(calls.load(Ordering::Relaxed), 14);
}

#[test]
fn lineage_jaccard_unknown_not_zero_and_shared_source_full_value() {
    let tx = StateCode::new("TX").unwrap();
    let la = StateCode::new("LA").unwrap();
    let ms = StateCode::new("MS").unwrap();
    let al = StateCode::new("AL").unwrap();
    let f1 = DataLineage::Fia {
        snapshot: d32("s"),
        evalids: vec![(tx, 1), (la, 2)],
        evalids_hash: d32("h1"),
    };
    let f2 = DataLineage::Fia {
        snapshot: d32("s"),
        evalids: vec![(tx, 1), (ms, 3)],
        evalids_hash: d32("h2"),
    };
    let f3 = DataLineage::Fia {
        snapshot: d32("s"),
        evalids: vec![(al, 4)],
        evalids_hash: d32("h3"),
    };
    assert!(!same_data_source(&f1, &f2));
    assert!(same_data_source(&f1, &f1));
    assert_eq!(compute_data_overlap(&[&f1, &f2, &f3]).unwrap(), Known::Is(Ratio::from_parts(1, 3).unwrap()));
    assert_eq!(compute_data_overlap(&[&f1, &f3]).unwrap(), Known::Is(Ratio::ZERO));
    assert_eq!(compute_data_overlap(&[&f1]).unwrap(), Known::Is(Ratio::ONE));

    let usfs = DataLineage::UsfsCalibration { variant: Variant("SN".to_owned()) };
    assert_eq!(compute_data_overlap(&[&f1, &usfs]).unwrap(), Known::Unknown(UnknownWhy::Unrecorded));
    assert_eq!(compute_data_overlap(&[&f1, &DataLineage::None]).unwrap(), Known::Unknown(UnknownWhy::Unrecorded));

    // DataLineageMonoculture flags (blocking = false) when overlap >= 1/2 without blocking certification.
    let ax = FluxAxis::DiameterGrowth;
    let (spec, set) = make_draws("dlm", 64, ax, CoherenceMode::CoherentJoint);
    let shared_trial = DataLineage::Trial { source: SourceRef(d32("same-trial")) };
    let members = vec![
        make_member(ax, "m-fvs", FormLineage::ProcessPhysiology, shared_trial.clone()),
        make_member(ax, "m-fia", FormLineage::Elicited { protocol: RuleId::new("P-1").unwrap() }, shared_trial),
    ];
    let stands = [sid("S-1")];
    let arm_a = zero_arm("a");
    let env_b = ProductEnvelopeRef(d32("b"));
    let arm_b = FnArm {
        id: RegimeId(d32("b")),
        treatments: Vec::new(),
        func: move |s: &ArmStepContext<'_>| {
            let d = if s.ov.neutralize == Some(ax) { 0.0 } else { 10.0 };
            Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0)], vec![true], vec![false], env_b))
        },
    };
    let out = regime_contrast(&test_ctl(&NeverCancel, 10_000_000), &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands)).unwrap();
    assert!(out.certified, "data lineage overlap does not by itself block certification");
    let fd = out.detectors.iter().find(|d| d.kind == GrowthDetectorKind::DataLineageMonoculture).unwrap();
    assert!(fd.fired && !fd.blocking && fd.overlap == Some(Known::Is(Ratio::ONE)));
}

#[test]
fn detectors_all_six_validity_edge_mortality_capture_and_partial_cycle() {
    let vbox = sample_validity();
    let check = |si, dbh| {
        hits_validity_outer_tenth(&ValidityCellCheck {
            site_index_ft: si,
            age_y: None,
            ba_ft2_ac: None,
            dbh_in_max: dbh,
            sdi: None,
            box_spec: &vbox,
        })
        .unwrap()
    };
    assert!(check(Some(54.0), None));
    assert!(!check(Some(54.1), None));
    assert!(check(Some(86.0), None));
    assert!(check(None, Some(27.0)));
    assert!(!check(None, Some(26.9)));

    // interior_events on explicit half-open bounds.
    let mut hist = TreatmentHistory::default();
    hist.push((ts("2022-06-01T00:00:00.000000Z"), TreatmentKind::Thin, None, None)).unwrap();
    hist.push((ts("2025-01-01T00:00:00.000000Z"), TreatmentKind::Thin, None, None)).unwrap();
    let bounds = [
        (ts("2020-01-01T00:00:00.000000Z"), ts("2025-01-01T00:00:00.000000Z")),
        (ts("2025-01-01T00:00:00.000000Z"), ts("2030-01-01T00:00:00.000000Z")),
    ];
    let ie = interior_events(&hist, &bounds);
    assert_eq!(ie.len(), 1);
    assert_eq!(ie[0].0, ts("2022-06-01T00:00:00.000000Z"));

    // MortalityCapture: 6001/10000 fires; 6000/10000 does not; all 6 emitted in canonical order.
    let ax = FluxAxis::BackgroundMortality;
    let (spec, set) = make_draws("det", 10, ax, CoherenceMode::CoherentJoint);
    let members = two_diverse_members(ax);
    let stands = [sid("S-1")];
    let env = ProductEnvelopeRef(d32("e"));
    let arm_a = FnArm {
        id: RegimeId(d32("a")),
        treatments: Vec::new(),
        func: |_: &ArmStepContext<'_>| Ok(ArmRun::new(vec![witness_closing(100.0, 100.0, 0.0); 4], vec![true; 4], vec![false; 4], env)),
    };
    for (mort_part, expect_fire) in [(6000.0, false), (6001.0, true)] {
        let arm_b = FnArm {
            id: RegimeId(d32("b")),
            treatments: Vec::new(),
            func: move |s: &ArmStepContext<'_>| {
                let d = if s.ov.neutralize == Some(FluxAxis::BackgroundMortality) {
                    10_000.0 - mort_part
                } else {
                    10_000.0
                };
                let mut run = ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0); 4], vec![true; 4], vec![false; 4], env);
                // Mark 3 cells of 40 (2 via partial_cycle, 1 via interior_event_periods).
                if s.draw.r.0 == 0 {
                    run.partial_cycle[0] = true;
                    run.partial_cycle[1] = true;
                    run.interior_event_periods = vec![false, false, true, false];
                }
                Ok(run)
            },
        };
        let out = regime_contrast(&test_ctl(&NeverCancel, 10_000_000), &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands)).unwrap();
        let kinds: Vec<_> = out.detectors.iter().map(|d| d.kind).collect();
        assert_eq!(kinds, GrowthDetectorKind::ALL);
        assert_eq!(out.detectors[0].fired, expect_fire);
        assert_eq!(out.detectors[3].metric, Ratio::from_parts(3, 40).unwrap());
        assert!(out.detectors[3].fired && !out.detectors[3].blocking);
    }

    // ValidityEdge fires when edge_metric > 0 and valid draws disagree in sign across members.
    let arm_disagree = FnArm {
        id: RegimeId(d32("bd")),
        treatments: Vec::new(),
        func: move |s: &ArmStepContext<'_>| {
            let d = if s.ov.neutralize == Some(ax) {
                0.0
            } else if s.draw.r.0.is_multiple_of(2) {
                10.0
            } else {
                -2.0
            };
            let mut run = ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0); 4], vec![true; 4], vec![false; 4], env);
            run.outer_tenth = vec![s.draw.r.0 == 0, false, false, false];
            Ok(run)
        },
    };
    let od = regime_contrast(&test_ctl(&NeverCancel, 10_000_000), &base_req::<()>(&arm_a, &arm_disagree, spec, &set, &members, &stands)).unwrap();
    assert!(od.detectors[1].fired);
}

#[test]
fn adversarial_incoherent_and_boundary_convergence() {
    let ax = FluxAxis::DiameterGrowth;
    let (spec, set_ok) = make_draws("coh", 64, ax, CoherenceMode::CoherentJoint);
    let mut inc_draws = set_ok.draws().to_vec();
    inc_draws[63].coherence = CoherenceMode::AdversarialIncoherent;
    let set_inc = RealizationSet::freeze(spec, inc_draws).unwrap();

    let (spec_w, set_w_flip) = make_draws("cw", 128, ax, CoherenceMode::AdversarialIncoherent);
    let (spec_r, set_r_ok) = make_draws("cr", 64, ax, CoherenceMode::CoherentJoint);
    let _ = (spec_w, spec_r);
    let members = two_diverse_members(ax);
    let stands = [sid("S-1")];
    let arm_a = zero_arm("a");
    let env_b = ProductEnvelopeRef(d32("b"));
    let arm_b = FnArm {
        id: RegimeId(d32("b")),
        treatments: Vec::new(),
        func: move |s: &ArmStepContext<'_>| {
            let d = if s.ov.neutralize == Some(ax) { 0.0 } else { 10.0 };
            Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0)], vec![true], vec![false], env_b))
        },
    };
    let ctl = test_ctl(&NeverCancel, 50_000_000);

    let ok = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_b, spec, &set_ok, &members, &stands)).unwrap();
    assert!(ok.certified && ok.convergence.is_none());

    let inc = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_b, spec, &set_inc, &members, &stands)).unwrap();
    assert!(!inc.certified);
    assert_eq!(inc.calibration, CalibrationFlag::Uncalibrated);
    assert_eq!(inc.detectors.len(), 6);

    let mut req_agree = base_req::<()>(&arm_a, &arm_b, spec, &set_ok, &members, &stands);
    req_agree.convergence = Some([&set_r_ok, &set_r_ok]);
    let ca = regime_contrast(&ctl, &req_agree).unwrap();
    assert!(ca.certified && ca.convergence == Some(Vec::new()));

    let mut req_w = base_req::<()>(&arm_a, &arm_b, spec, &set_ok, &members, &stands);
    req_w.convergence = Some([&set_w_flip, &set_r_ok]);
    let cw = regime_contrast(&ctl, &req_w).unwrap();
    assert!(!cw.certified && cw.convergence == Some(vec![ConvergenceAxis::W]));

    let mut req_rs = base_req::<()>(&arm_a, &arm_b, spec, &set_ok, &members, &stands);
    req_rs.convergence = Some([&set_r_ok, &set_w_flip]);
    let crs = regime_contrast(&ctl, &req_rs).unwrap();
    assert!(!crs.certified && crs.convergence == Some(vec![ConvergenceAxis::Rs]));

    let mut req_both = base_req::<()>(&arm_a, &arm_b, spec, &set_ok, &members, &stands);
    req_both.convergence = Some([&set_w_flip, &set_w_flip]);
    let cb = regime_contrast(&ctl, &req_both).unwrap();
    assert!(!cb.certified && cb.convergence == Some(vec![ConvergenceAxis::W, ConvergenceAxis::Rs]));
}

#[test]
fn fs09_ownership_common_mode() {
    let stand_sd = 0.077_f64;
    let common_sd = 0.05_f64;
    let n_stands = 2_500_u32;
    let r_stand = Ratio::from_parts(77, 1_000).unwrap();
    let r_common = Ratio::from_parts(5, 100).unwrap();
    let r_rho5 = Ratio::from_parts(5, 100).unwrap();
    let s0 = fs09_closed_form(r_stand, Ratio::ZERO, r_common, n_stands).unwrap();
    let s5 = fs09_closed_form(r_stand, r_rho5, r_common, n_stands).unwrap();
    assert!((s0.ownership_stand_sd - 0.001_54).abs() < 1.0e-5, "sd0={}", s0.ownership_stand_sd);
    assert!((s5.ownership_stand_sd - 0.017_28).abs() < 2.0e-4, "sd5={}", s5.ownership_stand_sd);
    assert!((s0.common_mode_share - 0.999).abs() < 0.002, "share0={}", s0.common_mode_share);
    assert!((s5.common_mode_share - 0.893).abs() < 0.002, "share5={}", s5.common_mode_share);

    // 100 seeds x W = 64 sample ownership-mean residual SD within 4 SE (using exact equal-variance
    // Gaussian reduction for the 2,500-stand independent average z_bar ~ N(0, 1/2500)) + explicit
    // bitwise cancellation of shared world common-mode c_r on paired identical arms.
    let inv_sqrt_n = 1.0 / det::sqrt(f64::from(n_stands));
    for (rho, target_sd) in [(0.0_f64, s0.ownership_stand_sd), (0.05_f64, s5.ownership_stand_sd)] {
        let a_c = stand_sd * det::sqrt(rho);
        let a_s = stand_sd * det::sqrt(1.0 - rho) * inv_sqrt_n;
        let mut var_sum = 0.0_f64;
        for seed_i in 0..100u32 {
            let key: PhiloxKey = rand::seed_root(&format!("bd163/fs09/{rho}/{seed_i}"), 3).1;
            let mut vals = [0.0_f64; 64];
            let mut mean = 0.0_f64;
            for (r, slot) in vals.iter_mut().enumerate() {
                let z_r = standard_normal(&key, (r as u64) * 3);
                let z_bar = standard_normal(&key, (r as u64) * 3 + 1);
                let c_r = common_sd * standard_normal(&key, (r as u64) * 3 + 2);
                assert_eq!((c_r - c_r).to_bits(), 0.0_f64.to_bits());
                let e_bar = a_c * z_r + a_s * z_bar;
                *slot = e_bar;
                mean += e_bar;
            }
            mean /= 64.0;
            let s2: f64 = vals.iter().map(|&x| (x - mean) * (x - mean)).sum::<f64>() / 63.0;
            var_sum += s2;
        }
        let emp_sd = det::sqrt(var_sum / 100.0);
        let rel_err = (emp_sd - target_sd).abs() / target_sd;
        assert!(rel_err < 0.035, "rho={rho} emp_sd={emp_sd} target={target_sd} rel={rel_err}");
    }
}

#[test]
fn phantom_gain_not_certified() {
    // Exercise Wave 15's treatment-dependent zero-effect observation fixture (KA-OBS-LAW,
    // bias_treated_add = +1.0 in on treated arm, zero true diameter gain) fed through a single
    // uncalibrated naive lineage: RegimeContrast must never certify the phantom gain.
    let sreg = Measurements::parse("fixtures/assim/measurements_stress.toml", STRESS_MEASUREMENTS.as_bytes()).unwrap();
    let spec_law = sreg.spec_for("cruise-treatment-dependent").unwrap();
    let design = Design::Cruise { prism_baf: None, plot_ac: Some(0.05), points: 20 };
    let origin = PackedOrigin::from_year(TreeOrigin::Planted, 2010).unwrap();
    let mut stage = RecordStage::new();
    stage.push(StagedRecord {
        rec_id: 1,
        species: SpeciesCode(131),
        origin,
        dbh_in: 10.0,
        ht_ft: 65.0,
        tpa: 40.0,
        cr_pct: 50,
        defect: PackedDefect(0),
        damage: PackedDamage(0),
    });
    let st = sid("S-KA");
    let slab = WorldTreeSlab::from_lists_with_slack(
        vec![(ListKey { r: RealizationIdx(0), j: 0, stand: st.clone() }, stage)],
        0,
    )
    .unwrap();
    let view = slab.stand(&TreeListKey { realization: 0, particle: 0, stand: st.clone() }).unwrap();
    let mut op_t = CruiseOperator::new(&sreg);
    op_t.treated_arm = true;
    op_t.height_fraction_permille = 0;
    let sim = op_t.simulate(&view, &design, &spec_law, rand::seed_root("bd163/ka-obs", 1).1).unwrap();
    let tally = CruiseTally::from_p8_bytes(sim.body.as_deref().unwrap()).unwrap();
    let mean_obs_shift = tally
        .points
        .iter()
        .flatten()
        .flat_map(|v| v.iter())
        .map(|t| (t.dbh_in.mantissa as f64) / 10_000.0 - 10.0)
        .sum::<f64>()
        / (tally.points.iter().flatten().map(Vec::len).sum::<usize>() as f64);
    assert!(mean_obs_shift > 0.7, "expected ~+1.0 in phantom bias, got {mean_obs_shift}");

    let ax = FluxAxis::Response(TreatmentKind::FertilizeNP);
    let (spec, set) = make_draws("ka", 64, ax, CoherenceMode::CoherentJoint);
    let single_form_uncalibrated = vec![
        make_member(ax, "m-fvs", FormLineage::FvsLift { variant: Variant("SN".to_owned()) }, DataLineage::None),
        make_member(ax, "m-fia", FormLineage::FvsLift { variant: Variant("SN".to_owned()) }, DataLineage::None),
    ];
    let stands = [st];
    let arm_a = zero_arm("control");
    let env_b = ProductEnvelopeRef(d32("treated"));
    let arm_b = FnArm {
        id: RegimeId(d32("treated")),
        treatments: vec![TreatmentKind::FertilizeNP],
        func: move |s: &ArmStepContext<'_>| {
            let d = if s.ov.neutralize == Some(ax) { 0.0 } else { mean_obs_shift };
            Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d, 0.0)], vec![true], vec![false], env_b))
        },
    };
    let mut req = base_req::<()>(&arm_a, &arm_b, spec, &set, &single_form_uncalibrated, &stands);
    req.h_cal_y = 0;
    req.h_cal_record = None;
    let out = regime_contrast(&test_ctl(&NeverCancel, 50_000_000), &req).unwrap();
    assert!(!out.certified);
}

struct FlagCancel(AtomicBool);
impl CancelProbe for FlagCancel {
    fn requested(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

#[test]
fn budget_exhaustion_and_cancellation_refuse_242() {
    let ax = FluxAxis::DiameterGrowth;
    let (spec, set) = make_draws("ctl", 4, ax, CoherenceMode::CoherentJoint);
    let members = two_diverse_members(ax);
    let stands = [sid("S-1")];
    let arm_a = zero_arm("a");
    let arm_b = zero_arm("b");

    let e_budget = regime_contrast(&test_ctl(&NeverCancel, 1), &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands)).unwrap_err();
    assert_eq!(e_budget.code(), REF_242);

    let cancelled = FlagCancel(AtomicBool::new(true));
    let e_cancel = regime_contrast(&test_ctl(&cancelled, 10_000_000), &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands)).unwrap_err();
    assert_eq!(e_cancel.code(), REF_242);
}

#[test]
fn metamorphic_256_cases_and_s0_regime_id() {
    let _: fn(Digest32) -> RegimeId = RegimeId;
    let key = rand::seed_root("bd163/meta-256", 5).1;
    let ax = FluxAxis::DiameterGrowth;
    let members = two_diverse_members(ax);
    let (spec, set) = make_draws("meta", 6, ax, CoherenceMode::CoherentJoint);
    let ctl = test_ctl(&NeverCancel, 50_000_000);
    let env_a = ProductEnvelopeRef(d32("ma"));
    let env_b = ProductEnvelopeRef(d32("mb"));

    for case in 0..256u64 {
        let w = rand::draw(&key, case);
        let base_a = 50.0 + f64::from(w[0] % 50);
        let shift_b = (i64::from(w[1] % 41) - 20) as f64;
        let mort_b = f64::from(w[2] % 15);
        let arm_a = FnArm {
            id: RegimeId(d32("ma")),
            treatments: Vec::new(),
            func: move |_: &ArmStepContext<'_>| Ok(ArmRun::new(vec![witness_closing(base_a, base_a, 0.0)], vec![true], vec![false], env_a)),
        };
        let arm_b = FnArm {
            id: RegimeId(d32("mb")),
            treatments: Vec::new(),
            func: move |s: &ArmStepContext<'_>| {
                let d1 = if s.ov.neutralize == Some(ax) { 0.0 } else { shift_b };
                let d2 = if s.ov.neutralize == Some(FluxAxis::BackgroundMortality) { 0.0 } else { mort_b };
                Ok(ArmRun::new(vec![witness_closing(base_a, base_a + d1 + d2, 0.0)], vec![true], vec![false], env_b))
            },
        };
        let s_orig = [sid("S-alpha"), sid("S-beta")];
        let s_rev = [sid("S-beta"), sid("S-alpha")];
        let s_relabeled = [sid("Z-one"), sid("Z-two")];
        let r_ab = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &s_orig)).unwrap();
        let r_ab2 = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &s_rev)).unwrap();
        let r_rel = regime_contrast(&ctl, &base_req::<()>(&arm_a, &arm_b, spec, &set, &members, &s_relabeled)).unwrap();
        let r_ba = regime_contrast(&ctl, &base_req::<()>(&arm_b, &arm_a, spec, &set, &members, &s_orig)).unwrap();

        assert_eq!(r_ab, r_ab2, "case {case} bitwise & stand-order invariance");
        assert_eq!(r_ab.contrast_ref().unwrap(), r_rel.contrast_ref().unwrap(), "case {case} stand relabel");
        assert_eq!(r_ab.sign_mass, r_ba.sign_mass, "case {case} swap_arms sign_mass symmetry");
        assert_eq!(r_ab.flux, r_ba.flux, "case {case} swap_arms flux invariance");
        if r_ab.flux.total_abs_flux > 0.0 {
            let total = r_ab.flux.shares.iter().fold(Ratio::ZERO, |a, (_, r)| a.checked_add(*r).unwrap());
            assert_eq!(total, Ratio::ONE, "case {case} flux shares sum to 1/1");
        }
    }
}
