//! Synthetic two-cell accounting example; no biological growth model or data.
use fforest_core::ids::{
    Digest32, LandbaseId, MethodEditionId, RegionId, StandId, TenantId, WorldKind,
};
use fforest_core::money::wide::{WideFrac, WorkBudget};
use fforest_core::time::{CivilDate, DayOfYear, ForestTime, GrowthCalendar};
use fforest_core::units::{
    BasisTag, MeasUnit, MeasurandId, MeasuredQty, ProductClass, QuantityKind, UnitRegistry,
};
use fforest_growth::inventory::{
    AgeProductCell, CellChange, GrowthToDrain, HarvestBooking, InventoryBatch, InventoryContext,
    InventoryLimits, InventoryPeriod, InventoryState, InventoryStock, Reclassification,
    Remeasurement, advance_inventory,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let registry = UnitRegistry::embedded()?;
    let measurement = MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("synthetic.cubic.v1")?,
        [BasisTag::Solid].into_iter().collect(),
    )?;
    let quantity = |value| {
        MeasuredQty::from_fraction(
            WideFrac::integer(value),
            MeasUnit(11),
            measurement.clone(),
            &registry,
        )
    };
    let calendar = GrowthCalendar::new(DayOfYear::new(1, 1)?, RegionId::new("gulf-south")?)?;
    let context = InventoryContext {
        world: WorldKind::Shadow {
            tenant: TenantId::new("synthetic-inventory-probe")?,
        },
        landbase: LandbaseId(Digest32([1; 32])),
        calendar: calendar.clone(),
    };
    let start =
        ForestTime::from_civil(CivilDate::new(2024, 1, 1)?, 0).expect("representable example date");
    let end =
        ForestTime::from_civil(CivilDate::new(2025, 1, 1)?, 0).expect("representable example date");
    let event =
        ForestTime::from_civil(CivilDate::new(2024, 6, 1)?, 0).expect("representable example date");
    let pulp = AgeProductCell::new(StandId::new("north")?, 4, ProductClass::Pulpwood)?;
    let saw = AgeProductCell::new(StandId::new("north")?, 5, ProductClass::Sawlog)?;
    let opening = InventoryState::new(
        context.clone(),
        start,
        &[
            InventoryStock {
                cell: pulp.clone(),
                quantity: quantity(100)?,
            },
            InventoryStock {
                cell: saw.clone(),
                quantity: quantity(40)?,
            },
        ],
        &registry,
        InventoryLimits::default(),
    )?;
    let mut batch = InventoryBatch {
        context,
        period: InventoryPeriod::new(calendar, start, end)?,
        cells: vec![
            CellChange {
                cell: pulp.clone(),
                growth: quantity(12)?,
                mortality: quantity(3)?,
                remeasurement: Some(Remeasurement {
                    at: event,
                    quantity: quantity(-2)?,
                    source: Digest32([2; 32]),
                }),
                closing: quantity(77)?,
            },
            CellChange {
                cell: saw.clone(),
                growth: quantity(5)?,
                mortality: quantity(1)?,
                remeasurement: None,
                closing: quantity(54)?,
            },
        ],
        harvest: vec![HarvestBooking {
            id: Digest32([3; 32]),
            cell: pulp.clone(),
            at: event,
            quantity: quantity(20)?,
            source: Digest32([4; 32]),
            supersedes: None,
        }],
        reclassifications: vec![Reclassification {
            id: Digest32([5; 32]),
            from: pulp,
            to: saw,
            at: event,
            quantity: quantity(10)?,
            source: Digest32([6; 32]),
        }],
    };
    let result = advance_inventory(
        &opening,
        &batch,
        &registry,
        InventoryLimits::default(),
        &mut WorkBudget::default(),
    )?;
    println!("Synthetic exact inventory; supplied cubic metres; calendar year 2024 (366 days)");
    for row in result.drain_by_age_product() {
        let (lo, hi) = row.cell.age_years();
        let ratio = match &row.growth_to_drain {
            GrowthToDrain::NoDrain => "NoDrain".to_owned(),
            GrowthToDrain::Ratio(value) => format!(
                "{}/{}",
                value.numerator().to_i128()?,
                value.denominator().to_i128()?,
            ),
        };
        println!(
            "{} ages [{lo},{hi}) {:?}: opening={} growth={} mortality={} harvest={} closing={} growth/harvest={ratio}",
            row.cell.stand.as_str(),
            row.cell.product,
            row.opening.ratio()?,
            row.growth.ratio()?,
            row.mortality.ratio()?,
            row.harvest.ratio()?,
            row.closing.ratio()?,
        );
    }
    println!("Transition digest: {}", result.digest());
    println!("Closing-state digest: {}", result.next_state().digest());
    batch.harvest.clear();
    let error = advance_inventory(
        &opening,
        &batch,
        &registry,
        InventoryLimits::default(),
        &mut WorkBudget::default(),
    )
    .expect_err("independent closing stock must expose the missing realized cut");
    println!(
        "Unbooked harvest: {}",
        error.refusal().expect("exact residual refusal").code()
    );
    Ok(())
}
