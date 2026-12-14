//! A verified cruise through to conditional and marginal stand stock.
#[path = "fixtures/posterior_inventory.rs"]
mod fixture;

use fforest_core::ids::{Digest32, RealizationIdx, SpecHash};
use fforest_core::kernelctl::{CancelProbe, DeterminismClass, KernelStop};
use fforest_core::refusal::{REF_108, REF_218, REF_703};
use fforest_core::units::ProductClass::{ChipNSaw, Sawlog};
use fforest_market::regime::compile::posterior_inventory;
use fforest_market::value::stand_cash::value_posterior;
use std::cell::Cell;

fn near(value: f64, expected: f64) {
    assert!((value - expected).abs() < 1.0e-10, "{value} != {expected}");
}

fn basal(dbh: f64, tpa: f64) -> f64 {
    std::f64::consts::PI / 576.0 * dbh * dbh * tpa
}

#[test]
fn cruise_weights_drive_stock_quantiles_and_the_sawlog_split() {
    let (ctl, set, posterior) = fixture::fixture();
    let report = posterior_inventory(&ctl, &set, &posterior).unwrap();
    assert_eq!(report.belief.set, set.id);
    assert_eq!(report.belief.spec, set.spec);
    assert_eq!(&report.world, posterior.world());
    assert_eq!(report.belief.cut, posterior.receipt().cut.id);
    assert_eq!(&report.belief.stand, posterior.stand());
    assert_eq!(report.projection, posterior.receipt().projections[0].1);
    assert_eq!(report.as_of, ctl.now);
    assert_eq!(report.draws.len(), 64);

    // The seven supported lists have the same stem counts within a draw.
    // Only the Gaussian diameter likelihood differs between product classes.
    let relative = (-0.5 * (0.125_f64 / 0.15).powi(2)).exp();
    let sawlog = 4.0 / (4.0 + 3.0 * relative);
    for (i, draw) in report.draws.iter().enumerate() {
        let (tpa, height) = if i.is_multiple_of(2) {
            (40., 60.)
        } else {
            (50., 80.)
        };
        assert_eq!(draw.realization, RealizationIdx(5 + 2 * i as u32));
        assert_eq!(draw.particles[7].weight, 0.0);
        assert_eq!(draw.particles[7].stock.trees_per_acre, 100.0);
        near(draw.particles[3].weight, sawlog / 4.0);
        near(draw.particles[0].weight, (1.0 - sawlog) / 3.0);
        near(draw.mean.trees_per_acre, tpa);
        let saw = sawlog * basal(12., tpa);
        let chips = (1. - sawlog) * basal(11.875, tpa);
        near(draw.mean.basal_area_ft2_ac, saw + chips);
        near(draw.mean.by_product_ft3_ac[0], saw * height * 0.42);
        near(draw.mean.by_product_ft3_ac[1], chips * height * 0.42);
        near(draw.mean.volume_ft3_ac, (saw + chips) * height * 0.42);
    }
    let stock = report.pooled;
    let density = stock.trees_per_acre;
    near(density.mean, 45.0);
    assert_eq!((density.p05, density.p50, density.p95), (40., 40., 50.));
    let total = stock.volume_ft3_ac;
    near(
        total.mean,
        (report.draws[0].mean.volume_ft3_ac + report.draws[1].mean.volume_ft3_ac) / 2.0,
    );
    near(total.p05, basal(11.875, 40.) * 60. * 0.42);
    near(total.p50, basal(12., 40.) * 60. * 0.42);
    near(total.p95, basal(12., 50.) * 80. * 0.42);
    // A list consists of either sawlogs or chip-n-saw. The two upper
    // quantiles cannot both be realized on the same opening.
    let products = stock.by_product_ft3_ac;
    near(products.iter().map(|v| v.mean).sum(), total.mean);
    assert!(products[0].p95 + products[1].p95 > total.p95);
    assert!(products[2..].iter().all(|v| v.mean == 0. && v.p95 == 0.));
}

#[test]
fn posterior_mark_uses_conditional_mass_and_whole_lists() {
    let (ctl, set, posterior) = fixture::fixture();
    let mut stock = posterior_inventory(&ctl, &set, &posterior).unwrap();
    let quotes = [(Sawlog, 6500), (ChipNSaw, 2800)];
    for draw in &mut stock.draws {
        draw.particles[7].stock.by_product_ft3_ac[2] = 4000.;
    }
    let mark = value_posterior(&stock, &quotes).unwrap();
    let number = |k| mark.get(k).unwrap().as_int().unwrap();
    // Three chip-n-saw and four sawlog lists per draw, one impossible
    // list. The two stocking levels are equally likely across draws.
    let saw = 4. / (4. + 3. * (-0.5 * (0.125_f64 / 0.15).powi(2)).exp());
    let mean = ((21708. + 36179.) * (1. - saw) + (51459. + 85765.) * saw) / 2.;
    assert_eq!(number("positive_mass_lists"), 448);
    assert_eq!(number("mean_cents"), mean.round() as i128);
    assert_eq!(number("p05_cents"), 21708);
    assert_eq!(number("p50_cents"), 51459);
    assert_eq!(number("p95_cents"), 85765);
    assert!(number("p95_cents") < 85765 + 36179);
    assert!(value_posterior(&stock, &quotes[..1]).is_err());
    assert!(value_posterior(&stock, &[quotes[0], quotes[1], quotes[1]]).is_err());
    assert!(value_posterior(&stock, &[(Sawlog, u64::MAX), quotes[1]]).is_err());
    let zero = value_posterior(&stock, &[(ChipNSaw, 0), (Sawlog, 0)]).unwrap();
    assert_eq!(zero.get("p95_cents").unwrap().as_int(), Some(0));
}

