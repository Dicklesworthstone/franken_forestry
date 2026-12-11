//! §15.8 `GATE-REG-KA-01` exact-rational known answers uniting `fforest-market::regime` (K2) and
//! `fforest-market::value` (K4) (`BD-185`, `ADR-REG-05`, `ADR-REG-06`, `B3D-WP-05b-16`,
//! `B3D-WP-05b-17`, `B3D-WP-05b-24`).
//!
//! Every LEV, continuation, and break-even cash identity is produced by §20 (`fforest-market::value`)
//! in exact `WideFrac` rationals with HalfEven rounding strictly at cent settlement; `regime`
//! holds zero LEV or discount-factor algebra.
//!
//! Note on remaining external dependencies of `BD-185`:
//! - `ka01_cross_check_ka_adv_interior` (`B3D-WP-08-17`) awaits `BD-735`'s frozen `FMT-ADVCASE-1`
//!   `KA-ADV-INTERIOR` case bytes on disk.
//! - `e2e/regime_ka.sh` awaits CLI verbs (`fforest value lev` and `fforest forest regime flip`)
//!   in `BD-186` / WP-06.

use fforest_claim::EvidenceClass;
use fforest_claim::claim::support::SpatialSupport;
use fforest_core::data_contract::{
    DbhProtocol, EcoUnitCode, FvsSnEcoUnit, SpeciesCode, TerrainThresholds,
};
use fforest_core::ids::{
    CellId, ClaimId, ClaimRef, Digest32, EvaluatorId, EvidenceCutId, EvidenceRef, FamilyDigest,
    FootprintGranularity, FootprintRef, HostId, LandbaseId, MarketNodeId, MemberId,
    MethodEditionId, RealizationIdx, RealizationSetId, RegionId, RoundingSiteId, SourceId,
    SourceRef, SpecHash, StandId, SupportRef, TruthCommitment, UnitId, WorldId, WorldKind,
};
use fforest_core::money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget};
use fforest_core::money::{
    Compounding, DayCount, FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook,
    PriceLevel, RateClaim, RateSource, Rounding, RoundingRule, TaxBasis,
};
use fforest_core::refusal::{REF_145, REF_147, Refusal};
use fforest_core::time::{DayOfYear, ForestTime, GrowthCalendar};
use fforest_core::units::{
    BasisSet, ExactQty, Interval, Known, MeasUnit, MeasurandId, QtyValue, QuantityKind, Ratio,
    RuleEditionId, UnitRegistry, UnknownWhy,
};
use fforest_growth::cards::{
    CardLineage, CardSet, ClimateClassSet, GrowthValidity, InteractionRule, RegimeClassSet,
    ReleaseSupport, ResponseCard, ResponseCardEnvelope, ResponseForm, ResponseTarget,
    TreatmentKind,
};
use fforest_growth::inventory::contrast::{
    ContrastCurrency, FlipAxis, FluxDecomposition, PhysicalCurrency, RegimeContrast, Rule4Point,
};
use fforest_growth::regen::{PlantingEvidence, SurvivalRow, SurvivalTable, record_id_for};
use fforest_growth::state::{
    PackedOrigin, SiteDraw, StandMeta, StockClass, TreatmentHistory, TreeListKey, TreeOrigin,
    TreeRecord, WorldTreeSlab,
};
use fforest_landbase::LandbaseView;
use fforest_landbase::coverage::{
    Adjacency, AreaGis, Coverage, CoverageAtom, ExternalOpening, FaceId, FaceIncidence,
    HarvestUnit, OpeningRecord, UnitRef,
};
use fforest_landbase::manifest::{
    CrsCode, Knownness, LandbaseManifest, LocalMetricSpec, Producer, VerticalRef,
};
use fforest_landbase::network::{MarketAttach, RouteRead};
use fforest_landbase::terrain::{CellTerrain, EcoCrosswalk, StandSite, TerrainRead, UnitTerrain};
use fforest_market::regime::{
    Action, AgeGrossInput, AgeWindow, AnnualGrowthRates, CarryChoice, CompileContext,
    ContrastVerdict, RegenMethod, RegimeCurrency, RegimeSpec, SIM_EDITION_DEFAULT, Sign,
    SimEditionTable, StandBeliefRef, StandCompileInput, ThinKind, ThinTarget, Trigger,
    UNIT_CUFT_PER_ACRE, WastePolicy, YieldClaimOverride, build_regime_comparison, check,
    check_full_domain_sign_enclosure, compile_regime_columns, decode_spec, encode_spec,
    flip_age_gross, require_carry_choice, round_wide_frac_cents_half_even,
};
use fforest_market::value::{
    Carry, CashBasis, CashDenominator, ExactCashValue, LevValue, RotationCash, RotationSchedule,
    ValuationEvidence, compare_rotations, land_expectation_value, require_carry_stated,
    terminal_cash_to_match,
};
use std::collections::BTreeSet;

/// Exact §15.1 stumpage table `G(T) = 2,150 + a*(T - 28) - b*(T - 28)^2` in integer dollars/ac.
fn stumpage_dollars(years: u16, linear: i128, quadratic: i128) -> i128 {
    let dt = i128::from(years) - 28;
    2_150 + linear * dt - quadratic * dt * dt
}

