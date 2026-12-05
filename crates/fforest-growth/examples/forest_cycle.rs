//! Two annual stand cycles with explicit synthetic model/card inputs.
//!
//! Run: cargo run -p fforest-growth --example forest_cycle
//! This demonstrates physical ordering and atomic state publication. It makes no
//! calibration, treatment-authority, product-volume or financial-value claim.

use fforest_core::ids::{Digest32, LandbaseId, MemberId, RegionId, StandId, TenantId, WorldKind};
use fforest_core::kernelctl::{CancelProbe, DeterminismClass, KernelCtl, WorkBudget};
use fforest_core::rand::PhiloxKey;
use fforest_core::time::{CivilDate, DayOfYear, ForestTime, GrowthCalendar};
use fforest_core::units::EvidenceClass;
use fforest_growth::cycle::{
    AnnualCycleRequest, CycleClock, CycleLimits, DatedStepContext,
    Establishment, GrowthBoundary, advance_cycle_batch,
};
use fforest_growth::families::{SiteGrowthModel, SpeciesGrowth, TreeEquation};
use fforest_growth::harvest::{HarvestLimits, HarvestPrescription, HarvestRequest, WasteDisposition};
use fforest_growth::projection::StepContext;
use fforest_growth::regen::{
    PlantingEntry, PlantingEvidence, PlantingLimits, PlantingRequest, PlantingSpec,
    StockClass, SurvivalRow, SurvivalTable,
};
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};

