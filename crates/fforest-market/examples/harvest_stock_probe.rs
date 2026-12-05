//! Synthetic physical cut -> selected logs -> custody -> accepted delivery.
//! All geometry, quantities, prices and operational declarations are Assumed.

#[allow(dead_code)]
#[path = "harvest_bucking_probe/fixture.rs"]
mod profile;
pub use profile::{Fixture, context, id, tree};

use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{EvidenceRef, NodeRef},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    time::ForestTime,
    units::{EvidenceClass, MeasUnit},
};
use fforest_growth::{
    harvest::{
        HarvestLimits, HarvestPrescription, HarvestRequest, WasteDisposition, prepare_harvest,
    },
    state::{TreeRecord, WorldTreeSlab},
};
use fforest_market::woodflow::{
    custody::harvest::{HarvestStockRequest, admit_harvest_stock},
    harvest_bucking::{HarvestBuckingReport, HarvestProfileBatch, buck_harvest},
    *,
};

pub fn day(days: i64) -> ForestTime {
    ForestTime::EPOCH.checked_add_days(days).unwrap()
}
pub fn source(n: u8) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
pub fn request() -> HarvestStockRequest {
    HarvestStockRequest {
        landing: NodeRef::new("north-landing").unwrap(),
        created_at: day(1),
        available_at: day(2),
        as_of: day(2),
        waste_product: Some(id(98)),
        evidence: source(99),
    }
}
pub fn opening(f: &Fixture) -> CustodyState {
    CustodyState::new(
        CustodyContext::new(context().world, MeasUnit(4), f.measure.clone(), &f.units).unwrap(),
        day(0),
        day(0),
        &[],
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}
pub fn harvest(
    f: &Fixture,
    rows: Vec<TreeRecord>,
    at: ForestTime,
    prescription: HarvestPrescription,
    change: impl FnOnce(&mut HarvestProfileBatch),
) -> HarvestBuckingReport {
    let mut context = context();
    context.from = at;
    let mut slab = WorldTreeSlab::new(vec![(context.list.clone(), rows)]).unwrap();
    let cut = prepare_harvest(
        &slab,
        HarvestRequest {
            context: context.clone(),
            prescription,
            waste: WasteDisposition::LeaveOnSite,
            source: id(31),
            limits: HarvestLimits::default(),
        },
    )
    .unwrap();
    let mut batch = f.batch(&cut);
    batch.context = context.clone();
    change(&mut batch);
    buck_harvest(
        &mut slab,
        cut,
        &context,
        batch,
        &f.products,
        &f.economics(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}
pub fn final_harvest(f: &Fixture) -> HarvestBuckingReport {
    harvest(
        f,
        vec![tree(1, 50.)],
        day(0),
        HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
        |_| {},
    )
}
pub fn route(from: &str, to: &str, n: u8) -> CustodyRoute {
    CustodyRoute {
        digest: id(n),
        from: NodeRef::new(from).unwrap(),
        to: NodeRef::new(to).unwrap(),
        evidence: source(n),
    }
}
pub fn event(n: u8, at: i64, action: CustodyAction) -> CustodyEvent {
    CustodyEvent {
        id: id(n),
        world: context().world,
        at: day(at),
        available_at: day(at),
        evidence: source(n),
        action,
    }
}
pub fn batch(at: i64, events: Vec<CustodyEvent>) -> CustodyBatch {
    CustodyBatch {
        world: context().world,
        through: day(at),
        as_of: day(at),
        events,
    }
}

fn main() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    let admitted =
        admit_harvest_stock(&opening(&f), &cut, &request(), &f.units, DEFAULT_WORK_LIMIT).unwrap();
    let sale_lot = admitted
        .admission()
        .lines()
        .iter()
        .find(|line| line.destination().is_some())
        .unwrap()
        .lot()
        .unwrap();
    let delivery = replay_custody(
        admitted.next_state(),
        &batch(
            3,
            vec![event(
                120,
                3,
                CustodyAction::AcceptedDelivery {
                    lot: sale_lot,
                    route: route("north-landing", "mill", 121),
                    acceptance: source(122),
                },
            )],
        ),
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let duplicate = admit_harvest_stock(
        delivery.next_state(),
        &cut,
        &request(),
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    assert_eq!(duplicate.code().0, 218);
    assert_eq!(delivery.delivered().fraction(), &WideFrac::integer(1000));
    assert_eq!(
        delivery.closing_quantity().fraction(),
        &WideFrac::integer(2000)
    );
    assert_eq!(delivery.next_state().harvest_admissions().len(), 1);
    let value = obj([
        (
            "scenario",
            Value::str("Synthetic supplied quantities; Assumed evidence"),
        ),
        (
            "represented_stems",
            cut.lineage()[0].represented_stems().to_value(),
        ),
        (
            "physical_cut",
            admitted.admission().physical_cut().to_value(),
        ),
        ("source_lots", 3_u32.to_value()),
        ("admitted_tonnes", 3000_u32.to_value()),
        ("delivered_tonnes", 1000_u32.to_value()),
        ("remaining_tonnes", 2000_u32.to_value()),
        ("duplicate_refusal", duplicate.code().0.to_value()),
        (
            "custody",
            delivery.next_state().digest().unwrap().to_value(),
        ),
    ]);
    println!(
        "{}",
        String::from_utf8(canonical::encode(&value).unwrap()).unwrap()
    );
}
