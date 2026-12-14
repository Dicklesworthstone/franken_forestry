//! The same observed inventory drives every complete supplied regime path.
#[path = "fixtures/posterior_inventory.rs"]
mod fixture;

use fforest_core::data_contract::{DbhProtocol, EcoUnitCode, FvsSnEcoUnit, SpeciesCode};
use fforest_core::ids::{
    ClaimId, ClaimRef, Digest32, LandbaseId, MemberId, RealizationIdx, RegionId, SupportRef,
    WorldKind,
};
use fforest_core::kernelctl::{CancelProbe, DeterminismClass, KernelCtl, KernelStop};
use fforest_core::refusal::{REF_108, REF_146, REF_218, REF_703, RefusalCode};
use fforest_core::time::{DayOfYear, GrowthCalendar};
use fforest_core::units::{EvidenceClass, Interval, Known, RuleEditionId};
use fforest_growth::cards::{
    CardSet, ClimateClassSet, GrowthValidity, RegimeClassSet, ReleaseSupport,
};
use fforest_growth::inventory::{
    RealizationSet, assimilate::R8Posterior, contrast::PhysicalCurrency,
};
use fforest_growth::regen::{PlantingEvidence, SurvivalRow, SurvivalTable};
use fforest_growth::state::{SiteDraw, StandMeta, StockClass, TreatmentHistory};
use fforest_landbase::{Landbase, LandbaseView};
use fforest_market::regime::compile::{
    PosteriorRegimeProjection, PosteriorRegimeRequest, posterior_inventory,
    project_posterior_regime,
};
use fforest_market::regime::{
    Action, AgeWindow, AnnualGrowthRates, CompileContext, LegalityReceipt, RegenMethod,
    RegimeCurrency, RegimeSpec, SIM_EDITION_DEFAULT, SimEditionTable, Trigger, WastePolicy,
    legality,
};
use std::cell::Cell;
use std::collections::BTreeSet;

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-10 * expected.abs().max(1.0),
        "{actual} != {expected}"
    );
}

fn hold() -> RegimeSpec {
    RegimeSpec::new(
        vec![(
            Trigger::Age(40),
            Action::Defer {
                until: Trigger::Age(41),
            },
        )],
        RuleEditionId(SIM_EDITION_DEFAULT.into()),
        RegimeCurrency::Physical(PhysicalCurrency::Cubic),
        Digest32([31; 32]),
    )
    .unwrap()
}

