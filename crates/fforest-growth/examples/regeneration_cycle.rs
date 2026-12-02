//! Synthetic final harvest, first-year establishment and subsequent growth.
//! These explicitly supplied coefficients are examples, not calibrated biology.

use fforest_core::ids::{Digest32, LandbaseId, MemberId, RegionId, StandId, TenantId, WorldKind};
use fforest_core::time::{CivilDate, DayOfYear, ForestTime, GrowthCalendar};
use fforest_core::units::EvidenceClass;
use fforest_growth::harvest::{HarvestLimits, HarvestPrescription, HarvestRequest, WasteDisposition, prepare_harvest};
use fforest_growth::projection::{BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, StepContext};
use fforest_growth::regen::{PlantingEntry, PlantingEvidence, PlantingLimits, PlantingRequest, PlantingSpec, StockClass, SurvivalRow, SurvivalTable, prepare_planting};
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};

fn date(year: i32) -> CivilDate { CivilDate::new(year, 1, 1).unwrap() }
fn at(year: i32) -> ForestTime { ForestTime::from_civil(date(year), 0).unwrap() }
fn evidence(n: u8) -> PlantingEvidence {
    PlantingEvidence { source: Digest32([n; 32]), class: EvidenceClass::Assumed }
}

fn main() {
    let mut context = StepContext {
        world: WorldKind::Shadow { tenant: TenantId::new("synthetic-rotation").unwrap() },
        landbase: LandbaseId(Digest32([1; 32])),
        calendar: GrowthCalendar::new(DayOfYear::new(1, 1).unwrap(), RegionId::new("synthetic").unwrap()).unwrap(),
        from: at(2029),
        list: TreeListKey { realization: 0, particle: 0, stand: StandId::new("pine").unwrap() },
    };
    let original = TreeRecord {
        rec_id: 1, species: 131, origin: PackedOrigin::new(TreeOrigin::Planted, 100).unwrap(),
        dbh_in: 12., ht_ft: 60., tpa: 100., cr_pct: 50, defect: 0, damage: 0,
    };
    let mut slab = WorldTreeSlab::new(vec![(context.list.clone(), vec![original])]).unwrap();
    let cut = prepare_harvest(&slab, HarvestRequest {
        context: context.clone(), prescription: HarvestPrescription::FinalHarvest { retention_permille: 0 },
        waste: WasteDisposition::LeaveOnSite, source: Digest32([2; 32]), limits: HarvestLimits::default(),
    }).unwrap().commit(&mut slab, &context).unwrap();
    println!("2029 final harvest: {:.0} trees/ac removed; {:.0} retained", cut.summary.removed_tpa, cut.summary.residual_tpa);
    let survival = SurvivalTable::new(evidence(3), vec![], vec![SurvivalRow {
        group: "131".into(), site_prep: "None".into(), stock: None, first_year_survival: 0.8,
        stock_dbh_in: 0.5, stock_ht_ft: 4., stock_cr_pct: 80,
    }]).unwrap();
    // There are no retained live trees to advance over 2029. The establishment
    // input represents the already elapsed first year; it is not available at
    // the earlier planting instant and is never fed through that year twice.
    context.from = at(2030);
    let planted = prepare_planting(&slab, PlantingRequest {
        context: context.clone(), event: Digest32([4; 32]), evidence: evidence(5),
        planted_at: at(2029), planted_on: date(2029), established_on: date(2030),
        spec: PlantingSpec { site_prep: "None".into(), entries: vec![PlantingEntry {
            step_idx: 0, species: 131, trees_per_acre: 500., stock: StockClass::BareRootCmc,
        }] }, limits: PlantingLimits::default(),
    }, &survival).unwrap().commit(&mut slab, &context).unwrap();
    println!("2030 establishment: {:.0} planted in 2029; {:.0} first-year losses; {:.0} age-one survivors/ac",
        planted.summary.planted_tpa, planted.summary.establishment_loss_tpa, planted.summary.stored_surviving_tpa);
    let terms = slab.stand(&context.list).unwrap().records().map(|tree| FiveYearTerms {
        rec_id: tree.rec_id, dds_in2: if tree.tpa == 0. { 0. } else { 2. }, bark_ratio: 1.,
        height_increment_ft: if tree.tpa == 0. { 0. } else { 5. }, mortality_probability: 1. - 0.9f64.powi(5),
    }).collect();
    let bound = BoundFiveYearTerms::bind(&slab, context.clone(), MemberId::new("synthetic-member").unwrap(),
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements), terms).unwrap();
    let growth = bound.advance(&mut slab, &context, 1, at(2031)).unwrap();
    println!("2031 growth: {:.0} subsequent mortality; {:.0} survivors/ac; establishment survival applied once",
        growth.projection.summary.mortality_tpa, growth.storage.closing_tpa);
    println!("Supplied synthetic physical inputs only; no calibrated yield, volume, treatment authority or gate completion.");
}
