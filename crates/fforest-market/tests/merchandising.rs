use fforest_core::{
    ids::{Digest32, EvidenceRef, MarketNodeId, MethodEditionId},
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    units::{
        Basis, EvidenceClass, MassGreen, MeasUnit, MeasurandId, MeasuredQty, ProductClass,
        QuantityKind, Ratio, UnitRegistry,
    },
};
use fforest_market::{
    market::{WorldConditionId, products::*},
    woodflow::{
        HaulEvidence,
        bucking::{
            BuckDestination, BuckQuota, BuckingContext, QuotaOutcome, merchandising::*,
            optimize_bucking, optimize_bucking_with_quotas,
        },
    },
};

fn id(n: u8) -> Digest32 {
    Digest32([n; 32])
}
fn proof(n: u8) -> ProductEvidence {
    ProductEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
struct Fixture {
    units: UnitRegistry,
    bases: MoneyBasisBook,
    currencies: FaUnitScales,
    usd: FaUnitRef,
    basis: MoneyBasisId,
    measure: MeasurandId,
    products: ProductRegistry,
}
impl Fixture {
    fn new() -> Self {
        let units = UnitRegistry::embedded().unwrap();
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let currencies = FaUnitScales::from_rows([(usd.clone(), 2)]).unwrap();
        let mut bases = MoneyBasisBook::default();
        let basis = bases
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let measure = MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("merchandising.fixture-scale-v1").unwrap(),
            MassGreen::tags(),
        )
        .unwrap();
        let rows = [
            ("saw", ProductClass::Sawlog, 180),
            ("pulp", ProductClass::Pulpwood, 80),
        ]
        .into_iter()
        .map(|(name, class, minimum)| ProductRegistration {
            name: name.into(),
            quantity_unit: MeasUnit(4),
            evidence: proof(1),
            spec: ProductSpec {
                class,
                species: vec![],
                grade: None,
                min_sed_mm: Some(minimum),
                max_sed_mm: Some(450),
                max_butt_dib_mm: Some(550),
                min_len_mm: Some(500),
                basis: measure.clone(),
                material: None,
                sku: None,
            },
        })
        .collect();
        let products = ProductRegistry::new(rows, &units).unwrap();
        Self {
            units,
            bases,
            currencies,
            usd,
            basis,
            measure,
            products,
        }
    }
    fn context(&self) -> BuckingContext<'_> {
        BuckingContext {
            condition: WorldConditionId(id(90)),
            quantities: &self.units,
            money_bases: &self.bases,
            currency_units: &self.currencies,
        }
    }
    fn money(&self, cents: i128) -> Money {
        Money::from_minor_units(
            cents,
            self.usd.clone(),
            self.basis,
            &self.bases,
            &self.currencies,
        )
        .unwrap()
    }
    fn quantity(&self, amount: i128) -> MeasuredQty {
        MeasuredQty::from_fraction(
            WideFrac::integer(amount),
            MeasUnit(4),
            self.measure.clone(),
            &self.units,
        )
        .unwrap()
    }
    fn log(&self, n: u8, from: u32, to: u32) -> LogCandidate {
        LogCandidate {
            id: id(n),
            from_mm: from,
            to_mm: to,
            trim_mm: 0,
            kerf_mm: 0,
            quantity: self.quantity(1),
            facts: LogFacts {
                species: fforest_core::ids::SpeciesId::new("pine").unwrap(),
                sed_mm: 250,
                butt_dib_mm: 300,
                len_mm: to - from,
                sweep_mm_m: None,
                defect_fraction: None,
                moisture: None,
                quality_edition: None,
                visual_grade: None,
                structural_grade: None,
                treatment_use_cat: None,
                retention: None,
                penetration: None,
                acceptance: None,
                certification: vec![],
                evidence: proof(2),
            },
        }
    }
    fn price(&self, candidate: u8, product: &str, cents: i128) -> CandidatePrice {
        CandidatePrice {
            candidate: id(candidate),
            product: self.products.named(product).unwrap().id(),
            outlet: MarketNodeId::new("fixture-mill").unwrap(),
            gross: self.money(cents + 300),
            haul: self.money(200),
            processing: self.money(100),
            evidence: proof(3),
        }
    }
    fn stem(&self, n: u8) -> MerchandisingStem {
        MerchandisingStem {
            stem: id(n),
            draw: 0,
            weight: Ratio::ONE,
            start_mm: 0,
            terminal_mm: 4000,
            logs: vec![self.log(1, 0, 4000)],
            prices: vec![self.price(1, "saw", 2900), self.price(1, "pulp", 2300)],
            waste: vec![],
            evidence: proof(4),
        }
    }
    fn waste(&self, from: u32, to: u32) -> WasteCut {
        WasteCut {
            id: id(70),
            from_mm: from,
            to_mm: to,
            quantity: self.quantity(1),
            netback: self.money(-100),
            evidence: proof(5),
        }
    }
    fn compile(&self, stems: &[MerchandisingStem]) -> MerchandisingReport {
        compile_merchandising(stems, &self.products, &self.context(), DEFAULT_WORK_LIMIT).unwrap()
    }
}

