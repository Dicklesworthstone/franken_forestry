//! A short synthetic rotation trajectory using supplied, uncalibrated terms.

use fforest_core::{
    ids::{
        Digest32, FamilyDigest, HostId, LandbaseId, MemberId, RegionId, StandId, TruthCommitment,
        WorldId, WorldKind,
    },
    kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget},
    rand::PhiloxKey,
    time::{CivilDate, DayOfYear, ForestTime, GrowthCalendar},
    units::EvidenceClass,
};
use fforest_growth::{
    families::{SpeciesGrowth, TreeEquation},
    harvest::{HarvestPrescription, WasteDisposition},
    projection::{FiveYearTerms, PartialCycleLaw, StepContext},
    regen::{PlantingEvidence, StockClass, SurvivalRow, SurvivalTable},
    state::{PackedOrigin, StandView, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab},
};
use fforest_market::regime::physical::*;

pub fn id(n: u8) -> Digest32 {
    Digest32([n; 32])
}
pub fn date(year: i32) -> CivilDate {
    CivilDate::new(year, 1, 1).unwrap()
}
pub fn at(year: i32) -> ForestTime {
    ForestTime::from_civil(date(year), 0).unwrap()
}
pub fn source(n: u8) -> PhysicalSource {
    PhysicalSource {
        reference: id(n),
        class: EvidenceClass::Assumed,
        available_at: at(2029),
    }
}

pub struct Fixture {
    pub spec: PhysicalRegimeSpec,
    pub slab: WorldTreeSlab,
    pub survival: SurvivalTable,
}
impl Fixture {
    pub fn new() -> Self {
        let context = StepContext {
            world: WorldKind::Sim {
                world: WorldId(id(1)),
                truth: TruthCommitment::new(
                    FamilyDigest(id(2)),
                    id(3),
                    vec![],
                    HostId::new("physical-rotation-example").unwrap(),
                )
                .unwrap(),
            },
            landbase: LandbaseId(id(4)),
            calendar: GrowthCalendar::new(
                DayOfYear::new(1, 1).unwrap(),
                RegionId::new("synthetic-utc").unwrap(),
            )
            .unwrap(),
            from: at(2029),
            list: TreeListKey {
                realization: 0,
                particle: 0,
                stand: StandId::new("pine").unwrap(),
            },
        };
        let slab = WorldTreeSlab::new(vec![(
            context.list.clone(),
            vec![TreeRecord {
                rec_id: 1,
                species: 131,
                origin: PackedOrigin::new(TreeOrigin::Planted, 100).unwrap(),
                dbh_in: 12.0,
                ht_ft: 60.0,
                tpa: 100.0,
                cr_pct: 50,
                defect: 0,
                damage: 0,
            }],
        )])
        .unwrap();
        let survival = SurvivalTable::new(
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
                stock_ht_ft: 4.0,
                stock_cr_pct: 80,
            }],
        )
        .unwrap();
        let spec = PhysicalRegimeSpec {
            context,
            boundaries: (2029..=2033)
                .map(|year| SiteBoundary {
                    at: at(year),
                    on: date(year),
                })
                .collect(),
            actions: vec![
                ScheduledAction {
                    event: id(10),
                    step_idx: 0,
                    at: at(2029),
                    source: source(20),
                    action: PhysicalAction::Harvest {
                        prescription: HarvestPrescription::Proportional {
                            removal_permille: 200,
                        },
                        waste: WasteDisposition::LeaveOnSite,
                    },
                },
                ScheduledAction {
                    event: id(11),
                    step_idx: 1,
                    at: at(2031),
                    source: source(21),
                    action: PhysicalAction::Harvest {
                        prescription: HarvestPrescription::FinalHarvest {
                            retention_permille: 0,
                        },
                        waste: WasteDisposition::LeaveOnSite,
                    },
                },
                ScheduledAction {
                    event: id(12),
                    step_idx: 2,
                    at: at(2031),
                    source: source(22),
                    action: PhysicalAction::Plant {
                        species: 131,
                        trees_per_acre: 600.0,
                        stock: StockClass::BareRootCmc,
                        site_prep: "None".into(),
                    },
                },
            ],
            plant_by: Some(PlantByRequirement {
                source: source(23),
                within_days: 365,
            }),
            limits: PhysicalLimits::default(),
        };
        Self {
            spec,
            slab,
            survival,
        }
    }
    pub fn control<'a>(
        &self,
        cancel: &'a dyn fforest_core::kernelctl::CancelProbe,
    ) -> KernelCtl<'a> {
        KernelCtl {
            seed: PhiloxKey {
                seed: 20261128,
                kernel: 181,
                tile: 0,
            },
            now: at(2029),
            budget: WorkBudget {
                stand_years: 4,
                solver_iters: 0,
            },
            determinism: DeterminismClass::DeterministicPerIsa,
            cancel,
        }
    }
    pub fn compile_site(
        &self,
        draw: &SiteGrowthDraw,
    ) -> Result<CompiledPhysicalRegime, PhysicalCompileError> {
        compile_site_regime(
            &self.slab,
            &self.spec,
            Some(SuppliedSurvival {
                table: &self.survival,
                available_at: at(2029),
            }),
            &self.control(&NeverCancel),
            draw,
        )
    }
    pub fn compile(&self) -> Result<CompiledPhysicalRegime, PhysicalCompileError> {
        compile_physical_regime(
            &self.slab,
            &self.spec,
            Some(SuppliedSurvival {
                table: &self.survival,
                available_at: at(2029),
            }),
            &self.control(&NeverCancel),
            supplied_terms,
        )
    }
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}