fn denominator_per_acre() -> CashDenominator {
    let bases = BasisSet::new();
    let measurand = MeasurandId::new(
        QuantityKind::Area,
        MethodEditionId::new("ka01-area-v1").unwrap(),
        bases.clone(),
    )
    .unwrap();
    let quantity = UnitRegistry::embedded()
        .unwrap()
        .bind_exact(ExactQty::new(1, 0, MeasUnit(9)), bases)
        .unwrap();
    CashDenominator::new(measurand, quantity).unwrap()
}

struct KaValueFixture {
    usd: FaUnitRef,
    units: FaUnitScales,
    bases: MoneyBasisBook,
    rate: RateClaim,
    evidence: ValuationEvidence,
    rounding: Rounding,
}

impl KaValueFixture {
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
                    deflator: SourceId::new("ka01-real-deflator").unwrap(),
                },
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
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
                    support: SupportRef(Digest32::derive("gate-reg-ka-01", b"support")),
                    per: Some(denominator_per_acre()),
                },
                cash: EvidenceRef {
                    digest: Digest32::derive("gate-reg-ka-01", b"section-15.1-fixture"),
                },
                cash_class: EvidenceClass::Assumed,
                rate: EvidenceRef {
                    digest: Digest32::derive("gate-reg-ka-01", b"five-percent-real"),
                },
                rate_class: EvidenceClass::Assumed,
            },
            rounding: Rounding {
                site: RoundingSiteId::new("gate-reg-ka-01.cents").unwrap(),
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

    fn schedule_with_table(
        &self,
        years: u16,
        thin: bool,
        carry: bool,
        linear: i128,
        quadratic: i128,
        scale_factor: i128,
    ) -> RotationSchedule {
        let gross = stumpage_dollars(years, linear, quadratic);
        let mut cash = vec![
            RotationCash {
                year: 0,
                amount: self.money_cents(-30_000 * scale_factor),
            },
            RotationCash {
                year: years,
                amount: self.money_cents(gross * 100 * scale_factor),
            },
        ];
        if thin {
            cash.push(RotationCash {
                year: 15,
                amount: self.money_cents(16_000 * scale_factor),
            });
        }
        let carry_val = if carry {
            Carry::Included {
                annual: self.money_cents(3_500 * scale_factor),
            }
        } else {
            Carry::Excluded
        };
        RotationSchedule {
            years,
            cash,
            carry: carry_val,
        }
    }

    fn ka_schedule(&self, years: u16, thin: bool, carry: bool) -> RotationSchedule {
        self.schedule_with_table(years, thin, carry, 125, 6, 1)
    }

    fn alt_schedule(&self, years: u16, thin: bool, carry: bool) -> RotationSchedule {
        self.schedule_with_table(years, thin, carry, 120, 3, 1)
    }

    fn eval(&self, schedule: &RotationSchedule) -> LevValue {
        land_expectation_value(
            schedule,
            &self.rate,
            &self.bases,
            &self.units,
            &self.evidence,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }

    fn cents(&self, val: &ExactCashValue) -> i128 {
        val.round(&self.rounding, &self.bases, &self.units, DEFAULT_WORK_LIMIT)
            .unwrap()
            .0
            .mantissa
    }
}

fn frac_diff(a: &LevValue, b: &LevValue) -> WideFrac {
    a.value()
        .fraction()
        .sub(b.value().fraction(), &mut WorkBudget::default())
        .unwrap()
}

fn frac_cents(f: &WideFrac) -> i128 {
    round_wide_frac_cents_half_even(f).unwrap()
}

fn sim_world(tag: &[u8]) -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32::derive("ka01-world", tag)),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32::derive("ka01-family", tag)),
            Digest32::derive("ka01-truth", tag),
            Vec::new(),
            HostId::new("sim-ka01").unwrap(),
        )
        .unwrap(),
    }
}

fn ka_regime_spec(harvest_age: u16, thinned: bool) -> RegimeSpec {
    let mut steps = vec![(
        Trigger::Age(0),
        Action::Plant {
            species: SpeciesCode(131),
            tpa: 500,
            stock: StockClass::BareRootCmc,
        },
    )];
    if thinned {
        steps.push((
            Trigger::Age(15),
            Action::Thin {
                kind: ThinKind::FromBelow,
                target: ThinTarget::RemovalSharePermille(200),
                window: AgeWindow::new(12, 18).unwrap(),
            },
        ));
    }
    steps.push((
        Trigger::Age(18),
        Action::Defer {
            until: Trigger::Age(20),
        },
    ));
    steps.push((
        Trigger::Age(harvest_age),
        Action::FinalHarvest {
            window: AgeWindow::new(18, 40).unwrap(),
            waste: Some(WastePolicy::LeaveOnSite),
        },
    ));
    steps.push((
        Trigger::Age(harvest_age + 1),
        Action::Regenerate {
            method: RegenMethod::Plant,
            within_d: 365,
        },
    ));
    RegimeSpec::new(
        steps,
        RuleEditionId(SIM_EDITION_DEFAULT.into()),
        RegimeCurrency::Evaluated {
            evaluator: EvaluatorId(Digest32::derive("ka01", b"value-lev-evaluator")),
        },
        Digest32::derive("ka01", b"continuation"),
    )
    .unwrap()
}

