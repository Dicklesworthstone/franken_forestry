//! Comprehensive BD-151 14-axis mechanism-flux family, sealed-member opacity, validity/release
//! box, paired-roster excluded mass, staged conservation/partial-cycle guards, `step_selection`
//! DDS composition order, kernel rows, and 512-case Philox `StepOverride::default()` identity tests.

use fforest_core::canonical;
use fforest_core::data_contract::{
    DbhProtocol, EcoUnitCode, FvsSnEcoUnit, PackedDamage, SpeciesCode, StateCode,
};
use fforest_core::ids::{
    CardRef, ClaimId, ClaimRef, ClimateDrawRef, Digest32, GrowthFamilyId, MemberId, ParamVecRef,
    RealizationIdx, RuleId, SourceRef, StandId, SupportRef,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
use fforest_core::lift::{det, philox::philox4x32_10};
use fforest_core::rand::seed_root;
use fforest_core::refusal::{REF_218, REF_220, REF_700, REF_701, REF_702, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, Interval, Known, Ratio, UnknownWhy};
use fforest_growth::cards::{
    BoxEdge, ClimateClassSet, EffectiveDensity, GrowthValidity, RegimeClassSet, ReleaseSupport,
    StandMetrics, TreatmentKind,
};
use fforest_growth::families::{
    AxisMember, AxisSelection, CoherenceBundle, CoherenceMode, DataLineage, DdsChain, DdsIn2,
    FamilyError, FluxAxis, FormLineage, GrowthFamily, GrowthModel, K_BA, MortalityProb,
    PartialCycleLaw, SelectionContext, StepBoxCheck, StepOverride, StepRefusal, ValidityReport,
    WorldDraw, axis_support, check_kernel_determinism, paired_validity, parse_kernel_rows,
    stand_metrics_from_view, step_checked, step_checked_with_box, step_selection,
    validate_growth_kernel_rows,
};
use fforest_growth::state::{
    EnvPeriod, ListKey, ObsBiasDraw, PackedDefect, PackedOrigin, Period, ProductVec, RecordStage,
    SiteDraw, StagedRecord, StandMeta, StandViewMut, StepWitness, TreatmentHistory, TreeOrigin,
    Variant, WorldTreeSlab,
};
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

fn ts(s: &str) -> ForestTime {
    ForestTime::from_str(s).unwrap()
}

fn mid(s: &str) -> MemberId {
    MemberId::new(s).unwrap()
}

fn ctl_bitwise<'a>(cancel: &'a NeverCancel) -> KernelCtl<'a> {
    let (_, seed) = seed_root("test/bd151", 151);
    KernelCtl {
        seed,
        now: ts("2027-01-01T00:00:00.000000Z"),
        budget: WorkBudget::ZERO,
        determinism: DeterminismClass::BitwisePortable,
        cancel,
    }
}

fn env_5y() -> (EnvPeriod, Period) {
    let dt = Period::new(ts("2027-01-01T00:00:00.000000Z"), 5).unwrap();
    (
        EnvPeriod {
            period: dt,
            climate: ClimateDrawRef(Digest32::derive("test/clim", b"c1")),
        },
        dt,
    )
}

fn box_sample(ba_lo: f64, ba_hi: f64, bins: Vec<(i32, i32)>) -> GrowthValidity {
    GrowthValidity {
        site_index: Interval::new(50.0, 90.0).unwrap(),
        age_y: Interval::new(5.0, 60.0).unwrap(),
        dbh_in_max: 24.0,
        ba_ft2_ac: Interval::new(ba_lo, ba_hi).unwrap(),
        sdi_max: 450.0,
        release: ReleaseSupport::new(bins, Digest32::derive("test/rel", b"1")).unwrap(),
        regimes: RegimeClassSet(BTreeSet::from(["planted-pine".to_owned()])),
        climate: ClimateClassSet(BTreeSet::from(["gulf-plain".to_owned()])),
        support: SupportRef(Digest32::derive("test/sup", b"1")),
    }
}

fn site_sample(si: Known<f32>, eco: Known<EcoUnitCode>) -> SiteDraw {
    SiteDraw {
        site_index: ClaimRef {
            id: ClaimId(Digest32::derive("test/si", b"1")),
            assessment: None,
        },
        site_index_ft: si,
        slope_permille: 40,
        slope_cos_aspect_permille: 20,
        slope_sin_aspect_permille: -15,
        eco_unit: eco,
        fvs_sn_eco_unit: Known::Is(FvsSnEcoUnit("232".to_owned())),
    }
}

fn meta_sample(at: &str, site: SiteDraw) -> StandMeta {
    StandMeta {
        stand: StandId::new("sabine-01").unwrap(),
        at: ts(at),
        site,
        dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
        history: TreatmentHistory::default(),
    }
}

fn slab_one(rows: &[(u32, TreeOrigin, u16, f32, f32, f32)]) -> WorldTreeSlab {
    let mut stage = RecordStage::with_capacity(rows.len());
    for &(id, orig, yr, dbh, ht, tpa) in rows {
        stage.push(StagedRecord {
            rec_id: id,
            species: SpeciesCode(131),
            origin: PackedOrigin::from_year(orig, yr).unwrap(),
            dbh_in: dbh,
            ht_ft: ht,
            tpa,
            cr_pct: 50,
            defect: PackedDefect(0),
            damage: PackedDamage::pack(0, 0, 0),
        });
    }
    WorldTreeSlab::from_lists(vec![(
        ListKey {
            r: RealizationIdx(0),
            j: 0,
            stand: StandId::new("sabine-01").unwrap(),
        },
        stage,
    )])
    .unwrap()
}

fn draw_with(sel: AxisSelection, coherence: CoherenceMode) -> WorldDraw {
    WorldDraw {
        r: RealizationIdx(0),
        members: sel,
        coherence,
        params: ParamVecRef(Digest32::derive("test/params", b"p1")),
        biases: ObsBiasDraw::default(),
        spatial: None,
    }
}

