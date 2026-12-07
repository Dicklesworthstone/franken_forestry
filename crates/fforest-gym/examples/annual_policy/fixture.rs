#![allow(dead_code)]
use fforest_core::{
    ids::{
        BaselineId, ClaimId, ClaimRef, Digest32, LandbaseId, MemberId, Principal, RegionId,
        StandId, TenantId, WorldKind,
    },
    kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget},
    money::{FaUnitScales, MoneyBasisBook},
    rand::PhiloxKey,
    time::{CivilDate, DayOfYear, ForestTime, GrowthCalendar},
    units::{EvidenceClass, Ratio, UnitRegistry, ValidityBox},
};
use fforest_growth::{
    cycle::{CycleClock, DatedStepContext, GrowthBoundary},
    projection::{
        BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, ProjectionError, StepContext,
    },
    regen::{PlantingEvidence, SurvivalRow, SurvivalTable},
    state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab},
};
use fforest_gym::{
    env::*,
    policy::{CheckContext, CheckedPolicy, PolicyState, check},
    wire::*,
};

pub fn id(value: u8) -> Digest32 {
    Digest32([value; 32])
}
pub fn date(year: i32) -> CivilDate {
    CivilDate::new(year, 1, 1).unwrap()
}
pub fn at(year: i32) -> ForestTime {
    ForestTime::from_civil(date(year), 0).unwrap()
}
pub fn boundary(year: i32) -> GrowthBoundary {
    GrowthBoundary {
        at: at(year),
        on: date(year),
    }
}
pub fn key(name: &str) -> TreeListKey {
    TreeListKey {
        realization: 0,
        particle: 0,
        stand: StandId::new(name).unwrap(),
    }
}
pub fn context(name: &str, year: i32) -> StepContext {
    StepContext {
        world: WorldKind::Shadow {
            tenant: TenantId::new("supplied-annual-example").unwrap(),
        },
        landbase: LandbaseId(id(1)),
        calendar: GrowthCalendar::new(
            DayOfYear::new(1, 1).unwrap(),
            RegionId::new("supplied").unwrap(),
        )
        .unwrap(),
        from: at(year),
        list: key(name),
    }
}
pub fn tree(tpa: f32) -> TreeRecord {
    TreeRecord {
        rec_id: 1,
        species: 131,
        origin: PackedOrigin::new(TreeOrigin::Planted, 100).unwrap(),
        dbh_in: 12.,
        ht_ft: 60.,
        tpa,
        cr_pct: 50,
        defect: 0,
        damage: 0,
    }
}
pub fn world(reverse: bool) -> (WorldTreeSlab, CycleClock) {
    let mut records = vec![
        (key("north"), vec![tree(100.)]),
        (key("south"), vec![tree(50.)]),
    ];
    if reverse {
        records.reverse();
    }
    let slab = WorldTreeSlab::new(records).unwrap();
    let mut entries = vec![
        DatedStepContext {
            context: context("north", 2029),
            on: date(2029),
        },
        DatedStepContext {
            context: context("south", 2029),
            on: date(2029),
        },
    ];
    if reverse {
        entries.reverse();
    }
    let clock = CycleClock::new(&slab, entries).unwrap();
    (slab, clock)
}
pub fn frame(year: i32, age: u16) -> ActorFrame {
    ActorFrame {
        at: at(year),
        rung: Rung::TreeList,
        observations: vec![ActorObservation {
            channel: ChannelId("age_years".into()),
            claim: ClaimRef {
                id: ClaimId(id(2)),
                assessment: None,
            },
            available_at: at(year),
            value: Some(Scalar::Ratio(Ratio::new(i64::from(age), 1).unwrap())),
        }],
    }
}
pub fn setup(name: &str) -> StandSetup {
    StandSetup {
        list: key(name),
        rotation_age_y: 30,
        site_prep: SitePrepKind::None,
        retention_permille: 0,
        thin_waste: WastePolicy::LeaveOnSite,
        plant_by: Some(PlantByRule {
            within_days: 366,
            source: id(3),
        }),
    }
}
pub fn spec(mode: EnvMode, end_year: i32, reverse: bool) -> EnvironmentSpec {
    let mut stands = vec![setup("north"), setup("south")];
    if reverse {
        stands.reverse();
    }
    EnvironmentSpec {
        source: id(4),
        mode,
        horizon: boundary(end_year),
        stands,
        limits: EnvLimits::default(),
    }
}
pub fn environment<C: Controller>(
    controller: &C,
    mode: EnvMode,
    end_year: i32,
    reverse: bool,
) -> AnnualEnvironment<C::State> {
    let (slab, clock) = world(reverse);
    AnnualEnvironment::new(
        controller,
        slab,
        clock,
        frame(2029, 30),
        spec(mode, end_year, reverse),
    )
    .unwrap()
}
pub fn control(year: i32, years: u64) -> KernelCtl<'static> {
    static NEVER: NeverCancel = NeverCancel;
    KernelCtl {
        seed: PhiloxKey {
            seed: 42,
            kernel: 0,
            tile: 0,
        },
        now: at(year),
        budget: WorkBudget {
            stand_years: years,
            solver_iters: 0,
        },
        determinism: DeterminismClass::DeterministicPerIsa,
        cancel: &NEVER,
    }
}
pub fn survival() -> SurvivalTable {
    SurvivalTable::new(
        PlantingEvidence {
            source: id(5),
            class: EvidenceClass::Assumed,
        },
        vec![],
        vec![SurvivalRow {
            group: "131".into(),
            site_prep: "None".into(),
            stock: None,
            first_year_survival: 0.8,
            stock_dbh_in: 0.5,
            stock_ht_ft: 4.,
            stock_cr_pct: 80,
        }],
    )
    .unwrap()
}
pub const DUE: [DecisionTier; 1] = [DecisionTier::Stand];
pub fn request(year: i32, survival: &SurvivalTable) -> AnnualStep<'_> {
    AnnualStep {
        closing: boundary(year + 1),
        due: &DUE,
        growth_source: id(6),
        observation_source: id(7),
        survival: Some(SuppliedSurvival {
            table: survival,
            available_at: at(2029),
        }),
        absorbing_at_closing: false,
    }
}
pub fn allow(frame: &ActorFrame, _: &ProposedAction) -> [ActionCheck; 7] {
    CHECK_ORDER.map(|kind| ActionCheck {
        kind,
        verdict: CheckVerdict::Pass,
        source: id(8),
        available_at: frame.at,
        valid_until: None,
    })
}
pub fn terms(
    slab: &WorldTreeSlab,
    context: &StepContext,
    _: &[ActionLog],
) -> Result<BoundFiveYearTerms, ProjectionError> {
    BoundFiveYearTerms::bind(
        slab,
        context.clone(),
        MemberId::new("synthetic-growth").unwrap(),
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
        slab.stand(&context.list)
            .ok_or(ProjectionError::UnknownStand)?
            .records()
            .map(|tree| FiveYearTerms {
                rec_id: tree.rec_id,
                dds_in2: 2. * tree.dbh_in + 1.,
                bark_ratio: 1.,
                height_increment_ft: 5.,
                mortality_probability: 1. - 0.9_f64.powi(5),
            })
            .collect(),
    )
}
pub fn observe(
    _: &WorldTreeSlab,
    clock: &CycleClock,
    stands: &[StandSetup],
) -> Result<ActorFrame, ControllerFailure> {
    Ok(frame(
        clock.entries()[0].on.year(),
        stands[0].rotation_age_y,
    ))
}
fn number(n: i64) -> Scalar {
    Scalar::Ratio(Ratio::new(n, 1).unwrap())
}
fn label(value: &str) -> Scalar {
    Scalar::Id(value.into())
}
fn constant(dag: &mut Vec<Node>, value: Scalar) -> u32 {
    let index = dag.len() as u32;
    dag.push(Node::Const(value));
    index
}
fn emit(dag: &mut Vec<Node>, values: Vec<Scalar>) -> u32 {
    let args = values.into_iter().map(|v| constant(dag, v)).collect();
    let index = dag.len() as u32;
    dag.push(Node::Emit {
        action: TierActionKind::Stand,
        args,
    });
    index
}
pub fn policy() -> CheckedPolicy {
    policy_with_planting(true)
}
pub fn policy_with_planting(planting: bool) -> CheckedPolicy {
    let mut dag = vec![
        Node::State(0),
        Node::Obs(ChannelId("age_years".into())),
        Node::Const(number(30)),
        Node::Cmp(CmpOp::Ge, 1, 2),
    ];
    let retain = emit(
        &mut dag,
        vec![
            label("north"),
            label("Retain"),
            number(200),
            label("Dispersed"),
        ],
    );
    let harvest = emit(
        &mut dag,
        vec![
            label("north"),
            label("FinalHarvest"),
            number(30),
            number(40),
            label("LeaveOnSite"),
        ],
    );
    let plant = emit(
        &mut dag,
        vec![
            label("north"),
            label("Plant"),
            label("131"),
            number(500),
            label("BareRootCmc"),
        ],
    );
    let yes = constant(&mut dag, Scalar::Bool(true));
    let remember = dag.len() as u32;
    dag.push(Node::SetState(0, yes));
    let perform = dag.len() as u32;
    dag.push(Node::Seq(if planting {
        vec![retain, harvest, plant, remember]
    } else {
        vec![retain, harvest, remember]
    }));
    let hold = dag.len() as u32;
    dag.push(Node::Seq(vec![]));
    let ready = dag.len() as u32;
    dag.push(Node::Select(3, perform, hold));
    let entry = dag.len() as u32;
    dag.push(Node::Select(0, hold, ready));
    let channels = vec![ChannelSpec {
        id: ChannelId("age_years".into()),
        access: AccessClass::Actor,
        kind: ScalarType::Ratio,
        axis: None,
    }];
    check(
        PolicyProgram {
            author: Principal::Baseline {
                id: BaselineId::new("annual-policy-probe").unwrap(),
            },
            tiers: vec![TierPolicy {
                tier: DecisionTier::Stand,
                entry,
            }],
            domain: DeclaredDomain {
                boxes: vec![ValidityBox::new(vec![]).unwrap()],
            },
            state: BoundedState::new(65536, vec![Scalar::Bool(false)]).unwrap(),
            hooks: vec![],
            limits: InterpreterLimits::default(),
            rung_min: Rung::TreeList,
            dag,
        },
        CheckContext {
            channels: &channels,
            quantities: &[],
            units: &UnitRegistry::embedded().unwrap(),
            money: &MoneyBasisBook::default(),
            fa: &FaUnitScales::from_rows(vec![]).unwrap(),
        },
    )
    .unwrap()
}
pub fn advance(
    env: &mut AnnualEnvironment<PolicyState>,
    policy: &CheckedPolicy,
    year: i32,
    table: &SurvivalTable,
) -> StepReceipt {
    match env
        .step(
            &control(year, 2),
            policy,
            request(year, table),
            allow,
            terms,
            observe,
        )
        .unwrap()
    {
        Transition::Advanced(receipt) => receipt,
        Transition::Ended(_) => panic!("fixture unexpectedly ended"),
    }
}
