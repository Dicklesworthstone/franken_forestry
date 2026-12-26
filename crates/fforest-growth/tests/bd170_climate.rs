//! Integration tests for `BD-170` (§14.4 clean-room 3-PG-lite Climate axis + `Climate/stationary`)
//! exercising cross-module wiring with `inventory::contrast::compute_data_overlap` (`G-LINEAGE`),
//! `families::step_selection`, `families::DdsChain`, and `inventory::contrast_flip::bisect_flip_axis`.

use std::collections::BTreeMap;
use std::str::FromStr;

use fforest_core::data_contract::{
    DbhProtocol, EcoUnitCode, FvsSnEcoUnit, PackedDamage, SpeciesCode,
};
use fforest_core::ids::{
    ClaimId, ClaimRef, Digest32, FamilyDigest, HostId, MemberId, ParamVecRef, RealizationIdx,
    StandId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
use fforest_core::rand::seed_root;
use fforest_core::time::ForestTime;
use fforest_core::units::{Known, UnknownWhy};

use fforest_growth::families::three_pg_lite::{
    ClimateYear, MapClimateResolver, StationaryClimate, ThreePgLite, ThreePgLiteAssumedCard,
    fs1_climate_members, m_fvs_sn_reference_validity, multiplier, stationary_climate_member_id,
    three_pg_lite_member_id,
};
use fforest_growth::families::{
    AxisSelection, CoherenceMode, DdsChain, DdsIn2, FluxAxis, GrowthModel, PartialCycleLaw,
    SelectionContext, StepOverride, StepRefusal, WorldDraw, step_selection,
};
use fforest_growth::inventory::contrast::compute_data_overlap;
use fforest_growth::inventory::contrast::FlipAxis;
use fforest_growth::inventory::contrast_flip::bisect_flip_axis;
use fforest_growth::state::{
    EnvPeriod, ListKey, ObsBiasDraw, PackedDefect, PackedOrigin, Period, ProductVec, RecordStage,
    SiteDraw, StagedRecord, StandMeta, StandViewMut, StepWitness, TreatmentHistory, TreeOrigin,
    WorldTreeSlab,
};

const ASSUMED_CARD_JSON: &[u8] = include_bytes!("fixtures/three_pg_lite/assumed.json");

fn ts(s: &str) -> ForestTime {
    ForestTime::from_str(s).unwrap()
}

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32::derive("int/bd170", b"world")),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32::derive("int/bd170", b"family")),
            Digest32::derive("int/bd170", b"truth"),
            Vec::new(),
            HostId::new("sim-sealer").unwrap(),
        )
        .unwrap(),
    }
}

fn ctl_bitwise<'a>(cancel: &'a NeverCancel) -> KernelCtl<'a> {
    let (_, seed) = seed_root("int/bd170", 170);
    KernelCtl {
        seed,
        now: ts("2027-01-01T00:00:00.000000Z"),
        budget: WorkBudget::ZERO,
        determinism: DeterminismClass::BitwisePortable,
        cancel,
    }
}

fn sample_stand() -> (WorldTreeSlab, StandMeta, RecordStage) {
    let mut stage = RecordStage::with_capacity(1);
    stage.push(StagedRecord {
        rec_id: 1,
        species: SpeciesCode(131),
        origin: PackedOrigin::from_year(TreeOrigin::Planted, 2012).unwrap(),
        dbh_in: 8.5,
        ht_ft: 48.0,
        tpa: 320.0,
        cr_pct: 55,
        defect: PackedDefect(0),
        damage: PackedDamage::pack(0, 0, 0),
    });
    let slab = WorldTreeSlab::from_lists(vec![(
        ListKey {
            r: RealizationIdx(0),
            j: 0,
            stand: StandId::new("sabine-01").unwrap(),
        },
        stage,
    )])
    .unwrap();
    let meta = StandMeta {
        stand: StandId::new("sabine-01").unwrap(),
        at: ts("2027-01-01T00:00:00.000000Z"),
        site: SiteDraw {
            site_index: ClaimRef {
                id: ClaimId(Digest32::derive("int/bd170/si", b"1")),
                assessment: None,
            },
            site_index_ft: Known::Is(70.0),
            slope_permille: 20,
            slope_cos_aspect_permille: 10,
            slope_sin_aspect_permille: -5,
            eco_unit: Known::Is(EcoUnitCode("232Fa".to_owned())),
            fvs_sn_eco_unit: Known::Is(FvsSnEcoUnit("232".to_owned())),
        },
        dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
        history: TreatmentHistory::default(),
    };
    (slab, meta, RecordStage::new())
}