fn harvest() -> RegimeSpec {
    RegimeSpec::new(
        vec![
            (
                Trigger::Age(0),
                Action::Plant {
                    species: SpeciesCode(131),
                    tpa: 500,
                    stock: StockClass::BareRootCmc,
                },
            ),
            (
                Trigger::Age(17),
                Action::Defer {
                    until: Trigger::Age(19),
                },
            ),
            (
                Trigger::Age(18),
                Action::FinalHarvest {
                    window: AgeWindow::new(18, 40).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ),
            (
                Trigger::Age(19),
                Action::Regenerate {
                    method: RegenMethod::Plant,
                    within_d: 365,
                },
            ),
        ],
        RuleEditionId(SIM_EDITION_DEFAULT.into()),
        RegimeCurrency::Physical(PhysicalCurrency::Cubic),
        Digest32([32; 32]),
    )
    .unwrap()
}

struct Scenario {
    landbase: Landbase,
    world: WorldKind,
    meta: StandMeta,
    calendar: GrowthCalendar,
    roster: Vec<RealizationIdx>,
    validity: GrowthValidity,
    cards: CardSet,
    survival: SurvivalTable,
    editions: SimEditionTable,
    spec: RegimeSpec,
    legality: LegalityReceipt,
    rates: AnnualGrowthRates,
    horizon: u16,
}

impl Scenario {
    fn new(set: &RealizationSet, posterior: &R8Posterior, spec: RegimeSpec) -> Self {
        let bytes = include_bytes!("../../fforest-landbase/tests/golden/fmt_lb1/lb1_min.bin");
        let landbase = fforest_landbase::load(bytes, &posterior.receipt().cut.landbase).unwrap();
        let world = posterior.world().clone();
        let editions = SimEditionTable::load_builtin().unwrap();
        let legality = legality::check(&spec, &world, &editions).unwrap();
        let meta = StandMeta {
            stand: posterior.stand().clone(),
            at: posterior.receipt().cut.as_of,
            site: SiteDraw {
                site_index: ClaimRef {
                    id: ClaimId(Digest32([5; 32])),
                    assessment: None,
                },
                site_index_ft: Known::Is(70.0),
                slope_permille: 20,
                slope_cos_aspect_permille: 1000,
                slope_sin_aspect_permille: 0,
                eco_unit: Known::Is(EcoUnitCode("232F".into())),
                fvs_sn_eco_unit: Known::Is(FvsSnEcoUnit("232".into())),
            },
            dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
            history: TreatmentHistory::default(),
        };
        let validity = GrowthValidity {
            site_index: Interval::new(60.0, 80.0).unwrap(),
            age_y: Interval::new(0.0, 50.0).unwrap(),
            dbh_in_max: 30.0,
            ba_ft2_ac: Interval::new(0.0, 400.0).unwrap(),
            sdi_max: 1000.0,
            release: ReleaseSupport::new(vec![(0, 0)], Digest32([33; 32])).unwrap(),
            regimes: RegimeClassSet(BTreeSet::from(["pine".into()])),
            climate: ClimateClassSet(BTreeSet::from(["gulf-south".into()])),
            support: SupportRef(Digest32([34; 32])),
        };
        let survival = SurvivalTable::new(
            PlantingEvidence {
                source: Digest32([35; 32]),
                class: EvidenceClass::Assumed,
            },
            vec![],
            vec![SurvivalRow {
                group: "131".into(),
                site_prep: "None".into(),
                stock: None,
                first_year_survival: 0.9,
                stock_dbh_in: 0.5,
                stock_ht_ft: 3.0,
                stock_cr_pct: 75,
            }],
        )
        .unwrap();
        Self {
            landbase,
            world,
            meta,
            calendar: GrowthCalendar::new(
                DayOfYear::new(1, 2).unwrap(),
                RegionId::new("gulf-south-utc").unwrap(),
            )
            .unwrap(),
            roster: set.draws().iter().map(|d| d.r).collect(),
            validity,
            cards: CardSet::new(vec![]).unwrap(),
            survival,
            editions,
            spec,
            legality,
            rates: AnnualGrowthRates {
                dds_in2_5y: 0.0,
                bark_ratio: 0.9,
                height_increment_ft_5y: 0.0,
                mortality_probability_5y: 0.0,
            },
            horizon: 1,
        }
    }

    fn context(&self) -> CompileContext<'_, Landbase> {
        CompileContext {
            world: self.world.clone(),
            landbase_id: self.landbase.landbase_id(),
            landbase: &self.landbase,
            calendar: self.calendar.clone(),
            start_year: 2027,
            horizon_years: self.horizon,
            realizations: &self.roster,
            active_member: MemberId::new("growth").unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &self.validity,
            growth_rates: self.rates,
            editions: &self.editions,
            cards: &self.cards,
            survival: &self.survival,
        }
    }

    fn request(&self) -> PosteriorRegimeRequest<'_> {
        PosteriorRegimeRequest {
            spec: &self.spec,
            legality: &self.legality,
            meta: &self.meta,
            class_key: "pine",
            climate_class: "gulf-south",
            observations: &[],
            thinning_endogenous_release: None,
        }
    }

    fn run(
        &self,
        ctl: &KernelCtl<'_>,
        set: &RealizationSet,
        posterior: &R8Posterior,
    ) -> Result<PosteriorRegimeProjection, KernelStop> {
        project_posterior_regime(ctl, set, posterior, &self.request(), &self.context())
    }
}

