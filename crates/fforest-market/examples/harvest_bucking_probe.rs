//! Synthetic end-to-end cut, supplied geometry and exact bucking known answer.
#[path = "harvest_bucking_probe/fixture.rs"]
mod fixture;

use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
};
use fforest_growth::harvest::HarvestPrescription;
use fforest_market::woodflow::harvest_bucking::buck_harvest;

fn main() {
    let fixture = fixture::Fixture::new();
    let mut slab = fixture::slab(vec![fixture::tree(1, 50.)]);
    let cut = fixture::prepare(
        &slab,
        HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
    );
    let batch = fixture.batch(&cut);
    let report = buck_harvest(
        &mut slab,
        cut,
        &fixture::context(),
        batch,
        &fixture.products,
        &fixture.economics(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let total = &report.bucking().by_draw()[0];
    assert_eq!(report.lineage()[0].represented_stems().num(), 1000);
    assert_eq!(total.optimal.fraction(), &WideFrac::integer(29_000));
    assert_eq!(total.greedy.fraction(), &WideFrac::integer(23_000));
    assert_eq!(
        slab.stand(&fixture::context().list)
            .unwrap()
            .trees_per_acre(),
        &[0.]
    );
    let value = obj([
        (
            "scenario",
            Value::str("Synthetic supplied profile; Assumed evidence"),
        ),
        (
            "represented_stems",
            report.lineage()[0].represented_stems().to_value(),
        ),
        ("stand_acres", Value::Int(20)),
        ("removed_trees_per_acre", Value::Int(50)),
        ("optimal_usd", Value::Int(29_000)),
        ("greedy_usd", Value::Int(23_000)),
        ("remaining_trees_per_acre", Value::Int(0)),
        ("evidence", report.evidence().to_value()),
        ("inputs", report.inputs().to_value()),
        ("result", report.digest().to_value()),
    ]);
    println!(
        "{}",
        String::from_utf8(canonical::encode(&value).unwrap()).unwrap()
    );
}