struct SimpleDg(f64);

impl GrowthModel for SimpleDg {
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
        _s: &mut StandViewMut<'_>,
        _w: &WorldDraw,
        ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
        dds: DdsChain,
    ) -> Result<StepWitness, StepRefusal> {
        let eff = dds.apply(DdsIn2(self.0), ov.accretion_shift).0;
        Ok(StepWitness {
            opening: ProductVec([100.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            accretion: ProductVec([eff, 0.0, 0.0, 0.0, 0.0, 0.0]),
            mortality: ProductVec::ZERO,
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec([100.0 + eff, 0.0, 0.0, 0.0, 0.0, 0.0]),
        })
    }
}

#[test]
fn g_lineage_data_overlap_is_unknown_unrecorded_for_climate_members() {
    let card = ThreePgLiteAssumedCard::from_p8(ASSUMED_CARD_JSON).unwrap();
    let (_, card_ref) = card.to_p8_and_ref().unwrap();
    let members = fs1_climate_members(&m_fvs_sn_reference_validity(), card_ref);
    let lineages: Vec<_> = members.iter().map(|m| &m.data).collect();
    let overlap = compute_data_overlap(&lineages).unwrap();
    assert_eq!(overlap, Known::Unknown(UnknownWhy::Unrecorded));
}

#[test]
fn accretion_flip_bisection_scales_climate_modified_dds_once() {
    let cancel = NeverCancel;
    let ctl = ctl_bitwise(&cancel);
    let dt1 = Period::new(ts("2027-01-01T00:00:00.000000Z"), 1).unwrap();
    let card = ThreePgLiteAssumedCard::from_p8(ASSUMED_CARD_JSON).unwrap();

    // Water-stressed year with m < 1.0 so a flip on accretion_shift crosses 0 inside (1, 2].
    let stressed = vec![ClimateYear {
        t_mean_c: 26.0,
        r_theta: 0.4,
    }];
    let m_stressed = multiplier(&card.params, &stressed, &StepOverride::default());
    assert!(m_stressed > 0.0 && m_stressed < 1.0);

    let mut map = MapClimateResolver::new();
    let cref = map.insert(stressed).unwrap();
    let env = EnvPeriod {
        period: dt1,
        climate: cref,
    };
    let clim = ThreePgLite::from_assumed_card(&card, &sim_world(), Box::new(map)).unwrap();
    let stat = StationaryClimate;
    let dg = SimpleDg(10.0);

    let dg_id = MemberId::new("dg-probe").unwrap();
    let mut models: BTreeMap<MemberId, &dyn GrowthModel> = BTreeMap::new();
    models.insert(dg_id.clone(), &dg);
    models.insert(three_pg_lite_member_id(), &clim);
    models.insert(stationary_climate_member_id(), &stat);

    let w_clim = WorldDraw {
        r: RealizationIdx(0),
        members: AxisSelection::new(vec![
            (FluxAxis::DiameterGrowth, dg_id.clone()),
            (FluxAxis::Climate, three_pg_lite_member_id()),
        ])
        .unwrap(),
        coherence: CoherenceMode::CoherentJoint,
        params: ParamVecRef(Digest32::derive("int/bd170", b"p")),
        biases: ObsBiasDraw::default(),
        spatial: None,
    };

    // Baseline accretion = 10.0 * m_stressed. Compare against fixed threshold 1.2 * (10.0 * m_stressed),
    // which flips sign at a* = 1.2 exactly once (if `a` were double-applied it would flip at sqrt(1.2)).
    let target = 1.2 * (10.0 * m_stressed);
    let (flip, _) = bisect_flip_axis(FlipAxis::AccretionShift, |a_ratio| {
        let ov = StepOverride {
            accretion_shift: a_ratio,
            ..StepOverride::default()
        };
        let (mut slab, mut meta, mut st) = sample_stand();
        let mut v = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
        let wit = step_selection(
            &models,
            &ctl,
            &mut v,
            &w_clim,
            &ov,
            &env,
            dt1,
            SelectionContext::default(),
        )?;
        Ok(wit.accretion.0[0] - target)
    })
    .unwrap();

    // margin = a* - 1.0 ~= +0.20 (NOT sqrt(1.2) - 1 ~= +0.095445).
    let margin_f64 = (flip.margin.mantissa as f64) / 10_f64.powi(i32::from(flip.margin.scale));
    assert!(
        (margin_f64 - 0.20).abs() < 1.0e-5,
        "expected single-application accretion flip margin ~0.20, got {margin_f64}"
    );
}