#[test]
fn unchanged_paths_preserve_all_worlds_particles_weights_and_marginal_inventory() {
    let (mut ctl, set, posterior) = fixture::fixture();
    let inventory = posterior_inventory(&ctl, &set, &posterior).unwrap();
    ctl.determinism = DeterminismClass::DeterministicPerIsa;
    let scenario = Scenario::new(&set, &posterior, hold());
    let result = scenario.run(&ctl, &set, &posterior).unwrap();
    assert_eq!(result.belief, inventory.belief);
    assert_eq!(result.projection, inventory.projection);
    assert_eq!(result.pooled.terminal, inventory.pooled);
    assert_eq!(result.draws.len(), 64);
    let mut ids = BTreeSet::new();
    for (i, draw) in result.draws.iter().enumerate() {
        assert_eq!(draw.realization, RealizationIdx(5 + 2 * i as u32));
        assert_eq!(draw.particles.len(), 8);
        for (j, path) in draw.particles.iter().enumerate() {
            assert_eq!(path.particle, j as u8);
            assert_eq!(path.column.r, draw.realization);
            assert_eq!(path.column.terminal_slab.keys()[0].particle, j as u8);
            assert_eq!(
                path.column.terminal_slab.keys()[0].realization,
                draw.realization.0
            );
            assert_eq!(path.weight, posterior.draws()[i].weights_after[j]);
            assert_eq!(
                path.quantities.terminal,
                inventory.draws[i].particles[j].stock
            );
            assert_eq!(path.quantities.removed_ft3_ac, 0.0);
            near(
                path.quantities.production_ft3_ac,
                path.quantities.terminal.volume_ft3_ac,
            );
            assert!(ids.insert(path.column.column_ref));
        }
        assert_eq!(draw.particles[7].weight, 0.0);
        near(
            draw.mean.terminal.trees_per_acre,
            if i.is_multiple_of(2) { 40. } else { 50. },
        );
    }
    assert_eq!(result.charged_stand_years, 64 * 8);
    let total = result.pooled.production_ft3_ac;
    let products = result.pooled.production_by_product_ft3_ac;
    near(products.iter().map(|p| p.mean).sum(), total.mean);
    assert!(products[0].p95 + products[1].p95 > total.p95);
    assert_eq!(result, scenario.run(&ctl, &set, &posterior).unwrap());
}

#[test]
fn growth_uses_each_real_opening_and_harvest_is_counted_once_on_every_path() {
    let (mut ctl, set, posterior) = fixture::fixture();
    ctl.determinism = DeterminismClass::DeterministicPerIsa;
    let mut scenario = Scenario::new(&set, &posterior, hold());
    scenario.rates = AnnualGrowthRates::default();
    let grown = scenario.run(&ctl, &set, &posterior).unwrap();
    scenario.spec = harvest();
    scenario.legality =
        legality::check(&scenario.spec, &scenario.world, &scenario.editions).unwrap();
    let cut = scenario.run(&ctl, &set, &posterior).unwrap();
    for (g, c) in grown.draws.iter().zip(&cut.draws) {
        for (gp, cp) in g.particles.iter().zip(&c.particles) {
            assert!(gp.column.step_witnesses[0].accretion.0.iter().sum::<f64>() > 0.0);
            assert!(gp.column.step_witnesses[0].mortality.0.iter().sum::<f64>() > 0.0);
            assert_eq!(cp.column.committed_harvests.len(), 1);
            assert_eq!(cp.quantities.terminal.volume_ft3_ac, 0.0);
            near(
                cp.quantities.removed_ft3_ac,
                gp.quantities.terminal.volume_ft3_ac,
            );
            near(
                cp.quantities.production_ft3_ac,
                cp.quantities.removed_ft3_ac,
            );
            assert_eq!(cp.weight, gp.weight);
        }
    }
    assert_eq!(cut.pooled.terminal.volume_ft3_ac.mean, 0.0);
    near(
        cut.pooled.production_ft3_ac.mean,
        grown.pooled.production_ft3_ac.mean,
    );
    assert_ne!(
        grown.draws[0].particles[0].quantities.production_ft3_ac,
        grown.draws[1].particles[0].quantities.production_ft3_ac
    );
}