struct KaLandbase {
    id: LandbaseId,
    manifest: LandbaseManifest,
    stand: StandId,
    fp: FootprintRef,
}

impl KaLandbase {
    fn new(id: LandbaseId, stand: StandId) -> Self {
        let fp = FootprintRef {
            landbase: id,
            atoms: Digest32::derive("ka01-fp-atoms", stand.as_str().as_bytes()),
            granularity: FootprintGranularity::ExactFaces {
                faces: Digest32::derive("ka01-fp-faces", stand.as_str().as_bytes()),
            },
        };
        Self {
            id,
            manifest: LandbaseManifest {
                crs: CrsCode("EPSG:5070".into()),
                vertical_ref: VerticalRef {
                    datum: "NAVD88".into(),
                    units: "m".into(),
                    epoch: None,
                },
                metric: LocalMetricSpec {
                    max_scale_anisotropy_ppm: 500,
                    max_tile_convergence_var_ddeg: 10,
                    slope_err_permille: 5,
                },
                cell_m: 30,
                tile_cells: 1024,
                terrain_subgrid_m: None,
                convergence: Vec::new(),
                inputs: Vec::new(),
                producer: Producer::FforestGeo {
                    version: "0.1.0".into(),
                },
                grid_origin_mm: [0, 0],
                transforms: Vec::new(),
                tolerances: [10, 10, 100, 100],
                horizon_start: ForestTime::EPOCH,
            },
            stand,
            fp,
        }
    }
}

impl LandbaseView for KaLandbase {
    fn landbase_id(&self) -> LandbaseId {
        self.id
    }
    fn manifest(&self) -> &LandbaseManifest {
        &self.manifest
    }
    fn knownness(&self, u: UnitRef) -> Knownness {
        Knownness::absent(u)
    }
    fn coverage(&self, _u: UnitRef) -> Known<Vec<Coverage>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn atoms(&self, _c: CellId) -> Known<Vec<CoverageAtom>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn area_gis(&self, _u: UnitRef) -> Known<AreaGis> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn footprint_atoms(&self, _f: &FootprintRef) -> Known<Vec<(CellId, u16, u32)>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn resolve_support(&self, _s: &SpatialSupport) -> Result<Vec<(CellId, u16, u32)>, Refusal> {
        Err(Refusal::at(REF_145, "ka01.lb.resolve_support").unwrap())
    }
    fn cell_terrain(&self, _c: CellId) -> Known<CellTerrain> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn unit_terrain(&self, _u: UnitRef) -> Known<UnitTerrain> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn terrain_class(
        &self,
        _u: UnitRef,
        _w: &WorldKind,
        _t: Option<&TerrainThresholds>,
    ) -> Known<TerrainRead> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn stand_site(&self, _s: StandId) -> Known<StandSite> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn harvest_unit(&self, _id: UnitId) -> Known<HarvestUnit> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn harvest_unit_class(
        &self,
        _id: UnitId,
        _w: &WorldKind,
        _t: Option<&TerrainThresholds>,
    ) -> Known<TerrainRead> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn stand_footprint(&self, s: StandId) -> Known<FootprintRef> {
        if s == self.stand {
            Known::Is(self.fp)
        } else {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
    }
    fn fvs_sn_eco_unit(
        &self,
        _s: StandId,
        _x: &EcoCrosswalk,
        _w: &WorldKind,
    ) -> Known<(FvsSnEcoUnit, EvidenceClass)> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn adjacency(&self, _u: UnitRef) -> Known<Vec<Adjacency>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn face_incidence(&self, _f: FaceId) -> Known<Vec<FaceIncidence>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn openings(&self, _u: UnitRef) -> Known<Vec<OpeningRecord>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn external_openings(&self) -> Known<Vec<ExternalOpening>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn market_attach(&self, _n: MarketNodeId) -> Known<MarketAttach> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn route(&self, _from: UnitId, _to: MarketNodeId, _month: u8) -> Known<RouteRead> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
}

fn wide_box(class_key: &str, climate_class: &str) -> GrowthValidity {
    let mut regimes = BTreeSet::new();
    regimes.insert(class_key.to_owned());
    let mut climates = BTreeSet::new();
    climates.insert(climate_class.to_owned());
    let release_bins: Vec<(i32, i32)> = (0..=200).map(|d_ba| (d_ba, 0)).collect();
    GrowthValidity {
        site_index: Interval::new(30.0, 120.0).unwrap(),
        age_y: Interval::new(0.0, 80.0).unwrap(),
        dbh_in_max: 40.0,
        ba_ft2_ac: Interval::new(0.0, 400.0).unwrap(),
        sdi_max: 800.0,
        release: ReleaseSupport::new(release_bins, Digest32::derive("ka01", b"release")).unwrap(),
        regimes: RegimeClassSet(regimes),
        climate: ClimateClassSet(climates),
        support: SupportRef(Digest32::derive("ka01", b"box-support")),
    }
}

fn thin_card(class_key: &str, climate_class: &str) -> CardSet {
    let card = ResponseCard::new(
        TreatmentKind::Thin,
        ResponseTarget::ResidualOverReference {
            ref_model: MemberId::new("m-ka01").unwrap(),
        },
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.0), (5, 1.0)]),
        Interval::new(1.0, 1.0).unwrap(),
        6,
        None,
        wide_box(class_key, climate_class),
        SourceRef(Digest32::derive("ka01-card", b"thin-card-src")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let entry = ResponseCardEnvelope::new(card, CardLineage::Assumed, Vec::new())
        .unwrap()
        .into_entry()
        .unwrap();
    CardSet::new(vec![entry]).unwrap()
}

