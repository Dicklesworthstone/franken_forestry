use fforest_core::{
    canonical,
    ids::{
        AoaId, CellId, CodeClassId, CodeId, Digest32, EdgeId, EvidenceRef, MarketNodeId,
        MethodEditionId, NodeId, RoundingSiteId, TileId, UnitId,
    },
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, Rounding, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    },
    time::SeasonMask,
    units::{
        AxisBound, AxisKey, AxisValue, BasisSet, BasisTag, BoxPoint, EvidenceClass, ExactQty,
        MeasUnit, MeasurandId, QuantityKind, UnitRegistry, ValidityBox,
    },
};
use fforest_landbase::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteEvidence,
    RouteGapReason, RouteInputs, RouteTables, UnitAccess, compile_routes,
};
use fforest_market::woodflow::*;
use std::cmp::Ordering;

fn frac(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    )
    .unwrap()
}

struct Fixture {
    registry: UnitRegistry,
    bases: MoneyBasisBook,
    basis: MoneyBasisId,
    currencies: FaUnitScales,
    usd: FaUnitRef,
    mass: MeasurandId,
    distance: MeasurandId,
}

impl Fixture {
    fn new() -> Self {
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let currencies = FaUnitScales::from_rows([
            (usd.clone(), 2),
            (
                FaUnitRef {
                    code: "USD".into(),
                    version: 1,
                },
                2,
            ),
            (
                FaUnitRef {
                    code: "CAD".into(),
                    version: 0,
                },
                2,
            ),
        ])
        .unwrap();
        let mut bases = MoneyBasisBook::default();
        let basis = bases
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        Self {
            registry: UnitRegistry::embedded().unwrap(),
            bases,
            basis,
            currencies,
            usd,
            mass: MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId::new("fixture-green-v1").unwrap(),
                [BasisTag::Green].into_iter().collect(),
            )
            .unwrap(),
            distance: MeasurandId::new(
                QuantityKind::Length,
                MethodEditionId::new("fixture-road-length-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
        }
    }
    fn denom(&self, quantity: i128, scale: u8, unit: u32, method: &MeasurandId) -> HaulDenominator {
        HaulDenominator::new(
            method.clone(),
            self.registry
                .bind_exact(
                    ExactQty::new(quantity, scale, MeasUnit(unit)),
                    method.bases.clone(),
                )
                .unwrap(),
        )
        .unwrap()
    }
    fn rate(&self, cents: i128, label: &str) -> QuantityRate {
        QuantityRate {
            amount: Money::from_minor_units(
                cents,
                self.usd.clone(),
                self.basis,
                &self.bases,
                &self.currencies,
            )
            .unwrap(),
            per: self.denom(1, 0, 3, &self.mass),
            evidence: HaulEvidence {
                source: EvidenceRef {
                    digest: Digest32::derive("haul-test", label.as_bytes()),
                },
                class: EvidenceClass::Assumed,
            },
        }
    }
    fn input(&self) -> NetbackInputs {
        let region = AxisKey::Code(CodeClassId::new("region").unwrap());
        let south = CodeId::new("south").unwrap();
        let mile = self.denom(1_609_344, 3, 5, &self.distance);
        NetbackInputs {
            scope: HaulScope {
                node: MarketNodeId::new("mill-a").unwrap(),
                product: Digest32::derive("haul-test", b"sawlog-specification"),
                season: SeasonMask(0x0fff),
                per: self.denom(1, 0, 3, &self.mass),
                distance_method: self.distance.clone(),
                distance_basis: DistanceBasis::LocalTangentGround,
                domain: ValidityBox::new(vec![(
                    region.clone(),
                    AxisBound::Codes([south.clone()].into_iter().collect()),
                )])
                .unwrap(),
                applicability: [(region, AxisValue::Code(south))].into_iter().collect(),
            },
            mill: self.rate(4000, "mill"),
            stumpage: self.rate(1500, "stumpage"),
            logging: self.rate(1000, "logging"),
            handling: self.rate(100, "handling"),
            margin: self.rate(100, "margin"),
            legs: [
                (HaulLegKind::Loaded, 20, Some(mile.clone())),
                (HaulLegKind::EmptyReturn, 4, Some(mile.clone())),
                (HaulLegKind::Backhaul, 2, Some(mile)),
                (HaulLegKind::LoadDelay, 100, None),
                (HaulLegKind::Queue, 50, None),
                (HaulLegKind::Unload, 50, None),
            ]
            .into_iter()
            .map(|(kind, cents, distance)| HaulLeg {
                kind,
                rate: self.rate(cents, &format!("{kind:?}")),
                distance,
            })
            .collect(),
        }
    }
    fn eval(&self, input: &NetbackInputs) -> Result<HaulEconomics, HaulError> {
        evaluate_haul(
            input,
            &self.registry,
            &self.bases,
            &self.currencies,
            DEFAULT_WORK_LIMIT,
        )
    }
    fn cents(&self, value: &ExactHaulAmount) -> i128 {
        value
            .round(
                &Rounding {
                    rule: RoundingRule::HalfEven,
                    scale: 2,
                    site: RoundingSiteId::new("haul-test.cents").unwrap(),
                },
                &self.bases,
                &self.currencies,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap()
            .0
            .mantissa
    }
    fn assess(&self, economics: &HaulEconomics, routes: &RouteTables) -> RouteAssessment {
        assess_routes(
            economics,
            routes,
            UnitId(1),
            SeasonMask(0x0fff),
            &self.registry,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
}

fn edge(id: &str, mm: u64, season: u16, class: RoadClass) -> NetworkEdge {
    NetworkEdge {
        id: EdgeId::new(id).unwrap(),
        from: NodeId::new("landing").unwrap(),
        to: NodeId::new("gate").unwrap(),
        length_mm: mm,
        distance_basis: DistanceBasis::LocalTangentGround,
        class,
        grade_permille: 0,
        season: SeasonMask(season),
    }
}
fn routes(edges: &[NetworkEdge], access: bool, attachment: bool) -> RouteTables {
    let network = RoadNetwork::new(
        edges,
        &[],
        &edges
            .iter()
            .filter(|e| e.id.as_str() == "winter")
            .map(|e| e.id.clone())
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let access = if access {
        vec![UnitAccess {
            unit: UnitId(1),
            node: NodeId::new("landing").unwrap(),
        }]
    } else {
        vec![]
    };
    let mut names = vec!["landing".to_string(), "gate".to_string()];
    for edge in edges {
        for node in [&edge.from, &edge.to] {
            if !names.iter().any(|name| name == node.as_str()) {
                names.push(node.as_str().into());
            }
        }
    }
    let nodes: Vec<_> = names
        .into_iter()
        .enumerate()
        .map(|(i, n)| NodeCell {
            node: NodeId::new(n).unwrap(),
            cell: CellId {
                tile: TileId { y: 0, x: 0 },
                row: 0,
                col: i as u16,
            },
        })
        .collect();
    let market = MarketNodeId::new("mill-a").unwrap();
    let attach = if attachment {
        vec![MarketAttach {
            node: market.clone(),
            at: nodes[1].node.clone(),
        }]
    } else {
        vec![]
    };
    compile_routes(
        &network,
        RouteInputs {
            units: &[UnitId(1)],
            access: &access,
            attach: &attach,
            node_cells: &nodes,
            market_cells: &[(market, nodes[1].cell)],
            evidence: RouteEvidence {
                oracle_lane: false,
                transfer_aoa: AoaId(Digest32([7; 32])),
            },
        },
    )
    .unwrap()
}
fn single_route(mm: u64) -> RouteTables {
    routes(&[edge("road", mm, 0x0fff, RoadClass::Paved)], true, true)
}
fn cost(row: &MonthlyHaul) -> &RouteCost {
    match row {
        MonthlyHaul::Priced { cost, .. } => cost,
        _ => panic!("expected priced route"),
    }
}

#[test]
fn six_legs_exact_netback_and_actual_seasonal_routes() {
    let f = Fixture::new();
    let economics = f.eval(&f.input()).unwrap();
    assert_eq!(
        *economics.before_distance().fraction(),
        WideFrac::integer(11)
    );
    assert_eq!(*economics.fixed_freight(), WideFrac::integer(2));
    assert_eq!(*economics.freight_per_metre(), frac(55, 402336));
    assert_eq!(*economics.radius().unwrap().fraction(), frac(402336, 5));
    assert_eq!(
        economics.radius_mm().unwrap().value(),
        ExactQty::new(80_467_200, 3, MeasUnit(5))
    );
    assert!(economics.radius_rounding().is_none());
    assert_eq!(economics.legs().len(), 6);
    let report = f.assess(
        &economics,
        &routes(
            &[
                edge("summer", 30 * 1_609_344, 0x003f, RoadClass::DryWeather),
                edge("winter", 60 * 1_609_344, 0x0fff, RoadClass::AllWeather),
            ],
            true,
            true,
        ),
    );
    assert_eq!(
        report.availability(),
        EconomicAvailability::SomeRequestedMonths
    );
    assert_eq!(report.feasible_months(), SeasonMask(0x003f));
    assert_eq!(f.cents(cost(&report.months()[0]).freight()), 860);
    assert_eq!(f.cents(cost(&report.months()[0]).remaining_margin()), 440);
    assert_eq!(f.cents(cost(&report.months()[6]).freight()), 1520);
    assert_eq!(f.cents(cost(&report.months()[6]).remaining_margin()), -220);
    for (index, row) in report.months().iter().enumerate() {
        let MonthlyHaul::Priced {
            month,
            route,
            provenance,
            cost,
        } = row
        else {
            panic!()
        };
        assert_eq!(usize::from(*month), index + 1);
        let miles = if index < 6 { 30 } else { 60 };
        assert_eq!(route.distance.mantissa, miles * 1_609_344);
        assert_eq!(
            provenance.edges[0].as_str(),
            if index < 6 { "summer" } else { "winter" }
        );
        let sum = cost.legs().iter().fold(WideFrac::integer(0), |a, b| {
            a.add(b.fraction(), &mut WorkBudget::default()).unwrap()
        });
        assert_eq!(&sum, cost.freight().fraction());
    }
}

#[test]
fn each_product_and_season_uses_its_own_inputs() {
    let f = Fixture::new();
    let saw = f.eval(&f.input()).unwrap();
    let mut pulp = f.input();
    pulp.scope.product = Digest32::derive("haul-test", b"pulp-specification");
    pulp.mill.amount.mantissa = 3500;
    pulp.scope.season = SeasonMask(0x003f);
    let pulp = f.eval(&pulp).unwrap();
    assert_eq!(*pulp.before_distance().fraction(), WideFrac::integer(6));
    assert_ne!(pulp.radius(), saw.radius());
    assert_ne!(pulp.inputs(), saw.inputs());
    assert_eq!(
        assess_routes(
            &pulp,
            &single_route(1000),
            UnitId(1),
            SeasonMask(0x0040),
            &f.registry,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        210
    );
}

#[test]
fn quantity_denominators_normalize_explicitly_without_rounding() {
    let f = Fixture::new();
    let base = f.eval(&f.input()).unwrap();
    let mut input = f.input();
    input.mill.amount.mantissa *= 2;
    input.mill.per = f.denom(2, 0, 3, &f.mass);
    input.legs[0].rate.amount.mantissa *= 10;
    input.legs[0].rate.per = f.denom(10, 0, 3, &f.mass);
    let scaled = f.eval(&input).unwrap();
    assert_eq!(base.radius(), scaled.radius());
    assert_eq!(base.before_distance(), scaled.before_distance());
    assert_ne!(base.inputs(), scaled.inputs());
    input.scope.per = f.denom(25, 0, 3, &f.mass);
    let load = f.eval(&input).unwrap();
    assert_eq!(load.radius(), base.radius());
    assert_eq!(*load.before_distance().fraction(), WideFrac::integer(275));
    assert_eq!(load.before_distance().per().quantity().value().mantissa, 25);
}

#[test]
fn leg_units_not_names_control_the_equation_and_duplicates_remain() {
    let f = Fixture::new();
    let base = f.eval(&f.input()).unwrap();
    let mut input = f.input();
    // Relabeling a charge preserves its denominator and therefore economics.
    input.legs[0].kind = HaulLegKind::Queue;
    input.legs[4].kind = HaulLegKind::Loaded;
    let swapped = f.eval(&input).unwrap();
    assert_eq!(swapped.radius(), base.radius());
    assert_eq!(swapped.fixed_freight(), base.fixed_freight());
    input = f.input();
    input.legs.retain(|l| l.kind != HaulLegKind::Queue);
    assert_eq!(
        *f.eval(&input).unwrap().before_distance().fraction(),
        frac(23, 2)
    );
    input = f.input();
    input.legs.push(input.legs[4].clone());
    assert_eq!(
        *f.eval(&input).unwrap().before_distance().fraction(),
        frac(21, 2)
    );
    input = f.input();
    input.legs[2].distance = None;
    assert_eq!(*f.eval(&input).unwrap().fixed_freight(), frac(99, 50));
}

#[test]
fn distance_units_convert_by_exact_definitions_and_methods_remain_distinct() {
    let f = Fixture::new();
    let base = f.eval(&f.input()).unwrap();
    let mut feet = f.input();
    for leg in &mut feet.legs {
        if leg.distance.is_some() {
            leg.distance = Some(f.denom(5280, 0, 6, &f.distance));
        }
    }
    assert_eq!(f.eval(&feet).unwrap().radius(), base.radius());
    let mut wrong_method = f.distance.clone();
    wrong_method.method = MethodEditionId::new("other-distance-method").unwrap();
    feet.legs[0].distance = Some(f.denom(5280, 0, 6, &wrong_method));
    assert_eq!(f.eval(&feet).unwrap_err().code().0, 107);
}

#[test]
fn no_positive_numerator_or_distance_rate_never_creates_an_economic_route() {
    let f = Fixture::new();
    for price in [2900, 2800, 0] {
        let mut input = f.input();
        input.mill.amount.mantissa = price;
        let economics = f.eval(&input).unwrap();
        assert!(economics.radius().is_none());
        let report = f.assess(&economics, &single_route(1));
        assert_eq!(report.availability(), EconomicAvailability::None);
        assert_eq!(
            cost(&report.months()[0]).reach(),
            EconomicReach::NoPositiveMargin
        );
    }
    for credit in [24, 25] {
        let mut input = f.input();
        input.legs[2].rate.amount.mantissa = credit;
        assert_eq!(f.eval(&input).unwrap_err().code().0, 218);
    }
    let mut input = f.input();
    input.legs.clear();
    assert_eq!(f.eval(&input).unwrap_err().code().0, 218);
}

#[test]
fn millimetre_halfeven_boundary_preserves_the_exact_negative_margin() {
    let f = Fixture::new();
    for (price, expected_mm) in [(1, 0), (3, 2), (5, 2), (7, 4)] {
        let mut input = f.input();
        input.mill.amount.mantissa = price;
        for rate in [
            &mut input.stumpage,
            &mut input.logging,
            &mut input.handling,
            &mut input.margin,
        ] {
            rate.amount.mantissa = 0;
        }
        input.legs.truncate(1);
        input.legs[0].rate.amount.mantissa = 2000;
        input.legs[0].distance = Some(f.denom(1, 0, 5, &f.distance));
        let economics = f.eval(&input).unwrap();
        assert_eq!(economics.radius_mm().unwrap().value().mantissa, expected_mm);
        assert_eq!(*economics.radius().unwrap().fraction(), frac(price, 2000));
        assert_eq!(
            economics.radius_rounding().unwrap().rule,
            RoundingRule::HalfEven
        );
        if expected_mm > 0 {
            let report = f.assess(&economics, &single_route(expected_mm as u64));
            assert_eq!(
                cost(&report.months()[0]).reach(),
                EconomicReach::WithinRadius
            );
            if price == 3 {
                assert_eq!(
                    *cost(&report.months()[0]).remaining_margin().fraction(),
                    frac(-1, 100)
                );
            }
            let beyond = f.assess(&economics, &single_route(expected_mm as u64 + 1));
            assert_eq!(
                cost(&beyond.months()[0]).reach(),
                EconomicReach::BeyondRadius
            );
        }
    }
}

#[test]
fn known_gaps_are_preserved_and_absent_rosters_are_not_zero_distance() {
    let f = Fixture::new();
    let economics = f.eval(&f.input()).unwrap();
    let mut left = edge("left", 1, 0x0fff, RoadClass::Paved);
    left.to = NodeId::new("left-end").unwrap();
    let mut right = edge("right", 1, 0x0fff, RoadClass::Paved);
    right.from = NodeId::new("right-end").unwrap();
    for (roads, access, attachment, reason) in [
        (
            vec![edge("closed", 1, 0x0fff, RoadClass::Closed)],
            true,
            true,
            RouteGapReason::Closed,
        ),
        (vec![left, right], true, true, RouteGapReason::NoPath),
        (
            vec![edge("road", 1, 0x0fff, RoadClass::Paved)],
            false,
            true,
            RouteGapReason::Unattached,
        ),
        (
            vec![edge("road", 1, 0x0fff, RoadClass::Paved)],
            true,
            false,
            RouteGapReason::Unattached,
        ),
    ] {
        let report = f.assess(&economics, &routes(&roads, access, attachment));
        for row in report.months() {
            let MonthlyHaul::Gap { gap, .. } = row else {
                panic!()
            };
            assert_eq!(gap.reason, reason);
        }
        assert_eq!(report.availability(), EconomicAvailability::None);
    }
    let absent = assess_routes(
        &economics,
        &single_route(1),
        UnitId(99),
        SeasonMask(0x0fff),
        &f.registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert!(
        absent
            .months()
            .iter()
            .all(|row| matches!(row, MonthlyHaul::OutsideRoster { .. }))
    );
    assert_eq!(absent.availability(), EconomicAvailability::None);
    let mut wrong = f.input();
    wrong.scope.distance_basis = DistanceBasis::GeodesicEllipsoid;
    let wrong = f.eval(&wrong).unwrap();
    assert_eq!(
        assess_routes(
            &wrong,
            &single_route(1),
            UnitId(1),
            SeasonMask(1),
            &f.registry,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        107
    );
}

#[test]
fn seasonal_gap_is_partial_and_missing_domain_axes_refuse() {
    let f = Fixture::new();
    let economics = f.eval(&f.input()).unwrap();
    let report = f.assess(
        &economics,
        &routes(
            &[edge("summer", 1000, 0x03f0, RoadClass::Native)],
            true,
            true,
        ),
    );
    assert_eq!(
        report.availability(),
        EconomicAvailability::SomeRequestedMonths
    );
    assert_eq!(report.feasible_months(), SeasonMask(0x03f0));
    let mut missing = f.input();
    missing.scope.applicability = BoxPoint::new();
    assert_eq!(f.eval(&missing).unwrap_err().code().0, 210);
    let mut outside = f.input();
    outside
        .scope
        .applicability
        .values_mut()
        .for_each(|value| *value = AxisValue::Code(CodeId::new("north").unwrap()));
    assert_eq!(f.eval(&outside).unwrap_err().code().0, 210);
}

#[test]
fn actual_route_distance_overrides_a_supplied_applicability_point() {
    let f = Fixture::new();
    let mut input = f.input();
    let axis = AxisKey::Measurand(f.distance.clone());
    input.scope.domain = ValidityBox::new(vec![(
        axis.clone(),
        AxisBound::Range {
            lo: ExactQty::new(0, 0, MeasUnit(5)),
            hi: ExactQty::new(5_000, 0, MeasUnit(5)),
        },
    )])
    .unwrap();
    input.scope.applicability.insert(
        axis,
        AxisValue::Quantity(ExactQty::new(1000, 0, MeasUnit(5))),
    );
    let economics = f.eval(&input).unwrap();
    assert_eq!(
        f.assess(&economics, &single_route(1_000_000))
            .availability(),
        EconomicAvailability::AllRequestedMonths
    );
    assert_eq!(
        assess_routes(
            &economics,
            &single_route(6_000_000),
            UnitId(1),
            SeasonMask(1),
            &f.registry,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        210
    );
}

#[test]
fn monetary_and_quantity_context_checks_include_every_zero_rate() {
    let mut f = Fixture::new();
    for (unit, code) in [
        (
            FaUnitRef {
                code: "CAD".into(),
                version: 0,
            },
            116,
        ),
        (
            FaUnitRef {
                code: "USD".into(),
                version: 1,
            },
            115,
        ),
    ] {
        let mut bad = f.input();
        bad.margin.amount.mantissa = 0;
        bad.margin.amount.unit = unit;
        assert_eq!(f.eval(&bad).unwrap_err().code().0, code);
    }
    let other = f
        .bases
        .intern(MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Levered,
        })
        .unwrap();
    let mut bad = f.input();
    bad.legs[5].rate.amount.mantissa = 0;
    bad.legs[5].rate.amount.basis = other;
    assert_eq!(f.eval(&bad).unwrap_err().code().0, 115);
    for unit in [1, 4] {
        let mut bad = f.input();
        bad.margin.per = f.denom(1, 0, unit, &f.mass);
        bad.margin.amount.mantissa = 0;
        assert_eq!(f.eval(&bad).unwrap_err().code().0, 107);
    }
    let mut dry = f.mass.clone();
    dry.bases = [BasisTag::OvenDry].into_iter().collect();
    let mut bad = f.input();
    bad.margin.per = f.denom(1, 0, 3, &dry);
    assert_eq!(f.eval(&bad).unwrap_err().code().0, 107);
    let mut method = f.mass.clone();
    method.method = MethodEditionId::new("different-scale-method").unwrap();
    bad = f.input();
    bad.margin.per = f.denom(1, 0, 3, &method);
    assert_eq!(f.eval(&bad).unwrap_err().code().0, 107);
    let old = f.eval(&f.input()).unwrap();
    let new_scale = FaUnitScales::from_rows([(f.usd.clone(), 3)]).unwrap();
    assert_eq!(
        old.before_distance()
            .round(
                &Rounding {
                    rule: RoundingRule::HalfEven,
                    scale: 3,
                    site: RoundingSiteId::new("haul-test.export").unwrap()
                },
                &f.bases,
                &new_scale,
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
            .code()
            .0,
        115
    );
}

#[test]
fn changed_immutable_unit_definition_is_not_reinterpreted() {
    let f = Fixture::new();
    let input = f.input();
    let source = include_str!("../../../registries/units.toml").replacen(
        "si = \"45359237/50000\"",
        "si = \"1000/1\"",
        1,
    );
    let changed = UnitRegistry::parse(source.as_bytes()).unwrap();
    assert_eq!(
        evaluate_haul(
            &input,
            &changed,
            &f.bases,
            &f.currencies,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        109
    );
    let economics = f.eval(&input).unwrap();
    assert_eq!(
        assess_routes(
            &economics,
            &single_route(1),
            UnitId(1),
            SeasonMask(1),
            &changed,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        109
    );
}

#[test]
fn evidence_is_capped_and_hashes_bind_sources_and_all_route_inputs() {
    let f = Fixture::new();
    let mut input = f.input();
    for rate in [
        &mut input.mill,
        &mut input.stumpage,
        &mut input.logging,
        &mut input.handling,
        &mut input.margin,
    ] {
        rate.evidence.class = EvidenceClass::Measured;
    }
    for leg in &mut input.legs {
        leg.rate.evidence.class = EvidenceClass::Measured;
    }
    let economics = f.eval(&input).unwrap();
    assert_eq!(*economics.evidence(), EvidenceClass::Derived);
    let report = f.assess(
        &economics,
        &routes(
            &[edge("winter", 1000, 0x0fff, RoadClass::Paved)],
            true,
            true,
        ),
    );
    assert_eq!(
        *cost(&report.months()[0]).evidence(),
        EvidenceClass::Transferred {
            aoa: AoaId(Digest32([7; 32]))
        }
    );
    input.logging.evidence.class = EvidenceClass::ModelledUncalibrated;
    assert_eq!(
        *f.eval(&input).unwrap().evidence(),
        EvidenceClass::ModelledUncalibrated
    );
    let old = f.eval(&input).unwrap();
    input.logging.evidence.source.digest = Digest32([8; 32]);
    let new = f.eval(&input).unwrap();
    assert_ne!(old.inputs(), new.inputs());
    assert_eq!(old.before_distance(), new.before_distance());
    assert_ne!(
        f.assess(&old, &single_route(1000)).digest().unwrap(),
        f.assess(&new, &single_route(1000)).digest().unwrap()
    );
    assert_ne!(
        f.assess(&old, &single_route(1000)).route_inputs(),
        f.assess(&old, &single_route(1001)).route_inputs()
    );
}

#[test]
fn input_order_has_one_canonical_result_and_no_fabricated_transit_time() {
    let f = Fixture::new();
    let mut input = f.input();
    let base = f.eval(&input).unwrap();
    input.legs.reverse();
    assert_eq!(
        base.p8_bytes().unwrap(),
        f.eval(&input).unwrap().p8_bytes().unwrap()
    );
    let bytes = base.p8_bytes().unwrap();
    let value = canonical::decode(&bytes).unwrap();
    assert_eq!(canonical::encode(&value).unwrap(), bytes);
    let report = f.assess(&base, &single_route(1000));
    let text = String::from_utf8(report.p8_bytes().unwrap()).unwrap();
    assert!(!text.contains("transit_time"));
    assert!(!text.contains("travel_time"));
    assert!(text.contains("no booking authority"));
    assert_eq!(
        report.digest().unwrap(),
        f.assess(&base, &single_route(1000)).digest().unwrap()
    );
}

#[test]
fn wide_cancellation_and_work_exhaustion_do_not_round_or_panic() {
    let f = Fixture::new();
    let mut input = f.input();
    for rate in [
        &mut input.mill,
        &mut input.stumpage,
        &mut input.logging,
        &mut input.handling,
        &mut input.margin,
    ] {
        rate.amount.mantissa = 0;
    }
    input.mill.amount.mantissa = 100;
    input.legs.truncate(1);
    input.legs[0].rate.amount.mantissa = 1;
    for (kind, n) in [
        (HaulLegKind::LoadDelay, i128::MAX),
        (HaulLegKind::Queue, i128::MAX),
        (HaulLegKind::Backhaul, i128::MAX),
        (HaulLegKind::Backhaul, i128::MAX),
    ] {
        input.legs.push(HaulLeg {
            kind,
            rate: f.rate(n, "large-cancellation"),
            distance: None,
        });
    }
    let result = f.eval(&input).unwrap();
    assert_eq!(*result.fixed_freight(), WideFrac::integer(0));
    assert_eq!(*result.before_distance().fraction(), WideFrac::integer(1));
    for limit in [0, 1, 20] {
        assert_eq!(
            evaluate_haul(&input, &f.registry, &f.bases, &f.currencies, limit)
                .unwrap_err()
                .code()
                .0,
            242
        );
    }
    input.legs.resize(MAX_HAUL_LEGS + 1, input.legs[0].clone());
    assert_eq!(f.eval(&input).unwrap_err().code().0, 242);
}

#[test]
fn price_and_freight_monotonicity_and_explicit_zero_margin() {
    let f = Fixture::new();
    let base = f.eval(&f.input()).unwrap();
    for increase in [1, 7, 100, 2000] {
        let mut input = f.input();
        input.mill.amount.mantissa += increase;
        assert_eq!(
            f.eval(&input)
                .unwrap()
                .radius()
                .unwrap()
                .fraction()
                .cmp(
                    base.radius().unwrap().fraction(),
                    &mut WorkBudget::default()
                )
                .unwrap(),
            Ordering::Greater
        );
        input = f.input();
        input.legs[0].rate.amount.mantissa += increase;
        assert_eq!(
            f.eval(&input)
                .unwrap()
                .radius()
                .unwrap()
                .fraction()
                .cmp(
                    base.radius().unwrap().fraction(),
                    &mut WorkBudget::default()
                )
                .unwrap(),
            Ordering::Less
        );
    }
    let mut input = f.input();
    input.margin.amount.mantissa = 0;
    assert_eq!(
        *f.eval(&input).unwrap().before_distance().fraction(),
        WideFrac::integer(12)
    );
}

#[test]
fn independent_python_fraction_oracles_match_radius_freight_and_margin() {
    // Independent Python 3 Fraction generation for i=1..24:
    // m=43+73*i; l=7+(17*i)%91; d=1234567+800037*i
    // radius=Fraction(m,l)*Fraction(201168,125)
    // freight=Fraction(l,100)*Fraction(d,1609344); margin=Fraction(m,100)-freight
    // Columns: m, l, d, radius numerator/denominator, round(radius*1000),
    // freight numerator/denominator, margin numerator/denominator.
    type HaulCase = (i128, i128, u64, i128, i128, i128, i128, i128, i128, i128);
    let cases: [HaulCase; 24] = [
        (
            116, 24, 2034604, 972312, 125, 7778496, 46241, 152400, 130543, 152400,
        ),
        (
            189, 41, 2834641, 38020752, 5125, 7418683, 116220281, 160934400, 37589147, 32186880,
        ),
        (
            262, 58, 3634678, 26353008, 3625, 7269795, 52702831, 40233600, 52709201, 40233600,
        ),
        (
            335, 75, 4434715, 4492752, 625, 7188403, 4434715, 2145792, 13768441, 10728960,
        ),
        (
            408, 92, 5234752, 20519136, 2875, 7137091, 1881239, 628650, 683653, 628650,
        ),
        (
            481, 18, 6034789, 5375656, 125, 43005248, 6034789, 8940800, 36970459, 8940800,
        ),
        (
            554, 35, 6834826, 111447072, 4375, 25473616, 23921891, 16093440, 326178833, 80467200,
        ),
        (
            627, 52, 7634863, 31533084, 1625, 19404975, 99253219, 40233600, 153011453, 40233600,
        ),
        (
            700, 69, 8434900, 1877568, 115, 16326678, 1940027, 536448, 1815109, 536448,
        ),
        (
            773, 86, 9234937, 77751432, 5375, 14465383, 397102291, 80467200, 44981833, 16093440,
        ),
        (
            846, 12, 10034974, 14182344, 125, 113458752, 5017487, 6705600, 51711889, 6705600,
        ),
        (
            919, 29, 10835011, 184873392, 3625, 50999556, 28565029, 14630400, 105888347, 14630400,
        ),
        (
            992, 46, 11635048, 99779328, 2875, 34705853, 33450763, 10058400, 13265713, 2011680,
        ),
        (
            1065, 63, 12435085, 4760976, 175, 27205577, 17409119, 3576320, 20678689, 3576320,
        ),
        (
            1138, 80, 13235122, 14308074, 625, 22892918, 6617561, 1005840, 24144491, 5029200,
        ),
        (
            1211, 97, 14035159, 243614448, 12125, 20091913, 1361410423, 160934400, 587505161,
            160934400,
        ),
        (
            1284, 23, 14835196, 258299712, 2875, 89843378, 85302377, 40233600, 431297047, 40233600,
        ),
        (
            1357, 40, 15635233, 34123122, 625, 54596995, 15635233, 4023360, 194808811, 20116800,
        ),
        (
            1430, 57, 16435270, 19178016, 475, 40374771, 31227013, 5364480, 45485051, 5364480,
        ),
        (
            1503, 74, 17235307, 151177752, 4625, 32687082, 637706359, 80467200, 571715657, 80467200,
        ),
        (
            1576, 91, 18035344, 317040768, 11375, 27871716, 102576019, 10058400, 11188873, 2011680,
        ),
        (
            1649, 17, 18835381, 19513296, 125, 156106368, 320201477, 160934400, 2333606779,
            160934400,
        ),
        (
            1722, 34, 19635418, 173205648, 2125, 81508540, 15172823, 3657600, 47811049, 3657600,
        ),
        (
            1795, 51, 20435455, 24073104, 425, 56642598, 69480547, 10728960, 24620857, 2145792,
        ),
    ];
    let f = Fixture::new();
    for (mill, loaded, mm, rn, rd, rounded_mm, fn_, fd, mn, md) in cases {
        let mut input = f.input();
        input.mill.amount.mantissa = mill;
        for rate in [
            &mut input.stumpage,
            &mut input.logging,
            &mut input.handling,
            &mut input.margin,
        ] {
            rate.amount.mantissa = 0;
        }
        input.legs.truncate(1);
        input.legs[0].rate.amount.mantissa = loaded;
        let economics = f.eval(&input).unwrap();
        assert_eq!(*economics.radius().unwrap().fraction(), frac(rn, rd));
        assert_eq!(economics.radius_mm().unwrap().value().mantissa, rounded_mm);
        let report = f.assess(&economics, &single_route(mm));
        assert_eq!(
            *cost(&report.months()[0]).freight().fraction(),
            frac(fn_, fd)
        );
        assert_eq!(
            *cost(&report.months()[0]).remaining_margin().fraction(),
            frac(mn, md)
        );
    }
}

mod machine_cost {
    use super::*;
    use fforest_core::units::Ratio;
    use fforest_market::market::{MarketContext, SystemKind};
    use fforest_market::woodflow::logging::*;

    fn ratio(n: i64, d: i64) -> Ratio {
        Ratio::new(n, d).unwrap()
    }

    fn context(f: &Fixture) -> MarketContext<'_> {
        MarketContext {
            quantities: &f.registry,
            money_bases: &f.bases,
            currency_units: &f.currencies,
        }
    }

    fn fixture(f: &Fixture) -> (LoggingSystemCard, LoggingCostInputs) {
        let rate = |cents| f.rate(cents, "supplied").amount;
        let mut machinery = f.rate(0, "machine").evidence;
        machinery.class = EvidenceClass::Measured;
        let mut prices = f.rate(0, "wage-and-fuel").evidence;
        prices.class = EvidenceClass::Measured;
        (
            LoggingSystemCard {
                kind: SystemKind::FellerBuncherSkidder,
                domain: f.input().scope.domain,
                per: f.denom(1, 0, 3, &f.mass),
                machines: vec![MachineRate {
                    machine: MachineKind::FellerBuncher,
                    ownership_per_smh: rate(6000),
                    repair_per_smh: rate(1500),
                    fuel_us_gallons_per_smh: ratio(5, 1),
                    crew_hours_per_smh: Ratio::ONE,
                    output_per_productive_hour: ratio(25, 1),
                    utilization: ratio(4, 5),
                    evidence: machinery,
                }],
            },
            LoggingCostInputs {
                diesel_per_us_gallon: rate(400),
                wage_per_crew_hour: rate(2500),
                fringe_share: ratio(2, 5),
                evidence: prices,
            },
        )
    }

    #[test]
    fn machine_rate_ka_enters_netback_with_band_and_provenance() {
        let f = Fixture::new();
        let (card, prices) = fixture(&f);
        let mut netback = f.input();
        let ctx = context(&f);
        let result = system_rate(
            &card,
            &prices,
            &netback.scope.applicability,
            &ctx,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        // (60 + 5*4 + 25*1.4 + 15) / (25*0.8) = 6.50
        assert_eq!(result.central().fraction(), &frac(13, 2));
        assert_eq!(result.low().fraction(), &frac(39, 8));
        assert_eq!(result.high().fraction(), &frac(65, 8));
        assert_eq!(result.evidence().class, EvidenceClass::ModelledUncalibrated);
        let (logging, receipt) = result.haul_rate(&ctx, DEFAULT_WORK_LIMIT).unwrap();
        assert_eq!(receipt.output.mantissa, 650);
        assert_eq!(&logging.evidence, result.evidence());
        netback.logging = logging;
        // Mill 40 less stumpage 15, logging 6.50, handling 1, margin 1, fixed freight 2.
        assert_eq!(
            f.eval(&netback).unwrap().before_distance().fraction(),
            &frac(29, 2)
        );
    }

    #[test]
    fn system_uses_each_throughput_and_rounds_only_after_summing() {
        let f = Fixture::new();
        let (mut card, prices) = fixture(&f);
        let point = f.input().scope.applicability;
        let ctx = context(&f);
        let m = &mut card.machines[0];
        m.fuel_us_gallons_per_smh = Ratio::ZERO;
        m.crew_hours_per_smh = Ratio::ZERO;
        m.utilization = Ratio::ONE;
        m.ownership_per_smh.mantissa = 1;
        m.repair_per_smh.mantissa = 0;
        m.output_per_productive_hour = ratio(2, 1);
        let mut other = m.clone();
        other.machine = MachineKind::Skidder;
        other.ownership_per_smh.mantissa = 2;
        other.output_per_productive_hour = ratio(5, 1);
        other.evidence.class = EvidenceClass::Assumed;
        card.machines.push(other);
        let result = system_rate(&card, &prices, &point, &ctx, DEFAULT_WORK_LIMIT).unwrap();
        // Half a cent plus 2/5 of a cent rounds once to one cent.
        assert_eq!(result.central().fraction(), &frac(9, 1000));
        assert_eq!(
            result
                .haul_rate(&ctx, DEFAULT_WORK_LIMIT)
                .unwrap()
                .0
                .amount
                .mantissa,
            1
        );
        assert_eq!(result.evidence().class, EvidenceClass::Assumed);
        card.machines.reverse();
        assert_eq!(
            result,
            system_rate(&card, &prices, &point, &ctx, DEFAULT_WORK_LIMIT).unwrap()
        );
        card.machines[1].evidence.source = f.rate(0, "other-source").evidence.source;
        let rebound = system_rate(&card, &prices, &point, &ctx, DEFAULT_WORK_LIMIT).unwrap();
        assert_eq!(result.central(), rebound.central());
        assert_ne!(result.evidence().source, rebound.evidence().source);
    }

    #[test]
    fn outside_region_unavailable_throughput_and_incompatible_zero_cost_refuse() {
        let f = Fixture::new();
        let (mut card, mut prices) = fixture(&f);
        let ctx = context(&f);
        let point = f.input().scope.applicability;
        let region = AxisKey::Code(CodeClassId::new("region").unwrap());
        let bc = [(region, AxisValue::Code(CodeId::new("BC").unwrap()))]
            .into_iter()
            .collect();
        let check = |c: &LoggingSystemCard, p: &LoggingCostInputs, q: &BoxPoint| {
            system_rate(c, p, q, &ctx, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0
        };
        assert_eq!(check(&card, &prices, &bc), 210);
        assert_eq!(check(&card, &prices, &BoxPoint::new()), 210);
        card.machines[0].utilization = Ratio::ZERO;
        assert_eq!(check(&card, &prices, &point), 110);
        card.machines[0].utilization = ratio(5, 4);
        assert_eq!(check(&card, &prices, &point), 110);
        card.machines[0].utilization = Ratio::ONE;
        prices.wage_per_crew_hour.unit.code = "CAD".into();
        prices.wage_per_crew_hour.mantissa = 0;
        card.machines[0].crew_hours_per_smh = Ratio::ZERO;
        assert_eq!(check(&card, &prices, &point), 116);
    }

    #[test]
    fn booked_crew_unavailable_not_cheaper() {
        use fforest_core::ids::{ContractorId, OwnershipId, ReservationId};
        use fforest_core::time::{ForestTime, TimeInterval};
        use fforest_market::woodflow::crew::*;

        let f = Fixture::new();
        let (card, prices) = fixture(&f);
        let ctx = context(&f);
        let cost = system_rate(
            &card,
            &prices,
            &f.input().scope.applicability,
            &ctx,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(cost.crew_hours_per_output(), &frac(1, 20));
        let contractor = ContractorId::new("crew-a").unwrap();
        let owner = |id: &str| OwnershipId::new(id).unwrap();
        let reservation = |id: &str| ReservationId::new(id).unwrap();
        let window = |a, b| {
            TimeInterval::new(ForestTime::from_micros(a), ForestTime::from_micros(b)).unwrap()
        };
        let world = Digest32::derive("crew-test", b"world-1");
        let mut request = CrewWindow {
            world,
            contractor: contractor.clone(),
            ownership: owner("east"),
            window: window(10, 20),
            gross_hours: ratio(8, 1),
            solvency: Solvency::Stressed,
            commitments: Default::default(),
            evidence: f.rate(0, "hours").evidence,
        };
        let mut table = BookingTable {
            world,
            bookings: vec![],
            evidence: f.rate(0, "roster").evidence,
        };
        let capacity = |r: &CrewWindow, t: &BookingTable| {
            crew_capacity(r, t, &cost, DEFAULT_WORK_LIMIT).unwrap()
        };
        let available = |n| CrewAvailability::Available {
            hours: frac(n, 1),
            max_output: Some(frac(n * 20, 1)),
        };
        assert_eq!(capacity(&request, &table).availability(), &available(8));
        let booking = |id, start, end, hours| CrewBooking {
            id: reservation(id),
            contractor: contractor.clone(),
            ownership: owner("west"),
            window: window(start, end),
            hours: ratio(hours, 1),
        };
        // A partially overlapping reservation on the other property consumes
        // its full five hours. Neither edge-touching window consumes hours.
        table.bookings = vec![
            booking("west", 7, 13, 5),
            booking("after", 20, 30, 10),
            booking("before", 1, 10, 7),
        ];
        let report = capacity(&request, &table);
        assert_eq!(report.availability(), &available(3));
        assert_eq!(report.overlapping_commitments(), &[reservation("west")]);
        assert_eq!(report.cost_source(), &cost.evidence().source);
        assert_eq!(report.output_unit(), cost.central().per());
        assert_eq!(report.evidence().class, EvidenceClass::Assumed);
        table.bookings.reverse();
        assert_eq!(report, capacity(&request, &table));

        request.commitments.insert(reservation("unknown"));
        assert_eq!(
            capacity(&request, &table).availability(),
            &CrewAvailability::UnknownCommitment(reservation("unknown"))
        );
        let mut unrelated = booking("unknown", 10, 20, 3);
        unrelated.contractor = ContractorId::new("different").unwrap();
        table.bookings.push(unrelated);
        assert_eq!(
            capacity(&request, &table).availability(),
            &CrewAvailability::UnknownCommitment(reservation("unknown"))
        );
        request.commitments.clear();
        assert_eq!(capacity(&request, &table).availability(), &available(3));
        table.bookings.push(booking("also-west", 10, 20, 3));
        assert_eq!(
            capacity(&request, &table).availability(),
            &CrewAvailability::Booked
        );
        request.solvency = Solvency::Exited;
        assert_eq!(
            capacity(&request, &table).availability(),
            &CrewAvailability::Exited
        );
        assert_eq!(
            cost.haul_rate(&ctx, DEFAULT_WORK_LIMIT)
                .unwrap()
                .0
                .amount
                .mantissa,
            650
        );
        table.bookings.push(booking("also-west", 12, 14, 2));
        assert_eq!(
            crew_capacity(&request, &table, &cost, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            218
        );
        table.bookings.pop();
        table.world = Digest32::derive("crew-test", b"other-world");
        assert_eq!(
            crew_capacity(&request, &table, &cost, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            218
        );
    }
}