fn refused(error: KernelStop, code: RefusalCode) {
    assert!(matches!(error, KernelStop::Refused(r) if r.code() == code));
}

#[test]
fn future_observation_and_stronger_determinism_are_refused() {
    let (mut ctl, set, posterior) = fixture::fixture();
    let scenario = Scenario::new(&set, &posterior, hold());
    for guarantee in [DeterminismClass::Exact, DeterminismClass::BitwisePortable] {
        ctl.determinism = guarantee;
        refused(scenario.run(&ctl, &set, &posterior).unwrap_err(), REF_218);
    }
    ctl.determinism = DeterminismClass::DeterministicPerIsa;
    ctl.now = ctl.now.checked_sub_micros(1).unwrap();
    refused(scenario.run(&ctl, &set, &posterior).unwrap_err(), REF_108);
    ctl.now = posterior.receipt().cut.as_of;
    let mut ctx = scenario.context();
    ctx.world = WorldKind::Real {
        tenant: fforest_core::ids::TenantId::new("another-world").unwrap(),
    };
    refused(
        project_posterior_regime(&ctl, &set, &posterior, &scenario.request(), &ctx).unwrap_err(),
        REF_146,
    );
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
fn budget_and_cancellation_withhold_the_entire_projection_without_mutating_posterior() {
    let (mut ctl, set, posterior) = fixture::fixture();
    ctl.determinism = DeterminismClass::DeterministicPerIsa;
    let before = posterior.clone();
    let scenario = Scenario::new(&set, &posterior, hold());
    let count = StopAt {
        count: Cell::new(0),
        stop: usize::MAX,
    };
    let full = scenario
        .run(
            &KernelCtl {
                cancel: &count,
                ..ctl
            },
            &set,
            &posterior,
        )
        .unwrap();
    assert_eq!(posterior, before);
    let stop = StopAt {
        count: Cell::new(0),
        stop: count.count.get(),
    };
    assert!(matches!(
        scenario.run(
            &KernelCtl {
                cancel: &stop,
                ..ctl
            },
            &set,
            &posterior
        ),
        Err(KernelStop::Cancelled { .. })
    ));
    ctl.budget.stand_years = full.charged_stand_years - 1;
    assert!(matches!(
        scenario.run(&ctl, &set, &posterior),
        Err(KernelStop::BudgetExhausted { .. })
    ));
    ctl.budget.stand_years = full.charged_stand_years;
    ctl.budget.solver_iters = full.charged_solver_iters - 1;
    assert!(matches!(
        scenario.run(&ctl, &set, &posterior),
        Err(KernelStop::BudgetExhausted { .. })
    ));
    ctl.budget.solver_iters = full.charged_solver_iters;
    assert_eq!(scenario.run(&ctl, &set, &posterior).unwrap(), full);
    assert_eq!(posterior, before);
}

#[test]
fn supplied_context_requires_complete_original_identity_and_physical_scope() {
    let (mut ctl, set, posterior) = fixture::fixture();
    ctl.determinism = DeterminismClass::DeterministicPerIsa;
    let scenario = Scenario::new(&set, &posterior, hold());
    let run = |ctx: &CompileContext<'_, Landbase>| {
        project_posterior_regime(&ctl, &set, &posterior, &scenario.request(), ctx).unwrap_err()
    };
    let mut ctx = scenario.context();
    ctx.realizations = &scenario.roster[..32];
    refused(run(&ctx), REF_703);
    let reversed: Vec<_> = scenario.roster.iter().copied().rev().collect();
    ctx.realizations = &reversed;
    refused(run(&ctx), REF_703);
    ctx = scenario.context();
    ctx.landbase_id = LandbaseId(Digest32([99; 32]));
    refused(run(&ctx), REF_218);
    ctx = scenario.context();
    ctx.active_member = MemberId::new("unselected-growth").unwrap();
    refused(run(&ctx), REF_218);
    ctx = scenario.context();
    ctx.horizon_years = 0;
    refused(run(&ctx), REF_218);
    ctx = scenario.context();
    ctx.growth_rates.dds_in2_5y = f32::NAN;
    refused(run(&ctx), REF_218);
    ctx = scenario.context();
    ctx.realizations = &scenario.roster[..32];
    refused(
        project_posterior_regime(&ctl, &set.prefix(32), &posterior, &scenario.request(), &ctx)
            .unwrap_err(),
        REF_703,
    );
    let mut meta = scenario.meta.clone();
    meta.at = meta.at.checked_sub_micros(1).unwrap();
    let mut request = scenario.request();
    request.meta = &meta;
    refused(
        project_posterior_regime(&ctl, &set, &posterior, &request, &scenario.context())
            .unwrap_err(),
        REF_218,
    );
    let mut spec = scenario.spec.clone();
    spec.currency = RegimeCurrency::Physical(PhysicalCurrency::GreenTons);
    request = scenario.request();
    request.spec = &spec;
    refused(
        project_posterior_regime(&ctl, &set, &posterior, &request, &scenario.context())
            .unwrap_err(),
        REF_218,
    );
}

