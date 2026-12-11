//! §15.8 `GATE-REG-SEARCH-01` legal-first paired regime search gate (`BD-183`, `ADR-REG-07`,
//! `ADR-REG-06`, `B3D-WP-05a-49`, `B3D-WP-05b-24`).
//!
//! Exercises `fforest-market::regime::search` (K2) together with `fforest-market::value` (K4) for
//! the §15.1 exact known answer (`T* = 28` by `$1.66/ac`), the 200-repeat × 256-spec null
//! simulation under `B3D-WP-05a-49` seed domain `"GATE-REG-SEARCH-01/20261128"`, the `-$100/ac`
//! holdout plant invariance check, `98,816` spec-draw prefix reuse, and `FFOREST-REF-143`/`139`
//! refusals.
//!
//! Note on remaining external dependencies of `BD-183`:
//! - `search01_runs_as_async_job` and `e2e/regime_search.sh` await CLI `forest regime search` and
//!   `fforest job status|result` dispatch in `BD-186`.

use fforest_claim::EvidenceClass;
use fforest_core::data_contract::SpeciesCode;
use fforest_core::ids::{
    Digest32, EvaluatorId, EvidenceRef, FamilyDigest, HostId, MemberId, MethodEditionId,
    RealizationSpaceId, RegimeId, RoundingSiteId, SourceId, SupportRef, TruthCommitment, WorldId,
    WorldKind,
};
use fforest_core::lift::det;
use fforest_core::money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget};
use fforest_core::money::{
    Compounding, DayCount, FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook,
    PriceLevel, RateClaim, RateSource, Rounding, RoundingRule, TaxBasis,
};
use fforest_core::rand::{self, PhiloxKey};
use fforest_core::refusal::{REF_139, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{
    BasisSet, ExactQty, Interval, Known, MeasUnit, MeasurandId, QuantityKind, Ratio, RuleEditionId,
    UnitRegistry,
};
use fforest_growth::cards::{CardSet, StandFacts, StandMetrics};
use fforest_growth::state::StockClass;
use fforest_market::regime::{
    Action, AgeWindow, FULL_GRAMMAR_SPEC_DRAWS, GATE_REG_SEARCH_01_SEED_DOMAIN, HOLDOUT_DRAWS,
    MAX_FINALISTS, RegenMethod, RegimeCurrency, RegimeGrammar, RegimeSearchConfig,
    RegimeSearchReport, RegimeSpec, SIM_EDITION_DEFAULT, SIM_EDITION_MANDATORY_SALVAGE,
    SearchAdvantageEvaluator, SimEditionTable, StandTreatmentContext, ThinKind, ThinTarget,
    Trigger, WastePolicy, derive_dgp_stream_key, derive_holdout_seed_root, draw_standard_normal,
    expand_grammar, round_wide_frac_cents_half_even, run_regime_search,
};
use fforest_market::value::{
    Carry, CashBasis, CashDenominator, LevValue, RotationCash, RotationSchedule, ValuationEvidence,
    land_expectation_value,
};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const DGP_KERNEL_WORD: u32 = 0x5245_4753; // "REGS"

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32::derive("gate-reg-search-01", b"sim-world")),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32::derive("gate-reg-search-01", b"family")),
            Digest32::derive("gate-reg-search-01", b"truth"),
            Vec::new(),
            HostId::new("sim-search01").unwrap(),
        )
        .unwrap(),
    }
}