struct Never;
impl CancelProbe for Never {
    fn requested(&self) -> bool { false }
}
static NEVER: Never = Never;
fn date(year: i32) -> CivilDate { CivilDate::new(year, 1, 1).unwrap() }
fn at(year: i32) -> ForestTime { ForestTime::from_civil(date(year), 0).unwrap() }
fn evidence(n: u8) -> PlantingEvidence {
    PlantingEvidence { source: Digest32([n; 32]), class: EvidenceClass::Assumed }
}
fn context(name: &str, year: i32) -> StepContext {
    StepContext {
        world: WorldKind::Shadow { tenant: TenantId::new("synthetic-cycle").unwrap() },
        landbase: LandbaseId(Digest32([1; 32])),
        calendar: GrowthCalendar::new(
            DayOfYear::new(1, 1).unwrap(), RegionId::new("synthetic").unwrap(),
        ).unwrap(),
        from: at(year),
        list: TreeListKey { realization: 0, particle: 0, stand: StandId::new(name).unwrap() },
    }
}
fn request<'a>(name: &str, year: i32) -> AnnualCycleRequest<'a> {
    AnnualCycleRequest {
        list: context(name, year).list,
        closing: GrowthBoundary { on: date(year + 1), at: at(year + 1) },
        harvest: None, establishment: None,
    }
}
fn main() {
    // Illustrative coefficients only. Higher opening BA reduces diameter gain,
    // and the Wykoff curve converts that new diameter to a height increment.
    let model = SiteGrowthModel::new(MemberId::new("synthetic-site").unwrap(), vec![
        SpeciesGrowth {
            species: 131,
            dbh_in: [0.0, 60.0],
            stand_ba_ft2_ac: [0.0, 500.0],
            bark_ratio: 0.9,
            log_dds: TreeEquation { intercept: 30.0_f64.ln(), basal_area: -0.005, ..Default::default() },
            log_annual_hazard: TreeEquation { intercept: (-0.9_f64.ln()).ln(), ..Default::default() },
            height_b0: 4.8,
            height_b1: -8.0,
        }
    ]).unwrap();
    let north = context("north", 2029);
    let south = context("south", 2029);
    let record = TreeRecord {
        rec_id: 1, species: 131,
        origin: PackedOrigin::new(TreeOrigin::Planted, 100).unwrap(),
        dbh_in: 12., ht_ft: 60., tpa: 100., cr_pct: 50, defect: 0, damage: 0,
    };
    let mut slab = WorldTreeSlab::new(vec![
        (north.list.clone(), vec![record]),
        (south.list.clone(), vec![TreeRecord { tpa: 50., ..record }]),
    ]).unwrap();
    let mut clock = CycleClock::new(&slab, vec![
        DatedStepContext { context: north.clone(), on: date(2029) },
        DatedStepContext { context: south.clone(), on: date(2029) },
    ]).unwrap();
    let survival = SurvivalTable::new(evidence(2), vec![], vec![
        SurvivalRow {
            group: "131".into(), site_prep: "None".into(), stock: None,
            first_year_survival: 0.8,
            // Geometry at age one, not at the 2029 intervention.
            stock_dbh_in: 0.5, stock_ht_ft: 4., stock_cr_pct: 80,
        },
    ]).unwrap();
    let mut planted = request("north", 2029);
    planted.harvest = Some(HarvestRequest {
        context: north.clone(),
        prescription: HarvestPrescription::FinalHarvest { retention_permille: 200 },
        waste: WasteDisposition::LeaveOnSite,
        source: Digest32([3; 32]),
        limits: HarvestLimits::default(),
    });
    planted.establishment = Some(Establishment {
        request: PlantingRequest {
            context: context("north", 2030), event: Digest32([4; 32]), evidence: evidence(5),
            planted_at: at(2029), planted_on: date(2029), established_on: date(2030),
            spec: PlantingSpec {
                site_prep: "None".into(),
                entries: vec![PlantingEntry {
                    step_idx: 0, species: 131, trees_per_acre: 500., stock: StockClass::BareRootCmc,
                }],
            },
            limits: PlantingLimits::default(),
        },
        survival: &survival,
    });
    let mut control = KernelCtl {
        seed: PhiloxKey { seed: 42, kernel: 0, tile: 0 },
        now: at(2029),
        budget: WorkBudget { stand_years: 2, solver_iters: 0 },
        determinism: DeterminismClass::DeterministicPerIsa,
        cancel: &NEVER,
    };
    let first = advance_cycle_batch(
        &control, &mut slab, &mut clock,
        vec![request("south", 2029), planted], CycleLimits::default(), |slab, ctx| model.bind(slab, ctx),
    ).unwrap();
    let north_first = &first.stands()[0];
    println!("Synthetic inputs: annual retained-tree survival=.9; first-year establishment survival=.8.");
    println!(
        "2029 north cut: {:.1} trees/ac removed; {:.1} retained.",
        north_first.harvest().unwrap().report().summary.removed_tpa,
        north_first.harvest().unwrap().report().summary.residual_tpa,
    );
    println!(
        "Retained north cohort after one growth year: {:.3} in DBH, {:.3} ft height.",
        north_first.growth().projection.trees[0].dbh_in,
        north_first.growth().projection.trees[0].ht_ft,
    );
    println!(
        "2030 north: {:.1} surviving retained + {:.1} age-one = {:.1} trees/ac.",
        north_first.growth().storage.closing_tpa,
        north_first.establishment().unwrap().summary.stored_surviving_tpa,
        slab.stand(&north.list).unwrap().density().trees_per_acre,
    );
    println!(
        "The immutable harvest receipt retains original stem geometry for later merchandising; the stand is already cut."
    );
    control.now = at(2030);
    let second = advance_cycle_batch(
        &control, &mut slab, &mut clock,
        vec![request("north", 2030), request("south", 2030)], CycleLimits::default(), |slab, ctx| model.bind(slab, ctx),
    ).unwrap();
    println!(
        "2031 north: {:.1}; south: {:.1} trees/ac (fresh member terms; no repeated first-year loss).",
        slab.stand(&north.list).unwrap().density().trees_per_acre,
        slab.stand(&south.list).unwrap().density().trees_per_acre,
    );
    println!(
        "Both annual batches charged {} stand-years; final boundary is {:?}.",
        first.charged_stand_years() + second.charged_stand_years(),
        clock.boundary(&north.list).unwrap().on,
    );
    println!("Physical slab and all requested logical clocks publish together after each complete successful batch.");
}