/// Assumed coefficients for demonstrating the effect of residual competition.
pub fn site_draw() -> SiteGrowthDraw {
    SiteGrowthDraw {
        member: MemberId::new("synthetic-site-equations").unwrap(),
        source: source(31),
        species: vec![SpeciesGrowth {
            species: 131,
            bark_ratio: 1.0,
            dbh_in: [0.0, 60.0],
            stand_ba_ft2_ac: [0.0, 500.0],
            log_dds: TreeEquation {
                intercept: 2.0,
                basal_area: -0.01,
                ..TreeEquation::default()
            },
            log_annual_hazard: TreeEquation {
                intercept: -4.0,
                basal_area: 0.01,
                ..TreeEquation::default()
            },
            height_b0: 4.0,
            height_b1: -6.0,
        }],
    }
}

pub fn supplied_terms(
    _query: &GrowthQuery<'_>,
    stand: StandView<'_>,
) -> Result<SuppliedGrowthTerms, PhysicalCompileError> {
    Ok(SuppliedGrowthTerms {
        member: MemberId::new("synthetic-supplied-terms").unwrap(),
        partial_cycle: Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
        source: source(30),
        rows: stand
            .records()
            .map(|tree| FiveYearTerms {
                rec_id: tree.rec_id,
                dds_in2: if tree.tpa == 0.0 { 0.0 } else { 2.0 },
                bark_ratio: 1.0,
                height_increment_ft: if tree.tpa == 0.0 { 0.0 } else { 5.0 },
                mortality_probability: 1.0 - 0.9f64.powi(5),
            })
            .collect(),
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = Fixture::new();
    let result = fixture.compile_site(&site_draw())?;
    println!("Supplied synthetic physical trajectory; growth and survival are uncalibrated.");
    for event in result.events() {
        match event {
            PhysicalEvent::Harvest { action, report } => println!(
                "Harvest step {}: {:.3} removed trees/ac, {:.3} remaining",
                action.step_idx,
                report.report().summary.removed_tpa,
                report.report().summary.residual_tpa
            ),
            PhysicalEvent::Growth(g) => println!(
                "{} growth: {:.3} opening trees/ac, {:.3} mortality, {:.3} stored survivors",
                g.to.on.year(),
                g.advance.projection.summary.opening_tpa,
                g.advance.projection.summary.mortality_tpa,
                g.advance.storage.closing_tpa
            ),
            PhysicalEvent::SiteGrowth { to, advance, .. } => println!(
                "{} site-model growth: {:.3} opening trees/ac, {:.3} mortality, {:.3} stored survivors",
                to.on.year(),
                advance.projection.summary.opening_tpa,
                advance.projection.summary.mortality_tpa,
                advance.storage.closing_tpa,
            ),
            PhysicalEvent::Establishment { report, .. } => println!(
                "{} establishment: {:.3} planted, {:.3} age-one survivors/ac",
                report.request.established_on.year(),
                report.summary.planted_tpa,
                report.summary.stored_surviving_tpa
            ),
        }
    }
    println!(
        "Terminal live trees/ac: {:.3}",
        result
            .terminal_records()
            .iter()
            .map(|tree| f64::from(tree.tpa))
            .sum::<f64>()
    );
    println!("Plant-by constraints: {:?}", result.obligations());
    println!("Receipt: {}", result.digest());
    Ok(())
}