mod pricing {
    use super::*;
    use fforest_core::canonical::{Canonical, Value};
    use fforest_core::units::ProductClass::{ChipNSaw, Sawlog};
    use fforest_market::value::stand_cash::{
        AnnualCarry, MappedQuote, StockTerms, compare_posterior, posterior_price_bands,
    };

    fn pair() -> (
        PosteriorRegimeProjection,
        PosteriorRegimeProjection,
        StockTerms,
    ) {
        let (mut ctl, set, posterior) = fixture::fixture();
        ctl.determinism = DeterminismClass::DeterministicPerIsa;
        let project = |spec| {
            Scenario::new(&set, &posterior, spec)
                .run(&ctl, &set, &posterior)
                .unwrap()
        };
        (
            project(harvest()),
            project(hold()),
            StockTerms {
                cents_per_ccf: vec![(Sawlog, 6500), (ChipNSaw, 2800)],
                closing_cents_per_ccf: vec![(Sawlog, 6100), (ChipNSaw, 3300)],
                thin_cents_per_acre: 0,
                plant_cents_per_tree: 0,
                obligation_cents_per_acre: 0,
                non_timber_cents_per_acre: 0,
                carry: AnnualCarry::Excluded,
                rate_bps: 0,
            },
        )
    }

    fn int(v: &Value, key: &str) -> i128 {
        let field = v.get(key).unwrap();
        if key.ends_with("_cents") {
            i128::from_value(field).unwrap()
        } else {
            field.as_int().unwrap()
        }
    }

    #[test]
    fn compare_matched_paths_before_reducing_the_signed_difference() {
        let (cut, hold, mut terms) = pair();
        let result = compare_posterior(&cut, &hold, &terms).unwrap();
        let paths = result
            .get("positive_mass_pairs")
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(paths.len(), 64 * 7);
        let likelihood = (-0.5 * (0.125_f64 / 0.15).powi(2)).exp();
        let saw = 4.0 / (4.0 + 3.0 * likelihood);
        let mut expected_mean = 0.0;
        for (i, path) in paths.iter().enumerate() {
            let (draw, j) = (i / 7, i % 7);
            assert_eq!(int(path, "r"), 5 + 2 * draw as i128);
            assert_eq!(int(path, "particle"), j as i128);
            let (dbh, sale, stock, probability) = if j < 3 {
                (11.875, 2800., 3300., (1.0 - saw) / 3.0)
            } else {
                (12., 6500., 6100., saw / 4.0)
            };
            let factor = if draw.is_multiple_of(2) {
                60. * 40.
            } else {
                80. * 50.
            };
            let volume = std::f64::consts::PI / 576. * dbh * dbh * 0.42 * factor;
            let cents = |price: f64| (volume * price / 100.).round_ties_even() as i128;
            assert_eq!(int(path.get("a").unwrap(), "pv_cents"), cents(sale));
            assert_eq!(int(path.get("b").unwrap(), "pv_cents"), cents(stock));
            assert_eq!(int(path, "a_minus_b_cents"), cents(sale) - cents(stock));
            expected_mean += probability * (cents(sale) - cents(stock)) as f64 / 64.;
        }
        let diff = result.get("a_minus_b").unwrap();
        assert_eq!(
            int(diff, "mean_cents"),
            expected_mean.round_ties_even() as i128
        );
        assert!(int(diff, "p05_cents") < 0 && int(diff, "p95_cents") > 0);
        assert_eq!(
            int(&result, "a_higher_ppm"),
            (saw * 1e6).round_ties_even() as i128
        );
        assert_eq!(int(&result, "equal_ppm"), 0);
        let reversed = compare_posterior(&hold, &cut, &terms).unwrap();
        assert_eq!(result.get("a"), reversed.get("b"));
        assert_eq!(result.get("b"), reversed.get("a"));
        assert_eq!(int(&result, "a_higher_ppm"), int(&reversed, "b_higher_ppm"));
        assert_eq!(
            int(diff, "mean_cents"),
            -int(reversed.get("a_minus_b").unwrap(), "mean_cents")
        );
        terms.closing_cents_per_ccf = terms.cents_per_ccf.clone();
        let tie = compare_posterior(&cut, &hold, &terms).unwrap();
        assert_eq!(int(&tie, "equal_ppm"), 1_000_000);
        assert_eq!(int(tie.get("a_minus_b").unwrap(), "mean_cents"), 0);
    }

