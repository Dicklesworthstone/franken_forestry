//! A single Sim cruise applied to an eight-particle stand at the sawlog threshold.
use fforest_core::data_contract::{PackedDamage, SpeciesCode};
use fforest_core::ids::{
    ClaimId, ClaimRef, CoverageRef, Digest32, FamilyDigest, GrowthFamilyId, HostId, LandbaseId,
    MemberId, ObsModelRef, ParamVecRef, PriorSetRef, RealizationIdx, StandId, TallyRef,
    TruthCommitment, WorldId, WorldKind,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
use fforest_core::time::ForestTime;
use fforest_core::units::{ExactQty, Known, UnknownWhy};
use fforest_growth::families::{AxisSelection, CoherenceMode, FluxAxis, WorldDraw};
use fforest_growth::inventory::assimilate::{
    AssimilateInputs, EvidenceBodies, R8Posterior, StandAssimItem, assimilate_r8,
};
use fforest_growth::inventory::measurements::{CruiseTally, Measurements, TallyTree, UNIT_INCH};
use fforest_growth::inventory::obs::HeightFt;
use fforest_growth::inventory::{BeliefScope, BeliefSpec, Evidence, EvidenceCut, RealizationSet};
use fforest_growth::state::{
    ContentHash, Design, ObsBiasDraw, PackedDefect, PackedOrigin, RecordStage, SeedRoot,
    StagedRecord, TreeOrigin,
};
use fforest_landbase::EcoCrosswalk;

struct Body(TallyRef, Vec<u8>);

impl EvidenceBodies for Body {
    fn tally_bytes(&self, key: &TallyRef) -> Option<&[u8]> {
        (key == &self.0).then_some(self.1.as_slice())
    }
    fn stem_bytes(&self, _: &ContentHash) -> Option<&[u8]> {
        None
    }
    fn treemap_bytes(&self, _: &CoverageRef) -> Option<&[u8]> {
        None
    }
}

fn particle(i: usize, v: usize) -> RecordStage {
    // The impossible species deliberately has the largest volume and density.
    let (species, dbh_in, ht_ft, tpa) = if v == 7 {
        (111, 16.0, 120.0, 100.0)
    } else {
        let d = if v < 3 { 11.875 } else { 12.0 };
        let (h, t) = if i.is_multiple_of(2) {
            (60.0, 40.0)
        } else {
            (80.0, 50.0)
        };
        (131, d, h, t)
    };
    let mut stage = RecordStage::with_capacity(1);
    stage.push(StagedRecord {
        rec_id: 1,
        species: SpeciesCode(species),
        origin: PackedOrigin::from_year(TreeOrigin::Planted, 2010).unwrap(),
        dbh_in,
        ht_ft,
        tpa,
        cr_pct: 50,
        defect: PackedDefect(0),
        damage: PackedDamage(0),
    });
    stage
}

pub fn fixture() -> (KernelCtl<'static>, RealizationSet, R8Posterior) {
    let bytes = include_bytes!("../../../fforest-landbase/tests/golden/fmt_lb1/lb1_min.bin");
    let root = include_str!("../../../fforest-landbase/tests/golden/fmt_lb1/lb1_min.root.hex");
    let id = LandbaseId(Digest32::from_hex_full(root.trim()).unwrap());
    let lb = fforest_landbase::load(bytes, &id).unwrap();
    let stand = StandId::new("S1").unwrap();
    let now: ForestTime = "2027-01-02T00:00:00.000000Z".parse().unwrap();
    let cut = EvidenceCut::from_event_digests(now, id, &[]);
    let spec = BeliefSpec::new(
        cut.clone(),
        GrowthFamilyId(Digest32([1; 32])),
        PriorSetRef(Digest32([2; 32])),
        vec![ObsModelRef(Digest32([3; 32]))],
        SeedRoot([4; 32]),
        64,
        BeliefScope::SingleStand(stand.clone()),
        8,
        Vec::new(),
        CoherenceMode::CoherentJoint,
    )
    .unwrap();
    let draws = (0..64)
        .map(|i| WorldDraw {
            r: RealizationIdx(5 + 2 * i),
            members: AxisSelection::new(vec![(
                FluxAxis::DiameterGrowth,
                MemberId::new("growth").unwrap(),
            )])
            .unwrap(),
            coherence: CoherenceMode::CoherentJoint,
            params: ParamVecRef(Digest32([i as u8; 32])),
            biases: ObsBiasDraw {
                cruiser: 0.0,
                scale_mc: 0.0,
                lidar: 0.0,
            },
            spatial: None,
        })
        .collect();
    let set = RealizationSet::freeze_for_spec(&spec, draws).unwrap();
    let initial: Vec<[RecordStage; 8]> = (0..set.len())
        .map(|i| std::array::from_fn(|v| particle(i, v)))
        .collect();
    let registry = Measurements::parse(
        "fixtures/assim/measurements.toml",
        include_bytes!("../../../fforest-growth/tests/fixtures/assim/measurements.toml"),
    )
    .unwrap();
    let tally = CruiseTally {
        points: vec![Some(vec![TallyTree {
            species: SpeciesCode(131),
            dbh_in: ExactQty::new(12, 0, UNIT_INCH),
            ht_ft: None,
            age_at_dbh_y: None,
        }])],
    };
    let body = Body(
        tally.content_digest().unwrap(),
        tally.to_p8_bytes().unwrap(),
    );
    let item = StandAssimItem {
        stand,
        evidence: Evidence::CruisePlot {
            design: Design::Cruise {
                prism_baf: None,
                plot_ac: Some(0.05),
                points: 1,
            },
            tally: body.0,
        },
        obs_law: registry.spec_for("cruise-plot").unwrap(),
        site_index_ref: ClaimRef {
            id: ClaimId(Digest32([5; 32])),
            assessment: None,
        },
        site_index_claim: Known::Unknown(UnknownWhy::NoEvidence),
        entry_year: 2027,
        r8_particles: Some(&initial),
        scale_context: None,
        lot_volumes: None,
        treemap_context: None,
        treatment_context: None,
        crew_id: None,
        treated_arm: false,
    };
    let ctl = KernelCtl {
        seed: fforest_core::rand::seed_root("posterior-inventory", 7).1,
        now,
        budget: WorkBudget {
            stand_years: 100_000,
            solver_iters: 100_000,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NeverCancel,
    };
    let world = WorldKind::Sim {
        world: WorldId(Digest32([6; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([7; 32])),
            Digest32([8; 32]),
            Vec::new(),
            HostId::new("test-sealer").unwrap(),
        )
        .unwrap(),
    };
    let posterior = assimilate_r8(
        AssimilateInputs {
            cut: &cut,
            prior_event_digests: &[],
            as_of: now,
            spec: &spec,
            set: &set,
            registry: &registry,
            landbase: &lb,
            crosswalk: &EcoCrosswalk::parse(b"").unwrap(),
            world: &world,
            bodies: &body,
            items: &[item],
            ctl: &ctl,
            impute_ht: |_, _| Ok(HeightFt(60.0)),
        },
        None,
    )
    .unwrap();
    (ctl, set, posterior)
}
