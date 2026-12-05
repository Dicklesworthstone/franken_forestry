use crate::annual::{at, id, key};
use fforest_core::money::MoneyBasisId;
use fforest_gym::{
    baselines::*,
    wire::{AgeWindow, SpeciesCode},
};

pub fn problem() -> BasketProblem {
    let stand = |name: &str, values: [(u32, i64); 2]| StandChoices {
        stand: key(name).stand,
        window: AgeWindow {
            min_y: 25,
            max_y: 40,
        },
        replant: Some((SpeciesCode(131), 500)),
        cuts: values
            .into_iter()
            .enumerate()
            .map(|(p, (m3, pv))| CutAlternative {
                period: p as u8,
                merchantable_m3: m3,
                incremental_pv_cents: pv,
            })
            .collect(),
    };
    BasketProblem {
        source: id(77),
        available_at: at(2029),
        usd_basis: MoneyBasisId(id(78)),
        periods: [2029, 2030]
            .into_iter()
            .map(|y| FlowPeriod {
                opening: at(y),
                minimum_m3: 80,
                maximum_m3: 100,
            })
            .collect(),
        max_flow_change_m3: Some(10),
        stands: vec![
            stand("north", [(100, 100_000), (90, 115_000)]),
            stand("south", [(90, 85_000), (100, 70_000)]),
        ],
        neighbors: vec![GreenUpPair {
            left: key("north").stand,
            right: key("south").stand,
            minimum_periods: 1,
        }],
    }
}