    #[test]
    fn posterior_range_matches_each_settled_quote_and_reversed_order() {
        let (a, b, mut prices) = pair();
        prices.rate_bps = 500;
        prices.closing_cents_per_ccf = prices.cents_per_ccf.clone();
        let check = |a, b, quote| {
            let (base, rows) = posterior_price_bands(a, b, &prices, quote, 6498, 6502).unwrap();
            assert_eq!(base, compare_posterior(a, b, &prices).unwrap());
            assert_eq!(rows.len(), 3);
            let mut next = 6498;
            for row in rows {
                let lo = u64::from_value(row.get("low_cents_per_ccf").unwrap()).unwrap();
                let hi = u64::from_value(row.get("high_cents_per_ccf").unwrap()).unwrap();
                assert_eq!(lo, next);
                assert!(lo <= hi);
                for price in lo..=hi {
                    let mut trial = prices.clone();
                    match quote {
                        MappedQuote::Removal(_) => trial.cents_per_ccf[0].1 = price,
                        MappedQuote::Closing(_) => trial.closing_cents_per_ccf[0].1 = price,
                        MappedQuote::Shared(_) => unreachable!(),
                    }
                    let direct = compare_posterior(a, b, &trial).unwrap();
                    let mean = int(direct.get("a_minus_b").unwrap(), "mean_cents");
                    let winner = match mean.cmp(&0) {
                        std::cmp::Ordering::Greater => "a",
                        std::cmp::Ordering::Less => "b",
                        std::cmp::Ordering::Equal => "equal",
                    };
                    assert_eq!(row.get("higher_mean_pv"), Some(&Value::str(winner)));
                    for (p, key) in [(lo, "at_low"), (hi, "at_high")] {
                        if price == p {
                            let at = row.get(key).unwrap();
                            assert_eq!(
                                at.get("mean_a_minus_b_cents_per_acre"),
                                Some(&mean.to_value())
                            );
                            for key in ["a_higher_ppm", "equal_ppm", "b_higher_ppm"] {
                                assert_eq!(at.get(key), direct.get(key));
                            }
                        }
                    }
                }
                next = hi + 1;
            }
            assert_eq!(next, 6503);
        };
        check(&a, &b, MappedQuote::Removal(Sawlog));
        check(&b, &a, MappedQuote::Closing(Sawlog));
        // Changing both schedules pays the same price at the same date.
        let shared = MappedQuote::Shared(Sawlog);
        let (_, rows) = posterior_price_bands(&a, &b, &prices, shared, 6498, 6502).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("higher_mean_pv"), Some(&Value::str("equal")));
        assert_eq!(int(rows[0].get("at_low").unwrap(), "equal_ppm"), 1_000_000);
    }

    #[test]
    fn posterior_range_respects_a_subnormal_atom_even_when_every_display_rounds_to_a_tie() {
        let (mut a, mut b, mut prices) = pair();
        prices.closing_cents_per_ccf = prices.cents_per_ccf.clone();
        for arm in [&mut a, &mut b] {
            for draw in &mut arm.draws {
                for (i, p) in draw.particles.iter_mut().enumerate() {
                    p.weight = match i {
                        0 => 1.0,
                        3 => f64::from_bits(1),
                        _ => 0.0,
                    };
                }
            }
        }
        let quote = MappedQuote::Removal(Sawlog);
        for (left, right, winner) in [(&a, &b, "a"), (&b, &a, "b")] {
            let (_, rows) = posterior_price_bands(left, right, &prices, quote, 6501, 6501).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].get("higher_mean_pv"), Some(&Value::str(winner)));
            let end = rows[0].get("at_high").unwrap();
            assert_eq!(
                end.get("mean_a_minus_b_cents_per_acre"),
                Some(&0_i128.to_value())
            );
            assert_eq!(int(end, "equal_ppm"), 1_000_000);
        }
    }

    #[test]
    fn posterior_range_and_fixed_comparison_reject_stale_column_evidence() {
        let (a, mut b, terms) = pair();
        let reject = |b: &PosteriorRegimeProjection| {
            assert_eq!(
                compare_posterior(&a, b, &terms).unwrap_err().code(),
                REF_703
            );
            let quote = MappedQuote::Removal(Sawlog);
            assert_eq!(
                posterior_price_bands(&a, b, &terms, quote, 6000, 6500)
                    .unwrap_err()
                    .code(),
                REF_703
            );
        };
        let original = b.draws[0].particles[0].column.clone();
        b.draws[0].particles[0].column.step_witnesses[0].opening.0[1] += 1.;
        reject(&b);
        b.draws[0].particles[0].column = original.clone();
        b.draws[0].particles[0].column.cash.clear();
        reject(&b);
        b.draws[0].particles[0].column = original.clone();
        b.draws[0].particles[0].column.terminal_slab =
            a.draws[0].particles[0].column.terminal_slab.clone();
        reject(&b);
        b.draws[0].particles[0].column = original;
        b.draws[0].particles[0]
            .column
            .terminal_meta
            .site
            .slope_permille += 1;
        reject(&b);
    }

    #[test]
    fn posterior_range_refuses_missing_quotes_mismatched_paths_and_unresolved_ties() {
        use fforest_core::refusal::{REF_110, REF_242};
        use fforest_core::units::ProductClass::Pelletwood;
        let (a, mut b, mut prices) = pair();
        prices.closing_cents_per_ccf = prices.cents_per_ccf.clone();
        let shared = MappedQuote::Shared(Sawlog);
        // Both sides move. Equal endpoints alone cannot prove the interior.
        assert_eq!(
            posterior_price_bands(&a, &b, &prices, shared, 0, 256)
                .unwrap_err()
                .code(),
            REF_242
        );
        assert_eq!(
            posterior_price_bands(&a, &b, &prices, shared, 1, 0)
                .unwrap_err()
                .code(),
            REF_110
        );
        let missing = MappedQuote::Closing(Pelletwood);
        assert_eq!(
            posterior_price_bands(&a, &b, &prices, missing, 0, 1)
                .unwrap_err()
                .code(),
            REF_110
        );
        let old = prices.closing_cents_per_ccf.remove(0);
        assert!(
            posterior_price_bands(&a, &b, &prices, shared, 0, 1)
                .unwrap_err()
                .to_string()
                .contains("missing closing stock quote")
        );
        prices.closing_cents_per_ccf.push(old);
        b.draws[63].particles[1].weight = 0.;
        assert_eq!(
            posterior_price_bands(&a, &b, &prices, shared, 0, 1)
                .unwrap_err()
                .code(),
            REF_703
        );
    }

    #[test]
    fn an_opening_check_matches_before_treatment_and_reverses_with_the_arms() {
        use fforest_market::value::stand_cash::VolumeCheck;
        let (a, mut b, terms) = pair();
        let check = VolumeCheck {
            product: Sawlog,
            min_ft3_ac: 1,
            sensitivity_ppm: 850_000,
            specificity_ppm: 900_000,
            cost_cents_per_acre: 100,
        };
        let forward = check.compare(&a, &b, &terms).unwrap();
        let reverse = check.compare(&b, &a, &terms).unwrap();
        let f = forward.get("volume_check").unwrap();
        let r = reverse.get("volume_check").unwrap();
        for key in [
            "gross_cents",
            "net_cents",
            "perfect_information_cents",
            "net_sign",
        ] {
            assert_eq!(f.get(key).unwrap(), r.get(key).unwrap());
        }
        assert_eq!(f.get("loss_if_a_cents"), r.get("loss_if_b_cents"));
        assert_eq!(
            f.get("positive").unwrap().get("choice"),
            Some(&Value::str("a"))
        );
        assert_eq!(
            r.get("positive").unwrap().get("choice"),
            Some(&Value::str("b"))
        );
        assert!(int(f, "gross_cents") > 100);
        assert!(int(f, "gross_cents") < int(f, "perfect_information_cents"));
        for invalid in [
            VolumeCheck {
                min_ft3_ac: 0,
                ..check
            },
            VolumeCheck {
                sensitivity_ppm: 1_000_001,
                ..check
            },
            VolumeCheck {
                specificity_ppm: 1_000_001,
                ..check
            },
        ] {
            assert_eq!(invalid.compare(&a, &b, &terms).unwrap_err().code(), REF_218);
        }
        b.draws[0].particles[0].column.step_witnesses[0].opening.0[1] += 1.;
        assert_eq!(check.compare(&a, &b, &terms).unwrap_err().code(), REF_703);
        b.draws[0].particles[0].column.step_witnesses.clear();
        assert_eq!(check.compare(&a, &b, &terms).unwrap_err().code(), REF_703);
    }

    #[test]
    fn refuse_incomplete_or_divergent_pairs_without_reweighting_the_survivors() {
        let (mut a, mut b, mut terms) = pair();
        assert_eq!(
            compare_posterior(&a, &a, &terms).unwrap_err().code(),
            REF_703
        );
        let mismatched = |b: &PosteriorRegimeProjection| {
            assert_eq!(
                compare_posterior(&a, b, &terms).unwrap_err().code(),
                REF_703
            );
        };
        b.draws.swap(0, 1);
        mismatched(&b);
        b.draws.swap(0, 1);
        b.draws[0].particles.swap(0, 1);
        mismatched(&b);
        b.draws[0].particles.swap(0, 1);
        let removed = b.draws[0].particles.pop().unwrap();
        mismatched(&b);
        b.draws[0].particles.push(removed);
        let w = b.draws[0].particles[0].weight;
        b.draws[0].particles[0].weight = 0.;
        mismatched(&b);
        a.draws[0].particles[0].weight = 0.;
        assert_eq!(
            compare_posterior(&a, &b, &terms).unwrap_err().code(),
            REF_218
        );
        a.draws[0].particles[0].weight = w;
        b.draws[0].particles[0].weight = w;
        terms.cents_per_ccf.pop();
        assert!(
            compare_posterior(&a, &b, &terms)
                .unwrap_err()
                .to_string()
                .contains("missing stumpage quote")
        );
        terms.cents_per_ccf.push((ChipNSaw, 2800));
        terms.closing_cents_per_ccf.pop();
        assert!(
            compare_posterior(&a, &b, &terms)
                .unwrap_err()
                .to_string()
                .contains("missing closing stock quote")
        );
        terms.closing_cents_per_ccf.push((ChipNSaw, u64::MAX));
        assert!(
            compare_posterior(&a, &b, &terms)
                .unwrap_err()
                .to_string()
                .contains("overflow")
        );
        b.projection = Digest32([128; 32]);
        assert_eq!(
            compare_posterior(&a, &b, &terms).unwrap_err().code(),
            REF_703
        );
    }
}