fn sample_survival_table() -> SurvivalTable {
    SurvivalTable::new(
        PlantingEvidence {
            source: Digest32::derive("ka01-surv", b"table"),
            class: EvidenceClass::Assumed,
        },
        Vec::new(),
        vec![SurvivalRow {
            group: "131".into(),
            site_prep: "None".into(),
            stock: None,
            first_year_survival: 0.90,
            stock_dbh_in: 0.6,
            stock_ht_ft: 3.5,
            stock_cr_pct: 75,
        }],
    )
    .unwrap()
}

#[test]
fn ka01_tstar_unthinned_28_by_1_66() {
    let f = KaValueFixture::new();
    assert_eq!(stumpage_dollars(27, 125, 6), 2_019);
    assert_eq!(stumpage_dollars(28, 125, 6), 2_150);
    assert_eq!(stumpage_dollars(29, 125, 6), 2_269);

    for carry in [false, true] {
        let values: Vec<LevValue> = (16..=40)
            .map(|t| f.eval(&f.ka_schedule(t, false, carry)))
            .collect();
        let cmp = compare_rotations(&values, DEFAULT_WORK_LIMIT).unwrap();
        assert_eq!(cmp.best, vec![12], "unthinned carry={carry} must pick T*=28");
        assert_eq!(values[12].years(), 28);

        let margin = frac_diff(&values[12], &values[13]); // T=28 over T=29
        assert_eq!(frac_cents(&margin), 166);
        // Pin exact 4-decimal magnitude: 1.6613...
        let ten_k = margin
            .mul(&WideFrac::integer(10_000), &mut WorkBudget::default())
            .unwrap()
            .round(RoundingRule::HalfEven, &mut WorkBudget::default())
            .unwrap();
        assert_eq!(ten_k, 16_613);
    }
}

#[test]
fn ka01_tstar_thinned_28_by_2_86() {
    let f = KaValueFixture::new();
    for carry in [false, true] {
        let values: Vec<LevValue> = (16..=40)
            .map(|t| f.eval(&f.ka_schedule(t, true, carry)))
            .collect();
        let cmp = compare_rotations(&values, DEFAULT_WORK_LIMIT).unwrap();
        assert_eq!(cmp.best, vec![12], "thinned carry={carry} must pick T*=28");
        assert_eq!(values[12].years(), 28);

        let margin = frac_diff(&values[12], &values[11]); // T=28 over T=27
        assert_eq!(frac_cents(&margin), 286);
        let ten_k = margin
            .mul(&WideFrac::integer(10_000), &mut WorkBudget::default())
            .unwrap()
            .round(RoundingRule::HalfEven, &mut WorkBudget::default())
            .unwrap();
        assert_eq!(ten_k, 28_596);
    }
}

#[test]
fn ka01_carry_leaves_tstar() {
    let f = KaValueFixture::new();
    for thin in [false, true] {
        let no_carry: Vec<LevValue> = (16..=40)
            .map(|t| f.eval(&f.ka_schedule(t, thin, false)))
            .collect();
        let with_carry: Vec<LevValue> = (16..=40)
            .map(|t| f.eval(&f.ka_schedule(t, thin, true)))
            .collect();
        assert_eq!(
            compare_rotations(&no_carry, DEFAULT_WORK_LIMIT).unwrap().best,
            compare_rotations(&with_carry, DEFAULT_WORK_LIMIT).unwrap().best
        );
        for (a, b) in no_carry.iter().zip(with_carry.iter()) {
            assert_eq!(frac_diff(a, b), WideFrac::integer(700));
        }
    }
}

#[test]
fn ka01_alt_table_thinned_27_by_0_07() {
    let f = KaValueFixture::new();
    for carry in [false, true] {
        let values: Vec<LevValue> = (16..=40)
            .map(|t| f.eval(&f.alt_schedule(t, true, carry)))
            .collect();
        let cmp = compare_rotations(&values, DEFAULT_WORK_LIMIT).unwrap();
        assert_eq!(cmp.best, vec![11], "alt (120, 3) thinned must pick T*=27");
        assert_eq!(values[11].years(), 27);

        let margin = frac_diff(&values[11], &values[12]); // T=27 over T=28
        assert_eq!(frac_cents(&margin), 7);
        let ten_k = margin
            .mul(&WideFrac::integer(10_000), &mut WorkBudget::default())
            .unwrap()
            .round(RoundingRule::HalfEven, &mut WorkBudget::default())
            .unwrap();
        assert_eq!(ten_k, 671);
    }
}