#[test]
fn flux_axis_all_is_14_in_canonical_order() {
    assert_eq!(FluxAxis::ALL.len(), 14);
    assert!(FluxAxis::ALL.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(FluxAxis::ALL[0], FluxAxis::DiameterGrowth);
    assert_eq!(FluxAxis::ALL[4], FluxAxis::Ingrowth);
    assert_eq!(
        FluxAxis::ALL[5],
        FluxAxis::Response(TreatmentKind::SitePrep)
    );
    assert_eq!(
        FluxAxis::ALL[12],
        FluxAxis::Response(TreatmentKind::FuelTreat)
    );
    assert_eq!(FluxAxis::ALL[13], FluxAxis::Climate);
}

#[test]
fn axis_selection_sorted_and_rejects_duplicate_axis() {
    let sel = AxisSelection::new(vec![
        (FluxAxis::Climate, mid("clim-stat")),
        (FluxAxis::DiameterGrowth, mid("fvs-sn")),
        (FluxAxis::BackgroundMortality, mid("fia-mort")),
    ])
    .unwrap();
    assert!(sel.is_canonical());
    assert_eq!(sel.0[0].0, FluxAxis::DiameterGrowth);
    assert_eq!(sel.0[1].0, FluxAxis::BackgroundMortality);
    assert_eq!(sel.0[2].0, FluxAxis::Climate);

    let err = AxisSelection::new(vec![
        (FluxAxis::DiameterGrowth, mid("fvs-sn")),
        (FluxAxis::DiameterGrowth, mid("fia-dg")),
    ])
    .unwrap_err();
    assert_eq!(err, FamilyError::DuplicateAxis(FluxAxis::DiameterGrowth));
}

#[test]
fn check_draw_unregistered_mix_requires_adversarial_tag_and_sealed_opaque() {
    let half = Ratio::new(1, 2).unwrap();
    let b_sel = AxisSelection::new(vec![
        (FluxAxis::DiameterGrowth, mid("fvs-sn")),
        (FluxAxis::BackgroundMortality, mid("fvs-mort")),
    ])
    .unwrap();
    let bundle = CoherenceBundle::new(
        CoherenceMode::CoherentJoint,
        b_sel.clone(),
        Digest32::derive("test/cov", b"1"),
        Digest32::derive("test/inv", b"1"),
        None,
    );
    let sealed_hash = Digest32::derive("test/sealed", b"secret-truth-1");
    let family = GrowthFamily::new(
        vec![
            (
                FluxAxis::DiameterGrowth,
                vec![(mid("fvs-sn"), half), (mid("fia-dg"), half)],
            ),
            (
                FluxAxis::BackgroundMortality,
                vec![(mid("fvs-mort"), half), (mid("fia-mort"), half)],
            ),
        ],
        vec![bundle.clone()],
        vec![sealed_hash],
    );

    // Published iterator skips sealed member completely (INV-P1).
    let published: Vec<_> = family.published_members().collect();
    assert_eq!(published.len(), 4);
    assert_eq!(family.sealed_hashes(), &[sealed_hash]);

    // Registered coherent mix passes CoherentJoint.
    assert!(
        family
            .check_draw(&draw_with(b_sel, CoherenceMode::CoherentJoint))
            .is_ok()
    );

    // Unregistered cross-axis mix fails CoherentJoint but passes AdversarialIncoherent.
    let mix = AxisSelection::new(vec![
        (FluxAxis::DiameterGrowth, mid("fvs-sn")),
        (FluxAxis::BackgroundMortality, mid("fia-mort")),
    ])
    .unwrap();
    assert_eq!(
        family.check_draw(&draw_with(mix.clone(), CoherenceMode::CoherentJoint)),
        Err(FamilyError::UnregisteredCoherentMix)
    );
    assert!(
        family
            .check_draw(&draw_with(mix, CoherenceMode::AdversarialIncoherent))
            .is_ok()
    );

    // Unknown member refused.
    let bad = AxisSelection::new(vec![(FluxAxis::DiameterGrowth, mid("ghost"))]).unwrap();
    assert!(matches!(
        family.check_draw(&draw_with(bad, CoherenceMode::AdversarialIncoherent)),
        Err(FamilyError::UnknownMember { .. })
    ));

    // compute_id covers sealed hashes and weights, and uses type-name derive_key ignoring self.id.
    let expected_bundle_id =
        Digest32::derive("CoherenceBundle", &canonical::encode(&bundle.body_value()).unwrap());
    assert_eq!(bundle.compute_id(), expected_bundle_id);
    let mut b_mut = bundle.clone();
    b_mut.id = Digest32([0xAA; 32]);
    assert_eq!(b_mut.compute_id(), expected_bundle_id);

    let expected_fam_id = GrowthFamilyId(Digest32::derive(
        "GrowthFamilyId",
        &canonical::encode(&family.body_value()).unwrap(),
    ));
    assert_eq!(family.compute_id(), expected_fam_id);
    let mut f_mut = family.clone();
    f_mut.id = GrowthFamilyId(Digest32([0x55; 32]));
    assert_eq!(f_mut.compute_id(), expected_fam_id);

    let mut f_sealed = family.clone();
    f_sealed.sealed[0] = Digest32::derive("test/sealed", b"secret-truth-2");
    assert_ne!(f_sealed.compute_id(), expected_fam_id);

    let mut f_weight = family.clone();
    f_weight.axes[0].1[0].1 = Ratio::new(3, 4).unwrap();
    assert_ne!(f_weight.compute_id(), expected_fam_id);

    // Canonical P-8 round-trip.
    let bytes = canonical::to_bytes(&family).unwrap();
    assert_eq!(canonical::from_bytes::<GrowthFamily>(&bytes).unwrap(), family);
}

#[test]
fn ceiling_release_limit_flooring_and_all_outside_refused() {
    let eff = |ba, pbal| EffectiveDensity {
        ba_ft2_ac: ba,
        pbal_ft2_ac: pbal,
    };
    assert_eq!(
        ReleaseSupport::floor_cell(eff(112.7, 50.0), eff(100.0, 50.2)),
        Some((12, -1))
    );

    let v = box_sample(40.0, 140.0, vec![(12, -1)]);
    let ok = StandMetrics {
        site_index_ft: Known::Is(70.0),
        age_y: Some(25),
        max_dbh_in: 18.0,
        ba_ft2_ac: 100.0,
        sdi: 250.0,
        regime_class: "planted-pine".to_owned(),
        climate_class: "gulf-plain".to_owned(),
    };
    assert_eq!(v.state_in_box(&ok), Ok(()));

    // Four planted ceiling/release failures.
    let mut hi_dbh = ok.clone();
    hi_dbh.max_dbh_in = 24.5;
    assert_eq!(v.state_in_box(&hi_dbh), Err(BoxEdge::DbhMax));

    let mut hi_ba = ok.clone();
    hi_ba.ba_ft2_ac = 150.0;
    assert_eq!(v.state_in_box(&hi_ba), Err(BoxEdge::BasalArea));

    let mut hi_sdi = ok.clone();
    hi_sdi.sdi = 451.0;
    assert_eq!(v.state_in_box(&hi_sdi), Err(BoxEdge::SdiMax));

    assert_eq!(
        v.removal_in_box(eff(112.7, 50.0), eff(100.0, 50.2)),
        Ok(())
    );
    assert_eq!(
        v.removal_in_box(eff(120.0, 50.0), eff(100.0, 40.0)),
        Err(BoxEdge::ReleaseCell)
    );

    // Empty bins puts every removal out of box (OPEN-GROW-17).
    let empty_rel = box_sample(40.0, 140.0, vec![]);
    assert_eq!(
        empty_rel.removal_in_box(eff(112.7, 50.0), eff(100.0, 50.2)),
        Err(BoxEdge::ReleaseCell)
    );

    // Both members out of box -> FFOREST-REF-700 exit 3.
    let m1 = AxisMember {
        axis: FluxAxis::DiameterGrowth,
        id: mid("m1"),
        form: FormLineage::FvsLift {
            variant: Variant("sn".to_owned()),
        },
        data: DataLineage::UsfsCalibration {
            variant: Variant("sn".to_owned()),
        },
        validity: v.clone(),
        card: CardRef(Digest32::derive("test/c", b"1")),
        evidence: EvidenceClass::ModelledCalibrated,
        reads_site_index: true,
        reads_eco_unit: true,
    };
    let m2 = AxisMember {
        id: mid("m2"),
        form: FormLineage::Elicited {
            protocol: RuleId::new("expert-v1").unwrap(),
        },
        data: DataLineage::Fia {
            snapshot: Digest32::derive("test/snap", b"1"),
            evalids: vec![(StateCode(*b"TX"), 482023)],
            evalids_hash: Digest32::derive("test/ev", b"1"),
        },
        reads_eco_unit: false,
        ..m1.clone()
    };
    let site = site_sample(
        Known::Is(70.0),
        Known::Is(EcoUnitCode("232Fa".to_owned())),
    );
    let err = axis_support(FluxAxis::DiameterGrowth, &[m1.clone(), m2.clone()], &site, &hi_ba)
        .unwrap_err();
    assert_eq!((err.code(), err.exit().0), (REF_700, 3));

    // ValidityReport counts stand-years cleanly.
    let rep = ValidityReport::from_counts(BTreeMap::from([(mid("m1"), 3)]), 12).unwrap();
    assert_eq!(rep.out_share, Ratio::new(1, 4).unwrap());

    // Canonical P-8 round-trip for AxisMember.
    let m_bytes = canonical::to_bytes(&m2).unwrap();
    assert_eq!(canonical::from_bytes::<AxisMember>(&m_bytes).unwrap(), m2);
}

#[test]
fn member_reading_unknown_input_refused_700() {
    let base_member = |name: &str, reads_si: bool, reads_eco: bool| AxisMember {
        axis: FluxAxis::DiameterGrowth,
        id: mid(name),
        form: FormLineage::ProcessPhysiology,
        data: DataLineage::Trial {
            source: SourceRef(Digest32::derive("test/src", name.as_bytes())),
        },
        validity: box_sample(40.0, 180.0, vec![]),
        card: CardRef(Digest32::derive("test/card", name.as_bytes())),
        evidence: EvidenceClass::ModelledCalibrated,
        reads_site_index: reads_si,
        reads_eco_unit: reads_eco,
    };
    let reader_si = base_member("reads-si", true, false);
    let agnostic = base_member("agnostic", false, false);
    let reader_eco = base_member("reads-eco", false, true);

    let site_no_si = site_sample(
        Known::Unknown(UnknownWhy::NoEvidence),
        Known::Is(EcoUnitCode("232Fa".to_owned())),
    );
    let metrics_no_si = StandMetrics {
        site_index_ft: Known::Unknown(UnknownWhy::NoEvidence),
        age_y: Some(20),
        max_dbh_in: 12.0,
        ba_ft2_ac: 95.0,
        sdi: 210.0,
        regime_class: "planted-pine".to_owned(),
        climate_class: "gulf-plain".to_owned(),
    };
    assert_eq!(reader_si.inputs_known(&site_no_si).unwrap_err().code(), REF_700);
    assert_eq!(
        axis_support(
            FluxAxis::DiameterGrowth,
            &[reader_si.clone(), agnostic.clone()],
            &site_no_si,
            &metrics_no_si
        )
        .unwrap(),
        vec![mid("agnostic")]
    );
    let err = axis_support(
        FluxAxis::DiameterGrowth,
        &[reader_si],
        &site_no_si,
        &metrics_no_si,
    )
    .unwrap_err();
    assert_eq!((err.code(), err.exit().0), (REF_700, 3));

    let site_no_eco = site_sample(
        Known::Is(72.0),
        Known::Unknown(UnknownWhy::NoCrosswalkRow),
    );
    let metrics_si = StandMetrics {
        site_index_ft: Known::Is(72.0),
        ..metrics_no_si
    };
    assert_eq!(
        reader_eco.inputs_known(&site_no_eco).unwrap_err().code(),
        REF_700
    );
    assert_eq!(
        axis_support(
            FluxAxis::DiameterGrowth,
            &[reader_eco.clone(), agnostic],
            &site_no_eco,
            &metrics_si
        )
        .unwrap(),
        vec![mid("agnostic")]
    );
    let err = axis_support(
        FluxAxis::DiameterGrowth,
        &[reader_eco],
        &site_no_eco,
        &metrics_si,
    )
    .unwrap_err();
    assert_eq!((err.code(), err.exit().0), (REF_700, 3));
}

#[test]
fn paired_excluded_mass_against_original_roster() {
    let w = Ratio::new(1, 64).unwrap();
    let roster: Vec<_> = (0..64u32).map(|r| (RealizationIdx(r), w)).collect();
    let out_a = BTreeSet::from([RealizationIdx(3), RealizationIdx(10)]);
    let out_b = BTreeSet::from([RealizationIdx(10), RealizationIdx(22), RealizationIdx(45)]);
    let pv = paired_validity(&roster, &out_a, &out_b).unwrap();
    assert_eq!(pv.valid.len(), 60);
    assert_eq!(pv.excluded_mass, Ratio::new(1, 16).unwrap());
    assert!(pv.indeterminate);

    let clean = paired_validity(&roster, &BTreeSet::new(), &BTreeSet::new()).unwrap();
    assert_eq!(clean.valid.len(), 64);
    assert_eq!(clean.excluded_mass, Ratio::ZERO);
    assert!(!clean.indeterminate);
}

#[test]
fn stand_age_from_planted_or_natural_cohorts_and_reineke_sdi() {
    let mut slab = slab_one(&[
        (1, TreeOrigin::Planted, 2005, 10.0, 60.0, 120.0),
        (2, TreeOrigin::Natural, 1998, 14.0, 75.0, 80.0),
        (3, TreeOrigin::Ingrowth, 2020, 2.5, 15.0, 50.0),
    ]);
    let mut meta = meta_sample(
        "2027-06-01T00:00:00.000000Z",
        site_sample(Known::Is(72.0), Known::Is(EcoUnitCode("232Fa".to_owned()))),
    );
    let mut st = RecordStage::new();
    let view = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
    let m = stand_metrics_from_view(&view, "planted-pine", "gulf-plain");
    assert_eq!(m.age_y, Some(29));

    // Additive SDI differs from Reineke SDI when diameters are uneven.
    let additive = 120.0 * det::pow(10.0 / 10.0, 1.605)
        + 80.0 * det::pow(14.0 / 10.0, 1.605)
        + 50.0 * det::pow(2.5 / 10.0, 1.605);
    assert!((m.sdi - additive).abs() > 1.0);

    // Uniform 400 TPA at 8 in -> Reineke SDI = 400 * 0.8^1.605.
    let mut s_uni = slab_one(&[(1, TreeOrigin::Planted, 2012, 8.0, 50.0, 400.0)]);
    let v_uni = s_uni.stand_view_mut(0, &mut meta, &mut st).unwrap();
    let m_uni = stand_metrics_from_view(&v_uni, "planted-pine", "gulf-plain");
    let expected_sdi = 400.0 * det::pow(0.8, 1.605);
    assert!((m_uni.sdi - expected_sdi).abs() / expected_sdi < 1e-12);
    assert!((m_uni.ba_ft2_ac - K_BA * 64.0 * 400.0).abs() < 1e-12);

    // Ingrowth-only stand has age_y = None and is out of box on age_y.
    let mut s_ing = slab_one(&[(1, TreeOrigin::Ingrowth, 2020, 4.0, 22.0, 300.0)]);
    let v_ing = s_ing.stand_view_mut(0, &mut meta, &mut st).unwrap();
    let m_ing = stand_metrics_from_view(&v_ing, "planted-pine", "gulf-plain");
    assert_eq!(m_ing.age_y, None);
    assert_eq!(
        box_sample(0.0, 200.0, vec![]).state_in_box(&m_ing),
        Err(BoxEdge::AgeMissing)
    );
}

struct ToyResidualModel {
    closing_override: f64,
    accretion: f64,
    partial: Option<PartialCycleLaw>,
    fail_box: bool,
}

impl GrowthModel for ToyResidualModel {
    fn step(
        &self,
        _ctl: &KernelCtl<'_>,
        s: &mut StandViewMut<'_>,
        _w: &WorldDraw,
        _ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
    ) -> Result<StepWitness, StepRefusal> {
        // Mutate the staged slice deliberately so we prove a refusal never leaks into the slab!
        s.dbh_in[0] += 1.25;
        if self.fail_box {
            return Err(StepRefusal::OutsideValidity {
                axis: FluxAxis::DiameterGrowth,
                member: mid("toy-res"),
            });
        }
        Ok(StepWitness {
            opening: ProductVec([1000.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            accretion: ProductVec([self.accretion, 0.0, 0.0, 0.0, 0.0, 0.0]),
            mortality: ProductVec::ZERO,
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec([self.closing_override, 0.0, 0.0, 0.0, 0.0, 0.0]),
        })
    }

    fn partial_cycle(&self) -> Option<PartialCycleLaw> {
        self.partial
    }
}

#[test]
fn outside_box_step_residual_zero_flow_and_partial_cycle_refusals() {
    let cancel = NeverCancel;
    let ctl = ctl_bitwise(&cancel);
    let (env, dt5) = env_5y();
    let dt2 = Period::new(ts("2027-01-01T00:00:00.000000Z"), 2).unwrap();
    let w = draw_with(
        AxisSelection::new(vec![(FluxAxis::DiameterGrowth, mid("toy-res"))]).unwrap(),
        CoherenceMode::AdversarialIncoherent,
    );
    let ov = StepOverride::default();
    let mut meta = meta_sample(
        "2027-01-01T00:00:00.000000Z",
        site_sample(Known::Is(72.0), Known::Is(EcoUnitCode("232Fa".to_owned()))),
    );
    let mut st = RecordStage::new();

    // 1. OutsideValidity leaves slab digest unchanged.
    let mut slab = slab_one(&[(1, TreeOrigin::Planted, 2005, 10.0, 60.0, 280.0)]);
    let before = slab.digest_v1().unwrap();
    let m_out = ToyResidualModel {
        closing_override: 1010.0,
        accretion: 10.0,
        partial: Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
        fail_box: true,
    };
    let err = {
        let mut view = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
        step_checked(&m_out, &ctl, &mut view, &w, &ov, &env, dt5).unwrap_err()
    };
    assert_eq!((err.code(), err.exit().0), (REF_700, 3));
    assert_eq!(slab.digest_v1().unwrap(), before);

    // Also checked via StepBoxCheck (BA > 140 ft²/ac -> 700, unchanged digest).
    let vbox = box_sample(40.0, 140.0, vec![]);
    let m_ok = ToyResidualModel {
        closing_override: 1010.0,
        accretion: 10.0,
        partial: Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
        fail_box: false,
    };
    let bc = StepBoxCheck {
        validity: &vbox,
        regime_class: "planted-pine",
        climate_class: "gulf-plain",
        removal_release: None,
    };
    let err = {
        let mut view = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
        step_checked_with_box(&m_ok, &ctl, &mut view, &w, &ov, &env, dt5, Some(&bc), None)
            .unwrap_err()
    };
    assert_eq!((err.code(), err.exit().0), (REF_700, 3));
    assert_eq!(slab.digest_v1().unwrap(), before);

    // 2. Step residual 2e-6 off -> FFOREST-REF-701 exit 8, digest unchanged.
    let m_bad_res = ToyResidualModel {
        closing_override: 1000.0 + 10.0 + 1010.0 * 2e-6,
        accretion: 10.0,
        partial: None,
        fail_box: false,
    };
    let err = {
        let mut view = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
        step_checked(&m_bad_res, &ctl, &mut view, &w, &ov, &env, dt5).unwrap_err()
    };
    assert_eq!((err.code(), err.exit().0), (REF_701, 8));
    assert_eq!(slab.digest_v1().unwrap(), before);

    // Exact 1e-6 relative residual: opening = 1_000_000, mortality = 1, closing = 1_000_000
    // -> residual = 1, max(|terms|) = 1_000_000, exact ratio = 1 / 1_000_000 == 1e-6 (passes!).
    // With opening = 750_000, accretion = 250_000, closing = 999_999 -> ratio = 1 / 999_999 > 1e-6 (refused!).
    let m_exact_tol = ToyResidualModel {
        closing_override: 1000.0,
        accretion: 0.0,
        partial: None,
        fail_box: false,
    };
    let exact_wit = StepWitness {
        opening: ProductVec([1_000_000.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        accretion: ProductVec::ZERO,
        mortality: ProductVec([1.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        removals: ProductVec::ZERO,
        reclass_in: ProductVec::ZERO,
        reclass_out: ProductVec::ZERO,
        closing: ProductVec([1_000_000.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    };
    assert!(exact_wit.conserves());
    let just_over_wit = StepWitness {
        opening: ProductVec([750_000.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        accretion: ProductVec([250_000.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        mortality: ProductVec::ZERO,
        removals: ProductVec::ZERO,
        reclass_in: ProductVec::ZERO,
        reclass_out: ProductVec::ZERO,
        closing: ProductVec([999_999.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    };
    assert!(!just_over_wit.conserves());

    // 3. Zero-flow drift 1000 * (1 + 1e-9) -> FFOREST-REF-701 exit 8, digest unchanged.
    let m_drift = ToyResidualModel {
        closing_override: 1000.0 * (1.0 + 1e-9),
        accretion: 0.0,
        partial: None,
        fail_box: false,
    };
    let err = {
        let mut view = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
        step_checked(&m_drift, &ctl, &mut view, &w, &ov, &env, dt5).unwrap_err()
    };
    assert_eq!((err.code(), err.exit().0), (REF_701, 8));
    assert_eq!(slab.digest_v1().unwrap(), before);

    // 4. Partial cycle dt < 5 without PartialCycleLaw -> FFOREST-REF-702 exit 3, digest unchanged.
    let err = {
        let mut view = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
        step_checked(&m_exact_tol, &ctl, &mut view, &w, &ov, &env, dt2).unwrap_err()
    };
    assert_eq!((err.code(), err.exit().0), (REF_702, 3));
    assert_eq!(slab.digest_v1().unwrap(), before);

    // Exact 1000 with zero flow commits and updates digest.
    {
        let mut view = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
        step_checked(&m_exact_tol, &ctl, &mut view, &w, &ov, &env, dt5).unwrap();
    }
    assert_ne!(slab.digest_v1().unwrap(), before);
}

struct ClimateMock {
    result: Result<f64, u16>,
    assert_no_accretion_shift: bool,
}

impl GrowthModel for ClimateMock {
    fn step(
        &self,
        _ctl: &KernelCtl<'_>,
        _s: &mut StandViewMut<'_>,
        _w: &WorldDraw,
        _ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
    ) -> Result<StepWitness, StepRefusal> {
        unreachable!("Climate member runs via climate_multiplier in step_selection");
    }

    fn partial_cycle(&self) -> Option<PartialCycleLaw> {
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements)
    }

    fn climate_multiplier(
        &self,
        _ctl: &KernelCtl<'_>,
        _s: &StandViewMut<'_>,
        _w: &WorldDraw,
        ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
    ) -> Option<Result<f64, Refusal>> {
        if self.assert_no_accretion_shift {
            assert_eq!(ov.accretion_shift, Ratio::ONE);
        }
        Some(match self.result {
            Ok(m) => Ok(m),
            Err(218) => Err(Refusal::at(REF_218, "test.climate.malformed").unwrap()),
            Err(_) => Err(Refusal::at(REF_700, "test.climate.out").unwrap()),
        })
    }
}

struct DdsRecordModel {
    base_dds: f64,
}

impl GrowthModel for DdsRecordModel {
    fn step(
        &self,
        ctl: &KernelCtl<'_>,
        s: &mut StandViewMut<'_>,
        w: &WorldDraw,
        ov: &StepOverride,
        env: &EnvPeriod,
        dt: Period,
    ) -> Result<StepWitness, StepRefusal> {
        self.step_with_dds(ctl, s, w, ov, env, dt, DdsChain::default())
    }

    fn partial_cycle(&self) -> Option<PartialCycleLaw> {
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements)
    }

    fn step_with_dds(
        &self,
        _ctl: &KernelCtl<'_>,
        s: &mut StandViewMut<'_>,
        _w: &WorldDraw,
        ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
        dds: DdsChain,
    ) -> Result<StepWitness, StepRefusal> {
        let effective = if ov.neutralize == Some(FluxAxis::DiameterGrowth) {
            0.0
        } else {
            dds.apply(DdsIn2(self.base_dds), ov.accretion_shift).0
        };
        s.dbh_in[0] = effective as f32;
        Ok(StepWitness {
            opening: ProductVec([100.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            accretion: ProductVec([effective, 0.0, 0.0, 0.0, 0.0, 0.0]),
            mortality: ProductVec::ZERO,
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec([100.0 + effective, 0.0, 0.0, 0.0, 0.0, 0.0]),
        })
    }
}

#[test]
fn step_selection_composition_order_and_climate_refusal_propagates() {
    let cancel = NeverCancel;
    let ctl = ctl_bitwise(&cancel);
    let (env, dt) = env_5y();
    let base_dds = 17.3_f64;
    let dg = DdsRecordModel { base_dds };
    let clim = ClimateMock {
        result: Ok(0.8),
        assert_no_accretion_shift: true,
    };
    let stat_id = mid("clim-stationary");
    let mut models: BTreeMap<MemberId, &dyn GrowthModel> = BTreeMap::new();
    models.insert(mid("dg"), &dg);
    models.insert(mid("clim"), &clim);
    models.insert(stat_id.clone(), &clim);

    let ov = StepOverride {
        neutralize: None,
        response_at: vec![],
        mortality_scale: Ratio::ONE,
        accretion_shift: Ratio::new(3, 2).unwrap(), // 1.5
    };
    let ctx = SelectionContext {
        stationary_climate: Some(&stat_id),
        spatial_residual: None,
        spatial_factor_override: Some(1.1),
    };
    let mut meta = meta_sample(
        "2027-01-01T00:00:00.000000Z",
        site_sample(Known::Is(72.0), Known::Is(EcoUnitCode("232Fa".to_owned()))),
    );
    let mut st = RecordStage::new();

    // Active climate member: DDS' = 1.5 * (0.8 * (1.1 * base_dds)) bit for bit.
    let w_active = draw_with(
        AxisSelection::new(vec![
            (FluxAxis::DiameterGrowth, mid("dg")),
            (FluxAxis::Climate, mid("clim")),
        ])
        .unwrap(),
        CoherenceMode::AdversarialIncoherent,
    );
    let mut s1 = slab_one(&[(1, TreeOrigin::Planted, 2010, 8.0, 50.0, 200.0)]);
    let wit1 = {
        let mut view = s1.stand_view_mut(0, &mut meta, &mut st).unwrap();
        step_selection(&models, &ctl, &mut view, &w_active, &ov, &env, dt, ctx).unwrap()
    };
    let expected_active = 1.5_f64 * (0.8_f64 * (1.1_f64 * base_dds));
    assert_eq!(wit1.accretion.0[0].to_bits(), expected_active.to_bits());

    // No climate member, stationary climate, and neutralize(Climate) all yield m = 1.0 with a kept.
    let expected_m1 = 1.5_f64 * (1.0_f64 * (1.1_f64 * base_dds));
    for (w_case, ov_case) in [
        (
            draw_with(
                AxisSelection::new(vec![(FluxAxis::DiameterGrowth, mid("dg"))]).unwrap(),
                CoherenceMode::AdversarialIncoherent,
            ),
            ov.clone(),
        ),
        (
            draw_with(
                AxisSelection::new(vec![
                    (FluxAxis::DiameterGrowth, mid("dg")),
                    (FluxAxis::Climate, stat_id.clone()),
                ])
                .unwrap(),
                CoherenceMode::AdversarialIncoherent,
            ),
            ov.clone(),
        ),
        (
            w_active.clone(),
            StepOverride {
                neutralize: Some(FluxAxis::Climate),
                ..ov.clone()
            },
        ),
    ] {
        let mut s = slab_one(&[(1, TreeOrigin::Planted, 2010, 8.0, 50.0, 200.0)]);
        let wit = {
            let mut view = s.stand_view_mut(0, &mut meta, &mut st).unwrap();
            step_selection(&models, &ctl, &mut view, &w_case, &ov_case, &env, dt, ctx).unwrap()
        };
        assert_eq!(wit.accretion.0[0].to_bits(), expected_m1.to_bits());
    }

    // Climate Some(Err(218)) propagates unchanged and leaves slab digest unchanged.
    let clim_err = ClimateMock {
        result: Err(218),
        assert_no_accretion_shift: true,
    };
    models.insert(mid("clim"), &clim_err);
    let mut s_err = slab_one(&[(1, TreeOrigin::Planted, 2010, 8.0, 50.0, 200.0)]);
    let before = s_err.digest_v1().unwrap();
    let err = {
        let mut view = s_err.stand_view_mut(0, &mut meta, &mut st).unwrap();
        step_selection(&models, &ctl, &mut view, &w_active, &ov, &env, dt, ctx).unwrap_err()
    };
    assert_eq!((err.code(), err.exit().0), (REF_218, 8));
    assert_eq!(s_err.digest_v1().unwrap(), before);
}

#[test]
fn kernel_rows_growth_well_formed_and_g_det_220() {
    let rows = parse_kernel_rows(include_str!("../../../registries/kernels.toml")).unwrap();
    let step_ids = BTreeSet::from(["toy-bitwise-kernel"]);
    validate_growth_kernel_rows(&rows, &step_ids).unwrap();

    // toy-per-isa-kernel has isa_math = true and DeterministicPerIsa -> refused 220 as growth step.
    let bad_ids = BTreeSet::from(["toy-per-isa-kernel"]);
    assert_eq!(
        validate_growth_kernel_rows(&rows, &bad_ids)
            .unwrap_err()
            .code(),
        REF_220
    );

    // Requesting BitwisePortable on a DeterministicPerIsa member refuses 220.
    assert!(
        check_kernel_determinism(
            DeterminismClass::BitwisePortable,
            DeterminismClass::BitwisePortable
        )
        .is_ok()
    );
    assert_eq!(
        check_kernel_determinism(
            DeterminismClass::BitwisePortable,
            DeterminismClass::DeterministicPerIsa
        )
        .unwrap_err()
        .code(),
        REF_220
    );
}

struct PhiloxToyMember;

impl PhiloxToyMember {
    fn step_unoverridden(&self, s: &mut StandViewMut<'_>, case: u32) -> StepWitness {
        let mut acc = 0.0_f64;
        let mut mort = 0.0_f64;
        let mut open = 0.0_f64;
        let mut close = 0.0_f64;
        for i in 0..s.rec_id.len() {
            let w = philox4x32_10([case, i as u32, 0, 0], [0x0151_0001, 0xFACE_FEED]);
            let d = f64::from(s.dbh_in[i]);
            let t = f64::from(s.tpa[i]);
            let p_mort = 0.05 + 0.25 * (f64::from(w[0]) / 4_294_967_296.0);
            let dds = 1.0 + 8.0 * (f64::from(w[1]) / 4_294_967_296.0);
            let d_next = det::sqrt(d * d + dds);
            let t_next = t * (1.0 - p_mort);
            let v0 = d * d * t * 0.01;
            let v_grow = d_next * d_next * t * 0.01;
            let v1 = d_next * d_next * t_next * 0.01;
            open += v0;
            acc += v_grow - v0;
            mort += v_grow - v1;
            close += v1;
            s.dbh_in[i] = d_next as f32;
            s.tpa[i] = t_next as f32;
        }
        StepWitness {
            opening: ProductVec([open, 0.0, 0.0, 0.0, 0.0, 0.0]),
            accretion: ProductVec([acc, 0.0, 0.0, 0.0, 0.0, 0.0]),
            mortality: ProductVec([mort, 0.0, 0.0, 0.0, 0.0, 0.0]),
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec([close, 0.0, 0.0, 0.0, 0.0, 0.0]),
        }
    }
}

impl GrowthModel for PhiloxToyMember {
    fn step(
        &self,
        _ctl: &KernelCtl<'_>,
        s: &mut StandViewMut<'_>,
        w: &WorldDraw,
        ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
    ) -> Result<StepWitness, StepRefusal> {
        let mut acc = 0.0_f64;
        let mut mort = 0.0_f64;
        let mut open = 0.0_f64;
        let mut close = 0.0_f64;
        for i in 0..s.rec_id.len() {
            let rw = philox4x32_10([w.r.0, i as u32, 0, 0], [0x0151_0001, 0xFACE_FEED]);
            let d = f64::from(s.dbh_in[i]);
            let t = f64::from(s.tpa[i]);
            let raw_p = 0.05 + 0.25 * (f64::from(rw[0]) / 4_294_967_296.0);
            let p_mort = if ov.neutralize == Some(FluxAxis::BackgroundMortality) {
                0.0
            } else {
                StepOverride::scale_mortality(MortalityProb(raw_p), ov.mortality_scale).0
            };
            let raw_dds = 1.0 + 8.0 * (f64::from(rw[1]) / 4_294_967_296.0);
            let dds = if ov.neutralize == Some(FluxAxis::DiameterGrowth) {
                0.0
            } else {
                StepOverride::shift_accretion(DdsIn2(raw_dds), ov.accretion_shift).0
            };
            let d_next = det::sqrt(d * d + dds);
            let t_next = t * (1.0 - p_mort);
            let v0 = d * d * t * 0.01;
            let v_grow = d_next * d_next * t * 0.01;
            let v1 = d_next * d_next * t_next * 0.01;
            open += v0;
            acc += v_grow - v0;
            mort += v_grow - v1;
            close += v1;
            s.dbh_in[i] = d_next as f32;
            s.tpa[i] = t_next as f32;
        }
        Ok(StepWitness {
            opening: ProductVec([open, 0.0, 0.0, 0.0, 0.0, 0.0]),
            accretion: ProductVec([acc, 0.0, 0.0, 0.0, 0.0, 0.0]),
            mortality: ProductVec([mort, 0.0, 0.0, 0.0, 0.0, 0.0]),
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec([close, 0.0, 0.0, 0.0, 0.0, 0.0]),
        })
    }

    fn partial_cycle(&self) -> Option<PartialCycleLaw> {
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements)
    }
}

#[test]
fn step_override_default_identity_512_cases_and_skips_unowned_axes() {
    // IEEE-754 proof: short-circuit preserves p = 0.1 bit for bit whereas 1 - (1 - p)^1 loses ULP.
    assert_eq!(
        StepOverride::scale_mortality(MortalityProb(0.1), Ratio::ONE)
            .0
            .to_bits(),
        0.1_f64.to_bits()
    );

    let cancel = NeverCancel;
    let ctl = ctl_bitwise(&cancel);
    let (env, dt) = env_5y();
    let member = PhiloxToyMember;
    let ov_def = StepOverride::default();
    assert!(ov_def.is_default());

    for case in 0..512u32 {
        let r0 = philox4x32_10([case, 99, 0, 0], [0x0151_0002, 0x1234_5678]);
        let d0 = 4.0 + ((r0[0] % 1600) as f32) / 100.0;
        let t0 = 50.0 + ((r0[1] % 4000) as f32) / 10.0;
        let d1 = 6.0 + ((r0[2] % 1400) as f32) / 100.0;
        let t1 = 40.0 + ((r0[3] % 3000) as f32) / 10.0;
        let rows = [
            (1, TreeOrigin::Planted, 2010, d0, 45.0, t0),
            (2, TreeOrigin::Planted, 2010, d1, 55.0, t1),
        ];
        let mut s_raw = slab_one(&rows);
        let mut s_ov = slab_one(&rows);
        let mut m_raw = meta_sample(
            "2027-01-01T00:00:00.000000Z",
            site_sample(Known::Is(72.0), Known::Is(EcoUnitCode("232Fa".to_owned()))),
        );
        let mut m_ov = m_raw.clone();
        let mut st_raw = RecordStage::new();
        let mut st_ov = RecordStage::new();
        let mut w = draw_with(
            AxisSelection::new(vec![(FluxAxis::DiameterGrowth, mid("toy"))]).unwrap(),
            CoherenceMode::AdversarialIncoherent,
        );
        w.r = RealizationIdx(case);

        let wit_raw = {
            let mut v = s_raw.stand_view_mut(0, &mut m_raw, &mut st_raw).unwrap();
            member.step_unoverridden(&mut v, case)
        };
        let wit_ov = {
            let mut v = s_ov.stand_view_mut(0, &mut m_ov, &mut st_ov).unwrap();
            step_checked(&member, &ctl, &mut v, &w, &ov_def, &env, dt).unwrap()
        };
        assert_eq!(s_raw.encode_v1().unwrap(), s_ov.encode_v1().unwrap());
        assert_eq!(wit_raw, wit_ov);
    }

    // Diameter-only member ignores HeightGrowth neutralize, mortality_scale = 2, and unowned response_at.
    let dg_only = DdsRecordModel { base_dds: 9.25 };
    let mut s_a = slab_one(&[(1, TreeOrigin::Planted, 2010, 8.0, 50.0, 200.0)]);
    let mut s_b = slab_one(&[(1, TreeOrigin::Planted, 2010, 8.0, 50.0, 200.0)]);
    let mut m_a = meta_sample(
        "2027-01-01T00:00:00.000000Z",
        site_sample(Known::Is(72.0), Known::Is(EcoUnitCode("232Fa".to_owned()))),
    );
    let mut m_b = m_a.clone();
    let mut st_a = RecordStage::new();
    let mut st_b = RecordStage::new();
    let w = draw_with(
        AxisSelection::new(vec![(FluxAxis::DiameterGrowth, mid("dg"))]).unwrap(),
        CoherenceMode::AdversarialIncoherent,
    );
    let ov_unowned = StepOverride {
        neutralize: Some(FluxAxis::HeightGrowth),
        response_at: vec![(TreatmentKind::Prune, Ratio::new(1, 2).unwrap())],
        mortality_scale: Ratio::new(2, 1).unwrap(),
        accretion_shift: Ratio::ONE,
    };
    let wa = {
        let mut v = s_a.stand_view_mut(0, &mut m_a, &mut st_a).unwrap();
        step_checked(&dg_only, &ctl, &mut v, &w, &ov_def, &env, dt).unwrap()
    };
    let wb = {
        let mut v = s_b.stand_view_mut(0, &mut m_b, &mut st_b).unwrap();
        step_checked(&dg_only, &ctl, &mut v, &w, &ov_unowned, &env, dt).unwrap()
    };
    assert_eq!(s_a.encode_v1().unwrap(), s_b.encode_v1().unwrap());
    assert_eq!(wa, wb);
}

/// A member can enqueue trees before the slab is rebuilt. A box check
/// must see the same live stand that the rebuild will produce.
struct Recruit(RecordStage);

impl GrowthModel for Recruit {
    fn step(
        &self,
        _ctl: &KernelCtl<'_>,
        s: &mut StandViewMut<'_>,
        _w: &WorldDraw,
        _ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
    ) -> Result<StepWitness, StepRefusal> {
        s.dbh_in[0] += 0.25;
        s.meta.at = ts("2032-01-01T00:00:00.000000Z");
        *s.staged = self.0.clone();
        Ok(StepWitness {
            opening: ProductVec([10.; 6]),
            closing: ProductVec([11.; 6]),
            accretion: ProductVec([1.; 6]),
            mortality: ProductVec::ZERO,
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
        })
    }

    fn partial_cycle(&self) -> Option<PartialCycleLaw> {
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements)
    }
}

fn recruits(entries: &[(u32, f32, f32)]) -> RecordStage {
    let mut stage = RecordStage::new();
    for &(rec_id, dbh_in, tpa) in entries {
        stage.push(StagedRecord {
            rec_id,
            species: SpeciesCode(131),
            origin: PackedOrigin::from_year(TreeOrigin::Ingrowth, 2032).unwrap(),
            dbh_in,
            ht_ft: 18.,
            tpa,
            cr_pct: 45,
            defect: PackedDefect(0),
            damage: PackedDamage::pack(0, 0, 0),
        });
    }
    stage
}

fn with_recruits(
    additions: RecordStage,
    validity: &GrowthValidity,
    expected: Option<fforest_core::refusal::RefusalCode>,
) {
    let cancel = NeverCancel;
    let ctl = ctl_bitwise(&cancel);
    let (env, dt) = env_5y();
    let w = draw_with(
        AxisSelection::new(vec![(FluxAxis::Ingrowth, mid("recruit"))]).unwrap(),
        CoherenceMode::AdversarialIncoherent,
    );
    let mut meta = meta_sample(
        "2027-01-01T00:00:00.000000Z",
        site_sample(Known::Is(72.), Known::Is(EcoUnitCode("232Fa".to_owned()))),
    );
    let mut slab = slab_one(&[(10, TreeOrigin::Planted, 2005, 10., 60., 100.)]);
    let mut stage = RecordStage::new();
    let before = (slab.digest_v1().unwrap(), meta.clone(), stage.clone());
    let check = StepBoxCheck {
        validity,
        regime_class: "planted-pine",
        climate_class: "gulf-plain",
        removal_release: None,
    };
    let result = {
        let mut view = slab.stand_view_mut(0, &mut meta, &mut stage).unwrap();
        step_checked_with_box(
            &Recruit(additions),
            &ctl,
            &mut view,
            &w,
            &StepOverride::default(),
            &env,
            dt,
            Some(&check),
            None,
        )
    };
    if let Some(code) = expected {
        assert_eq!(result.unwrap_err().code(), code);
        assert_eq!((slab.digest_v1().unwrap(), meta, stage), before);
    } else {
        result.unwrap();
        let mut rebuilt = WorldTreeSlab::empty();
        slab.rebuild(&[(0, stage)], &[], &mut rebuilt).unwrap();
        let mut empty = RecordStage::new();
        let view = rebuilt.stand_view_mut(0, &mut meta, &mut empty).unwrap();
        let metrics = stand_metrics_from_view(&view, "planted-pine", "gulf-plain");
        assert_eq!(metrics.age_y, Some(27));
        assert_eq!(validity.state_in_box(&metrics), Ok(()));
    }
}

#[test]
fn staged_recruits_cannot_escape_growth_box() {
    let base = box_sample(0., 70., vec![]);
    with_recruits(recruits(&[(11, 5., 100.)]), &base, Some(REF_700));
    with_recruits(recruits(&[(11, 25., 1.)]), &base, Some(REF_700));
    let density = GrowthValidity {
        sdi_max: 105.,
        ..base
    };
    with_recruits(recruits(&[(11, 5., 20.)]), &density, Some(REF_700));
}

#[test]
fn staged_recruits_cannot_commit_malformed_records() {
    let validity = box_sample(0., 500., vec![]);
    let mut broken = recruits(&[(11, 5., 1.)]);
    broken.damage.clear();
    let mut crown = recruits(&[(11, 5., 1.)]);
    crown.cr_pct[0] = 101;
    for bad in [
        broken,
        crown,
        recruits(&[(11, 5., f32::NAN)]),
        recruits(&[(11, -1., 2.)]),
        recruits(&[(11, 5., 0.), (11, 7., 1.)]),
        recruits(&[(10, 8., 2.)]),
        recruits(&[(u32::MAX, 8., 2.)]),
    ] {
        with_recruits(bad, &validity, Some(REF_218));
    }
}

#[test]
fn staged_recruits_match_rebuild_on_closed_boundary() {
    let new = recruits(&[(12, 6.7, 12.8), (11, 48., 0.), (4, 4.1, 5.4)]);
    let rows = [(4.1_f32, 5.4_f32), (10.25, 100.), (6.7, 12.8)];
    let mut exact = 0.;
    for (d, t) in rows {
        exact += K_BA * f64::from(d) * f64::from(d) * f64::from(t);
    }
    with_recruits(new, &box_sample(exact, exact, vec![]), None);
}