#[test]
fn opening_settlement_precedes_weighting_and_ties_round_to_even() {
    let (ctl, set, posterior) = fixture::fixture();
    let mut stock = posterior_inventory(&ctl, &set, &posterior).unwrap();
    for (i, draw) in stock.draws.iter_mut().enumerate() {
        draw.particles = Default::default();
        // A single supported list in each low draw and eight in each high draw.
        // Half a cent plus 2.5 settles to 0 + 2. The high draws settle to 3.
        let count = if i < 32 { 1 } else { 8 };
        for p in &mut draw.particles[..count] {
            p.weight = 1. / count as f64;
            p.stock.by_product_ft3_ac[0] = if count == 1 { 50. } else { 100. };
            p.stock.by_product_ft3_ac[1] = 250.;
        }
    }
    let quotes = [(Sawlog, 1), (ChipNSaw, 1)];
    let mark = value_posterior(&stock, &quotes).unwrap();
    let number = |k| mark.get(k).unwrap().as_int().unwrap();
    assert_eq!(number("mean_cents"), 2);
    assert_eq!(number("p05_cents"), 2);
    assert_eq!(number("p50_cents"), 2);
    assert_eq!(number("p95_cents"), 3);
    // A tiny supported list still requires a quote.
    stock.draws[0].particles[1].weight = f64::from_bits(1);
    stock.draws[0].particles[1].stock.by_product_ft3_ac[2] = 1.;
    assert!(
        value_posterior(&stock, &quotes)
            .unwrap_err()
            .to_string()
            .contains("missing opening stock quote")
    );
}

#[test]
fn posterior_value_refuses_invalid_weight_volume_world_and_roster() {
    let (ctl, set, posterior) = fixture::fixture();
    let mut stock = posterior_inventory(&ctl, &set, &posterior).unwrap();
    let quotes = [(Sawlog, 1), (ChipNSaw, 1)];
    for invalid in [f64::NAN, f64::INFINITY, -1., 1.1, 0.5] {
        stock.draws[63].particles[7].weight = invalid;
        assert!(value_posterior(&stock, &quotes).is_err());
    }
    stock.draws[63].particles[7].weight = 0.;
    stock.draws[63].particles[0].stock.by_product_ft3_ac[0] = -1.;
    assert!(value_posterior(&stock, &quotes).is_err());
    stock.draws[63].particles[0].stock.by_product_ft3_ac[0] = 0.;
    let world = stock.world.clone();
    stock.world = fforest_core::ids::WorldKind::Real {
        tenant: fforest_core::ids::TenantId::new("owner").unwrap(),
    };
    assert!(value_posterior(&stock, &quotes).is_err());
    stock.world = world;
    stock.draws.swap(0, 1);
    assert!(value_posterior(&stock, &quotes).is_err());
    stock.draws.swap(0, 1);
    stock.draws[63].realization = stock.draws[62].realization;
    assert!(value_posterior(&stock, &quotes).is_err());
    stock.draws.pop();
    assert!(value_posterior(&stock, &quotes).is_err());
}

#[test]
fn stock_requires_the_original_draws_and_a_visible_cut() {
    let (mut ctl, set, posterior) = fixture::fixture();
    let mut forged = set.clone();
    forged.spec = SpecHash(Digest32([99; 32]));
    for (roster, code) in [(set.prefix(32), REF_703), (forged, REF_218)] {
        let error = posterior_inventory(&ctl, &roster, &posterior).unwrap_err();
        assert!(matches!(error, KernelStop::Refused(r) if r.code() == code));
    }
    ctl.now = ctl.now.checked_sub_micros(1).unwrap();
    let error = posterior_inventory(&ctl, &set, &posterior).unwrap_err();
    assert!(matches!(error, KernelStop::Refused(r) if r.code() == REF_108));
    ctl.now = posterior.receipt().cut.as_of;
    ctl.determinism = DeterminismClass::Exact;
    let error = posterior_inventory(&ctl, &set, &posterior).unwrap_err();
    assert!(matches!(error, KernelStop::Refused(r) if r.code() == REF_218));
}

struct StopAt {
    count: Cell<usize>,
    stop: usize,
}
impl CancelProbe for StopAt {
    fn requested(&self) -> bool {
        let next = self.count.get() + 1;
        self.count.set(next);
        next >= self.stop
    }
}

#[test]
fn opening_and_measurement_share_one_budget_and_stop_before_publication() {
    let (ctl, set, posterior) = fixture::fixture();
    let count = StopAt {
        count: Cell::new(0),
        stop: usize::MAX,
    };
    let full = posterior_inventory(
        &fforest_core::kernelctl::KernelCtl {
            cancel: &count,
            ..ctl
        },
        &set,
        &posterior,
    )
    .unwrap();
    let stop = StopAt {
        count: Cell::new(0),
        stop: count.count.get(),
    };
    let cancelled = posterior_inventory(
        &fforest_core::kernelctl::KernelCtl {
            cancel: &stop,
            ..ctl
        },
        &set,
        &posterior,
    );
    assert!(matches!(cancelled, Err(KernelStop::Cancelled { .. })));
    assert_eq!(full.charged_solver_iters, 64 * 8 * (1 + 1 + 9));
    let mut limited = ctl;
    limited.budget.solver_iters = full.charged_solver_iters - 1;
    assert!(matches!(
        posterior_inventory(&limited, &set, &posterior),
        Err(KernelStop::BudgetExhausted { .. })
    ));
    limited.budget.solver_iters += 1;
    assert_eq!(
        full,
        posterior_inventory(&limited, &set, &posterior).unwrap()
    );
}