fn rotation_spec_default(tpa: u16, harvest_age: u16, window_min: u16, window_max: u16) -> RegimeSpec {
    RegimeSpec::new(
        vec![
            (
                Trigger::Age(0),
                Action::Plant {
                    species: SpeciesCode(131),
                    tpa,
                    stock: StockClass::BareRootCmc,
                },
            ),
            (
                Trigger::Age(18),
                Action::Defer {
                    until: Trigger::Age(20),
                },
            ),
            (
                Trigger::Age(harvest_age),
                Action::FinalHarvest {
                    window: AgeWindow::new(window_min, window_max).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ),
            (
                Trigger::Age(harvest_age + 1),
                Action::Regenerate {
                    method: RegenMethod::Plant,
                    within_d: 365,
                },
            ),
        ],
        RuleEditionId(SIM_EDITION_DEFAULT.into()),
        RegimeCurrency::Evaluated {
            evaluator: EvaluatorId(Digest32::derive("gate-reg-search-01", b"value-lev-evaluator")),
        },
        Digest32::derive("gate-reg-search-01", b"continuation-default"),
    )
    .unwrap()
}

fn harvest_age_of(spec: &RegimeSpec) -> u16 {
    spec.steps
        .iter()
        .find_map(|(tr, ac)| match (tr, ac) {
            (Trigger::Age(age), Action::FinalHarvest { .. }) => Some(*age),
            _ => None,
        })
        .expect("spec carries Age(T) FinalHarvest")
}

/// Build the §15.1 unthinned KA grammar over `T = 16..=40` (25 legal specs under
/// `SIM_EDITION_MANDATORY_SALVAGE`, whose `min_harvest_age_y = 10`, `max_rotation_age_y = 80`,
/// and `regen_required_within_d = 730`).
fn ka_unthinned_grammar() -> RegimeGrammar {
    let base = RegimeSpec::new(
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
                Trigger::Age(28),
                Action::FinalHarvest {
                    window: AgeWindow::new(16, 40).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ),
            (
                Trigger::Age(41),
                Action::Regenerate {
                    method: RegenMethod::Plant,
                    within_d: 365,
                },
            ),
        ],
        RuleEditionId(SIM_EDITION_MANDATORY_SALVAGE.into()),
        RegimeCurrency::Evaluated {
            evaluator: EvaluatorId(Digest32::derive("gate-reg-search-01", b"value-lev-evaluator")),
        },
        Digest32::derive("gate-reg-search-01", b"continuation-ka"),
    )
    .unwrap();
    let harvest_choices: Vec<Option<(Trigger, Action)>> = (16..=40u16)
        .map(|t| {
            Some((
                Trigger::Age(t),
                Action::FinalHarvest {
                    window: AgeWindow::new(16, 40).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ))
        })
        .collect();
    RegimeGrammar {
        incumbent: base.id,
        base,
        options: vec![(1, harvest_choices)],
    }
}

/// Build a 256-spec legal grammar (`16 × 16`) with every `Plant` action naming FIA SPCD `131`.
fn null_256_grammar() -> RegimeGrammar {
    let base = rotation_spec_default(500, 28, 18, 40);
    let plant_opts: Vec<Option<(Trigger, Action)>> = (0..16u16)
        .map(|k| {
            Some((
                Trigger::Age(0),
                Action::Plant {
                    species: SpeciesCode(131),
                    tpa: 400 + k * 20,
                    stock: StockClass::BareRootCmc,
                },
            ))
        })
        .collect();
    let harvest_opts: Vec<Option<(Trigger, Action)>> = (0..16u16)
        .map(|k| {
            Some((
                Trigger::Age(28),
                Action::FinalHarvest {
                    window: AgeWindow::new(18, 28 + k).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ))
        })
        .collect();
    RegimeGrammar {
        incumbent: base.id,
        base,
        options: vec![(0, plant_opts), (2, harvest_opts)],
    }
}

/// Build a 4,096-spec legal grammar (`64 × 64`) for `search01_spec_draw_count_98816`.
fn full_4096_grammar() -> RegimeGrammar {
    let base = rotation_spec_default(500, 28, 18, 60);
    let plant_opts: Vec<Option<(Trigger, Action)>> = (0..64u16)
        .map(|k| {
            Some((
                Trigger::Age(0),
                Action::Plant {
                    species: SpeciesCode(131),
                    tpa: 300 + k * 10,
                    stock: StockClass::BareRootCmc,
                },
            ))
        })
        .collect();
    let harvest_opts: Vec<Option<(Trigger, Action)>> = (0..64u16)
        .map(|k| {
            Some((
                Trigger::Age(28),
                Action::FinalHarvest {
                    window: AgeWindow::new(18 + (k / 16), 28 + (k % 16)).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ))
        })
        .collect();
    RegimeGrammar {
        incumbent: base.id,
        base,
        options: vec![(0, plant_opts), (2, harvest_opts)],
    }
}

struct ValuePricer {
    usd: FaUnitRef,
    units: FaUnitScales,
    bases: MoneyBasisBook,
    rate: RateClaim,
    evidence: ValuationEvidence,
    rounding: Rounding,
}

impl ValuePricer {
    fn new() -> Self {
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let units = FaUnitScales::from_rows([(usd.clone(), 2)]).unwrap();
        let mut bases = MoneyBasisBook::default();
        let basis = bases
            .intern(MoneyBasis {
                level: PriceLevel::Real {
                    base: ForestTime::EPOCH,
                    deflator: SourceId::new("search01-deflator").unwrap(),
                },
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let bases_set = BasisSet::new();
        let measurand = MeasurandId::new(
            QuantityKind::Area,
            MethodEditionId::new("search01-area-v1").unwrap(),
            bases_set.clone(),
        )
        .unwrap();
        let qty = UnitRegistry::embedded()
            .unwrap()
            .bind_exact(ExactQty::new(1, 0, MeasUnit(9)), bases_set)
            .unwrap();
        let per = CashDenominator::new(measurand, qty).unwrap();
        Self {
            usd,
            units,
            bases,
            rate: RateClaim {
                value: Ratio::new(1, 20).unwrap(),
                basis,
                valuation_at: ForestTime::EPOCH,
                compounding: Compounding::Annual,
                day_count: DayCount::Act365Fixed,
                source: RateSource::Assumed,
            },
            evidence: ValuationEvidence {
                cash_basis: CashBasis {
                    support: SupportRef(Digest32::derive("gate-reg-search-01", b"support")),
                    per: Some(per),
                },
                cash: EvidenceRef {
                    digest: Digest32::derive("gate-reg-search-01", b"ka1a"),
                },
                cash_class: EvidenceClass::Assumed,
                rate: EvidenceRef {
                    digest: Digest32::derive("gate-reg-search-01", b"5pct"),
                },
                rate_class: EvidenceClass::Assumed,
            },
            rounding: Rounding {
                site: RoundingSiteId::new("gate-reg-search-01.cents").unwrap(),
                rule: RoundingRule::HalfEven,
                scale: 2,
            },
        }
    }

    fn money_cents(&self, cents: i128) -> Money {
        Money::from_minor_units(
            cents,
            self.usd.clone(),
            self.rate.basis,
            &self.bases,
            &self.units,
        )
        .unwrap()
    }

    fn lev_unthinned(&self, years: u16, include_carry: bool) -> LevValue {
        let dt = i128::from(years) - 28;
        let gross = 2_150 + 125 * dt - 6 * dt * dt;
        let schedule = RotationSchedule {
            years,
            cash: vec![
                RotationCash {
                    year: 0,
                    amount: self.money_cents(-30_000),
                },
                RotationCash {
                    year: years,
                    amount: self.money_cents(gross * 100),
                },
            ],
            carry: if include_carry {
                Carry::Included {
                    annual: self.money_cents(3_500),
                }
            } else {
                Carry::Excluded
            },
        };
        land_expectation_value(
            &schedule,
            &self.rate,
            &self.bases,
            &self.units,
            &self.evidence,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
}

struct ExactValueSearchEvaluator<'a> {
    pricer: &'a ValuePricer,
    include_carry: bool,
    incumbent_lev: LevValue,
}

impl SearchAdvantageEvaluator for ExactValueSearchEvaluator<'_> {
    fn eval_race_draw(&mut self, spec: &RegimeSpec, _draw_idx: usize) -> Result<f64, Refusal> {
        let t = harvest_age_of(spec);
        let lev = self.pricer.lev_unthinned(t, self.include_carry);
        let diff = lev
            .value()
            .fraction()
            .sub(self.incumbent_lev.value().fraction(), &mut WorkBudget::default())
            .unwrap();
        // Exact millionth-dollar integer scale preserves strict rational ordering for T=16..=40.
        let micro = diff
            .mul(&WideFrac::integer(1_000_000), &mut WorkBudget::default())
            .unwrap()
            .round(RoundingRule::HalfEven, &mut WorkBudget::default())
            .unwrap();
        Ok((micro as f64) / 1_000_000.0)
    }

    fn eval_holdout_draw(&mut self, spec: &RegimeSpec, draw_idx: usize) -> Result<f64, Refusal> {
        self.eval_race_draw(spec, draw_idx)
    }
}

/// Paired i.i.d. `Normal(0, 50^2)` evaluator keyed by `B3D-WP-05a-49` `SeedRoot`.
struct NullNormalEvaluator {
    race_keys: BTreeMap<RegimeId, PhiloxKey>,
    holdout_keys: BTreeMap<RegimeId, PhiloxKey>,
    holdout_plant: Option<(RegimeId, f64)>,
}

impl NullNormalEvaluator {
    fn new(
        space: RealizationSpaceId,
        replicate: u32,
        specs: &[RegimeSpec],
        holdout_space: RealizationSpaceId,
        holdout_plant: Option<(RegimeId, f64)>,
    ) -> Self {
        let mut race_keys = BTreeMap::new();
        let mut holdout_keys = BTreeMap::new();
        for (idx, spec) in specs.iter().enumerate() {
            let rk = derive_dgp_stream_key(space, replicate, &format!("race_{idx:04}"), DGP_KERNEL_WORD)
                .unwrap();
            let hk = derive_dgp_stream_key(
                holdout_space,
                replicate,
                &format!("holdout_{idx:04}"),
                DGP_KERNEL_WORD,
            )
            .unwrap();
            race_keys.insert(spec.id, rk);
            holdout_keys.insert(spec.id, hk);
        }
        Self {
            race_keys,
            holdout_keys,
            holdout_plant,
        }
    }
}

impl SearchAdvantageEvaluator for NullNormalEvaluator {
    fn eval_race_draw(&mut self, spec: &RegimeSpec, draw_idx: usize) -> Result<f64, Refusal> {
        let key = self.race_keys.get(&spec.id).expect("race stream key");
        Ok(50.0 * draw_standard_normal(key, draw_idx as u64)?)
    }

    fn eval_holdout_draw(&mut self, spec: &RegimeSpec, draw_idx: usize) -> Result<f64, Refusal> {
        let key = self.holdout_keys.get(&spec.id).expect("holdout stream key");
        let base = 50.0 * draw_standard_normal(key, draw_idx as u64)?;
        if let Some((planted_id, delta)) = self.holdout_plant
            && planted_id == spec.id
        {
            return Ok(base + delta);
        }
        Ok(base)
    }
}

struct NullSimSummary {
    holdout_winner_means: Vec<f64>,
    race_winner_means: Vec<f64>,
    all_eight_retained_count: usize,
    mean_holdout: f64,
    se_holdout: f64,
    mean_race_bias: f64,
}

fn cached_null_simulation() -> &'static NullSimSummary {
    static SUMMARY: OnceLock<NullSimSummary> = OnceLock::new();
    SUMMARY.get_or_init(|| {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let grammar = null_256_grammar();
        let expanded = expand_grammar(&grammar).unwrap();
        assert_eq!(expanded.len(), 256);

        let (space_digest, _) = rand::seed_root(GATE_REG_SEARCH_01_SEED_DOMAIN, DGP_KERNEL_WORD);
        let holdout_digest = derive_holdout_seed_root(space_digest).unwrap();
        let race_space = RealizationSpaceId(space_digest);
        let holdout_space = RealizationSpaceId(holdout_digest);

        let mut holdout_winner_means = Vec::with_capacity(200);
        let mut race_winner_means = Vec::with_capacity(200);
        let mut all_eight_retained_count = 0usize;

        for rep in 0..200u32 {
            let mut eval =
                NullNormalEvaluator::new(race_space, rep, &expanded, holdout_space, None);
            let cfg = RegimeSearchConfig {
                editions: &editions,
                world: &world,
                cards: None,
                stand_ctx: None,
                seed_root: space_digest,
            };
            let out = run_regime_search(&grammar, &cfg, &mut eval, |_, _, _| Ok((None, None)))
                .unwrap();
            assert_eq!(out.report.legal, 256);
            assert_eq!(out.finalist_ids.len(), MAX_FINALISTS);
            assert_eq!(out.holm_pairs_tested, 28);
            holdout_winner_means.push(out.holdout_winner_mean.unwrap());
            race_winner_means.push(out.race_winner_mean.unwrap());
            if out.all_finalists_retained {
                all_eight_retained_count += 1;
            }
        }

        let n = holdout_winner_means.len() as f64;
        let mean_holdout = holdout_winner_means.iter().sum::<f64>() / n;
        let var_holdout = holdout_winner_means
            .iter()
            .map(|&x| (x - mean_holdout) * (x - mean_holdout))
            .sum::<f64>()
            / (n - 1.0);
        let se_holdout = det::sqrt(var_holdout / n);
        let mean_race_bias = race_winner_means.iter().sum::<f64>() / n;

        NullSimSummary {
            holdout_winner_means,
            race_winner_means,
            all_eight_retained_count,
            mean_holdout,
            se_holdout,
            mean_race_bias,
        }
    })
}

#[test]
fn search01_exact_tstar_28_by_1_66() {
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world();
    let pricer = ValuePricer::new();
    let grammar = ka_unthinned_grammar();
    assert_eq!(expand_grammar(&grammar).unwrap().len(), 25);

    for include_carry in [false, true] {
        let incumbent_lev = pricer.lev_unthinned(20, include_carry);
        let mut eval = ExactValueSearchEvaluator {
            pricer: &pricer,
            include_carry,
            incumbent_lev,
        };
        let cfg = RegimeSearchConfig {
            editions: &editions,
            world: &world,
            cards: None,
            stand_ctx: None,
            seed_root: Digest32::derive("gate-reg-search-01", b"ka-exact"),
        };
        let mut winner_age = 0u16;
        let out = run_regime_search(&grammar, &cfg, &mut eval, |winner_spec, race_m, hold_m| {
            winner_age = harvest_age_of(winner_spec);
            let gap_cents = ((race_m.0 - hold_m.0) * 100.0).round() as i128;
            Ok((None, Some(pricer.money_cents(gap_cents))))
        })
        .unwrap();

        assert_eq!(out.report.legal, 25, "all 25 T=16..=40 specs must be legal");
        assert!(out.report.illegal.is_empty());
        assert_eq!(winner_age, 28, "carry={include_carry} must pick T*=28");

        // Exact §20 rational margin LEV(28) - LEV(29) = $1.66/ac (1.6613...).
        let lev28 = pricer.lev_unthinned(28, include_carry);
        let lev29 = pricer.lev_unthinned(29, include_carry);
        let margin = lev28
            .value()
            .fraction()
            .sub(lev29.value().fraction(), &mut WorkBudget::default())
            .unwrap();
        assert_eq!(round_wide_frac_cents_half_even(&margin).unwrap(), 166);
        assert_eq!(
            pricer
                .rounding
                .scale,
            2
        );

        // Verify RegimeSearchReport canonical P-8 round-trip.
        let bytes = out.report.to_p8_bytes().unwrap();
        let decoded = RegimeSearchReport::from_p8_bytes(&bytes).unwrap();
        assert_eq!(decoded, out.report);
    }
}

#[test]
fn search01_null_holdout_mean_within_2_576se() {
    let sim = cached_null_simulation();
    assert_eq!(sim.holdout_winner_means.len(), 200);
    assert!(
        sim.mean_holdout.abs() <= 2.576 * sim.se_holdout,
        "mean_holdout={} exceeds 2.576*SE={}",
        sim.mean_holdout,
        2.576 * sim.se_holdout
    );
}

#[test]
fn search01_all_eight_retained_ge_180_of_200() {
    let sim = cached_null_simulation();
    assert!(
        sim.all_eight_retained_count >= 180,
        "retained all 8 finalists in only {}/200 runs (need >= 180)",
        sim.all_eight_retained_count
    );
}

#[test]
fn search01_race_bias_logged() {
    let sim = cached_null_simulation();
    assert_eq!(sim.race_winner_means.len(), 200);
    // Selection of max over 256 zero-mean Normal(0, 50^2/64) candidates creates strong positive
    // race bias (~+17 $/ac), logged strictly separately from the unbiased holdout mean (~0).
    assert!(
        sim.mean_race_bias > 10.0,
        "expected strong positive race bias > 10 $/ac, got {}",
        sim.mean_race_bias
    );
    assert!(sim.mean_race_bias > sim.mean_holdout + 10.0);
}

#[test]
fn search01_holdout_plant_changes_estimate_not_winner() {
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world();
    let grammar = null_256_grammar();
    let expanded = expand_grammar(&grammar).unwrap();

    let (space_digest, _) = rand::seed_root(GATE_REG_SEARCH_01_SEED_DOMAIN, DGP_KERNEL_WORD);
    let holdout_digest = derive_holdout_seed_root(space_digest).unwrap();
    let race_space = RealizationSpaceId(space_digest);
    let holdout_space = RealizationSpaceId(holdout_digest);

    let cfg = RegimeSearchConfig {
        editions: &editions,
        world: &world,
        cards: None,
        stand_ctx: None,
        seed_root: space_digest,
    };

    // Unplanted run (replicate 0).
    let mut eval_plain = NullNormalEvaluator::new(race_space, 0, &expanded, holdout_space, None);
    let plain =
        run_regime_search(&grammar, &cfg, &mut eval_plain, |_, _, _| Ok((None, None))).unwrap();
    let winner_plain = plain.frozen_winner_id.unwrap();
    let planted_finalist = plain.finalist_ids[1];
    let plain_finalist_est = plain
        .finalist_holdout_means
        .iter()
        .find(|(id, _)| *id == planted_finalist)
        .unwrap()
        .1;

    // Planted run: add -$100/ac ONLY to `planted_finalist` in holdout, reusing exact race draws.
    let mut eval_planted = NullNormalEvaluator::new(
        race_space,
        0,
        &expanded,
        holdout_space,
        Some((planted_finalist, -100.0)),
    );
    let planted =
        run_regime_search(&grammar, &cfg, &mut eval_planted, |_, _, _| Ok((None, None))).unwrap();

    // 1. Frozen winner id is bit-identical.
    assert_eq!(planted.frozen_winner_id.unwrap(), winner_plain);
    assert_eq!(planted.finalist_ids, plain.finalist_ids);
    // 2. Planted finalist's holdout estimate shifted by exact -$100/ac.
    let planted_finalist_est = planted
        .finalist_holdout_means
        .iter()
        .find(|(id, _)| *id == planted_finalist)
        .unwrap()
        .1;
    assert!(
        ((planted_finalist_est - plain_finalist_est) - (-100.0)).abs() < 1e-10,
        "expected -100.0 shift, got {}",
        planted_finalist_est - plain_finalist_est
    );
    // 3. Holm detects the -$100/ac drop and removes that finalist from near_ties.
    assert!(!planted.report.near_ties.contains(&planted_finalist));
}

#[test]
fn search01_grammar_plant_actions_name_species() {
    for (grammar, expected_count) in [(ka_unthinned_grammar(), 25), (null_256_grammar(), 256)] {
        let bytes = grammar.to_p8_bytes().unwrap();
        let decoded = RegimeGrammar::from_p8_bytes(&bytes).unwrap();
        assert_eq!(decoded, grammar);
        let specs = expand_grammar(&decoded).unwrap();
        assert_eq!(specs.len(), expected_count);
        for spec in &specs {
            let plant_count = spec
                .steps
                .iter()
                .filter(|(_, a)| matches!(a, Action::Plant { species, .. } if *species == SpeciesCode(131)))
                .count();
            assert_eq!(plant_count, 1, "every expanded spec must name Plant species 131");
        }
    }
}

#[test]
fn search01_uncarded_143_per_spec() {
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world();
    let base = RegimeSpec::new(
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
                Trigger::Age(15),
                Action::Thin {
                    kind: ThinKind::FromBelow,
                    target: ThinTarget::RemovalSharePermille(250),
                    window: AgeWindow::new(12, 18).unwrap(),
                },
            ),
            (
                Trigger::Age(18),
                Action::Defer {
                    until: Trigger::Age(20),
                },
            ),
            (
                Trigger::Age(28),
                Action::FinalHarvest {
                    window: AgeWindow::new(18, 40).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ),
            (
                Trigger::Age(29),
                Action::Regenerate {
                    method: RegenMethod::Plant,
                    within_d: 365,
                },
            ),
        ],
        RuleEditionId(SIM_EDITION_DEFAULT.into()),
        RegimeCurrency::Evaluated {
            evaluator: EvaluatorId(Digest32::derive("gate-reg-search-01", b"value-lev-evaluator")),
        },
        Digest32::derive("gate-reg-search-01", b"continuation-uncarded"),
    )
    .unwrap();

    // 3 plant TPA choices × 2 thin choices (None = no thin -> legal; Some(Thin) -> uncarded 143)
    // = 6 specs: 3 legal + 3 refused 143.
    let grammar = RegimeGrammar {
        incumbent: base.id,
        base,
        options: vec![
            (
                0,
                vec![
                    Some((
                        Trigger::Age(0),
                        Action::Plant {
                            species: SpeciesCode(131),
                            tpa: 450,
                            stock: StockClass::BareRootCmc,
                        },
                    )),
                    Some((
                        Trigger::Age(0),
                        Action::Plant {
                            species: SpeciesCode(131),
                            tpa: 500,
                            stock: StockClass::BareRootCmc,
                        },
                    )),
                    Some((
                        Trigger::Age(0),
                        Action::Plant {
                            species: SpeciesCode(131),
                            tpa: 550,
                            stock: StockClass::BareRootCmc,
                        },
                    )),
                ],
            ),
            (
                1,
                vec![
                    None,
                    Some((
                        Trigger::Age(15),
                        Action::Thin {
                            kind: ThinKind::FromBelow,
                            target: ThinTarget::RemovalSharePermille(250),
                            window: AgeWindow::new(12, 18).unwrap(),
                        },
                    )),
                ],
            ),
        ],
    };

    let empty_cards = CardSet::new(Vec::new()).unwrap();
    let stand_ctx = StandTreatmentContext::new(StandFacts {
        metrics: StandMetrics {
            site_index_ft: Known::Is(70.0),
            age_y: Some(15),
            max_dbh_in: 10.0,
            ba_ft2_ac: 110.0,
            sdi: 250.0,
            regime_class: "pine.si70.uncarded".into(),
            climate_class: "se.hum".into(),
        },
        removal: None,
        active_member: Some(MemberId::new("m-search01").unwrap()),
        supports_counterfactual_covariates: false,
        dose: None,
        planting_entries: Vec::new(),
        years_since_treatment: 0,
        prior_applications: Vec::new(),
    });

    struct ZeroEval;
    impl SearchAdvantageEvaluator for ZeroEval {
        fn eval_race_draw(&mut self, _: &RegimeSpec, _: usize) -> Result<f64, Refusal> {
            Ok(0.0)
        }
        fn eval_holdout_draw(&mut self, _: &RegimeSpec, _: usize) -> Result<f64, Refusal> {
            Ok(0.0)
        }
    }

    let cfg = RegimeSearchConfig {
        editions: &editions,
        world: &world,
        cards: Some(&empty_cards),
        stand_ctx: Some(&stand_ctx),
        seed_root: Digest32::derive("gate-reg-search-01", b"uncarded-143"),
    };
    let out = run_regime_search(&grammar, &cfg, &mut ZeroEval, |_, _, _| Ok((None, None))).unwrap();
    assert_eq!(out.expanded_specs, 6);
    assert_eq!(out.report.legal, 3);
    assert_eq!(out.report.illegal, vec![(143, 3)]);
}

#[test]
fn search01_4097_specs_139_exit2() {
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world();
    let base = rotation_spec_default(500, 28, 18, 40);
    // 17 × 241 = 4,097 > 4,096 -> FFOREST-REF-139 GrammarTooLarge (exit 2).
    let opts0: Vec<Option<(Trigger, Action)>> = (0..17u16)
        .map(|k| {
            Some((
                Trigger::Age(0),
                Action::Plant {
                    species: SpeciesCode(131),
                    tpa: 300 + k * 10,
                    stock: StockClass::BareRootCmc,
                },
            ))
        })
        .collect();
    let opts1: Vec<Option<(Trigger, Action)>> = (0..241u16)
        .map(|k| {
            Some((
                Trigger::Age(28),
                Action::FinalHarvest {
                    window: AgeWindow::new(18 + (k / 32), 28 + (k % 32)).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ))
        })
        .collect();
    let grammar = RegimeGrammar {
        incumbent: base.id,
        base,
        options: vec![(0, opts0), (2, opts1)],
    };
    struct UnusedEval;
    impl SearchAdvantageEvaluator for UnusedEval {
        fn eval_race_draw(&mut self, _: &RegimeSpec, _: usize) -> Result<f64, Refusal> {
            unreachable!()
        }
        fn eval_holdout_draw(&mut self, _: &RegimeSpec, _: usize) -> Result<f64, Refusal> {
            unreachable!()
        }
    }
    let cfg = RegimeSearchConfig {
        editions: &editions,
        world: &world,
        cards: None,
        stand_ctx: None,
        seed_root: Digest32::derive("gate-reg-search-01", b"4097"),
    };
    let err = run_regime_search(&grammar, &cfg, &mut UnusedEval, |_, _, _| Ok((None, None)))
        .unwrap_err();
    assert_eq!(err.code(), REF_139);
    assert_eq!(err.exit().0, 2);
}

#[test]
fn search01_spec_draw_count_98816() {
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world();
    let grammar = full_4096_grammar();

    struct CountingEval {
        race_calls: u64,
        holdout_calls: u64,
    }
    impl SearchAdvantageEvaluator for CountingEval {
        fn eval_race_draw(&mut self, spec: &RegimeSpec, draw_idx: usize) -> Result<f64, Refusal> {
            self.race_calls += 1;
            Ok(f64::from(spec.id.0.0[0]) + (draw_idx as f64) * 0.001)
        }
        fn eval_holdout_draw(&mut self, spec: &RegimeSpec, draw_idx: usize) -> Result<f64, Refusal> {
            self.holdout_calls += 1;
            Ok(f64::from(spec.id.0.0[0]) + (draw_idx as f64) * 0.001)
        }
    }

    let mut eval = CountingEval {
        race_calls: 0,
        holdout_calls: 0,
    };
    let cfg = RegimeSearchConfig {
        editions: &editions,
        world: &world,
        cards: None,
        stand_ctx: None,
        seed_root: Digest32::derive("gate-reg-search-01", b"count-98816"),
    };
    let out = run_regime_search(&grammar, &cfg, &mut eval, |_, _, _| Ok((None, None))).unwrap();
    assert_eq!(out.expanded_specs, 4_096);
    assert_eq!(out.report.legal, 4_096);
    assert_eq!(eval.race_calls, 4_096 * 16 + 1_024 * 16 + 512 * 32);
    assert_eq!(eval.holdout_calls, (MAX_FINALISTS * HOLDOUT_DRAWS) as u64);
    assert_eq!(out.spec_draws_evaluated, FULL_GRAMMAR_SPEC_DRAWS);
    assert_eq!(out.spec_draws_evaluated, 98_816);
}

#[test]
fn search01_seed_root_from_domain() {
    // B3D-WP-05a-49: first 12 bytes of BLAKE3 derive_key("FFOREST-SEEDROOT-1") over
    // "GATE-REG-SEARCH-01/20261128" equal seed_root.key12(), and replicate stream draws are
    // bit-for-bit reproducible.
    let expected_digest =
        Digest32::derive("FFOREST-SEEDROOT-1", GATE_REG_SEARCH_01_SEED_DOMAIN.as_bytes());
    let (space_digest, root_key) = rand::seed_root(GATE_REG_SEARCH_01_SEED_DOMAIN, DGP_KERNEL_WORD);
    assert_eq!(space_digest, expected_digest);
    assert_eq!(root_key.key12(), expected_digest.0[..12]);
    assert_eq!(root_key.kernel, DGP_KERNEL_WORD);

    let k1 = derive_dgp_stream_key(RealizationSpaceId(space_digest), 7, "race_0003", DGP_KERNEL_WORD)
        .unwrap();
    let k2 = derive_dgp_stream_key(RealizationSpaceId(space_digest), 7, "race_0003", DGP_KERNEL_WORD)
        .unwrap();
    assert_eq!(k1, k2);
    for i in 0..16u64 {
        let a = draw_standard_normal(&k1, i).unwrap();
        let b = draw_standard_normal(&k2, i).unwrap();
        assert_eq!(a.to_bits(), b.to_bits());
    }
    let _ = Interval::new(0.0, 1.0).unwrap();
}

#[test]
fn search01_holdout_independence_property() {
    // Metamorphic property: changing the holdout seed root never alters the frozen winner id.
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world();
    let grammar = null_256_grammar();
    let expanded = expand_grammar(&grammar).unwrap();

    let (race_digest, _) = rand::seed_root(GATE_REG_SEARCH_01_SEED_DOMAIN, DGP_KERNEL_WORD);
    let race_space = RealizationSpaceId(race_digest);
    let cfg = RegimeSearchConfig {
        editions: &editions,
        world: &world,
        cards: None,
        stand_ctx: None,
        seed_root: race_digest,
    };

    let mut expected_winner: Option<RegimeId> = None;
    for tag in [b"h0".as_slice(), b"h1", b"h2", b"h3", b"h4"] {
        let alt_holdout = RealizationSpaceId(Digest32::derive("alt-holdout-prop", tag));
        let mut eval = NullNormalEvaluator::new(race_space, 3, &expanded, alt_holdout, None);
        let out = run_regime_search(&grammar, &cfg, &mut eval, |_, _, _| Ok((None, None))).unwrap();
        let winner = out.frozen_winner_id.unwrap();
        match expected_winner {
            None => expected_winner = Some(winner),
            Some(prev) => assert_eq!(
                winner, prev,
                "different holdout seed must never alter frozen winner id"
            ),
        }
    }
}

/// Gate runner target for `xtask gate record GATE-REG-SEARCH-01 -- cargo test -p fforest-market
/// --release -- --ignored gate_reg_search_01` (`BD-183`).
#[test]
#[ignore = "gate runner invoked explicitly via --ignored gate_reg_search_01"]
fn gate_reg_search_01() {
    search01_exact_tstar_28_by_1_66();
    search01_null_holdout_mean_within_2_576se();
    search01_all_eight_retained_ge_180_of_200();
    search01_race_bias_logged();
    search01_holdout_plant_changes_estimate_not_winner();
    search01_grammar_plant_actions_name_species();
    search01_uncarded_143_per_spec();
    search01_4097_specs_139_exit2();
    search01_spec_draw_count_98816();
    search01_seed_root_from_domain();
    search01_holdout_independence_property();
}