#[test]
fn ka01_lev_ka1a_pm() {
    let f = KaValueFixture::new();
    let no_carry = f.eval(&f.ka_schedule(28, false, false));
    let with_carry = f.eval(&f.ka_schedule(28, false, true));
    assert_eq!(f.cents(no_carry.value()), 33_353);
    assert_eq!(f.cents(with_carry.value()), -36_647);
    assert_eq!(frac_diff(&no_carry, &with_carry), WideFrac::integer(700));
}

#[test]
fn ka01_lev_ka1b_pm() {
    let f = KaValueFixture::new();
    let ka1a_no = f.eval(&f.ka_schedule(28, false, false));
    let ka1b_no = f.eval(&f.ka_schedule(28, true, false));
    let ka1b_yes = f.eval(&f.ka_schedule(28, true, true));
    assert_eq!(f.cents(ka1b_no.value()), 43_685);
    assert_eq!(f.cents(ka1b_yes.value()), -26_315);
    assert_eq!(frac_diff(&ka1b_no, &ka1b_yes), WideFrac::integer(700));

    let thin_delta = frac_diff(&ka1b_no, &ka1a_no);
    assert_eq!(frac_cents(&thin_delta), 10_332);
}

#[test]
fn ka01_flip_thinned_2279_34() {
    let f = KaValueFixture::new();
    let target_28 = f.eval(&f.ka_schedule(28, true, true));
    let mut cand_29 = f.ka_schedule(29, true, true);
    cand_29.cash.retain(|row| row.year != 29);
    let value_flip = terminal_cash_to_match(&f.eval(&cand_29), &target_28, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(f.cents(value_flip.amount()), 227_934);

    // Cross-check §15.4 regime::compare::flip_age_gross consuming §20's exact continuation LEV.
    let current_gross = WideFrac::integer(2_150);
    let annual_carry = WideFrac::integer(35);
    let real_rate = WideFrac::from_ratio(Ratio::new(1, 20).unwrap());
    let regime_flip = flip_age_gross(
        AgeGrossInput::FixedContinuation {
            current_gross: &current_gross,
            annual_carry: &annual_carry,
            real_rate: &real_rate,
            continuation_lev: target_28.value().fraction(),
        },
        ClaimRef {
            id: ClaimId(Digest32::derive("ka01", b"flip-thinned")),
            assessment: None,
        },
        Digest32::derive("ka01", b"flip-thinned-basis"),
    )
    .unwrap();
    assert_eq!(regime_flip.cents_half_even, 227_934);
    assert_eq!(regime_flip.exact, *value_flip.amount().fraction());
}

#[test]
fn ka01_flip_unthinned_2274_18() {
    let f = KaValueFixture::new();
    let target_28 = f.eval(&f.ka_schedule(28, false, true));
    let mut cand_29 = f.ka_schedule(29, false, true);
    cand_29.cash.retain(|row| row.year != 29);
    let value_flip = terminal_cash_to_match(&f.eval(&cand_29), &target_28, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(f.cents(value_flip.amount()), 227_418);

    let current_gross = WideFrac::integer(2_150);
    let annual_carry = WideFrac::integer(35);
    let real_rate = WideFrac::from_ratio(Ratio::new(1, 20).unwrap());
    let regime_flip = flip_age_gross(
        AgeGrossInput::FixedContinuation {
            current_gross: &current_gross,
            annual_carry: &annual_carry,
            real_rate: &real_rate,
            continuation_lev: target_28.value().fraction(),
        },
        ClaimRef {
            id: ClaimId(Digest32::derive("ka01", b"flip-unthinned")),
            assessment: None,
        },
        Digest32::derive("ka01", b"flip-unthinned-basis"),
    )
    .unwrap();
    assert_eq!(regime_flip.cents_half_even, 227_418);
    assert_eq!(regime_flip.exact, *value_flip.amount().fraction());
}

#[test]
fn ka01_thin_breakeven_2451_70() {
    let f = KaValueFixture::new();
    let mut no_terminal = f.ka_schedule(28, false, false);
    no_terminal.cash.retain(|c| c.year == 0);
    let target = f.eval(&f.ka_schedule(28, true, false));
    let breakeven = terminal_cash_to_match(&f.eval(&no_terminal), &target, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(f.cents(breakeven.amount()), 245_170);

    // Exact closed-form verification: 2,150 + 160 * (21/20)^13.
    let mut work = WorkBudget::default();
    let d = WideFrac::from_ratio(Ratio::new(21, 20).unwrap());
    let expected = WideFrac::integer(2_150)
        .add(
            &WideFrac::integer(160)
                .mul(&d.pow(13, &mut work).unwrap(), &mut work)
                .unwrap(),
            &mut work,
        )
        .unwrap();
    assert_eq!(*breakeven.amount().fraction(), expected);
    assert_eq!(frac_cents(&expected), 245_170);
}

#[test]
fn ka01_undebited_yield_145() {
    // Compile KA-1b's physical RegimeSpec (thin at 15, final harvest at 28) through BD-181's
    // growth-kernel compiler while asserting an undebited unthinned terminal yield -> REF_145 (exit 3).
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world(b"sim-world");
    let spec = ka_regime_spec(28, true);
    let receipt = check(&spec, &world, &editions).unwrap();

    let class_key = "pine.si70.age15.thinned";
    let climate = "se.hum";
    let stand_id = StandId::new("KA1B-STAND").unwrap();
    let lb_id = LandbaseId(Digest32::derive("ka01", b"lb"));
    let lb = KaLandbase::new(lb_id, stand_id.clone());
    let cal = GrowthCalendar::new(
        DayOfYear::new(1, 1).unwrap(),
        RegionId::new("gulf-south-utc").unwrap(),
    )
    .unwrap();
    let at0 = ForestTime::from_civil(cal.year_boundary().in_year(2026), 0).unwrap();

    let slab = WorldTreeSlab::new(vec![(
        TreeListKey {
            realization: 0,
            particle: 0,
            stand: stand_id.clone(),
        },
        vec![TreeRecord {
            rec_id: record_id_for(2011, 0).unwrap(),
            species: 131,
            origin: PackedOrigin::from_year(TreeOrigin::Planted, 2011).unwrap(),
            dbh_in: 9.0,
            ht_ft: 52.0,
            tpa: 300.0,
            cr_pct: 48,
            defect: 0,
            damage: 0,
        }],
    )])
    .unwrap();
    let meta = StandMeta {
        stand: stand_id.clone(),
        at: at0,
        site: SiteDraw {
            site_index: ClaimRef {
                id: ClaimId(Digest32::derive("ka01", b"si")),
                assessment: None,
            },
            site_index_ft: Known::Is(70.0),
            slope_permille: 10,
            slope_cos_aspect_permille: 1000,
            slope_sin_aspect_permille: 0,
            eco_unit: Known::Is(EcoUnitCode("232F".into())),
            fvs_sn_eco_unit: Known::Is(FvsSnEcoUnit("232".into())),
        },
        dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
        history: TreatmentHistory::default(),
    };

    let stand_in = StandCompileInput {
        stand: stand_id.clone(),
        class_key: class_key.to_owned(),
        climate_class: climate.to_owned(),
        opening_slab: slab,
        opening_meta: meta,
        belief: StandBeliefRef {
            stand: stand_id,
            cut: EvidenceCutId(Digest32::derive("ka01", b"cut")),
            spec: SpecHash(Digest32::derive("ka01", b"spec")),
            set: RealizationSetId(Digest32::derive("ka01", b"rset")),
        },
        observations: Vec::new(),
        thinning_endogenous_release: None,
        // Undebited KA-1b terminal yield claim (claims unthinned volume after thinning debited records).
        external_final_yield_claim: Some(YieldClaimOverride {
            claimed_final_cuft_ac: QtyValue {
                v: 99_999.0,
                unit: UNIT_CUFT_PER_ACRE,
                bases: BasisSet::new(),
            },
        }),
    };

    let member_validity = wide_box(class_key, climate);
    let cards = thin_card(class_key, climate);
    let survival = sample_survival_table();
    let rs = [RealizationIdx(0)];
    let ctx = CompileContext {
        world,
        landbase_id: lb_id,
        landbase: &lb,
        calendar: cal,
        start_year: 2026,
        horizon_years: 14,
        realizations: &rs,
        active_member: MemberId::new("m-ka01").unwrap(),
        supports_counterfactual_covariates: false,
        member_validity: &member_validity,
        growth_rates: AnnualGrowthRates {
            dds_in2_5y: 12.0,
            bark_ratio: 0.9,
            height_increment_ft_5y: 6.0,
            mortality_probability_5y: 0.02,
        },
        editions: &editions,
        cards: &cards,
        survival: &survival,
    };

    let err = compile_regime_columns(&spec, &receipt, &[stand_in], &ctx).unwrap_err();
    assert_eq!(err.code(), REF_145);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn ka01_carry_unstated_147_exit2() {
    // §20 value lev request without --carry included|excluded -> FFOREST-REF-147 (exit 2).
    let val_err = require_carry_stated(None).unwrap_err();
    assert_eq!(val_err.code(), REF_147);
    assert_eq!(val_err.exit().0, 2);

    // §15.7 regime compare request without --carry included|excluded -> FFOREST-REF-147 (exit 2).
    let reg_err = require_carry_choice(None).unwrap_err();
    assert_eq!(reg_err.code(), REF_147);
    assert_eq!(reg_err.exit().0, 2);

    // Explicit carry choices pass cleanly.
    assert_eq!(
        require_carry_stated(Some(Carry::Excluded)).unwrap(),
        Carry::Excluded
    );
    assert_eq!(
        require_carry_choice(Some(CarryChoice::Included)).unwrap(),
        CarryChoice::Included
    );
    assert_eq!(
        require_carry_choice(Some(CarryChoice::Excluded)).unwrap(),
        CarryChoice::Excluded
    );
}

#[test]
fn ka01_fs14a_foil_indeterminate() {
    // FS-14A quadratic foil f(x) = (x - 0.5)^2 - 0.1 on [0, 1]: positive endpoints f(0)=f(1)=+0.15,
    // negative interior f(0.5)=-0.10 -> refused sign certification -> ContrastVerdict::Indeterminate.
    let outcome = check_full_domain_sign_enclosure(&[TreatmentKind::Thin], &mut |pt| {
        let x = pt[0].1.as_f64();
        let val = (x - 0.5) * (x - 0.5) - 0.1;
        Ok(Rule4Point {
            sign: if val > 0.0 {
                1
            } else if val < 0.0 {
                -1
            } else {
                0
            },
            scalar: Some(val),
            out_of_box: false,
        })
    })
    .unwrap();
    assert!(!outcome.passed);
    assert!(outcome.any_zero_or_flip);

    let zero_qty = ExactQty::new(0, 6, UNIT_CUFT_PER_ACRE);
    let contrast = RegimeContrast {
        a: ka_regime_spec(28, false).id,
        b: ka_regime_spec(28, true).id,
        currency: ContrastCurrency::Physical(PhysicalCurrency::Cubic),
        by_r: Digest32::derive("ka01", b"foil-by-r"),
        sign_mass: 1.0,
        flux: FluxDecomposition {
            shares: Vec::new(),
            total_abs_flux: 0.0,
        },
        mechanism_axes: Vec::new(),
        forms_spanned: Vec::new(),
        data_spanned: Vec::new(),
        data_overlap: Known::Is(Ratio::ZERO),
        calibration: fforest_claim::claim::CalibrationFlag::NotCalibratable {
            reason: fforest_claim::claim::NotCalibReason::HorizonBeyondRecord,
        },
        h_cal_y: 0,
        validity: fforest_growth::families::ValidityReport {
            out: Vec::new(),
            out_share: Ratio::ZERO,
        },
        out_of_box_value: zero_qty,
        out_of_box_rounding: fforest_core::money::RoundingRecord {
            site: RoundingSiteId::new("growth.contrast.oob").unwrap(),
            rule: RoundingRule::HalfEven,
            scale: 6,
            input: fforest_core::money::RoundingInput::Exact(zero_qty),
            output: zero_qty,
        },
        excluded_mass: Ratio::ZERO,
        detectors: Vec::new(),
        flip_margin: Vec::new(),
        certified: outcome.passed,
        convergence: None,
    };
    let cmp = build_regime_comparison(
        Digest32::derive("ka01", b"foil-decision"),
        &contrast,
        Some(Sign::Positive),
        ClaimRef {
            id: ClaimId(Digest32::derive("ka01", b"foil-cash")),
            assessment: None,
        },
        Vec::new(),
        None,
    )
    .unwrap();
    assert!(matches!(cmp.verdict, ContrastVerdict::Indeterminate { .. }));
    let _ = FlipAxis::ResponseEdge;
}

#[test]
fn ka01_exact_rationals_no_float() {
    // Type-enforced exact rational check: every KA value is a `WideFrac` produced by `fforest-market::value`
    // without touching any `f64` until explicit HalfEven cent settlement.
    fn assert_exact_wide_frac(_: &WideFrac) {}

    let f = KaValueFixture::new();
    let ka1a_no = f.eval(&f.ka_schedule(28, false, false));
    let ka1a_yes = f.eval(&f.ka_schedule(28, false, true));
    let ka1b_no = f.eval(&f.ka_schedule(28, true, false));
    let ka1b_yes = f.eval(&f.ka_schedule(28, true, true));

    assert_exact_wide_frac(ka1a_no.value().fraction());
    assert_exact_wide_frac(ka1a_yes.value().fraction());
    assert_exact_wide_frac(ka1b_no.value().fraction());
    assert_exact_wide_frac(ka1b_yes.value().fraction());

    // Verify exact non-zero denominators (reduced exact fractions, never decimal-truncated intermediates).
    assert!(!ka1a_no.value().fraction().denominator().is_zero());
    assert!(!ka1b_yes.value().fraction().denominator().is_zero());
    assert_eq!(f.cents(ka1a_no.value()), 33_353);
    assert_eq!(f.cents(ka1a_yes.value()), -36_647);
    assert_eq!(f.cents(ka1b_no.value()), 43_685);
    assert_eq!(f.cents(ka1b_yes.value()), -26_315);
}

#[test]
fn ka01_replant_plant_names_species() {
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world(b"plant-species-world");
    for thinned in [false, true] {
        let spec = ka_regime_spec(28, thinned);
        let bytes = encode_spec(&spec).unwrap();
        let decoded = decode_spec(&bytes).unwrap();
        assert_eq!(decoded, spec);

        // t = 0 replant Plant action names FIA SPCD 131 (Loblolly pine) and passes legality check.
        match &decoded.steps[0] {
            (
                Trigger::Age(0),
                Action::Plant {
                    species,
                    tpa,
                    stock,
                },
            ) => {
                assert_eq!(*species, SpeciesCode(131));
                assert_eq!(*tpa, 500);
                assert_eq!(*stock, StockClass::BareRootCmc);
            }
            other => panic!("expected Age(0) Plant with species, got {other:?}"),
        }
        let receipt = check(&decoded, &world, &editions).unwrap();
        assert_eq!(receipt.spec, decoded.id);
    }

    // KA values remain bit-identical.
    let f = KaValueFixture::new();
    assert_eq!(f.cents(f.eval(&f.ka_schedule(28, false, false)).value()), 33_353);
    assert_eq!(f.cents(f.eval(&f.ka_schedule(28, false, true)).value()), -36_647);
    assert_eq!(f.cents(f.eval(&f.ka_schedule(28, true, false)).value()), 43_685);
    assert_eq!(f.cents(f.eval(&f.ka_schedule(28, true, true)).value()), -26_315);
}

#[test]
fn ka01_cash_from_value_layer() {
    // Every LEV, continuation, and flip threshold is produced by fforest-market::value (§20),
    // never computed inside fforest-market::regime (ADR-REG-06, B3D-WP-05b-16).
    let f = KaValueFixture::new();
    let lev_a = f.eval(&f.ka_schedule(28, false, true));
    let lev_b = f.eval(&f.ka_schedule(28, true, true));

    let current_gross = WideFrac::integer(2_150);
    let annual_carry = WideFrac::integer(35);
    let real_rate = WideFrac::from_ratio(Ratio::new(1, 20).unwrap());

    let flip_a = flip_age_gross(
        AgeGrossInput::FixedContinuation {
            current_gross: &current_gross,
            annual_carry: &annual_carry,
            real_rate: &real_rate,
            continuation_lev: lev_a.value().fraction(),
        },
        ClaimRef {
            id: ClaimId(Digest32::derive("ka01", b"val-layer-a")),
            assessment: None,
        },
        lev_a.digest().unwrap(),
    )
    .unwrap();
    let flip_b = flip_age_gross(
        AgeGrossInput::FixedContinuation {
            current_gross: &current_gross,
            annual_carry: &annual_carry,
            real_rate: &real_rate,
            continuation_lev: lev_b.value().fraction(),
        },
        ClaimRef {
            id: ClaimId(Digest32::derive("ka01", b"val-layer-b")),
            assessment: None,
        },
        lev_b.digest().unwrap(),
    )
    .unwrap();
    assert_eq!(flip_a.cents_half_even, 227_418);
    assert_eq!(flip_b.cents_half_even, 227_934);
}

#[test]
fn ka01_metamorphic_positive_cash_scaling() {
    let f = KaValueFixture::new();
    let mut work = WorkBudget::default();
    for thin in [false, true] {
        for carry in [false, true] {
            let base_vals: Vec<LevValue> = (16..=40)
                .map(|t| f.eval(&f.schedule_with_table(t, thin, carry, 125, 6, 1)))
                .collect();
            let base_best = compare_rotations(&base_vals, DEFAULT_WORK_LIMIT).unwrap().best;
            assert_eq!(base_best, vec![12]);

            let mut base_cand29 = f.schedule_with_table(29, thin, carry, 125, 6, 1);
            base_cand29.cash.retain(|r| r.year != 29);
            let base_flip = terminal_cash_to_match(
                &f.eval(&base_cand29),
                &base_vals[12],
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();

            for c in [2_i128, 3, 5, 11, 17, 29] {
                let scale = WideFrac::integer(c);
                let scaled_vals: Vec<LevValue> = (16..=40)
                    .map(|t| f.eval(&f.schedule_with_table(t, thin, carry, 125, 6, c)))
                    .collect();
                let scaled_best = compare_rotations(&scaled_vals, DEFAULT_WORK_LIMIT)
                    .unwrap()
                    .best;
                assert_eq!(scaled_best, base_best, "scaling by c={c} must preserve T*");
                for (b, s) in base_vals.iter().zip(scaled_vals.iter()) {
                    let expected = b.value().fraction().mul(&scale, &mut work).unwrap();
                    assert_eq!(*s.value().fraction(), expected);
                }

                let mut scaled_cand29 = f.schedule_with_table(29, thin, carry, 125, 6, c);
                scaled_cand29.cash.retain(|r| r.year != 29);
                let scaled_flip = terminal_cash_to_match(
                    &f.eval(&scaled_cand29),
                    &scaled_vals[12],
                    DEFAULT_WORK_LIMIT,
                )
                .unwrap();
                let expected_flip = base_flip
                    .amount()
                    .fraction()
                    .mul(&scale, &mut work)
                    .unwrap();
                assert_eq!(*scaled_flip.amount().fraction(), expected_flip);
            }
        }
    }
}

/// Gate runner target for `xtask gate record GATE-REG-KA-01 -- cargo test -p fforest-market
/// --release -- --ignored gate_reg_ka_01` (`BD-185`).
#[test]
#[ignore = "gate runner invoked explicitly via --ignored gate_reg_ka_01"]
fn gate_reg_ka_01() {
    ka01_tstar_unthinned_28_by_1_66();
    ka01_tstar_thinned_28_by_2_86();
    ka01_carry_leaves_tstar();
    ka01_alt_table_thinned_27_by_0_07();
    ka01_lev_ka1a_pm();
    ka01_lev_ka1b_pm();
    ka01_flip_thinned_2279_34();
    ka01_flip_unthinned_2274_18();
    ka01_thin_breakeven_2451_70();
    ka01_undebited_yield_145();
    ka01_carry_unstated_147_exit2();
    ka01_fs14a_foil_indeterminate();
    ka01_exact_rationals_no_float();
    ka01_replant_plant_names_species();
    ka01_cash_from_value_layer();
    ka01_metamorphic_positive_cash_scaling();
}