#[test]
fn qualified_priced_segments_reproduce_plan_dp_29_versus_greedy_23() {
    let f = Fixture::new();
    let mut stem = f.stem(10);
    stem.logs.clear();
    stem.prices.clear();
    for (n, from, to, value) in [
        (1, 0, 1000, 700),
        (2, 0, 2000, 1800),
        (3, 0, 3000, 2300),
        (4, 1000, 4000, 2200),
        (5, 2000, 4000, 800),
        (6, 3000, 4000, 0),
    ] {
        stem.logs.push(f.log(n, from, to));
        stem.prices.push(f.price(n, "saw", value));
    }
    let compiled = f.compile(&[stem]);
    let result = optimize_bucking(compiled.stems(), &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(
        result.stems()[0].optimal().value().fraction(),
        &WideFrac::integer(29)
    );
    assert_eq!(
        result.stems()[0].greedy().value().fraction(),
        &WideFrac::integer(23)
    );
    assert_eq!(compiled.decisions().len(), 6);
    assert!(compiled.decisions().iter().all(|d| d.arc().is_some()));
    assert_eq!(result.evidence(), &EvidenceClass::Assumed);
}

#[test]
fn one_physical_log_can_qualify_twice_but_optimizer_selects_one_arc() {
    let f = Fixture::new();
    let compiled = f.compile(&[f.stem(10)]);
    assert_eq!(compiled.decisions().len(), 2);
    assert_eq!(compiled.stems()[0].arcs.len(), 2);
    let result = optimize_bucking(compiled.stems(), &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(result.stems()[0].optimal().arcs().len(), 1);
    assert_eq!(
        result.stems()[0].optimal().arcs()[0].quantity().fraction(),
        &WideFrac::integer(1)
    );
    assert_eq!(
        result.stems()[0].optimal().value().fraction(),
        &WideFrac::integer(29)
    );
}

#[test]
fn qualified_stems_feed_shared_quota_solver_and_produce_52() {
    let f = Fixture::new();
    let compiled = f.compile(&[f.stem(10), f.stem(11)]);
    let cap = BuckQuota {
        destination: BuckDestination {
            outlet: MarketNodeId::new("fixture-mill").unwrap(),
            product: f.products.named("saw").unwrap().id(),
        },
        capacity: f.quantity(1),
        evidence: HaulEvidence {
            source: EvidenceRef { digest: id(80) },
            class: EvidenceClass::Assumed,
        },
    };
    let result =
        optimize_bucking_with_quotas(compiled.stems(), &[cap], &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap();
    let QuotaOutcome::Optimal {
        patterns,
        value,
        used,
    } = &result[0].outcome
    else {
        panic!("feasible fixture")
    };
    assert_eq!(patterns.len(), 2);
    assert_eq!(value.fraction(), &WideFrac::integer(52));
    assert_eq!(used[0].fraction(), &WideFrac::integer(1));
}

#[test]
fn trim_kerf_are_consumed_but_do_not_count_toward_usable_product_length() {
    let f = Fixture::new();
    let mut stem = f.stem(10);
    stem.terminal_mm = 4156;
    stem.logs[0].to_mm = 4156;
    stem.logs[0].trim_mm = 150;
    stem.logs[0].kerf_mm = 6;
    let compiled = f.compile(std::slice::from_ref(&stem));
    assert_eq!(compiled.stems()[0].arcs[0].input().to_mm, 4156);
    stem.logs[0].facts.len_mm = 4156;
    assert_eq!(
        compile_merchandising(&[stem], &f.products, &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn unqualified_sawlog_is_retained_as_a_rejection_while_pulp_remains_available() {
    let f = Fixture::new();
    let mut stem = f.stem(10);
    stem.logs[0].facts.sed_mm = 100;
    let compiled = f.compile(&[stem]);
    let refused = compiled
        .decisions()
        .iter()
        .find(|d| d.product() == f.products.named("saw").unwrap().id())
        .unwrap();
    assert_eq!(refused.unmet(), &[UnmetRequirement::Diameter]);
    assert!(refused.arc().is_none());
    let result = optimize_bucking(compiled.stems(), &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(
        result.stems()[0].optimal().value().fraction(),
        &WideFrac::integer(23)
    );
}

#[test]
fn oversize_stems_need_explicit_waste_instead_of_implicitly_disappearing() {
    let f = Fixture::new();
    let mut stem = f.stem(10);
    stem.logs[0].facts.butt_dib_mm = 600;
    assert_eq!(
        compile_merchandising(
            std::slice::from_ref(&stem),
            &f.products,
            &f.context(),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        110
    );
    stem.waste.push(f.waste(0, 4000));
    let compiled = f.compile(&[stem]);
    assert_eq!(compiled.stems()[0].arcs.len(), 1);
    assert!(compiled.stems()[0].arcs[0].input().destination.is_none());
    let result = optimize_bucking(compiled.stems(), &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(
        result.stems()[0].optimal().value().fraction(),
        &WideFrac::integer(-1)
    );
}

#[test]
fn weight_and_draws_are_preserved_without_expanding_tree_records() {
    let f = Fixture::new();
    let mut a = f.stem(10);
    a.weight = Ratio::new(3, 2).unwrap();
    let mut b = a.clone();
    b.draw = 1;
    let compiled = f.compile(&[a, b]);
    assert_eq!(compiled.stems().len(), 2);
    let result = optimize_bucking(compiled.stems(), &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(result.by_draw().len(), 2);
    for stem in result.stems() {
        assert_eq!(
            stem.optimal().arcs()[0].quantity().fraction(),
            &WideFrac::from_ratio(Ratio::new(3, 2).unwrap())
        );
        assert_eq!(
            stem.optimal().value().fraction(),
            &WideFrac::from_ratio(Ratio::new(87, 2).unwrap())
        );
    }
}

#[test]
fn malformed_unused_candidates_and_rejected_prices_are_not_skipped() {
    let f = Fixture::new();
    let mut stem = f.stem(10);
    let mut unused = f.log(9, 0, 1000);
    unused.facts.defect_fraction = Some(Ratio::new(2, 1).unwrap());
    stem.logs.push(unused);
    assert_eq!(
        compile_merchandising(&[stem], &f.products, &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        218
    );
    let mut stem = f.stem(10);
    stem.logs[0].facts.sed_mm = 100;
    stem.prices[0].haul.mantissa = -1;
    assert_eq!(
        compile_merchandising(&[stem], &f.products, &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn method_and_currency_mismatches_refuse_even_on_losing_alternatives() {
    let f = Fixture::new();
    let mut stem = f.stem(10);
    stem.logs[0].quantity = MeasuredQty::from_fraction(
        WideFrac::integer(1),
        MeasUnit(4),
        MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("other-method").unwrap(),
            MassGreen::tags(),
        )
        .unwrap(),
        &f.units,
    )
    .unwrap();
    assert_eq!(
        compile_merchandising(&[stem], &f.products, &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        113
    );
    let mut stem = f.stem(10);
    stem.prices[0].processing.unit.code = "CAD".into();
    assert!(compile_merchandising(&[stem], &f.products, &f.context(), DEFAULT_WORK_LIMIT).is_err());
}

#[test]
fn duplicate_stems_prices_missing_candidates_and_work_exhaustion_fail_atomically() {
    let f = Fixture::new();
    let stem = f.stem(10);
    assert_eq!(
        compile_merchandising(
            &[stem.clone(), stem.clone()],
            &f.products,
            &f.context(),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        160
    );
    let mut doubled = stem.clone();
    doubled.prices.push(doubled.prices[0].clone());
    assert_eq!(
        compile_merchandising(&[doubled], &f.products, &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        218
    );
    let mut missing = stem.clone();
    missing.prices[0].candidate = id(99);
    assert_eq!(
        compile_merchandising(&[missing], &f.products, &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        218
    );
    assert_eq!(
        compile_merchandising(&[stem], &f.products, &f.context(), 0)
            .unwrap_err()
            .code()
            .0,
        242
    );
}

#[test]
fn canonical_receipt_retains_geometry_source_components_and_unselected_alternatives() {
    let f = Fixture::new();
    let a = f.stem(10);
    let b = f.stem(11);
    let first = f.compile(&[a.clone(), b.clone()]);
    let mut reversed_a = a.clone();
    reversed_a.prices.reverse();
    let second = f.compile(&[b.clone(), reversed_a]);
    assert_eq!(first.inputs_p8(), second.inputs_p8());
    assert_eq!(first.stems(), second.stems());
    let mut changed = a.clone();
    changed.logs[0].facts.evidence.source.digest = id(44);
    let other = f.compile(&[changed, b]);
    assert_ne!(first.inputs(), other.inputs());
    assert_ne!(first.stems()[0].arcs[0].id(), other.stems()[0].arcs[0].id());
    let bytes = std::str::from_utf8(first.inputs_p8()).unwrap();
    for field in [
        "butt_dib_mm",
        "gross",
        "haul",
        "processing",
        "trim_mm",
        "kerf_mm",
        "products",
        "source",
    ] {
        assert!(bytes.contains(field));
    }
}

#[test]
fn binary_origin_log_quantity_is_not_reinterpreted_as_exact() {
    let f = Fixture::new();
    let mut stem = f.stem(10);
    stem.logs[0].quantity = MeasuredQty::from_f64(
        1.0,
        MeasUnit(4),
        f.measure.clone(),
        &f.units,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(
        compile_merchandising(&[stem], &f.products, &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        121
    );
}
