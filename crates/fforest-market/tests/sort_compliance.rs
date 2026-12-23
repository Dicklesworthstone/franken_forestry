#![forbid(unsafe_code)]
//! Integration tests for `ff-wp-06-fyq.1`: executed vs prescribed sort across logger pay
//! schemes, `SortCompliance` world conditions, keyed deterministic draws, and stump-to-ticket
//! sort-ratio audits.

use fforest_core::ids::Digest32;
use fforest_core::units::Ratio;
use fforest_market::woodflow::sort_compliance::{
    BonusPayoffComparison, LeakPair, LoggerPayScheme, LotSplit, PrescribedStem, SortCompliance,
    SortProductId, compute_sort_audit, draw_executed_sort_keyed, evaluate_executed_sort,
};
use std::collections::BTreeMap;

fn prod(name: &str) -> SortProductId {
    SortProductId::new(name).unwrap()
}

#[test]
fn gemini_known_answer_and_bonus_breakeven_boundary() {
    let cns = prod("CNS");
    let pulp = prod("PULP");
    let prices = BTreeMap::from([(cns.clone(), 1_678), (pulp.clone(), 518)]);
    let prescribed = LotSplit::new(BTreeMap::from([
        (cns.clone(), Ratio::new(400, 1).unwrap()),
        (pulp.clone(), Ratio::new(600, 1).unwrap()),
    ]))
    .unwrap();

    let flat = LoggerPayScheme::FlatPerTon {
        rate_cents_per_ton: 1_350,
    };
    let comp_05 = SortCompliance::new(
        "gemini-v1",
        false,
        vec![LeakPair {
            prescribed: cns.clone(),
            downgraded: pulp.clone(),
            compliance: Ratio::new(1, 2).unwrap(),
        }],
    )
    .unwrap();
    let flat_out = evaluate_executed_sort(&prescribed, &prices, &flat, &comp_05).unwrap();
    assert_eq!(flat_out.total_leakage_cents, 232_000);
    assert_eq!(flat_out.bonus_cost_cents, 0);

    let tiered = LoggerPayScheme::TieredSortBonus {
        base_cents_per_ton: 1_350,
        bonus_by_product_cents_per_ton: BTreeMap::from([(cns.clone(), 300)]),
    };
    let comp_09 = SortCompliance::new(
        "gemini-v1",
        false,
        vec![LeakPair {
            prescribed: cns.clone(),
            downgraded: pulp.clone(),
            compliance: Ratio::new(9, 10).unwrap(),
        }],
    )
    .unwrap();
    let tiered_out = evaluate_executed_sort(&prescribed, &prices, &tiered, &comp_09).unwrap();
    assert_eq!(tiered_out.total_leakage_cents, 46_400);
    assert_eq!(tiered_out.bonus_cost_cents, 108_000);

    let cmp = BonusPayoffComparison::compare(&flat_out, &tiered_out);
    assert_eq!(cmp.recovered_leakage_cents, 185_600);
    assert_eq!(cmp.net_bonus_gain_cents, 77_600);
    assert!(cmp.bonus_pays);

    // Excessive bonus ($6.00/t on 360 t = $2,160 > $1,856 recovered) does NOT pay!
    let overpriced_bonus = LoggerPayScheme::TieredSortBonus {
        base_cents_per_ton: 1_350,
        bonus_by_product_cents_per_ton: BTreeMap::from([(cns.clone(), 600)]),
    };
    let over_out =
        evaluate_executed_sort(&prescribed, &prices, &overpriced_bonus, &comp_09).unwrap();
    let cmp_over = BonusPayoffComparison::compare(&flat_out, &over_out);
    assert_eq!(cmp_over.incremental_bonus_cost_cents, 216_000);
    assert_eq!(cmp_over.net_bonus_gain_cents, -30_400);
    assert!(!cmp_over.bonus_pays);
}

#[test]
fn multi_pair_pole_and_cns_keyed_draws_conserve_exact_mass_and_audit_ratios() {
    let cns = prod("CNS");
    let pulp = prod("PULP");
    let pole = prod("POLE");
    let saw = prod("SAW");
    let prices = BTreeMap::from([
        (cns.clone(), 1_678),
        (pulp.clone(), 518),
        (pole.clone(), 6_500),
        (saw.clone(), 4_500),
    ]);
    let mut stems = Vec::new();
    for idx in 0..80u64 {
        let p = if idx < 30 {
            cns.clone()
        } else if idx < 45 {
            pole.clone()
        } else {
            pulp.clone()
        };
        stems.push(PrescribedStem {
            stem_index: idx,
            product: p,
            tons: Ratio::new(5, 2).unwrap(),
        });
    }
    let scheme = LoggerPayScheme::TieredSortBonus {
        base_cents_per_ton: 1_350,
        bonus_by_product_cents_per_ton: BTreeMap::from([(cns.clone(), 250), (pole.clone(), 400)]),
    };
    let comp = SortCompliance::new(
        "sabine-multi-pair-v1",
        true,
        vec![
            LeakPair {
                prescribed: cns.clone(),
                downgraded: pulp.clone(),
                compliance: SortCompliance::scenario_compliance_for(&scheme, true),
            },
            LeakPair {
                prescribed: pole.clone(),
                downgraded: saw.clone(),
                compliance: Ratio::new(3, 4).unwrap(),
            },
        ],
    )
    .unwrap();

    let draw1 =
        draw_executed_sort_keyed(Digest32([0xaa; 32]), "STAND-7", &stems, &prices, &scheme, &comp)
            .unwrap();
    let draw2 =
        draw_executed_sort_keyed(Digest32([0xaa; 32]), "STAND-7", &stems, &prices, &scheme, &comp)
            .unwrap();
    assert_eq!(draw1, draw2);
    // At compliance 1.0 on CNS, zero CNS leaks!
    assert_eq!(draw1.executed.tons(&cns), draw1.prescribed.tons(&cns));
    assert_eq!(
        draw1.prescribed.total_tons().unwrap(),
        draw1.executed.total_tons().unwrap()
    );

    let audit = compute_sort_audit(
        "CTR-07",
        "LOAD-09",
        pole.clone(),
        &draw1.prescribed,
        &draw1.executed,
        true,
    )
    .unwrap();
    assert!(audit.audit_present);
    assert!(audit.ticket_ratio <= audit.prescribed_ratio);
}
